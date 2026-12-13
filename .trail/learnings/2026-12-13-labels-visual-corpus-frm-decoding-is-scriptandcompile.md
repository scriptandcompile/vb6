---
title: "Labels visual corpus: .frm decoding is Windows-1252 and BeginProperty Font bakes quoted names"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-f0ee8116
scope: repo
status: active
src: agent
touches:
  - docs/vm-capture/README.md
  - docs/vm-capture/build-forms.bat
  - docs/vm-capture/capture-forms.ps1
  - projects/vb6parse/src/language/controls/label.rs
  - projects/vb6runtime/src/layout/controls/label.rs
---

labels.frm (tests/visual/forms) samples 30 label options for the visual
tier. Things the code can't tell the next person:

1. vb6parse decodes every .frm byte stream as WINDOWS_1252 via encoding_rs
(source_file.rs). Non-ASCII captions must be CP1252 bytes — a UTF-8 encoded
.frm renders every accent as mojibake (C3A9 -> "Ã©"). labels.frm is CP1252;
write new forms with `iconv -f UTF-8 -t WINDOWS-1252`.

2. vb6parse's flat Font* properties (FontName/FontSize/FontBold/FontItalic/
FontUnderline, and FontStrikethrough added with this session) apply on top of
the default Font — easy for corpora. The REAL VB6 serialization (BeginProperty
Font {GUID}) goes through Font::try_from(&PropertyGroup) where `Name = "Arial"`
keeps its quotes: Font.name literally becomes "\"Arial\"" in the 49
characterization snapshots. That flows into CSS as `font-family: ""Verdana""` —
a live rendering bug deliberately NOT sampled yet; fix it in vb6parse and
regenerate snapshots first.

3. vb6runtime maps font flags to text-decoration only for labels now
(underline, line-through, "underline line-through"); other controls ignore
strikethrough.

4. Pre-existing and systemic: every form's tauri golden wraps children in a
`<div class="vb6-form" ...>` while the wasm golden does not — so "renderer
parity: DIVERGED" (~4 normalized lines, more when many children) is normal
noise for every form, not new breakage. The label divs themselves are
byte-identical across hosts.

5. ide.png for new forms comes from the Windows VM: add the stem to
docs/vm-capture/build-forms.bat + capture-forms.ps1, capture there, copy PNGs
into tests/visual/vm-capture/, then `visual update --ide-from`. Until then
`visual run` prints "No golden IDE screenshot for <form>" — advisory, gates
stay green.
