//! Shared helper functions used across all renderers.
//!
//! This module extracts common functionality from `TauriRenderer`, `HeadlessRenderer`,
//! and `WebSysRenderer` so that individual control files can use the same helpers
//! without code duplication.
//!
//! # Helpers
//!
//! - [`html_escape`] — Escape HTML special characters (&, <, >, ", ')
//! - [`align_class_name`] — Generate CSS align class names (e.g. "vb6-align-top")
//! - [`process_mnemonic`] — Process VB6 ampersand mnemonics (& to underline next char)
//! - [`title_attr`] — Build title attribute from a leaf's tooltip
//! - [`tabindex_attr`] — Build tabindex attribute string
//! - [`default_attr`] — Build autofocus/type="submit" for default buttons
//! - [`cancel_attr`] — Build type="submit"/data-cancel for cancel buttons
//! - [`tag_for_control`] — Map LayoutControlType to HTML tag name

use crate::layout::model::{LayoutControlType, LayoutLeaf};

/// Escape special HTML characters in a string.
///
/// Handles `&`, `<`, `>`, `"`, and `'` to prevent XSS when injecting
/// untrusted content into HTML.
#[must_use]
pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

/// Returns a CSS align class name (e.g. "vb6-align-top") or empty string.
#[must_use]
pub fn align_class_name(align: &Option<String>) -> String {
    match align.as_deref() {
        Some("top") => "vb6-align-top".to_string(),
        Some("bottom") => "vb6-align-bottom".to_string(),
        Some("left") => "vb6-align-left".to_string(),
        Some("right") => "vb6-align-right".to_string(),
        _ => String::new(),
    }
}

/// Process a VB6 caption string to handle ampersand mnemonics.
///
/// VB6 uses `&` to mark mnemonic/accelerator keys:
/// - `&OK` → `<span class="vb6-mnemonic">O</span>K`
/// - `&&` → `&` (escaped ampersand)
#[must_use]
pub fn process_mnemonic(caption: &str) -> String {
    let mut result = String::with_capacity(caption.len() + 8);
    let mut chars = caption.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '&' {
            if let Some(&next) = chars.peek() {
                if next == '&' {
                    result.push('&');
                    chars.next();
                } else {
                    chars.next();
                    result.push_str("<span class=\"vb6-mnemonic\">");
                    result.push(next);
                    result.push_str("</span>");
                }
            } else {
                result.push('&');
            }
        } else {
            result.push(c);
        }
    }

    result
}

/// Build a `title` attribute string from a leaf's tooltip.
#[must_use]
pub fn title_attr(leaf: &LayoutLeaf) -> String {
    leaf.tooltip
        .as_deref()
        .map(|t| format!(r#" title="{}""#, html_escape(t)))
        .unwrap_or_default()
}

/// Build a `tabindex` attribute string from a leaf's tabindex value.
#[must_use]
pub fn tabindex_attr(leaf: &LayoutLeaf) -> String {
    leaf.tabindex.map(|t| format!(r#" tabindex="{}""#, t)).unwrap_or_default()
}

/// Build `autofocus` and `type="submit"` attribute strings for default buttons.
#[must_use]
pub fn default_attr(leaf: &LayoutLeaf) -> String {
    if leaf.is_default {
        r#" autofocus type="submit""#.to_string()
    } else {
        String::new()
    }
}

/// Build `type="submit"` and `data-cancel` attribute strings for cancel buttons.
#[must_use]
pub fn cancel_attr(leaf: &LayoutLeaf) -> String {
    if leaf.is_cancel {
        r#" type="submit" data-cancel="true""#.to_string()
    } else {
        String::new()
    }
}

/// Map a [`LayoutControlType`] to an HTML tag name for use in element creation.
#[must_use]
pub fn tag_for_control(control_type: LayoutControlType) -> &'static str {
    match control_type {
        LayoutControlType::Form | LayoutControlType::MDIForm | LayoutControlType::Label => "div",
        LayoutControlType::TextBox => "input",
        LayoutControlType::CommandButton => "button",
        LayoutControlType::Frame => "fieldset",
        LayoutControlType::PictureBox => "div",
        LayoutControlType::Image => "img",
        LayoutControlType::CheckBox => "input",
        LayoutControlType::OptionButton => "input",
        LayoutControlType::ComboBox => "select",
        LayoutControlType::ListBox => "div",
        LayoutControlType::HScrollBar | LayoutControlType::VScrollBar => "input",
        LayoutControlType::Timer => "div",
        LayoutControlType::Shape => "div",
        LayoutControlType::Line => "svg",
        LayoutControlType::DriveListBox
        | LayoutControlType::DirListBox
        | LayoutControlType::FileListBox => "select",
        LayoutControlType::Data | LayoutControlType::Custom => "div",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_escape_special_chars() {
        assert!(html_escape("&").contains("&amp;"));
        assert!(html_escape("<").contains("&lt;"));
        assert!(html_escape(">").contains("&gt;"));
        assert!(html_escape("\"").contains("&quot;"));
        assert!(html_escape("'").contains("&#x27;"));
    }

    #[test]
    fn align_class_name_top() {
        assert_eq!(align_class_name(&Some("top".into())), "vb6-align-top");
    }

    #[test]
    fn align_class_name_other() {
        assert_eq!(align_class_name(&Some("middle".into())), "");
    }

    #[test]
    fn process_mnemonic_basic() {
        assert_eq!(process_mnemonic("OK"), "OK");
        assert_eq!(
            process_mnemonic("&OK"),
            "<span class=\"vb6-mnemonic\">O</span>K"
        );
        assert_eq!(
            process_mnemonic("&Cancel"),
            "<span class=\"vb6-mnemonic\">C</span>ancel"
        );
    }

    #[test]
    fn process_mnemonic_escaped_ampersand() {
        assert_eq!(process_mnemonic("&&"), "&");
        assert_eq!(process_mnemonic("A&&B"), "A&B");
        assert_eq!(
            process_mnemonic("&A&&B"),
            "<span class=\"vb6-mnemonic\">A</span>&B"
        );
    }

    #[test]
    fn process_mnemonic_multiple() {
        assert_eq!(
            process_mnemonic("&File-&Edit"),
            "<span class=\"vb6-mnemonic\">F</span>ile-\
             <span class=\"vb6-mnemonic\">E</span>dit"
        );
    }

    #[test]
    fn process_mnemonic_trailing_ampersand() {
        assert_eq!(process_mnemonic("Test&"), "Test&");
    }

    #[test]
    fn tag_for_control_mapping() {
        assert_eq!(tag_for_control(LayoutControlType::Label), "div");
        assert_eq!(tag_for_control(LayoutControlType::TextBox), "input");
        assert_eq!(tag_for_control(LayoutControlType::CommandButton), "button");
        assert_eq!(tag_for_control(LayoutControlType::Frame), "fieldset");
        assert_eq!(tag_for_control(LayoutControlType::Image), "img");
        assert_eq!(tag_for_control(LayoutControlType::CheckBox), "input");
        assert_eq!(tag_for_control(LayoutControlType::ComboBox), "select");
        assert_eq!(tag_for_control(LayoutControlType::ListBox), "div");
    }
}
