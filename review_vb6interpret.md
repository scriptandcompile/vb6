# Review: vb6interpret

## 1. Architecture & Design

### Concerns

**Monolithic interpreter struct** (interpreter/mod.rs:63-117)

The Interpreter struct has 25+ fields and is also the impl target for execution of every statement kind. It mixes several concerns:
- Global state (globals scope, procedure registry)
- Execution state (frames, output, steps, terminated flag)
- Debug infrastructure (snapshots, pause budget, step marking)
- Host configuration (environment, settings, resource file, clock backend)

A refactor into separate Engine, ExecutionState, Debugger, and Config types would improve clarity.

**run_project borrows self immutably while pushing frames** (interpreter/mod.rs:268-376)

The code extracts startup_call as an owned tuple to avoid holding a borrow across self.call_sub()/self.call_function(). This is a workaround for Rust's borrow checker. Consider a run_with<F: FnOnce(&mut Self)> pattern or an owned StartupCall struct.

**clear() drops and re-allocates** (interpreter/mod.rs:161-181)

clear() saves 10 configuration fields, reassigns *self = Self::new(), then restores them. An explicit reset_state() that clears each field in-place would avoid repeated allocations.

### Suggestions

**Add Interpreter builder/DSL for test configuration**

Provide a builder pattern instead of chaining individual setters:

    let interp = Interpreter::builder()
        .with_environment("KEY", "value")
        .with_resource_file("/path/to/res")
        .with_mock_clock(initial_date, initial_time)
        .build();

## 2. Execution Engine

### Concerns

**No On Error Resume Next support**

There is no implementation of `On Error Resume Next` or `Resume` statement. The ResumeStatement keyword appears in is_statement_kind() but there is no exec handler. Projects relying on error-continue semantics will fail at the wrong line.

**On Error GoTo is missing**

The OnErrorStatement keyword appears in is_statement_kind() but has no handler in the exec dispatch. Error handling only works for errors that propagate to the top level. VB6 projects that use structured error handling will not execute correctly.

**GoTo and GoSub are stubs**

GoTo / GoSub / Return / End are listed in is_statement_kind() but have no exec handler. Any VB6 code using GoTo will fail.

**Select Case range comparison uses f64 lossy conversion** (exec/control_flow.rs:498-504)

Currency and Date values lose precision when converted to f64. A Select Case with Currency bounds could produce incorrect results for values outside f64's exact integer range (beyond 2^53).

**For loop with floating-point step doesn't handle edge cases** (exec/control_flow.rs:312-378)

The accumulated counter may drift due to repeated f64 addition, causing loops to execute one extra or one fewer iteration than expected.

**No With statement support**

The With statement is not in is_statement_kind(). Code like:

    With obj
        .Property1 = 1
        .Method
    End With

will fail.

**No Property Let/Set/Get support in classes**

The interpreter has no concept of property procedures. Class modules with Property Get, Property Let, or Property Set will execute them as regular subs/functions, and property reads/writes will bypass the property logic.

### Suggestions

- Implement On Error GoTo with a proper error handler state machine
- Add GoTo / GoSub with line-number resolution using the line tracking already in program.rs
- Use VB6-native comparison (Currency) for Select Case ranges instead of f64
- Guard For loop counter with exact arithmetic for integer steps (use i64 instead of f64)

## 3. Expression Evaluation

### Concerns

**MemberAccessExpression assignment is unimplemented** (exec/assignment.rs:70)

Property assignments like Form1.Label1.Caption = "Hello" will fail with an "unsupported" error. This is a significant gap for form-based VB6 programs.

**No Me keyword support**

The Me keyword is a fundamental VB6 construct for accessing the current class/form instance. Without it, no class or form code using Me can execute.

## 4. Built-in Functions

### Concerns

**Error 28 used for step limit overflow** (interpreter/mod.rs:579-582)

Error 28 in VB6 means "Out of memory", not "too many statements". This could confuse users. A custom error number would be more accurate.

**Declarative dispatch loses type-specific behavior**

The registry-based dispatch system may not capture VB6's type-specific behavior for functions like Mid$ (which returns String rather than Variant) and Str$.

### Suggestions

- Add per-category builtin tests matching VB6 edge cases
- Distinguish String* functions (Mid$, Left$, Right$, Trim$, LTrim$, RTrim$) in the dispatch so the return value optimization is preserved

## 5. File I/O

### Concerns

**File I/O is minimal** (exec/file_io.rs)

Only Open and Close statements are implemented. Print #, Input #, Line Input #, Write #, Get, Put, Loc, LOF, Seek, EOF are missing. This severely limits execution of real VB6 programs.

**File handle management is a stub**

eval_filenumber returns a hardcoded 1 for all file numbers. Real file I/O needs a proper file handle table.

### Suggestions

- Prioritize Print # and Input # (most commonly used file I/O statements)
- Implement a file handle table mapping numbers to open files

## 6. Multi-Platform Support

### Concerns

**Tauri feature is default** (Cargo.toml:38)

Building without Tauri requires --no-default-features. This makes the Tauri dependency a hard requirement for most use cases. Consider removing Tauri from defaults.

**WASM build includes web-sys unconditionally for wasm32 target** (Cargo.toml:34-36)

The web-sys dependency is always included for wasm32 targets even when the wasm feature is not enabled. This bloats WASM build size.

**Tauri IPC engine has no panic recovery**

The engine spawns a thread to run the interpreter with a channel-based response system. If the interpreter panics, the channel drops silently without notification to the Tauri frontend.

### Suggestions

- Move tauri out of default features (default = [])
- Add panic handling to Tauri engine channel (wrap in catch_unwind)
- Consider gating web-sys behind a feature flag for wasm32

## 7. Security

### Concerns

**Shell function executes arbitrary commands**

The Shell function is a direct wrapper around process execution. This is necessary for VB6 compatibility but worth noting if the project intends to run untrusted VB6 code.

**Open statement can access any file path**

The Open statement accepts arbitrary file paths with no sandboxing. In a browser/WASM context, this could be a concern if user-supplied .bas files are executed.

**No Declare / DLL call sandboxing**

The Declare statement (for calling Windows API functions) is parsed but not executed. If implemented without restrictions, it could lead to arbitrary code execution.

### Suggestions

- Add a configuration flag for untrusted code execution (restrict Shell, Open, Declare)
- Add a --sandbox CLI flag for the Tauri and WASM playgrounds

## 8. Error Reporting

### Strengths

- BuiltinCallInfo with byte ranges enables parameter-specific error highlighting
- render_error_report produces nicely formatted ariadne reports
- RunError carries all contextual information (line number, procedure name, builtin parameter info)
- Builder pattern (at_line, in_procedure, with_builtin_call) makes error enrichment easy

### Concerns

- Error 28 used for step limit overflow (should be a custom error)
- RunError::debug_pause() uses error number 0 (not a valid VB6 error, could leak to users)

## 9. Code Quality

### Strengths

- Consistent naming conventions (VBVariant, VBString, CallExpression, ParameterList)
- Good use of CstNode API -- operates directly on CST rather than building an intermediate AST
- Well-documented public API with doc tests in lib.rs
- Feature flags are well-organized

### Concerns

- #[allow(unused_variables)] on run_form_project (main.rs:273) -- suggests commented-out code
- let _ = executed in exec_if (exec/control_flow.rs:128) -- dead assignment to silence warning
- Some files are very large (39KB+), indicating single-responsibility principle violations

### Suggestions

- Remove all #[allow(...)] attributes by actually fixing the warnings
- Split large files into smaller, focused modules
- Add integration tests for real VB6 projects from test-data/projects/

## 10. Testing

### Concerns

- No tests for multi-module projects -- the test suite focuses on single .bas files
- No tests for form projects -- the form rendering pipeline has no automated tests
- cargo test --workspace is slow (includes golden file comparisons and output diffing)

### Suggestions

- Add golden tests for multi-module projects with procedures across modules, classes, and forms
- Add property access tests (Property Get/Set, With blocks, member access assignments)
- Consider separating test harness into cargo nextest + cargo test --benches

## 11. Performance

### Concerns

- Tree-walking interpreter is inherently slow for compute-intensive VB6 programs
- Scope::get does name.to_lowercase() + HashMap::get on every lookup -- bottleneck in tight loops
- HashMap for procedures requires hashing on every lookup

### Suggestions

- Add a benchmark for run_source with representative VB6 code
- Consider StringCache or phf for variable and procedure lookup
- For integer For loops, use i64 arithmetic instead of f64

## 12. Missing VB6 Features (Priority Order)

### High Priority
1. On Error GoTo / Resume -- structured error handling
2. GoTo / GoSub -- goto-based control flow
3. Print # / Input # / file I/O functions -- essential for data handling
4. With statement -- common in form/object code
5. MemberAccessExpression assignment -- obj.prop = value
6. Declare statement -- Windows API calls
7. End statement -- program termination

### Medium Priority
8. Property Get / Property Let / Property Set -- class property procedures
9. Me keyword -- current instance reference
10. Form_Terminate / Class_Terminate / Class_Initialize -- lifecycle events
11. LoadRes* functions -- resource file access
12. App object -- application information
13. Clipboard operations -- clipboard access
14. DoEvents -- yield to UI message loop
15. Timer function -- elapsed time

### Lower Priority
16. Static variables in procedures
17. Enum type definitions
18. Type (user-defined type) definitions
19. Option Private Module
20. Attribute statement processing

## Summary

vb6interpret is a well-architected and ambitious interpreter project. The CST-based execution model is elegant, the error reporting is excellent, and the multi-platform support (CLI, Tauri, WASM) is impressive.

The biggest gaps are missing VB6 language features (On Error GoTo, GoTo, file I/O) that will prevent many real VB6 programs from executing correctly.

The code quality is high overall but has some technical debt in the form of #[allow] attributes and dead code. Performance will be a challenge for compute-heavy programs, but the interpreter architecture leaves room for a future bytecode compilation optimization.
