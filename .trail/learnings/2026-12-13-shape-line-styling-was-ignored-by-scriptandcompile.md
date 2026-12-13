---
title: "Shape/Line styling was ignored by the layout pipeline: default-diff bug and Chromium 0x0 SVG"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-3c0b58c9
scope: repo
status: active
src: agent
touches:
  - projects/vb6runtime/src/layout/controls/line.rs
  - projects/vb6runtime/src/layout/controls/shape.rs
  - projects/vb6runtime/src/layout/converter.rs
  - projects/vb6runtime/src/layout/css.rs
  - projects/vb6runtime/src/layout/css/vb6.css
  - projects/vb6runtime/src/layout/model/style.rs
  - projects/vb6runtime/src/layout/renderer/controls/line.rs
  - projects/vb6runtime/src/layout/renderer/controls/mod.rs
  - projects/vb6runtime/src/layout/renderer/controls/shape.rs
  - tests/visual/golden/shape_line/tauri.html
---

Why every Shape rendered as a plain rectangle and every Line vanished in the
wasm/tauri hosts (two independent root causes):

1. LayoutStyle::default_shape/default_line rebuilt the defaults from the
control's OWN properties (props.border_width etc.), so build_shape_style's
diff_against(defaults) matched field-for-field and zeroed out EVERYTHING —
border, fill, border-radius. A bare Shape/Line must produce the VB6 system
defaults from ShapeProperties::default()/LineProperties::default(), not from
the instance. The old unit tests in layout/controls/{shape,line}.rs encoded
the buggy behavior ("all zeroed by diff_against") and had to be rewritten.

2. Chromium (verified on the harness's chromium-1254 AND Google Chrome 159,
with getComputedStyle confirming overflow: visible applied to a genuine 0x0
element) paints NOTHING from a zero-size outermost <svg> viewport —
`overflow: visible` on the svg root only un-clips a NON-zero viewport's
spilling content (a 1px-tall viewport paints a stroke-width-2 line straddling
it). So a horizontal Line's height:0 box can never draw. The Line renderer
therefore clamps the SVG viewport to the stroke width — growing down/right
from the bbox top-left like GDI thick lines — and the clamp is a RENDERING
detail only: the converter keeps the pure geometric bbox (left/top never
move in the layout output; the user insisted on that correction). The clamp
edits only the svg's emitted width/height CSS declarations, whose format
({:.1}px from css.rs) the renderer reproduces.

Also learned: border_radius sentinels (css.rs serializes non-finite as
`border-radius: 50%`, never `inf`): INFINITY = Oval (ellipse stretched to
the box, exact at 50%); NEG_INFINITY = Circle — VB6's Circle is
aspect-locked (true circle, diameter min(w,h), centered in the box, GDI
ground-truth from ide.png), so the renderer narrows the CSS box to the
centered square AND subtracts 2×border-width for the content-box border.
Line color/width/coords are SVG geometry for the renderer — they must NOT
leak into style_to_css as `line-*` declarations (invalid CSS dead weight,
and they hid the real bug from golden HTML).

Tier-3 goldens: regenerate PNGs with `cargo run --features screenshot -p
vb6harness -- visual update shape_line --screenshot`; the `visual run` IDE
pixel numbers compare on-disk PNGs, so stale PNGs silently keep old numbers.
