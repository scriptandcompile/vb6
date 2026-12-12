# vb6runtime Review

## Project Overview

vb6runtime is a Rust crate implementing the VB6 runtime standard library and form layout engine. It provides value semantics (`VBVariant`), 300+ VB6 built-in function implementations, process-global runtime state management with pluggable backends, and a form layout/rendering engine that targets Tauri and WASM.

---

## 1. Concerns

### 1.1 Thread Safety via Mutex Poisoning Everywhere
Every shared state subsystem (file, random, settings, interaction, clock, environment) uses `OnceLock<Mutex<T>>` with `unwrap_or_else(|e| e.into_inner())` throughout. While using `into_inner()` to recover from poison is correct, this pattern appears dozens of times with no centralised error handling. If a panic occurs in any stateful operation during a test or interpreter run, the lock becomes poisoned and the `unwrap_or_else` silently continues — the caller has no way to know the lock was poisoned. Consider logging or at minimum documenting this behavior.

**Files affected:** `state/random/mod.rs`, `state/file/mod.rs`, `state/settings/mod.rs`, `state/interaction/mod.rs`, `state/clock/`, `state/environment/`

### 1.2 Static Global State in `err.rs`
`state/err.rs` uses a process-wide `AtomicI32` with `Ordering::Relaxed`. `Err.Number` in VB6 is effectively per-thread in multithreaded apps (Apartment threading model), and using `Relaxed` ordering could allow stale reads across threads. Consider `Ordering::SeqCst` or `Ordering::Acquire`/`Ordering::Release` to ensure visibility.

### 1.3 File I/O Uses `RefCell` on `thread_local!`
`state/file/mod.rs` stores open file handles in `thread_local! RefCell<HashMap<i16, OpenFile>>`. This means file handles are not shared across threads, which matches VB6's single-threaded nature for the interpreter, but may cause confusion if someone tries to use the file I/O functions from multiple Rust threads concurrently.

### 1.4 `VBObject` Trait Requires `Send + Sync`
The `VBObject` trait (value.rs:24) requires `Send + Sync`, meaning any object held in a `VBVariant` must be safe to share across threads. This is reasonable for a runtime value system, but if a user implements `VBObject` for a type containing non-thread-safe interior mutability (e.g., `Rc<RefCell<T>>`), they will get a compile error. This is correct but could be surprising.

### 1.5 No Backpressure on SendKeys Strokes
`SendKeysRequest::parse()` can expand `{RIGHT 65535}` into 65,535 `Keystroke` entries in a single `Vec`. There's no practical limit enforced on the total number of strokes beyond the repeat count upper bound. A malicious or erroneous input could allocate large vectors.

---

## 2. Feature Gaps

### 2.1 Incomplete Library Coverage
The library module documents 14 categories, but several major VB6 builtin areas appear to be missing or sparse:
- **Variant management functions**: `VarType` is in conversion but `IsRef` is missing
- **Collection class**: No runtime Collection implementation (though `VBObject` can hold it)
- **Dictionary class**: No runtime Dictionary implementation
- **Error handling**: `Err.Raise`, `Err.Description`, `Err.Source` are not implemented at the runtime level
- **Format function**: `Format$` function is not visible in the string library — need to verify if it exists

### 2.2 No User-Defined Type (UDT) Runtime Support
VB6 supports user-defined types (structures) via `Type` blocks in modules. The runtime has `VBType::UserType` but no corresponding `VBVariant` variant or serialization/deserialization for UDT fields at runtime.

### 2.3 Enum Types Are Bare-Bones
`VBType::Enum` maps to `VBVariant::Long(0)` as default (value.rs:706). VB6 enums are actually full types with named members and type checking. The runtime has no enum member resolution or type enforcement.

### 2.4 No `On Error GoTo` Error Handler State
The runtime tracks `Err.Number` via a global atomic, but there is no mechanism for tracking the active error handler context (`On Error GoTo label`), which would be needed for full interpreter error handling.

### 2.5 Form Layout: Limited Container Support
The layout converter handles nested containers (`Frame`, `PictureBox`), but VB6 containers support nesting controls with Z-order, tab order, and z-order manipulation (`ZOrder` method) which may not be fully modeled.

### 2.6 No `With` Statement Support
The interpreter may handle `With`, but the runtime has no corresponding support for tracking the implicit object reference that `With` creates.

### 2.7 `App` Object Is Not Implemented
VB6 provides an `App` object with properties like `App.Path`, `App.Title`, `App.EXEName`. These are typically backed by the module, but a runtime App object is not present.

---

## 3. Improvements

### 3.1 Centralise Lock-Poison Recovery
Introduce a helper macro or function for the repeated `lock().unwrap_or_else(|e| e.into_inner())` pattern. This reduces boilerplate and makes it easy to add logging later:

```rust
fn lock_or_panic<T>(lock: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match lock.lock() {
        Ok(g) => g,
        Err(e) => {
            log::warn!("Mutex was poisoned");
            e.into_inner()
        }
    }
}
```

### 3.2 Performance: `OnceLock` Lazy Init Without Inner `Mutex`
Several subsystems use `OnceLock<Mutex<T>>` where `T` is only written once (at initialization) and read-only thereafter. For read-heavy subsystems like `clock` and `environment`, consider `OnceLock<RwLock<T>>` or `OnceLock<T>` with interior mutation via `Cell`/`RefCell` to reduce lock contention.

### 3.3 Add `Clone` to `VBObject` Derivation
Rather than requiring `clone_box()` for every `VBObject` implementation, consider deriving `Clone` on `VBVariant` differently or adding a `Clone` bound to `VBObject`. This would reduce boilerplate for implementors.

### 3.4 `parse_vb_number` Regex
The string-to-number parser in `value.rs` (line 1221) is a manual implementation that handles `&H`, `&O`, and type suffixes. Consider using a proper regex or a state machine for clarity and correctness, especially around edge cases with type suffixes mixed with prefixes.

### 3.5 Date Parsing Edge Cases
`parse_vb_date` handles `M/D/YYYY`, `YYYY-M-D`, and `YYYYMMDD` formats. Consider adding ISO 8601 support (`YYYY-MM-DD`) and locale-aware date parsing for broader compatibility with legacy VB6 applications that may use regional date formats.

### 3.6 Currency Conversion Safety
`VBCurrency::from` at value.rs:371 accepts any `i64` as a scaled currency value without range checking. VB6 Currency has a range of -922,337,203,685,477.5808 to 922,337,203,685,477.5807 (i.e., scaled values of `-9223372036854775808` to `9223372036854775807`). Since these map to `i64::MIN` and `i64::MAX` respectively, the current representation is correct, but adding a const for the range would improve documentation.

### 3.7 Array Bounds Checking
`ArrayValue` supports arbitrary bounds per dimension. Consider adding a configurable bounds-checking mode (strict vs. permissive) to allow interpreters to match VB6's runtime flag for whether to raise error 9 (Subscript out of range) on invalid access.

### 3.8 Memory Backend File Path Normalization
`state/file/memory/` and `state/file/mod.rs` `resolve_path` uses `path.is_absolute()` to determine path resolution, but on different platforms the notion of "absolute" differs. Consider normalizing paths with a canonical representation internally.

### 3.9 Layout Engine: CSS Injection
The layout engine generates CSS from `LayoutStyle` objects. Consider adding a mechanism for runtime style overrides (e.g., via CSS custom properties or a style hook system) so hosts can apply themes or user preferences without modifying the generated CSS.

### 3.10 `matches_wildcard` Implementation
The `matches_wildcard` function in `state/file/mod.rs` (line 608) does a case-insensitive substring match rather than proper glob matching. When the pattern is `"*.txt"`, it checks if the filename contains `"*.txt"` as a substring, which is incorrect. It should match the `*` as a wildcard. The function comment even says "Simple wildcard" but the implementation doesn't handle wildcards at all beyond the bare `"*"` case. This is a bug that will cause `Dir("*.txt")` to not work correctly.

---

## 4. Security Issues

### 4.1 [HIGH] `SendKeys` Can Inject Keystrokes Into Any Window
The `SendKeys` implementation, when using the native backend, can inject keystrokes into the active window. On the native backend (`state/interaction/native.rs`), this uses platform-specific APIs (`SendInput` on Windows, `xdotool` on Linux, `osascript` on macOS). There is no safety gate or user confirmation. While this matches VB6 behavior, it could be misused in an interpreter that processes untrusted VB6 code.

**Recommendation:** Add a configuration flag to the native backend to disable or sandbox `SendKeys` and `Shell` operations.

### 4.2 [HIGH] `Shell` and `AppActivate` Execute Arbitrary Commands
The `Shell` function spawns arbitrary processes, and `AppActivate` interacts with arbitrary windows. In a context where vb6runtime interprets untrusted code (e.g., a web playground), these operations should be disabled or sandboxed. The memory backend already supports this, but the native backend has no such guard.

**Recommendation:** Add a `sandboxed` mode to the interaction backend that denies `Shell`, `SendKeys`, and `AppActivate` by default.

### 4.3 [MEDIUM] File I/O Has No Path Traversal Protection
The file I/O subsystem allows arbitrary path resolution via `resolve_path`, which joins relative paths against the configured root. However, there is no protection against `..` traversal that escapes the root directory. If a user sets `set_root("/some/sandbox")`, a VB6 program can still read/write files outside that directory using paths like `../etc/passwd`.

**Recommendation:** After `resolve_path`, verify the result starts with the configured root. Reject or canonicalise paths that escape.

### 4.4 [MEDIUM] Settings Store Path Validation
`state/settings/mod.rs` validates path components with `valid_component` (line 74) which rejects `/`, `\`, `\0`, `:`, `*`, `?`, `"`, `<`, `>`, `|`, `.`, and `..`. This is good. However, the rejection uses `contains()` which would reject a component like `"my..folder"` because it contains `..` as a substring, which is overly strict but safe.

### 4.5 [LOW] WASM `SendKeys` via `osascript`/`xdotool`
On Linux, the native backend uses `xdotool` for keystroke injection, which requires `xdotool` to be installed. If not installed, the fallback behavior is not clearly defined. Consider a graceful degradation path.

---

## 5. Code Quality

### 5.1 Excellent Test Coverage
The codebase has thorough test coverage, particularly in:
- `value.rs` (800+ lines of tests)
- `sendkeys.rs` (300+ lines of tests covering the full parser)
- `settings/mod.rs` (comprehensive integration tests with temp directories)

### 5.2 Clean Backend Abstraction
The trait-based pluggable backend pattern (`InteractionBackend`, `FileBackend`, `SettingsBackend`, `RandomBackend`, `ClockBackend`, `EnvironmentBackend`) is well-designed and consistently applied across all state subsystems. Each has `Native` and `Memory` implementations.

### 5.3 Good Use of `thiserror`
Error types use `thiserror` consistently, and `VBError`/`VBResult` provide a clean VB6-exact error propagation model.

### 5.4 Layout Engine Architecture
The layering of the layout engine (model -> converter -> controls -> renderer -> platforms) is clean. The `Renderer` trait with `Tauri`, `WebSys`, and `Headless` backends enables identical rendering logic across platforms.

### 5.5 `VBVariant` Equality Follows VB6 Semantics
The `PartialEq` implementation (value.rs:456) correctly handles:
- Object identity comparison (not equality)
- Numeric cross-type coercion
- Boolean `-1` == `True`
- Empty/Null/Nothing semantics

---

## 6. Architecture Observations

### 6.1 Workspace Structure
The 13-crate workspace is well-organized with clear separation of concerns:
- `vb6parse` -> `vb6core` -> `vb6semantic` -> `vb6interpret` is the main pipeline
- `vb6runtime` sits at the right layer, providing both standard library and layout

### 6.2 No Circular Dependencies
The crate dependency graph appears acyclic. `vb6runtime` depends on `vb6parse` and `vb6core` but not on `vb6semantic` or `vb6interpret`, which keeps it reusable.

### 6.3 WASM Support Is Well-Integrated
WASM support via `#[cfg(target_arch = "wasm32")]` and the `wasm` feature flag is cleanly separated. The `web-sys` and `wasm-bindgen` dependencies are optional.

---

## 7. Summary

**Strengths:**
- Excellent VB6 semantic accuracy (banker's rounding, error codes, type coercion)
- Clean, consistent backend abstraction pattern
- Thorough test coverage
- Good layout engine architecture with cross-platform rendering

**Priority items to address:**
1. Fix `matches_wildcard` bug — `*.txt` patterns won't match correctly
2. Add path traversal protection in file I/O
3. Add sandbox mode for `Shell`/`SendKeys` in untrusted code contexts
4. Consider adding bounds checking configuration for arrays
5. Centralise mutex poison recovery pattern

**Notable gaps for completeness:**
- Err.Raise / full error handler state
- Collection/Dictionary runtime classes
- User-defined type (UDT) runtime support
- Format$ function verification
