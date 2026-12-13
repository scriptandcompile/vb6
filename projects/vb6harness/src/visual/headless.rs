//! Headless visual engines: run a `.frm` through the production loader and
//! render it with the host's renderer, without any browser or webview.
//!
//! - The `Tauri` engine renders through [`TauriRenderer`], the exact code
//!   path the Tauri host serves into its webview (`tauri_cmds::update_form`).
//! - The `Wasm` engine renders through [`HeadlessRenderer`], the string-level
//!   renderer available to the WASM host.
//!
//! Both renderers consume the same layout model, so their HTML fragments
//! should match; a Tier 1 parity check makes any divergence explicit.

use super::{VisualEngine, VisualEngineId, VisualRun, VisualSnapshot, capture};
use anyhow::Result;
use std::path::Path;
use std::time::Duration;
use vb6runtime::layout;
use vb6runtime::layout::renderer::TauriRenderer;
use vb6runtime::layout::renderer::headless::HeadlessRenderer;

/// Visual engine that captures form HTML in-process (no Playwright).
pub struct HeadlessEngine {
    engine: VisualEngineId,
}

impl HeadlessEngine {
    pub const fn new(engine: VisualEngineId) -> Self {
        Self { engine }
    }
}

impl VisualEngine for HeadlessEngine {
    fn id(&self) -> VisualEngineId {
        self.engine
    }

    fn capture(&self, form_path: &Path, _timeout: Duration) -> Result<VisualRun> {
        // Each engine loads its own copy of the form: `layout::render`
        // mutates the stored form (render counters, snapshots), and the two
        // engines must not interfere with each other.
        let (handle, name) = capture::load_form(form_path)?;
        let html = match self.engine {
            VisualEngineId::Tauri => layout::render(handle, &TauriRenderer),
            VisualEngineId::Wasm => layout::render(handle, &HeadlessRenderer),
        };
        // The form's client size, in layout pixels: Tier 3 sizes its capture
        // viewport from this.
        let (width_px, height_px) =
            layout::get_form(handle, |form| (form.size.width, form.size.height))
                .unwrap_or((0.0, 0.0));
        Ok(VisualRun {
            forms: [(
                name,
                VisualSnapshot {
                    html,
                    width_px,
                    height_px,
                },
            )]
            .into(),
        })
    }
}
