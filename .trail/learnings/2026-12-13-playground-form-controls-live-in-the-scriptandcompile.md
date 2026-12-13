---
title: "Playground form controls live in the vb6-chrome wrapper, not the container"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-f7023192
scope: repo
status: active
src: agent
touches:
  - docs/vb6interpret/assets/js/playground/form-windows.js
  - docs/vb6interpret/playground.html
  - projects/vb6runtime/src/layout/form_chrome.rs
---

## Decided
- The WASM form renderer moves the rendered form DOM: `show_form_with_chrome`
  (via `create_form_chrome`) appends the form element into the chrome wrapper
  `#vb6-chrome-{formHandle}` (on `document.body`) and the playground container
  div is left EMPTY. Playground JS that looks up controls by id must query
  inside the chrome wrapper, not the container.
- `FormWindow` in the playground now receives `formHandle` as a constructor
  argument and `_attachBindings` resolves its query root as
  `document.getElementById('vb6-chrome-' + formHandle)`, falling back to the
  container when no wrapper exists.

## Tried and ruled out
- "Ok/Cancel clicks send nothing to the Output window" looked like a
  Rust/wasm dispatch bug. The Rust side (`form_event` -> `call_sub` ->
  `drain_output`) was verified correct. The real cause: after the chrome
  refactor, `_attachBindings` still searched the emptied container,
  `querySelector` returned null and `continue` silently skipped EVERY binding
  — no listeners attached, no console errors, clicks did nothing.

## Watch out for
- DOM nodes move: after `show_form_with_chrome` controls are NOT under the
  playground container anymore; grep/attach selectors against
  `#vb6-chrome-{handle}`. A null guard + silent `continue` turns a missed
  selector into an invisible dead click — check bindings actually attached.

## In the code:
- `docs/vb6interpret/assets/js/playground/form-windows.js` (`_attachBindings`)
- `projects/vb6runtime/src/layout/form_chrome.rs` (`create_form_chrome`, ~line 126)
