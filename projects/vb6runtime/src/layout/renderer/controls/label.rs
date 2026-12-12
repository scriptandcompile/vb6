//! Label control rendering.
//!
//! Renders as `<div class="vb6-label">` with optional mnemonic processing.

use crate::layout::renderer::common::{html_escape, process_mnemonic, tabindex_attr, title_attr};

/// Render a Label control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    style: &str,
    value: &str,
    _enabled: bool,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    let processed = if value.contains('&') && !value.contains("&&") {
        process_mnemonic(value)
    } else {
        html_escape(value).to_string()
    };
    let inner = if processed.contains("<span") {
        processed
    } else {
        html_escape(value).to_string()
    };
    format!(
        r#"<div id="{}" class="vb6-label" style="{}"{}{}>{}</div>"#,
        html_escape(name),
        html_escape(style),
        title_attr(tooltip),
        tabindex_attr(tabindex),
        inner
    )
}
