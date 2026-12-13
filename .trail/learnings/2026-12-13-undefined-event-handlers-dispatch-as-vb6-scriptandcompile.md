---
title: Undefined event handlers dispatch as VB6 no-ops
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-b82431d9
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6interpret/src/wasm/exec_bridge.rs
  - projects/vb6interpret/src/tauri_cmds.rs
  - projects/vb6interpret/tests/form_events.rs
---

## Decided
- Hosts wire every event unconditionally (form close button fires `Form_Unload`, DOM bindings fire control events) without knowing whether a handler body exists. VB6's semantics for a **not defined** event procedure: the dispatch simply does nothing — closing a form without `Form_Unload` prints nothing and must not raise `Sub or Function not defined (Error 35)`.
- That guard lives in the public host entry `dispatch_form_event` (missing procedure → `Ok(())` no-op); `call_event_sub` keeps reporting missing procedures because *direct* calls in program code still must error. Both host bridges (wasm `form_event`, Tauri `form_event`) dispatch through `dispatch_form_event`.
