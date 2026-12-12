//! Frame container rendering.
//!
//! Renders as `<fieldset class="vb6-frame">` with `<legend>`.

use crate::layout::model::LayoutContainer;
use crate::layout::renderer::common::{align_class_name, html_escape, process_mnemonic};

/// Render a Frame container to HTML.
pub fn render(container: &LayoutContainer, style: &str) -> String {
    let caption = container.caption.as_deref().unwrap_or("");
    let mut frame_style = style.to_string();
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
    let mut html = String::new();
    html.push_str(&format!(
        r#"<fieldset id="{}" class="{}" style="{}">"#,
        html_escape(&container.name),
        html_escape(&class_attr),
        html_escape(&frame_style)
    ));
    let legend_caption = process_mnemonic(caption);
    html.push_str(&format!("<legend>{}</legend>", legend_caption));
    html
}
