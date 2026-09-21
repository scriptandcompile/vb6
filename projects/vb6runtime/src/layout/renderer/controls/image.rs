//! Image control rendering.
//!
//! Renders as `<img class="vb6-image">`.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
use crate::layout::model::LayoutLeaf;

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
    let leaf = LayoutLeaf {
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };
    format!(
        r#"<img id="{}" class="vb6-image" src="{}" style="{}"{}{}>"#,
        html_escape(name),
        html_escape(src),
        html_escape(style),
        title_attr(&leaf),
        tabindex_attr(&leaf)
    )
}
