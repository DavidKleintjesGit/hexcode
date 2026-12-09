use std::path::Path;

use async_trait::async_trait;

use crate::session::entities::CliSessionId;

#[async_trait]
pub trait DesktopRepository: Send + Sync {
    /// Opens a folder in Windows Explorer.
    ///
    /// # Errors
    ///
    /// Returns an error when Explorer cannot be started.
    async fn open_folder(&self, folder: &Path) -> laravel::Result<()>;

    /// Opens a Code session in Claude Desktop through the Claude CLI.
    ///
    /// # Errors
    ///
    /// Returns an error when the Claude CLI cannot be started or exits with an error.
    async fn open_session(&self, cli_session_id: &CliSessionId, folder: &Path) -> laravel::Result<()>;

    /// Hands a `claude://` link to Windows, which opens it in Claude Desktop.
    ///
    /// # Errors
    ///
    /// Returns an error when Windows' link handler cannot be started.
    async fn open_claude_link(&self, url: &str) -> laravel::Result<()>;
}
