//! CommandButton control rendering.
//!
//! Renders as `<button class="vb6-commandbutton">` with mnemonic processing.

use crate::layout::renderer::common::{
    cancel_attr, default_attr, html_escape, process_mnemonic, tabindex_attr, title_attr,
};
use crate::layout::model::LayoutLeaf;

/// Render a CommandButton control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    style: &str,
    value: &str,
    enabled: bool,
    is_default: bool,
    is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    let disabled = if enabled { "" } else { " disabled" };
    let caption = process_mnemonic(value);
    let inner = if caption.contains("<span") {
        caption
    } else {
        html_escape(value).to_string()
    };
    let leaf = LayoutLeaf {
        is_default,
        is_cancel,
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };
    format!(
        r#"<button id="{}" class="vb6-commandbutton" style="{}"{}{}{}{}{}>{}</button>"#,
        html_escape(name),
        html_escape(style),
        disabled,
        default_attr(&leaf),
        cancel_attr(&leaf),
        title_attr(&leaf),
        tabindex_attr(&leaf),
        inner
    )
}
