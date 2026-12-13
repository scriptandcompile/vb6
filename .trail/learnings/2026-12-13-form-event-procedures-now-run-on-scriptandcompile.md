---
title: Form event procedures now run on load and unload
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-5c123edb
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6interpret/src/interpreter/controls.rs
  - projects/vb6interpret/src/project/mod.rs
  - projects/vb6interpret/src/eval/mod.rs
  - projects/vb6interpret/src/exec/assignment.rs
  - projects/vb6interpret/src/wasm/project_parser.rs
  - projects/vb6interpret/src/tauri_cmds.rs
  - projects/vb6interpret/src/main.rs
  - docs/vb6interpret/assets/js/playground/form-windows.js
  - docs/vb6interpret/assets/js/playground/main.js
---

## Decided
- A form's event procedures are named with the literal `Form_` prefix regardless of the form's name, so `run_project`'s `StartupObject::Form` startup lookup now resolves `form_load` first (the old `{form_name}_load` shape stays only as a fallback).
- Both startup-object detections (vbp `LoadedProject::load` and wasm `detect_startup`) default to the first form when `Startup=` is empty — matching VB6. `StartupObject::None` now only happens for projects without forms.
- Event dispatch goes through `Interpreter::call_event_sub` (public wrapper `dispatch_form_event`): runtime-supplied parameters (`Form_Unload(Cancel As Integer)`, `KeyAscii`, ...) are filled with their type default instead of `push_frame` raising "Wrong number of calls".
- `Me` works: `interpreter/controls.rs::form_state` seeds the form's own properties into the snapshot under key `me`, and eval + assignment accept a `MeKeyword` member-access receiver, so `Me.Caption` reads/assigns like control member access.
- Playground fires `Form_Load` (empty startup now defaults to the first form; `runForm` renders the startup output) and `Form_Unload` (close button on the WASM chrome wrapper). Tauri fires `Form_Unload` from `WindowEvent::CloseRequested` via `tauri_cmds::fire_form_unload`.

## Supersedes
- The 2026-12-13 run-error learning's repro note ("`Form_Load` never found — use `cmdOK_Click` + `StartupObject::SubMain`") was a workaround for the broken startup lookup. It is fixed now; startup reaches form event procedures directly.

## Watch out for
- Playground DOM controls never reflect interpreter writes: `lblStatus.Caption = ...` updates the interpreter snapshot only, no playground re-render path exists (`update_form` is unused there) — visible proof is the Debug.Print output.
- Rust wasm changes do not reach the playground until the assets under docs/vb6interpret/assets/wasm/ are rebuilt with scripts/generate-playground.py.

## In the code:
- projects/vb6interpret/src/interpreter/mod.rs (startup branch, register_form_controls, dispatch_form_event)
- projects/vb6interpret/src/interpreter/controls.rs (form_state)
- projects/vb6interpret/src/project/mod.rs + src/wasm/project_parser.rs (default startup form)
- projects/vb6interpret/tests/form_events.rs
