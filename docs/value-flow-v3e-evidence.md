# Capability F V3e evidence: array literals and element relationships

V3e is the bounded array slice of
[plan task V3](flow-plan.md#v3e-array-literals-and-element-relationships).
Each array literal is now one `array_literal` origin owning one
index-insensitive `elements` slot, through the library, the direct CLI and
the service. It adds no flag, selector, schema member or Q4 question; the
public `elements` result kind and `elements_store`/`elements_load` steps were
already in the design's output table.

Status, 2026-10-28: **candidate 1 passed independent blocking review (no
blocking finding); five optional advice items were applied and validated;
one was declined. The final bytes, those changes included, then passed the
run's review (round 1), which matched all 14 checked-byte prefixes below.** Uncommitted above V3d's accepted tree
`f7070df0f3e180bf82988868b5592cdb6b8fbc8b` (HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`). Nothing was committed, merged or
released. Spreads, iteration, patterns, rest, dynamic-key solving, the rest
of V3, C-V0, V4–V8 and D remain open, as do C-N1 and Capability F.

## Scope delivered

| Form | Answer | Owner of the decision |
| --- | --- | --- |
| `[a, , b]`, `[]` | one `array_literal` origin; `a`, `b` → its elements (`elements_store` at the element); a hole adds nothing | `facts.rs` array-literal row (ArrayAccumulation) |
| `[x] = xs`, `for ([x] of xs)` | no allocation; the pattern stays deferred whole | `syntax::assignment_target` |
| `arr[0]`, `arr["0"]`, `arr[1.5]`, `arr["-1"]` read or `=`/logical store | the receiver array's one elements slot: indices merge (may abstraction) | `facts.rs::lookup` via `numbers::is_numeric_literal_name`; `solve.rs::access` by arriving kind |
| `arr.extra`, `arr["01"]`, `arr["1.0"]`, `arr["-0"]`, `arr[""]` | the array's named field; never the elements | same; `graph.rs` private `Storage` (no key names the elements) |
| a receiver holding an object and an array | each origin by its kind: the object's field `"0"`, the array's elements | `Property::member(kind)` |
| `Array.prototype`/`Object.prototype` key read, own shadow or not | `external_code` unknown at the read (one per read site, "built-in prototype member"); `arr.push(v)` is an external call | `ARRAY_PROTOTYPE` (ECMA-262 2026 §23.1.3.1–39) and `OBJECT_PROTOTYPE` |
| `arr.length` / `arr["length"]` read; write | `computed` origin at the read; write is a deferred effect at the assignment | `LENGTH` member; solver |
| `arr.__proto__ = p` | unchanged external-setter effect | facts, before any receiver kind |
| `[...xs, v]` | spread is a located deferred effect; `v` still stored | array-literal row |
| dynamic, symbol or unrepresentable keys | unchanged located unknowns | `Facts::properties` |
| export through elements; escape of an array | callbacks in exported arrays (nested containers too) receive external inputs; an array crossing into an unknown is the escape effect | `solve.rs` export walk over `Graph::storage_of`; `cross` over every allocation |

Mechanism: `Graph` replaces `objects` and the field map with
`allocations: HashMap<Id, Allocation>` and one private
`HashMap<(Id, Storage), Id>`, where `Storage` is `Field(key)` or `Elements`;
`field`, `elements` and `storage_of` are its interface, so every solver-made
slot is in the effect envelope and the export walk. Facts classify each exact
key once for both kinds (`Property { object, array: Member }`), and the
solver's `access` matches the arriving origin's kind, so arrays reuse the
object propagation instead of a second solver.

## Proof

Expectations in `tests/value_flow_arrays.rs` and
`fixtures/value-flow/array-elements` were written before the implementation
from ECMA-262 ArrayAccumulation, `[[Get]]`/`[[Set]]`, Array exotic `length`,
assignment and EvaluateCall, and the handoff's one-slot may abstraction.

| Test | Covers |
| --- | --- |
| `aliases_and_numeric_stores_share_one_elements_slot_per_allocation` | handoff RED: two literals, alias, initial and late numeric stores; full witnesses both directions; distinct `elements` sinks; array sources are the literal |
| `holes_add_no_origin_and_an_empty_array_still_owns_its_elements` | elisions, `[]` filled later, sink rows |
| `nested_containers_mixed_receivers_and_recursion_share_the_fixpoint` | array in array, object in array, `x[0]` on both kinds, self-containing array |
| `a_function_loaded_from_elements_is_called_through_ordinary_dispatch` | `handlers[0](arg)` reaches the parameter; `invoked` sink |
| `numeric_names_address_the_elements_and_other_keys_stay_named_fields` | 0, "0", 1, 1.5, "-1" vs "01", "1.0", "-0", "", `elements` |
| `an_array_length_read_is_computed_and_an_object_length_is_its_field` | dot and element `length`; object `length`; mixed receiver |
| `built_in_keys_read_external_code_even_with_an_own_shadow_and_other_keys_stay_quiet` | 39 Array.prototype + 8 other Object.prototype keys × dot/element; a `__proto__` read; `missing`, `"Symbol.iterator"`, object `map` complete |
| `calling_a_built_in_method_is_an_external_call_whose_effects_stay_unknown` | `arr.push(v)` both directions (passed at RED: an existing boundary) |
| `deferred_forms_and_unrepresentable_keys_stay_located_unknowns` | spread, assignment pattern, `length` write, dynamic read/write, `"\uD800"`, `for … of`, `__proto__` write; assignment and `for … of` patterns have no `elements` sink |
| `logical_stores_and_every_literal_key_spelling_reach_the_same_elements` | `??=`, `\|\|=`, `&&=` (old value or new, stored); `` [`0`] ``, `[1.0]`, `[0x0]` |
| `callbacks_held_in_exported_arrays_are_external_entries_unless_called` | `[cb]`, `{list: [[cb]]}`, `[{entry: cb}]`, returned by an export; called case complete |
| `arrays_escaping_to_external_code_keep_their_elements_and_callbacks_partial` | returned by an uncalled export, nested callback, late store; store into an external value |
| `the_array_elements_fixture_answers_its_frozen_projection` | the oracle fixture's 17 static rows |
| `elements_reach_the_library_direct_cli_and_service_with_one_document_and_text` | complete sinks/sources and partial built-in read: service = `--direct` bytes, JSON = library, text `elements of array_literal` and `via elements_*` lines, exits 0/1 |
| facts `every_vendored_array_member_is_a_terminus_key_its_length_or_its_elements` | `Array`/`ReadonlyArray` in the `lib.esnext` closure: named members in the tables or `length`, `number` index signatures only, and exactly `[Symbol.iterator]`, `[Symbol.unscopables]` as unadmitted symbol keys; no table key starts with `Symbol.` |

The Object guard now shares the vendored walk; its assertion is unchanged.
RED `vrun-75d08492-d714-4e52-8fa8-f5c53cfdcb46`: 12 of 13 failed because an
array literal was the generic deferred form; the `push` test passed as an
existing boundary. Guard RED `vrun-4541672f-7154-4025-928a-934fa6c8ca6f`: an
empty table scaffold listed the 36 missing members (`toString` and
`toLocaleString` are Object keys). GREEN `vrun-b56484d0-712a-4533-a34c-12750efe6eb6`
on the first implementation.

Oracle fixture `array-elements`: 14 tagged payloads, 17 slots (16 tagged, one
`number`), 17 static rows, all complete. Index insensitivity permits extra
static origins in `readFirst`/`readSecond` (`first`, `second`) and
`atZero`/`atOne` (`zeroth`, `oneth`); observations are lower bounds. Arrays
are never observed. The oracle test's exact report now lists six fixtures
(53 allocations, 71 slots, 78 static cases); earlier projections unchanged.

## Receipts (2026-10-28)

Reviewed candidate 1:

| Check | Run | Result |
| --- | --- | --- |
| test: `src/lib.rs`, arrays, basics, heap, selection, computed selection, value-flow CLI, CLI registry | `vrun-00de6704-082e-49bf-9e1a-6050cfeb4130` | 8 targets passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` | `vrun-b729c9e0-010d-45c3-b7f0-8ff47f0eb0cf` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-beb55e4d-b7d9-4cef-9e73-300adcbc83a0` | passed |
| lint (Clippy, all targets) | `vrun-4f296ec3-03ea-471d-a4b3-c5d955a356d7` | passed |

Advice changes (final bytes):

| Check | Run | Result |
| --- | --- | --- |
| test: the same 8 targets | `vrun-647720f3-09cd-42e4-998c-7728b6784d44` | 8 targets passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` (binary rebuilt by that run) | `vrun-d056d511-e892-47f8-9947-26888d57f2f5` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-9ab8bfc5-55d4-4189-b6f9-01599578f342` | passed |
| lint (Clippy, all targets) | `vrun-27db4bcc-65bd-4f3d-a55c-6de99431010b` | passed |

Rust builds and tests ran sequentially. `docs/cli-reference.md` was
regenerated with `cargo test --test cli_registry -- --ignored write_reference`.

Checked bytes (SHA-256, first 16 hex digits):

```text
9ef9d6016a5fad3d src/project/semantic/value_flow/facts.rs
e77ff7c44ed03a2e src/project/semantic/value_flow/graph.rs
50debe5b713aadf2 src/project/semantic/value_flow/solve.rs
04d5459e8779589f src/value_flow.rs
f18f6a8bb68829c0 src/cli/registry.rs
582b0d9f58f9e8c6 tests/value_flow_arrays.rs
64ef730834e58a7c fixtures/value-flow/array-elements/main.ts
735e4ecee6a21ea2 fixtures/value-flow/array-elements/observations.json
6d9518a5d30b2cec fixtures/value-flow/array-elements/expected.json
c3b974fb1b5c7a34 fixtures/value-flow/array-elements/tsconfig.json
7fba8ced9205d01e fixtures/value-flow/array-elements/README.md
5048930553f5e235 tools/value-flow-oracle.mjs
586d92266775acf6 tools/value-flow-oracle.test.mjs
5038ffa8bd29dde7 docs/cli-reference.md
```

Against the V3d tree, production changes are `facts.rs` (+234/−28, of which
the guard tests are most), `graph.rs` (+70/−18), `solve.rs` (+76/−34),
doc comments in `src/value_flow.rs` and the `registry.rs` help text;
`value_flow.rs` selection, `search.rs` and `src/cli/value_flow.rs` are
unchanged. Invariant scan of the added lines: no `Evaluator`, cache or
generation state, no `.ok()`, `unwrap_or*` or lossy conversion; the one
wildcard arm is the ordinary array element, which stores (a missing slot is
an internal failure). Guidance updated, not covered by a check:
`docs/value-flow.md`, `docs/flow-design.md`, `docs/flow-plan.md`,
`plugins/tsparse/skills/tsparse/SKILL.md`, `SHARED_AGENTS_BLOCK.md`,
`COMMANDS.md` and this file. The Codex package copy is regenerated by the
pre-commit hook; no commit was made, so it is stale until then. Plugin
version unchanged (no release).

## Review (round 1)

One independent read-only reviewer (Opus, Ousterhout lens) checked the
candidate 1 diff against the handoff: verdict PASS, no blocking finding.

| Advice | Disposition |
| --- | --- |
| 1. Skill guidance `arr[i] = v` implies dynamic indices are modeled | addressed: `arr[2] = v`, and dynamic keys named among the located unknowns |
| 2. Evidence claimed logical stores and `for ([x] of xs)` without tests; template/normalized keys and an array `__proto__` read untested | addressed: new logical-store/key-spelling test, `for … of` pattern case, `__proto__` read; all passed on the unchanged production rules |
| 3. Guard accepted any index signature | addressed: only a `number` key parameter is the elements |
| 4. Mixed object/array receivers made the surviving built-in message depend on arrival order | addressed: one built-in unknown per read site with one message, "built-in prototype member; external code is not examined" (the object message changed accordingly; no test or document quoted it) |
| 5. Stale `Site`/`Owner` doc comments | addressed: owner now documents fields and elements |
| 6. Object-literal destructuring targets still allocate an origin, unlike arrays | declined: object-pattern behavior, outside this array mission and under the charter's patterns non-goal; recorded here for the pattern work, which should route both literal rows through one allocation decision |

Run review (round 1) of the final bytes, verdict PASS, four optional items:

| Advice | Disposition |
| --- | --- |
| 1. A function or primitive stored into a built-in prototype (`a.__proto__[0] = f`, `a.constructor.prototype[0] = f`) records no effect, so a later hole or missing-key read on another allocation answers complete; inherited from the V3b/V3d object path, newly reachable for arrays | deferred: needs an owner decision, since the fix (such as treating any store into a built-in member's value as an effect, like the `__proto__` setter) changes the object policy the handoff froze; recorded under limits and in the plan |
| 2. `Property { object, array: Member }` grows one column per receiver kind, and the object column can represent states `lookup` never produces | deferred: fits two kinds; when a third receiver kind is modeled, `lookup` should take the kind so per-kind policy keeps one owner without widening `Property` |
| 3. Record that the final bytes are now reviewed | addressed: this status and the design/plan status notes |
| 4. The escape message says "an object" for arrays | declined: an array is an object, and the message already names elements |

## Limits and remaining obligations

- Known unsound gap, inherited (run review advice 1): a store through a
  built-in member's value, such as `a.__proto__[0] = f` with a function or
  primitive `f`, escapes into the unknown without an effect, so
  `const b: any = []; const r = b[0];` answers complete with no results,
  although at runtime `r === f` (the store wrote `Array.prototype[0]`). The
  object form (`a.__proto__.x = f`, then `({} as any).x`) behaves the same on
  the unchanged V3d path. It awaits an owner decision, possibly with V5's
  escape work. Later selected and corrected in V3f, which keeps this
  record; see [V3f evidence](value-flow-v3f-evidence.md).
- Index insensitivity is deliberate: a read reports every element value of
  its allocation, and numeric names that are not array indices (`1.5`,
  `"-1"`, `"NaN"`) share the slot.
- The terminus table is from ECMA-262 2026 §23.1.3 as recorded; the guard
  checks it against TypeScript 7.0.2's vendored declarations, not against an
  engine.
- Symbol keys, spreads, iteration, patterns, rest, dynamic-key solving and
  `length` writes stay located unknowns; one of them anywhere makes every
  answer partial (V1 envelope).
- Not run: the full test suite, corpus, timing or footprint campaigns (none
  due). The remaining V3 inventory, C-V0, V4–V8 and D, the final
  performance, footprint and BackendModelInfo obligations, C-N1 and
  Capability F remain open.

## Owner acceptance and follow-up

The run accepted candidate 2 at tree
`52afb404e3fd34f2af4e372ab7bedb128a95baea` on
2026-10-29T01:34:47.658Z. The engine's round 1 reviewed the final 14 checked
files; candidate 2 changed only evidence/status documentation and passed
checks without another review. The owner verified all 14 published hashes
and their equality to that accepted tree. These notes postdate those checks.

The prototype-store gap above is selected for immediate correction in V3f,
including its inherited plain-object case. The existing approved correctness
contract authorizes that correction; V3e's instruction to preserve object
behavior was a scope boundary, not a waiver of correctness. The failed
counterexample remains evidence, and no fix is claimed by this note.
