use std::path::Path;

use async_trait::async_trait;
use laravel::container::singleton;
use laravel::process::Process;

use crate::desktop::repositories::DesktopRepository;
use crate::session::entities::SessionId;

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

    async fn open_in_git_client(&self, folder: &Path) -> laravel::Result<()> {
        // `start /b` lets GitKraken's command line hand the folder over without holding up the request.
        let folder = folder.to_string_lossy().into_owned();
        Process::new(["cmd", "/c", "start", "", "/b", "gitkraken", "--path", folder.as_str()])
            .run()
            .await?;
        // The command line opens the tab in the running app without raising its window.
        Process::new([
            "powershell",
            "-NoProfile",
            "-Command",
            "Start-Sleep -Milliseconds 700; $window = Get-Process gitkraken -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1; if ($window) { (New-Object -ComObject WScript.Shell).AppActivate($window.Id) | Out-Null }",
        ])
        .run()
        .await?;
        Ok(())
    }

    async fn open_in_editor(&self, folder: &Path) -> laravel::Result<()> {
        let jetbrains = Path::new(r"C:\Program Files\JetBrains");
        let mut installs: Vec<std::path::PathBuf> = std::fs::read_dir(jetbrains)?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|install| {
                install
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("PhpStorm"))
            })
            .collect();
        installs.sort();
        let editor = installs
            .last()
            .map(|install| install.join(r"bin\phpstorm64.exe"))
            .filter(|editor| editor.is_file())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no PhpStorm under Program Files"))?;
        // `start` hands the folder to PhpStorm and returns at once.
        let editor = editor.to_string_lossy().into_owned();
        let folder = folder.to_string_lossy().into_owned();
        Process::new(["cmd", "/c", "start", "", editor.as_str(), folder.as_str()])
            .run()
            .await?;
        Ok(())
    }

    async fn open_session(&self, session_id: &SessionId) -> laravel::Result<()> {
        self.open_claude_link(&format!("claude://code/continue?session={}", session_id.0))
            .await
    }

    async fn paste_into_claude(&self, prompt: &str) -> laravel::Result<()> {
        // The prompt travels in an environment variable, so no quoting of its text is needed. The pause lets
        // Claude Desktop switch to the session first, whose message box then has the focus.
        Process::new([
            "powershell",
            "-NoProfile",
            "-Command",
            "Set-Clipboard -Value $env:HEXCODE_PROMPT; Start-Sleep -Milliseconds 1500; $window = Get-Process claude -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1; if ($window) { $shell = New-Object -ComObject WScript.Shell; $shell.AppActivate($window.Id) | Out-Null; Start-Sleep -Milliseconds 300; $shell.SendKeys('^v') }",
        ])
        .env("HEXCODE_PROMPT", prompt)
        .run()
        .await?;
        Ok(())
    }

    async fn open_claude_link(&self, url: &str) -> laravel::Result<()> {
        // `rundll32` passes the link to the shell as is; `cmd` would split it at every `&`.
        Process::new(["rundll32", "url.dll,FileProtocolHandler", url])
            .run()
            .await?;
        Ok(())
    }
}
