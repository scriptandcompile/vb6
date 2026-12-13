---
title: Tauri hosts see control writes through flush_control_updates plus update_form
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-b5ad8bda
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/tauri_cmds.rs
  - projects/vb6interpret/src/tauri_html.rs
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6runtime/src/layout/model/container.rs
---

## Decided
- The playground and Tauri share `Interpreter::take_control_updates` but split at the host: the playground patches its live DOM, while Tauri renders from the vb6runtime LAYOUT MODEL, so writes must first be replayed there. The new IPC command `flush_control_updates(engineHandle, formHandle)` drains and replays onto the model, then the page re-renders with `update_form`; the page calls this after `run_project` (Form_Load) and after every `form_event`.
- `layout_apply::apply_control_updates` walks the LayoutNode tree by control name (case-insensitive), sets leaf caption/text/value, uses `LayoutLeaf::set_visible/set_enabled` (new vb6runtime setter), `Me` targets LayoutForm itself.
- `take_control_updates` must not emit TextBox `Value` alongside `Text` — they alias the same DOM/model slot, and the HashMap iteration order makes the last-wins non-deterministic (latent bug: stale seed 'init' could overwrite a fresh write).
## In the code:
- projects/vb6interpret/src/layout_apply.rs + tests/layout_apply.rs
- projects/vb6interpret/src/tauri_cmds.rs (flush_control_updates) + tauri_html.rs (re-render)
- projects/vb6runtime/src/layout/model/container.rs (set_visible/set_enabled)
