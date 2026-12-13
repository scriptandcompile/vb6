---
title: ComboBox/ListBox list contents drain as one whole-list triple
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-d16fce95
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6interpret/src/layout_apply.rs
  - docs/vb6interpret/assets/js/playground/form-windows.js
  - projects/vb6interpret/tests/control_member_access.rs
---

## Decided
- `AddItem`/`Clear` mark the control dirty (like property writes). `take_control_updates` then emits for each dirty ComboBox/ListBox ONE extra triple: property `"list"`, value = the control's *final* whole list joined with newlines (empty list drains as the empty string). Hosts rebuild the rendered option list from scratch — no per-item deltas, and a second drain right after reports no changes.
- Tauri side: `layout_apply` writes the same triple onto `ComboBoxLayout::items`/`ListBoxLayout::items` (split on newlines) before `update_form` re-renders.
- Caveat: an item containing a newline splits wrong host-side; the join is a plain text contract.
