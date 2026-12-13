---
title: "Control method calls dispatch through the snapshot, not the procedure lookup"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-5300be93
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/exec/call.rs
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6interpret/src/interpreter/controls.rs
  - docs/vb6interpret/assets/js/playground/main.js
---

## Decided
- A dotted call statement (`cboItems.AddItem "Item 1"`) whose receiver names a form control now dispatches through `Interpreter::call_control_method` (exec_call checks the period split, then `is_form_control`), NOT the procedure name lookup. Before this the miss fell through to error 35 `Sub or Function not defined` — which looked like the enclosing procedure was broken (the reported line is correct; the playground highlight was the other reason the report seemed off: `runForm` early-returned on error without highlighting `debug.current_line`).
- Only `ComboBox`/`ListBox` have list operations: `AddItem`/`Clear` mutate the new `ControlState::list`, `ListCount` is derived from it in `control_property` (not stored in `props`, so it never drains as a control update). An unsupported method on a control errors 438 naming the control kind (matches the member-access read path).
