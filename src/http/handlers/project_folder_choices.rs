use laravel::prelude::*;
use laravel::process::Process;

pub async fn create(request: Request) -> laravel::Result<Json<Option<String>>> {
    if request.header("sec-fetch-site") != Some("same-origin") {
        return Err(laravel::abort(403));
    }
    let result = Process::new([
        "powershell",
        "-NoProfile",
        "-STA",
        "-Command",
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; $owner = [Windows.Forms.Form]::new(); $owner.TopMost = $true; $folder = [Windows.Forms.FolderBrowserDialog]::new(); $folder.Description = 'Kies de projectmap voor Hexcode'; if ($folder.ShowDialog($owner) -eq 'OK') { $folder.SelectedPath }",
    ])
    .timeout(2.minutes())
    .run()
    .await?;
    let path = result.output().trim().to_owned();
    Ok(Json((!path.is_empty()).then_some(path)))
}
