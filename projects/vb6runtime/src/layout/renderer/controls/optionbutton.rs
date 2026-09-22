//! OptionButton (radio button) control rendering.
//!
//! Renders as `<label class="vb6-optionbutton"><input type="radio"> <span>caption</span></label>`
//! with flexbox-based alignment: radio box position controlled by alignment, text always left-aligned.

use crate::layout::renderer::common::{html_escape, process_mnemonic, tabindex_attr, title_attr};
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
    caption: &Option<String>,
    alignment: &Option<String>,
) -> String {
    let disabled = if enabled { "" } else { " disabled" };
    let checked = value == "True";

    // Radio buttons are grouped by their container (form or frame)
    // so selecting one clears the others in the same group.
    let group = name; // group name defaults to the control name

    let caption_html = match caption {
        Some(c) => {
            let processed = process_mnemonic(c);
            if processed.contains("<span") {
                format!("<span>{}</span>", processed)
            } else {
                format!("<span>{}</span>", html_escape(c))
            }
        }
        None => String::new(),
    };

    let leaf = LayoutLeaf {
        tooltip: tooltip.clone(),
        tabindex,
        ..Default::default()
    };

    if caption_html.is_empty() {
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
    } else {
        let is_right = alignment.as_deref() == Some("right");

        if is_right {
            // RightJustify: text on left, radio box pushed to right via margin-left:auto
            format!(
                r#"<label id="{}" class="vb6-optionbutton" style="{}"{}{}><span>{}</span><input type="radio" name="{}" {}{} style="margin-left:auto"></label>"#,
                html_escape(name),
                html_escape(style),
                title_attr(&leaf),
                tabindex_attr(&leaf),
                caption_html,
                html_escape(group),
                if checked { "checked" } else { "" },
                disabled
            )
        } else {
            // LeftJustify: radio box on left, text follows
            format!(
                r#"<label id="{}" class="vb6-optionbutton" style="{}"{}{}><input type="radio" name="{}" {}{}> {}</label>"#,
                html_escape(name),
                html_escape(style),
                title_attr(&leaf),
                tabindex_attr(&leaf),
                html_escape(group),
                if checked { "checked" } else { "" },
                disabled,
                caption_html
            )
        }
    }
}
