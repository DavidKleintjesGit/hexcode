# Starts Hexcode in the background: the web server on 127.0.0.1:8000, the queue worker and the scheduler.
# Runs the release build from a copy in target\live, so `cargo build --release` can replace the
# build while Hexcode keeps running. Running it again restarts Hexcode on the newest build.
# Output goes to storage\logs\server.log, storage\logs\queue.log and storage\logs\schedule.log.

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$build = Join-Path $root 'target\release\hexcode.exe'
$live = Join-Path $root 'target\live'
$exe = Join-Path $live 'hexcode.exe'
$logs = Join-Path $root 'storage\logs'

if (-not (Test-Path $build)) {
    throw "No release build at $build. Run: cargo build --release"
}

# Stops only the Hexcode processes started from this copy.
Get-Process -Name hexcode -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $exe } |
    Stop-Process -Force

# public\hot holds the address of a Vite dev server; without one running, pages would load nothing.
Remove-Item (Join-Path $root 'public\hot') -ErrorAction SilentlyContinue

New-Item -ItemType Directory -Force -Path $live, $logs | Out-Null
# Windows keeps a stopped program locked for a moment; the copy is tried again for up to ten seconds.
for ($attempt = 1; ; $attempt++) {
    try {
        Copy-Item $build $exe -Force
        break
    } catch {
        if ($attempt -ge 20) { throw }
        Start-Sleep -Milliseconds 500
    }
}

Start-Process -FilePath $exe -WorkingDirectory $root -WindowStyle Hidden `
    -RedirectStandardOutput (Join-Path $logs 'server.log') -RedirectStandardError (Join-Path $logs 'server-error.log')
Start-Process -FilePath $exe -ArgumentList 'queue:work' -WorkingDirectory $root -WindowStyle Hidden `
    -RedirectStandardOutput (Join-Path $logs 'queue.log') -RedirectStandardError (Join-Path $logs 'queue-error.log')
Start-Process -FilePath $exe -ArgumentList 'schedule:work' -WorkingDirectory $root -WindowStyle Hidden `
    -RedirectStandardOutput (Join-Path $logs 'schedule.log') -RedirectStandardError (Join-Path $logs 'schedule-error.log')

# Reads the Claude Code logs once in the background, after the first board build, so the first page that counts
# tokens does not wait for it and the two do not compete for the disk.
Start-Process -FilePath powershell.exe -WindowStyle Hidden -ArgumentList '-NoProfile', '-Command',
    'Start-Sleep -Seconds 40; try { Invoke-WebRequest http://127.0.0.1:8000/verbruik -UseBasicParsing -TimeoutSec 180 | Out-Null } catch {}'
