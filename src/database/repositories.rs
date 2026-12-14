use std::path::{Path, PathBuf};

use async_trait::async_trait;

use crate::database::entities::{DatabaseEntityCollection, FolderDatabasesEntity};

#[async_trait]
pub trait DatabaseRepository: Send + Sync {
    /// The databases a folder's `.env`, `.env.testing` and `phpunit.xml` name; none when it has no such files.
    ///
    /// # Errors
    ///
    /// Returns an error when a file exists but cannot be read.
    async fn named_in(&self, folder: &Path) -> laravel::Result<FolderDatabasesEntity>;

    /// Every database on the local MySQL servers these project folders' `.env` files reach, signed in with
    /// the credentials of the first folder that reaches each server.
    ///
    /// # Errors
    ///
    /// Returns an error when a server's databases cannot be listed.
    async fn on_servers(&self, project_folders: &[PathBuf]) -> laravel::Result<DatabaseEntityCollection>;
}
