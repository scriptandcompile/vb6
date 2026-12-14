---
title: Disabled labels swap ForeColor for the system gray text
author: ScriptAndCompile
date: 2026-12-14
branch: master
id: l-6227e352
scope: repo
status: active
src: agent
touches:
  - projects/vb6runtime/src/layout/controls/label.rs
---

VB6 ignores a Label's ForeColor when Enabled=False: the VM ide.png shows lblDisabled AND lblDisabledRed both painted in the system disabled-text color (darkest pixel 109,109,109; COLOR_GRAYTEXT-ish), while enabled labels hit true black (0,0,0). Host fix: build_label_style swaps color to CssColor::Rgb(109,109,109) when props.enabled==Disabled, and LayoutLeaf::style_enabled() (used by the tauri/wasm/headless style_attr call sites and web_sys EnabledChanged) lets labels opt out of the generic 'opacity: 0.5' disabled override — other controls keep the opacity approximation. mod.rs test 'visibility_and_enabled_always_inline' now asserts the label gray color instead of opacity. Corpus caption 'Disabled still keeps red ink' was a lie and is now 'Disabled red ink turns gray' — that changes the drawn text, so labels.exe was rebuilt on the VM and ide.png re-captured (rebuild+recapture whenever a caption moves!).
