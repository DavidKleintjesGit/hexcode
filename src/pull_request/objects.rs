use crate::pull_request::entities::{CommentId, PullRequestId};
use crate::worktree::entities::RepositorySlug;

/// A pull request whose open comments are asked for.
#[laravel::query]
pub struct OpenCommentsInput {
    workspace: String,
    repository: String,
    pull_request: u64,
}

/// A pull request on Bitbucket, by its workspace, repository and number.
pub struct PullRequestRefObject {
    pub repository: RepositorySlug,
    pub id: PullRequestId,
}

impl From<OpenCommentsInput> for PullRequestRefObject {
    fn from(input: OpenCommentsInput) -> Self {
        Self {
            repository: RepositorySlug {
                workspace: input.workspace,
                slug: input.repository,
            },
            id: PullRequestId(input.pull_request),
        }
    }
}

/// A comment on a pull request to resolve, as a Claude session sends it.
#[laravel::input]
#[validate(anyone)]
pub struct CommentResolveInput {
    #[validate(required)]
    workspace: String,
    #[validate(required)]
    repository: String,
    pull_request: u64,
    comment: u64,
}

/// A comment on a pull request to resolve.
pub struct CommentResolveObject {
    pub pull_request: PullRequestRefObject,
    pub comment_id: CommentId,
}

impl From<CommentResolveInput> for CommentResolveObject {
    fn from(input: CommentResolveInput) -> Self {
        Self {
            pull_request: PullRequestRefObject {
                repository: RepositorySlug {
                    workspace: input.workspace,
                    slug: input.repository,
                },
                id: PullRequestId(input.pull_request),
            },
            comment_id: CommentId(input.comment),
        }
    }
}
