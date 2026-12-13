# Runs capture-forms.ps1 in the console (interactive) session, where a VB6 form
# window can actually paint, and waits for the capture log.
$ErrorActionPreference = 'Stop'
$dir = $PSScriptRoot
$taskName = 'vb6-visual-capture'

$consoleUser = (Get-CimInstance -ClassName Win32_ComputerSystem).UserName
if (-not $consoleUser) { throw 'nobody is logged on to the console session' }
Write-Output "console session user: $consoleUser"

$out = Join-Path $dir 'out'
Remove-Item (Join-Path $out 'done.flag') -ErrorAction SilentlyContinue

$action = New-ScheduledTaskAction -Execute 'powershell.exe' `
    -Argument ('-NoProfile -ExecutionPolicy Bypass -File "{0}"' -f (Join-Path $dir 'capture-forms.ps1')) `
    -WorkingDirectory $dir
$principal = New-ScheduledTaskPrincipal -UserId $consoleUser -LogonType Interactive -RunLevel Limited
Register-ScheduledTask -TaskName $taskName -Action $action -Principal $principal -Force | Out-Null
Start-ScheduledTask -TaskName $taskName

$done = Join-Path $out 'done.flag'
for ($i = 0; $i -lt 90; $i++) {
    if (Test-Path $done) { break }
    Start-Sleep -Seconds 1
}
Unregister-ScheduledTask -TaskName $taskName -Confirm:$false -ErrorAction SilentlyContinue

$log = Join-Path $out 'capture.log'
if (Test-Path $log) { Get-Content $log } else { Write-Output 'no capture log produced' }
if (-not (Test-Path $done)) { Write-Output 'capture did not finish in time' }
