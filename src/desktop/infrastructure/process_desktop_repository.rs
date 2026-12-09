use std::path::Path;

use async_trait::async_trait;
use laravel::container::singleton;
use laravel::process::Process;

use crate::desktop::repositories::DesktopRepository;
use crate::session::entities::CliSessionId;

/// Opens things on the desktop by starting Explorer and the Claude CLI.
pub struct ProcessDesktopRepository;

#[singleton(as = dyn DesktopRepository)]
async fn process_desktop_repository() -> laravel::Result<ProcessDesktopRepository> {
    Ok(ProcessDesktopRepository)
}

#[async_trait]
impl DesktopRepository for ProcessDesktopRepository {
    async fn open_folder(&self, folder: &Path) -> laravel::Result<()> {
        // `start` hands the folder to Explorer and returns at once; Explorer itself returns only when it is done.
        let folder = folder.to_string_lossy().into_owned();
        Process::new(["cmd", "/c", "start", "", folder.as_str()]).run().await?;
        Ok(())
    }

    async fn open_session(&self, cli_session_id: &CliSessionId, folder: &Path) -> laravel::Result<()> {
        // `claude --desktop` refuses to run with redirected output; `start` gives it a console of its own.
        Process::new([
            "cmd",
            "/c",
            "start",
            "",
            "/min",
            "claude",
            "--desktop",
            "--resume",
            cli_session_id.0.as_str(),
        ])
        .path(folder)
        .run()
        .await?;
        Ok(())
    }
}
