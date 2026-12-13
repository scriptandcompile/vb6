---
title: "VB6 engine ground truth: Windows VM, not Wine"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-9d6d7fdb
scope: repo
status: active
src: agent
touches:
  - projects/vb6harness/src/engines/vb6.rs
  - plan.md
---

The VB6 ground-truth engine runs on a Windows VM that has the VB6 IDE installed — drive it natively, gated compile-time with cfg(windows) (compile_command/run_command in vb6harness's engines/vb6.rs), not through Wine. The user steered this mid-session: we have a Windows VM with the VB6 IDE, use it with a cfg windows restriction instead of Wine. Wine stays only as the fallback path on non-Windows hosts. Phase 4 screenshots should likewise capture on the VM once (native GDI) and compare from any host.
