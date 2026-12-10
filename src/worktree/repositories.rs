use std::path::Path;

use async_trait::async_trait;

use crate::worktree::entities::{
    CommitHash, LocalBranchEntityCollection, ProjectEntityCollection, WorkingCopyEntityCollection,
};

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

    /// The project folders themselves of these projects, as working copies with their git state.
    ///
    /// # Errors
    ///
    /// Returns an error when git cannot be started.
    async fn main_copies(
        &self,
        project_entities: &ProjectEntityCollection,
    ) -> laravel::Result<WorkingCopyEntityCollection>;

    /// Every local branch of these projects, and which one each project folder has checked out.
    ///
    /// # Errors
    ///
    /// Returns an error when git cannot be started.
    async fn branches(
        &self,
        project_entities: &ProjectEntityCollection,
    ) -> laravel::Result<LocalBranchEntityCollection>;

    /// Whether merging a source commit into a target commit conflicts, tried in a project's repository
    /// without touching its branches or working copies. A commit the repository lacks is fetched from `origin` first.
    ///
    /// # Errors
    ///
    /// Returns an error when git cannot try the merge, such as when a commit is still missing after the fetch.
    async fn has_conflicts(
        &self,
        project_path: &Path,
        target: &CommitHash,
        source: &CommitHash,
    ) -> laravel::Result<bool>;

    /// Those of these names that exist as a file or folder directly in a project folder.
    ///
    /// # Errors
    ///
    /// Returns an error when the folder cannot be read.
    async fn present_entries(&self, project_path: &Path, names: &[&'static str]) -> laravel::Result<Vec<&'static str>>;
}
