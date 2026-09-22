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

/// Render a leaf control to HTML based on its control type.
///
/// This is the main dispatcher for all leaf-level controls. It takes
/// pre-computed values (style string, enabled state, etc.) and delegates
/// to the appropriate control renderer.
pub fn render_leaf(leaf: &LayoutLeaf, style: &str, value: &str, _disabled: &str) -> String {
    match leaf.control_type {
        LayoutControlType::Label => label::render(
            &leaf.name,
            style,
            value,
            leaf.enabled,
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
        ),
        LayoutControlType::CommandButton => button::render(
            &leaf.name,
            style,
            value,
            leaf.enabled,
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
        ),
        LayoutControlType::TextBox => textbox::render(
            &leaf.name,
            style,
            value,
            leaf.enabled,
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
        ),
        LayoutControlType::CheckBox => checkbox::render(
            &leaf.name,
            style,
            value,
            leaf.enabled,
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
            &leaf.caption,
            &leaf.alignment,
        ),
        LayoutControlType::OptionButton => optionbutton::render(
            &leaf.name,
            style,
            value,
            leaf.enabled,
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
            &leaf.caption,
            &leaf.alignment,
        ),
        LayoutControlType::HScrollBar | LayoutControlType::VScrollBar => {
            let min = leaf.range_min.unwrap_or(0);
            let max = leaf.range_max.unwrap_or(100);
            let step = leaf.range_step.unwrap_or(1);
            scrollbar::render(
                &leaf.name,
                leaf.control_type.css_class(),
                style,
                value,
                min,
                max,
                step,
                leaf.enabled,
                leaf.is_default,
                leaf.is_cancel,
                &leaf.tooltip,
                leaf.tabindex,
            )
        }
        LayoutControlType::ComboBox => combobox::render(
            &leaf.name,
            style,
            leaf.enabled,
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
            leaf.combo_style.as_deref() == Some("dropdown-readonly"),
            &leaf.combo_items,
        ),
        LayoutControlType::ListBox => listbox::render(
            &leaf.name,
            style,
            leaf.enabled,
            leaf.listbox_style.as_deref() == Some("checkbox"),
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
            &leaf.list_items,
        ),
        LayoutControlType::Line => {
            let x1 = leaf.style.line_x1.unwrap_or(0.0);
            let y1 = leaf.style.line_y1.unwrap_or(0.0);
            let x2 = leaf.style.line_x2.unwrap_or(0.0);
            let y2 = leaf.style.line_y2.unwrap_or(0.0);
            let color = line::line_color_css(&leaf.style);
            let width = leaf.style.line_width.unwrap_or(1.0);
            line::render(
                &leaf.name,
                style,
                leaf.size.width,
                leaf.size.height,
                x1,
                y1,
                x2,
                y2,
                &color,
                width,
                leaf.is_default,
                leaf.is_cancel,
                &leaf.tooltip,
                leaf.tabindex,
            )
        }
        LayoutControlType::Image => image::render(
            &leaf.name,
            style,
            leaf.image_src.as_deref().unwrap_or(""),
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
        ),
        LayoutControlType::Shape => shape::render(
            &leaf.name,
            style,
            leaf.style.border_radius,
            leaf.is_default,
            leaf.is_cancel,
            &leaf.tooltip,
            leaf.tabindex,
        ),
        LayoutControlType::Timer => {
            // Timer has no visual output
            String::new()
        }
        LayoutControlType::DriveListBox
        | LayoutControlType::DirListBox
        | LayoutControlType::FileListBox => {
            let disabled_attr = if !leaf.enabled { " disabled" } else { "" };
            format!(
                r#"<select id="{}" class="vb6-{}" style="{}"{}{}{}></select>"#,
                crate::layout::renderer::common::html_escape(&leaf.name),
                leaf.control_type.css_class(),
                crate::layout::renderer::common::html_escape(style),
                disabled_attr,
                crate::layout::renderer::common::title_attr(leaf),
                crate::layout::renderer::common::tabindex_attr(leaf)
            )
        }
        _ => {
            let processed = if leaf.use_mnemonic {
                crate::layout::renderer::common::process_mnemonic(value)
            } else {
                crate::layout::renderer::common::html_escape(value).to_string()
            };
            let inner = if processed.contains("<span") {
                processed
            } else {
                crate::layout::renderer::common::html_escape(value).to_string()
            };
            format!(
                r#"<div id="{}" class="vb6-{}" style="{}"{}{}>{}</div>"#,
                crate::layout::renderer::common::html_escape(&leaf.name),
                leaf.control_type.css_class(),
                crate::layout::renderer::common::html_escape(style),
                crate::layout::renderer::common::title_attr(leaf),
                crate::layout::renderer::common::tabindex_attr(leaf),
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
    textbox::render_with_attrs(
        &leaf.name,
        style,
        value,
        disabled,
        leaf,
        is_password,
        is_locked,
        max_length,
        is_multiline,
    )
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
