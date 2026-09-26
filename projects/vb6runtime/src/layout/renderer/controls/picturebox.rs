//! PictureBox container rendering.
//!
//! Renders as `<div class="vb6-picturebox">`.

use crate::layout::model::LayoutContainer;
use crate::layout::renderer::common::{align_class_name, html_escape};

/// Render a PictureBox container to HTML.
pub fn render(container: &LayoutContainer, style: &str) -> String {
    render_container(container, style, "vb6-picturebox", "div")
}

/// Render a generic container (PictureBox, etc.) to HTML.
pub fn render_container(
    container: &LayoutContainer,
    style: &str,
    default_class: &str,
    _default_tag: &str,
) -> String {
    let mut container_style = style.to_string();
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
        default_class.to_owned()
    } else {
        format!("{} {}", default_class, align_class)
    };
    format!(
        r#"<div id="{}" class="{}" style="{}">"#,
        html_escape(&container.name),
        html_escape(&class_attr),
        html_escape(&container_style)
    )
}
