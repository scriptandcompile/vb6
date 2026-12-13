---
title: Form control member access works; DOM sync via set_control_value
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-2945f1de
scope: repo
status: active
src: agent
touches:
  - docs/vb6interpret/assets/js/playground/form-windows.js
  - docs/vb6interpret/assets/js/playground/main.js
  - docs/vb6interpret/assets/wasm/vb6interpret.d.ts
  - docs/vb6interpret/assets/wasm/vb6interpret.js
  - docs/vb6interpret/assets/wasm/vb6interpret_bg.wasm
  - docs/vb6interpret/assets/wasm/vb6interpret_bg.wasm.d.ts
  - docs/vb6interpret/playground.html
  - projects/vb6interpret/src/eval/mod.rs
  - projects/vb6interpret/src/exec/assignment.rs
  - projects/vb6interpret/src/interpreter/mod.rs
---

## Decided
- `Text1.Text` now works in the interpreter: `run_project` snapshots every control from the form file's parsed `Begin … End` block into `Interpreter::controls` (interpreter/controls.rs); member access (eval) and Let-assignment (exec/assignment.rs) read/write that snapshot. Common properties per kind: Text/Value, Caption, Enabled, Visible, Left/Top/Width/Height, Tag/Index. Unknown property on a known control raises 438 with the VB type name.
- Member access in the CST is `MemberAccessExpression -> [Identifier, PeriodOperator, member-token]` — the receiver is a BARE `Identifier` token, not wrapped in `IdentifierExpression`. That's why the old "Object member access is not supported yet" error became "Unsupported expression node: Identifier": the mx optional-member (`?.`) version evaluates the receiver first.
- Playground DOM values reach the snapshot via wasm export `set_control_value(state_handle, control, property, value)`; form-windows.js pushes text inputs before dispatching any event.

## Tried and ruled out
- Rust gotcha hit twice: a `\` line-continuation inside a string literal swallows the NEXT line's leading whitespace. In the vb6interpret tests' `\n\`-built .frm sources the VB body lines have NO indentation — so `str::replace`/asserts must not include leading spaces in patterns. (Debug.Print-visible lines etc.)

## In the code:
- `projects/vb6interpret/src/interpreter/controls.rs`
- `projects/vb6interpret/src/eval/mod.rs` (eval_member_access)
- `projects/vb6interpret/src/exec/assignment.rs` (MemberAccessExpression arm)
- `projects/vb6interpret/tests/control_member_access.rs`
