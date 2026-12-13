# Value flow V4e-1: object patterns, object rest and object spread

Evidence for the first part of V4e (`docs/flow-plan.md`, V4e): the object
half of rows 4 and 6 of `docs/value-flow-uncertainty-design.md` leaves its
interim deferral. Uncommitted. Owner answer `97fef2e6` (below) amends
acceptance criterion 8.

## What moved

- **Object patterns** in declarations, parameters (setter and rest
  parameters included) and assignments. Each element is a read of its key on
  the matched value through the ordinary property-read owner (`Pending` with
  `Name::Pattern`, spelled by `runtime_property_key_syntax` as an
  object-literal key is): shorthand, renamed, quoted, numeric and computed
  keys, nested patterns, getters called with the matched value, inherited
  properties. An assignment target may be a member, which receives a store.
  Owner: `destructure!` in `facts.rs` (ECMA-262 `BindingInitialization`,
  `DestructuringAssignmentEvaluation`, `KeyedBindingInitialization`).
- **Defaults** (`PatternDefault`, `Solver::finish_defaults`,
  `decide_default`, `may_be_undefined`). A default reaches its element only
  where the read may give `undefined`. Implicit `undefined` has no origin,
  so the default is left out only when every receiver is an allocation with
  a guaranteed own data definition of the exact key (no getter, collision,
  `delete` or escape), every value stored under the key is an object or a
  literal written there directly, and nothing is stored under an unknown
  key. A receiver is decided as it arrives, so a chain of defaults takes one
  pass; an end pass decides again for later changes. The `=` of an
  assignment-pattern default is no longer an ordinary assignment there.
- **Object rest**: a new `rest` origin (`Allocation::Object`) at the rest
  element, filled by `Copy` with the matched value's own properties other
  than the keys the pattern spells exactly.
- **Object spread** and a **JSX spread attribute**: `Copy` into the literal
  or props object. `Solver::copy`/`copy_key` (ECMA-262 `CopyDataProperties`)
  define own data per key (`Graph::define_key`), so an own `"__proto__"` key
  is a field (P42); getters are called with the source as receiver; an
  array's elements, the unknown-key field and the keys slot go to the copy's
  unknown-key field and keys slot; a JSON value gives itself and its
  unknown-key field, under any string key (its keys slot receives the
  value, row 38), beside the fields stores gave it (review round 1); a
  string's characters are `computed`; an unknown value
  gives its unknown. Own properties gained later are copied at their public
  change. `any_key_literals` no longer marks spreads: the copied `then` and
  `constructor` are real fields.
- **Row 31 at the element.** A private name as a pattern key is a deferral
  at the name, which the matched value escapes into and the target
  receives. A method or accessor in an assignment pattern keeps its deferral
  at the member, and the matched value now escapes into it too.
- **Kept interim.** An array pattern (also inside an object pattern, keyed at
  that array pattern), every array-pattern root, and the pattern of a
  `for … of`, `for … in` or `catch` head (V4e's second part and V4f), all with
  the old messages and steps. Selection code is unchanged.

## Answer changes

Every change is in a program with an object pattern, object rest or object
spread, and goes from the interim deferral to the row's answer or its stated
deferral.

| Test | Change |
| --- | --- |
| `value_flow_located_deferrals.rs` `an_array_pattern_is_a_deferral_and_an_object_pattern_reads_its_keys` (renamed) | declaration, parameter, assignment and member-target reads `complete`; the array pattern stays deferred |
| `…` `an_array_spread_is_a_deferral_and_an_object_spread_copies_own_properties` (renamed) | `copy.k` `complete`; array spread unchanged |
| `…` `a_jsx_spread_attribute_has_the_same_answer_at_every_target`, `react_jsx_with_a_project_import_source_calls_its_runtime` | spread attribute copies: `complete` |
| `…` `an_accessor_with_an_explicit_this_parameter_is_an_ordinary_accessor` | the setter's object pattern reads the stored value: `complete`, nothing |
| `…` `a_private_property_name_in_a_pattern_is_a_deferral_at_the_name` (renamed) | deferral moves from the pattern to `#r` (row 31) |
| `…` `lowered_constructs_answer_by_their_source_rows_at_every_target_and_helper_setting` | P42/P43 rows: `viaProto` `complete` empty, `proto` reaches both `"__proto__"` fields, `rest` is its `rest` origin, JSX `data` `complete`; the same at all six variants |
| `…` `a_method_or_accessor_in_an_assignment_target_is_a_deferral_at_the_member` | added: the matched value escapes at the member |
| `value_flow_conversions.rs` `destructuring_and_other_protocols_keep_their_effects` | the computed key's conversion of a script global is `external_code` at `[operand]`, not the pattern's deferral |
| `value_flow_async_modules.rs` `a_spread_copy_of_an_empty_object_leaves_an_array_iteration_standard` (renamed) | the copy has no `Symbol.iterator`: the spread argument's protocol is standard, `complete` |

The plan's "Tests that change" named only the first two; the others are
classified above. `a_spread_copy_of_a_thenable_may_hold_its_then` keeps its
answers (the copy now holds a real `then`); only its comment changed.

## Tests and shapes

- `tests/value_flow_patterns.rs` (new), nine cases at ES2015 and ESNext,
  both directions, each failing on the baseline for its own reason
  (`.cc/temp/v4e1/red-baseline-patterns.txt`): element kinds in the three
  forms; getters and inherited getters; defaults that do and do not apply
  (also for parameters, assignments and nested defaults); rest excluding
  named and inherited keys; spread with an own `"__proto__"` key, a getter,
  array elements and a later store; P39 spread and rest of an escaped
  object, both directions; a spread and a rest of a JSON value whose `then`
  a store set, awaited (review round 1); an array pattern inside an object pattern (the deferral case,
  beside `complete` answers); a JSX spread attribute.
- `nested_object_patterns_are_linear_work_and_read_their_leaf` (`solve.rs`):
  one pattern nested *n* deep with a default and a rest per level, and a
  second whose defaults apply in a chain. Depths 32 / 64 / 128 (256 exceeds
  the parser's 1,024-level nesting limit): inclusions 632 / 1,240 / 2,456,
  edges 630 / 1,238 / 2,454, worklist steps 1,803 / 3,563 / 7,083, watch
  replays 198 / 390 / 774. Both leaves are `complete`.
- `external_results_read_through_a_destructuring_helper_are_recorded`
  (`solve.rs`, recorded, not asserted linear; owner answer `97fef2e6`): *n*
  external calls whose results pass one helper that destructures them, read
  through a pattern by *n* callers. At 64 / 128 / 256: inclusions 21,962 /
  84,874 / 333,578, worklist steps 26,386 / 101,906 / 400,402, edges 970 /
  1,930 / 3,850. Inclusions and steps grow as *n*²: each call site is its own
  unknown value, and every caller holds all *n*. The marker run must assert
  this shape linear.
- `a_self_spreading_accumulator_is_recorded` (`solve.rs`, recorded, not
  asserted linear; review round 1 advice): one binding rebuilt *n* times as
  `{ ...acc, kI: … }`. The binding holds every copy (flow insensitive), so
  each copy copies every key of every copy. At 8 / 16 / 32: inclusions 333 /
  1,173 / 4,389 (*n*², the answer's size), edges 797 / 5,045 / 36,197 and
  worklist steps 2,651 / 17,387 / 126,155 (about *n*³). No unknown is
  involved, so the marker run does not bound it; V7's representation and
  budget work owns it, and V4e-2 should not widen it before then. The
  reviewer measured 246 G instructions and 42 s at 256 statements on
  candidate 2's release bytes.

## Oracle

`fixtures/value-flow/object-patterns` (registered in
`tools/value-flow-oracle.test.mjs`): 20 slots, 18 observed tags (16 by
origin, 2 by the declared unknown at `store(escaped)`), 2 untagged
`undefined`, 20 static rows equal to the authored projection. On the
baseline: 18 runtime and 36 static failures
(`.cc/temp/v4e1/oracle-red-baseline.json`).

## Comparisons

Baseline: V4d's final bytes, debug `6df742c7…`, release `a0e5b50b…`
(`.cc/temp/v4e1/baseline-binaries.sha256`). Scripts in `.cc/scripts-v4e1/`.

- **Strict comparison** (`strict-compare.mjs`): V4c's 3,144 requests,
  replayed from V4d's final comparator records, whose `after` side is
  `6df742c7…`; only the changed binary runs. Candidate 1 (debug
  `0f0fd835…`) and the final candidate: 3,144 identical, none `Internal`.
- **Token differential** (`token-differential.mjs`, V4d's with the V4e-1
  family test). Candidate 1. V4d's sample (4,609 tokens of 2,329 programs,
  9,218 requests), baseline side V4d's fixed records of `6df742c7…`: 9,194
  identical, 24 differ, all in programs with an object pattern or spread
  (three are parenthesized assignment patterns the family regex missed). All
  24 go from the interim deferral to the row's answer; 19 become `complete`,
  and five stay partial with other rows' unknowns only (the deferral at a
  private key `#r`, the computed key's conversion of a script global, a
  rejected parameter property, and two programs' decorator and
  unrepresentable-name unknowns). The direction check finds V4d's
  same 20 tokens. New sample (the 16 programs `value_flow_patterns.rs`
  builds and the oracle fixture, every third token, 744 requests, baseline
  side run once, 15 s): 387 identical, 357 differ (315 partial to complete,
  22 partial to partial with the interim unknown removed or moved to the
  inner array pattern, 20 complete to complete where a rest binding's sinks
  lose a read the baseline reached only through the interim unknown).
  Candidate 2 changed the three method-member programs from candidate 1's
  `complete` to partial at the member's deferral (checked directly).
- No answer changed outside these programs, and none failed with `Internal`.

## Corpus diagnostic (owner answer `97fef2e6`)

Candidate 2, release `cb193977…`, root `module-const` only, deadline
600,000 ms, memory 14,000 MiB (`.cc/scripts-v4e1/corpus-one.sh`, the
post-acceptance script with a root filter; logs in `.cc/temp/v4e1/corpus/`):

| | V4d accepted (`a0e5b50b…`) | V4e-1 candidate 2 |
| --- | --- | --- |
| outcome | partial answer | `SemanticDeadline` at 600 s |
| wall | 211 s | 601 s (stopped) |
| instructions retired | 426 G (whole request) | 2,311 G (not finished) |
| peak memory footprint | 8.3 GB | 13.7 GB |

The other five roots were not run, by that answer. No claim is made about
the 30 s or 2 GiB limits.

**Cause.** A temporary instrumented build (removed; logs
`.cc/temp/v4e1/diag-*.err`, a 150 s profile in `corpus/`) shows at 180 s
14.0 M value inclusions, 5.8 M of them distinct unknown identities. Single
`external_code` unknowns at external call sites, mostly in test files, are
held by 18,000 to 970,000 slots each; pattern reads carry them past where
row 4's deferral stopped them, for example into every expression of the
shared `stableStringify`, which holds about 12,300 values each. With copies
turned off the run still exceeds the accepted bytes' whole-request work in
180 s, so pattern reads alone cause it. Design section 6 ("Totals") bounds a
slot by one unknown marker per reason; the solver carries each unknown site
as its own value outside the escape hubs, so cost grows as unknown sites ×
slots. The first recorded shape above reproduces it. The accumulator's
cubic copy work is a second, separate cost; this diagnostic did not measure
how much of the corpus run it accounts for.

## Review round 1

Blocking findings, all fixed:
- A spread or rest of a JSON value lost the keys a resolution reads: the
  copy received the value and its unknown-key field but neither the fields
  stores gave it nor any key information, so `await { ...data }` after
  `data.then = …` answered `complete` where execution calls `then`.
  `Solver::copy` now also gives the copy's keys slot the JSON value (any
  string key, row 38) and copies its own fields, keys and later changes as
  for any allocation; both forms are the deferral at the `await` (new test
  `a_copy_of_a_json_value_may_hold_any_key_a_resolution_reads`, which fails
  on candidate 2 with `complete`).
- Surfaces still called object destructuring and object spread deferred:
  `docs/value-flow.md` (the resolution bullet on spread copies and four
  carried sentences), the help text and `docs/cli-reference.md`,
  `COMMANDS.md`, `SHARED_AGENTS_BLOCK.md` (the deferred-forms list, the
  setter parameter, two staged-protocol sentences) and `SKILL.md`; each now
  says array destructuring, and the Codex package was regenerated.
- The P39 case now asserts `--sinks` of the escaped object and its field
  (partial at `retain(escaped)`, reaching the spread's and the pattern's
  reads).

Advice: the self-spreading accumulator is recorded (above); the default
rule's wording in `docs/value-flow.md` now says "nothing is stored under an
unknown key"; `Solver::copy_key` still composes the own-candidate step by
hand (descriptor backing, getter, colliding data, field read, the same
predicates as the lookup's field-load branch), left as is.

## Receipts

Final candidate (review round 1), debug `c89e9a07…`
(`.cc/temp/v4e1/r1-tsparse`), after the last source edit; binder and parser
code unchanged, so no whole suite: format `vrun-76aeff2d`, lint (with the
determinism guard) `vrun-2620f258`; every `tests/value_flow_*.rs` root but
the CLI's, `value_flow_patterns.rs` included, `vrun-4d93669a`;
`tests/value_flow_cli.rs` `vrun-b9ae643d`; the library root with
`tests/cli_registry.rs` `vrun-25f06c3c`; the runtime oracle
`tools/value-flow-oracle.test.mjs` `vrun-fffd708b` (its binary-absence test
counts one more skipped test); the strict comparison on these bytes, 3,144
of 3,144 identical, none `Internal` (`.cc/temp/v4e1/strict-r1.json`).
First-candidate evidence: the token differential on candidate 1 (debug
`0f0fd835…`), the release build and the corpus diagnostic on candidate 2
(release `cb193977…`). Candidate 2 added the method-member escape; the
round-1 candidate adds the JSON copy's keys and fields and two tests. The
JSON change touches only copies of JSON values, which no program of the
token differential's sample spreads, so its first-candidate records stand.

## Limits

- Array patterns, array spreads, iteration, `using` and `catch` are V4e's
  second and third parts and V4f.
- Copies include non-enumerable own properties (a function's `prototype`)
  and exclude only exactly spelled keys: supersets.
- The default decision is conservative: a value read from a variable or a
  call, or a key stored after the literal, applies the default.
- `finish_defaults`' end pass repeats only for defaults whose condition
  changes late (a store, `delete`, escape or descriptor after arrival).
