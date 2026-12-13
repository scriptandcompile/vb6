//! Line (SVG) control rendering.
//!
//! Renders as `<svg class="vb6-line">` with a `<line>` element. The SVG
//! viewport is placed at the line's bounding box, so the `<line>` endpoints
//! are viewport-local. No `viewBox` is emitted: a zero-size `viewBox` disables
//! rendering entirely. The viewport itself never collapses to zero — Chromium
//! paints nothing from a zero-size viewport even with `overflow: visible`, so
//! the caller clamps it up to the stroke width. Diagonal strokes that spill
//! past the viewport are unclipped by `.vb6-line { overflow: visible }`.

use crate::layout::model::LayoutStyle;
use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};

/// Render a Line control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    style: &str,
    width: f32,
    height: f32,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    color: &str,
    line_width: f32,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    format!(
        r#"<svg id="{}" class="vb6-line" style="{}" width="{}" height="{}"{}{}><line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="{}" /></svg>"#,
        html_escape(name),
        html_escape(style),
        width,
        height,
        title_attr(tooltip),
        tabindex_attr(tabindex),
        x1,
        y1,
        x2,
        y2,
        color,
        line_width
    )
}

/// Build the line color CSS string from LayoutStyle.
#[must_use]
pub fn line_color_css(style: &LayoutStyle) -> String {
    style
        .line_color
        .as_ref()
        .map(|c| c.to_css_string())
        .unwrap_or_else(|| "rgb(0, 0, 0)".to_string())
}
