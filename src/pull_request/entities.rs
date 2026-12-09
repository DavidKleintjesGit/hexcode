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
    pub url: String,
}

pub struct PullRequestEntityCollection(pub Vec<PullRequestEntity>);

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
