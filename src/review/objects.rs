use crate::worktree::entities::{CommitHash, RepositorySlug};

/// A finished review round, as the review-ronde skill reports it.
#[laravel::input]
#[validate(anyone)]
pub struct ReviewRoundInput {
    #[validate(required)]
    workspace: String,
    #[validate(required)]
    repository: String,
    #[validate(required)]
    branch: String,
    #[validate(required)]
    commit: String,
    findings: u32,
}

/// A finished review round of a branch.
pub struct ReviewRoundObject {
    pub repository: RepositorySlug,
    pub branch: String,
    pub commit: CommitHash,
    pub findings: u32,
}

impl From<ReviewRoundInput> for ReviewRoundObject {
    fn from(input: ReviewRoundInput) -> Self {
        Self {
            repository: RepositorySlug {
                workspace: input.workspace,
                slug: input.repository,
            },
            branch: input.branch,
            commit: CommitHash(input.commit),
            findings: input.findings,
        }
    }
}
