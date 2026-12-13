---
title: Host UIs must sync user edits into the snapshot before events
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-d13c64f0
scope: repo
status: active
src: agent
touches:
  - docs/vb6interpret/assets/js/playground/form-windows.js
  - projects/vb6interpret/src/tauri_html.rs
  - projects/vb6interpret/src/tauri_cmds.rs
  - projects/vb6interpret/src/interpreter/controls.rs
---

## Decided
- The interpreter's control snapshot never hears the DOM. Both hosts (playground `_syncControlValues`, Tauri page `el[key]` handler) must push user-edited values into the snapshot **before** dispatching the event: TextBox/textarea → property `Text`, checkbox/radio toggle (inner input of a captioned `<label id=…>`) → property `Value`. Without the sync, `Text1_Change` bodies see the `.frm`-baked text and `chkX_Click` bodies see the stale `Value`.
- `CheckBox.Value` is numeric like VB6: `vbUnchecked=0`/`vbChecked=1`/`vbGrayed=2`. A `True`/`False` string makes `If chkX.Value = 1` silently false (evaluator coerces numeric strings fine: `"1" = 1 → True`). Seeding/sync use numerics; the layout *model* still speaks `"False"/"True"/"Grayed"` — `layout_apply` maps.
- Tauri caveat: after every event, `flush_control_updates` → `update_form` re-renders the whole page. Keep `updateForm` restoring `document.activeElement` (id) + caret, else typing through per-keystroke `Change` loses focus. The synced TextBox marks the control dirty, so the drain replays the typed text back onto the model and the re-render keeps it.
