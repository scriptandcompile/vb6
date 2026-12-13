//! Shape control rendering.
//!
//! Renders as `<div class="vb6-shape">`; the style attribute carries the
//! control's border and `border-radius` (already emitted by `style_to_css`).

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};

/// Render a Shape control to HTML.
#[allow(clippy::too_many_arguments)]
pub fn render(
    name: &str,
    style: &str,
    _is_default: bool,
    _is_cancel: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    format!(
        r#"<div id="{}" class="vb6-shape" style="{}"{}{}></div>"#,
        html_escape(name),
        html_escape(style),
        title_attr(tooltip),
        tabindex_attr(tabindex)
    )
}
