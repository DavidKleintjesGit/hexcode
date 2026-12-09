use crate::pull_request::entities::PullRequestCommentEntityCollection;
use crate::pull_request::objects::{CommentResolveObject, PullRequestRefObject};
use crate::pull_request::repositories::PullRequestRepository;

/// Lists the open comments on a pull request.
pub struct ListOpenCommentsAction {
    pub pull_request_ref_object: PullRequestRefObject,
}

impl ListOpenCommentsAction {
    /// # Errors
    ///
    /// Returns an error when Bitbucket cannot be reached or answers with an error.
    pub async fn handle(
        self,
        pull_request_repository: &dyn PullRequestRepository,
    ) -> laravel::Result<PullRequestCommentEntityCollection> {
        pull_request_repository
            .open_comments(
                &self.pull_request_ref_object.repository,
                self.pull_request_ref_object.id,
            )
            .await
    }
}

/// Resolves a comment on a pull request.
pub struct ResolveCommentAction {
    pub comment_resolve_object: CommentResolveObject,
}

impl ResolveCommentAction {
    /// # Errors
    ///
    /// Returns an error when Bitbucket is not connected, cannot be reached or refuses.
    pub async fn handle(self, pull_request_repository: &dyn PullRequestRepository) -> laravel::Result<()> {
        pull_request_repository
            .resolve_comment(
                &self.comment_resolve_object.pull_request.repository,
                self.comment_resolve_object.pull_request.id,
                self.comment_resolve_object.comment_id,
            )
            .await
    }
}
