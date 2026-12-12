//! Image control rendering.
//!
//! Renders as `<img class="vb6-image">`.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};

/// Render an Image control to HTML.
pub fn render(
    name: &str,
    style: &str,
    src: &str,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    format!(
        r#"<img id="{}" class="vb6-image" src="{}" style="{}"{}{}>"#,
        html_escape(name),
        html_escape(src),
        html_escape(style),
        title_attr(tooltip),
        tabindex_attr(tabindex)
    )
}
