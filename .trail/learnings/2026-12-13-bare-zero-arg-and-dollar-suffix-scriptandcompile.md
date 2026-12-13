---
title: Bare zero-arg and dollar-suffix builtins call through the builtins registry
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-cda3282e
scope: repo
status: active
src: agent
touches:
  - projects/vb6interpret/src/program.rs
  - projects/vb6interpret/src/eval/mod.rs
  - projects/vb6interpret/src/builtins/mod.rs
---

## Decided
- A bare parenthesis-less reference to a zero-argument builtin (`Time`, `Date`, `Now`, `Timer`, `Command`, ...) is a call, not an undeclared variable: `eval_identifier` consults `builtins::is_zero_arg_builtin` (min_args == 0) before the Empty fallback.
- The lexer splits keyword-rooted string-suffix calls — `Time$` lexes as TimeKeyword + DollarSign — and vb6parse's `at_keyword_dollar` merge list does not include TimeKeyword. `program::identifier_name` folds a `DollarSign` sibling into the name so `Time$` resolves to the registered `time$` builtin (HH:MM:SS string), distinct from `Time` (Date variant, epoch date when concatenated).

## In the code:
- projects/vb6interpret/src/program.rs (identifier_name folds $)
- projects/vb6interpret/src/eval/mod.rs (zero-arg builtin fallback)
- projects/vb6interpret/src/builtins/mod.rs (is_zero_arg_builtin)
- projects/vb6interpret/tests/bare_zero_arg_builtins.rs
