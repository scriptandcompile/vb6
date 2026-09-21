//! ScrollBar control rendering.
//!
//! Renders as `<input type="range" class="vb6-hscrollbar">` or `vb6-vscrollbar`.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
use crate::layout::model::LayoutLeaf;

/// Render a ScrollBar control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    css_class: &str,
    style: &str,
    value: &str,
    min: i32,
    max: i32,
    step: i32,
    enabled: bool,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    let disabled = if enabled { "" } else { " disabled" };
    let step_attr = if step != 1 {
        format!(" step=\"{}\"", step)
    } else {
        String::new()
    };
    let leaf = LayoutLeaf {
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };
    format!(
        r#"<input id="{}" class="vb6-{}" type="range" value="{}" min="{}" max="{}"{} style="{}"{}{}{}>"#,
        html_escape(name),
        html_escape(css_class),
        html_escape(value),
        min,
        max,
        step_attr,
        html_escape(style),
        disabled,
        title_attr(&leaf),
        tabindex_attr(&leaf)
    )
}
