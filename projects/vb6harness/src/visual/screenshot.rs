//! Tier 3: screenshot capture and pixel diffing (opt-in, `--screenshot`).
//!
//! Each host renderer's HTML fragment is served into a page together with
//! `vb6_css::bare_css()` — the stylesheet the Tauri webview installs — and a
//! viewport-sized screenshot is captured with headless Chromium through
//! Playwright. The captures are compared pixel-by-pixel:
//!
//! - fresh capture vs the committed golden screenshot (per engine), and
//! - Tauri capture vs WASM capture, the cross-renderer pixel check.
//!
//! Chromium lives behind the `screenshot` cargo feature: Playwright drives a
//! Node.js driver (a build-time download) and the captures are slow, so the
//! default `cargo test --workspace` gate never builds it. Captures need a
//! Chromium build: pass `--chromium <path>`, set `VB6_PLAYWRIGHT_CHROMIUM`, or
//! let the Playwright browser cache be discovered automatically.
//!
//! The VB6 IDE ground truth (Phase 4) is deliberately absent: it needs the
//! Windows VM, so its `ide.png` / `ide-vs-*.png` artifacts land here once that
//! capture path exists.

use crate::visual::{FormTest, VisualEngineId};
use anyhow::{Result, anyhow};
use std::path::Path;

/// Pixel differences at or below this share of the capture pass; above it the
/// test reports a Tier 3 mismatch. Tier 3 stays permissive either way: font
/// rendering varies between engines and hosts, so the plan keeps it advisory
/// rather than a CI gate.
pub const PIXEL_MISMATCH_TOLERANCE: f64 = 0.01;

/// Outcome of one Tier 3 test.
#[derive(Debug)]
pub struct Tier3Outcome {
    pub name: String,
    /// Fresh capture vs the committed golden screenshot, per engine.
    pub engines: Vec<(VisualEngineId, PixelStatus)>,
    /// Tauri capture vs WASM capture.
    pub cross_renderer: PixelStatus,
}

impl Tier3Outcome {
    /// Whether every comparison stayed inside the tolerance.
    pub fn within_tolerance(&self) -> bool {
        self.engines.iter().all(|(_, status)| status.matches()) && self.cross_renderer.matches()
    }
}

/// One Tier 3 pixel comparison.
// Without the `screenshot` feature only the report helpers and tests use it.
#[cfg_attr(not(feature = "screenshot"), allow(dead_code))]
#[derive(Debug, Clone)]
pub enum PixelStatus {
    /// Captures are pixel-identical.
    Identical,
    /// Captures differ: `mismatched` of `total` pixels changed, plus the PNG
    /// diff image that highlights them.
    Differs {
        mismatched: u64,
        total: u64,
        diff_png: Vec<u8>,
    },
    /// Captures have different dimensions, so they cannot be compared.
    SizeMismatch {
        expected: (u32, u32),
        actual: (u32, u32),
    },
    /// No golden screenshot to compare against (`visual update --screenshot`).
    MissingGolden,
}

impl PixelStatus {
    /// Whether this comparison passes (identical, inside the tolerance, or a
    /// golden the test is asking for rather than a mismatch).
    pub fn matches(&self) -> bool {
        match self {
            PixelStatus::Identical | PixelStatus::MissingGolden => true,
            PixelStatus::Differs {
                mismatched, total, ..
            } => *total == 0 || difference_ratio(*mismatched, *total) <= PIXEL_MISMATCH_TOLERANCE,
            PixelStatus::SizeMismatch { .. } => false,
        }
    }

    /// Share of pixels that differ.
    pub fn ratio(&self) -> f64 {
        match self {
            PixelStatus::Identical | PixelStatus::MissingGolden => 0.0,
            PixelStatus::Differs {
                mismatched, total, ..
            } => difference_ratio(*mismatched, *total),
            PixelStatus::SizeMismatch { .. } => 1.0,
        }
    }

    /// Human-readable status for the report.
    pub fn label(&self) -> String {
        match self {
            PixelStatus::Identical => "identical".to_string(),
            PixelStatus::Differs {
                mismatched, total, ..
            } => format!(
                "{mismatched} of {total} pixel(s) differ ({:.2}%)",
                self.ratio() * 100.0
            ),
            PixelStatus::SizeMismatch { expected, actual } => format!(
                "size mismatch: expected {}x{}, captured {}x{}",
                expected.0, expected.1, actual.0, actual.1
            ),
            PixelStatus::MissingGolden => "no golden screenshot".to_string(),
        }
    }
}

fn difference_ratio(mismatched: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        mismatched as f64 / total as f64
    }
}

/// A rendered form, ready to be served to Chromium.
#[cfg(feature = "screenshot")]
struct Rendered {
    engine: VisualEngineId,
    /// The complete page Chromium serves for this fragment.
    page: String,
    /// Viewport size matching the form's client area.
    viewport: (u32, u32),
}

/// Render the form with both host renderers and build each capture page.
#[cfg(feature = "screenshot")]
fn render_for_capture(test: &FormTest) -> Result<Vec<Rendered>> {
    use crate::visual::headless::HeadlessEngine;
    use crate::visual::{CAPTURE_TIMEOUT, VisualEngine as _};
    let engines = [
        HeadlessEngine::new(VisualEngineId::Tauri),
        HeadlessEngine::new(VisualEngineId::Wasm),
    ];
    let ids = [VisualEngineId::Tauri, VisualEngineId::Wasm];
    let mut fragments = Vec::new();
    for engine in engines {
        let run = engine.capture(&test.path, CAPTURE_TIMEOUT)?;
        let width = run
            .forms
            .values()
            .fold(0.0_f32, |max, form| max.max(form.width_px));
        let height = run
            .forms
            .values()
            .fold(0.0_f32, |max, form| max.max(form.height_px));
        fragments.push((run.joined_html(), width, height));
    }
    // Both hosts render the same form, so either fragment describes the
    // surface; the Tauri one always carries it.
    let surface = fragments
        .iter()
        .map(|(html, _, _)| surface_style(html))
        .find(|style| !style.is_empty())
        .unwrap_or_default();
    let mut rendered = Vec::new();
    for (id, (html, width, height)) in ids.into_iter().zip(fragments) {
        let viewport = (width.ceil().max(1.0) as u32, height.ceil().max(1.0) as u32);
        rendered.push(Rendered {
            engine: id,
            page: page_html(&html, &surface),
            viewport,
        });
    }
    Ok(rendered)
}

/// The `.vb6-form` wrapper element the Tauri renderer emits around each form.
#[cfg(any(feature = "screenshot", test))]
const FORM_WRAPPER: &str = r#"<div class="vb6-form" style=""#;

/// The inline `style` of the `.vb6-form` wrapper, read from the Tauri
/// renderer's own fragment.
///
/// The Tauri host paints the form surface through that wrapper (background,
/// border, inherited fonts), and `HeadlessRenderer` emits only the bare
/// controls, so the capture shell re-draws the same surface — taken from the
/// renderer rather than restated here, which is what lets both engines'
/// controls land on identical coordinates.
#[cfg(any(feature = "screenshot", test))]
fn surface_style(fragment: &str) -> String {
    fragment
        .find(FORM_WRAPPER)
        .and_then(|start| {
            fragment[start + FORM_WRAPPER.len()..]
                .split("\">")
                .next()
                .map(|style| style.to_string())
        })
        .unwrap_or_default()
}

/// Strip the fragment's single `.vb6-form` wrapper so the capture shell can
/// supply it exactly once.
///
/// Nesting it twice would offset every control by the wrapper's own border and
/// padding box, which the pixel comparison would then measure. Fragments other
/// than exactly one wrapper are left as rendered.
#[cfg(any(feature = "screenshot", test))]
fn strip_form_wrapper(fragment: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    let Some(wrapper_start) = fragment.find(FORM_WRAPPER) else {
        return Cow::Borrowed(fragment);
    };
    if fragment.matches(FORM_WRAPPER).count() != 1 {
        return Cow::Borrowed(fragment);
    }
    let after = wrapper_start + FORM_WRAPPER.len();
    // The style attribute closes the opening tag; the renderer never emits a
    // bare `>` inside a style value.
    let Some(style_end) = fragment[after..].find("\">") else {
        return Cow::Borrowed(fragment);
    };
    let open_end = after + style_end + 2;
    let trimmed = fragment.trim_end();
    let Some(close) = trimmed.rfind("</div>") else {
        return Cow::Borrowed(fragment);
    };
    if close < open_end {
        return Cow::Borrowed(fragment);
    }
    Cow::Owned(format!(
        "{}{}",
        &fragment[..wrapper_start],
        &fragment[open_end..close]
    ))
}

/// The document Chromium serves for one engine's fragment.
///
/// `bare_css()` is the stylesheet the Tauri host installs, and the reset block
/// stands in for the app shell (no margins, no scrollbars). Every page wraps
/// its fragment in the form container the same way the hosts do, carrying the
/// surface style captured by [`surface_style`].
#[cfg(any(feature = "screenshot", test))]
fn page_html(fragment: &str, surface: &str) -> String {
    let css = vb6runtime::layout::vb6_css::bare_css();
    let body = strip_form_wrapper(fragment);
    format!(
        "<!DOCTYPE html>\n\
         <html><head><meta charset=\"utf-8\" /><title>vb6harness Tier 3</title>\n\
         <style>{css}</style>\n\
         <style>html, body {{ margin: 0; padding: 0; overflow: hidden; }}</style>\n\
         </head><body><div class=\"vb6-form\" style=\"{surface}\">{body}</div></body></html>"
    )
}

/// Pixel diff of two PNG captures.
///
/// The diff image keeps unchanged pixels from `actual` at a quarter intensity
/// so the form still reads, and paints differing pixels red — the conventional
/// "what changed" overlay.
#[cfg(any(feature = "screenshot", test))]
fn diff_captures(expected: &[u8], actual: &[u8]) -> Result<PixelStatus> {
    use anyhow::Context as _;
    let expected = image::load_from_memory(expected).context("failed to decode the golden png")?;
    let actual = image::load_from_memory(actual).context("failed to decode the captured png")?;
    if expected.width() != actual.width() || expected.height() != actual.height() {
        return Ok(PixelStatus::SizeMismatch {
            expected: (expected.width(), expected.height()),
            actual: (actual.width(), actual.height()),
        });
    }
    let expected = expected.to_rgba8();
    let actual = actual.to_rgba8();

    let mut diff = image::RgbaImage::new(actual.width(), actual.height());
    let mut mismatched = 0_u64;
    for x in 0..actual.width() {
        for y in 0..actual.height() {
            let expected_pixel = expected.get_pixel(x, y);
            let actual_pixel = actual.get_pixel(x, y);
            if expected_pixel == actual_pixel {
                let dimmed = image::Rgba([
                    (actual_pixel[0] as f32 * 0.25) as u8,
                    (actual_pixel[1] as f32 * 0.25) as u8,
                    (actual_pixel[2] as f32 * 0.25) as u8,
                    255,
                ]);
                diff.put_pixel(x, y, dimmed);
            } else {
                mismatched += 1;
                diff.put_pixel(x, y, image::Rgba([255, 0, 0, 255]));
            }
        }
    }

    if mismatched == 0 {
        return Ok(PixelStatus::Identical);
    }

    let mut cursor = std::io::Cursor::new(Vec::new());
    image::DynamicImage::from(diff).write_to(&mut cursor, image::ImageFormat::Png)?;
    Ok(PixelStatus::Differs {
        mismatched,
        total: u64::from(actual.width()) * u64::from(actual.height()),
        diff_png: cursor.into_inner(),
    })
}

/// Capture one visual test: screenshots for both engines plus the
/// comparisons. Captures land in `results_dir/<test>/`; golden screenshots
/// live in `golden_dir/<test>/`.
#[cfg(feature = "screenshot")]
fn capture_and_compare(
    test: &FormTest,
    golden_dir: &Path,
    results_dir: &Path,
    capturer: &Capturer,
) -> Result<Tier3Outcome> {
    use crate::visual::golden;
    use std::collections::BTreeMap;
    let rendered = render_for_capture(test)?;
    let mut captures: BTreeMap<VisualEngineId, Vec<u8>> = BTreeMap::new();
    let mut engines = Vec::new();
    for form in &rendered {
        let png = capturer.screenshot(&form.page, form.viewport)?;
        let label = form.engine.label();
        golden::save_result(results_dir, &test.stem, &format!("{label}.png"), &png)?;
        let status = match golden::load_png(golden_dir, &test.stem, label)? {
            None => PixelStatus::MissingGolden,
            Some(golden) => diff_captures(&golden, &png)?,
        };
        engines.push((form.engine, status));
        captures.insert(form.engine, png);
    }

    let tauri = captures
        .get(&VisualEngineId::Tauri)
        .ok_or_else(|| anyhow!("no Tauri capture produced"))?;
    let wasm = captures
        .get(&VisualEngineId::Wasm)
        .ok_or_else(|| anyhow!("no WASM capture produced"))?;
    let cross = diff_captures(tauri, wasm)?;
    if let PixelStatus::Differs { diff_png, .. } = &cross {
        golden::save_result(results_dir, &test.stem, "tauri-vs-wasm.png", diff_png)?;
    }
    Ok(Tier3Outcome {
        name: test.stem.clone(),
        engines,
        cross_renderer: cross,
    })
}

/// Human-readable per-test Tier 3 block.
pub fn render_tier3(outcome: &Tier3Outcome) -> String {
    let status = if outcome.within_tolerance() {
        "PASS"
    } else {
        "MISMATCH"
    };
    let mut out = format!("Tier 3 - Pixel Screenshot: {status}\n");
    for (id, pixel) in &outcome.engines {
        out.push_str(&format!(
            "  {} vs golden: {} [{}]\n",
            id.label(),
            if pixel.matches() { "ok" } else { "MISMATCH" },
            pixel.label()
        ));
    }
    out.push_str(&format!(
        "  tauri vs wasm: {} [{}]\n",
        if outcome.cross_renderer.matches() {
            "ok"
        } else {
            "MISMATCH"
        },
        outcome.cross_renderer.label()
    ));
    out
}

/// Headless Chromium, launched once per `--screenshot` run and reused across
/// the corpus.
#[cfg(feature = "screenshot")]
pub struct Capturer {
    runtime: tokio::runtime::Runtime,
    /// The Playwright driver handle: dropping it closes the driver process, so
    /// it must outlive the browser it owns.
    _playwright: playwright_rs::Playwright,
    browser: playwright_rs::protocol::Browser,
}

#[cfg(feature = "screenshot")]
impl Capturer {
    /// Launch Chromium. `chromium` overrides the browser binary; otherwise
    /// `$VB6_PLAYWRIGHT_CHROMIUM` and the Playwright browser cache are
    /// consulted.
    pub fn launch(chromium: Option<&Path>) -> Result<Self> {
        use anyhow::Context;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .context("failed to start the Playwright runtime")?;
        let (playwright, browser) =
            runtime
                .block_on(launch_chromium(chromium))
                .with_context(|| {
                    "Tier 3 capture needs a Chromium build: pass --chromium <path>, set \
                 VB6_PLAYWRIGHT_CHROMIUM, or install one with `npx playwright install chromium`"
                })?;
        Ok(Self {
            runtime,
            _playwright: playwright,
            browser,
        })
    }

    /// Serve `html` at a `viewport`-sized window and return the PNG capture.
    pub fn screenshot(&self, html: &str, viewport: (u32, u32)) -> Result<Vec<u8>> {
        use anyhow::Context;
        use playwright_rs::protocol::browser_context::Viewport;
        self.runtime.block_on(async {
            let page = self
                .browser
                .new_page()
                .await
                .context("failed to open a Playwright page")?;
            page.set_viewport_size(Viewport {
                width: viewport.0,
                height: viewport.1,
            })
            .await
            .context("failed to size the Playwright viewport")?;
            page.set_content(html, None)
                .await
                .context("failed to serve the rendered form HTML")?;
            page.screenshot(None)
                .await
                .context("failed to capture the screenshot")
        })
    }

    /// Close the browser. `Drop` cannot await, so callers should.
    pub fn close(&self) -> Result<()> {
        use anyhow::Context;
        self.runtime
            .block_on(self.browser.close())
            .context("failed to close Chromium")
    }
}

#[cfg(feature = "screenshot")]
async fn launch_chromium(
    chromium: Option<&Path>,
) -> Result<(playwright_rs::Playwright, playwright_rs::protocol::Browser)> {
    use anyhow::Context;
    use playwright_rs::api::LaunchOptions;
    let mut options = LaunchOptions::default();
    // Deterministic rendering: a fixed colour profile, no font-hinting jitter,
    // no animations between frames.
    options.args = Some(vec![
        "--force-color-profile=srgb".to_string(),
        "--font-render-hinting=none".to_string(),
        "--disable-lcd-text".to_string(),
        "--hide-scrollbars".to_string(),
    ]);
    options.executable_path = chromium
        .map(|path| path.to_string_lossy().into_owned())
        .or_else(|| std::env::var("VB6_PLAYWRIGHT_CHROMIUM").ok())
        .or_else(find_chromium);
    let playwright = playwright_rs::Playwright::launch()
        .await
        .context("failed to start the Playwright driver")?;
    let browser = playwright
        .chromium()
        .launch_with_options(options)
        .await
        .context("failed to launch Chromium")?;
    Ok((playwright, browser))
}

/// Locate a Chromium build in the Playwright browser cache, preferring the
/// headless shell and newer revisions first.
#[cfg(feature = "screenshot")]
fn find_chromium() -> Option<String> {
    use std::path::PathBuf;
    use walkdir::WalkDir;
    let names = [
        "chrome-headless-shell",
        "chrome-headless-shell.exe",
        "chrome",
        "chrome.exe",
    ];
    let roots = [
        std::env::var("HOME")
            .map(|home| PathBuf::from(home).join(".cache/ms-playwright"))
            .unwrap_or_default(),
        std::env::var("LOCALAPPDATA")
            .map(|local| PathBuf::from(local).join("ms-playwright"))
            .unwrap_or_default(),
    ];
    for root in roots.into_iter().filter(|root| root.is_dir()) {
        let mut found: Vec<PathBuf> = WalkDir::new(&root)
            .max_depth(3)
            .into_iter()
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry.file_type().is_file()
                    && names.contains(&entry.file_name().to_string_lossy().as_ref())
            })
            .map(|entry| entry.path().to_path_buf())
            .collect();
        found.sort();
        found.reverse();
        if let Some(path) = found.into_iter().find(|path| path.is_file()) {
            return Some(path.to_string_lossy().into_owned());
        }
    }
    None
}

/// Run Tier 3 for the whole corpus, sharing one Chromium instance across tests.
#[cfg(feature = "screenshot")]
pub fn run_tier3(
    tests: &[FormTest],
    golden_dir: &Path,
    results_dir: &Path,
    chromium: Option<&Path>,
) -> Result<Vec<Tier3Outcome>> {
    let capturer = Capturer::launch(chromium)?;
    let mut outcomes = Vec::new();
    for test in tests {
        outcomes.push(capture_and_compare(
            test,
            golden_dir,
            results_dir,
            &capturer,
        )?);
    }
    capturer.close()?;
    Ok(outcomes)
}

/// Regenerate the Tier 3 golden screenshots for the given tests.
#[cfg(feature = "screenshot")]
pub fn update_tier3(tests: &[FormTest], golden_dir: &Path, chromium: Option<&Path>) -> Result<()> {
    use crate::visual::golden;
    let capturer = Capturer::launch(chromium)?;
    for test in tests {
        for form in render_for_capture(test)? {
            let png = capturer.screenshot(&form.page, form.viewport)?;
            golden::save_png(golden_dir, &test.stem, form.engine.label(), &png)?;
        }
    }
    capturer.close()?;
    Ok(())
}

#[cfg(not(feature = "screenshot"))]
pub fn run_tier3(
    _tests: &[FormTest],
    _golden_dir: &Path,
    _results_dir: &Path,
    _chromium: Option<&Path>,
) -> Result<Vec<Tier3Outcome>> {
    Err(anyhow!(
        "Tier 3 screenshots need the `screenshot` feature: \
         cargo run -p vb6harness --features screenshot -- visual run --screenshot"
    ))
}

#[cfg(not(feature = "screenshot"))]
pub fn update_tier3(
    _tests: &[FormTest],
    _golden_dir: &Path,
    _chromium: Option<&Path>,
) -> Result<()> {
    Err(anyhow!(
        "Tier 3 screenshots need the `screenshot` feature: \
         cargo run -p vb6harness --features screenshot -- visual update --screenshot"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Encode an RGBA image as PNG bytes.
    fn encode(image: &image::RgbaImage) -> Vec<u8> {
        let mut cursor = std::io::Cursor::new(Vec::new());
        image::DynamicImage::from(image.clone())
            .write_to(&mut cursor, image::ImageFormat::Png)
            .unwrap();
        cursor.into_inner()
    }

    fn flat(width: u32, height: u32, color: image::Rgba<u8>) -> Vec<u8> {
        encode(&image::RgbaImage::from_pixel(width, height, color))
    }

    #[test]
    fn identical_captures_match() {
        let png = flat(4, 4, image::Rgba([10, 20, 30, 255]));
        let status = diff_captures(&png, &png).unwrap();
        assert!(matches!(status, PixelStatus::Identical));
        assert!(status.matches());
        assert_eq!(status.ratio(), 0.0);
    }

    #[test]
    fn changed_pixels_are_counted_and_marked_red() {
        let expected = {
            let mut image = image::RgbaImage::from_pixel(2, 1, image::Rgba([0, 0, 0, 255]));
            image.put_pixel(1, 0, image::Rgba([255, 255, 255, 255]));
            encode(&image)
        };
        let actual = flat(2, 1, image::Rgba([0, 0, 0, 255]));
        let status = diff_captures(&expected, &actual).unwrap();
        let PixelStatus::Differs {
            mismatched,
            total,
            diff_png,
        } = &status
        else {
            panic!("expected a diff, got {status:?}");
        };
        assert_eq!((*mismatched, *total), (1, 2));
        // The diff image highlights the changed pixel in red, and keeps the
        // unchanged one dimmed from the actual capture.
        let diff = image::load_from_memory(diff_png).unwrap().to_rgba8();
        assert_eq!(diff.get_pixel(1, 0).0, [255, 0, 0, 255]);
        assert_eq!(diff.get_pixel(0, 0).0, [0, 0, 0, 255]);
    }

    #[test]
    fn size_mismatch_is_reported() {
        let a = flat(2, 2, image::Rgba([0, 0, 0, 255]));
        let b = flat(3, 2, image::Rgba([0, 0, 0, 255]));
        let status = diff_captures(&a, &b).unwrap();
        assert!(matches!(
            status,
            PixelStatus::SizeMismatch {
                expected: (2, 2),
                actual: (3, 2)
            }
        ));
        assert!(!status.matches());
    }

    #[test]
    fn tolerance_is_permissive_about_small_differences() {
        let small = PixelStatus::Differs {
            mismatched: 5,
            total: 1000,
            diff_png: Vec::new(),
        };
        assert!(small.matches());
        let large = PixelStatus::Differs {
            mismatched: 11,
            total: 1000,
            diff_png: Vec::new(),
        };
        assert!(!large.matches());
        assert!(PixelStatus::MissingGolden.matches());
    }

    #[test]
    fn page_serves_bare_css_plus_the_fragment() {
        let page = page_html("<p>hi</p>", "background-color: ButtonFace");
        assert!(page.starts_with("<!DOCTYPE html>"));
        // bare_css() ships the control styles the fragment relies on.
        assert!(page.contains(".vb6-label"));
        assert!(page.contains("html, body { margin: 0; padding: 0; overflow: hidden; }"));
        assert!(page.ends_with(
            r#"<body><div class="vb6-form" style="background-color: ButtonFace"><p>hi</p></div></body></html>"#
        ));
    }

    #[test]
    fn surface_style_is_taken_from_the_rendered_wrapper() {
        let fragment = r#"<div class="vb6-form" style="border: 1px solid rgb(120, 120, 120)"><div id="Label1" class="vb6-label">hi</div></div>"#;
        assert_eq!(
            surface_style(fragment),
            "border: 1px solid rgb(120, 120, 120)"
        );
        // A fragment with no wrapper paints nothing extra.
        assert_eq!(surface_style(r#"<div class="vb6-label">hi</div>"#), "");
    }

    #[test]
    fn the_rendered_wrapper_is_unwrapped_so_the_shell_paints_it_once() {
        let fragment = r#"<div class="vb6-form" style="background: ButtonFace"><div class="vb6-label">hi</div></div>"#;
        let stripped = strip_form_wrapper(fragment);
        assert_eq!(
            stripped, r#"<div class="vb6-label">hi</div>"#,
            "the wrapper is supplied by the capture shell"
        );
        // A fragment that is not a single wrapper is left alone.
        let unwrapped = r#"<div class="vb6-label">hi</div>"#;
        assert_eq!(strip_form_wrapper(unwrapped).as_ref(), unwrapped);
    }
}
