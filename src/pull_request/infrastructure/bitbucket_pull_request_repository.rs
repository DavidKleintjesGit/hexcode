use async_trait::async_trait;
use laravel::cache;
use laravel::config::Section;
use laravel::container::singleton;
use laravel::http::client;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::config::services::Bitbucket;
use crate::pull_request::entities::{
    BuildStateEnum, BuildStatusEntity, BuildStatusEntityCollection, CommentId, PullRequestCommentEntity,
    PullRequestCommentEntityCollection, PullRequestEntity, PullRequestEntityCollection, PullRequestId,
    PullRequestStateEnum,
};
use crate::pull_request::repositories::PullRequestRepository;
use crate::worktree::entities::{CommitHash, RepositorySlug};

/// How many repositories are asked at the same time.
const REPOSITORIES_AT_ONCE: usize = 8;

/// Reads pull requests from Bitbucket Cloud's REST API. Each repository's answer is kept for five minutes,
/// because Bitbucket allows about a thousand requests an hour.
pub struct BitbucketPullRequestRepository {
    /// The workspaces whose repositories are read; repositories in any other workspace are left out.
    workspaces: Vec<String>,
    me: Option<String>,
    email: Option<String>,
    token: Option<String>,
}

#[singleton(as = dyn PullRequestRepository)]
async fn bitbucket_pull_request_repository(
    bitbucket: Section<Bitbucket>,
) -> laravel::Result<BitbucketPullRequestRepository> {
    Ok(BitbucketPullRequestRepository {
        workspaces: bitbucket
            .workspace
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|workspace| !workspace.is_empty())
            .map(str::to_owned)
            .collect(),
        me: bitbucket.me.clone().filter(|me| !me.is_empty()),
        email: bitbucket.email.clone(),
        token: bitbucket.token.clone().filter(|token| !token.is_empty()),
    })
}

#[derive(Serialize, Deserialize)]
struct Page {
    #[serde(default)]
    values: Vec<RawPullRequest>,
    next: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct RawPullRequest {
    id: u64,
    title: String,
    state: String,
    author: Person,
    source: Side,
    destination: Side,
    #[serde(default)]
    participants: Vec<Participant>,
    #[serde(default)]
    comment_count: u32,
    #[serde(default)]
    draft: bool,
    links: Links,
}

#[derive(Deserialize)]
struct CommentPage {
    #[serde(default)]
    values: Vec<RawComment>,
    next: Option<String>,
}

#[derive(Deserialize)]
struct RawComment {
    id: u64,
    #[serde(default)]
    deleted: bool,
    #[serde(default)]
    pending: bool,
    parent: Option<CommentParent>,
    resolution: Option<CommentResolution>,
    user: Person,
    content: CommentContent,
    inline: Option<CommentInline>,
}

#[derive(Deserialize)]
struct CommentParent {}

#[derive(Deserialize)]
struct CommentResolution {}

#[derive(Deserialize)]
struct CommentContent {
    #[serde(default)]
    raw: String,
}

#[derive(Deserialize)]
struct CommentInline {
    path: String,
    to: Option<u32>,
    from: Option<u32>,
}

/// An open comment as it is kept in the cache.
#[derive(Serialize, Deserialize)]
struct OpenComment {
    id: u64,
    author: String,
    text: String,
    path: Option<String>,
    line: Option<u32>,
}

#[derive(Serialize, Deserialize)]
struct StatusPage {
    #[serde(default)]
    values: Vec<RawBuildStatus>,
}

#[derive(Clone, Serialize, Deserialize)]
struct RawBuildStatus {
    name: String,
    state: String,
    url: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Person {
    display_name: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Side {
    branch: Branch,
    commit: Option<Commit>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Commit {
    hash: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Branch {
    name: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct Participant {
    role: String,
    #[serde(default)]
    approved: bool,
    state: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Links {
    html: Link,
}

#[derive(Clone, Serialize, Deserialize)]
struct Link {
    href: String,
}

#[async_trait]
impl PullRequestRepository for BitbucketPullRequestRepository {
    fn is_connected(&self) -> bool {
        !self.workspaces.is_empty() && self.me.is_some() && self.email.is_some() && self.token.is_some()
    }

    async fn mine(
        &self,
        repositories: &[RepositorySlug],
        merged_since: Timestamp,
    ) -> laravel::Result<PullRequestEntityCollection> {
        let (Some(me), Some(email), Some(token)) = (&self.me, &self.email, &self.token) else {
            return Ok(PullRequestEntityCollection(Vec::new()));
        };
        let in_workspace: Vec<RepositorySlug> = repositories
            .iter()
            .filter(|repository_slug| self.workspaces.contains(&repository_slug.workspace))
            .cloned()
            .collect();

        let answers = task::map(in_workspace, REPOSITORIES_AT_ONCE, async |repository_slug| {
            let cache_key = format!("bitbucket:{}:{}", repository_slug.workspace, repository_slug.slug);
            let last_known_key = format!("{cache_key}:last-known");
            // A request that fails falls back to the last answer Bitbucket gave, so one slow repository
            // leaves the pull requests on the board.
            let raw_pull_requests = match cache::remember(&cache_key, 5.minutes(), async || {
                pull_requests_of(&repository_slug, merged_since, email, token).await
            })
            .await
            {
                Ok(raw_pull_requests) => {
                    cache::put(&last_known_key, &raw_pull_requests, 7.days()).await?;
                    raw_pull_requests
                }
                Err(error) => match cache::get::<Vec<RawPullRequest>>(&last_known_key).await? {
                    Some(raw_pull_requests) => {
                        tracing::warn!(repository = %repository_slug.slug, %error, "pull requests kept from the last answer");
                        raw_pull_requests
                    }
                    None => return Err(error),
                },
            };
            Ok::<_, laravel::Error>((repository_slug, raw_pull_requests))
        })
        .await?;

        let pull_request_entities = answers
            .into_iter()
            .flat_map(|(repository_slug, raw_pull_requests)| {
                raw_pull_requests
                    .into_iter()
                    .filter(|raw_pull_request| &raw_pull_request.author.display_name == me)
                    .filter_map(move |raw_pull_request| to_entity(&repository_slug, raw_pull_request))
            })
            .collect();

        Ok(PullRequestEntityCollection(pull_request_entities))
    }

    async fn build_statuses(
        &self,
        repository: &RepositorySlug,
        commit: &CommitHash,
    ) -> laravel::Result<BuildStatusEntityCollection> {
        let (Some(email), Some(token)) = (&self.email, &self.token) else {
            return Ok(BuildStatusEntityCollection(Vec::new()));
        };
        let cache_key = format!(
            "bitbucket-builds:{}:{}:{}",
            repository.workspace, repository.slug, commit.0
        );
        let raw_build_statuses = match cache::get::<Vec<RawBuildStatus>>(&cache_key).await? {
            Some(raw_build_statuses) => raw_build_statuses,
            None => {
                let status_page: StatusPage = client::get(format!(
                    "https://api.bitbucket.org/2.0/repositories/{}/{}/commit/{}/statuses",
                    repository.workspace, repository.slug, commit.0
                ))
                .basic_auth(email, token)
                .query([("pagelen", "100")])
                .await?
                .ensure_successful()?
                .json()?;
                let still_moving = status_page.values.is_empty()
                    || status_page
                        .values
                        .iter()
                        .any(|raw_build_status| raw_build_status.state == "INPROGRESS");
                let lifetime = if still_moving { 1.minute() } else { 15.minutes() };
                cache::put(&cache_key, &status_page.values, lifetime).await?;
                status_page.values
            }
        };

        Ok(BuildStatusEntityCollection(
            raw_build_statuses
                .into_iter()
                .map(|raw_build_status| BuildStatusEntity {
                    state: match raw_build_status.state.as_str() {
                        "INPROGRESS" => BuildStateEnum::Running,
                        "SUCCESSFUL" => BuildStateEnum::Passed,
                        _ => BuildStateEnum::Failed,
                    },
                    name: raw_build_status.name,
                    url: raw_build_status.url,
                })
                .collect(),
        ))
    }

    async fn open_comments(
        &self,
        repository: &RepositorySlug,
        pull_request_id: PullRequestId,
    ) -> laravel::Result<PullRequestCommentEntityCollection> {
        let (Some(email), Some(token)) = (&self.email, &self.token) else {
            return Ok(PullRequestCommentEntityCollection(Vec::new()));
        };
        let open_comments = cache::remember(
            &comments_cache_key(repository, pull_request_id),
            5.minutes(),
            async || open_comments_of(repository, pull_request_id, email, token).await,
        )
        .await?;

        Ok(PullRequestCommentEntityCollection(
            open_comments
                .into_iter()
                .map(|open_comment| PullRequestCommentEntity {
                    id: CommentId(open_comment.id),
                    author: open_comment.author,
                    text: open_comment.text,
                    path: open_comment.path,
                    line: open_comment.line,
                })
                .collect(),
        ))
    }

    async fn resolve_comment(
        &self,
        repository: &RepositorySlug,
        pull_request_id: PullRequestId,
        comment_id: CommentId,
    ) -> laravel::Result<()> {
        let (Some(email), Some(token)) = (&self.email, &self.token) else {
            return Err(laravel::Error::msg("Bitbucket is not connected"));
        };
        client::post(format!(
            "https://api.bitbucket.org/2.0/repositories/{}/{}/pullrequests/{}/comments/{}/resolve",
            repository.workspace, repository.slug, pull_request_id.0, comment_id.0
        ))
        .basic_auth(email, token)
        .await?
        .ensure_successful()?;
        cache::forget(&comments_cache_key(repository, pull_request_id)).await?;
        Ok(())
    }
}

fn comments_cache_key(repository: &RepositorySlug, pull_request_id: PullRequestId) -> String {
    format!(
        "bitbucket-comments:{}:{}:{}",
        repository.workspace, repository.slug, pull_request_id.0
    )
}

/// A pull request's top-level comments that are not resolved, deleted or a draft, page after page.
async fn open_comments_of(
    repository: &RepositorySlug,
    pull_request_id: PullRequestId,
    email: &str,
    token: &str,
) -> laravel::Result<Vec<OpenComment>> {
    let mut open_comments = Vec::new();
    let mut next_url = Some(format!(
        "https://api.bitbucket.org/2.0/repositories/{}/{}/pullrequests/{}/comments?pagelen=100",
        repository.workspace, repository.slug, pull_request_id.0
    ));

    while let Some(url) = next_url.take() {
        let comment_page: CommentPage = client::get(url)
            .basic_auth(email, token)
            .await?
            .ensure_successful()?
            .json()?;
        open_comments.extend(
            comment_page
                .values
                .into_iter()
                .filter(|raw_comment| {
                    !raw_comment.deleted
                        && !raw_comment.pending
                        && raw_comment.parent.is_none()
                        && raw_comment.resolution.is_none()
                })
                .map(|raw_comment| OpenComment {
                    id: raw_comment.id,
                    author: raw_comment.user.display_name,
                    text: raw_comment.content.raw,
                    line: raw_comment
                        .inline
                        .as_ref()
                        .and_then(|comment_inline| comment_inline.to.or(comment_inline.from)),
                    path: raw_comment.inline.map(|comment_inline| comment_inline.path),
                }),
        );
        next_url = comment_page.next;
    }

    Ok(open_comments)
}

/// A repository's open pull requests and those merged since a moment, page after page.
async fn pull_requests_of(
    repository_slug: &RepositorySlug,
    merged_since: Timestamp,
    email: &str,
    token: &str,
) -> laravel::Result<Vec<RawPullRequest>> {
    let mut raw_pull_requests = Vec::new();
    let mut next_url = Some(format!(
        "https://api.bitbucket.org/2.0/repositories/{}/{}/pullrequests",
        repository_slug.workspace, repository_slug.slug
    ));
    let filter = format!("state = \"OPEN\" OR updated_on >= {merged_since}");
    let mut first_page = true;

    while let Some(url) = next_url.take() {
        let mut request = client::get(url).basic_auth(email, token);
        if first_page {
            request = request.query([
                ("state", "OPEN"),
                ("state", "MERGED"),
                ("q", filter.as_str()),
                ("pagelen", "50"),
                ("fields", "+values.participants,-values.description,-values.summary"),
            ]);
            first_page = false;
        }
        let page: Page = request.await?.ensure_successful()?.json()?;
        raw_pull_requests.extend(page.values);
        next_url = page.next;
    }

    Ok(raw_pull_requests)
}

fn to_entity(repository_slug: &RepositorySlug, raw_pull_request: RawPullRequest) -> Option<PullRequestEntity> {
    let state = match raw_pull_request.state.as_str() {
        "OPEN" => PullRequestStateEnum::Open,
        "MERGED" => PullRequestStateEnum::Merged,
        _ => return None,
    };
    let reviewers: Vec<&Participant> = raw_pull_request
        .participants
        .iter()
        .filter(|participant| participant.role == "REVIEWER")
        .collect();
    Some(PullRequestEntity {
        id: PullRequestId(raw_pull_request.id),
        repository: repository_slug.clone(),
        title: raw_pull_request.title,
        state,
        source_branch: raw_pull_request.source.branch.name,
        destination_branch: raw_pull_request.destination.branch.name,
        source_commit: raw_pull_request.source.commit.map(|commit| CommitHash(commit.hash)),
        destination_commit: raw_pull_request
            .destination
            .commit
            .map(|commit| CommitHash(commit.hash)),
        reviewers: u32::try_from(reviewers.len()).unwrap_or(u32::MAX),
        approvals: u32::try_from(reviewers.iter().filter(|reviewer| reviewer.approved).count()).unwrap_or(u32::MAX),
        changes_requested: reviewers
            .iter()
            .any(|reviewer| reviewer.state.as_deref() == Some("changes_requested")),
        comment_count: raw_pull_request.comment_count,
        draft: raw_pull_request.draft,
        url: raw_pull_request.links.html.href,
    })
}
