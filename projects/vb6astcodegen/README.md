# VBA6: Rust AST → P-code reconstruction

Dependency-free Rust crate. `emit_ast` consumes an already typed AST, bound to symbols and lowered to the representation used by the original `FUN_0fabf2d2` dispatcher. It returns the binary stream, the logical opcodes with operands and original function, and the dispatcher's contextual return value. It explicitly rejects the four builtin nodes to lower and the `0x70/0x71` argument nodes that require the binder. It does not execute the DLL or the snapshot to generate the code.

The reconstruction is usable for the implemented paths; it is not yet the whole VBA6 compiler. The differential comparison results demonstrate equivalence with the snapshot's instructions in exercised cases, not general equivalence with a running Microsoft compiler.

## Usage

```rust
use vba6_ast_codegen::{emit_ast, Ast, Bindings, Node};

let mut ast = Ast::default();
let a = ast.push(Node::integer(6, 7));
let b = ast.push(Node::integer(6, 2));
let root = ast.push(Node::operator(0x16, 6, a, Some(b)));
let result = emit_ast(&ast, root, 1, &Bindings::default())?;
assert_eq!(result.bytes, [0xF4, 7, 0xF4, 2, 0xA9]);
# Ok::<(), vba6_ast_codegen::EmitError>(())
```

```sh
cargo test
cargo run --example arithmetic
cargo clippy --all-targets -- -D warnings
```

`type_id=6` is the native type of this example: the values are not a new Rust enum. `mode` keeps the original contextual parameter. AST ID, type, flags, children and operands all participate in the selection: the AST ID alone does not determine a single opcode.

`Ast` holds nodes in an arena; `left/right` are indexes, not addresses in the original process. Argument lists keep the `0x37` tag and the original links. The function handles the evaluation order of each branch. The `symbol`, `reference` and `member` fields are normalized handles: the meaning of the corresponding native field depends on the tag. In particular, for `0x61`, `left` represents the native target `node[6]`, `symbol` the symbol in `node[8]`, `count` the word in `node[7]`.

`Bindings` must contain the results of the still-external helpers: storage slots (`FAAB81F`), pool indexes (`FAC2E29`), descriptors, classes and symbol information. No fake slots or references are assigned. For `0x61` calls, `argument_bytes` is computed from the AST with the `FAC38D1` formula; it can be supplied to represent an already-resolved result. Missing descriptors and metadata cause an error. For `0x60`, `native_references` provides the records and the helper results: `FAC3B64`, `FAC0FA8`, `FAC41E0` and `FB8E726` are reconstructed and the code also generates the prefixes. `storage_references` offers the compact path for the ordinary class1..3 records. The old `prepared_addresses` remains limited to preparation without prefixes. `signature_descriptors` represents the outcome or error of the special `FAC35B5` path.

Emission is transactional: on error no partial stream is returned. The mutations required of the supported branches are applied to an internal copy of the AST. Cycles, excessive depth, missing references and exceeding the stream size all produce explicit errors.

For an AST that contains the four recovered runtime nodes, use:

```rust,ignore
let (emission, lowering_trace) = emit_ast_with_builtin_lowering(
    &ast, root, mode, &bindings, &builtin_bindings,
)?;
```

`BuiltinBindings` associates the builtin IDs observed9/12/0x9B/0x140 with symbols and signatures resolved in the real context. The module transforms0x3C/3D/40/5B into calls0x61, keeps the arguments, materializes the zeroI4 required by array destruction and prepares the GoSub cleanup value with the native type23 wrapper. Verification of the original records shows type-template2 for all four signatures. This function does not run the whole binder/optimizer `FAEC8D3`; if `0x70/0x71` nodes remain, generation fails naming the native binding function instead of omitting the argument.

The `native_references` reference path requires `ResolvedReference`: symbol records, helper outcomes, the context word and the original i20 words of the selectable per-class4 descriptor. These i20 words are addresses queryable with the recovered type indexes, not the demonstrated size of a record. Modes, composition, opcodes and prefixes are computed by the Rust functions. Native errors from remote lookups become explicit errors; the caller must supply a real helper result, without inventing an index.

## Code tables

| Module | Content and origin |
|---|---|
| `emission_rules.rs` | 116 numeric routes, original bases and flags, selection routines; table used by the Rust dispatcher |
| `lowering.rs` | `lower_known_builtins` and `emit_ast_with_builtin_lowering` for 0x3C/3D/40/5B, with resolved runtime symbols |
| `references.rs` | Reference preparation, classes1..15 and original fallback, environment/object prefixes, composition and remote lookups |
| `ast_catalog.rs` | 116 IDs `0x00..0x73`, proposed names, meaning, semantic status and references to decompiled function lines |
| `lowering_hints.rs` | Four observed AST → runtime builtin associations, with original addresses and names; they are not opcodes to emit directly |
| `tables.rs` | AST bases, flags, type indexes, opcode records, binary codec, conversion bases, argument sizes and addressing lookups |
| `conversions.rs` | `FAC0C65` selection and `FAC31C9` constant optimization, with function and source line in the plans |
| `addressing.rs` | `FAC13F1` selection, descriptors1..12 and zero/fallback, operands and addresses of the original blocks |
| `assignment.rs` | `FAC0827` plan and non-Variant switch `0x2D`; required helper outcomes supplied explicitly |
| `member_calls.rs` | Selection and transformations `FAC3506`, `FAC38AE`, `FB91384`, `0x61` operand queues |
| `cleanup.rs` | Cleanup list and `FB0B52F` plan |
| `statement_catalog.rs` | Separate namespace of the 26 statement tags, formulas and limits; it is not a full statement emitter |
| `emitter.rs` | Traversal, evaluation, selection, operands and stream concatenation |

Catalog semantic states: **10 OBSERVED, 99 INFERRED, 7 UNKNOWN**. The new classification of `0x35` is an inferred structural description, not a demonstrated VBA meaning. These states concern the names and meanings; an emission behavior can be observed even when the node name remains unknown.

The formulas and numeric values come from the decompiled sources and from the VBALIFT1 included in the supplied Rust. `OPCODE-MATRIX.csv` helps attributing names to opcodes, it does not replace the evidence of the formulas. The proposed names are not the names of a recovered Microsoft enum.

| Table | Native address | Extent used |
|---|---|---:|
| `OPCODE_BASE` | `0x0FAC2BA8` | 115 word |
| `AST_FLAGS` | `0x0FAA6C98` | 115 byte |
| `TYPE_INDEX` | `0x0FAAA670` | 30 original dwords, values kept as u16 |
| `CONVERSION_BASE` | `0x0FAC2940` | **12** original dwords |
| `OPCODE_RECORDS` | `0x0FAC2090` | 1095 records of 2 bytes |
| `CANONICAL_SHORT` | `0x0FB09508` | 251 word |
| `ARGUMENT_BYTES` | `0x0FAC39C0` | 30 word |
| `ADDRESS_LOOKUP_BYTES` | `0x0FAC29B0` | 144 bytes, accessed via formula `FAC16ED..FAC1703` |
| `GET_PUT_BASE` | switch `0x0FAC41C8` | 6 cases: `FAC415B`, `FB35812`, `FAC4187`, `FB35824`, `FB3583B`, `FB3584D` |

Correction to the previous research: the `conversion_bases.bin` dump contains 20 dwords, but only the first 12 are conversion bases. Switch addresses start at `0x0FAC2970`. The code does not use those addresses as opcodes. The indicated extents are the ones recovered and used, not proof of the global boundaries of all structures.

VBALIFT1 source snapshot, SHA256: `0634ed366702d7c4ee3fbd09c4969ca9cc82213c5a1a45e0cdc065316a1c75a3`. The digests of the main dumps are in the comments of `tables.rs`. `Instruction.original_function` identifies the emitting routine; the selector structures keep additional addresses and/or lines to reconstruct the decision.

## Reexamination of the 13 previously UNKNOWN IDs

| ID | Proposed role / outcome | Current state |
|---|---|---|
| `0x00` | No case in the dispatcher; not proven whether it is a reserved tag or a sentinel | UNKNOWN |
| `0x1B`, `0x1C` | Not emitted; coincidences with operator IDs in the parser do not prove the AST meaning | UNKNOWN |
| `0x2E` | Return-only branch; no constructor identified in this research | UNKNOWN |
| `0x3C` | ArrayConstruct, lowering toward builtin9 `__vbaAryConstruct2` | INFERRED, HIGH |
| `0x3D` | ArrayDestruct, lowering toward builtin0xC `__vbaAryDestruct` | INFERRED, HIGH |
| `0x40` | FixedStringConstruct, lowering toward builtin0x9B `__vbaFixstrConstruct` | INFERRED, HIGH |
| `0x5B` | GosubCleanup, lowering toward builtin0x140 `__vbaGosubFree` | INFERRED, HIGH |
| `0x62` | PreparedValueWrapper: constructor and child recovered, language attribution unresolved | UNKNOWN, structure OBSERVED |
| `0x64` | The cloner follows three fields node[4..6], but the generic visitor treats it as a leaf; meaning unresolved | UNKNOWN |
| `0x70` | NamedArgument: name resolved against the parameters and child used as value | INFERRED, HIGH |
| `0x71` | ArgumentBindingMarker: copies type, keeps the child, alters the binding; parenthesized/forced-value hypothesis unconfirmed | INFERRED, MEDIUM |
| `0x73` | ProcedureContextWord: built during context preparation and produces 0x266+u16; precise role unresolved | UNKNOWN, structure OBSERVED |

Six new classifications bring the identified or inferred roles to **109/116, 94.0%**. Seven UNKNOWN remain; two now have a clearer structure. This count does not turn inferences into directly proven meanings.

The four runtime associations are verifiable with `verification/verify_builtin_names.rs`: it reads pointers from the original records and compares the strings. `FUN_0faedced` builds a call 0x61 with callee 0x60 for 0x3C/0x3D/0x40; 0x5B uses `FUN_0fb8ebec` → `FUN_0faee05d` → `FUN_0faee1f5`. Any result conversions remain with `FUN_0faee137`. The old description "lowering toward 0x60" only named the callee and was incomplete.

To reduce the last doubts one would need a trace of the nodes before and after binding/lowering of the Windows compiler of the same version. DLL 6.0.0.8169 and DBG are already available locally; the DBG strings examined do not provide a private AST enum. Minimal VBA samples should isolate named arguments, parenthesized arguments, prepared values and the procedure context. For 0x00/0x1B/0x1C/0x2E/0x64, a complete xref search of the binary or a trace of the constructors can also establish that some tags are reserved or not produced in this build: it should not be assumed.

## Reproducible verification

Ordinary tests are self-contained. The optional comparisons use the previous sources in `../research/sources/backend/`:

```sh
sh verification/run.sh
```

The reference backend is set to `rust_enabled=false`, or the original VM blocks are run directly. Bytes, operands and, where applicable, return value, offset, stack and state are compared. The helper fixtures are indicated in the sources and in the test messages.

| Group | Successful comparisons |
|---|---:|
| Expressions | 2340 |
| Late-bound calls | 3072 |
| Conversion streams | 4855 |
| Builtin I/O | 84 |
| Member calls, with helpers resolved from fixtures | 2160 |
| Addressing selectors | 5760 |
| Conversion selector | 220 |
| Constant optimization | 24 |
| Assignment switch `0x2D`, with slots from fixtures | 180 |
| Member selectors | 74 |
| Native member queues, with helpers from fixtures | 4 |
| ReDim, with pools/pointers from fixtures | 96 |
| Get/Put, with pool from fixture | 36 |
| Properties | 400 |
| Indexed assignments | 144 |
| Assignments with retagging | 48 |
| Shared assignment nodes and floating RHS | 36 |
| Variable references, compact path | 2592 |
| Reference prefixes | 15 |
| Reference signature, FAC35B5 path | 20 |
| Variant → type18 conversion, opcode 436 | 5 |
| References, full path with classes/default | 1836 |
| Object/environment context and named references | 384 |
| Reference composition | 96 |

Total: **24,481 comparisons**, plus **37 Cargo tests**. The synthetic conversion grid keeps 95 explicit errors; the conversion selector test excludes 22 unresolved combinations. Those are not passing cases and are not included in the total. These numbers do not measure compiler coverage percentage.

The four additional Cargo tests verify known lowering and its emission with signatures from fixtures; builtin records are compared separately with the snapshot. Full reference tests also cover synthetic classes/default: numeric equivalence does not mean every combination is produced by a valid VBA program. The oracle is the supplied Rust interpreting the original instructions: it keeps the limits of that reconstruction.

## Parts still needed for full fidelity

- Semantically identify the 7 UNKNOWN IDs and consolidate the INFERRED names by analyzing constructors and lowering.
- Rebuild the binder and pool allocation: slots, references and symbol/signature information are still resolved inputs. Descriptor selection and its emission effects are now in the generator.
- Extend lowering beyond the four recovered builtins and assess the rejected domains: indexes outside the recovered tables, fallbacks using pointers as modes/opcodes and combinations lacking sufficient evidence. These are not among the verified cases.
- Implement statement emission, labels, jumps, backpatching and procedure/module structures.
- Compare the result with differential compilations of the Microsoft compiler, beyond the snapshot reference.

Some intermediate tags share a return-only branch of the dispatcher. The code reproduces that return, but does not consider them VBA constructs already compilable: they must first undergo the original lowering. For native fallbacks that truncate non-reconstructed pointers, such as some ReDim descriptors, it returns `Unresolved`; it does not convert an arena index into an invented pointer.
