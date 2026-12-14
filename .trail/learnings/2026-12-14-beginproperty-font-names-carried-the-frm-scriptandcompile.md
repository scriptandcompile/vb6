---
title: BeginProperty Font names carried the frm quotes into CSS font-family
author: ScriptAndCompile
date: 2026-12-14
branch: master
id: l-72988ff3
scope: repo
status: active
src: agent
touches:
  - projects/vb6parse/src/files/common/property_group_conversions.rs
---

BeginProperty Font groups store property values as raw source text: CST keeps Name = "Verdana" with quotes for source fidelity. TryFrom<&PropertyGroup> for Font now strips the surrounding quotes (2026-12-14), because the font NAME reaches CSS as font-family: <name> and "Verdana"-with-quotes rendered as font-family: ""Verdana"" (font never applied). Fix at the conversion, not in parse_property_direct — other group values (.frx references) must keep their quoting. From<&Font> re-quotes so round-trips match the source form. The 49 characterization snapshots now store plain names. Do NOT re-introduce quoting into Font.name.
