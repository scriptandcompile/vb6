---
title: Control properties now round-trip between the interpreter snapshot and the rendered form
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-ff99f561
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6interpret/src/wasm/exec_bridge.rs
  - docs/vb6interpret/assets/js/playground/form-windows.js
  - docs/vb6interpret/assets/js/playground/main.js
  - projects/vb6interpret/tests/control_member_access.rs
---

## Decided
- Program writes to control properties (`lblStatus.Caption = ...`, in `Form_Load` or a click handler) reach the visible playground form through `Interpreter::take_control_updates`: `set_control_property` marks the control dirty, the WASM export `take_control_updates(state_handle)` drains (`control`, `property`, `value`) triples, and `form-windows.js` maps them onto the rendered DOM (caption -> textContent, checkbox caption -> its `<span>`, text/value -> `input.value`, enabled/visible -> disabled/style.display).
- The drain runs twice: right after `showForm` (covers writes made during `run_project`'s `Form_Load`, before the DOM existed) and after every event dispatch. `Me.Caption` has no id-matching DOM element, so those writes stay a no-op in the DOM patch.
- Element lookup is case-insensitive by lowercased id because the interpreter keys controls lowercased while the renderer keeps the `.frm` casing.
## In the code:
- projects/vb6interpret/src/interpreter/mod.rs (dirty_controls + take_control_updates)
- projects/vb6interpret/src/wasm/exec_bridge.rs (take_control_updates export)
- docs/vb6interpret/assets/js/playground/form-windows.js (pullControlUpdates/_setDomProperty)
