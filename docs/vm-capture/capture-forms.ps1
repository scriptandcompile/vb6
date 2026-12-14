# Captures each built VB6 form executable's client area into out/<stem>.png.
$ErrorActionPreference = 'Continue'
$dir = $PSScriptRoot
$out = Join-Path $dir 'out'
New-Item -ItemType Directory -Force -Path $out | Out-Null
$log = Join-Path $out 'capture.log'
Remove-Item (Join-Path $out 'done.flag') -ErrorAction SilentlyContinue
Remove-Item $log -ErrorAction SilentlyContinue

foreach ($stem in 'basic_label', 'checkboxes', 'comboboxes', 'command_button', 'control_states', 'labels', 'nested_containers', 'shape_line') {
    $exe = Join-Path $dir "$stem.exe"
    $png = Join-Path $out "$stem.png"
    if (-not (Test-Path $exe)) {
        Add-Content $log "missing executable for $stem"
        continue
    }
    $result = & (Join-Path $dir 'capture-client.ps1') -Exe $exe -Png $png 2>&1 | Out-String
    Add-Content $log $result
}
Set-Content (Join-Path $out 'done.flag') (Get-Date -Format 'o')
