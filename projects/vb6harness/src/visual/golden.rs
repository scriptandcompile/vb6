//! Golden file storage: `tests/visual/golden/<test>/<engine>.html`.

use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

/// The golden HTML path for one engine of a visual test.
pub fn golden_path(golden_dir: &Path, stem: &str, engine_label: &str) -> std::path::PathBuf {
    golden_dir.join(stem).join(format!("{engine_label}.html"))
}

/// Load a golden HTML file, or `None` when it does not exist.
pub fn load(golden_dir: &Path, stem: &str, engine_label: &str) -> Result<Option<String>> {
    let path = golden_path(golden_dir, stem, engine_label);
    if !path.exists() {
        return Ok(None);
    }
    let text =
        fs::read_to_string(&path).with_context(|| format!("Failed to read {}", path.display()))?;
    Ok(Some(text))
}

/// Write (or overwrite) a golden HTML file.
pub fn save(golden_dir: &Path, stem: &str, engine_label: &str, html: &str) -> Result<()> {
    let path = golden_path(golden_dir, stem, engine_label);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create {}", parent.display()))?;
    }
    fs::write(&path, html).with_context(|| format!("Failed to write {}", path.display()))
}
