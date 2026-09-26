//! TextBox control rendering.
//!
//! Renders as `<input type="text">` or `<textarea>` for multi-line.

use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};

/// Render a TextBox control to HTML.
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
    render_with_attrs(
        name, style, value, disabled, false, false, None, false, tooltip, tabindex,
    )
}

/// Render a TextBox with pre-computed attributes.
#[allow(clippy::too_many_arguments)]
pub fn render_with_attrs(
    name: &str,
    style: &str,
    value: &str,
    disabled: &str,
    is_password: bool,
    is_locked: bool,
    maxlength: Option<i32>,
    is_multiline: bool,
    tooltip: &Option<String>,
    tabindex: Option<i32>,
) -> String {
    if is_multiline {
        let readonly = if is_locked { " readonly" } else { "" };
        let max = maxlength
            .map(|n| format!(" maxlength=\"{}\"", n))
            .unwrap_or_default();
        format!(
            r#"<textarea id="{}" class="vb6-textbox" style="{}"{}{}{}{}{}>{}</textarea>"#,
            html_escape(name),
            html_escape(style),
            disabled,
            readonly,
            max,
            title_attr(tooltip),
            tabindex_attr(tabindex),
            html_escape(value)
        )
    } else {
        let input_type = if is_password { "password" } else { "text" };
        let readonly = if is_locked { " readonly" } else { "" };
        let max = maxlength
            .map(|n| format!(" maxlength=\"{}\"", n))
            .unwrap_or_default();
        format!(
            r#"<input id="{}" class="vb6-textbox" type="{}" value="{}" style="{}"{}{}{}{}{}>"#,
            html_escape(name),
            html_escape(input_type),
            html_escape(value),
            html_escape(style),
            disabled,
            readonly,
            max,
            title_attr(tooltip),
            tabindex_attr(tabindex)
        )
    }
}
