//! ListBox control rendering.
//!
//! Standard mode: `<select class="vb6-listbox">`
//! Checkbox mode: `<div class="vb6-listbox vb6-listbox-checkbox">` with checkbox inputs.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
use crate::layout::model::LayoutLeaf;

/// Render a ListBox control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    style: &str,
    enabled: bool,
    is_checkbox: bool,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
    items: &[String],
) -> String {
    let leaf = LayoutLeaf {
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };
    if is_checkbox {
        let disabled_attr = if !enabled { " disabled" } else { "" };
        let mut item_html = String::new();
        for (i, item) in items.iter().enumerate() {
            let escaped_item = html_escape(item);
            item_html.push_str(&format!(
                r#"<label><input type="checkbox" id="{}_item{}"{}>{}</input> {}</label>"#,
                html_escape(name),
                i,
                disabled_attr,
                escaped_item,
                escaped_item
            ));
        }
        format!(
            r#"<div id="{}" class="vb6-listbox vb6-listbox-checkbox" style="{}"{}>{}</div>"#,
            html_escape(name),
            html_escape(style),
            title_attr(&leaf),
            item_html
        )
    } else {
        let disabled = if enabled { "" } else { " disabled" };
        format!(
            r#"<select id="{}" class="vb6-listbox" style="{}"{}{}{}></select>"#,
            html_escape(name),
            html_escape(style),
            disabled,
            title_attr(&leaf),
            tabindex_attr(&leaf)
        )
    }
}
