use async_trait::async_trait;
use laravel::time::Timestamp;

use crate::pull_request::entities::{
    BuildStatusEntityCollection, CommentId, PullRequestCommentEntityCollection, PullRequestEntityCollection,
    PullRequestId,
};
use crate::worktree::entities::{CommitHash, RepositorySlug};

#[async_trait]
pub trait PullRequestRepository: Send + Sync {
    /// Whether the workspace, user name, e-mail address and token are set.
    fn is_connected(&self) -> bool;

    /// The user's open pull requests in these repositories, and those merged since a moment; none when not connected.
    ///
    /// # Errors
    ///
    /// Returns an error when Bitbucket cannot be reached or answers with an error.
    async fn mine(
        &self,
        repositories: &[RepositorySlug],
        merged_since: Timestamp,
    ) -> laravel::Result<PullRequestEntityCollection>;

    /// The builds CI services reported on a commit; none when not connected.
    ///
    /// # Errors
    ///
    /// Returns an error when Bitbucket cannot be reached or answers with an error.
    async fn build_statuses(
        &self,
        repository: &RepositorySlug,
        commit: &CommitHash,
    ) -> laravel::Result<BuildStatusEntityCollection>;

    /// The comments on a pull request that are not resolved, deleted or still a draft; none when not connected.
    ///
    /// # Errors
    ///
    /// Returns an error when Bitbucket cannot be reached or answers with an error.
    async fn open_comments(
        &self,
        repository: &RepositorySlug,
        pull_request_id: PullRequestId,
    ) -> laravel::Result<PullRequestCommentEntityCollection>;

    /// Marks a comment on a pull request as resolved.
    ///
    /// # Errors
    ///
    /// Returns an error when not connected, or when Bitbucket cannot be reached or refuses.
    async fn resolve_comment(
        &self,
        repository: &RepositorySlug,
        pull_request_id: PullRequestId,
        comment_id: CommentId,
    ) -> laravel::Result<()>;
}
