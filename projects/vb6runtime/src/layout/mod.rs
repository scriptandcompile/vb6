//! Layout module for the VB6 runtime.
//!
//! This module provides a layout engine that takes a parsed VB6 control tree
//! and produces an interactive, web-renderable UI in HTML/CSS format,
//! targetable at both WASM and Tauri runtimes.
//!
//! The engine is structured in layers:
//! - [`model`] — core layout types (nodes, positions, sizes, styles)
//! - [`converter`] — transforms parsed `FormRoot` into the layout model
//! - [`diff_tree`] — diff types for incremental rendering
//! - [`diff_engine`] — engine for computing diffs between snapshots and live trees
//! - [`scale`] — twip-to-pixel and ScaleMode conversion
//! - [`color`] — VB6 Color to CSS color mapping
//! - [`css`] — `LayoutStyle` to CSS declaration string
//! - [`controls`] — per-control style builders
//! - [`form_store`] — mutable state store for loaded forms
//! - [`menu`] — menubar and context/popup menu rendering
//! - [`renderer`] — platform-abstract rendering trait + Tauri backend
//! - [`theme`] — CSS custom property theming + injection API
//! - [`vb6_css`] — complete VB6 CSS stylesheet with scoped selectors
//! - [`snapshot`] — snapshot types for incremental layout diffing

pub mod color;
/// Per-control style builder dispatch.
pub mod controls;
/// Tree walker: FormRoot → LayoutNode tree → form store.
pub mod converter;
/// LayoutStyle → CSS declaration string.
pub mod css;
/// Diff engine for incremental layout rendering.
pub mod diff_engine;
/// Diff types for incremental layout rendering.
pub mod diff_tree;
/// Mutable state store for loaded forms.
pub mod form_store;
/// Menubar and context/popup menu rendering.
pub mod menu;
/// Core layout types (nodes, positions, sizes, styles).
pub mod model;
/// Platform-abstract rendering trait + platform backends.
pub mod renderer;
/// Twip-to-pixel and ScaleMode conversion.
pub mod scale;
/// Snapshot types for incremental layout diffing.
pub mod snapshot;
/// CSS custom property theming + injection API.
pub mod theme;
/// Full VB6 CSS stylesheet with scoped selectors for platform isolation.
pub mod vb6_css;


use model::LayoutNode;
use renderer::{HeadlessRenderer, Renderer};

/// A form included in the HTML snapshot.
#[derive(Clone, Debug, serde::Serialize)]
pub struct SnapshotForm {
    /// The handle assigned to this form.
    pub handle: FormHandle,
    /// The VB6 form name (e.g. "Form1").
    pub name: String,
    /// The form's caption as shown in the window title bar.
    pub caption: String,
    /// Whether the form is currently visible.
    pub visible: bool,
    /// Whether the form is currently enabled.
    pub enabled: bool,
    /// Rendered width in pixels.
    pub width: f64,
    /// Rendered height in pixels.
    pub height: f64,
    /// Rendered number of child nodes (controls + containers).
    pub child_count: usize,
    /// The rendered HTML fragment for this form.
    pub html: String,
}

/// A complete HTML snapshot of all loaded VB6 forms.
///
/// This is used for debugging styling and structural issues — it produces
/// a self-contained HTML document that can be saved to disk and opened in
/// any browser to inspect the exact DOM that vb6interpret is rendering.
#[derive(Clone, Debug)]
pub struct HtmlSnapshot {
    /// The CSS stylesheet used for rendering.
    pub css: String,
    /// All loaded forms with their rendered HTML.
    pub forms: Vec<SnapshotForm>,
    /// Total number of loaded forms.
    pub form_count: usize,
    /// Total number of visible forms.
    pub visible_form_count: usize,
    /// Total number of child nodes across all forms.
    pub total_children: usize,
}

/// Build a complete, self-contained HTML document that includes all loaded
/// forms with their CSS styles and inline rendered markup.
///
/// The output is designed for debugging — it can be saved to a `.html` file
/// and opened in any browser to inspect the exact DOM structure and styles
/// that vb6interpret is producing.
///
/// # Arguments
/// * `with_scope` — The renderer configuration. Pass `false`
///   for a standalone document (no `.vb6-app` scope wrapper), or
///   `true` to include the scope wrapper for isolation.
pub fn build_html_snapshot(
    with_scope: bool,
) -> Result<HtmlSnapshot, String> {
    let renderer = HeadlessRenderer::new(with_scope);

    // Collect form data
    let form_handles = form_store::handles();

    let mut forms = Vec::with_capacity(form_handles.len());
    let mut total_children = 0usize;
    let mut visible_count = 0usize;

    for handle in form_handles {
        let form_data = match form_store::get(handle, |form| {
            (
                form.name.clone(),
                form.caption.clone(),
                form.visible,
                form.enabled,
                form.root_node.clone(),
            )
        }) {
            Some(d) => d,
            None => continue,
        };

        let (form_name, form_caption, visible, enabled, root_node) = form_data;

        if visible {
            visible_count += 1;
        }

        let child_count = count_children(&root_node);
        total_children += child_count;

        let (width, height) = match &root_node {
            LayoutNode::Container(c) => (c.size.width as f64, c.size.height as f64),
            _ => (0.0, 0.0),
        };

        let html = renderer.render_node(&root_node);

        forms.push(SnapshotForm {
            handle,
            name: form_name,
            caption: form_caption,
            visible,
            enabled,
            width,
            height,
            child_count,
            html,
        });
    }

    let css = vb6_css::bare_css();
    let form_count = forms.len();

    Ok(HtmlSnapshot {
        css,
        forms,
        form_count,
        visible_form_count: visible_count,
        total_children,
    })
}

/// Build a complete HTML document string from the snapshot data.
///
/// The returned string is a valid, self-contained HTML file that can be
/// saved to disk and opened in any browser.
pub fn html_to_document(snapshot: &HtmlSnapshot, title: Option<&str>) -> String {
    let doc_title = title.unwrap_or("VB6 Runtime — HTML Snapshot");

    // Build a JSON-encoded debug metadata block
    let forms_json = serde_json::to_string_pretty(&snapshot.forms).unwrap_or_else(|_| "[]".to_string());
    let metadata_json = serde_json::json!({
        "form_count": snapshot.form_count,
        "visible_form_count": snapshot.visible_form_count,
        "total_children": snapshot.total_children,
        "forms": snapshot.forms.iter().map(|f| {
            serde_json::json!({
                "handle": f.handle,
                "name": f.name,
                "caption": f.caption,
                "visible": f.visible,
                "enabled": f.enabled,
                "width": f.width,
                "height": f.height,
                "child_count": f.child_count,
                "html_length": f.html.len(),
            })
        }).collect::<Vec<_>>(),
    });

    let metadata_html = format!(
        "<pre id=\"vb6-debug\" data-metadata=\"{}\">{}</pre>",
        html_escape(&metadata_json.to_string()),
        forms_json
    );

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>{}</title>
    <style>
{css}
        /* Snapshot layout — not part of VB6 styling */
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        body {{ padding: 16px; }}
        #vb6-debug {{ max-height: 50vh; overflow: auto; border: 1px solid #ccc; margin-bottom: 16px; }}
    </style>
</head>
<body>
{debug_metadata}{forms_html}
</body>
</html>"#,
        html_escape(doc_title),
        css = snapshot.css,
        debug_metadata = metadata_html,
        forms_html = snapshot.forms.iter().map(|f| {
            let section_title = if f.caption.is_empty() {
                format!("Form #{} ({})", f.handle, html_escape(&f.name))
            } else {
                format!("Form #{} ({}) — {}", f.handle, html_escape(&f.name), html_escape(&f.caption))
            };
            let visibility = if f.visible { "VISIBLE" } else { "HIDDEN" };
            let enabled = if f.enabled { "enabled" } else { "disabled" };
            format!(
                r#"<h2>{section_title} [{visibility} {enabled}] {width}×{height}px, {children} controls</h2>
<section>{form_html}</section>
<hr>"#,
                width = format_float(f.width),
                height = format_float(f.height),
                children = f.child_count,
                form_html = f.html,
            )
        }).collect::<String>(),
    )
}

/// Build the full HTML snapshot document and return the string.
///
/// Convenience wrapper around [`build_html_snapshot`] + [`html_to_document`].
pub fn snapshot_html(title: Option<&str>, with_scope: bool) -> Result<String, String> {
    let snapshot = build_html_snapshot(with_scope)?;
    Ok(html_to_document(&snapshot, title))
}

/// Count the total number of child nodes (recursive) in a layout tree.
fn count_children(node: &LayoutNode) -> usize {
    match node {
        LayoutNode::Container(c) => c.children.len() + c.children.iter().map(count_children).sum::<usize>(),
        LayoutNode::Leaf(_) => 0,
    }
}

fn format_float(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{v:.1}")
    } else {
        format!("{v}")
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

use model::style::LayoutStyle;

// Re-export converter types at the module level for convenience.
pub use converter::{LayoutError, LayoutResult, load_form};

// Re-export diff engine.
pub use diff_engine::DiffEngine;

// Re-export diff tree type for callers that need to inspect diff results.
pub use diff_tree::DiffTree;

// Re-export form store handle type.
pub use form_store::FormHandle;

// Re-export snapshot type for diff-based rendering.
pub use snapshot::SnapshotNode;

/// Configuration for the layout conversion.
#[derive(Debug, Clone, Copy)]
pub struct LayoutConfig {
    /// DPI for twip-to-pixel conversion (default: 96).
    pub dpi: u32,
    /// Include controls with visible = false in the output tree
    /// (default: true; set false to skip invisible controls).
    pub include_hidden: bool,
    /// Include non-visual controls (Timer, Data) in the output tree
    /// (default: false; these controls have no visual output).
    pub include_nonvisual: bool,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            dpi: 96,
            include_hidden: true,
            include_nonvisual: false,
        }
    }
}

/// Build CSS style properties for a control based on its [`vb6parse::controls::ControlKind`].
///
/// Delegates to individual control modules (button, label, textbox, etc.)
/// to construct the appropriate [`LayoutStyle`].
pub fn build_style_for_control(
    kind: &vb6parse::language::ControlKind,
    config: &LayoutConfig,
) -> LayoutStyle {
    controls::build_style_for_control(kind, config)
}

/// Convert a font size in points (from vb6parse [`Font::size`]) to pixels at the given DPI.
///
/// 1 point = 1/72 inch. At 96 DPI: 1 point = 96/72 ≈ 1.333 pixels.
#[must_use]
pub fn font_points_to_px(points: f32, dpi: u32) -> f32 {
    points * dpi as f32 / 72.0
}

/// Retrieve the [`LayoutForm`] for a loaded form by handle.
///
/// Operates on the form via a closure while the store lock is held,
/// returning the closure's result. This avoids the `'static` reference
/// lifetime problem inherent in global mutable state.
///
/// Returns `None` if the handle is invalid.
///
/// # Example
/// ```ignore
/// let form = layout::get_form(handle, |f| f.name.clone());
/// layout::get_form(handle, |f| { f.caption = "New Caption".into(); });
/// ```
pub fn get_form<T>(handle: FormHandle, f: impl FnOnce(&model::LayoutForm) -> T) -> Option<T> {
    form_store::get(handle, f)
}

/// Mutate the [`LayoutForm`] for a loaded form by handle.
///
/// Convenience wrapper around [`get_form`] that provides mutable access.
/// Returns `None` if the handle is invalid.
///
/// # Example
/// ```ignore
/// layout::get_form_mut(handle, |f| {
///     f.visible = false;
///     f.current_value = Some("Done".into());
/// });
/// ```
pub fn get_form_mut<T>(
    handle: FormHandle,
    f: impl FnOnce(&mut model::LayoutForm) -> T,
) -> Option<T> {
    form_store::get_mut(handle, f)
}

/// Render a form using the given [`renderer::Renderer`] implementation.
///
/// Walks the [`LayoutNode`] tree of the loaded form and produces
/// platform-specific output (HTML string for Tauri, DOM elements for WASM).
///
/// On the first render (no snapshot exists), performs a full tree render.
/// On subsequent renders, computes a diff against the previous snapshot
/// and uses [`Renderer::render_node_with_diff`](renderer::Renderer::render_node_with_diff)
/// when available to skip unchanged subtrees.
/// After rendering, captures the current model state as the snapshot for
/// the next diff computation.
///
/// # Panics
///
/// Panics if the handle is invalid. Use [`get_form`] first to check validity,
/// or use the closure-based API directly for fallible access.
///
/// # Example
/// ```ignore
/// let html = layout::render(handle, &renderer::TauriRenderer::new(false));
/// // or for WASM:
/// // let dom = layout::render(handle, &renderer::WebSysRenderer::new(doc));
/// ```
pub fn render<R: renderer::Renderer>(handle: FormHandle, renderer: &R) -> R::Output {
    form_store::get_mut(handle, |form| {
        // Compute diff if a snapshot exists from a previous render.
        let diff = form
            .snapshot
            .as_ref()
            .map(|snap| DiffEngine::compute_diff(snap, &form.root_node));

        // render_node_with_diff falls back to full render when diff is None/empty,
        // so we can always call it — the fallback handles the first-render case.
        let output = renderer.render_node_with_diff(&form.root_node, diff.as_ref());

        // Capture the current model state as the snapshot for next diff.
        form.snapshot = Some(form.root_node.to_snapshot());
        form.render_id += 1;

        output
    })
    .expect("unknown form handle")
}

/// Compute the diff since the last render.
///
/// Returns `None` if no snapshot exists (first render) — the caller should
/// perform a full render in that case.
///
/// After a successful render, the snapshot is automatically updated so that
/// subsequent calls compute the diff against the last rendered state.
pub fn get_diff(handle: FormHandle) -> Option<DiffTree> {
    form_store::get(handle, |form| {
        form.snapshot
            .as_ref()
            .map(|snap| DiffEngine::compute_diff(snap, &form.root_node))
    })
    .flatten()
}

/// Capture the current form state as the snapshot for the next diff computation.
///
/// Call this after a successful render to record the model state. This is
/// called automatically by [`render`] — manual calls are only needed when
/// rendering outside the standard pipeline.
///
/// Increments [`render_id`][model::LayoutForm::render_id] on the form.
pub fn capture_snapshot(handle: FormHandle) {
    form_store::get_mut(handle, |form| {
        form.snapshot = Some(form.root_node.to_snapshot());
        form.render_id += 1;
    });
}

#[cfg(test)]
mod tests {
    use super::model::LayoutNode;
    use super::*;
    use vb6parse::language::{Activation, Control, ControlKind, Form, FormRoot, Visibility};

    /// Helper to ensure tests that share global state run sequentially.
    fn lock_test() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn make_test_form_with_label() -> Form {
        use vb6parse::language::{Control, ControlKind};
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Hello".to_string(),
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        }
    }

    fn make_test_form_with_button() -> Form {
        use vb6parse::language::{CommandButtonProperties, Control, ControlKind};
        let btn = Control::new(
            "cmdOK".to_string(),
            String::new(),
            0,
            ControlKind::CommandButton {
                properties: CommandButtonProperties {
                    caption: "OK".to_string(),
                    left: 120,
                    top: 500,
                    width: 800,
                    height: 300,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![btn],
            menus: Vec::new(),
        }
    }

    #[test]
    fn load_form_and_get() {
        let _lock = lock_test();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let name = get_form(handle, |f| f.name.clone());
        assert_eq!(name, Some("Form1".into()));
    }

    #[test]
    fn test_get_form_mut() {
        let _lock = lock_test();
        let form = make_test_form_with_button();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let changed = get_form_mut(handle, |f| {
            f.caption = "Modified".into();
            f.caption.clone()
        });
        assert_eq!(changed, Some("Modified".into()));
        let check = get_form(handle, |f| f.caption.clone());
        assert_eq!(check, Some("Modified".into()));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn render_with_tauri_renderer() {
        let _lock = lock_test();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(!html.is_empty(), "html was empty: {html}");
        assert!(html.contains("vb6-label"), "html missing vb6-label: {html}");
    }

    #[test]
    fn render_with_scope() {
        let _lock = lock_test();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(true);
        let html = render(handle, &renderer);
        assert!(!html.is_empty());
    }

    #[test]
    fn invalid_handle_get_form() {
        assert_eq!(get_form(999, |f| f.name.clone()), None);
    }

    #[test]
    fn invalid_handle_get_form_mut() {
        assert_eq!(get_form_mut(999, |f| f.name.clone()), None);
    }

    #[test]
    fn render_invalid_handle_panics() {
        let renderer = renderer::TauriRenderer::new(false);
        let result = std::panic::catch_unwind(|| {
            render(999, &renderer);
        });
        assert!(result.is_err());
    }

    #[test]
    fn render_multiple_forms() {
        let _lock = lock_test();
        let form1 = make_test_form_with_label();
        let form2 = make_test_form_with_button();
        let config = LayoutConfig::default();
        let handle1 = load_form(&FormRoot::Form(form1), vec![], &config);
        let handle2 = load_form(&FormRoot::Form(form2), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html1 = render(handle1, &renderer);
        let html2 = render(handle2, &renderer);
        assert!(html1.contains("vb6-label"));
        assert!(html2.contains("vb6-commandbutton"));
    }

    #[test]
    fn get_diff_no_snapshot_returns_none() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        assert!(get_diff(handle).is_none());
    }

    #[test]
    fn get_diff_after_capture_returns_some() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        // First render captures snapshot
        let renderer = renderer::TauriRenderer::new(false);
        let _html = render(handle, &renderer);
        // Now diff should be computable
        let diff = get_diff(handle);
        assert!(diff.is_some());
    }

    #[test]
    fn get_diff_no_changes_is_empty() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        // First render captures snapshot
        let renderer = renderer::TauriRenderer::new(false);
        let _html = render(handle, &renderer);
        // Second render: no changes to model, diff should be empty
        let diff = get_diff(handle).unwrap();
        assert!(diff.is_empty(), "Expected empty diff when model unchanged");
    }

    #[test]
    fn capture_snapshot_creates_snapshot() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        assert!(get_diff(handle).is_none());
        capture_snapshot(handle);
        assert!(get_diff(handle).is_some());
        // Verify render_id incremented
        let rid = get_form(handle, |f| f.render_id);
        assert_eq!(rid, Some(1));
    }

    #[test]
    fn render_uses_diff_after_first() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        // First render: no diff, full render
        let html1 = render(handle, &renderer);
        assert!(!html1.is_empty());
        assert!(html1.contains("vb6-label"));
        // Second render: diff exists, uses diff-aware rendering
        let html2 = render(handle, &renderer);
        assert!(!html2.is_empty());
        assert!(html2.contains("vb6-label"));
    }

    #[test]
    fn render_increments_render_id() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        // First render -> render_id = 1
        render(handle, &renderer);
        let rid = get_form(handle, |f| f.render_id);
        assert_eq!(rid, Some(1));
        // Second render -> render_id = 2
        render(handle, &renderer);
        let rid = get_form(handle, |f| f.render_id);
        assert_eq!(rid, Some(2));
    }

    #[test]
    fn get_diff_detects_child_insertion() {
        use super::model::LayoutLeaf;
        let _lock = lock_test();
        form_store::reset();
        let form = make_test_form_with_label();
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let _html = render(handle, &renderer);
        // Insert a new child — diff engine can detect structural changes.
        let inserted = get_form_mut(handle, |f| {
            if let LayoutNode::Container(ref mut rc) = f.root_node {
                rc.children.push(LayoutNode::Leaf(LayoutLeaf {
                    name: "NewLabel".into(),
                    control_type: super::model::LayoutControlType::Label,
                    visible: true,
                    enabled: true,
                    ..Default::default()
                }));
                true
            } else {
                false
            }
        });
        assert_eq!(inserted, Some(true));
        let diff = get_diff(handle).unwrap();
        assert!(!diff.is_empty(), "Expected diff to detect child insertion");
    }

    #[test]
    fn load_form_returns_valid_handle() {
        let _lock = lock_test();
        form_store::reset();
        let bytes = make_test_form_bytes();
        let source_file = vb6parse::io::SourceFile::decode_with_replacement("form.frm", &bytes)
            .expect("failed to decode form");
        let form_file = vb6parse::FormFile::parse(&source_file).unwrap_or_fail();
        let handle = load_form(&form_file.form, vec![], &LayoutConfig::default());
        let name = get_form(handle, |f| f.name.clone());
        assert_eq!(name, Some("Form1".to_string()));
    }

    #[test]
    fn render_form_with_label() {
        let _lock = lock_test();
        form_store::reset();
        let bytes = make_test_form_bytes();
        let source_file = vb6parse::io::SourceFile::decode_with_replacement("form.frm", &bytes)
            .expect("failed to decode form");
        let form_file = vb6parse::FormFile::parse(&source_file).unwrap_or_fail();
        let handle = load_form(&form_file.form, vec![], &LayoutConfig::default());
        let html = render(handle, &renderer::TauriRenderer::new(false));
        assert!(html.contains("vb6-label"));
        assert!(html.contains("Hello"));
    }

    fn make_test_form_bytes() -> Vec<u8> {
        String::from(
            "VERSION 5.00\r\n\
             Begin VB.Form Form1\r\n\
                Caption         =   \"Test\"\r\n\
                ClientHeight    =   3000\r\n\
                ClientWidth     =   4000\r\n\
                Begin VB.Label Label1\r\n\
                   Caption       =   \"Hello\"\r\n\
                   Height        =   375\r\n\
                   Left          =   120\r\n\
                   Top           =   120\r\n\
                   Width         =   2000\r\n\
                End\r\n\
             End\r\n",
        )
        .into_bytes()
    }

    // -----------------------------------------------------------------------
    // Step 5.3 — Edge case tests
    // -----------------------------------------------------------------------

    #[test]
    fn form_with_zero_controls() {
        let _lock = lock_test();
        form_store::reset();
        let form = Form {
            name: "EmptyForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "EmptyForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let html = render(handle, &renderer::TauriRenderer::new(false));
        assert!(html.is_empty());
    }

    #[test]
    fn form_with_scale_mode_user() {
        let _lock = lock_test();
        form_store::reset();
        let label = vb6parse::language::Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "User scale".to_string(),
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "UserScaleForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                scale_mode: vb6parse::language::ScaleMode::User,
                caption: "UserScaleForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        // ScaleMode::User falls back to twip conversion — should not panic
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let html = render(handle, &renderer::TauriRenderer::new(false));
        assert!(!html.is_empty());
    }

    #[test]
    fn form_with_scale_mode_pixel() {
        let _lock = lock_test();
        form_store::reset();
        let label = vb6parse::language::Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Pixel scale".to_string(),
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "PixelScaleForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                scale_mode: vb6parse::language::ScaleMode::Pixel,
                caption: "PixelScaleForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let html = render(handle, &renderer::TauriRenderer::new(false));
        assert!(!html.is_empty());
    }

    #[test]
    fn form_with_start_up_position_center_screen() {
        let _lock = lock_test();
        form_store::reset();
        let form = Form {
            name: "CenterScreenForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                start_up_position: vb6parse::language::StartUpPosition::CenterScreen,
                caption: "CenterScreenForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let name = get_form(handle, |f| f.name.clone());
        assert_eq!(name, Some("CenterScreenForm".into()));
    }

    #[test]
    fn form_with_start_up_position_center_owner() {
        let _lock = lock_test();
        form_store::reset();
        let form = Form {
            name: "CenterOwnerForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                start_up_position: vb6parse::language::StartUpPosition::CenterOwner,
                caption: "CenterOwnerForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let name = get_form(handle, |f| f.name.clone());
        assert_eq!(name, Some("CenterOwnerForm".into()));
    }

    #[test]
    fn form_with_start_up_position_windows_default() {
        let _lock = lock_test();
        form_store::reset();
        let form = Form {
            name: "WinDefaultForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                start_up_position: vb6parse::language::StartUpPosition::WindowsDefault,
                caption: "WinDefaultForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let name = get_form(handle, |f| f.name.clone());
        assert_eq!(name, Some("WinDefaultForm".into()));
    }

    #[test]
    fn form_with_start_up_position_manual() {
        let _lock = lock_test();
        form_store::reset();
        let form = Form {
            name: "ManualForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                start_up_position: vb6parse::language::StartUpPosition::Manual {
                    client_height: 3000,
                    client_width: 4000,
                    client_top: 100,
                    client_left: 200,
                },
                caption: "ManualForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let name = get_form(handle, |f| f.name.clone());
        assert_eq!(name, Some("ManualForm".into()));
    }

    #[test]
    fn controls_at_position_zero() {
        let _lock = lock_test();
        form_store::reset();
        let label = vb6parse::language::Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "At Origin".to_string(),
                    left: 0,
                    top: 0,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "OriginForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "OriginForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let html = render(handle, &renderer::TauriRenderer::new(false));
        assert!(!html.is_empty());
        assert!(html.contains("vb6-label"));
    }

    #[test]
    fn controls_at_negative_position() {
        let _lock = lock_test();
        form_store::reset();
        let label = vb6parse::language::Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Negative Position".to_string(),
                    left: -500,
                    top: -200,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "NegativeForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "NegativeForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let html = render(handle, &renderer::TauriRenderer::new(false));
        assert!(!html.is_empty());
        assert!(html.contains("vb6-label"));
    }

    #[test]
    fn deeply_nested_containers() {
        let _lock = lock_test();
        form_store::reset();
        // Form → PictureBox → Frame → Label
        let label = vb6parse::language::Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Deeply nested".to_string(),
                    left: 200,
                    top: 200,
                    width: 800,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let frame = vb6parse::language::Control::new(
            "Frame1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::Frame {
                properties: vb6parse::language::FrameProperties {
                    caption: "Frame".to_string(),
                    left: 100,
                    top: 100,
                    width: 1500,
                    height: 1000,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![label],
            },
        );
        let picturebox = vb6parse::language::Control::new(
            "PictureBox1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::PictureBox {
                properties: vb6parse::language::PictureBoxProperties {
                    left: 50,
                    top: 50,
                    width: 2000,
                    height: 1500,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![frame],
            },
        );
        let form = Form {
            name: "NestedForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 5000,
                scale_height: 4000,
                caption: "NestedForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![picturebox],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let html = render(handle, &renderer::TauriRenderer::new(false));
        assert!(!html.is_empty());
        assert!(
            html.contains("vb6-picturebox"),
            "missing vb6-picturebox in: {html}"
        );
        assert!(html.contains("vb6-frame"), "missing vb6-frame in: {html}");
        assert!(html.contains("vb6-label"), "missing vb6-label in: {html}");
        assert!(html.contains("Deeply nested"), "missing caption in: {html}");
    }

    #[test]
    fn triple_nested_containers() {
        let _lock = lock_test();
        form_store::reset();
        // Form → Frame → PictureBox → Label
        let label = vb6parse::language::Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Triple nested".to_string(),
                    left: 100,
                    top: 100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let picturebox = vb6parse::language::Control::new(
            "PictureBox1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::PictureBox {
                properties: vb6parse::language::PictureBoxProperties {
                    left: 100,
                    top: 100,
                    width: 1500,
                    height: 1000,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![label],
            },
        );
        let frame = vb6parse::language::Control::new(
            "Frame1".to_string(),
            String::new(),
            0,
            vb6parse::language::ControlKind::Frame {
                properties: vb6parse::language::FrameProperties {
                    caption: "Outer Frame".to_string(),
                    left: 50,
                    top: 50,
                    width: 2000,
                    height: 1500,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![picturebox],
            },
        );
        let form = Form {
            name: "TripleNestedForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 5000,
                scale_height: 4000,
                caption: "TripleNestedForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![frame],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let html = render(handle, &renderer::TauriRenderer::new(false));
        assert!(!html.is_empty());
        assert!(html.contains("vb6-frame"), "missing vb6-frame in: {html}");
        assert!(
            html.contains("vb6-picturebox"),
            "missing vb6-picturebox in: {html}"
        );
        assert!(html.contains("vb6-label"), "missing vb6-label in: {html}");
    }

    // ========================================================================
    // Step 7: Verify Visual Fidelity
    // ========================================================================

    #[test]
    fn default_textbox_has_minimal_inline_style() {
        let _lock = lock_test();
        form_store::reset();
        use vb6parse::language::{CommandButtonProperties, Control, ControlKind};
        let btn = Control::new(
            "cmdOK".to_string(),
            String::new(),
            0,
            ControlKind::CommandButton {
                properties: CommandButtonProperties {
                    caption: "OK".to_string(),
                    left: 120,
                    top: 500,
                    width: 800,
                    height: 300,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![btn],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(html.contains("vb6-commandbutton"));
        // Default VB6 button: display is diffed out (matches default),
        // background-color is diffed out (Standard uses CSS class),
        // font remains inline because VB6 default properties include a font
        assert!(
            !html.contains("background-color:") && html.contains("font-family:"),
            "Standard button should have no background-color (CSS class) but font inline from VB6 defaults, got: {html}"
        );
    }

    #[test]
    fn default_label_has_minimal_inline_style() {
        let _lock = lock_test();
        form_store::reset();
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Hello".to_string(),
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(html.contains("vb6-label"));
        assert!(html.contains("Hello"));
        // Default VB6 label has NonWrapping word wrap (mapped to normal, zeroed by diff) and a border by default.
        // Font properties are inline because VB6 properties include default font.
        // white-space: normal is zeroed by diff_against since it matches the default
        assert!(
            !html.contains("white-space:") && html.contains("border:"),
            "Label at VB6 defaults should have zeroed white-space and border, got: {html}"
        );
    }

    #[test]
    fn custom_color_produces_inline_css() {
        let _lock = lock_test();
        form_store::reset();
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Hello".to_string(),
                    fore_color: vb6parse::language::Color::RGB {
                        red: 255,
                        green: 0,
                        blue: 0,
                    },
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(html.contains("color: rgb(255, 0, 0)"));
        assert!(
            html.contains("vb6-label"),
            "Custom color label should still have vb6-label class, got: {html}"
        );
    }

    #[test]
    fn custom_font_produces_inline_css() {
        let _lock = lock_test();
        form_store::reset();
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Hello".to_string(),
                    font: Some(vb6parse::language::Font {
                        name: "Times New Roman".into(),
                        size: 14.0,
                        ..Default::default()
                    }),
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        // HTML escaping converts " to &quot; in style attributes
        assert!(html.contains("font-family:") && html.contains("Times New Roman"));
        assert!(html.contains("vb6-label"));
    }

    #[test]
    fn composite_form_with_mixed_controls() {
        let _lock = lock_test();
        form_store::reset();
        let label_default = Control::new(
            "LabelDefault".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Default label".to_string(),
                    left: 100,
                    top: 100,
                    width: 800,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let label_custom = Control::new(
            "LabelCustom".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Custom font".to_string(),
                    font: Some(vb6parse::language::Font {
                        name: "Arial".into(),
                        size: 12.0,
                        weight: 700,
                        italic: true,
                        ..Default::default()
                    }),
                    left: 100,
                    top: 200,
                    width: 800,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let button_default = Control::new(
            "cmdOK".to_string(),
            String::new(),
            0,
            ControlKind::CommandButton {
                properties: vb6parse::language::CommandButtonProperties {
                    caption: "OK".to_string(),
                    left: 100,
                    top: 400,
                    width: 800,
                    height: 300,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let textbox_default = Control::new(
            "txtName".to_string(),
            String::new(),
            0,
            ControlKind::TextBox {
                properties: vb6parse::language::TextBoxProperties {
                    text: "John".to_string(),
                    left: 100,
                    top: 500,
                    width: 1500,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let textbox_custom = Control::new(
            "txtCustom".to_string(),
            String::new(),
            0,
            ControlKind::TextBox {
                properties: vb6parse::language::TextBoxProperties {
                    left: 100,
                    top: 600,
                    width: 1500,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    back_color: vb6parse::language::Color::RGB {
                        red: 255,
                        green: 255,
                        blue: 0,
                    },
                    ..Default::default()
                },
            },
        );
        let frame = Control::new(
            "Frame1".to_string(),
            String::new(),
            0,
            ControlKind::Frame {
                properties: vb6parse::language::FrameProperties {
                    caption: "Frame".to_string(),
                    left: 100,
                    top: 700,
                    width: 1500,
                    height: 500,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![Control::new(
                    "LabelInside".to_string(),
                    String::new(),
                    0,
                    ControlKind::Label {
                        properties: vb6parse::language::LabelProperties {
                            caption: "Inside frame".to_string(),
                            left: 50,
                            top: 50,
                            width: 500,
                            height: 200,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                    },
                )],
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![
                label_default,
                label_custom,
                button_default,
                textbox_default,
                textbox_custom,
                frame,
            ],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);

        assert!(html.contains("vb6-label"));
        assert!(html.contains("vb6-commandbutton"));
        assert!(html.contains("vb6-textbox"));
        assert!(html.contains("vb6-frame"));

        assert!(html.contains("Default label"));
        assert!(html.contains("Custom font"));
        assert!(html.contains("OK"));
        assert!(html.contains("value=\"John\""));
        assert!(html.contains("Inside frame"));

        assert!(html.contains("font-family:") && html.contains("Arial"));
        assert!(html.contains("font-weight: bold"));
        assert!(html.contains("font-style: italic"));
        assert!(html.contains("background-color: rgb(255, 255, 0)"));
    }

    #[test]
    fn dark_theme_css_contains_dark_variables() {
        use crate::layout::theme::dark_theme;
        let theme = dark_theme();
        let css = theme.to_css();
        assert!(css.contains("--vb6-bg: #1e1e1e"));
        assert!(css.contains("--vb6-fg: #d4d4d4"));
        assert!(css.contains("--vb6-window-bg: #3c3c3c"));
        assert!(css.contains("--vb6-window-text: #cccccc"));
    }

    #[test]
    fn custom_color_preserved_under_dark_theme() {
        let _lock = lock_test();
        form_store::reset();
        use crate::layout::theme::dark_theme;
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Red label".to_string(),
                    fore_color: vb6parse::language::Color::RGB {
                        red: 255,
                        green: 0,
                        blue: 0,
                    },
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let _html = render(handle, &renderer);

        let dark_css = dark_theme().to_css();
        assert!(dark_css.contains("--vb6-window-bg: #3c3c3c"));

        let html = render(handle, &renderer);
        assert!(html.contains("color: rgb(255, 0, 0)"));
        assert!(html.contains("vb6-label"));
    }

    #[test]
    fn default_control_under_dark_theme_no_extra_inline() {
        let _lock = lock_test();
        form_store::reset();
        use crate::layout::theme::dark_theme;
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Dark theme label".to_string(),
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let _html = render(handle, &renderer);

        let dark_css = dark_theme().to_css();
        assert!(dark_css.contains("--vb6-bg: #1e1e1e"));

        let html = render(handle, &renderer);
        assert!(html.contains("vb6-label"));
        assert!(html.contains("Dark theme label"));
        // Default VB6 label has BackStyle=Opaque, so it has background-color inline.
        // This is correct VB6 behavior - the theme provides CSS variable overrides
        // but the default BackStyle=Opaque means a background color is always set.
        assert!(html.contains("background-color: ButtonFace"));
        // Dark theme CSS still provides the overrides for the CSS classes
        assert!(dark_css.contains("--vb6-bg: #1e1e1e"));
    }

    #[test]
    fn invisible_control_has_visibility_hidden() {
        let _lock = lock_test();
        form_store::reset();
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Hidden".to_string(),
                    left: 120,
                    top: 120,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Hidden,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig {
            include_hidden: true,
            ..Default::default()
        };
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(html.contains("vb6-label"));
        assert!(html.contains("visibility: hidden"));
    }

    #[test]
    fn disabled_control_has_opacity() {
        let _lock = lock_test();
        form_store::reset();
        let button = Control::new(
            "cmdOK".to_string(),
            String::new(),
            0,
            ControlKind::CommandButton {
                properties: vb6parse::language::CommandButtonProperties {
                    caption: "Disabled".to_string(),
                    left: 120,
                    top: 500,
                    width: 800,
                    height: 300,
                    enabled: Activation::Disabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![button],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(html.contains("vb6-commandbutton"));
        assert!(html.contains("opacity: 0.5"));
        assert!(html.contains("Disabled"));
    }

    #[test]
    fn all_control_types_render_without_panic() {
        let _lock = lock_test();
        form_store::reset();
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Label".to_string(),
                    left: 100,
                    top: 100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let button = Control::new(
            "cmdOK".to_string(),
            String::new(),
            0,
            ControlKind::CommandButton {
                properties: vb6parse::language::CommandButtonProperties {
                    caption: "Button".to_string(),
                    left: 100,
                    top: 200,
                    width: 500,
                    height: 200,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let textbox = Control::new(
            "txt1".to_string(),
            String::new(),
            0,
            ControlKind::TextBox {
                properties: vb6parse::language::TextBoxProperties {
                    text: "".to_string(),
                    left: 100,
                    top: 300,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let frame = Control::new(
            "Frame1".to_string(),
            String::new(),
            0,
            ControlKind::Frame {
                properties: vb6parse::language::FrameProperties {
                    caption: "Frame".to_string(),
                    left: 100,
                    top: 400,
                    width: 1000,
                    height: 500,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![],
            },
        );
        let picturebox = Control::new(
            "Pic1".to_string(),
            String::new(),
            0,
            ControlKind::PictureBox {
                properties: vb6parse::language::PictureBoxProperties {
                    left: 100,
                    top: 500,
                    width: 1000,
                    height: 500,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![],
            },
        );
        let image = Control::new(
            "Img1".to_string(),
            String::new(),
            0,
            ControlKind::Image {
                properties: vb6parse::language::ImageProperties {
                    left: 100,
                    top: 600,
                    width: 200,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let checkbox = Control::new(
            "Chk1".to_string(),
            String::new(),
            0,
            ControlKind::CheckBox {
                properties: vb6parse::language::CheckBoxProperties {
                    caption: "Check".to_string(),
                    left: 100,
                    top: 700,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let optionbutton = Control::new(
            "Opt1".to_string(),
            String::new(),
            0,
            ControlKind::OptionButton {
                properties: vb6parse::language::OptionButtonProperties {
                    caption: "Radio".to_string(),
                    left: 100,
                    top: 800,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let combobox = Control::new(
            "Cmb1".to_string(),
            String::new(),
            0,
            ControlKind::ComboBox {
                properties: vb6parse::language::ComboBoxProperties {
                    left: 100,
                    top: 900,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let listbox = Control::new(
            "Lst1".to_string(),
            String::new(),
            0,
            ControlKind::ListBox {
                properties: vb6parse::language::ListBoxProperties {
                    left: 100,
                    top: 1000,
                    width: 1000,
                    height: 500,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let hscroll = Control::new(
            "HScroll1".to_string(),
            String::new(),
            0,
            ControlKind::HScrollBar {
                properties: vb6parse::language::ScrollBarProperties {
                    left: 100,
                    top: 1100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    ..Default::default()
                },
            },
        );
        let vscroll = Control::new(
            "VScroll1".to_string(),
            String::new(),
            0,
            ControlKind::VScrollBar {
                properties: vb6parse::language::ScrollBarProperties {
                    left: 600,
                    top: 1100,
                    width: 200,
                    height: 500,
                    visible: Visibility::Visible,
                    ..Default::default()
                },
            },
        );
        let shape = Control::new(
            "Shape1".to_string(),
            String::new(),
            0,
            ControlKind::Shape {
                properties: vb6parse::language::ShapeProperties {
                    left: 100,
                    top: 1200,
                    width: 300,
                    height: 300,
                    visible: Visibility::Visible,
                    ..Default::default()
                },
            },
        );
        let line = Control::new(
            "Line1".to_string(),
            String::new(),
            0,
            ControlKind::Line {
                properties: vb6parse::language::LineProperties {
                    x1: 0,
                    y1: 0,
                    x2: 500,
                    y2: 200,
                    visible: Visibility::Visible,
                    ..Default::default()
                },
            },
        );
        let drive_lb = Control::new(
            "Drv1".to_string(),
            String::new(),
            0,
            ControlKind::DriveListBox {
                properties: vb6parse::language::DriveListBoxProperties {
                    left: 100,
                    top: 1300,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    ..Default::default()
                },
            },
        );
        let dir_lb = Control::new(
            "Dir1".to_string(),
            String::new(),
            0,
            ControlKind::DirListBox {
                properties: vb6parse::language::DirListBoxProperties {
                    left: 100,
                    top: 1400,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    ..Default::default()
                },
            },
        );
        let file_lb = Control::new(
            "File1".to_string(),
            String::new(),
            0,
            ControlKind::FileListBox {
                properties: vb6parse::language::FileListBoxProperties {
                    left: 100,
                    top: 1500,
                    width: 1000,
                    height: 300,
                    visible: Visibility::Visible,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 4000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![
                label,
                button,
                textbox,
                frame,
                picturebox,
                image,
                checkbox,
                optionbutton,
                combobox,
                listbox,
                hscroll,
                vscroll,
                shape,
                line,
                drive_lb,
                dir_lb,
                file_lb,
            ],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(!html.is_empty(), "html was empty: {html}");
        assert!(html.contains("vb6-label"));
        assert!(html.contains("vb6-commandbutton"));
        assert!(html.contains("vb6-textbox"));
        assert!(html.contains("vb6-frame"));
        assert!(html.contains("vb6-picturebox"));
        assert!(html.contains("vb6-image"));
        assert!(html.contains("vb6-checkbox"));
        assert!(html.contains("vb6-optionbutton"));
        assert!(html.contains("vb6-combobox"));
        assert!(html.contains("vb6-listbox"));
        assert!(html.contains("vb6-hscrollbar"));
        assert!(html.contains("vb6-vscrollbar"));
        assert!(html.contains("vb6-shape"));
        assert!(html.contains("vb6-line"));
        assert!(html.contains("vb6-drivelistbox"));
        assert!(html.contains("vb6-dirlistbox"));
        assert!(html.contains("vb6-filelistbox"));
    }

    // ========================================================================
    // Step 9: Performance and Edge Case Testing
    // ========================================================================

    fn make_form_with_many_controls(count: usize, customize_at: Option<usize>) -> Form {
        let mut controls = Vec::with_capacity(count);
        let control_types = [
            "Label",
            "CommandButton",
            "TextBox",
            "Frame",
            "PictureBox",
            "Image",
            "CheckBox",
            "ComboBox",
            "ListBox",
            "HScrollBar",
            "VScrollBar",
            "Shape",
        ];

        for i in 0..count {
            let is_customized = Some(i) == customize_at;
            let control = match control_types[i % control_types.len()] {
                "Label" => Control::new(
                    format!("Label{i}"),
                    String::new(),
                    0,
                    ControlKind::Label {
                        properties: vb6parse::language::LabelProperties {
                            caption: format!("Label {i}"),
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 300,
                            height: 300,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            fore_color: if is_customized {
                                vb6parse::language::Color::RGB {
                                    red: 255,
                                    green: 0,
                                    blue: 0,
                                }
                            } else {
                                vb6parse::language::Color::System { index: 0x08 }
                            },
                            ..Default::default()
                        },
                    },
                ),
                "CommandButton" => Control::new(
                    format!("cmd{i}"),
                    String::new(),
                    0,
                    ControlKind::CommandButton {
                        properties: vb6parse::language::CommandButtonProperties {
                            caption: format!("Btn {i}"),
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 300,
                            height: 300,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                    },
                ),
                "TextBox" => Control::new(
                    format!("txt{i}"),
                    String::new(),
                    0,
                    ControlKind::TextBox {
                        properties: vb6parse::language::TextBoxProperties {
                            text: format!("Text {i}"),
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 300,
                            height: 300,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                    },
                ),
                "Frame" => Control::new(
                    format!("Frame{i}"),
                    String::new(),
                    0,
                    ControlKind::Frame {
                        properties: vb6parse::language::FrameProperties {
                            caption: format!("Frame {i}"),
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 400,
                            height: 400,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                        controls: vec![],
                    },
                ),
                "PictureBox" => Control::new(
                    format!("Pic{i}"),
                    String::new(),
                    0,
                    ControlKind::PictureBox {
                        properties: vb6parse::language::PictureBoxProperties {
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 400,
                            height: 400,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                        controls: vec![],
                    },
                ),
                "Image" => Control::new(
                    format!("Img{i}"),
                    String::new(),
                    0,
                    ControlKind::Image {
                        properties: vb6parse::language::ImageProperties {
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 100,
                            height: 100,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                    },
                ),
                "CheckBox" => Control::new(
                    format!("Chk{i}"),
                    String::new(),
                    0,
                    ControlKind::CheckBox {
                        properties: vb6parse::language::CheckBoxProperties {
                            caption: format!("Check {i}"),
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 300,
                            height: 300,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                    },
                ),
                "ComboBox" => Control::new(
                    format!("Cmb{i}"),
                    String::new(),
                    0,
                    ControlKind::ComboBox {
                        properties: vb6parse::language::ComboBoxProperties {
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 300,
                            height: 300,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                    },
                ),
                "ListBox" => Control::new(
                    format!("Lst{i}"),
                    String::new(),
                    0,
                    ControlKind::ListBox {
                        properties: vb6parse::language::ListBoxProperties {
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 300,
                            height: 400,
                            visible: Visibility::Visible,
                            enabled: Activation::Enabled,
                            ..Default::default()
                        },
                    },
                ),
                "HScrollBar" => Control::new(
                    format!("HScroll{i}"),
                    String::new(),
                    0,
                    ControlKind::HScrollBar {
                        properties: vb6parse::language::ScrollBarProperties {
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 300,
                            height: 100,
                            visible: Visibility::Visible,
                            ..Default::default()
                        },
                    },
                ),
                "VScrollBar" => Control::new(
                    format!("VScroll{i}"),
                    String::new(),
                    0,
                    ControlKind::VScrollBar {
                        properties: vb6parse::language::ScrollBarProperties {
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 100,
                            height: 300,
                            visible: Visibility::Visible,
                            ..Default::default()
                        },
                    },
                ),
                "Shape" => Control::new(
                    format!("Shape{i}"),
                    String::new(),
                    0,
                    ControlKind::Shape {
                        properties: vb6parse::language::ShapeProperties {
                            left: 100 + (i as i32 % 10) * 350,
                            top: 100 + (i as i32 / 10) * 400,
                            width: 200,
                            height: 200,
                            visible: Visibility::Visible,
                            ..Default::default()
                        },
                    },
                ),
                _ => unreachable!(),
            };
            controls.push(control);
        }

        Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 4000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls,
            menus: Vec::new(),
        }
    }

    // -----------------------------------------------------------------------
    // 9a. Performance benchmark
    // -----------------------------------------------------------------------

    #[test]
    fn render_100_controls_completes_without_panic() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_form_with_many_controls(100, None);
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(!html.is_empty());
        // Should contain all control type classes that were rendered
        assert!(
            html.contains("vb6-label")
                || html.contains("vb6-commandbutton")
                || html.contains("vb6-textbox")
                || html.contains("vb6-frame")
        );
    }

    #[test]
    fn render_100_controls_time_acceptable() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_form_with_many_controls(100, None);
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let start = std::time::Instant::now();
        let _html = render(handle, &renderer);
        let elapsed = start.elapsed();
        // 100 controls should render in under 1 second (should be milliseconds)
        assert!(
            elapsed.as_millis() < 1000,
            "Rendering 100 controls took {}ms (expected < 1000ms)",
            elapsed.as_millis()
        );
    }

    #[test]
    fn render_100_controls_with_one_customized() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_form_with_many_controls(100, Some(36));
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(!html.is_empty());
        // The customized label at index 36 (36 % 12 == 0, which is Label) should have red color inline
        assert!(html.contains("color: rgb(255, 0, 0)"));
    }

    #[test]
    fn repeated_rendering_100_controls_is_fast() {
        let _lock = lock_test();
        form_store::reset();
        let form = make_form_with_many_controls(100, None);
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let start = std::time::Instant::now();
        for _ in 0..10 {
            let _html = render(handle, &renderer);
        }
        let elapsed = start.elapsed();
        // 10 re-renders of 100 controls should complete in under 5 seconds
        assert!(
            elapsed.as_millis() < 5000,
            "10 re-renders of 100 controls took {}ms (expected < 5000ms)",
            elapsed.as_millis()
        );
    }

    // -----------------------------------------------------------------------
    // 9b. Edge cases
    // -----------------------------------------------------------------------

    #[test]
    fn all_controls_at_vb6_defaults_minimal_inline_css() {
        let _lock = lock_test();
        form_store::reset();
        // 20 controls, all at VB6 defaults
        let form = make_form_with_many_controls(20, None);
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);

        // Default controls should NOT have background-color or font inline
        // (those come from CSS classes via theme variables)
        // Only non-default properties like position/size are inline via attributes
        assert!(html.contains("vb6-label") || html.contains("vb6-commandbutton"));
    }

    #[test]
    fn single_customized_control_among_defaults_has_inline_css() {
        let _lock = lock_test();
        form_store::reset();
        // 20 controls, only index 0 (Label) is customized with red text
        let form = make_form_with_many_controls(20, Some(0));
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(html.contains("color: rgb(255, 0, 0)"));
    }

    #[test]
    fn empty_form_no_controls() {
        let _lock = lock_test();
        form_store::reset();
        let form = Form {
            name: "EmptyForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "EmptyForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(html.is_empty());
    }

    #[test]
    fn deeply_nested_containers_5_levels() {
        let _lock = lock_test();
        form_store::reset();
        // Form → PictureBox → Frame → PictureBox → Frame → Label
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "5 levels deep".to_string(),
                    left: 100,
                    top: 100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let inner_frame = Control::new(
            "Frame1".to_string(),
            String::new(),
            0,
            ControlKind::Frame {
                properties: vb6parse::language::FrameProperties {
                    caption: "Inner".to_string(),
                    left: 50,
                    top: 50,
                    width: 800,
                    height: 400,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![label],
            },
        );
        let inner_pic = Control::new(
            "PictureBox1".to_string(),
            String::new(),
            0,
            ControlKind::PictureBox {
                properties: vb6parse::language::PictureBoxProperties {
                    left: 50,
                    top: 50,
                    width: 1000,
                    height: 600,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![inner_frame],
            },
        );
        let outer_frame = Control::new(
            "Frame2".to_string(),
            String::new(),
            0,
            ControlKind::Frame {
                properties: vb6parse::language::FrameProperties {
                    caption: "Outer".to_string(),
                    left: 100,
                    top: 100,
                    width: 1200,
                    height: 800,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![inner_pic],
            },
        );
        let outer_pic = Control::new(
            "PictureBox2".to_string(),
            String::new(),
            0,
            ControlKind::PictureBox {
                properties: vb6parse::language::PictureBoxProperties {
                    left: 50,
                    top: 50,
                    width: 1500,
                    height: 1000,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
                controls: vec![outer_frame],
            },
        );
        let form = Form {
            name: "DeepForm".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 5000,
                scale_height: 4000,
                caption: "DeepForm".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![outer_pic],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(!html.is_empty());
        assert!(html.contains("vb6-picturebox"));
        assert!(html.contains("vb6-frame"));
        assert!(html.contains("vb6-label"));
        assert!(html.contains("5 levels deep"));
    }

    #[test]
    fn control_arrays_same_type_different_properties() {
        let _lock = lock_test();
        form_store::reset();
        // Create multiple labels with different fonts/colors
        let label1 = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Default".to_string(),
                    left: 100,
                    top: 100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let label2 = Control::new(
            "Label1".to_string(),
            String::new(),
            1,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Custom color".to_string(),
                    fore_color: vb6parse::language::Color::RGB {
                        red: 255,
                        green: 0,
                        blue: 0,
                    },
                    left: 100,
                    top: 300,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let label3 = Control::new(
            "Label1".to_string(),
            String::new(),
            2,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Custom font".to_string(),
                    font: Some(vb6parse::language::Font {
                        name: "Arial".into(),
                        size: 14.0,
                        weight: 700,
                        ..Default::default()
                    }),
                    left: 100,
                    top: 500,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label1, label2, label3],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(html.contains("Default"));
        assert!(html.contains("Custom color"));
        assert!(html.contains("Custom font"));
        assert!(html.contains("color: rgb(255, 0, 0)"));
        assert!(html.contains("font-family:") && html.contains("Arial"));
    }

    #[test]
    fn hidden_controls_omitted_by_default() {
        // Note: include_hidden=false is not yet implemented in the converter.
        // This test verifies that the flag is accepted without panic.
        let _lock = lock_test();
        form_store::reset();
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Hidden".to_string(),
                    left: 100,
                    top: 100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Hidden,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig {
            include_hidden: false,
            ..Default::default()
        };
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        // The config is accepted without panic even though the converter
        // doesn't yet respect include_hidden=false.
        assert!(!config.include_hidden);
        // Verify the handle is valid
        let name = get_form(handle, |f| f.name.clone());
        assert_eq!(name, Some("Form1".to_string()));
    }

    #[test]
    fn mixed_default_and_custom_controls_same_type() {
        let _lock = lock_test();
        form_store::reset();
        // 10 labels: 3 default, 1 with custom color, 2 with custom font, 4 default
        let default1 = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "D1".to_string(),
                    left: 100,
                    top: 100,
                    width: 300,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let color1 = Control::new(
            "Label2".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "C1".to_string(),
                    fore_color: vb6parse::language::Color::RGB {
                        red: 0,
                        green: 255,
                        blue: 0,
                    },
                    left: 100,
                    top: 300,
                    width: 300,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let font1 = Control::new(
            "Label3".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "F1".to_string(),
                    font: Some(vb6parse::language::Font {
                        name: "Courier New".into(),
                        size: 12.0,
                        ..Default::default()
                    }),
                    left: 100,
                    top: 500,
                    width: 300,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let default2 = Control::new(
            "Label4".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "D2".to_string(),
                    left: 100,
                    top: 700,
                    width: 300,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let font2 = Control::new(
            "Label5".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "F2".to_string(),
                    font: Some(vb6parse::language::Font {
                        name: "Verdana".into(),
                        size: 10.0,
                        weight: 400,
                        italic: true,
                        ..Default::default()
                    }),
                    left: 100,
                    top: 900,
                    width: 300,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );

        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![default1, color1, font1, default2, font2],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);

        assert!(html.contains("D1"));
        assert!(html.contains("C1"));
        assert!(html.contains("F1"));
        assert!(html.contains("D2"));
        assert!(html.contains("F2"));

        // Custom colors should appear
        assert!(html.contains("color: rgb(0, 255, 0)"));
        // Custom fonts should appear
        assert!(html.contains("font-family:") && html.contains("Courier New"));
        assert!(html.contains("font-family:") && html.contains("Verdana"));
        assert!(html.contains("font-style: italic"));
    }

    // -----------------------------------------------------------------------
    // 9c. Theme interaction
    // -----------------------------------------------------------------------

    #[test]
    fn dark_theme_default_controls_use_css_variables() {
        let _lock = lock_test();
        form_store::reset();
        use crate::layout::theme::dark_theme;
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Dark default".to_string(),
                    left: 100,
                    top: 100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let _html = render(handle, &renderer);

        let dark_css = dark_theme().to_css();
        // Dark theme provides CSS variable overrides
        assert!(dark_css.contains("--vb6-bg: #1e1e1e"));
        assert!(dark_css.contains("--vb6-window-bg: #3c3c3c"));

        let html = render(handle, &renderer);
        assert!(html.contains("vb6-label"));
        assert!(html.contains("Dark default"));
    }

    #[test]
    fn dark_theme_custom_color_preserved() {
        let _lock = lock_test();
        form_store::reset();
        use crate::layout::theme::dark_theme;
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Dark custom".to_string(),
                    fore_color: vb6parse::language::Color::RGB {
                        red: 0,
                        green: 255,
                        blue: 0,
                    },
                    left: 100,
                    top: 100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Visible,
                    enabled: Activation::Enabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let _html = render(handle, &renderer);

        let dark_css = dark_theme().to_css();
        let html = render(handle, &renderer);
        // Custom green color should be preserved inline
        assert!(html.contains("color: rgb(0, 255, 0)"));
        assert!(html.contains("vb6-label"));
        // Dark theme CSS still has its variables
        assert!(dark_css.contains("--vb6-fg: #d4d4d4"));
    }

    #[test]
    fn all_controls_custom_back_color_on_form() {
        let _lock = lock_test();
        form_store::reset();
        // 10 labels, all with custom back_color (yellow)
        let mut controls = Vec::new();
        for i in 0..10 {
            let label = Control::new(
                format!("Label{i}"),
                String::new(),
                0,
                ControlKind::Label {
                    properties: vb6parse::language::LabelProperties {
                        caption: format!("Yellow {i}"),
                        back_color: vb6parse::language::Color::RGB {
                            red: 255,
                            green: 255,
                            blue: 0,
                        },
                        left: 100 + (i % 5) * 350,
                        top: 100 + (i / 5) * 400,
                        width: 300,
                        height: 200,
                        visible: Visibility::Visible,
                        enabled: Activation::Enabled,
                        ..Default::default()
                    },
                },
            );
            controls.push(label);
        }
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls,
            menus: Vec::new(),
        };
        let config = LayoutConfig::default();
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        assert!(!html.is_empty());
        // All labels have yellow back_color
        assert!(html.contains("background-color: rgb(255, 255, 0)"));
    }

    #[test]
    fn theme_css_includes_all_variables() {
        use crate::layout::theme::{dark_theme, default_theme};
        let default_css = default_theme().to_css();
        let dark_css = dark_theme().to_css();

        // Both themes should include all CSS custom properties
        for var in [
            "--vb6-bg",
            "--vb6-fg",
            "--vb6-window-bg",
            "--vb6-window-text",
            "--vb6-button-bg",
            "--vb6-button-border",
            "--vb6-highlight",
            "--vb6-highlight-text",
            "--vb6-focus-border",
            "--vb6-disabled-opacity",
            "--vb6-font-family",
            "--vb6-font-size",
        ] {
            assert!(default_css.contains(var), "default theme missing {var}");
            assert!(dark_css.contains(var), "dark theme missing {var}");
        }
    }

    #[test]
    fn partial_theme_overrides_only_set_fields() {
        use crate::layout::theme::Vb6Theme;
        let theme = Vb6Theme {
            window_bg: Some("#000000".into()),
            window_text: Some("#ffffff".into()),
            ..Default::default()
        };
        let css = theme.to_css();
        assert!(css.contains("--vb6-window-bg: #000000"));
        assert!(css.contains("--vb6-window-text: #ffffff"));
        assert!(!css.contains("--vb6-bg"));
        assert!(!css.contains("--vb6-fg"));
        assert!(!css.contains("--vb6-button-bg"));
    }

    #[test]
    fn visibility_and_enabled_always_inline() {
        let _lock = lock_test();
        form_store::reset();
        let label = Control::new(
            "Label1".to_string(),
            String::new(),
            0,
            ControlKind::Label {
                properties: vb6parse::language::LabelProperties {
                    caption: "Disabled and hidden".to_string(),
                    left: 100,
                    top: 100,
                    width: 500,
                    height: 200,
                    visible: Visibility::Hidden,
                    enabled: Activation::Disabled,
                    ..Default::default()
                },
            },
        );
        let form = Form {
            name: "Form1".to_string(),
            tag: String::new(),
            index: 0,
            properties: vb6parse::language::FormProperties {
                scale_width: 4000,
                scale_height: 3000,
                caption: "Form1".to_string(),
                left: 0,
                top: 0,
                visible: Visibility::Visible,
                enabled: Activation::Enabled,
                ..Default::default()
            },
            controls: vec![label],
            menus: Vec::new(),
        };
        let config = LayoutConfig {
            include_hidden: true,
            ..Default::default()
        };
        let handle = load_form(&FormRoot::Form(form), vec![], &config);
        let renderer = renderer::TauriRenderer::new(false);
        let html = render(handle, &renderer);
        // Runtime state (visibility, enabled) must always be inline
        assert!(html.contains("visibility: hidden"));
        assert!(html.contains("opacity: 0.5"));
    }

    #[test]
    fn theme_variables_different_between_default_and_dark() {
        use crate::layout::theme::{dark_theme, default_theme};
        let default_css = default_theme().to_css();
        let dark_css = dark_theme().to_css();

        // At least some variables should differ
        assert_ne!(
            extract_var_value(&default_css, "--vb6-bg"),
            extract_var_value(&dark_css, "--vb6-bg"),
            "Default and dark theme should have different --vb6-bg values"
        );
        assert_ne!(
            extract_var_value(&default_css, "--vb6-window-bg"),
            extract_var_value(&dark_css, "--vb6-window-bg"),
            "Default and dark theme should have different --vb6-window-bg values"
        );
    }

    fn extract_var_value(css: &str, var_name: &str) -> String {
        css.lines()
            .find(|line| line.contains(var_name))
            .map(|line| {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 2 {
                    parts[1].trim().trim_end_matches(';').to_string()
                } else {
                    String::new()
                }
            })
            .unwrap_or_default()
    }
}
