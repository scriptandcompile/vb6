---
title: vb6harness visual testing (Phase 1 Tier 1)
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-697cd13e
scope: repo
status: active
src: agent
---

Visual tests are plain VB6 .frm files under tests/visual/forms — do NOT invent a .spec mini-language or harness-side form generator for them: the repo already parses .frm (vb6parse::FormFile::parse) and loads it (vb6runtime::layout::load_form), and the user rejected a bespoke spec format mid-session. Each form is rendered twice with its own load_form handle (layout::render mutates stored render state, so sharing one handle between engines corrupts it).

HeadlessRenderer and TauriRenderer are not byte-identical: TauriRenderer wraps the form in a <div class="vb6-form"> and HeadlessRenderer omits it, but the inside HTML is byte-equal. The visual harness therefore commits per-engine goldens (tests/visual/golden/<form>/{tauri,wasm}.html) and compares golden-vs-golden per engine; the cross-renderer diff is reported as a diagnostic, and only `visual run --strict` fails on it. Golden drift, not parity, is the CI gate (visual_golden_matches_forms in main.rs).

Gotcha: walkdir's filter_entry also applies to the walk root, so filter_entry(|e| !e.file_type().is_dir()) prunes the root directory and the whole walk yields nothing — discover() must not filter directories that way.
