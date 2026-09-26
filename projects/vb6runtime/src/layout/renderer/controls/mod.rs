//! Control rendering dispatch module.
//!
//! This module provides dispatcher functions that route to the correct
//! control renderer based on the control type. Each control type has its
//! own file in this module for easy finding and editing.
//!
//! # Module Organization
//!
//! - `label.rs` — Label rendering
//! - `button.rs` — CommandButton rendering
//! - `textbox.rs` — TextBox rendering (single + multi-line)
//! - `checkbox.rs` — CheckBox rendering
//! - `optionbutton.rs` — OptionButton (radio) rendering
//! - `scrollbar.rs` — HScrollBar / VScrollBar rendering
//! - `combobox.rs` — ComboBox rendering
//! - `listbox.rs` — ListBox rendering (standard + checkbox modes)
//! - `line.rs` — Line (SVG) rendering
//! - `image.rs` — Image rendering
//! - `shape.rs` — Shape rendering
//! - `frame.rs` — Frame container rendering
//! - `picturebox.rs` — PictureBox container rendering

pub mod button;
pub mod checkbox;
pub mod combobox;
pub mod frame;
pub mod image;
pub mod label;
pub mod line;
pub mod listbox;
pub mod optionbutton;
pub mod picturebox;
pub mod scrollbar;
pub mod shape;
pub mod textbox;

use crate::layout::model::{LayoutContainer, LayoutControlType, LayoutLeaf};
use crate::layout::renderer::common::{html_escape, process_mnemonic, tabindex_attr, title_attr};

/// Render a leaf control to HTML based on its control type.
///
/// This is the primary public API for leaf control rendering. It handles
/// all special cases (multiline TextBox, password TextBox, checkbox ListBox,
/// max_length TextBox) and dispatches to the appropriate control renderer.
///
/// All three renderers (Tauri, Headless, WebSys) should call this function
/// instead of implementing their own rendering logic. This guarantees
/// identical output across all platforms.
pub fn render_leaf_html(leaf: &LayoutLeaf, style: &str) -> String {
    match leaf {
        LayoutLeaf::TextBox(tb) => {
            let disabled = if tb.enabled { "" } else { " disabled" };

            // Multi-line TextBox needs special handling for the textarea tag.
            if tb.style.multi_line {
                let readonly = if tb.locked { " readonly" } else { "" };
                let maxlength = if tb.max_length > 0 {
                    format!(" maxlength=\"{}\"", tb.max_length)
                } else {
                    String::new()
                };
                format!(
                    r#"<textarea id="{}" class="vb6-textbox" style="{}"{}{}{}{}{}>{}</textarea>"#,
                    html_escape(&tb.name),
                    html_escape(style),
                    disabled,
                    readonly,
                    maxlength,
                    title_attr(&tb.tooltip),
                    tabindex_attr(tb.tabindex),
                    html_escape(&tb.value)
                )
            // Single-line TextBox with password mode.
            } else if tb.password_char.is_some() {
                let readonly = if tb.locked { " readonly" } else { "" };
                let maxlength = if tb.max_length > 0 {
                    format!(" maxlength=\"{}\"", tb.max_length)
                } else {
                    String::new()
                };
                format!(
                    r#"<input id="{}" class="vb6-textbox" type="password" value="{}" style="{}"{}{}{}{}{}>"#,
                    html_escape(&tb.name),
                    html_escape(&tb.value),
                    html_escape(style),
                    disabled,
                    readonly,
                    maxlength,
                    title_attr(&tb.tooltip),
                    tabindex_attr(tb.tabindex)
                )
            // Special case: TextBox with max_length but not multi-line or password
            } else if tb.max_length > 0 {
                let readonly = if tb.locked { " readonly" } else { "" };
                let maxlength = format!(" maxlength=\"{}\"", tb.max_length);
                format!(
                    r#"<input id="{}" class="vb6-textbox" type="text" value="{}" style="{}"{}{}{}{}{}>"#,
                    html_escape(&tb.name),
                    html_escape(&tb.value),
                    html_escape(style),
                    disabled,
                    readonly,
                    maxlength,
                    title_attr(&tb.tooltip),
                    tabindex_attr(tb.tabindex)
                )
            } else {
                textbox::render(
                    &tb.name,
                    style,
                    &tb.value,
                    tb.enabled,
                    tb.is_default,
                    tb.is_cancel,
                    &tb.tooltip,
                    tb.tabindex,
                )
            }
        }
        LayoutLeaf::ListBox(lst) => {
            let disabled_attr = if lst.enabled { "" } else { " disabled" };

            // Special ListBox checkbox mode needs custom rendering.
            if lst.listbox_style.as_deref() == Some("checkbox") {
                let mut items = String::new();
                for (i, item) in lst.items.iter().enumerate() {
                    let escaped_item = html_escape(item);
                    items.push_str(&format!(
                        r#"<label><input type="checkbox" id="{}_item{}"{}>{}</input> {}</label>"#,
                        html_escape(&lst.name),
                        i,
                        disabled_attr,
                        escaped_item,
                        escaped_item
                    ));
                }
                format!(
                    r#"<div id="{}" class="vb6-listbox vb6-listbox-checkbox" style="{}"{}>{}</div>"#,
                    html_escape(&lst.name),
                    html_escape(style),
                    title_attr(&lst.tooltip),
                    items
                )
            } else {
                listbox::render(
                    &lst.name,
                    style,
                    lst.enabled,
                    false,
                    lst.is_default,
                    lst.is_cancel,
                    &lst.tooltip,
                    lst.tabindex,
                    &lst.items,
                )
            }
        }
        LayoutLeaf::Label(label) => label::render(
            &label.name,
            style,
            &label.caption,
            label.enabled,
            false,
            false,
            &label.tooltip,
            label.tabindex,
        ),
        LayoutLeaf::CommandButton(btn) => button::render(
            &btn.name,
            style,
            &btn.caption,
            btn.enabled,
            btn.is_default,
            btn.is_cancel,
            &btn.tooltip,
            btn.tabindex,
        ),
        LayoutLeaf::CheckBox(cb) => checkbox::render(
            &cb.name,
            style,
            &cb.checked,
            cb.enabled,
            false,
            false,
            &cb.tooltip,
            cb.tabindex,
            &cb.caption,
            &cb.alignment,
        ),
        LayoutLeaf::OptionButton(ob) => optionbutton::render(
            &ob.name,
            style,
            &ob.selected,
            ob.enabled,
            false,
            false,
            &ob.tooltip,
            ob.tabindex,
            &ob.caption,
            &ob.alignment,
        ),
        LayoutLeaf::HScrollBar(sb) | LayoutLeaf::VScrollBar(sb) => {
            let css_class = match leaf {
                LayoutLeaf::HScrollBar(_) => "hscrollbar",
                LayoutLeaf::VScrollBar(_) => "vscrollbar",
                _ => unreachable!(),
            };
            scrollbar::render(
                &sb.name,
                css_class,
                style,
                &sb.value.to_string(),
                sb.min,
                sb.max,
                sb.step,
                sb.enabled,
                sb.is_default,
                sb.is_cancel,
                &sb.tooltip,
                sb.tabindex,
            )
        }
        LayoutLeaf::ComboBox(cb) => combobox::render(
            &cb.name,
            style,
            cb.enabled,
            cb.is_default,
            cb.is_cancel,
            &cb.tooltip,
            cb.tabindex,
            cb.style_name.as_deref() == Some("dropdown-readonly"),
            &cb.items,
        ),
        LayoutLeaf::Line(line) => {
            let x1 = line.style.line_x1.unwrap_or(0.0);
            let y1 = line.style.line_y1.unwrap_or(0.0);
            let x2 = line.style.line_x2.unwrap_or(0.0);
            let y2 = line.style.line_y2.unwrap_or(0.0);
            let color = line::line_color_css(&line.style);
            let width = line.style.line_width.unwrap_or(1.0);
            line::render(
                &line.name,
                style,
                line.size.width,
                line.size.height,
                x1,
                y1,
                x2,
                y2,
                &color,
                width,
                line.is_default,
                line.is_cancel,
                &line.tooltip,
                line.tabindex,
            )
        }
        LayoutLeaf::Image(img) => image::render(
            &img.name,
            style,
            img.src.as_deref().unwrap_or(""),
            img.is_default,
            img.is_cancel,
            &img.tooltip,
            img.tabindex,
        ),
        LayoutLeaf::Shape(shape) => shape::render(
            &shape.name,
            style,
            shape.style.border_radius,
            shape.is_default,
            shape.is_cancel,
            &shape.tooltip,
            shape.tabindex,
        ),
        LayoutLeaf::Timer(_) | LayoutLeaf::Data(_) => {
            // Timer and Data have no visual output
            String::new()
        }
        LayoutLeaf::DriveListBox(_) | LayoutLeaf::DirListBox(_) | LayoutLeaf::FileListBox(_) => {
            let disabled_attr = if !leaf.enabled() { " disabled" } else { "" };
            format!(
                r#"<select id="{}" class="vb6-{}" style="{}"{}{}{}></select>"#,
                html_escape(leaf.name()),
                leaf.control_type().css_class(),
                html_escape(style),
                disabled_attr,
                title_attr(leaf.tooltip()),
                tabindex_attr(leaf.tabindex())
            )
        }
        LayoutLeaf::Custom(c) => {
            let processed = process_mnemonic("");
            let inner = if processed.contains("<span") {
                processed
            } else {
                html_escape("").to_string()
            };
            format!(
                r#"<div id="{}" class="vb6-{}" style="{}"{}{}>{}</div>"#,
                html_escape(&c.name),
                leaf.control_type().css_class(),
                html_escape(style),
                title_attr(&c.tooltip),
                tabindex_attr(c.tabindex),
                inner
            )
        }
    }
}

/// Render a TextBox with additional attributes (multi-line, password, etc.).
#[allow(clippy::too_many_arguments)]
pub fn render_textbox_with_attrs(
    leaf: &LayoutLeaf,
    style: &str,
    value: &str,
    disabled: &str,
    is_multiline: bool,
    is_password: bool,
    is_locked: bool,
    max_length: Option<i32>,
) -> String {
    match leaf {
        LayoutLeaf::TextBox(tb) => textbox::render_with_attrs(
            &tb.name,
            style,
            value,
            disabled,
            is_password,
            is_locked,
            max_length,
            is_multiline,
            &tb.tooltip,
            tb.tabindex,
        ),
        _ => textbox::render_with_attrs(
            "unknown",
            style,
            value,
            disabled,
            is_password,
            is_locked,
            max_length,
            is_multiline,
            &None,
            None,
        ),
    }
}

/// Render a container control to HTML based on its control type.
///
/// Returns the opening tag for the container. The caller is responsible
/// for rendering children and appending the closing tag.
pub fn render_container_open(container: &LayoutContainer, style: &str) -> String {
    match container.control_type {
        LayoutControlType::Frame => frame::render(container, style),
        LayoutControlType::PictureBox => picturebox::render(container, style),
        LayoutControlType::Form => {
            // Form renders its children directly — no wrapper div.
            String::new()
        }
        _ => picturebox::render_container(
            container,
            style,
            &format!("vb6-{}", container.control_type.css_class()),
            "div",
        ),
    }
}

/// Get the closing tag for a container control.
#[must_use]
pub fn render_container_close(control_type: LayoutControlType) -> &'static str {
    match control_type {
        LayoutControlType::Form => "",
        LayoutControlType::Frame => "</fieldset>",
        _ => "</div>",
    }
}
