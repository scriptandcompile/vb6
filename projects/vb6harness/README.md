# vb6harness

A differential test harness for the VB6 interpreter and compiler. It runs a
corpus of VB6 test modules through each engine (`vb6interpret`, the future
`vb6compile`, and the legacy `VB6.exe`) and compares their `Print` output
against committed golden files. The legacy `VB6.exe` engine runs on the
Windows VM with the VB6 IDE installed — the golden standard; everything else
runs from Linux or Windows.

All commands below run from the workspace root (the directory containing the
top-level `Cargo.toml`).

## Layout

```
projects/
  vb6harness/         this crate
    src/engines/      vb6interpret / vb6compile / VB6.exe backends
    src/visual/       Tier 1/2 HTML comparison, Tier 3 screenshots
tests/
  suite/              the test corpus (.bas modules)
    basic/
  golden/             committed expected output, one .txt per test module
  visual/
    forms/            the visual form corpus (.frm files)
    golden/           committed rendered HTML, plus PNG screenshots and the
                      IDE ground truth, per form and engine
    results/          latest actuals for diagnosis (gitignored)
```

## Quick start (no VB6 needed)

Run every corpus module through `vb6interpret` and compare against the goldens:

```
cargo run -p vb6harness -- run
```

This is the same check the CI gate runs:

```
cargo test -p vb6harness
cargo test --workspace --locked
```

The harness crate has a `golden_suite_matches_interpreter` test (in
`src/main.rs`) that fails the build if interpreter output diverges from the
committed goldens.

Exit code is `0` only when every engine/test combination passes; otherwise the
mismatches are printed and the exit code is `1`.

## Running on Linux

Interpreter only (the VB6 engine skips there — its goldens are captured on
the Windows VM with the VB6 IDE):

```
cargo run -p vb6harness -- run
```

## Running on Windows

Interpreter only:

```
cargo run -p vb6harness -- run
```

Also run the legacy compiler natively (requires VB6 to be installed):

```
cargo run -p vb6harness -- run --vb6 --vb6-path "C:\Program Files (x86)\Microsoft Visual Studio\VB98\VB6.EXE"
```

Or via the environment variable:

```
$env:VB6_PATH = "C:\Program Files (x86)\Microsoft Visual Studio\VB98\VB6.EXE"
cargo run -p vb6harness -- run --vb6
```

## Selecting tests

Filter by category (defined per module by the `CATEGORY` header directive) or
by a path substring:

```
cargo run -p vb6harness -- run --category basic
cargo run -p vb6harness -- run --test arithmetic
```

Combine with `--vb6` to narrow a compiler run:

```
cargo run -p vb6harness -- run --vb6 --test variables
```

## Golden files

Golden files live in `tests/golden/<stem>.txt` (one line per expected output
line). Example for `tests/suite/basic/variables.bas`:

```text
100005
world
hello world
3.375
3.75
True
False
3
```

Comparison is per line:

- Lines are whitespace-trimmed before comparing. Real VB6 pads numbers when
  writing with `Print #`, so leading/trailing spaces and column widths are
  ignored.
- Lines that parse as numbers are compared as `f64` within a tolerance so
  equivalent float spellings match (default `1e-12`, overridable per test with
  the `TOLERANCE` directive). `0.30000000000000004` matches `0.3`.
- Everything else must match exactly, including order and line count.

Regenerate goldens from an engine's current output with `update-golden`. The
default source is the interpreter:

```
cargo run -p vb6harness -- update-golden
```

To stamp goldens from the legacy compiler's real output (run on the Windows
VM with the VB6 IDE installed — the golden standard):

```
cargo run -p vb6harness -- update-golden --engine vb6 --vb6-path <path/to/VB6.EXE>
```

Always review the diff before committing regenerated goldens:

```
git diff -- tests/golden
```

## Visual tests

Tier 1 visual tests are ordinary VB6 forms under `tests/visual/forms/`,
loaded through the same parse → convert → render pipeline the production
Tauri and WASM hosts use. Each form is rendered by both host renderers and
the normalized HTML is compared against `tests/visual/golden/<form>/<engine>.html`:

```
cargo run -p vb6harness -- visual list           # discover the corpus
cargo run -p vb6harness -- visual run            # compare against goldens
cargo run -p vb6harness -- visual update --all   # regenerate goldens
```

Normalization sorts attributes and style declarations and collapses
whitespace, so goldens stay stable across cosmetic differences; diffs report
per-control (tag + attributes), and every golden mismatch also prints a
Tier 2 CSS property table (`control:property: expected -> actual`) naming
the exact control and style that diverged. `visual run --strict` additionally fails when
`TauriRenderer` and `HeadlessRenderer` HTML diverge (today they do: the Tauri
host wraps the form in a `<div class="vb6-form">` the WASM host omits). Like
the text goldens, a `visual_golden_matches_forms` test fails the build when
committed visual goldens drift.

### Tier 3: screenshots

Tier 3 renders the same fragments again, serves each one to headless Chromium
through Playwright (with `vb6_css::bare_css()` and the form's own client size
as the viewport), captures a screenshot of each host renderer, and pixel-diffs
them: each capture against its committed golden screenshot, plus Tauri against
WASM. It is opt-in and slow, and it lives behind a cargo feature so the default
`cargo test --workspace` gate never downloads the Playwright driver:

```
cargo run -p vb6harness --features screenshot -- visual run --screenshot
cargo run -p vb6harness --features screenshot -- visual update --screenshot  # goldens
```

A Chromium build is resolved from `--chromium <path>`, then
`$VB6_PLAYWRIGHT_CHROMIUM`, then the Playwright browser cache — the driver's
pinned browser revision and the local cache drift apart, so pointing at one
build is usually needed. Captures and the `tauri-vs-wasm.png` diff image land
under `tests/visual/results/<form>/` (gitignored); the golden screenshots are
`tests/visual/golden/<form>/{tauri,wasm}.png`. Tier 3 mismatches are advisory
because font rendering varies between engines and hosts: `--strict` is what
turns a >1% difference into a failing build.

In the capture page the form surface is drawn once, and the rendered
`.vb6-form` wrapper is unwrapped into the shell: nesting it twice offsets every
control by that wrapper's border, and the pixel comparison measures the wrapper
rather than the form. What is *not* captured is the real WASM host: the WASM
capture is `HeadlessRenderer` HTML rather than the compiled WASM module driving
a browser DOM, which stays a stretch goal.

### VB6 IDE ground truth

The VB6 IDE is the spec the renderers are supposed to match. Its screenshot is
the ground truth, and it is compared against the two host captures by
`visual run` — no VM, no browser, no cargo feature:

```
cargo run -p vb6harness -- visual run                      # compares ide.png
cargo run -p vb6harness -- visual update --ide-from <dir>  # import VM captures
```

Getting `golden/<test>/ide.png` is the VM-only step: build each corpus form as a
VB6 executable on the Windows VM and capture the form's client area (same size
as the host capture, or the diff reports a size mismatch). The scripts that do
this on the VM live in `docs/vm-capture/`; `tests/visual/vm-capture/` holds the
copied-out PNGs and is gitignored, and with it any VM host name, path, or SSH
detail: the only thing that enters git is the pixels. `--ide-from` re-encodes
each PNG into the golden, which drops the capture tool's metadata (timestamp,
path, machine name) and GDI's undefined alpha channel so neither lands in git.

GDI rasterizes fonts differently from Chromium, so the ground-truth budget is
loose (`IDE_MISMATCH_TOLERANCE`, 20% of pixels) and a mismatch is advisory
without `--strict`. The `ide-vs-tauri.png` / `ide-vs-wasm.png` diff images
under `tests/visual/results/<test>/` are the useful artifact: they show whether
a shift is a twip-conversion bug or acceptable rendering variance.

The budget is deliberately coarse, and a passing form can still be semantically
wrong: outline-only content costs few pixels, so a control drawn in the wrong
shape slips under the budget. Read the diff images, don't trust the percentage.
The first captures show that: on `shape_line` the IDE draws the `Shape`
control's curve and the `Line` control, while the host captures draw a box in
the curve's place and no line at all. That is a rendering gap worth fixing, not
a threshold to tune.

## Writing corpus tests

Test modules are plain, VB6-native `.bas` files. Output goes to a file with
`Print #1, <expr>`, one value per line:

```vb
Attribute VB_Name = "Variables"
Option Explicit

' TEST: Variables and constants
' CATEGORY: basic
' DESCRIPTION: Declarations, assignment, and typed arithmetic.

Const GREETING = "hello"

Sub Main()
    Dim x As Integer
    Dim firstName As String
    x = 5
    firstName = "world"
    Print #1, x + 5
    Print #1, firstName
    Print #1, GREETING & " " & firstName
End Sub
```

Because the corpus is VB6-native, the file compiled by `VB6.exe` is the
committed file itself; the harness only wraps the entry point (see below).

Optional header directives appear in comment lines before the first
`Sub`/`Function` and take the form `' KEY: value`:

| Directive          | Meaning                                                       |
| ------------------ | ------------------------------------------------------------- |
| `TEST`             | Display name (defaults to the file name).                     |
| `CATEGORY`         | Grouping tag, matched by `--category`.                        |
| `TIMEOUT`          | Per-engine timeout in seconds (default 30).                   |
| `TOLERANCE`        | Numeric comparison tolerance for this test.                   |
| `KNOWN_ISSUE`      | Expected failure; the reason is reported.                     |
| `SKIP_VB6`         | Skip the VB6 engine; value is the reason.                     |
| `SKIP_INTERPRETER` | Skip the interpreter; value is the reason.                    |
| `SKIP_COMPILER`    | Skip the compiler; value is the reason.                       |

Unknown directives are ignored so the files stay valid VB6.

Two interpreter-only extensions let corpus files probe console behavior; tag
those modules `SKIP_VB6` because bare `Print` does not compile in a standard
module and `Debug.Print` is a no-op in a compiled exe:

```vb
Sub Main()
    Print "bare print"     ' console output extension
    Debug.Print "debug"    ' console output extension
End Sub
```

## Additional options

```
--verbose     print every result, not just failures
--junit FILE  write a JUnit XML report (written on both success and failure)
--compiler    also run the vb6compile engine (currently always skipped)
--suite DIR   suite directory, absolute or relative to the workspace root
--golden-dir DIR   golden directory (default tests/golden)
```

`VB6_WORKSPACE_ROOT` overrides the workspace root discovery (normally located
by walking up from the harness crate to the root `Cargo.toml`).

## How the VB6 engine works

For each module the engine builds a throwaway project under
`target/harness-work/<stem>/`:

1. Copies the committed `.bas`, renaming `Sub Main` to `Sub TestMain`.
2. Adds a generated `startup.bas` that wraps the entry point:
   `Open "out.txt" For Output As #1` / `TestMain` / `Close #1`.
3. Compiles with `VB6.exe /make test.vbp`, natively on Windows hosts
   (`cfg(windows)`) — the engine skips elsewhere.
4. Runs the produced `test.exe` from the build directory and reads `out.txt`.
5. Returns the output lines for comparison against the golden file.

The committed corpus files are never modified.

## Limitations

- `--compiler` is not implemented yet: `vb6compile` does not emit program
  output, so that engine always reports `Skipped`.
- The real-VB6 path can only be exercised where VB6 runs: the Windows VM
  with the VB6 IDE installed — the golden standard. There is no emulated
  fallback; emulated runtimes have irregularities the goldens must not
  absorb. The golden gate (`cargo test`) does not require it.
