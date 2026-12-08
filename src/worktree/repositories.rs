use async_trait::async_trait;

use crate::worktree::entities::{ProjectEntityCollection, WorkingCopyEntityCollection};

#[async_trait]
pub trait WorktreeRepository: Send + Sync {
    /// Whether the sites folder exists.
    fn is_connected(&self) -> bool;

    /// Every folder under the sites folder that is a git repository, by name.
    ///
    /// # Errors
    ///
    /// Returns an error when the sites folder or a project's git config cannot be read.
    async fn projects(&self) -> laravel::Result<ProjectEntityCollection>;

    /// Every working copy in the `.worktrees` folder of these projects, with its git state.
    ///
    /// # Errors
    ///
    /// Returns an error when git cannot be started.
    async fn working_copies(
        &self,
        project_entities: &ProjectEntityCollection,
    ) -> laravel::Result<WorkingCopyEntityCollection>;
}
