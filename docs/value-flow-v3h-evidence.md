# Capability F V3h evidence: array and rest-array spread arguments

V3h implements [plan task V3h](flow-plan.md#v3h-array-and-rest-array-spread-arguments):
an ordinary call's spread argument passes the elements of the array literals
and rest arrays its operand holds, never the arrays, under sound argument
positions, and any other iterated value is a located effect. It adds no flag,
selector, schema member or request control; the `--value-flow` help gained
two sentences and its deferred list now names array-literal and `new`
spreads and other iteration.

Status, 2026-10-29: implemented and uncommitted above accepted V3g tree
`e5a5023fe553de0e6f385ab884450c9f95fee6e8` (HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`). The working baseline was that
tree plus the owner's V3h notes in `flow-design.md`, `flow-plan.md` and the
V3g evidence. Candidate 1 passed focused registered checks, the oracle and
the engine's blocking review (round 1). Its three optional advice items were
then addressed (see Review below); those changes passed focused registered
checks and were not re-reviewed. No manual review was added. Nothing was
committed, merged or released.
The rest of V3, C-V0, V4–V8/D, C-N1 and Capability F remain open.

## Model

ECMA-262 ArgumentListEvaluation iterates each spread argument, and each
value it yields is one argument; FunctionDeclarationInstantiation then binds
positions to parameters. One owner per decision:

- `value_flow/graph.rs` owns positions. `Position::Exact(i)` is an argument
  before its call's first spread; `Position::AtLeast(i)` is a spread's
  values or any later argument, where `i` counts the ordinary arguments
  before it and a spread adds nothing (`Call::positions`). `Position::index`
  is the one-based witness index, present only for `Exact`.
- `Function::targets(Position)` replaces V3g's `target`/`targets` and keeps
  the fixed/rest fields private: `Exact` gives the fixed parameter, else the
  rest elements; `AtLeast(i)` gives every fixed parameter from `i` on plus
  the rest elements. Uncalled exports and escapes ask `AtLeast(0)`, which is
  V3g's `targets()` exactly.
- `value_flow/facts.rs` records each call argument as ordinary or spread
  (`Argument`) and, for a `SpreadElement` whose parent is a non-import
  `CallExpression`, one `Iteration` of its operand whose yields are the
  spread's own slot, located at `...xs`. It no longer rejects spread calls;
  a dynamic `import()` keeps its effect (now worded "dynamic import runtime
  behavior is deferred"), and its spread, a `new` spread and an array
  literal's spread keep their deferred effects. A call argument without a
  runtime slot is now an internal error instead of being dropped, since
  dropping it would shift later positions.
- `value_flow/solve.rs::iterate` watches each operand like callees and
  receivers. An arriving `Allocation::Array` origin (`array_literal` or
  `rest`) adds `elements → yielded` with a `spread` step, so contents stored
  later flow along it. Any other origin adds one effect per iteration and
  reason (the unknown's own reason, else `unsupported_semantic_form`) at the
  spread, and that effect is what the iteration yields. This happens on
  arrival, independent of dispatch, parameters or the result's use.
  `dispatch` binds each `(argument, position)` to `targets(position)`, with
  `index` from `Position::index`.
- Search, `src/value_flow.rs`, the CLI renderer and the service are
  unchanged: `Step.index` was already optional and its absence renders.

## Proof

`tests/value_flow_spread_arguments.rs`. Expected answers come from
ArgumentListEvaluation, FunctionDeclarationInstantiation and Part V, written
before the product ran. The row helpers that print argument indices moved
unchanged from the V3g test to `tests/support/value_flow_rows.rs`
(`origins`, `witnesses`, `steps`).

| Test | Covers |
| --- | --- |
| `exact_prefixes_and_lower_bounds_distribute_spread_contents_and_later_arguments` | `four(head, ...xs, middle, ...ys, after, last)`: `r0` only `head`; `r1` `first`/`middle`; `r2` adds `second`/`after`; `r3` adds `last`; no array. Witnesses: `head` reaches `p0` via `argument 1`; `middle`, `after` and `last` reach their ranges via `argument` without index; `first` reaches its elements slot, then `p1`–`p3` via `elements_store`, `spread` at `...xs`, `argument` |
| `fixed_and_rest_targets_empty_spreads_and_no_rest_calls_follow_the_one_rule` | `split(...xs)` reaches `first` and the rest elements; `split(a, ...ys)` only the rest; the rest binding holds only its own array; `pair(d, e, ...xs)` sends `xs` nowhere; `pair(...none, e)` sends `e` to both parameters without index, while `pair(d, e, …)` keeps `argument 2`; the no-spread `pair(a, d)` control |
| `aliased_returned_forwarded_and_late_operands_and_contents_share_one_transfer` | an alias, a returned array, a rest array forwarded to a callback parameter (`argument 2`, `spread`, `argument`), a parameter whose array arrives on a later call, and an element stored after the call: exact witnesses, complete |
| `every_possible_callee_receives_spread_contents_and_recursive_spreads_terminate` | a reassigned callee reaches both functions; an optional call through an array element with `...[b]`; a function spreading its own rest array into itself terminates |
| `unmodeled_iteration_is_a_located_effect_whatever_the_callee_consumes` | a string into a zero-parameter call with an unused result, an uncalled export's parameter (`external_code` at the spread), a plain object (no container, no payload), and an operand that may be an array or a string (keeps `a`): each partial, with the exact unknowns and the iteration message |
| `other_iteration_and_spread_forms_stay_located_deferred_effects` | beside an admitted spread, `[...xs]`, `new one(...xs)` and `for … of` keep their effects, and the admitted spread has none |
| `spread_relationships_reach_the_library_direct_cli_and_service_with_one_document_and_text` | two complete sinks, a complete source and a partial iteration effect: exits 0/0/0/1, service equals `--direct`, JSON equals `Project::value_flow`, text `via argument 1`, `via spread at …:5:12`, `via argument at …:5:1`, the unknown line; the spread-dependent JSON step has no `index` member |
| `the_spread_arguments_fixture_answers_its_frozen_projection` | the authored fixture's 18 static rows |

Each program is isolated, with no deferred effect except the one under test.
The V3g control `functions_without_rest_ignore_extras_and_unsupported_rest_forms_stay_deferred`
no longer lists the spread call: it now expects `xs[0]` complete with the
payload and the binding complete with its own `rest` origin. Its rejected-rest,
pattern, async and method controls are unchanged.

RED `vrun-8d5e58e5-afc4-40e6-bd00-c893fa10d677`: all 7 tests then in the
file failed on the missing behavior. Spread calls were deferred, so answers
had no payloads and were partial with effects at the call and at the spread.
GREEN `vrun-a1ec4827-4880-41eb-89aa-d64175c2ebae` passed on the first
implementation. The fixture-projection test was added after GREEN, with the
fixture; its rows were derived by hand before any product run on the
fixture. For review advice 3, the file was run once with the three
production files temporarily restored to the V3g baseline
(`vrun-35852c41-3a1c-4dd7-9b4c-815a66436670`): all 8 tests failed, the
fixture test on its first row (`atZero` answered no origin, partial,
instead of `head`). The V3h files were then restored, and their hashes were
checked against the bytes below.

A throwaway probe on the debug binary, not a registered check: `f(a,,b)`
and `f(...)` are syntax errors that fail at load, before value flow, so the
new internal-error paths are not reached by them; `import(...xs)` keeps both
deferred effects; `--at` on `...` selects nothing, as before.

## Runtime fixture

`fixtures/value-flow/spread-arguments` runs under
`tools/value-flow-oracle.mjs`. Its static rows were derived by hand before
any run, and the pinned native compiler type-checks it with only TS2318
(tuple annotations avoid spread type errors; types decide nothing). It has 15
registered payloads, 18 observed slots and 18 tags, all satisfied by origin,
plus one untagged `undefined`: the parameter after an empty spread. The
arrays are never observed. Lower-bound overapproximation is stated in its
README: for example, `atTwo` reports `first`, `middle` and `last`, while the
run observes `middle`. The oracle test's frozen summary moved from 7
fixtures, 68 allocations, 87 slots and 95 static cases to 8, 83, 105 and 113.
The other fixtures' rows are unchanged; the test's arrays were only extended.

## Receipts (final bytes)

| Check | Run | Result |
| --- | --- | --- |
| test: spread arguments, rest parameters, arrays, heap, basics, unknown stores, selection, computed selection, value-flow CLI, CLI registry, `src/lib.rs` | `vrun-1277e3fb-f703-4df3-87eb-aa044ba1d92d` | 11 roots passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` | `vrun-81201311-b6cc-46b7-9b38-85b6c373b08d` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-9ec59f97-3313-429a-a729-5541be89effc` | passed (after `vrun-ea5f1646-7cc7-4f42-bd0b-fbe48a52d335` found rustfmt layout in four files) |
| lint (Clippy, all targets) | `vrun-b6b94584-c7a9-49e9-a261-4c6460be8b6d` | passed |
| after review advice: test CLI registry, spread arguments, value-flow CLI, `src/lib.rs` | `vrun-e5344c19-1850-4d8a-87a9-e686f4a56c60` | 4 roots passed, 0 skipped |
| after review advice: format, lint | `vrun-585298ff-875c-45e4-9cdd-66a8914f3fbd`, `vrun-0b4752ab-67bb-4be0-87d8-2ee6cc54df07` | passed |

The advice changes touched only the registry help string, the regenerated
reference and guidance prose, so the earlier full focused set and the
oracle were not re-run; no value-flow source, test or fixture byte changed.

Earlier passes before rustfmt: focused tests
`vrun-78551500-74b4-4455-9a8a-03fde27e2946` (8 roots), the fixture projection
`vrun-2926cc78-fc69-407d-bd70-d765e8bde8c3` and the oracle
`vrun-9fdb7032-e327-4bf6-9c4b-66a9a35ce607`. Rust checks ran one at a time.
`docs/cli-reference.md` was regenerated with `cargo test --test cli_registry
-- --ignored write_reference`; only the `--value-flow` paragraph changed.

Checked bytes (SHA-256, first 16 hex digits):

```text
325809a2d4af5a14 src/project/semantic/value_flow/facts.rs
8548f9bd684a6e8c src/project/semantic/value_flow/graph.rs
aca6f28e63696eb1 src/project/semantic/value_flow/solve.rs
d94d9a424b9274bb src/cli/registry.rs
f312e799add3f2f7 docs/cli-reference.md
48a4b298fd8c8218 tests/value_flow_spread_arguments.rs
5eff4af3a359cade tests/value_flow_rest_parameters.rs
f0bbd742104304ea tests/support/value_flow_rows.rs
716c3d3456f563fb fixtures/value-flow/spread-arguments/main.ts
cd7bceecf686c4e2 fixtures/value-flow/spread-arguments/expected.json
c8b18d7e57c8e4cd fixtures/value-flow/spread-arguments/observations.json
c3b974fb1b5c7a34 fixtures/value-flow/spread-arguments/tsconfig.json
5ee4591d45e37080 tools/value-flow-oracle.mjs
d51ed2af4d3310ce tools/value-flow-oracle.test.mjs
```

Against the baseline, production changed `facts.rs` +31/−9, `graph.rs`
+80/−11, `solve.rs` +60/−13 and one help paragraph in `registry.rs`. A scan
of the added production lines found no `Evaluator`, cache or generation
state, no `.ok()`, lossy conversion or new wildcard arm. The one
`unwrap_or_default` is the solver's existing lookup idiom: a slot that no
iteration watches. It is not a dropped failure. Stop and resource failures
propagate through `tick` and `resource_failure`.

Guidance updated, not covered by a check:

- `docs/value-flow.md`: new section, `index` meaning, intro, deferred list,
  oracle list, title V1–V3h
- `docs/flow-design.md` and `docs/flow-plan.md`: current V3h status
- `plugins/tsparse/skills/tsparse/SKILL.md`: new spread paragraph, rest and
  deferred lists, slice name V1–V3h
- `SHARED_AGENTS_BLOCK.md`: summary line, spread sentence, deferred list
- `COMMANDS.md`: spread sentence, deferred list, and the oracle fixture list
  (V3g and V3h added)
- the fixture README

The Codex package copy is regenerated at commit, so it is stale until then.
The plugin version is unchanged.

## Review (round 1)

The engine's blocking reviewer passed candidate 1 with three optional items:

| Advice | Disposition |
| --- | --- |
| 1. Guidance claims every non-array or external operand has an effect at the spread, but an external call's result or an unexamined global has none there | addressed: one sentence in `docs/value-flow.md`, the skill, the registry help, `SHARED_AGENTS_BLOCK.md` and `COMMANDS.md`, and the broadened limit below; behavior unchanged |
| 2. The help's "and the rest array, through a spread step" reads as the container and implies a spread step for later ordinary arguments | addressed: "plus the rest elements …; a spread's own values first pass a spread step"; the skill's "plus the rest array" became "plus the rest elements"; reference regenerated |
| 3. The fixture-projection test was never seen failing | addressed: one run against the V3g baseline, above |

The bytes after these changes were checked, not re-reviewed.

## Limits

- Context-, index- and length-insensitive. After the first spread, every
  value may reach every later parameter, even where a tuple type or an
  empty array fixes the position at runtime; types never narrow it.
- Only an ordinary call's spread of an `array_literal` or `rest` origin is
  modeled. Strings, other objects, functions, primitives and unknown values
  are located effects at the spread. Array-literal spreads, `new` and
  dynamic `import()` spreads, `for … of`, patterns, custom iterators,
  symbols, methods/`this`, constructors and async/generator functions stay
  deferred.
- An operand with no examined value holds nothing to iterate, so its
  iteration adds no effect at the spread: the result of an external call
  (`arr.slice()`, `arr.map(f)`) or an unexamined global binding. Its
  uncertainty stays located at that call or identifier, whose effect still
  makes every answer partial, as the store rule treats such receivers
  (reviewer probe, confirmed on the V3h build: `one(...arr.slice())` reports
  `external_code` at the call and at `arr.slice()`, none at the spread).
- Not run: the full suite, the corpus, timing and footprint campaigns (none
  due). Only the authored fixtures were executed; no input project was.

## Owner acceptance

Candidate 2 was accepted at tree
`7b1bf0919ab8c57cb83cb15f4c4eab2c47c17dcd` on
2026-10-29T04:37:44.715Z. Candidate 1 passed blocking review. The subsequent
help and documentation changes passed checks without re-review; value-flow
implementation, test and fixture bytes did not change in that advice round.
The owner verified all fourteen published checked-file hashes and equality
to the accepted tree, including the test flagged as changed in the closing
report. This note postdates those checks. No commit, merge or release
occurred. V3i next adds ordinary tagged-template calls; full V3, C-N1 and
Capability F remain incomplete.
