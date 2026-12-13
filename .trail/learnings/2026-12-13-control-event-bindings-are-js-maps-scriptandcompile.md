---
title: Control event bindings are JS Maps — read them with .get()
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-4d2dbaec
scope: repo
status: active
src: agent
touches:
  - docs/vb6interpret/assets/js/playground/form-windows.js
  - projects/vb6interpret/tests/form_events.rs
---

## Decided
- `get_form_procedures` serializes each binding via `serde_json::json!` → serde_wasm_bindgen hands JS a **Map**, not a plain object: `binding.get('control')` works, `binding.event` is `undefined`. `_attachBindings` chose the DOM event with `this._toDomEvent(binding.event)` → `map[undefined] || 'click'` fallback, so *every* control event bound to `click`: Click handlers passed by luck, while `Text1_Change` ran on click and never on typing. Read the local `event` (from `binding.get`) instead.
- Not the same shape in Tauri: `form_event_bindings` returns a struct (plain JSON object), so `binding.control`/`binding.event` there are correct. Check the serialization when touching either wiring.
- Symptom signature: a `Change`/`KeyPress`/`LostFocus` handler fires on click and not on its own event — that means the fallback, not the VB6 binding lookup.
