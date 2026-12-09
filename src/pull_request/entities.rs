use serde::Serialize;

use crate::worktree::entities::{CommitHash, RepositorySlug};

/// A pull request's number within its repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PullRequestId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PullRequestStateEnum {
    Open,
    Merged,
}

/// A pull request the user wrote, open or merged recently.
pub struct PullRequestEntity {
    pub id: PullRequestId,
    pub repository: RepositorySlug,
    pub title: String,
    pub state: PullRequestStateEnum,
    pub source_branch: String,
    pub destination_branch: String,
    /// The last commit of the source branch Bitbucket knows of.
    pub source_commit: Option<CommitHash>,
    /// The commit of the destination branch Bitbucket compares against.
    pub destination_commit: Option<CommitHash>,
    pub reviewers: u32,
    pub approvals: u32,
    pub changes_requested: bool,
    /// The number of comments on the pull request, resolved ones included.
    pub comment_count: u32,
    /// Whether the author marked the pull request as not ready for review yet.
    pub draft: bool,
    pub url: String,
}

pub struct PullRequestEntityCollection(pub Vec<PullRequestEntity>);

/// A comment's number on Bitbucket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommentId(pub u64);

/// A comment on a pull request that nobody resolved yet, at a line of a file or on the pull request as a whole.
pub struct PullRequestCommentEntity {
    pub id: CommentId,
    pub author: String,
    pub text: String,
    pub path: Option<String>,
    pub line: Option<u32>,
}

pub struct PullRequestCommentEntityCollection(pub Vec<PullRequestCommentEntity>);

/// An open comment as the API hands it to a Claude session.
#[derive(Serialize)]
pub struct PullRequestCommentView {
    pub id: u64,
    pub author: String,
    pub text: String,
    pub path: Option<String>,
    pub line: Option<u32>,
}

impl PullRequestCommentEntityCollection {
    pub fn count(&self) -> u32 {
        u32::try_from(self.0.len()).unwrap_or(u32::MAX)
    }

    pub fn to_view(&self) -> Vec<PullRequestCommentView> {
        self.0
            .iter()
            .map(|pull_request_comment_entity| PullRequestCommentView {
                id: pull_request_comment_entity.id.0,
                author: pull_request_comment_entity.author.clone(),
                text: pull_request_comment_entity.text.clone(),
                path: pull_request_comment_entity.path.clone(),
                line: pull_request_comment_entity.line,
            })
            .collect()
    }
}

/// Where a build on a commit stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildStateEnum {
    Running,
    Passed,
    Failed,
}

/// A build a CI service reported on a commit, such as `ci/circleci: tests`.
pub struct BuildStatusEntity {
    pub name: String,
    pub state: BuildStateEnum,
    pub url: String,
}

pub struct BuildStatusEntityCollection(pub Vec<BuildStatusEntity>);

impl BuildStatusEntityCollection {
    pub fn states(&self) -> Vec<BuildStateEnum> {
        self.0
            .iter()
            .map(|build_status_entity| build_status_entity.state)
            .collect()
    }

    /// The link to the first failed build, else to the first running one, else to the first build.
    pub fn link(&self) -> Option<String> {
        [Some(BuildStateEnum::Failed), Some(BuildStateEnum::Running), None]
            .into_iter()
            .find_map(|wanted_state| {
                self.0
                    .iter()
                    .find(|build_status_entity| wanted_state.is_none_or(|state| build_status_entity.state == state))
            })
            .map(|build_status_entity| build_status_entity.url.clone())
    }
}
