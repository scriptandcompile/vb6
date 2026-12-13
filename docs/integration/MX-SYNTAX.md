# VB6R — MX-SYNTAX

**Status:** `DESIGN-APPROVED / IMPLEMENTATION IN PROGRESS`
**Type:** design specification for future language extensions
**Document version:** 0.1 — 13 October 2026
**Scope:** VB6R syntax, frontend, semantic analysis, IR, runtime and VM integration
**Out of scope:** new Microsoft opcodes and redefinition of milestones M1–M6

> **Owner decision:** the sixteen extensions are approved as *design directions*, not as already frozen grammar or semantics. Some slices are in implementation; the states are reported in the matrices. Examples marked **PROPOSAL** do not attest to implemented functionality.

## 1. Goal and non-negotiable constraints

VB6R must preserve the behavior of the original Visual Basic 6 programs and offer, in explicit mode, modern extensions that preserve the readability and style of the language. The intent is not to transform VB6R into VB.NET.

1. **Historical compatibility.** In legacy mode, valid VB6 code keeps the original parsing and semantics: implicit `Variant`, `On Error`, `GoSub/Return`, `And`/`Or`, `Null`, `Empty`, `Nothing`, `ByRef`, numeric rules and strings.
2. **Explicit opt-in.** Proposed syntax for enabling: `Option VB6RExtensions On` at module/project level. Name, position and default are to be ratified in the parser design. Without it, the new grammar productions must not reinterpret existing VB6 code.
3. **Distinct layers.** Extensions lower to **versioned VB6R internal IR/bytecode** and runtime primitives. The six Microsoft P-Code tables and their opcodes **are not modified**.
4. **Cross-platform compatibility.** Avoid the grammar imposing Windows, COM or a GUI toolkit. External APIs and platform services are separate adapters.
5. **Diagnostics.** Not-yet-supported features must give an explicit compile error; never be interpreted as other valid code or lowered to `Nop`.
6. **MX async model already fixed.** `VBTask.Then` and `.Catch` register callbacks; upon their invocation the VM creates **a new procedure frame**. **No `Async/Await`, `AwaitTask`, suspended frames or implicit continuation scheduler**.

## 2. Agreed inventory — 16 extensions

| ID | Feature | Proposed priority | Predominant responsibility | Status |
|---|---|---|---|---|
| MX-S01 | `Return <expr>` in `Function` | P0 | Parser → semantics → IR | PARTIAL |
| MX-S02 | `Continue For`, `Continue Do` | P0 | Control-flow lowering | PARTIAL |
| MX-S03 | `AndAlso`, `OrElse` | P0 | Short-circuit and flow control | PARTIAL |
| MX-S04 | Explicit inference: `As Auto` | P1 | Local type inference | PARTIAL |
| MX-S05 | String interpolation `$"..."` | P1 | Parser and VB6 string conversion | PARTIAL |
| MX-S06 | `Try` / `Catch` / `Finally` | P1 | Synchronous error handling and cleanup | BLOCKED |
| MX-S07 | `Using` | P1 | Resource-release protocol | BLOCKED |
| MX-S08 | `Option Strict On` | P1 | Diagnostics and implicit conversions | PARTIAL |
| MX-S09 | Optional access `?.` | P1 | Nullability and member access | PARTIAL |
| MX-S10 | Coalescing `??` | P1 | Nullability and lazy fallback | PARTIAL |
| MX-S11 | Spread `...` | P1/P2 | Parameters, array and call lowering | PARTIAL |
| MX-S12 | Array/collection literals `[ ... ]` | P1/P2 | Syntax, types, runtime allocation | PARTIAL |
| MX-S13 | Destructuring | P2 | Binding and multiple assignment | BLOCKED |
| MX-S14 | Lambdas and closures | P1, after procedure types | Function types, capture, lifetime | BLOCKED |
| MX-S15 | Generics `List(Of Long)` | P2 | Type system and specialization | BLOCKED |
| MX-S16 | Pattern matching `Match` | P2 | Pattern typing and control-flow lowering | BLOCKED |

The priorities indicate a *suggested engineering order*, not already-planned milestones nor an obligation to release all features at once.

## 3. Proposed syntax and expected outcomes

All examples in this chapter are **PROPOSALS OF FUTURE SYNTAX**, not code already accepted by the current compiler.

### MX-S01 — `Return <expr>`

```vb
Option VB6RExtensions On
Public Function Somma(ByVal a As Long, ByVal b As Long) As Long
    Return a + b
End Function
```

- Evaluates the expression exactly once, applies the valid return conversions and terminates the `Function`.
- Must honor `Finally`/cleanup where present.
- **VB6 conflict:** `Return` without an expression belongs to `GoSub/Return`. In legacy mode it stays unchanged. In extended mode, `Return <expr>` is the new production; the meaning of bare `Return` **is not automatically changed**. The grammar and diagnostics must explicitly manage the ambiguity.
- In `Sub`, keep supporting `Exit Sub`; a possible value-less `Return` as an exit from `Sub` is **undecided**.

### MX-S02 — `Continue For` / `Continue Do`

```vb
For i = 1 To 10
    If i Mod 2 = 0 Then Continue For
    Print i
Next
```

- Transfers control to the increment/condition point of the active loop.
- `Continue Do` jumps to the condition check prescribed by the specified `Do/Loop` form.
- Must not skip `Finally`/mandatory cleanup and must not change the meaning of `Exit For`/`Exit Do`.

### MX-S03 — `AndAlso` / `OrElse`

```vb
If obj Is Not Nothing AndAlso obj.IsReady Then
    Print "Pronto"
End If
```

- The second operand is evaluated **only if necessary**.
- VB6 `And` and `Or` remain **unchanged**, including bitwise uses and `Null`/`Variant` behaviors.
- Conversion to Boolean and handling of `Null` in the new operator require an explicit rule before implementation.

### MX-S04 — `As Auto`

```vb
Dim totale As Auto = 100
Dim messaggio As Auto = "Ciao"
```

- The compiler deduces the static type from the initializer; inference does not replace VB6 conversions.
- `Dim x` **continues to mean `Variant`** in VB6-compatible code.
- Requirement: mandatory initializer, deterministic rules for numeric/`Nothing` literals and diagnostics on ambiguous types.

### MX-S05 — String interpolation

```vb
Dim messaggio As String
messaggio = $"Ciao {nome}, totale: {totale}!"
```

- Interpolated expressions are evaluated once, in the order prescribed by the language.
- Conversion to string, escaping of `{`/`}` and quotes, locale/culture, `Null`, `Empty`, `Date` and `Currency` must have an explicit VB6R contract.
- Prefer lowering toward string concatenation/runtime over new Microsoft instructions.

### MX-S06 — `Try` / `Catch` / `Finally`

```vb
Try
    CaricaDati
Catch ex As VBError
    LogError ex.Description
Finally
    RilasciaRisorse
End Try
```

- Handles **synchronous errors**, including those from VM procedures; it is not `VBTask.Catch`.
- Requires error hierarchy/type, propagation, unwinding, `Finally` on `Return`/`Exit`/errors and integration with `Err` and `On Error`.
- The precedence between `Try` and `On Error` in the same frame is an **open issue**, to be specified before release.

### MX-S07 — `Using`

```vb
Using file = OpenTextFile("report.txt")
    file.WriteLine "Pronto"
End Using
```

- Guarantees resource release on scope exit, even on error.
- Define an explicit protocol (`Dispose`, `Close` or a dedicated VB6R interface); do not assume that any COM object exposes an equivalent method.
- The release must not blindly overwrite the primary error of the scope.

### MX-S08 — `Option Strict On`

```vb
Option VB6RExtensions On
Option Strict On
Dim totale As Long
totale = "123"    ' Compile error: implicit conversion not allowed
```

- Enforces stricter checks on narrowing, late binding and unsafe conversions in extended mode.
- **Does not retroactively change the semantics of a legacy VB6 project** nor silently disable historic operations.
- A matrix of allowed/forbidden conversions is needed, including `Variant`/`Null` and `ByRef`.

### MX-S09 — Optional access `?.`

```vb
citta = cliente?.Indirizzo?.Citta
```

- If the receiver is absent, it must not evaluate the next access.
- **To define:** which states trigger optional propagation (`Nothing`, `Null`, possibly `Empty`) and which type/value represents absence. They are not synonyms in VB6.
- Never blanket-hide COM errors or illegitimate accesses behind a default value.

### MX-S10 — Coalescing `??`

```vb
citta = cliente?.Indirizzo?.Citta ?? "Non disponibile"
```

- The second operand is evaluated only when the first is `Nothing`.
- `Null`, `Empty`, `0` and `""` do not trigger the fallback and are not synonyms of `Nothing`.
- Precedence and associativity are defined by the parser; the static type follows
  the rule reported below.
- Current implementation: the semantics define absence as `Nothing` only.
  HIR statically evaluates both operands but keeps a distinct lazy node.
  The resulting type is the fallback for `Nothing`, stays `Null`/`Empty` for those
  sentinels, stays `Variant` for a `Variant` left operand, and for objects it
  chooses a common widening-compatible type (otherwise `Variant`). The other
  static types keep the left type because they cannot be `Nothing`.
  HIR runtime evaluation is not yet wired to the interpreter.

### MX-S11 — Spread `...`

```vb
numeri = [10, 20, 30]
risultato = Somma(...numeri)
```

- Argument expansion in a call; for a fixed-arity function the compiler must prove or check that number and types match.
- For dynamic arity, define the interaction with `ParamArray`, evaluation order, temporaries, conversions, `ByRef`, aliasing and ownership.
- Possible future uses in literals/collections are **not automatically included** in the first implementation.

### MX-S12 — Array/collection literals

```vb
numeri = [10, 20, 30]
```

- Define element-type inference, mutability, bounds, `Option Base`, empty literal and the choice between VB6 array and VB6R collection.
- **Lexical conflict:** VB6 already uses `[Identifier with spaces]` for delimited names. The new grammar must be unambiguous in extended mode and must not reinterpret legacy sources.

### MX-S13 — Destructuring

```vb
Dim (x, y) = GetPoint()
```

- Introduce product contracts (tuple/record/UDT) and type compatibility.
- Source evaluated once; establish atomicity or the behavior of partial assignments, including `ByRef` cases.

### MX-S14 — Lambdas and closures

```vb
Dim doppi As Auto = numeri.Map(Function(x) x * 2)
Button1.OnClick(Function()
    Label1.Caption = "Premuto!"
End Function)
```

- Define procedure/delegate types, captures by value or reference, lifetime, recursion, reentrancy and GUI control access.
- The VM invokes the body of a lambda through a new procedure call, not through suspended frames.
- UI callbacks must honor the GUI thread; avoid dangling references to captured locals.
- `.Map`/`.OnClick` API examples are **illustrative**, not a commitment to implicitly add them to the runtime.

### MX-S15 — Generics

```vb
Dim valori As List(Of Long)
```

- Define type parameters, constraints, specialization/erasure, compatibility with VB6 classes, `Variant` and COM.
- Standard collections are a separate library; the syntactic construct does not imply that `List` is already implemented.

### MX-S16 — Pattern matching

```vb
Match valore
    Case 0
        Print "Zero"
    Case 1 To 9
        Print "Singola cifra"
    Case Else
        Print "Altro"
End Match
```

- Definitively choose syntax and production names, without colliding with VB6 `Select Case`.
- Define exhaustiveness checking, pattern order, bindings, guards and handling of `Variant`, `Null` and strings.

## 4. MX already decided: `VBTask.Then` and `.Catch`

```vb
Option VB6RExtensions On

task.Then AddressOf OnCompleted
task.Catch AddressOf OnFailed
```

**Already fixed decisions:**

- `Then` and `Catch` are **methods of the runtime `VBTask`**, not mandatory keywords nor new Microsoft opcodes.
- The registration of the callback is distinct from its execution.
- On completion/failure a **new VM procedure is invoked, with a new frame**.
- No `Async`, `Await`, `AwaitTask`, suspended stack frames or resumption scheduler.
- Lambdas, if implemented, may be accepted as callbacks through the normal function/closure value model.

**To specify in the MX milestone:** delivery policy on the GUI thread, reentrancy, callback order, error thrown by a callback, cancellation, task duration and ownership of captured values. Do not infer these aspects from the example.

## 5. Compilation architecture

```text
VB6R source with extensions (opt-in)
          |
      Lexer / Parser
          |
       Extended AST
          |
  Binding / Type Checking / Flow Analysis
          |
  Lowering to typed and versioned VB6R IR
          |
      VM + runtime M3/MX
          |
   Execution / M6 apps / packaging
```

Independent and unchanged path:

```text
Original Microsoft VB6 EXE
  -> M2 loader -> Microsoft P-Code decoder -> VM handler -> VB6R runtime
```

The compiler can lower a new feature to existing IR primitives/instructions. **New VB6R internal opcodes** are allowed only when motivated, versioned and tested; they must **not** occupy or redefine slots of the Microsoft tables. A future backend toward Microsoft P-Code may use only existing Microsoft opcode combinations plus compatible runtime calls, within technically possible limits.

## 6. Compatibility and design policy

- **Unchanged legacy:** `Dim x` keeps the `Variant` type; `And`/`Or` do not become short-circuit; `GoSub/Return` is not reinterpreted; `On Error` continues to exist.
- **Distinct VB6 values:** `Empty`, `Null`, `Nothing`, `Missing` (where applicable), empty string and zero require separate semantics and tests.
- **Typing:** VB6 `Integer` (16 bit), `Long` (32 bit), `Currency`, `Date`, VB6 `Boolean` (`True=-1`), BSTR, `Variant` and `ByRef` follow the M3 contract until an approved MX specification explicitly extends it.
- **Evaluation rules:** side effects, exceptions, evaluation order and cleanup must be declared and tested.
- **Interoperable project:** do not impose new permanent dependencies on upstream repositories. Any adopted open-source code must be integrated into the VB6R sources respecting the current licenses/NOTICE and architectural decisions.
- **Feature gating:** use parsing/compilation tests with extensions both enabled and disabled; the errors must mention the required feature and the corresponding option.

## 7. Future development sequence, not authorized now

| Future phase | Candidates | Entry gate |
|---|---|---|
| MX-P0 — Low-risk language ergonomics | S01 Return, S02 Continue, S03 AndAlso/OrElse | Stable VB6R parser/AST/IR and control flow |
| MX-P1 — Types and strings | S04 As Auto, S05 interpolation, S08 Option Strict | Verified M3 binding, type checking and conversions |
| MX-P2 — Safety/errors/resources | S06 Try/Catch/Finally, S07 Using, S09 ?., S10 ?? | Defined unwinding, Err, nullability, ownership and cleanup |
| MX-P3 — Collections and calls | S11 spread, S12 literals, S13 destructuring | Adequate array/ParamArray/ByRef and tuple/UDT |
| MX-P4 — Evolved functions and types | S14 lambda/closure, S15 generics, S16 pattern matching | Call ABI, capture/lifetime, procedure types, generalized semantic analyzer |
| MX-Task — Runtime callbacks | `VBTask.Then` / `.Catch` | New VM frames, callbacks and lifetime defined; no Await |

The order is adaptable based on technical dependencies, keeping all extensions within the agreed design scope.

## 8. Future acceptance of MX features

For each feature, before declaring it `IMPLEMENTED`, require:

1. Grammar specification without ambiguity with legacy VB6.
2. AST node and diagnostics, including negative cases.
3. Semantic contract and type checking, with any open decisions resolved.
4. Automatic lowering to versioned VB6R IR, **without hand-written IR replacing the pipeline**.
5. Real execution in VM/runtime, or an explicit compile-time error when the feature is not supported.
6. Test with extended mode active and regression test with legacy mode.
7. Test on single evaluation, order of effects, errors and cleanup where applicable.
8. Compiled, executed and documented end-to-end example.
9. No false declaration of Microsoft P-Code support or differential compatibility.

The MX milestone cannot be declared concluded on the basis of parsing the new syntax alone.

## 9. Fixed decisions and open issues

### Fixed by the owner

- All sixteen extensions in section 2 are approved **as future goals**.
- Legacy VB6 compatibility is a primary constraint.
- `VBTask.Then/Catch` employ new VM invocations; no Async/Await or suspended frames.
- MX extensions do not alter the Microsoft opcodes.
- **Do not start the MX implementation based on this document.**

### To define when MX is started

- Definitive syntax and scope of `Option VB6RExtensions On` (module/project/file) and interaction with `Option Explicit` / `Option Strict`.
- Grammar resolution of `Return`, array literals `[ ... ]` and delimited VB6 identifiers.
- Precise semantics of `?.`, `??`, `AndAlso`, `OrElse` in the presence of `Null`, `Nothing`, `Empty` and `Variant`.
- `Using`/`Finally` protocol and guarantees, including errors during cleanup.
- Treatment of `Try/Catch` alongside `On Error` and `Err`.
- Types for array literals, destructuring, lambda/closure, generics and pattern matching.
- `VBTask` callback model with GUI and threads; reentrancy and lifetime.
- Actual priorities, target compatibility and the IR version that will introduce each feature.

## 10. Preservation and reopening of the specification

**Recommended location:** `docs/MX-SYNTAX.md` (or in the `docs` section already dedicated to MX).
**Current action:** preserve the document for future design, **without changing code, M5/M6 gates, opcode catalog or ongoing milestone**.
**Action on reopening:** ratify the open issues, define the acceptance fixtures and explicitly authorize the staged implementation.

## 11. Porting decisions adopted in the fork

These decisions resolve the open issues needed to implement and
test the extensions in the fork. They do not change legacy behavior and do
not imply support until the following matrix shows all necessary levels as
`IMPLEMENTED`.

- `Option VB6RExtensions On` is a module-level option, allowed in the
  prologue together with the other `Option`, before the first declaration or
  executable statement. It is disabled by default. The new words that
  can be VB6 identifiers remain contextual tokens; the parser does
  not promote them to keywords in a legacy module.
- `Return <expr>` is valid only in a `Function`; `Return` without an expression
  always keeps the legacy GoSub meaning. In a `Sub`, a Return expression is a
  semantic error. Return value and conversion are evaluated exactly
  once; incompatible conversions and overflow propagate the VB6 error
  instead of returning the unconverted value.
- `Continue For` and `Continue Do` apply to the nearest loop of the
  indicated type. They cross nested loops of other types and cannot
  be intercepted by a non-corresponding loop.
- `AndAlso` has the precedence and associativity of `And`; `OrElse` those of `Or`.
  Both evaluate left to right and short-circuit. The operands
  evaluated use the existing VB6 Boolean conversion: `Null` keeps
  error 94 and `Empty` keeps the semantics of `CBool`; `And`/`Or` do
  not change.
- `?.` propagates only `Nothing` and produces `Nothing` without evaluating the
  right member. `Null` is not treated as `Nothing` and keeps error 94;
  `Empty` and non-object values keep the type/runtime error.
  `??` evaluates the right side only for `Nothing`; `Null`, `Empty`, zero and
  empty string do not trigger the fallback.
- Interpolation: `{{` and `}}` produce literal braces;
  `{expr}` interpolates a single expression without format specifier.
  The expressions are evaluated once, left to right, and converted
  with the runtime string conversion. Conversions that fail
  propagate the original VB6 error.
- `Option Strict` is local to the module and has no effect without MX opt-in.
  When active it forbids implicit narrowing and late binding; allows assignments
  that the type checker declares widening-safe. Explicit conversions and
  assignments to `Variant` remain allowed.
- `Try` catches the synchronous `VBError` errors raised in its body;
  the optional `Catch` is single and the optional `Finally` is single. `Finally` runs
  for every exit. If the body already has an error, that remains
  primary even if `Finally` raises another; if there was no error,
  the `Finally` error is propagated. Legacy `On Error` keeps its own
  semantics and is not translated into `Try`.
- `Using` requires a resource implementing the runtime MX `Dispose`
  protocol; it does not conventionally invoke `Close` on arbitrary objects. The
  release uses the same primary-error rules as `Finally`.
- An array literal has rank 1, lower bound 0 and a type inferred from the
  widening common type of the elements. The empty array requires a typed
  context. `[Identifier with spaces]` keeps the VB6 delimited-identifier
  semantics; the literal form is recognized only with MX opt-in.
- The first spread tranche is limited to call arguments: the source
  array is evaluated once and the elements are expanded in index
  order, by copy. Expanded arguments do not create `ByRef` aliases;
  a signature requiring `ByRef` must reject those values. `ParamArray` and
  spread inside literals/collections remain outside the tranche until the
  binder defines count, conversions and aliasing.
- Destructuring is limited to explicitly supported product values
  (MX tuples and declared UDT); the source is evaluated once, all values
  are validated before any assignment and the assignment is atomic.
- Lambdas capture local variables by reference; the captures
  outlive the caller frame through stable runtime cells. The invocation
  of lambda/callback creates a new ordinary frame.
- Generics are statically checked and specialized for type
  arguments; they introduce no runtime type erasure nor change the identity of
  COM objects. An unresolved generic type is an error, not implicit `Variant`.
- `Match` is a statement with ordered `Case` and `Case Else` clauses, without
  fall-through. Non-exhaustive is allowed; no matching clause
  leaves the statement without effect. Pattern bindings are local to the
  clause and cannot be written to.
- `VBTask.Then/Catch` registers one-time callbacks in order. When the task
  is completed or failed, the callback is invoked on the thread of the
  completion in a new frame; no frame is suspended or resumed.
  Callback errors propagate to the caller that completes the task.
  Cancellation and GUI scheduler remain outside the initial API.

## 12. End-to-end completion matrix

`IMPLEMENTED` requires working code and tests at all applicable levels.
`PARTIAL` indicates that the level exists but does not satisfy the whole contract;
`BLOCKED` indicates that a required structure or an acceptable verification is missing.
The matrix must be updated together with the crate changelogs, not solely on the
presence of grammar nodes.

| Extension | Parser | Semantics | Runtime | Interpreter | End-to-end tests |
|---|---|---|---|---|---|
| Return expression | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| Continue For/Do | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| AndAlso/OrElse | PARTIAL | PARTIAL | PARTIAL | PARTIAL | PARTIAL |
| As Auto | PARTIAL | PARTIAL | BLOCKED | BLOCKED | PARTIAL |
| Interpolation `$"..."` | PARTIAL | BLOCKED | PARTIAL | PARTIAL | PARTIAL |
| Try/Catch/Finally | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| Using | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| Option Strict | PARTIAL | PARTIAL | BLOCKED | BLOCKED | PARTIAL |
| `?.` | PARTIAL | BLOCKED | BLOCKED | PARTIAL | PARTIAL |
| `??` | PARTIAL | BLOCKED | PARTIAL | PARTIAL | PARTIAL |
| Spread `...` | PARTIAL | BLOCKED | PARTIAL | PARTIAL | PARTIAL |
| Array literals | PARTIAL | BLOCKED | PARTIAL | PARTIAL | PARTIAL |
| Destructuring | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| Lambda/closure | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| Generics | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| Pattern matching | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| `VBTask.Then/Catch` | BLOCKED | BLOCKED | BLOCKED | BLOCKED | BLOCKED |

### Current evidence

- Parser: the module opt-in recognizes `Option VB6RExtensions On`; productions
  were added for `Return <expr>`, `Continue For/Do` in statement list and
  contextual `AndAlso`/`OrElse`. `Continue` in inline `If` is covered by
  dedicated execution tests.
- Interpreter: `Return <expr>` terminates a Function and converts the result to
  the declared type with checked conversions (mismatch and overflow propagate
  the VB6 error); the continues cross
  non-corresponding loops and reach the nearest loop of the correct type;
  inline `Continue For/Do` in `If ... Then` also propagate the flow to the loop;
  the short-circuit operators do not evaluate the right operand when avoidable.
- Semantics: with opt-in, `As Auto` infers numeric, string,
  Boolean and `Nothing` literals in declarations; `Option Strict On` checks
  widening-safe assignments to known types in procedure bodies. Narrowing and
  implicit conversions from `Variant` toward a static type are refused;
  assignments to `Variant` are allowed. Parameter inference, unknown types,
  arrays, unverifiable calls or members remain explicit diagnostics. The complete rules of
  inference and conversion are not implemented. `AndAlso`/`OrElse` have distinct
  HIR nodes, Boolean result and explicit Boolean conversions; `Null` and
  `Empty` keep their source type, while objects generate a static
  error.
- HIR: `Return <expr>` is typed against the declared type of the Function;
  assignable conversions are made explicit and incompatible types or Return in a
  Sub produce diagnostics. This analysis is not wired to an HIR executor.
- HIR: `??` is represented by a distinct lazy node; the static type keeps
  `Null`, `Empty` and `Variant` and infers the type from the fallback for `Nothing`.
  For object references it applies a common widening-compatible type, with
  `Variant` as static fallback when it finds none. The parser now treats
  `Nothing` as a literal expression (rather than an identifier) even in legacy
  VB6 code. The HIR lowerer is not an executor: runtime evaluation of the
  coalescing node remains unwired.
- HIR: `Continue For/Do` is represented with the required loop type and the
  validation checks the existence of a corresponding active loop, even
  through `If`, `Select` and nested loops. The `Do`/`While` distinction is
  kept: `Continue Do` cannot point at a `While`, but can cross it to
  reach an outer `Do`. The HIR analysis is not an executor.
- Passed synthetic interpreter tests: `mx_return_and_short_circuit_are_opt_in_and_executable`,
  `mx_continue_targets_the_nearest_matching_loop`,
  `mx_continue_without_an_enclosing_matching_loop_is_an_error`,
  `mx_continue_for_is_executable_in_single_line_if`,
  `mx_continue_do_is_executable_in_single_line_if`,
  `inline_continue_remains_a_legacy_procedure_call_without_opt_in`,
  `mx_keywords_remain_identifiers_without_the_module_opt_in`,
  `mx_interpolated_strings_evaluate_expressions_and_escape_braces`,
  `mx_interpolated_strings_require_the_module_opt_in` and
  `mx_null_coalescing_only_falls_back_for_nothing_and_is_opt_in` in
  `projects/vb6interpret/tests/run.rs`; separate tests also cover the array
  literals in `projects/vb6interpret/tests/mx_array_literal.rs`.
- `projects/vb6interpret/tests/mx_return_conversion.rs` checks conversion to
  String, mismatch error and overflow on Byte.
- The static check of the `Return` type in HIR is not yet wired to the
  interpreter. No Microsoft compatibility is inferred from these synthetic
  tests.
- Interpolation: lexer and parser recognize `$"..."` only with opt-in;
  the interpreter evaluates the embedded expressions in the current frame/scoping,
  applies `{{`/`}}` escaping and propagation of the conversion errors. Expression
  evaluation uses a temporary CST built by the parser. Positive synthetic
  coverage and negative opt-in pass; static semantics still absent.
- `??`: the parser enables it only with the opt-in, with right associativity
  and precedence lower than all logical operators. The interpreter evaluates the
  right side only when the left is `Nothing`; `Null` and `Empty` are
  returned unchanged. The synthetic test checks fallback, sentinels and
  behavior without opt-in; end-to-end semantic type checking is missing.
- `?.` is `PARTIAL`: with opt-in, `Nothing?.Membro` and the optional chains
  propagate `Nothing`; `Null` keeps error 94. For non-`Nothing` or
  `Null` receivers the interpreter fails explicitly because member resolution
  is missing. An object model and verified accesses are needed to complete it.
  Four dedicated tests check these cases and the refusal without opt-in.
- Array literals: non-empty `[ ... ]` literals are accepted only with
  the opt-in, produce rank-1 arrays with lower bound zero and inference limited
  to the supported common type; bracketed delimited identifiers remain such
  with opt-in on or off. `[]` produces an explicit VB error: the typed-context
  pass to the interpreter to infer its element type is missing. It is therefore
  not a complete feature.
- Spread: `...array` is available only in MX call arguments:
  it expands rank-1 arrays by index, a single evaluation of the source
  expression and copied values. `ByRef` binding is excluded to keep
  the aliasing semantics explicit; `Print` does not accept spread. `ParamArray`,
  spread in literals and static arity/type checking are not supported.
  Six dedicated tests cover order, single evaluation, non-array input, opt-in,
  `ByRef` refusal even when the expansion fills several parameters and refusal
  outside calls.
- `As Auto` infers the static types of numeric, string, Boolean and
  `Nothing` literals only when used as initializers of `Dim`
  or `Const` declarations with opt-in. Missing/unsupported initializers, parameters and use without
  opt-in produce explicit diagnostics. Inference from general
  expressions remains `BLOCKED`.
- `Option Strict On` partially checks assignments to known
  typed variables in procedure bodies: it accepts VB6 widening and `Variant`
  destinations, refuses narrowing and conversions from `Variant` sources; unknown types,
  arrays and unverifiable calls/members generate diagnostics. Expressions,
  calls, module-level assignments and explicit conversions are not yet
  covered end-to-end.
- S06/S07 are `BLOCKED`: compound productions, unwinding of cleanup
  in the control flow, and a runtime `Dispose` protocol are missing.
- `VBTask.Then/Catch` remains `BLOCKED`: `vb6runtime` does not expose a task or
  MX callback type and the interpreter calls synchronous procedures directly; a
  callback registration/invocation API on new frames is missing.
- Current validation: `cargo test --offline -p vb6parse --lib` (181 tests),
  `cargo test --offline -p vb6semantic --test mx_s04_s08` (6 tests),
  `cargo test --offline -p vb6semantic --test mx_s01_return` (4 tests), the
  suite `cargo test --offline -p vb6semantic --test mx_s03_short_circuit` (3 tests),
  the full `cargo test --offline -p vb6semantic` suite and the full
  `cargo test --offline -p vb6interpret` suite pass.
  `cargo clippy --offline --lib -p vb6semantic --no-deps` passes without
  `-D warnings`.
  `mx_array_literal` (4 tests) and `mx_inline_continue` (3 tests) are included
  in the full suite. `rustfmt --check` and `git diff --check` pass.
  Clippy with `-D warnings` was blocked by 21 lints already present in other
  points of `vb6semantic/src/analyzer.rs` and `hir.rs`; those lints have since
  been fixed and the new slice points add no diagnostics in the check without
  `-D warnings`.
  The full `vb6parse` integration suite remains blocked by missing
  `test-data/` fixtures.
