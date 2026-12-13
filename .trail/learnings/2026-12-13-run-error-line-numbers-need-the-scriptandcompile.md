---
title: Run-error line numbers need the file line offset baked into procedures
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-bb616958
scope: repo
status: active
src: agent
touches:
  - docs/vb6interpret/assets/wasm/package.json
  - docs/vb6interpret/assets/wasm/vb6interpret.d.ts
  - docs/vb6interpret/assets/wasm/vb6interpret.js
  - docs/vb6interpret/assets/wasm/vb6interpret_bg.wasm
  - docs/vb6interpret/assets/wasm/vb6interpret_bg.wasm.d.ts
  - projects/vb6interpret/src/interpreter/mod.rs
  - projects/vb6interpret/src/program.rs
  - projects/vb6interpret/src/wasm/exec_bridge.rs
  - projects/vb6semantic/src/wasm.rs
---

## Decided
- `RunError.line` is the interpreter's `current_stmt_line`, and procedure lines from `build_program` are CST-relative — the file CST omits the leading header lines (module `Attribute` lines, form `Begin ... End` blocks), tracked by the parse-side `line_offset` field.
- In `run_project`, each merged `Program` gets `offset_procedure_lines(parsed.line_offset)` (new helper on `Program`), so procedure `line`/`end_line` become absolute and every error inside a procedure reports the true file line. `source_line_offset` stays 0 in that path; module-level roots start at `1 + line_offset`.
- Module mode (`run_module`, used by `interpret_vb6_code`) keeps the old `source_line_offset` mechanism — don't shift there too, that would double-count.

## Tried and ruled out
- Playground symptom "error highlights line 2 instead of line 44": first reproduction thought `Form1_Load` was the procedure to call, but .frm sources name form event procedures `Form_Load` literally — `run_project`'s `{form_name}_load` startup lookup never finds it. Use `cmdOK_Click` + `StartupObject::SubMain` to reach a form procedure, like the playground click path does.
- Repro test: `projects/vb6interpret/tests/form_error_line.rs` asserts `error.line == Some(10)` for a failing `Debug.Print` on file line 10 of a form.

## Watch out for
- The wasm playground build (scripts/generate-playground.py) was already broken on master before this fix: `vb6semantic/src/wasm.rs` match missed the new `SemanticError::UnsupportedFeature` arm, and vb6interpret `exec_bridge` Flow match missed `Flow::ContinueFor`/`Flow::ContinueDo`. Rust fixes don't reach the playground until the wasm assets under `docs/vb6interpret/assets/wasm/` are rebuilt and committed.

## In the code:
- `projects/vb6interpret/src/interpreter/mod.rs` (`run_project` merge loops)
- `projects/vb6interpret/src/program.rs` (`Program::offset_procedure_lines`)
- `projects/vb6interpret/tests/form_error_line.rs`
