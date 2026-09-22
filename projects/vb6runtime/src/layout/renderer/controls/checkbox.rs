//! CheckBox control rendering.
//!
//! Renders as `<label class="vb6-checkbox"><input type="checkbox"> <span>caption</span></label>`
//! with flexbox-based alignment: checkbox box position controlled by alignment, text always left-aligned.

use crate::layout::renderer::common::{html_escape, process_mnemonic, tabindex_attr, title_attr};
use crate::layout::model::LayoutLeaf;

/// Render a CheckBox control to HTML.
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
    let grayed_style = if value == "Grayed" {
        " opacity: 0.5"
    } else {
        ""
    };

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
            r#"<input id="{}" class="vb6-checkbox" type="checkbox" {} style="{}{}"{}{}{}>"#,
            html_escape(name),
            if checked { "checked" } else { "" },
            html_escape(style),
            html_escape(grayed_style),
            disabled,
            title_attr(&leaf),
            tabindex_attr(&leaf)
        )
    } else {
        let is_right = alignment.as_deref() == Some("right");

        if is_right {
            // RightJustify: text on left, checkbox pushed to right via margin-left:auto
            format!(
                r#"<label id="{}" class="vb6-checkbox" style="{}{}"{}{}><span>{}</span><input type="checkbox" {}{} style="margin-left:auto"></label>"#,
                html_escape(name),
                html_escape(style),
                html_escape(grayed_style),
                title_attr(&leaf),
                tabindex_attr(&leaf),
                caption_html,
                if checked { "checked" } else { "" },
                disabled
            )
        } else {
            // LeftJustify: checkbox on left, text follows
            format!(
                r#"<label id="{}" class="vb6-checkbox" style="{}{}"{}{}><input type="checkbox" {}{}> {}</label>"#,
                html_escape(name),
                html_escape(style),
                html_escape(grayed_style),
                title_attr(&leaf),
                tabindex_attr(&leaf),
                if checked { "checked" } else { "" },
                disabled,
                caption_html
            )
        }
    }
}
