# Builds one VB6 executable per visual form in this directory.
$ErrorActionPreference = 'Continue'
Set-Location $PSScriptRoot

$vbExe = 'C:\Program Files (x86)\Microsoft Visual Studio\VB98\VB6.EXE'

foreach ($stem in 'basic_label', 'checkboxes', 'comboboxes', 'command_button', 'control_states', 'labels', 'nested_containers', 'shape_line') {
    if (-not (Test-Path "$stem.exe")) {
        & $vbExe /make "$stem.vbp"
    }
}
Get-ChildItem -Name '*.exe'
