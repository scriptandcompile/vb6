//! Shape control rendering.
//!
//! Renders as `<div class="vb6-shape">` with optional border-radius.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
use crate::layout::model::LayoutLeaf;

/// Render a Shape control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    style: &str,
    border_radius: Option<f32>,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    let mut s = style.to_string();
    if let Some(radius) = border_radius {
        if !s.is_empty() {
            s.push_str(&format!("; border-radius: {radius}px"));
        } else {
            s.push_str(&format!("border-radius: {radius}px"));
        }
    }
    let leaf = LayoutLeaf {
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };
    format!(
        r#"<div id="{}" class="vb6-shape" style="{}"{}{}></div>"#,
        html_escape(name),
        html_escape(&s),
        title_attr(&leaf),
        tabindex_attr(&leaf)
    )
}
