---
title: Checkbox/OptionButton Click listeners bind to the inner input
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-478a9d13
scope: repo
status: active
src: agent
touches:
  - docs/vb6interpret/assets/js/playground/form-windows.js
  - projects/vb6interpret/src/tauri_html.rs
---

## Decided
- Captioned CheckBox/OptionButton render as `<label id="chkOption1">…<input type=checkbox>…</label>` (vb6runtime layout renderers). A click on the caption or label padding produces the bubbling click *and* a click the browser forwards to the inner input — a listener bound on the label fires **twice per user click**, running every `chkX_Click` body twice (duplicated Debug.Print output). The event wiring binds the inner `input[type=checkbox]/[type=radio]` instead: real clicks and caption-forwards both land there exactly once.
- This affects both host wirings: playground `form-windows.js _attachBindings` and the embedded Tauri page (`tauri_html.rs` `el[key]` handlers) — fix one, check the other.
