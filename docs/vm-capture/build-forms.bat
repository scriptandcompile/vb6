@echo off
REM Builds one VB6 executable per visual form in this directory.
cd /d "%~dp0"
setlocal
set "VBEXE=C:\Program Files (x86)\Microsoft Visual Studio\VB98\VB6.EXE"
for %%f in (basic_label command_button control_states labels nested_containers shape_line) do (
  if not exist %%f.exe "%VBEXE%" /make %%f.vbp
)
dir /b *.exe
