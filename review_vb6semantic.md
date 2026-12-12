# Review: vb6semantic

## 1. Architecture & Design

### 1.1 Scope Resolution Fallback Order
The `ScopeManager::lookup()` implementation (`scope.rs:257-298`) walks the lexical chain first, then falls back to a linear scan of all `module_scopes` and `reference_scopes`. This is a deliberate design choice matching VB6's cross-module visibility rules, but the linear scan (`O(n_modules)`) will become slow for large projects with many modules. Consider caching or indexing public symbols across modules for O(1) lookup when the lexical chain misses.

### 1.2 `SymbolTable` vs `ScopeManager` Redundancy
`symbols.rs` defines a `SymbolTable` struct that manages `HashMap<usize, HashMap<String, Symbol>>`, while `scope.rs` defines `ScopeManager` with nearly identical functionality (scope creation, symbol storage, lookup). The `SymbolTable` is not used by the rest of the codebase — `ScopeManager` is the actual data structure driving analysis. Either remove `SymbolTable` to reduce confusion, or clarify its intended role.

### 1.3 `TypeChecker` is Nearly Empty
`types.rs:12-14` has a `TODO` comment and the struct contains no state. The two methods (`check_assignment` and `check_operation`) delegate almost entirely to `TypeInfo::can_assign_to` and manual pattern matching. The type checker is effectively a thin wrapper with no incremental analysis capability. Consider either removing the struct and making the methods free functions, or fleshing it out with proper conversion rules, implicit cast tracking, and assignment-site validation.

### 1.4 `NameResolver` is a Thin Wrapper
`resolution.rs` wraps `ScopeManager` but provides no additional logic beyond `lookup()` + error wrapping. The `resolve_qualified_name()` method is explicitly marked as a TODO stub (`resolution.rs:73`). Consider either removing this layer or fleshing it out with proper qualified name resolution, member access checks, and interface method resolution.

---

## 2. Concerns

### 2.1 `Box::leak()` on Parse Failures (`analyzer.rs:344`)
In `analyze_module_reference()` and similar methods, parse failures are converted to `ErrorDetails` with `Box::leak(failure.source_content.to_string().into_boxed_str())`. This permanently leaks memory for every file that fails to parse — the leaked bytes are never freed for the lifetime of the process. For a long-running server or a project with many parsing errors, this is a memory leak. Fix: use a `Vec<Box<str>>` or `Arc<str>` instead of `Box::leak`.

### 2.2 `ScopeManager` is Cloneable
`ScopeManager` derives `Clone` (`scope.rs:95`). Cloning a scope manager that has analyzed an entire project means duplicating all scopes and symbols. For large projects this is an expensive operation. It's used in `analyze_project()` to return the scope manager inside `AnalysisResult`, which is also `Clone`. Consider whether cloning is needed, or if `Arc<Mutex<ScopeManager>>` or taking ownership makes more sense.

### 2.3 `SemanticError` is Cloneable but Contains Owned Strings
`SemanticError` derives `Clone` (`error.rs:43`) and contains `String`, `Vec<ErrorDetails>`, and other owned types. Cloning errors is fine from a correctness standpoint, but combined with `ScopeManager` being clonable, there's a risk of accidentally duplicating large amounts of data.

### 2.4 `SemanticAnalyzer` State Mutability
`SemanticAnalyzer` is a mutable accumulator: it holds `errors`, `warnings`, `current_file`, `defer_resolution`, `procedure_scopes`, and `pending_resolution` all as interior mutable state. The same instance is never reused across analyses (there's no `reset()` method), so callers must create a new instance per analysis. This is fine for correctness but makes the API feel like it should own the result rather than returning a clone of internal state.

### 2.5 Double Walk of CST
`collect_usages_in()` walks all descendants of a CST node, then later `resolve_file()` walks statements a second time to resolve identifier usages. This is necessary for the deferred-resolution pattern but doubles the CST traversal cost. For large files this is a performance concern.

---

## 3. Bug Risks & Correctness

### 3.1 Property Accessors Are Silently Deduplicated (`analyzer.rs:1054-1082`)
When Property Get/Let/Set share a name, the analyzer merges them into a single symbol by updating an "accessors" attribute. However, if a Property Get appears *after* a Property Let/Set (unusual but valid VB6), the existing symbol's kind is not updated back to `PropertyGet` — the code only updates `kind` when `kind == PropertyGet`. See `analyzer.rs:1077-1079`: `existing.kind = SymbolKind::PropertyGet` is only set in the PropertyGet branch, so if the first declaration is Property Let, the merged symbol will have `kind == PropertyLet` even though a PropertyGet exists.

### 3.2 `is_control_array_element` is Scope-Local Only (`analyzer.rs:546-550`)
The check `lookup_in_scope(current_scope)` only looks at the current scope. If controls are registered from a different scope (e.g., through some future nested control registration), this check would fail to detect control arrays. Currently safe but fragile.

### 3.3 `Visibility::Friend` is Unimplemented (`scope.rs:310-313`)
Friend visibility is treated as always accessible (`true`). In VB6, Friend means accessible within the same project but not from external references. Since the analysis does not currently distinguish project vs. external-reference scopes, this is a known limitation (`TODO` is present), but it means code like `Private Friend Sub Foo()` would be incorrectly resolved from outside the project.

### 3.4 GoTo Labels Not Registered
`SymbolKind::Label` exists in the enum (`symbols.rs:113`) but the analyzer has no code to register labels from `GoToStatement` or label tokens (`Identifier :`). This means labels are never resolvable, making "find references" for GoTo targets impossible.

### 3.5 `DefType` Statements Don't Affect Type Resolution
`DefInt`, `DefStr`, etc. are processed and stored in the module symbol's `deftype` attribute (`analyzer.rs:1219-1244`), but the analyzer never actually uses this information to infer types for undeclared identifiers. The implicit type rules that `DefType` declares in VB6 are silently ignored.

---

## 4. Feature Suggestions

### 4.1 Definite Assignment Tracking
Track whether variables are definitely assigned before use. VB6 allows reading uninitialized variables (returning 0 / empty string / Nothing), but flagging potentially unassigned variables is valuable for static analysis.

### 4.2 Unused Variable Detection
The symbol table has all declarations — a pass to identify declared-but-unused variables would be a valuable warning for IDE integration.

### 4.3 Control Flow Analysis for GoTo
Build a simple control flow graph to validate GoTo targets, detect unreachable code, and find dead branches.

### 4.4 Type Inference for Variant Variables
When a Variant is assigned a concrete value, track the inferred type for better diagnostics. E.g., `Dim x` → `x = 5` could infer x as holding an Integer.

### 4.5 Cross-Project Dependency Graph
For multi-project workspaces, build a dependency graph showing which projects depend on which, and detect circular references.

### 4.6 IDE-Specific Features
- **Rename refactoring**: Given a symbol, produce all locations that need updating
- **Signature help**: Given a call site, find the matching parameter list
- **Error squiggle source ranges**: Provide column-span information for LSP integration

---

## 5. Code Quality

### 5.1 Long Methods
`analyzer.rs` is 2737 lines. The file has no clear submodule structure. Key methods like `process_procedure()` and `parse_parameter_list()` are each 80-100 lines. Consider splitting into submodules (e.g., `analyzer/declarations.rs`, `analyzer/references.rs`).

### 5.2 Duplicated Parse Logic
The pattern of parsing type tokens, array bounds, and default values is repeated in:
- `parse_single_declarator()` (`analyzer.rs:1503-1575`)
- `parse_parameter_list()` (`analyzer.rs:1581-1718`)
- `register_type_member_line()` / enum member registration

Extract these into shared helper functions.

### 5.3 String-Based Type Names in Manifest
`type_kind_from_name()` (`references.rs:591-607`) uses a match on `to_ascii_lowercase()` strings to map to `VBType`. Unknown types default to `VBType::Class(name)`, which means misspelled type names silently become class types. Consider returning a warning or error for unrecognized types.

### 5.4 No Cargo Workspace Lint Warnings
Check for dead code and clippy warnings:
- `SymbolTable` in `symbols.rs` is never used
- `NameResolver` is exported but not consumed by external crate
- `reference_resolvers_mut()` is public but may expose internal state unintentionally

### 5.5 Inconsistent Naming
- `SymbolKind::SubProcedure` uses PascalCase for a compound name (consistent with Rust conventions but inconsistent with the snake_case manifest format)
- `ReferenceKind` vs `SymbolKind` — the distinction between these is subtle and could be clarified in docs

---

## 6. Security

### 6.1 Path Resolution for Project Files (`analyzer.rs:157-170`)
`resolve_source_path()` normalizes Windows backslashes on non-Windows platforms but does not prevent path traversal (`../../etc/passwd`). If a `.vbp` file from an untrusted source is analyzed, the resolved path could escape the intended directory. Add path canonicalization and verify the resolved path is within the expected base directory.

### 6.2 Memory from `Box::leak()` (Revisited)
As noted in §2.1, `Box::leak()` on untrusted input (e.g., analyzing malicious `.vbp` files) means an attacker can cause unbounded memory growth by supplying many small parse errors.

### 6.3 No Size Limits
There are no limits on:
- Maximum number of modules in a `.vbp`
- Maximum file size for source files
- Maximum symbol name length
- Maximum recursion depth for nested controls (Forms inside Frames inside PictureBoxes)

Consider adding reasonable limits to prevent denial-of-service from pathological inputs.

---

## 7. Testing

### 7.1 Good Coverage Areas
- Location accuracy tests are thorough (`tests/location.rs` tests 5 different file types with varying headers)
- Cross-module resolution is tested (`tests/references.rs`)
- Visibility rules are tested (`scope.rs` has 6 tests covering private scoping, module order, reference ordering)
- Query index correctness is tested with position-based lookups

### 7.2 Missing Test Coverage
- Property Get/Let/Set merge edge cases (e.g., Get after Let)
- `Declare` statement analysis (external API declarations)
- `Option Explicit` enforcement / implicit variable warnings
- Error paths: malformed `.vbp` files, duplicate symbol detection across modules
- `DefType` statement handling
- Control arrays with nested controls in Frames/PictureBoxes
- Form header line offset edge cases (version + attributes + module header)

### 7.3 No Performance Tests
No benchmarks exist. Given the double-CST-walk pattern and linear module scope lookups, adding benchmarks early would help catch regressions.

---

## 8. API Design

### 8.1 `unpack()` Convention
The API heavily uses `(result, failures).unpack()` pattern from `vb6parse`. This is a reasonable convention but should be documented in the README and may benefit from a helper in the re-exports.

### 8.2 Builder vs Constructor Pattern
`SemanticAnalyzer` has `set_base_dir()` and `with_base_dir()` (fluent builder style), but `register_reference_resolver()` returns `()`. For consistency, consider making all configuration methods return `&mut Self` for method chaining.

### 8.3 `AnalysisResult` Contains Cloned Internal State
Returning `AnalysisResult` with a fully-cloned `ScopeManager` and `QueryIndex` means callers get a complete copy of the analysis state. If the analyzer is reused after `analyze_project()`, the original internal state remains. This is safe but unintuitive — consider having `analyze_project()` consume `self` and return an `AnalysisResult` that owns the state, with a separate `analyze_file()` method for incremental analysis.

---

## 9. Documentation

### 9.1 README Incomplete
The README lists "Full VB6 project analysis" as in-progress, but `analyze_project()` is fully implemented and tested. The "In Progress" and "Planned" sections should be updated to reflect the actual state.

### 9.2 No Public API Docs
Most public functions lack `///` doc comments (e.g., `ScopeManager::lookup()`, `QueryIndex::record()`, `TypeChecker::new()`). The crate uses `#![warn(missing_docs)]` but many items don't meet the threshold.

---

## Summary of Priority Issues

| Priority | Issue | Section |
|----------|-------|---------|
| **High** | `Box::leak()` memory leak on parse failures | 2.1 |
| **High** | Path traversal vulnerability in `resolve_source_path()` | 6.1 |
| **Medium** | `SymbolTable` is dead code | 1.2 |
| **Medium** | Property accessor merge may produce wrong kind | 3.1 |
| **Medium** | Path traversal / no size limits for untrusted input | 6.3 |
| **Low** | Incomplete README status section | 9.1 |
| **Low** | `TypeChecker` is nearly empty | 1.3 |
| **Low** | GoTo labels never registered | 3.4 |
