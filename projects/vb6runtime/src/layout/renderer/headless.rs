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

    /// Process a VB6 caption string to handle ampersand mnemonics.
    fn process_mnemonic(caption: &str) -> String {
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

        match leaf.control_type {
            LayoutControlType::TextBox => {
                let input_type = if leaf.password_char.is_some() {
                    "password"
                } else {
                    "text"
                };
                let readonly = if leaf.is_locked { " readonly" } else { "" };
                let maxlength = leaf
                    .max_length
                    .map(|n| format!(" maxlength=\"{}\"", n))
                    .unwrap_or_default();
                if leaf.style.multi_line {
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
                } else {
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
                }
            }
            LayoutControlType::CheckBox => {
                let checked = leaf.value.as_deref() == Some("True");
                let grayed_style = if leaf.value.as_deref() == Some("Grayed") {
                    " opacity: 0.5"
                } else {
                    ""
                };
                format!(
                    r#"<input id="{}" class="vb6-checkbox" type="checkbox" {} style="{}{}"{}{}{}>"#,
                    html_escape(&leaf.name),
                    if checked { "checked" } else { "" },
                    html_escape(&style),
                    html_escape(grayed_style),
                    disabled,
                    title_attr(leaf),
                    tabindex_attr(leaf)
                )
            }
            LayoutControlType::OptionButton => {
                let checked = leaf.value.as_deref() == Some("True");
                let group = leaf.style.group.as_deref().unwrap_or(&leaf.name);
                format!(
                    r#"<input id="{}" class="vb6-optionbutton" type="radio" name="{}" {} style="{}"{}{}{}>"#,
                    html_escape(&leaf.name),
                    html_escape(group),
                    if checked { "checked" } else { "" },
                    html_escape(&style),
                    disabled,
                    title_attr(leaf),
                    tabindex_attr(leaf)
                )
            }
            LayoutControlType::CommandButton => {
                let caption = HeadlessRenderer::process_mnemonic(value);
                let inner = if caption.contains("<span") {
                    caption
                } else {
                    html_escape(value).to_string()
                };
                format!(
                    r#"<button id="{}" class="vb6-commandbutton" style="{}"{}{}{}{}{}>{}</button>"#,
                    html_escape(&leaf.name),
                    html_escape(&style),
                    disabled,
                    default_attr(leaf),
                    cancel_attr(leaf),
                    title_attr(leaf),
                    tabindex_attr(leaf),
                    inner
                )
            }
            LayoutControlType::HScrollBar | LayoutControlType::VScrollBar => {
                let min = leaf.range_min.unwrap_or(0);
                let max = leaf.range_max.unwrap_or(100);
                let step = leaf.range_step.unwrap_or(1);
                let step_attr = if step != 1 {
                    format!(" step=\"{}\"", step)
                } else {
                    String::new()
                };
                format!(
                    r#"<input id="{}" class="vb6-{}" type="range" value="{}" min="{}" max="{}"{} style="{}"{}{}{}>"#,
                    html_escape(&leaf.name),
                    leaf.control_type.css_class(),
                    html_escape(value),
                    min,
                    max,
                    step_attr,
                    html_escape(&style),
                    disabled,
                    title_attr(leaf),
                    tabindex_attr(leaf)
                )
            }
            LayoutControlType::ComboBox => {
                let readonly = leaf.combo_style.as_deref() == Some("dropdown-readonly");
                let readonly_attr = if readonly { " disabled" } else { "" };
                let mut options = String::new();
                for item in &leaf.combo_items {
                    let escaped_item = html_escape(item);
                    options.push_str(&format!(r#"<option>{}</option>"#, escaped_item));
                }
                format!(
                    r#"<select id="{}" class="vb6-combobox" style="{}"{}{}{}{}>{}</select>"#,
                    html_escape(&leaf.name),
                    html_escape(&style),
                    disabled,
                    readonly_attr,
                    title_attr(leaf),
                    tabindex_attr(leaf),
                    options
                )
            }
            LayoutControlType::ListBox => {
                if leaf.listbox_style.as_deref() == Some("checkbox") {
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
                } else {
                    format!(
                        r#"<select id="{}" class="vb6-listbox" style="{}"{}{}{}></select>"#,
                        html_escape(&leaf.name),
                        html_escape(&style),
                        disabled,
                        title_attr(leaf),
                        tabindex_attr(leaf)
                    )
                }
            }
            LayoutControlType::Line => {
                let x1 = leaf.style.line_x1.unwrap_or(0.0);
                let y1 = leaf.style.line_y1.unwrap_or(0.0);
                let x2 = leaf.style.line_x2.unwrap_or(0.0);
                let y2 = leaf.style.line_y2.unwrap_or(0.0);
                let color = leaf
                    .style
                    .line_color
                    .as_ref()
                    .map(|c| c.to_css_string())
                    .unwrap_or_else(|| "rgb(0, 0, 0)".to_string());
                let width = leaf.style.line_width.unwrap_or(1.0);
                format!(
                    r#"<svg id="{}" class="vb6-line" style="{}" width="{}" height="{}" viewBox="0 0 {} {}"{}{}><line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="{}" /></svg>"#,
                    html_escape(&leaf.name),
                    html_escape(&style),
                    leaf.size.width,
                    leaf.size.height,
                    leaf.size.width,
                    leaf.size.height,
                    title_attr(leaf),
                    tabindex_attr(leaf),
                    x1,
                    y1,
                    x2,
                    y2,
                    color,
                    width
                )
            }
            LayoutControlType::Image => {
                let src = leaf.image_src.as_deref().unwrap_or("");
                format!(
                    r#"<img id="{}" class="vb6-image" src="{}" style="{}"{}{}>"#,
                    html_escape(&leaf.name),
                    html_escape(src),
                    html_escape(&style),
                    title_attr(leaf),
                    tabindex_attr(leaf)
                )
            }
            LayoutControlType::DriveListBox
            | LayoutControlType::DirListBox
            | LayoutControlType::FileListBox => {
                format!(
                    r#"<select id="{}" class="vb6-{}" style="{}"{}{}{}></select>"#,
                    html_escape(&leaf.name),
                    leaf.control_type.css_class(),
                    html_escape(&style),
                    disabled,
                    title_attr(leaf),
                    tabindex_attr(leaf)
                )
            }
            LayoutControlType::Shape => {
                let mut s = style;
                if let Some(radius) = leaf.style.border_radius {
                    if !s.is_empty() {
                        s.push_str(&format!("; border-radius: {radius}px"));
                    } else {
                        s.push_str(&format!("border-radius: {radius}px"));
                    }
                }
                format!(
                    r#"<div id="{}" class="vb6-shape" style="{}"{}{}></div>"#,
                    html_escape(&leaf.name),
                    html_escape(&s),
                    title_attr(leaf),
                    tabindex_attr(leaf)
                )
            }
            LayoutControlType::Timer => {
                String::new()
            }
            _ => {
                let processed = if leaf.use_mnemonic {
                    HeadlessRenderer::process_mnemonic(value)
                } else {
                    html_escape(value).to_string()
                };
                let inner = if processed.contains("<span") {
                    processed
                } else {
                    html_escape(value).to_string()
                };
                format!(
                    r#"<div id="{}" class="vb6-{}" style="{}"{}{}>{}</div>"#,
                    html_escape(&leaf.name),
                    leaf.control_type.css_class(),
                    html_escape(&style),
                    title_attr(leaf),
                    tabindex_attr(leaf),
                    inner
                )
            }
        }
    }

    fn render_container(&self, container: &LayoutContainer) -> String {
        let style = self.style_attr(&container.style, container.visible, container.enabled);
        let caption = container.caption.as_deref().unwrap_or("");

        let mut html = String::new();

        match container.control_type {
            LayoutControlType::Form => {
                for child in &container.children {
                    html.push_str(&self.render_node(child));
                }
            }
            LayoutControlType::Frame => {
                let mut frame_style = style;
                if container.size.width > 0.0 {
                    if !frame_style.is_empty() {
                        frame_style.push_str("; ");
                    }
                    frame_style.push_str(&format!("width: {:.1}px", container.size.width));
                }
                if container.size.height > 0.0 {
                    if !frame_style.is_empty() {
                        frame_style.push_str("; ");
                    }
                    frame_style.push_str(&format!("height: {:.1}px", container.size.height));
                }
                let align_class = align_class_name(&container.style.align);
                let class_attr = if align_class.is_empty() {
                    "vb6-frame".to_owned()
                } else {
                    format!("vb6-frame {}", align_class)
                };
                html.push_str(&format!(
                    r#"<fieldset id="{}" class="{}" style="{}">"#,
                    html_escape(&container.name),
                    html_escape(&class_attr),
                    html_escape(&frame_style)
                ));
                let legend_caption = HeadlessRenderer::process_mnemonic(caption);
                html.push_str(&format!("<legend>{}</legend>", legend_caption));
            }
            _ => {
                let mut container_style = style;
                if container.size.width > 0.0 {
                    if !container_style.is_empty() {
                        container_style.push_str("; ");
                    }
                    container_style.push_str(&format!("width: {:.1}px", container.size.width));
                }
                if container.size.height > 0.0 {
                    if !container_style.is_empty() {
                        container_style.push_str("; ");
                    }
                    container_style.push_str(&format!("height: {:.1}px", container.size.height));
                }
                let align_class = align_class_name(&container.style.align);
                let class_attr = if align_class.is_empty() {
                    format!("vb6-{}", container.control_type.css_class())
                } else {
                    format!("vb6-{} {}", container.control_type.css_class(), align_class)
                };
                html.push_str(&format!(
                    r#"<div id="{}" class="{}" style="{}">"#,
                    html_escape(&container.name),
                    html_escape(&class_attr),
                    html_escape(&container_style)
                ));
            }
        }

        match container.control_type {
            LayoutControlType::Form => {}
            _ => {
                for child in &container.children {
                    html.push_str(&self.render_node(child));
                }
            }
        }

        html.push_str(match container.control_type {
            LayoutControlType::Form => "",
            LayoutControlType::Frame => "</fieldset>",
            _ => "</div>",
        });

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

/// Escape special HTML characters in a string.
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

/// Returns a CSS align class name or empty string.
fn align_class_name(align: &Option<String>) -> String {
    match align.as_deref() {
        Some("top") => "vb6-align-top".to_string(),
        Some("bottom") => "vb6-align-bottom".to_string(),
        Some("left") => "vb6-align-left".to_string(),
        Some("right") => "vb6-align-right".to_string(),
        _ => String::new(),
    }
}

/// Build a `title` attribute string from a leaf's tooltip.
fn title_attr(leaf: &LayoutLeaf) -> String {
    leaf.tooltip
        .as_deref()
        .map(|t| format!(r#" title="{}""#, html_escape(t)))
        .unwrap_or_default()
}

/// Build a `tabindex` attribute string from a leaf's tabindex value.
fn tabindex_attr(leaf: &LayoutLeaf) -> String {
    leaf.tabindex
        .map(|t| format!(r#" tabindex="{}""#, t))
        .unwrap_or_default()
}

/// Build `autofocus` and `type="submit"` attribute strings for default buttons.
fn default_attr(leaf: &LayoutLeaf) -> String {
    if leaf.is_default {
        r#" autofocus type="submit""#.to_string()
    } else {
        String::new()
    }
}

/// Build `type="submit"` and `data-cancel` attribute strings for cancel buttons.
fn cancel_attr(leaf: &LayoutLeaf) -> String {
    if leaf.is_cancel {
        r#" type="submit" data-cancel="true""#.to_string()
    } else {
        String::new()
    }
}
