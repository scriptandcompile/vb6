---
title: VB6 rejects flat FontStrikethrough; .frm needs CRLF on the VM
author: ScriptAndCompile
date: 2026-12-14
branch: master
id: l-f3c7d4a2
scope: repo
status: active
src: agent
touches:
  - tests/visual/forms/labels.frm
---

Running docs/vm-capture end-to-end over SSH: 1) VB6 has NO flat FontStrikethrough control property — labels.exe died with 'The property name FontStrikethrough in lblStrike is invalid'; strikethrough persists ONLY inside BeginProperty Font {Name/Size/Charset/Weight/Underline/Italic/Strikethrough}EndProperty, matching the control's inherited font (MS Sans Serif 8 in the corpus). 2) VB6 refuses to LOAD an LF-only .frm — /make exits 1 with 'The file X.frm could not be loaded' (the .log beside the vbp names it). The repo stores .frm as LF; the VM copy must be CRLF. 3) VB6 /make is single-instance via DDE: a stale stuck VB6.EXE silently swallows every later /make. taskkill VB6.EXE first; poll for the exe file, don't trust /make's exit code. 4) labels ide-vs-host reports 'size mismatch: expected 820x493, captured 820x494' — one-pixel VM off-by-one, advisory only.
