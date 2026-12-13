# Visual Testing Plan for vb6harness

## Overview

This plan defines a visual testing system for vb6harness that captures and compares the rendered UI output of three VB6 implementations:

1. **VB6 IDE** — The legacy VB6.exe runtime on the Windows VM, the ground truth
2. **Tauri** — Desktop app using a webview that renders HTML from `TauriRenderer`
3. **WASM/Webview** — Browser-based app using `WebSysRenderer` for DOM rendering

The system produces **exact visual matching** across all three, with diagnostic output that pinpoints structural and stylistic differences between the Rust-based implementations and the VB6 IDE.

## Goals

1. **Exact HTML-level matching** between Tauri and WASM renderers (same `HeadlessRenderer` backend guarantees this)
2. **Visual screenshot matching** between all three platforms at 1:1 DPI, form size, and control state
3. **Diagnostic diff reports** — structural HTML diffs, CSS property diffs, and pixel-level diff images
4. **Per-form and per-control granularity** — failures identify exactly which form and control diverged
5. **CI-gateable** — deterministic output suitable for continuous integration

## Architecture

```
                          ┌─────────────────────────┐
                          │      vb6harness CLI      │
                          │   (visual subcommand)   │
                          └───────────┬─────────────┘
                                      │
                    ┌─────────────────┼─────────────────┐
                    │                 │                 │
           ┌────────▼───────┐ ┌──────▼───────┐ ┌──────▼───────┐
           │  Visual Engine │ │  Visual Eng. │ │  Visual Eng. │
           │  Interpreter   │ │   Tauri      │ │    WASM      │
           │  (vb6interpret)│ │  (w/ webview)│ │  (headless)  │
           └────────┬───────┘ └──────┬───────┘ └──────┬───────┘
                    │                │                │
                    │   ┌────────────┴────────────┐   │
                    │   │  Layout Engine (shared)  │   │
                    │   │  HeadlessRenderer        │   │
                    │   │  (Tauri + WASM identical)│   │
                    │   └────────────┬────────────┘   │
                    │                │                │
              ┌─────▼─────┐    ┌────▼───┐     ┌──────▼──────┐
              │   stdout  │    │  HTML  │     │   HTML DOM   │
              │ (Print    │    │ frags  │     │  (web_sys)   │
              │  output)  │    └────────┘     └─────────────┘
              └───────────┘
                                 │
                          ┌──────▼───────┐
                          │  Screenshot  │
                          │  Capture     │
                          │  (Playwright)│
                          └──────┬───────┘
                                   │
                          ┌────────▼────────┐
                          │   Screenshot    │
                          │   (VB6 IDE VM)  │
                          └─────────────────┘

                    ┌─────────────────────────────┐
                    │     Visual Comparison       │
                    │                             │
                    │  Tier 1: HTML structural    │
                    │  Tier 2: CSS property diff  │
                    │  Tier 3: Pixel diff image   │
                    └─────────────┬───────────────┘
                                  │
                          ┌───────▼────────┐
                          │  Report + Diff │
                          │  images saved  │
                          └────────────────┘
```

## Three-Tier Comparison Strategy

### Tier 1 — HTML Structural Comparison

Compare the raw HTML output from the layout engine. Tauri and WASM both use the shared `HeadlessRenderer` (directly for WASM, via `TauriRenderer` for Tauri), so this comparison is expected to always pass between those two. The VB6 IDE comparison is not HTML-based but serves as a reference for what the output should look like.

**What it catches:**
- Missing controls or containers
- Incorrect control types rendered
- Wrong property values in HTML attributes
- Structural differences in nested containers (Frame inside PictureBox, etc.)

**Mechanism:**
- All three engines produce a form-by-form HTML snapshot
- Tauri and WASM use `HeadlessRenderer.render_node()` directly on each loaded form
- VB6 IDE: HTML snapshot is not directly available; skip tier 1 for VB6
- Compare HTML strings after normalizing attribute order and whitespace

### Tier 2 — CSS Property Diff

Extract all inline style properties from the rendered HTML and compare them as structured key-value pairs. This gives a precise list of which CSS properties differ.

**What it catches:**
- Twip-to-pixel conversion differences
- Color mapping mismatches (VB6 Color → CSS)
- Font size/weight discrepancies
- Position/size off by one pixel
- Border, background, foreground mismatches

**Mechanism:**
- Parse inline `style` attributes from rendered HTML
- Normalize: sort CSS properties alphabetically, normalize spacing, unify color formats
- Diff as structured key-value pairs
- Report: `control:property` path for each mismatch

### Tier 3 — Pixel-Level Screenshot Diff

Render each form in a real browser environment and capture a screenshot. Compare screenshots pixel-by-pixel and produce a diff image highlighting differences.

**What it catches:**
- Rendering differences that HTML/CSS comparison misses
- Font rendering variations (same font, different engine)
- Border/edge anti-aliasing differences
- Layout engine edge cases (overlapping controls, z-order)

**Mechanism:**
- Use Playwright (Chromium) for headless screenshot capture
- Tauri: inject HTML into a Playwright page, screenshot
- WASM: inject DOM into a Playwright page, screenshot
- VB6 IDE: screenshot the VB6 form window on the Windows VM (see the engine
  section for its `cfg(windows)` gating)
- Compare using `diff-img` (Rust) or pixel diff in JavaScript
- Output: diff image with color-coded differences

## Engine Implementations

### Extension of the Engine Trait

Add a new `VisualEngine` trait alongside the existing `Engine` trait:

```
pub trait VisualEngine {
    fn id(&self) -> VisualEngineId;

    /// Run the test module and capture visual output for each form shown.
    /// Returns a map of form name → VisualSnapshot.
    fn capture(&self, module_path: &Path, timeout: Duration)
        -> anyhow::Result<VisualRun>;
}
```

### Visual Engine: Interpreter (Headless)

Uses `vb6interpret` with the headless layout engine. No platform-specific dependencies.

**How it works:**
1. Load and parse the test module (.bas/.vbp) via the interpreter
2. When the interpreter calls `show_form` (Print/Debug.Print doesn't show forms, but VB6 code does via `Form1.Show`), the interpreter calls into `layout::build_html_snapshot()` or per-form rendering via `HeadlessRenderer`
3. Collect HTML for each form
4. Also capture stdout text output (existing `Engine` behavior)

**Output:** HTML strings per form, captured inline

### Visual Engine: Tauri (Headless via Playwright)

Uses the Tauri renderer through a headless Playwright browser instance.

**How it works:**
1. Build `vb6interpret` with the `tauri` feature
2. Launch a headless Chromium page via Playwright (no full Tauri app needed — directly serve the rendered HTML)
3. For each form in the test:
   - Render the form HTML via `TauriRenderer` (same code path as the real app)
   - Serve it in a Playwright page with the VB6 CSS stylesheet (`vb6_css::bare_css()`)
   - Take a screenshot
4. Capture the rendered HTML for Tier 1 and Tier 2 comparison

**Why this works:** The Tauri renderer produces HTML + the vb6 CSS stylesheet. Rendering that same HTML + CSS in Playwright gives a faithful representation of what the Tauri webview would show.

### Visual Engine: WASM (Headless via Playwright)

Uses the WASM renderer through Playwright with a WebAssembly runtime.

**How it works:**
1. Build `vb6interpret` for `wasm32-unknown-unknown` target
2. Load the WASM module in a Playwright page via `wasm-bindgen` JS bindings
3. For each form:
   - Call `show_form()` or `update_form()` from WASM
   - The `WebSysRenderer` creates real DOM elements
   - Take a screenshot of the rendered DOM
4. Also extract the innerHTML of each form container for Tier 1/2 comparison

**Alternative for initial implementation:** Use `HeadlessRenderer` from the WASM build (it's available on all targets) for Tier 1/2, then add full DOM-based screenshot capture in phase 2.

### Visual Engine: VB6 IDE (Windows VM + Screenshot)

Captures screenshots of the legacy VB6.exe running on a Windows VM with the
VB6 IDE installed (native Windows). The harness code that drives
this is gated at compile time with `cfg(windows)`, mirroring how the text
`Vb6Engine` already compiles/links its native path only on Windows.

**How it works:**
1. On the Windows VM, launch the VB6 IDE via `vb6harness` (existing infrastructure)
2. Open the test project or use a minimal VB6 harness that:
   - Creates a new form with the specified controls programmatically (VB6 automation via COM)
   - OR: Use a pre-built VB6 .vbp that programmatically creates forms matching the test .frm corpus
3. Screenshot the VB6 form window (Win32 GDI capture)
4. **Practical alternative:** Use pre-recorded VB6 screenshots as golden references for each test form (see Test Design below)

**No fallback for other hosts:** the ground-truth capture is done only by
the real VB6 IDE on the Windows VM — emulated runtimes have known
irregularities that must not creep into the goldens.

**Recommendation:** Capture goldens once on the Windows VM (native GDI);
compare against them from any host. The HTML-level comparison between Tauri
and WASM stays the host-independent signal.

The comparison half of that split is implemented (see Phase 4): `ide.png` is
compared against the host captures by `visual run`, and imported by
`visual update --ide-from`. The capture half is *not* code in this repo: the
`cfg(windows)` GDI path below is the design, not a shipped module.

## Test Design

### Form-Level Tests

Visual tests are **plain VB6 forms** (`.frm` files), not a bespoke test
format: the repo already parses `.frm` files (`vb6parse::FormFile::parse`)
and loads them (`vb6runtime::layout::load_form`), and inventing a spec
mini-language would duplicate that loader for no benefit. Each form is
loaded through the same pipeline the production hosts use, so the `.frm`
parsing, twip and color conversions are exercised by every visual test.

```
# tests/visual/
#   ├── forms/
#   │   ├── basic_label.frm           # Single label control
#   │   ├── command_button.frm        # Buttons, one disabled
#   │   ├── control_states.frm        # Enabled/disabled, visible/hidden
#   │   ├── nested_containers.frm     # Frame > PictureBox > Label
#   │   └── shape_line.frm            # Shape and Line controls
#   ├── golden/                        # Committed rendered output per form
#   │   ├── basic_label/
#   │   │   ├── tauri.html            # For Tier 1/2 comparison
#   │   │   ├── wasm.html
#   │   │   ├── vb6.png               # Ground truth (Phase 4)
#   │   │   ├── tauri.png             # Phase 3
#   │   │   ├── wasm.png
#   │   │   └── tauri-vs-wasm.png     # Tier 3 pixel diff (results/ on a run)
#   │   └── ...
#   └── results/                       # Latest actuals for diagnosis (gitignored)
```

Example `.frm` form (standard VB6 format, canonical `&H00BBGGRR&` colors):

```vb
VERSION 5.00
Begin VB.Form basic_label
   Caption         =   "Test Form"
   ClientHeight    =   3000
   ClientWidth     =   4000
   ScaleHeight     =   3000
   ScaleWidth      =   4000
   Begin VB.Label Label1
      Caption         =   "Hello World"
      ForeColor       =   &H000000FF&
      BackColor       =   &H00C8FFFF&
      Left            =   500
      Top             =   500
      Width           =   1500
      Height          =   300
   End
End
```

### Golden File Management

- Golden screenshots are stored per-platform under `tests/visual/golden/<form>/`
- HTML files are stored alongside for structural comparison
- Use `vb6harness visual update` to regenerate all golden files for a test
- New tests start with no golden files; the command creates them from all three engines
- CI always runs comparison; only `visual update` is allowed locally (or with `--force`)

## Screenshot and Diff Infrastructure

### Screenshot Capture

**Playwright setup:**
- Launch headless Chromium through the Rust client `playwright-rs`
  (the crate once published as `playwright-core` is deprecated and unmaintained;
  `playwright-rs` is the maintained successor and vendors its own Node driver).
- Configure viewport: 96 DPI, form-specific dimensions (twip-to-pixel conversion at 96 DPI)
- Use a consistent font stack matching the VB6 default (MS Sans Serif / Tahoma)

The driver's bundled browser revision and the local browser cache can drift
 apart, so the browser binary is resolved in this order: `--chromium <path>`,
 then `$VB6_PLAYWRIGHT_CHROMIUM`, then the Playwright browser cache.

**Per-platform capture:**
- Tauri: Load rendered HTML + CSS into Playwright page → screenshot
- WASM: Execute WASM module → render DOM → screenshot
- VB6: Screenshot on the Windows VM (live capture) or use goldens pre-recorded there

### Diff Generation

**HTML diff (Tier 1/2):**
- Unified diff of normalized HTML strings
- CSS property diff table: `control.property | expected | actual | status`
- Save as `.diff.html` — a side-by-side HTML view highlighting differences

**Pixel diff (Tier 3):**
- Computed with the `image` crate (the `diff-img` crate is not published on
  crates.io); Playwright returns raw PNG bytes, and the pixel comparison is
  written ourselves so it also produces the diff image.
- Produce three outputs per comparison:
  - `tauri.png` / `wasm.png` — the captured screenshots
  - `tauri-vs-wasm.png` — difference image: changed pixels are painted red,
    unchanged pixels keep the capture at a quarter intensity
- Threshold: mark differences as pixels-only if < 1% of total pixels differ

## Reporting

### Output Format

```
Visual Test: basic_label
────────────────────────────────────
Tier 1 - HTML Structural:  PASS
  Tauri vs WASM: Identical HTML output
  (VB6 not applicable — no HTML output)

Tier 2 - CSS Properties:   PASS
  All 24 properties match across Tauri and WASM

Tier 3 - Pixel Screenshot: PASS
  Tauri vs WASM: 0.00% difference (0 pixels)
  Tauri vs VB6:  2.3% difference (47 pixels) — font rendering variance
  WASM vs VB6:   2.1% difference (43 pixels) — font rendering variance

Diff images: tests/visual/golden/basic_label/diff-*
```

### Summary Report

After running all visual tests:
- Pass/fail counts per tier and per platform pair
- Per-test breakdown of Tier 3 difference percentages
- Link to diff images for each failure
- JUnit XML output for CI integration (planned; `visual run` exits non-zero for
  CI today, and the corpus gate has no XML reporter)

### CI Integration

```yaml
# In CI pipeline
- name: Visual Regression Tests
  run: cargo run -p vb6harness -- visual run --baseline
  continue-on-error: false    # Fail CI on any tier 1 or tier 2 failure

- name: Visual Regression (Permissive)
  run: cargo run -p vb6harness -- visual run --permissive
  continue-on-error: true     # Tier 3 failures are warnings only
```

- Tier 1 and Tier 2 failures **always** fail CI (structural/correctness issues)
- Tier 3 pixel failures are **permissive** — font rendering variance is expected

## Implementation Phases

### Phase 1 — HTML Structural Comparison (Core)

**Scope:** Tier 1 comparison between Tauri and WASM engines only. VB6 not included.

**Deliverables:**
- New `vb6harness visual` subcommand (`visual run|update|list`)
- `VisualEngine` trait and `HeadlessEngine` implementation
- Per-form HTML capture, loading `.frm` forms through the production
  pipeline (`vb6parse::FormFile::parse` → `vb6runtime::layout::load_form`)
- HTML normalization and comparison engine
- Golden file storage (`tests/visual/golden/`)
- Initial golden set: 3-5 basic form tests

**Key files to create:**
```
projects/vb6harness/src/
  visual/
    mod.rs              # VisualEngine trait, VisualEngineId
    headless.rs         # HeadlessEngine implementation
    compare.rs          # HTML normalization, structural comparison
    capture.rs          # .frm loading (parse -> load_form)
    golden.rs           # Golden file I/O for HTML
```

### Phase 2 — CSS Property Diff

**Scope:** Tier 2 comparison — structured CSS property extraction and diffing.

**Deliverables:**
- CSS inline style parser
- Property extraction per control (mapping HTML id/class → logical control name)
- Structured diff output (property-level, with expected vs actual)
- Enhanced report showing exactly which CSS properties differ

**Key files:**
```
projects/vb6harness/src/visual/
  css_diff.rs           # CSS property parsing and comparison
```

### Phase 3 — Screenshot Capture (Tauri + WASM) — implemented

**Scope:** Tier 3 comparison between Tauri and WASM using Playwright.

**Delivered:**
- Playwright integration (headless Chromium) behind the optional `screenshot`
  cargo feature: the default `cargo test --workspace` gate never downloads the
  Node driver nor needs a browser.
- Screenshot capture of the Tauri-rendered HTML fragment and of the
  WASM-rendered fragment (the host renderers' HTML, served into a page with
  `vb6_css::bare_css()`), each at the form's own client size.
- WASM *in-browser* capture (the compiled WASM module driving a real DOM) is a
  stretch goal: the WASM fragment here is the `HeadlessRenderer` output, so the
  cross-renderer pixel check compares two host-side renderings.
- Pixel diff image generated with the `image` crate (`diff-img` is not on
  crates.io); changed pixels are painted red over a dimmed capture.
- Golden screenshot storage and comparison:
  `tests/visual/golden/<stem>/{tauri,wasm}.png`.
- `--screenshot` flag to enable Tier 3 (opt-in and slow); `--strict` is what
  turns a Tier 3 mismatch into a failure.

**Key files:**
```
projects/vb6harness/
  Cargo.toml            # optional `playwright-rs` + `tokio`, `screenshot` feature
src/visual/
  screenshot.rs         # Playwright integration, capture + diff
```

The capture page re-draws the form surface the Tauri renderer paints, taken
from that renderer's own wrapper style, and the rendered wrapper is unwrapped
so the surface is drawn once: otherwise both captures inherit a nested border
and the pixel comparison measures the wrapper instead of the form.

### Phase 4 — VB6 IDE Screenshot (partly implemented)

**Scope:** Ground truth from VB6.exe on the Windows VM. The capture stays on the
VM; the comparison is host-independent and implemented.

**Delivered:**
- `golden/<test>/ide.png` comparison: `visual run` pixel-diffs the committed IDE
  screenshot against the `tauri.png` / `wasm.png` goldens and writes
  `results/<test>/ide-vs-{tauri,wasm}.png`. No VM, no browser, no cargo feature.
- `visual update --ide-from <dir>` imports a directory of VM screenshots as the
  `ide.png` goldens, re-encoding each PNG so capture-tool metadata (timestamp,
  path, machine name) never enters the repo.
- The budget is deliberately loose (`IDE_MISMATCH_TOLERANCE`, 20% of pixels):
  GDI rasterizes fonts differently from Chromium. A ground-truth mismatch is
  advisory without `--strict`.

**Not delivered:** the capture itself. The plan's `cfg(windows)` GDI capture code
is not written: it only ever runs on the VM, and the harness that would drive it
(VB6 IDE opened on a given form) is a VM-side project, not a repo-side one.
Capture by hand for now:

1. On the VM, open the form in the VB6 IDE at 96 DPI with nothing scaling the
   display, and screenshot the form's *client area* (the size must match the
   host capture, or the diff reports a size mismatch).
2. Save it as `<dir>/<test>.png` named after the corpus test, and copy the
   directory to the machine running the harness. Keep that directory out of git:
   `tests/visual/vm-capture/` is already gitignored, and no VM path, host name,
   or SSH detail belongs in the repo — only the imported `ide.png` goldens do.
3. `cargo run -p vb6harness -- visual update --ide-from tests/visual/vm-capture`

**Known limitations:** The native VM screenshots are the reference. There is
no emulated fallback: emulated runtimes have known rendering irregularities
that must not creep into the goldens.

**Decision:** Defer the VM capture until there is demand. The HTML-level and
Tier 3 comparison between Tauri and WASM is the critical signal; the IDE
comparison is the one that says whether either renderer matches the spec.

## Running the Tests

```bash
# Run all visual tests with HTML comparison only (fast)
cargo run -p vb6harness -- visual run

# Run with screenshot comparison (slow; needs the `screenshot` cargo feature
# and a Chromium build — see `visual --help` for the discovery order)
cargo run -p vb6harness --features screenshot -- visual run --screenshot

# Update golden files for a specific test
cargo run -p vb6harness -- visual update basic_label

# Update all golden files
cargo run -p vb6harness -- visual update --all

# Run every tier, failing on any Tier 3 or IDE ground-truth mismatch
cargo run -p vb6harness -- visual run --strict --verbose

# List available visual tests
cargo run -p vb6harness -- visual list

# Import the IDE screenshots captured on the Windows VM
cargo run -p vb6harness -- visual update --ide-from tests/visual/vm-capture
```

## Diagnostic Output for IDE vs Runtime Differences

The primary use case — diagnosing why the Tauri/WASM implementations differ from the VB6 IDE — is supported through:

1. **CSS Property Diff Report** — Shows exactly which style properties differ between the Rust runtime rendering and the VB6 IDE appearance. This pinpoints twip conversion errors, color mismatches, font issues, and sizing discrepancies.

2. **HTML Structure Diff** — If Tauri and WASM produce different HTML (which they shouldn't since they share `HeadlessRenderer`), this immediately flags a bug in one of the renderer implementations.

3. **Pixel Diff Images** — Visual diff images for Tauri vs VB6 and WASM vs VB6 show the actual visual impact of CSS differences. Useful for understanding whether a 1-pixel shift is a twip conversion bug or an acceptable rendering variance.

4. **Control-Level Report** — Each control's CSS properties are reported individually (e.g., `Label1:font-size | 11px | 12px`), making it trivial to identify which controls need fixes.

## File Output Summary

Each visual test run produces:

```
tests/visual/
  golden/
    <test>/
      ide.png                 # VB6 IDE screenshot, imported from the VM capture
      tauri.png / wasm.png    # Tier 3 screenshot goldens
  results/
    <test>/
      tauri.html              # Rendered HTML (Tier 1)
      wasm.html               # Rendered HTML (Tier 1)
      tauri.png               # Screenshot (Tier 3)
      wasm.png                # Screenshot (Tier 3)
      tauri-vs-wasm.png       # Pixel diff (Tier 3)
      ide-vs-tauri.png        # IDE ground-truth pixel diff
      ide-vs-wasm.png
```

The `ide.png` golden is the only VM artifact; both `ide-vs-*` pixel diffs are
produced on any host by `visual run`, which compares the committed goldens.
The capture step is the VM-only half (see Visual Engine: VB6 IDE), so an absent
`ide.png` simply means the form has no ground truth yet.
