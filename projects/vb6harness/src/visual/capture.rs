//! Form-by-form HTML capture: loads a `.frm` through the same parse →
//! convert → layout pipeline the Tauri and WASM hosts use, so every visual
//! test exercises the production `vb6parse` `.frm` extraction and
//! `vb6runtime` twip/color conversion.

use anyhow::{Context, Result};
use std::path::Path;
use vb6parse::{FormFile, SourceFile};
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
    let form_file = FormFile::parse(&source).unwrap_or_fail();
    let name = form_file.form.name().to_string();
    let handle = layout::load_form(
        &form_file.form,
        Vec::new(),
        &layout::LayoutConfig::default(),
    );
    Ok((handle, name))
}
