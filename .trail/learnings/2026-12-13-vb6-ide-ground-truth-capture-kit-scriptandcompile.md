---
title: "VB6 IDE ground-truth capture kit: what actually works on the VM"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-cbb49231
scope: repo
status: active
src: agent
touches:
  - projects/vb6harness/src/visual/screenshot.rs
---

The VM captures the form window, it does not screenshot the IDE design surface

Phase 4's ground truth (`golden/<test>/ide.png`) is now real: the corpus forms
are built as VB6 executables on the Windows VM and their form window is captured
with `PrintWindow(PW_CLIENTONLY | PW_RENDERFULLCONTENT)`, at 96 DPI. The kit is
`docs/vm-capture/` (build-forms.bat, capture-client.ps1, capture-forms.ps1,
schedule-capture.ps1) and it works — the committed goldens came from it.

Three things cost hours that the next person should not spend:

1. The capture must run in the *interactive console* session. Over SSH a process
   is on a non-interactive window station where a VB6 form never paints, so both
   `PrintWindow` and a `BitBlt` from the client DC come back blank.
   `schedule-capture.ps1` registers a scheduled task that runs as the console
   user with `-LogonType Interactive`; that is what makes the form paint.
2. `VB6.EXE /make <proj>.vbp` works fine over SSH, invoked directly from the ssh
   command line. The failures earlier were a *VB6 IDE process still holding the
   files* and a GUI error dialog blocking the session — the minimal
   `Type=Exe` / `Form=<stem>.frm` / `Startup=<stem>` `.vbp` (ANSI, CRLF) is
   correct and does build. A `.bat` run through `start /b` produced no output at
   all; read the build by piping `dir /b *.exe` after each `/make`.
3. The VB6 form window is `ThunderRT6FormDC`. `MainWindowHandle` is **not** set
   for a VB6 exe — enumerate the process's top-level windows and pick the
   `ThunderRT6FormDC` with a non-zero client rect.

Why the goldens are normalized to RGB on import: GDI's 32-bit DIB leaves the
alpha channel undefined. Imported as RGBA, every pixel compares as a
whole-image difference (the first comparison reported 93-100% of pixels).
`normalize_capture` drops alpha; the unit test is
`importing_an_ide_screenshot_drops_the_alpha_channel`.

The second IDE-only tolerance is per-channel, not per-pixel: Chromium resolves
the CSS `ButtonFace` system color to `#efefef` (239) where GDI's 3D face is
`(240, 240, 240)`. `IDE_PIXEL_CHANNEL_TOLERANCE = 2` absorbs that drift. Tier 3
stays byte-exact because both of its captures come from the same Chromium.

What the first comparison found (this is the point of the exercise):
`shape_line` is a real rendering gap. The IDE draws the `Shape` control's curve
and the `Line` control; both host renderers draw a box where the curve is and
draw no line at all. The mismatch is only ~2.6% of pixels because outlines are
thin — a passing percentage is not proof of a correct form. Read the
`results/<test>/ide-vs-tauri.png` diff images, not the number.
`nested_containers` mismatches at 57% and is worth a look next.
