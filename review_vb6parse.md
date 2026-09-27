# vb6parse Review

## 1. Security Issues

### 1.1 [CRITICAL] Unfixed Fuzzing Crashes — Panic on Malformed Input

There are **two known, unfixed panic bugs** discovered by the fuzzing harness. Both cause panics (not graceful errors) when processing crafted input.

**a) UTF-8 Character Boundary Panic in `SourceStream`**
- **Location**: `src/io/source_stream.rs:163`, `:310`
- **Root cause**: After Windows-1252 → UTF-8 decoding, string slicing operations can split multi-byte UTF-8 characters mid-character.
- **Impact**: Affects **all 9 fuzz targets** — every parser will panic on non-ASCII content in Windows-1252 files.
- **Triggers found by fuzzing**: Chinese filenames, Cyrillic text, special characters in string literals, Chinese characters in form captions.
- **Example**: Chinese characters (TLB×é¼þ — bytes `215,233,188,254`) in path references crashes the project file fuzzer.
- **Status documented in**: `fuzz/Recent_Failures.md` — marked "Needs fix"
- **Fix**: String slicing must use character boundary checks (`is_char_boundary`) or operate on byte slices.

**b) Integer Underflow in FRX Resource File Parsing**
- **Location**: `src/files/resource/mod.rs:593`
- **Root cause**: Size fields in resource file headers are read as `u32` but subtracted without checked arithmetic.
- **Malformed input**: 12-byte header `[0, 0, 0, 0, 108, 116, 0, 0, 0, 0, 0, 0]` triggers underflow.
- **Status documented in**: `fuzz/Recent_Failures.md` — marked "Needs fix"
- **Fix**: Use checked subtraction (`saturating_sub` or `checked_sub`) and validate size fields before use.

**Why this is critical**: If vb6parse is used as a library to process untrusted VB6 source files, an attacker can craft malicious files that crash the host process. This is a denial-of-vector (DoS) class vulnerability.

---

### 1.2 [HIGH] No Dependency Vulnerability Scanning in CI

- **Configuration exists**: `deny.toml` is present with license and advisory sections configured.
- **Not used in CI**: `validate.yml` runs `cargo test` but never runs `cargo deny check` or `cargo deny check advisories`.
- **Impact**: Known dependency vulnerabilities could slip into builds without detection.
- **Also missing**: No `cargo clippy` step in CI, no security linting.

---

### 1.3 [MEDIUM] GitHub Actions Not Pinned to SHA Hashes

All workflow files use versioned action references (`actions/checkout@v4`, `actions/setup-node@v4`, etc.) without full SHA pinning. For example:

```yaml
uses: actions/checkout@v4   # vulnerable to tag override
```

Should be:
```yaml
uses: actions/checkout@a5ac7e51b41094c92402da3b24376905380afc29  # pinned SHA
```

**Affected workflows**: `validate.yml`, `pages.yml`, `playground-wasm.yml`, `coverage.yml`, `benchmarks.yml`.

**Impact**: Compromised action tags could inject malicious code into CI pipelines.

---

### 1.4 [MEDIUM] CI Workflows Commit Directly to Repo Without Review

- `coverage.yml`, `benchmarks.yml`, and `playground-wasm.yml` all push changes to the repository.
- These use the `github-actions[bot]` identity with `contents: write` permission.
- If the upstream actions in these workflows are compromised, an attacker could inject arbitrary content.

---

### 1.5 [LOW] No File Size Limits on Input

`SourceFile::from_file` uses `fs::read` with no file size limits. A very large file could cause memory exhaustion (DoS). No bounds checking on input size before reading.

---

## 2. API Design Concerns

### 2.1 [HIGH] `pub mod` Exposes Internal Types Transitively

- **Location**: `src/lib.rs:187-193`
- All six layer modules are declared `pub mod`, making everything inside them public transitively.
- Internal types like `ParserContext`, `SourceContext`, and `SourceContextInner` leak into the public API when they should be internal.
- **Fix**: Use `pub(crate)` for module declarations and selectively re-export only the stable API types. Add `#[doc(hidden)]` to internal types.

---

### 2.2 [HIGH] `ParseResult` Has Excessive Surface Area

- `ParseResult<'a, T>` exposes **20+ public methods**: `has_result`, `unpack`, `unpack_with_recovery`, `unpack_with_severity`, `unwrap`, `unwrap_or_fail`, `ok_or_errors`, `into_result`, `into_failures`, `failures`, `recovery_events`, `into_recovery_events`, `has_failures`, `push_failure`, `append_failures`, `errors`, `warnings`, `all_diagnostics`, `diagnostics`, `map`, `and_then`.
- This is excessive for what is essentially a "result with sidecar diagnostics."
- **Suggestion**: Consider whether `map`/`and_then` are needed for users. Consider if recovery metadata could be separated into a different type.

---

### 2.3 [MEDIUM] `ErrorDetails` Exposes Internal Implementation Details

- Has 9 public fields including `source_content: &'a str` which is an internal borrowing concern exposed publicly.
- Users are forced to understand internal implementation details.
- **Suggestion**: Consider a builder pattern (`ErrorDetails::builder()`) or private fields with accessor methods.

---

### 2.4 [MEDIUM] `Severity::Note` Has No Independent Semantics

- `Severity::Note` exists as an enum variant but is never distinguished from `Severity::Warning` in any consumer.
- `Diagnostics::from_details` groups `Severity::Warning | Severity::Note` together.
- **Suggestion**: Either remove `Note` or give it a real role (e.g., non-fatal informational messages).

---

### 2.5 [LOW] Inconsistent Re-export Strategy

- Some `parsers` items are re-exported at top level (`ConcreteSyntaxTree`, `ParseResult`), while others require `use vb6parse::parsers::...`.
- This is inconsistent and adds cognitive load for users.

---

### 2.6 [LOW] 60+ Control Type Modules

- Each VB6 control type (Label, ListBox, TextBox, etc.) has its own module in `language/controls/`.
- These are essentially property mapping tables — a more data-driven approach (e.g., TOML-based control definitions) could reduce maintenance burden.

---

### 2.7 [LOW] Missing `serde` Derive on Public Types

Many public types (`ErrorDetails`, `ParseResult`, file types) do not implement `serde::Serialize`/`Deserialize`, which limits their use as API response types or in serialization workflows.

---

## 3. Test & Coverage Concerns

### 3.1 [HIGH] Fuzzing Not Integrated into CI

- 9 fuzz targets exist across all layers (sourcefile_decode, sourcestream, tokenize, cst_parse, project_file, class_file, module_file, form_file, form_resource).
- Fuzzing requires `nightly` toolchain and `cargo-fuzz` — neither is installed in CI.
- **Suggestion**: Add a scheduled nightly fuzzing job that runs all 9 targets for a limited time (e.g., 30 minutes) and reports findings.

---

### 3.2 [MEDIUM] Fuzzing Artifacts Committed to Repository

- Crash artifacts from fuzzing are tracked in `fuzz/artifacts/` (committed to git).
- This inflates repo size and may cause confusion during review.
- **Suggestion**: Add `fuzz/artifacts/` to `.gitignore` and use a separate mechanism (or `cargo fuzz`'s built-in corpus management).

---

### 3.3 [MEDIUM] VB6 Harness Requires Wine + Licensed VB6

- The test harness runs `VB6.exe` via Wine on Linux. This requires a licensed VB6 installation.
- The harness is effectively non-functional in CI without this setup.
- The compiler engine is referenced in main.rs but is a placeholder: `bail!("The compiler engine is not implemented yet")`.

---

## 4. Architectural Observations

### 4.1 [POSITIVE] Excellent Layered Architecture

Clear separation: I/O Layer → Lexer Layer → Parser Layer → File Parsers. Each layer builds on the one below with consistent `ParseResult<T>` pattern for partial success.

### 4.2 [POSITIVE] Rowan-based CST

Using `rowan` for the concrete syntax tree is a proven approach for language tooling. Full source fidelity with efficient green node representation.

### 4.3 [POSITIVE] Comprehensive Fuzzing Infrastructure

9 fuzz targets covering every layer is excellent. Well-documented fuzzing process with corpus management and recent failures tracking.

### 4.4 [POSITIVE] Rich Error Diagnostics

Ariadne formatting for beautiful error reports, layered error types (`LexerError`, `ModuleError`, `FormError`, etc.) with automatic conversion into unified `ErrorKind`.

### 4.5 [NEUTRAL] WASM Support

Conditional compilation with `cfg(target_arch = "wasm32")` for browser playground is well-designed, but:
- No dedicated WASM example or integration test exists.
- The WASM module has no documentation examples.

---

## 5. Feature Suggestions

### 5.1 Add `cargo-semver-checks` to CI

Prevent accidental breaking changes to the public API by adding semver-compatibility checks.

### 5.2 Add `impl std::error::Error` for `ParseResult`

Currently only `ErrorDetails` implements `std::error::Error`. Adding this to `ParseResult` would improve ergonomics.

### 5.3 Add `Send + Sync` Bounds or Documentation

Types that cross threads should either implement `Send + Sync` or document which types are not thread-safe.

### 5.4 Add a Visitor Pattern for CST Navigation

The library provides raw CST navigation but no visitor pattern. Adding an iterator/visitor would make tree traversal much more ergonomic.

### 5.5 Consider Data-Driven Control Definitions

Replace the 60+ individual control modules in `language/controls/` with a data-driven approach (TOML/YAML control definitions) to reduce maintenance burden.

### 5.6 Add Input Size Limits

Add a configurable maximum input size to `SourceFile::from_file` and `SourceFile::decode_with_replacement` to prevent DoS via very large files.

---

## 6. Prioritized Action Items

| Priority | Item | Severity |
|----------|------|----------|
| 1 | Fix UTF-8 boundary panic in `SourceStream` | CRITICAL |
| 2 | Fix integer underflow in FRX resource parser | CRITICAL |
| 3 | Integrate `cargo deny check advisories` into CI | HIGH |
| 4 | Enforce public API boundaries (`pub(crate)`) | HIGH |
| 5 | Add scheduled nightly fuzzing to CI | HIGH |
| 6 | Pin GitHub Actions to SHA hashes | MEDIUM |
| 7 | Add `cargo clippy` step to CI | MEDIUM |
| 8 | Add `cargo-semver-checks` to CI | LOW |
| 9 | Add `serde` derives to public types | LOW |
| 10 | Add visitor pattern for CST | LOW |
| 11 | Add input size limits | LOW |
