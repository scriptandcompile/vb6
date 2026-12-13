//! Golden file storage: `tests/visual/golden/<test>/<engine>.html`, plus
//! `<engine>.png` for the opt-in Tier 3 screenshot goldens.

use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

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

/// The golden screenshot path for one engine of a visual test.
#[cfg_attr(not(feature = "screenshot"), allow(dead_code))]
pub fn png_path(golden_dir: &Path, stem: &str, engine_label: &str) -> PathBuf {
    golden_dir.join(stem).join(format!("{engine_label}.png"))
}

/// Load a golden screenshot, or `None` when it does not exist.
#[cfg_attr(not(feature = "screenshot"), allow(dead_code))]
pub fn load_png(golden_dir: &Path, stem: &str, engine_label: &str) -> Result<Option<Vec<u8>>> {
    let path = png_path(golden_dir, stem, engine_label);
    if !path.exists() {
        return Ok(None);
    }
    let bytes = fs::read(&path).with_context(|| format!("Failed to read {}", path.display()))?;
    Ok(Some(bytes))
}

/// Write (or overwrite) a golden screenshot file.
#[cfg_attr(not(feature = "screenshot"), allow(dead_code))]
pub fn save_png(golden_dir: &Path, stem: &str, engine_label: &str, png: &[u8]) -> Result<()> {
    let path = png_path(golden_dir, stem, engine_label);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create {}", parent.display()))?;
    }
    fs::write(&path, png).with_context(|| format!("Failed to write {}", path.display()))
}

/// Write a capture or diff image under `results_dir/<stem>/<name>`.
#[cfg_attr(not(feature = "screenshot"), allow(dead_code))]
pub fn save_result(results_dir: &Path, stem: &str, name: &str, bytes: &[u8]) -> Result<PathBuf> {
    let dir = results_dir.join(stem);
    fs::create_dir_all(&dir).with_context(|| format!("Failed to create {}", dir.display()))?;
    let path = dir.join(name);
    fs::write(&path, bytes).with_context(|| format!("Failed to write {}", path.display()))?;
    Ok(path)
}
