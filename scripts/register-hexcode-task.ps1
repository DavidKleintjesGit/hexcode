# Registers the Windows task "Hexcode" that runs start-hexcode.ps1, hidden, each time you log in.
# Run it once from PowerShell. Remove the task again with: Unregister-ScheduledTask -TaskName Hexcode

$ErrorActionPreference = 'Stop'
$script = Join-Path $PSScriptRoot 'start-hexcode.ps1'

$action = New-ScheduledTaskAction -Execute 'powershell.exe' `
    -Argument "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$script`""
$trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)

Register-ScheduledTask -TaskName 'Hexcode' -Action $action -Trigger $trigger -Settings $settings `
    -Description 'Starts Hexcode (web server and queue worker) when you log in.' -Force | Out-Null

Start-ScheduledTask -TaskName 'Hexcode'
Write-Output 'Hexcode starts at every login, and is starting now.'
