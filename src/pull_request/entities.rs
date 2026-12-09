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
