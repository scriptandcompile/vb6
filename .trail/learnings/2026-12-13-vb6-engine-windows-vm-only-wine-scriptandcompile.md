---
title: "VB6 engine: Windows VM only — Wine removed entirely"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-9be87473
scope: repo
status: active
replaces: l-9d6d7fdb
src: agent
touches:
  - projects/vb6harness/src/engines/vb6.rs
  - projects/vb6harness/README.md
  - plan.md
---

No Wine anywhere in vb6harness anymore: the VB6 IDE on the Windows VM is the golden standard and Wine's known irregularities must not creep into goldens. engines/vb6.rs runs only natively (its whole compile/run flow, startup module, vbp scaffolding and run_with_timeout in engines/mod.rs are cfg(windows)); on non-Windows hosts the engine returns EngineRun::Skipped. The user ordered this mid-session and asked for Wine mentions removed from plan and code, so even 'no Wine' comments should avoid naming it. Phase 4 screenshots capture on the VM once (native GDI) and compare from any host.
