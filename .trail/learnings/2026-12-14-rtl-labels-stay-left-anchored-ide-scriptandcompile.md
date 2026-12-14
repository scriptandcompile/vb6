---
title: RTL labels stay left-anchored; ide recapture after corpus tweaks
author: ScriptAndCompile
date: 2026-12-14
branch: master
id: l-28026405
scope: repo
status: active
src: agent
touches:
  - projects/vb6runtime/src/layout/controls/label.rs
---

VB6 RightToLeft flips READING ORDER only — the caption stays pinned to the control's left edge, matching the VM ide.png (lblRtl spans x 421..516). CSS direction:rtl alone moves the paragraph start side right (wasm png spanned 718..810). Fix in label.rs: after the default-diff strips text-align (identical to the left-anchored default), pin text-align: left back for RTL before emitting; explicit TextAlign right/center still passes through. Second mistake: the first labels ide.png was captured from an exe built before the Size 8/MS Sans Serif corpus tweak, so its lblStrike font disagreed with the corpus — rebuild the VM exe from the CURRENT labels.frm whenever the corpus moves, then re-capture. ide-vs-wasm for labels remains advisory: VM client 493 vs host 494 px (1-pixel rounding, form height).
