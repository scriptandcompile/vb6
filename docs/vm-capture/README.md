# Capturing the VB6 IDE ground truth on the Windows VM

These scripts run **on the VM**, not in the repository's build. They build each
visual-test form as a VB6 executable and capture the form's client area, so the
resulting `ide.png` goldens come from the real VB6 runtime.

Nothing in this directory is personal: no host name, path, or key. The SSH host
alias is supplied on the command line.

## On the VM

1. Copy this directory and the five forms to one folder, e.g.
   `C:\<workdir>\vb6-visual-capture`.
2. Build the forms: `build-forms.bat` runs
   `"C:\Program Files (x86)\Microsoft Visual Studio\VB98\VB6.EXE" /make <form>.vbp`
   for each form. A VB6 IDE process left open from an earlier attempt holds the
   files and makes `/make` fail.
3. Capture: `schedule-capture.ps1` schedules `capture-forms.ps1` in the console
   (interactive) session, where a VB6 form window actually paints, and waits for
   `out\capture.log`. Running the capture over the SSH non-interactive window
   station yields a blank window.
4. Copy `out\*.png` back to the host.

## On the host

Put the PNGs in `tests/visual/vm-capture/` (untracked) and import them:

```
cargo run -p vb6harness -- visual update --ide-from tests/visual/vm-capture
cargo run -p vb6harness -- visual run
```

`visual update` re-encodes the PNGs: capture metadata and the undefined GDI
alpha channel never reach git.
