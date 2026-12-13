//! Visual testing system (Phase 1: Tier 1, HTML structural comparison).
//!
//! Visual tests are ordinary VB6 forms (`.frm` files under
//! `tests/visual/forms`) loaded through the same pipeline the production
//! hosts use (`vb6parse::FormFile::parse` → `vb6runtime::layout::load_form`).
//! Each form is captured per engine — the Tauri host's `TauriRenderer` and
//! the WASM host's `HeadlessRenderer` — and the rendered HTML fragments are
//! normalized and compared against committed goldens under
//! `tests/visual/golden`.

pub mod capture;
pub mod compare;
pub mod css_diff;
pub mod golden;
pub mod headless;
pub mod screenshot;

use crate::visual::compare::Diff;
use crate::visual::css_diff::CssChange;
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use walkdir::WalkDir;

/// Timeout handed to each engine capture (unused by the headless engines,
/// which run in-process).
pub const CAPTURE_TIMEOUT: Duration = Duration::from_secs(30);

/// Identifies a visual engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VisualEngineId {
    /// The Tauri host renderer (`TauriRenderer`).
    Tauri,
    /// The WASM host renderer (`HeadlessRenderer`).
    Wasm,
}

impl VisualEngineId {
    /// Short display label, also used as the golden file name.
    pub fn label(self) -> &'static str {
        match self {
            VisualEngineId::Tauri => "tauri",
            VisualEngineId::Wasm => "wasm",
        }
    }
}

/// The visual state captured for one form.
#[derive(Debug, Clone)]
pub struct VisualSnapshot {
    /// The rendered HTML fragment.
    pub html: String,
    /// The form's client width in layout pixels (96 DPI). Read by the opt-in
    /// Tier 3 capture, which sizes its viewport from it.
    #[cfg_attr(not(feature = "screenshot"), allow(dead_code))]
    pub width_px: f32,
    /// The form's client height in layout pixels (96 DPI).
    #[cfg_attr(not(feature = "screenshot"), allow(dead_code))]
    pub height_px: f32,
}

/// The captured result of a visual engine run.
#[derive(Debug, Default)]
pub struct VisualRun {
    /// Captured snapshots, keyed by form name.
    pub forms: BTreeMap<String, VisualSnapshot>,
}

impl VisualRun {
    /// The fragments of all forms concatenated, in name order.
    pub fn joined_html(&self) -> String {
        self.forms
            .values()
            .map(|snapshot| snapshot.html.clone())
            .collect::<Vec<_>>()
            .join("")
    }
}

/// A capturable visual engine.
pub trait VisualEngine {
    /// The engine identity.
    fn id(&self) -> VisualEngineId;

    /// Render `form_path` and capture HTML for each form shown.
    fn capture(&self, form_path: &Path, timeout: Duration) -> Result<VisualRun>;
}

/// One visual test: a form corpus entry.
#[derive(Debug)]
pub struct FormTest {
    /// Test name (the `.frm` file stem).
    pub stem: String,
    /// Path to the `.frm` file.
    pub path: PathBuf,
}

/// Discover the `.frm` corpus under `forms_dir`, filtered by name substring.
pub fn discover(forms_dir: &Path, filter: Option<&str>) -> Result<Vec<FormTest>> {
    let mut tests = Vec::new();
    for entry in WalkDir::new(forms_dir) {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("frm") {
            continue;
        }
        let stem = match path.file_stem() {
            Some(stem) => stem.to_string_lossy().into_owned(),
            None => continue,
        };
        if filter.is_some_and(|filter| !stem.contains(filter)) {
            continue;
        }
        tests.push(FormTest {
            stem,
            path: path.to_path_buf(),
        });
    }
    tests.sort_by(|a, b| a.stem.cmp(&b.stem));
    Ok(tests)
}

/// Tier 1 outcome for one engine's golden comparison.
#[derive(Debug)]
pub enum Tier {
    /// The captured HTML matches the golden.
    Pass,
    /// No golden file exists (run `visual update`).
    MissingGolden,
    /// The captured HTML diverged from the golden.
    Mismatch {
        diffs: Vec<Diff>,
        /// Tier 2: the same divergence as per-property CSS changes.
        css: Vec<CssChange>,
    },
    /// The engine failed to capture the form.
    Failed(String),
}

impl Tier {
    /// Whether this tier passed.
    pub fn passed(&self) -> bool {
        matches!(self, Tier::Pass)
    }
}

/// Rendered HTML parity between the two host renderers.
#[derive(Debug, Clone, Copy)]
pub enum Parity {
    /// The renderers produce identical normalized HTML.
    Match,
    /// The renderers diverge; `divergent` counts the normalized lines.
    Differs { divergent: usize },
}

/// The outcome of one visual test across both engines.
#[derive(Debug)]
pub struct VisualOutcome {
    pub name: String,
    pub path: PathBuf,
    pub engines: Vec<(VisualEngineId, Tier)>,
    pub parity: Option<Parity>,
}

impl VisualOutcome {
    /// Whether every engine tier passed.
    pub fn passed(&self) -> bool {
        self.engines.iter().all(|(_, tier)| tier.passed())
    }

    /// Whether the two renderers diverged.
    pub fn parity_diverges(&self) -> bool {
        matches!(self.parity, Some(Parity::Differs { .. }))
    }
}

/// Run every visual test against the goldens.
///
/// Actual HTML for any mismatch is written under `results_dir/<test>/` to
/// help diagnosis.
pub fn run_visual(
    tests: &[FormTest],
    golden_dir: &Path,
    results_dir: &Path,
) -> Result<Vec<VisualOutcome>> {
    let engines = [
        headless::HeadlessEngine::new(VisualEngineId::Tauri),
        headless::HeadlessEngine::new(VisualEngineId::Wasm),
    ];
    let mut outcomes = Vec::new();
    for test in tests {
        let mut tiers = Vec::new();
        let mut htmls: BTreeMap<VisualEngineId, String> = BTreeMap::new();
        let mut normalized: BTreeMap<VisualEngineId, Vec<String>> = BTreeMap::new();
        for engine in &engines {
            let id = engine.id();
            let tier = match engine.capture(&test.path, CAPTURE_TIMEOUT) {
                Ok(run) => {
                    let html = run.joined_html();
                    let actual = compare::normalize(&html);
                    htmls.insert(id, html.clone());
                    normalized.insert(id, actual.clone());
                    match golden::load(golden_dir, &test.stem, id.label())? {
                        None => Tier::MissingGolden,
                        Some(golden) => {
                            let diffs = compare::compare(&compare::normalize(&golden), &actual);
                            if diffs.is_empty() {
                                Tier::Pass
                            } else {
                                // Tier 2: property-level view of the same diff.
                                let css = css_diff::diff(&golden, &html);
                                Tier::Mismatch { diffs, css }
                            }
                        }
                    }
                }
                Err(error) => Tier::Failed(error.to_string()),
            };
            if matches!(tier, Tier::Mismatch { .. })
                && let Some(html) = htmls.get(&id)
            {
                // Write the actual HTML beside the golden for diagnosis.
                golden::save(
                    results_dir,
                    &test.stem,
                    &format!("{}.actual", id.label()),
                    html,
                )
                .ok();
            }
            tiers.push((id, tier));
        }
        let parity = match (
            normalized.get(&VisualEngineId::Tauri),
            normalized.get(&VisualEngineId::Wasm),
        ) {
            (Some(tauri), Some(wasm)) => Some(match compare::first_mismatch(tauri, wasm) {
                None => Parity::Match,
                Some(_) => Parity::Differs {
                    divergent: compare::compare(tauri, wasm).len(),
                },
            }),
            _ => None,
        };
        outcomes.push(VisualOutcome {
            name: test.stem.clone(),
            path: test.path.clone(),
            engines: tiers,
            parity,
        });
    }
    Ok(outcomes)
}

/// Regenerate the golden HTML files for one visual test.
pub fn update_visual(test: &FormTest, golden_dir: &Path) -> Result<()> {
    for engine in [
        headless::HeadlessEngine::new(VisualEngineId::Tauri),
        headless::HeadlessEngine::new(VisualEngineId::Wasm),
    ] {
        let run = engine.capture(&test.path, CAPTURE_TIMEOUT)?;
        golden::save(
            golden_dir,
            &test.stem,
            engine.id().label(),
            &run.joined_html(),
        )?;
    }
    Ok(())
}

/// Human-readable per-test block (used with `--verbose`).
pub fn render_outcome(outcome: &VisualOutcome) -> String {
    let mut out = format!("Visual Test: {}\n", outcome.name);
    for (id, tier) in &outcome.engines {
        let status = match tier {
            Tier::Pass => "PASS".to_string(),
            Tier::MissingGolden => "MISSING GOLDEN".to_string(),
            Tier::Mismatch { diffs, css } => format!(
                "MISMATCH ({} line(s), {} css property change(s))",
                diffs.len(),
                css.len()
            ),
            Tier::Failed(error) => format!("ERROR: {error}"),
        };
        out.push_str(&format!("  {} vs golden: {status}\n", id.label()));
    }
    out.push_str(&format!(
        "  renderer parity: {}\n",
        render_parity(outcome.parity)
    ));
    out
}

fn render_parity(parity: Option<Parity>) -> String {
    match parity {
        None => "not captured".to_string(),
        Some(Parity::Match) => "identical HTML".to_string(),
        Some(Parity::Differs { divergent }) => {
            format!("DIVERGED ({divergent} normalized line(s))")
        }
    }
}

/// Human-readable failure details for the failing visual tests.
pub fn render_failures(failures: &[&VisualOutcome]) -> String {
    let mut out = String::new();
    for outcome in failures {
        out.push_str(&format!(
            "Visual Test: {} ({})\n",
            outcome.name,
            outcome.path.display()
        ));
        for (id, tier) in &outcome.engines {
            match tier {
                Tier::MissingGolden => {
                    out.push_str(&format!(
                        "  {}: no golden for {} (run `vb6harness visual update {}`)\n",
                        outcome.name,
                        id.label(),
                        outcome.name
                    ));
                }
                Tier::Mismatch { diffs, css } => {
                    out.push_str(&format!(
                        "  {}: {} diverges from golden ({} line(s))\n",
                        outcome.name,
                        id.label(),
                        diffs.len()
                    ));
                    for diff in diffs.iter().take(10) {
                        out.push_str(&format!(
                            "    line {}:\n      - {}\n      + {}\n",
                            diff.line,
                            diff.expected.trim(),
                            diff.actual.trim()
                        ));
                    }
                    if diffs.len() > 10 {
                        out.push_str(&format!("    ... {} more line(s)\n", diffs.len() - 10));
                    }
                    out.push_str("  CSS property changes (Tier 2):\n");
                    for line in css_diff::render(css).lines().take(10) {
                        out.push_str(&format!("  {line}\n"));
                    }
                    if css.len() > 10 {
                        out.push_str(&format!("  ... {} more propertie(s)\n", css.len() - 10));
                    }
                }
                Tier::Failed(error) => {
                    out.push_str(&format!("  {}: capture failed: {error}\n", outcome.name));
                }
                Tier::Pass => {}
            }
        }
        if outcome.parity_diverges() {
            out.push_str(&format!(
                "  {}: note, TauriRenderer and HeadlessRenderer HTML diverge\n",
                outcome.name
            ));
        }
    }
    out
}
