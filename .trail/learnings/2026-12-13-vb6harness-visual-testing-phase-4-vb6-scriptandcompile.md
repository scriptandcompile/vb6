---
title: "vb6harness visual testing: Phase 4 VB6 IDE ground truth, host-independent"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-18300565
scope: repo
status: active
src: agent
touches:
  - projects/vb6harness/src/visual/screenshot.rs
  - projects/vb6harness/src/main.rs
  - plan.md
---

## Decided

The VB6 IDE ground truth (Phase 4) splits in two, and only the capture half is VM-only. The comparison half is host-independent and shipped: `visual run` pixel-diffs the committed `golden/<test>/ide.png` against the `tauri.png` / `wasm.png` goldens and writes `results/<test>/ide-vs-{tauri,wasm}.png`. No VM, no browser, no `screenshot` cargo feature — it reads PNGs already in the repo, so it runs in CI on any host. `visual update --ide-from <dir>` imports a directory of VM screenshots as the `ide.png` goldens.

The budget is deliberately loose: `IDE_MISMATCH_TOLERANCE` = 20% of pixels, versus Tier 3's 1%. GDI rasterizes fonts differently from Chromium, so a small percentage means "worth a look", not "broken". A ground-truth mismatch is advisory without `--strict`, and unlike Tier 3 noise it is a real signal when it does exceed the budget.

## Watch out

Nothing about the VM belongs in git: no host name, no Windows path, no SSH detail. `tests/visual/vm-capture/` is gitignored so the raw captures and their paths never land in a commit, and the import re-encodes each PNG because capture tools leave a `tEXt` chunk behind (capture timestamp, source path, machine name). Only pixels are committed. A test asserts that stripping.

An `ide.png` without the matching Tier 3 host goldens reports `no golden screenshot` rather than being skipped silently, and it is not a mismatch.

## Tried and ruled out

The plan's `cfg(windows)` GDI capture code is not written on purpose. It could only ever run on the VM, and the program that would drive it — the VB6 IDE opened on a given corpus form — is a VM-side project, not a repo-side one. Blind capture code that never runs on this host is how a broken path gets committed. The capture is done by hand for now (open the form at 96 DPI, screenshot the form's client area), and the size must match the host capture or the comparison reports a size mismatch instead of comparing the wrong region.
