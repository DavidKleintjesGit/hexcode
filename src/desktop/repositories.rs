use std::path::Path;

use async_trait::async_trait;

use crate::session::entities::SessionId;

#[async_trait]
pub trait DesktopRepository: Send + Sync {
    /// Opens a folder in Windows Explorer.
    ///
    /// # Errors
    ///
    /// Returns an error when Explorer cannot be started.
    async fn open_folder(&self, folder: &Path) -> laravel::Result<()>;

    /// Opens a repository or worktree in GitKraken: in the tab that already shows it, or in a new tab.
    ///
    /// # Errors
    ///
    /// Returns an error when GitKraken's command line cannot be started.
    async fn open_in_git_client(&self, folder: &Path) -> laravel::Result<()>;

    /// Opens a repository or worktree as a project in the newest PhpStorm installed under Program Files.
    ///
    /// # Errors
    ///
    /// Returns an error when no PhpStorm is installed or it cannot be started.
    async fn open_in_editor(&self, folder: &Path) -> laravel::Result<()>;

    /// Opens a Code session in Claude Desktop through its `claude://code/continue` link.
    ///
    /// # Errors
    ///
    /// Returns an error when Windows' link handler cannot be started.
    async fn open_session(&self, session_id: &SessionId) -> laravel::Result<()>;

    /// Puts a prompt in the message box of the Claude Desktop window, unsent, through the clipboard.
    ///
    /// # Errors
    ///
    /// Returns an error when PowerShell cannot be started.
    async fn paste_into_claude(&self, prompt: &str) -> laravel::Result<()>;

    /// Hands a `claude://` link to Windows, which opens it in Claude Desktop.
    ///
    /// # Errors
    ///
    /// Returns an error when Windows' link handler cannot be started.
    async fn open_claude_link(&self, url: &str) -> laravel::Result<()>;
}
