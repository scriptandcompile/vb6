//! CheckBox control rendering.
//!
//! Renders as `<label class="vb6-checkbox"><input type="checkbox"> <span>caption</span></label>`
//! with flexbox-based alignment: checkbox box position controlled by alignment, text always left-aligned.
//!
//! `Style = Graphical` checkboxes render as `<label class="vb6-checkbox vb6-checkbox-graphical">`
//! — a classic button face carrying the caption, no check square.
//! A grayed (`Value = Grayed`) checkbox keeps its check square but paints the
//! checkmark in the system gray while the caption stays in its own color.
//! `Appearance = Flat` checkboxes keep the square but drop its 3D bevels for
//! a plain dark frame (the `vb6-checkbox-flat` input marker class).

use crate::layout::renderer::common::{html_escape, process_mnemonic, tabindex_attr, title_attr};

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
    graphical: bool,
    flat: bool,
    right_to_left: bool,
) -> String {
    let disabled = if enabled { "" } else { " disabled" };
    let checked = value == "True";
    let grayed = value == "Grayed";
    // VB6 shows a grayed checkbox with a gray check square.
    let show_checked = checked || grayed;
    let checked_attr = if show_checked { " checked" } else { "" };
    // Value=Grayed and Appearance=Flat markers ride on the input: the inputs
    // inside label wrappers carry no base class, and the bare (caption-less)
    // input carries its classes directly.
    let state_class = match (grayed, flat) {
        (true, true) => " vb6-checkbox-state-grayed vb6-checkbox-flat",
        (true, false) => " vb6-checkbox-state-grayed",
        (false, true) => " vb6-checkbox-flat",
        (false, false) => "",
    };
    let input_class = if state_class.is_empty() {
        String::new()
    } else {
        format!(r#" class="{}""#, state_class.trim_start())
    };

    let caption_html = match caption {
        Some(c) => {
            let processed = process_mnemonic(c);
            let has_spans = processed.contains("<span");
            let body = if has_spans { processed } else { html_escape(c) };
            // VB6 RightToLeft flips the caption's reading order but leaves the
            // box (and the flex layout) exactly where it is. A grayed check
            // never touches the caption color (the checkmark alone grays), so
            // the caption span is only styled for RTL.
            if right_to_left {
                format!(r#"<span style="direction: rtl">{}</span>"#, body)
            } else if has_spans {
                body
            } else {
                format!("<span>{}</span>", body)
            }
        }
        None => String::new(),
    };

    if graphical {
        // VB6 Graphical checkboxes paint a classic button face across the
        // control; Value=1 shows it sunken, Value=0 flat with a bottom border.
        let state = if show_checked {
            " vb6-checkbox-graphical-checked"
        } else {
            ""
        };
        return format!(
            r#"<label id="{}" class="vb6-checkbox vb6-checkbox-graphical{}" style="{}"{}{}>{}</label>"#,
            html_escape(name),
            state,
            html_escape(style),
            title_attr(tooltip),
            tabindex_attr(tabindex),
            caption_html
        );
    }

    if caption_html.is_empty() {
        format!(
            r#"<input id="{}" class="vb6-checkbox{}" type="checkbox"{}{} style="{}"{}{}>"#,
            html_escape(name),
            state_class,
            checked_attr,
            disabled,
            html_escape(style),
            title_attr(tooltip),
            tabindex_attr(tabindex)
        )
    } else {
        let is_right = alignment.as_deref() == Some("right");

        if is_right {
            // RightJustify: text on left, checkbox pushed to right via margin-left:auto
            format!(
                r#"<label id="{}" class="vb6-checkbox" style="{}"{}{}>{}<input type="checkbox"{}{}{} style="margin-left:auto"></label>"#,
                html_escape(name),
                html_escape(style),
                title_attr(tooltip),
                tabindex_attr(tabindex),
                caption_html,
                checked_attr,
                input_class,
                disabled
            )
        } else {
            // LeftJustify: checkbox on left, text follows
            format!(
                r#"<label id="{}" class="vb6-checkbox" style="{}"{}{}><input type="checkbox"{}{}{}> {}</label>"#,
                html_escape(name),
                html_escape(style),
                title_attr(tooltip),
                tabindex_attr(tabindex),
                checked_attr,
                input_class,
                disabled,
                caption_html
            )
        }
    }
}
