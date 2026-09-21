//! OptionButton (radio button) control rendering.
//!
//! Renders as `<input type="radio" class="vb6-optionbutton">`.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
use crate::layout::model::LayoutLeaf;

/// Render an OptionButton control to HTML.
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
    let leaf = LayoutLeaf {
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };
    // Radio buttons are grouped by their container (form or frame)
    // so selecting one clears the others in the same group.
    let group = name; // group name defaults to the control name
    format!(
        r#"<input id="{}" class="vb6-optionbutton" type="radio" name="{}" {} style="{}"{}{}{}>"#,
        html_escape(name),
        html_escape(group),
        if checked { "checked" } else { "" },
        html_escape(style),
        disabled,
        title_attr(&leaf),
        tabindex_attr(&leaf)
    )
}
