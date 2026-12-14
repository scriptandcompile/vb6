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
pub struct HeadlessRenderer;

impl Renderer for HeadlessRenderer {
    type Output = String;

    fn render_node(&self, node: &LayoutNode) -> String {
        match node {
            LayoutNode::Container(c) => self.render_container(c),
            LayoutNode::Leaf(l) => self.render_leaf(l),
        }
    }

    fn render_leaf(&self, leaf: &LayoutLeaf) -> String {
        let style = self.style_attr(leaf.style(), leaf.visible(), leaf.style_enabled());
        super::controls::render_leaf_html(leaf, &style)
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
                let open_tag = super::controls::picturebox::render_container(
                    container,
                    &style,
                    &format!("vb6-{}", container.control_type.css_class()),
                    "div",
                );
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
pub use super::common::{
    align_class_name, cancel_attr, default_attr, html_escape, tabindex_attr, title_attr,
};
