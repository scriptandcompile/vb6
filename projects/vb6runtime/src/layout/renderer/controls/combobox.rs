//! ComboBox control rendering.
//!
//! Renders as `<select class="vb6-combobox">` with option elements.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
use crate::layout::model::LayoutLeaf;

/// Render a ComboBox control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    style: &str,
    enabled: bool,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
    is_readonly: bool,
    items: &[String],
) -> String {
    let disabled = if enabled { "" } else { " disabled" };
    let readonly_attr = if is_readonly { " disabled" } else { "" };
    let mut options = String::new();
    for item in items {
        let escaped_item = html_escape(item);
        options.push_str(&format!(r#"<option>{}</option>"#, escaped_item));
    }
    let leaf = LayoutLeaf {
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };
    format!(
        r#"<select id="{}" class="vb6-combobox" style="{}"{}{}{}{}>{}</select>"#,
        html_escape(name),
        html_escape(style),
        disabled,
        readonly_attr,
        title_attr(&leaf),
        tabindex_attr(&leaf),
        options
    )
}
