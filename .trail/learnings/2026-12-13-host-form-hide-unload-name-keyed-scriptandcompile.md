---
title: "Host form hide/unload: name-keyed snapshots, Form_Unload first"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-813577b4
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6interpret/src/tauri_engine.rs
---

## Decided
- A form's own state snapshot is now seeded twice: under `me` AND under the
  form's name. `Interpreter::form_self_keys` maps a loaded form name to the
  snapshot key holding its state, so hosts can address forms:
  `hide_form("Form1")` / `unload_form("Form1")` (VB6 `FormX.Hide`,
  `Unload FormX`) write `Visible=False` through both copies, and the drained
  updates show up as `me`/`visible` which `layout_apply` already honours.
- `unload_form` dispatches `Form_Unload` BEFORE hiding (missing handler is a
  silent no-op, matching the close button), then removes the name from
  `form_self_keys` so later hide/unload of that form reports `false`.
- `call_control_method` grew `Hide`/`Show` arms for `type_name == "Form"`
  (`Form1.Hide` now routes through the dotted-receiver control-method path,
  not the 35 name lookup), and flips the `me` copy in lockstep so
  `Me.Visible` follows `Form1.Hide`.
- Tauri's `HideForm`/`UnloadForm` commands are now handled on the background
  engine thread (respond `TauriResponse::FormHidden`/`FormUnloaded`) and on
  the direct `TauriEngineHandle::send_command` path — closes the old TODO.

## Watch out
- `Form_Unload(Cancel)` still cannot abort an unload: event parameters arrive
  by value, so a `Cancel = 1` the handler assigns is dropped.
- There is still only ONE `me` snapshot (the last form registered wins); the
  per-name copy is the real state for other forms.
- The Tauri app still discards `TauriEngine::spawn`'s response receiver and no
  frontend sends `HideForm`/`UnloadForm` yet — the close-button `Form_Unload`
  stays wired in main.rs's `on_window_event`.

## In the code:
- projects/vb6interpret/src/interpreter/mod.rs (`form_self_keys`,
  `hide_form`/`unload_form`/`set_form_visible`, `call_control_method` Form arm)
- projects/vb6interpret/src/tauri_engine.rs (background-loop arms,
  `send_command` arms, `FormHidden`/`FormUnloaded` responses)
- projects/vb6interpret/tests/form_lifecycle.rs
