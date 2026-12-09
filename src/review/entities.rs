use laravel::time::Timestamp;

use crate::worktree::entities::{CommitHash, RepositorySlug};

/// The last review round a branch had: on which commit, with how many findings, and when.
pub struct ReviewRoundEntity {
    pub repository: RepositorySlug,
    pub branch: String,
    pub commit: CommitHash,
    pub findings: u32,
    pub reviewed_at: Timestamp,
}

pub struct ReviewRoundEntityCollection(pub Vec<ReviewRoundEntity>);

impl ReviewRoundEntityCollection {
    pub fn for_branch(&self, repository: &RepositorySlug, branch: &str) -> Option<&ReviewRoundEntity> {
        self.0.iter().find(|review_round_entity| {
            &review_round_entity.repository == repository && review_round_entity.branch == branch
        })
    }
}
