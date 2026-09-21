//! CheckBox control rendering.
//!
//! Renders as `<input type="checkbox" class="vb6-checkbox">`.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
use crate::layout::model::LayoutLeaf;

/// Render a CheckBox control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    style: &str,
    value: &str,
    enabled: bool,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    let disabled = if enabled { "" } else { " disabled" };
    let checked = value == "True";
    let grayed_style = if value == "Grayed" {
        " opacity: 0.5"
    } else {
        ""
    };
    let leaf = LayoutLeaf {
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };
    format!(
        r#"<input id="{}" class="vb6-checkbox" type="checkbox" {} style="{}{}"{}{}{}>"#,
        html_escape(name),
        if checked { "checked" } else { "" },
        html_escape(style),
        html_escape(grayed_style),
        disabled,
        title_attr(&leaf),
        tabindex_attr(&leaf)
    )
}
