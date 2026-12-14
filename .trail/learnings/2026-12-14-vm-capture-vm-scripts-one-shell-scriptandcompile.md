---
title: "vm-capture VM scripts: one shell style — PowerShell"
author: ScriptAndCompile
date: 2026-12-14
branch: master
id: l-bcc2d6ba
scope: repo
status: active
src: agent
---

docs/vm-capture scripts run on the Windows VM, but the user wants exactly one shell style there: PowerShell. build-forms.bat was rewritten as build-forms.ps1 (2026-12-13) so capture-forms.ps1, schedule-capture.ps1, capture-client.ps1 and build-forms.ps1 are all .ps1 — do NOT add new .bat/.cmd scripts to docs/vm-capture; the README workflow names stay the same because the stem kept its name.
