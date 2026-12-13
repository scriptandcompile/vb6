---
title: Controls nested in Frame/PictureBox must seed recursively
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-05ecf240
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6interpret/tests/control_member_access.rs
---

## Decided
- `register_form_controls` only iterated the form's TOP-LEVEL controls; controls nested in a `Begin VB.Frame`/`PictureBox` block missed the snapshot. Member access then falls through to bare-identifier eval and surfaces as `Unsupported expression node: Identifier` (error 5) on a line that looks valid, e.g. `If chkOption1.Value = 1 Then` in a click handler — the error gives no hint that the control was not seeded. VB6 addresses nested controls by bare name, so seeding must recurse via `Control::children()` (Frame/PictureBox hold their children).
