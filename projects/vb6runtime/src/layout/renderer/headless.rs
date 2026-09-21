//! Headless renderer — produces HTML fragment strings without platform dependencies.
//!
//! This renderer is available on all platforms (including WASM) and produces
//! the same HTML output as `TauriRenderer`. It's used by the HTML snapshot
//! feature to generate debug output in environments where `TauriRenderer`
//! is not available.
//!
//! The implementation is identical to `TauriRenderer` but has no Tauri
//! dependencies, making it safe to compile on wasm32-unknown-unknown.

use crate::layout::diff_tree::{DiffChange, DiffKind, DiffTree};
use crate::layout::model::{LayoutContainer, LayoutControlType, LayoutLeaf, LayoutNode};
use crate::layout::renderer::Renderer;

/// Headless renderer that produces HTML fragment strings.
///
/// This is a platform-agnostic renderer suitable for generating HTML
/// snapshots for debugging. The output is identical to `TauriRenderer`.
#[derive(Debug, Clone, Default)]
pub struct HeadlessRenderer {
    /// Whether to wrap output in `.vb6-app` scope root.
    pub with_scope: bool,
}

impl HeadlessRenderer {
    /// Create a new `HeadlessRenderer` instance.
    ///
    /// # Arguments
    /// * `with_scope` — If `true`, wrap output in `.vb6-app` scope root.
    #[must_use]
    pub fn new(with_scope: bool) -> Self {
        Self { with_scope }
    }

    /// Generate the opening tag for the scope root, if enabled.
    #[must_use]
    pub fn root_open(&self) -> String {
        if self.with_scope {
            r#"<div class="vb6-app" id="vb6-container">"#.to_string()
        } else {
            String::new()
        }
    }

    /// Generate the closing tag for the scope root, if enabled.
    #[must_use]
    pub fn root_close(&self) -> String {
        if self.with_scope {
            "</div>".to_string()
        } else {
            String::new()
        }
    }
}

impl Renderer for HeadlessRenderer {
    type Output = String;

    fn render_node(&self, node: &LayoutNode) -> String {
        match node {
            LayoutNode::Container(c) => self.render_container(c),
            LayoutNode::Leaf(l) => self.render_leaf(l),
        }
    }

    fn render_leaf(&self, leaf: &LayoutLeaf) -> String {
        let style = self.style_attr(&leaf.style, leaf.visible, leaf.enabled);
        let value = leaf.value.as_deref().unwrap_or("");
        let disabled = if leaf.enabled { "" } else { " disabled" };

        // Multi-line TextBox needs special handling for the textarea tag.
        if leaf.control_type == LayoutControlType::TextBox && leaf.style.multi_line {
            let readonly = if leaf.is_locked { " readonly" } else { "" };
            let maxlength = leaf
                .max_length
                .map(|n| format!(" maxlength=\"{}\"", n))
                .unwrap_or_default();
            use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
            format!(
                r#"<textarea id="{}" class="vb6-textbox" style="{}"{}{}{}{}{}>{}</textarea>"#,
                html_escape(&leaf.name),
                html_escape(&style),
                disabled,
                readonly,
                maxlength,
                title_attr(leaf),
                tabindex_attr(leaf),
                html_escape(value)
            )
        // Single-line TextBox with password mode.
        } else if leaf.control_type == LayoutControlType::TextBox && leaf.password_char.is_some() {
            let readonly = if leaf.is_locked { " readonly" } else { "" };
            let maxlength = leaf
                .max_length
                .map(|n| format!(" maxlength=\"{}\"", n))
                .unwrap_or_default();
            use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
            format!(
                r#"<input id="{}" class="vb6-textbox" type="password" value="{}" style="{}"{}{}{}{}{}>"#,
                html_escape(&leaf.name),
                html_escape(value),
                html_escape(&style),
                disabled,
                readonly,
                maxlength,
                title_attr(leaf),
                tabindex_attr(leaf)
            )
        // Special ListBox checkbox mode needs custom rendering.
        } else if leaf.control_type == LayoutControlType::ListBox
            && leaf.listbox_style.as_deref() == Some("checkbox")
        {
            use crate::layout::renderer::common::{html_escape, title_attr};
            let disabled_attr = if !leaf.enabled { " disabled" } else { "" };
            let mut items = String::new();
            for (i, item) in leaf.list_items.iter().enumerate() {
                let escaped_item = html_escape(item);
                items.push_str(&format!(
                    r#"<label><input type="checkbox" id="{}_item{}"{}>{}</input> {}</label>"#,
                    html_escape(&leaf.name),
                    i,
                    disabled_attr,
                    escaped_item,
                    escaped_item
                ));
            }
            format!(
                r#"<div id="{}" class="vb6-listbox vb6-listbox-checkbox" style="{}"{}>{}</div>"#,
                html_escape(&leaf.name),
                html_escape(&style),
                title_attr(leaf),
                items
            )
        // Special case: TextBox with max_length but not multi-line or password
        } else if leaf.control_type == LayoutControlType::TextBox && leaf.max_length.is_some() {
            let input_type = "text";
            let readonly = if leaf.is_locked { " readonly" } else { "" };
            let maxlength = leaf
                .max_length
                .map(|n| format!(" maxlength=\"{}\"", n))
                .unwrap_or_default();
            use crate::layout::renderer::common::{html_escape, tabindex_attr, title_attr};
            format!(
                r#"<input id="{}" class="vb6-textbox" type="{}" value="{}" style="{}"{}{}{}{}{}>"#,
                html_escape(&leaf.name),
                html_escape(input_type),
                html_escape(value),
                html_escape(&style),
                disabled,
                readonly,
                maxlength,
                title_attr(leaf),
                tabindex_attr(leaf)
            )
        } else {
            super::controls::render_leaf(leaf, &style, value, disabled)
        }
    }

    fn render_container(&self, container: &LayoutContainer) -> String {
        let style = self.style_attr(&container.style, container.visible, container.enabled);

        let mut html = String::new();

        match container.control_type {
            LayoutControlType::Form => {
                for child in &container.children {
                    html.push_str(&self.render_node(child));
                }
            }
            LayoutControlType::Frame => {
                let open_tag = super::controls::frame::render(container, &style);
                html.push_str(&open_tag);
                for child in &container.children {
                    html.push_str(&self.render_node(child));
                }
                html.push_str("</fieldset>");
            }
            _ => {
                let open_tag = super::controls::picturebox::render_container(container, &style, &format!("vb6-{}", container.control_type.css_class()), "div");
                html.push_str(&open_tag);
                for child in &container.children {
                    html.push_str(&self.render_node(child));
                }
                html.push_str("</div>");
            }
        }

        html
    }

    fn render_children(&self, children: &[LayoutNode]) -> Vec<String> {
        children
            .iter()
            .filter(|n| n.visible())
            .map(|n| self.render_node(n))
            .collect()
    }

    fn render_node_with_diff(&self, node: &LayoutNode, diff: Option<&DiffTree>) -> String {
        match diff {
            Some(d) if !d.is_empty() => {
                let node_id = node.node_id();
                if let Some(change) = d.get_change(&node_id) {
                    match &change.kind {
                        DiffKind::Same => String::new(),
                        DiffKind::Inserted { node } => self.render_node(node.as_ref()),
                        _ => self.render_node(node),
                    }
                } else {
                    self.render_node(node)
                }
            }
            _ => self.render_node(node),
        }
    }

    fn apply_diff(&self, node: &LayoutNode, change: &DiffChange) -> String {
        match &change.kind {
            DiffKind::Same => String::new(),
            DiffKind::Inserted { node } => self.render_node(node.as_ref()),
            DiffKind::Removed => String::new(),
            _ => self.render_node(node),
        }
    }
}

// Re-export common helpers for external use
pub use super::common::{html_escape, align_class_name, title_attr, tabindex_attr, default_attr, cancel_attr};
