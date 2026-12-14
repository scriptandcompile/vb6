//! Form-by-form HTML capture: loads a `.frm` through the same parse →
//! convert → layout pipeline the Tauri and WASM hosts use, so every visual
//! test exercises the production `vb6parse` `.frm` extraction and
//! `vb6runtime` twip/color conversion.

use anyhow::{Context, Result};
use std::path::Path;
use vb6parse::language::{ControlKind, FormRoot, ReferenceOrValue};
use vb6parse::{FormFile, FormResourceFile, SourceFile};
use vb6runtime::layout;

/// Load a `.frm` file into the layout engine.
///
/// Returns the form handle and the form's parsed name.
pub fn load_form(path: &Path) -> Result<(layout::FormHandle, String)> {
    let bytes =
        std::fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "form.frm".to_string());
    let source = SourceFile::decode_with_replacement(&file_name, &bytes)
        .map_err(|e| anyhow::anyhow!("failed to decode {}: {e:?}", path.display()))?;
    let mut form_file = FormFile::parse(&source).unwrap_or_fail();
    resolve_frx_references(path, &mut form_file.form);
    let name = form_file.form.name().to_string();
    let handle = layout::load_form(
        &form_file.form,
        Vec::new(),
        &layout::LayoutConfig::default(),
    );
    Ok((handle, name))
}

/// If the form ships with the companion `.frx`, resolve the list items the
/// `List = "x.frx":offset` references point at (the design-time contents
/// the VB6 IDE persisted there), so combo box goldens see real items.
fn resolve_frx_references(frm_path: &Path, form: &mut FormRoot) {
    let frx_path = frm_path.with_extension("frx");
    let Ok(bytes) = std::fs::read(&frx_path) else {
        return;
    };
    let frx_name = frx_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "form.frx".to_string());
    let resource = FormResourceFile::parse(&frx_name, bytes).unwrap_or_fail();
    let FormRoot::Form(form) = form else {
        return;
    };
    for control in &mut form.controls {
        if let ControlKind::ComboBox { properties } = control.kind_mut() {
            let offset = match &properties.list {
                ReferenceOrValue::Reference { offset, .. } => *offset as usize,
                ReferenceOrValue::Value(_) => continue,
            };
            if let Some(items) = resource.get_list_items(offset) {
                properties.list = ReferenceOrValue::Value(items.to_vec());
            }
        }
    }
}
