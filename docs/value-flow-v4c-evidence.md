# Value flow V4c: async functions, `await` and resolution (2026-11-15)

[V4c](flow-plan.md#v4c-async-functions-await-and-resolution) moves rows 2
and 3 of [the uncertainty design](value-flow-uncertainty-design.md) (section
5) from V4b's interim deferrals to the resolution row of
[Part V](flow-design.md). Rejection routing stays with V4f: a thrown value
keeps its escape at the `throw`. A literal `import()`, `for await` and
`await using` keep their present rows (V4d, V4e). The work is uncommitted.
Review round one found six blocking problems and review round two two more,
fixed below ([Review rounds](#review-rounds)). Code round one is the first
submission; code rounds two and three answer review rounds one and two, and
code round four review round three's advice. The
binaries of each round are named below.

## What moved

| File | Change |
| --- | --- |
| `graph.rs` | `Allocation::AsyncResult` (`Promise.prototype`, then `Object.prototype`); `Resolution` records (`Resolve::Await`, `Resolve::Return`) with `StepAt::Resolution`; the `await` step; `resolution_slot`, read-only storage that escape links outward only; possible-key bits `KEY_THEN` and `KEY_CONSTRUCTOR` (any string may spell either) |
| `facts.rs` | each async function or arrow gets one `async_result` origin at the function, whose resolution slot is its return slot; an async function's `return` (and an expression body) is a `Resolve::Return` site; an `await` other than `await import(…)` is a `Resolve::Await` site; `promise_member` classifies `Promise.prototype`'s members; row 6's interim object spread and row 31's misplaced private member record their literal in `any_key_literals`, whose unknown-key content only the `then` and `constructor` lookups count |
| `solve.rs` | `resolve`, `decide`, `nonstandard_promise`, `contribute`, `defer_resolution`; the probes count unknown-key stores through possible keys; R8a's lookup unknown of a probe is the site's deferral; an escaped or uncalled-exported async function hands out its `async_result` (`call_value`), and export reachability follows it |

**The operation** (`Solver::resolve`), per value arriving at a site's operand:
- an unknown makes the site a deferral with its reason, and the operand
  reaches it under that reason;
- a primitive resolves to itself, since only `Promise.prototype` has `then`
  (`unmodified_builtins`);
- any other object gets watched full reads, getters invoked, of the names its
  resolution consults: `then`, except for an `async_result` under `await`
  (PromiseResolve never reads it, P19), and an `async_result`'s
  `constructor` (PromiseResolve compares it; the built-in `then` reads it and
  its `Symbol.species`, P31). The reads ignore the built-in terminus and
  count an escaped object's fields and unknown-key field (P39). Their
  receiver is the operand slot, so search follows the operand into a
  getter's `this` and into an R8a escape.

A value either read finds makes the site a deferral: one unknown per site and
reason (`unsupported_semantic_form` for a project candidate, the found
unknown's reason otherwise), into which only that value escapes, and which
the resolved value receives. A pair is decided when nothing else is pending,
so every candidate the program defines is found first. An `async_result` is
then standard only if its own lookups reach nothing before
`Promise.prototype` (`nonstandard_promise`): an own or possible unknown-key
definition of a consulted name, even one holding only implicit undefined
(which has no origin), a descriptor, or a prototype that a `__proto__` store
replaced with an object or `null` make the site a deferral; a store of
another primitive changes no prototype (Part V property-write row) and leaves
the promise standard. Otherwise the pair contributes the promise's
resolution slot (`await` step at an `await`, `return` step at a `return`),
or the value itself. A plain object whose `then` holds only undefined
resolves to itself, as at runtime. A candidate or definition that arrives
only after the decision, such as a `then` stored through another
resolution's value, adds the deferral beside the contribution, a sound
superset. Rounds depend on the program's resolution structure, not its
source order.

**Precision limits.**
- Escape is flow-insensitive. A value that escapes only through the promise
  it resolves, as the object an exported, uncalled async function returns
  does, counts as escaped at its own `return`, and that site becomes a
  deferral (the P39 rule). Two comparison requests and 11 target-member
  requests show it. At runtime external code cannot reach such a fresh
  object before its resolution, but this model cannot tell fresh objects
  from shared ones.
- A deferral lets its value escape. Stores on that value then become exits,
  and later lookups at the same or other sites may add `external_code`
  beside `unsupported_semantic_form` (the replaced-prototype and
  dictionary cases below).

## Tests

`tests/value_flow_async_modules.rs`, 20 cases. Each runs at ES2015 and at
ESNext with equal answers and the `source_semantics` assumption, keeps a
`complete` unrelated read, and queries the resolved values' sources and the
resolved operands' sinks:
- async functions and arrows: the call is the `async_result`, `--returns` the
  resolution slot;
- `return g()` resolving through to `await f()`, and `await h()` of a plain
  function returning a promise;
- `await` of non-thenables (an object, an array, a function, a number);
- an in-universe thenable beside a plain object in one operand: only the
  thenable escapes, and the object resolves to itself;
- P19: own `then` under `await` (precise, also P42's ES2015 case), under
  async `return` (deferral), and an own `constructor` (external `Object`, and
  a project class);
- P31's species getter under async `return`;
- P39 under `return` and under `await`;
- a `then` defined after the `await`, a `constructor` after the `return`, and
  a `then` that arrives through another resolution (replay);
- an index-filled array resolving to itself, and a store under a computed
  string key making `await` a deferral;
- review round one: a `then` getter returning undefined (its `this` and the
  resolution), an own `constructor` or `then` holding undefined, a promise
  whose prototype became `{ then }`, `null` or `{ k: 1 }`, unknown operands
  under `await` and `return` and an external call's value, and object spread
  copies of a thenable;
- review round two: a `__proto__` store of `0` or `"s"` that leaves a
  promise standard, and a spread-argument iteration of an array whose
  prototype is a spread copy, which keeps the baseline's answer (no
  `async`, no `await`);
- review advice: a misplaced private member `{ #then: f }`, whose object a
  plain `o.then` read already reports as possibly holding the row-31 unknown
  under any key; both resolutions are now deferrals. It failed on code round
  three (`vrun-5c4a1e35`).

Red runs:
- The first 11 cases failed on the pre-change code (`vrun-7c592fb9`). The
  thenable case gained its mixed operand before that run, because on the
  first run (`vrun-8d128aa8`) its precise answer matched the interim one.
  The possible-keys case's array part is partial on the baseline binary
  (`.cc/temp/v4c/red-possible-keys.txt`).
- Review round one's cases on code round one (`vrun-f09b66be`): four fail there
  for their own reason, the getter, the own `constructor`, the unknown
  operand and the spread copy. The prototype case failed there on its
  `then` variant's reason list; its `null` variant, which round one answered
  `complete`, is in `.cc/temp/v4c/red-review-round1.txt`. The run's other
  three failures were assertions not yet finished: two `p selects nothing`
  (ambiguous with the unrelated read's field) and the replay case's
  `late --sinks` list, one entry short. In that run the added `--sinks`
  assertions of `q`, `o`, `local`, `late`, `pending`, `original`, `rows`
  and `dict` held: they guard escape destinations round one already
  reported. On the baseline binary each round-one case fails through its
  precise complement or the deferral's reason (`red-review-round1.txt`).
- Review round two's cases on code round two's binary (`round2-tsparse`,
  `.cc/temp/v4c/red-review-round2.txt`): `p.__proto__ = 0` gives `got`
  partial with 2 unknowns and `p --sinks` 4 unknowns, and the spread-argument
  program gives `plain --sinks` and `arr --sinks` partial with 3 unknowns
  each; the final code and the baseline answer `complete`.

Changed expectations, all from row 3's interim deferral to its answer:
- `tests/value_flow_located_deferrals.rs`: `an_await_is_a_deferral_at_its_site`
  and `an_async_function_is_ordinary_inside_and_its_call_value_is_its_deferral`,
  renamed `an_await_of_a_plain_object_is_that_object` and
  `…_its_call_value_is_its_async_result`;
- `tests/value_flow_heap.rs::deferred_function_families_keep_effects_when_functions_travel_through_fields`:
  the async half is the `async_result`, and awaiting it resolves to the
  receiver;
- `tests/value_flow_basics.rs`, which the plan's list missed: the async
  operation of `deferred_forms_include_unused_effects_and_callback_writes_as_located_unknowns`,
  `called` in `deferred_member_roots_and_type_alias_imports_cannot_look_complete`
  and `later --returns --sinks` in
  `returns_address_the_selected_callable_and_refuse_bindings_that_hold_functions`
  are now `complete`.

The `source_semantics` matrix is unchanged: an awaited plain object with an
own `then` is PromiseResolve's deferral at every target. Code round two's
spread fix (the spread's unknown as one of the copy's keys) changed a
spread-argument answer outside rows 2 and 3; code round three narrowed it,
and the final code changes no other answer (Comparisons).

**Shape** (`solve.rs`,
`a_chain_of_async_functions_each_awaiting_the_next_is_linear_work`): *n*
async functions, each awaiting the next, beside one external call. Its answer
at 64 is the leaf literal, `complete`; it failed on the pre-change code
(`.cc/temp/v4c/red-shape.txt`). Counts on the final code:

| *n* | Value inclusions | Total edges | Worklist steps | Watch replays |
| --- | --- | --- | --- | --- |
| 64 | 659 | 590 | 1,180 | 65 |
| 128 | 1,299 | 1,166 | 2,332 | 129 |
| 256 | 2,579 | 2,318 | 4,636 | 257 |

## Oracle

`fixtures/value-flow/async-await` (complete) and `async-return` share P19's
promise with an own `then`. Executed: `await p` yields `original`,
`return p` yields `replacement`. `async-await` also has a `then` getter on a
prototype that returns undefined: it receives `gt`, and `gt` resolves to
itself. `async-return` also covers an awaited thenable, P31's getter
receiving `ctor` as `this`, P39's `secret` supplied by `outside.js`, a
promise whose prototype was replaced (`swapped`) and an object spread copy of
the thenable (`value`). Each fixture ends with a top-level `await main()`,
because the runner prints observations once the entry module settles.

All 14 observed tags are credited, 7 by origin and 7 by the declared
deferral (`vrun-5a966e86`, again on the final bytes in `vrun-0da82cc5`). Against the same fixtures
(`.cc/scripts-v4c/oracle_baseline.mjs`):
- the baseline binary credits 3 of 14, by its interim deferrals at the same
  `await` (`oracle-baseline-r2.json`); round one's first fixtures had 1 of 10
  credited there (`fromThenable`), not none as round one reported;
- code round one's binary fails exactly the three review observations,
  `observedGetter`, `fromReplaced` and `fromCopy` (`oracle-round1-r2.json`).

## Comparisons

Baseline: the representation increment's final binaries (below). Every
differing request is classified by `.cc/scripts-v4c/classify.py`:
- **interim**: the baseline reports the row's interim deferral, the changed
  answer does not, and it gains a result or a V4c deferral; any other such
  request is listed as **hand review** (review advice);
- **stated**: the results are unchanged, and only a V4c deferral is added;
- **narrower**: only unknowns disappear, in a program with `async` or
  `await`.

| Comparison | Binaries | Requests | Identical | Differing |
| --- | --- | --- | --- | --- |
| V4b-5's comparator (`.cc/temp/v4c/comparison.test.mjs`, rebound, not strict) | debug | 3,144 | 3,130 | 3 interim row 3; 8 hand review, row 3; 2 stated row 3; 1 narrower |
| Sweep and private-name family (`family_compare.py`) | release | 27,004 | 27,004 | 0 |
| Target-member family (`FAMILY_ONLY=1`) | debug | 1,060 | 1,049 | 11 interim row 3 |

The three record files are byte-identical to round one's, so the round-one
fixes change none of their answers; the sweep's (`be4b9d3c…`) is also the
representation increment's.
- **Hand review (8), row 3.** `--returns --sinks` of an async function in
  `slot-identity` (by name and position) and in `slot-deferred-async-0` to
  `-5`: the interim unknown at the function is gone, and what remains is
  the exit where the promise, and its resolution slot with it, escapes, the
  uncalled export or the script-global declaration of `f`.
- **Stated (2).** `slot-identity`'s `export async function deferred()`,
  `--returns --sources` by name and position: the uncalled export hands out
  its promise, the returned literal escapes with it, and the `return`
  becomes a deferral (the first precision limit).
- **Narrower (1).** `slot-deferred-async-5`, `result --sinks`:
  `box[await "key"] = result` now has the literal key (row 2), so the store
  is exact and the R8a unknown of the dynamic store is gone.
- **Target-member (11).** An async method in a destructuring target escapes
  at its member deferral, and with it its promise and the returned value. The
  interim unknown at the method gives way to the member deferral at the same
  span and row 3's deferral at the `return`.

No request of any comparison fails with `Internal`.

## Review rounds

Review round one (fixed in code round two):

| Finding | Cause | Fix | Test, oracle |
| --- | --- | --- | --- |
| A `then` getter's `this` had no searchable path | the probe receiver was filled by `include`, with no edge from the operand | the probes' receiver is the operand slot; they are not registered under it, their first lookup is queued and their watches replay them | `a_then_getter_receives_…`; `async-await` `observedGetter` |
| An own `constructor` holding undefined looked standard | absence of arriving values was taken for the built-in | presence decides for an `async_result` (`nonstandard_promise`), at the decision and on replays after it | `an_own_constructor_or_then_holding_undefined_…` |
| Several cases queried one direction | — | `--sinks` of `q`, `o`, `late`, `p`, `pending`, `original`, `rows`, `dict` and `local` | the P19, P31, P39, late-definition, replay and possible-keys cases |
| A replaced prototype was standard | the probes ignore termini, so a chain ending at `Object.prototype` or `null` looked built-in | a prototype link makes an `async_result` nonstandard | `a_promise_whose_prototype_was_replaced_…`; `async-return` `fromReplaced` |
| An unknown operand reached no deferral | `defer_resolution` linked only real origins | the operand reaches the deferral under the unknown's reason | `an_unknown_operand_escapes_…` |
| A spread copy of a thenable resolved to itself | row 6 put the spread's unknown in the unknown-key field without a key | code round two made the unknown one of the copy's keys (row 37); code round three narrowed this (round two below) | `a_spread_copy_of_a_thenable_…`; `async-return` `fromCopy` |

Review round two (fixed in code round three):

| Finding | Cause | Fix | Test |
| --- | --- | --- | --- |
| `p.__proto__ = 0` made a promise nonstandard | `proto_setter` creates the link slot before filtering the value, and `nonstandard_promise` read the slot's existence | only a link holding a value, or a `null` prototype (`empty_chains`), counts; a prototype candidate visited after the decision also counts | `a_primitive_proto_store_leaves_a_promise_standard` |
| The spread-keys edge changed a spread-argument answer outside rows 2 and 3 (a program without `async` or `await`) | the copy's keys slot fed every protocol lookup, row 8's `Symbol.iterator` included | no keys edge; a spread copy's unknown-key content counts only in the `then` and `constructor` lookups (`Graph::spread_copies`, now `any_key_literals`); row 8 keeps the baseline answer until V4e | `a_spread_copy_keeps_row_6s_interim_answer_outside_resolution`, with the reviewer's program |

Review round three's advice (code round four): `{ #then: f }` resolved to the
literal although a plain `o.then` read reports the row-31 unknown, which the
object may hold under any key. The row-31 site now records its literal in
`any_key_literals` too, so `await o` and an async `return o` are deferrals
(`a_misplaced_private_member_may_hold_then_as_its_plain_read_does`). The
program is a syntax error in JavaScript, so no execution observes it.

## Corpus diagnostic

The six frozen C-V0 roots ran one at a time, the baseline and the changed
release binary back to back per root (`.cc/scripts-v4c/corpus-runs.sh`,
`.cc/temp/perf-investigation/profile-run.sh` at 600,000 ms, 14,000 MiB,
sampling 0; log `.cc/temp/v4c/corpus-diagnostic.txt`, reduced answers in
`.cc/temp/v4c/corpus-answers/`). The one-minute load average before each run
was 8.1 before the first run and 2.9 to 4.6 afterwards. Final (code round
four) binary:

| Root | Wall baseline / changed (s) | Peak baseline / changed (bytes) | Instructions, changed vs baseline | Outcome, results | Unknowns by reason |
| --- | --- | --- | --- | --- | --- |
| observe-target | 77.0 / 73.4 | 8,197,091,328 / 8,302,587,904 | +1.0% | complete, 3 | none |
| gateway-returns | 71.1 / 78.0 | 8,185,413,632 / 8,318,562,304 | +4.3% | complete, 10 | none |
| predicate-mode | 73.5 / 77.7 | 8,177,897,472 / 8,288,083,968 | +3.7% | partial, 0 | external_code 1 |
| factory-deps | 71.2 / 77.2 | 8,147,435,520 / 8,274,542,592 | +4.1% | complete, 7 | none |
| class-returns | 71.2 / 77.8 | 8,184,287,232 / 8,283,443,200 | +4.2% | partial, 34 | external_code 217, unsupported_semantic_form 3 |
| module-const | 75.1 / 82.4 | 8,197,406,720 / 8,290,336,768 | +5.4% | partial, 33 | external_code 217, unsupported_semantic_form 3 |

By message, the partial roots have the same counts on both binaries:
predicate-mode one "call may enter external or deferred runtime code";
class-returns and module-const 119 of that message, 76 "property lookup may
reach external code", 22 "property read of an external value" and 3
"destructuring is deferred".

Every answer is byte-identical to the baseline's, witness paths included,
and no root fails with `Internal`. No baseline answer reported an interim
`await` or async-function unknown, so none of these flows passes through
rows 2 or 3, and no difference needs a row. The changed binary retires 1.0
to 5.4% more instructions and peaks 93 to 133 MB higher, the cost of the
resolution sites and probes across the corpus's async functions. Code rounds
one to three gave the same answers (`corpus-diagnostic-round1.txt`, +2.0 to
4.8% and 33 to 235 MB; `-round2.txt`, +1.4 to 4.4% and 86 to 258 MB;
`-round3.txt`, +2.5 to 4.0% and 149 to 263 MB). This is a diagnostic, not a measurement against the 30 s and
2 GiB limits, and it makes no claim about them.

## Receipts

- Baseline: the representation increment's final bytes. The tree matched
  `.cc/temp/repr/final-inputs.sha256` (413 inputs) before the first edit, and
  `target/` held its binaries: debug
  `0a9dc6f6c205bc28c0de5d96ae8117fdd8863095bbbc65b59ca5146b89f364fe`,
  release `b36f5caed84f3c7920ab8d10f96b0465a489f0747fec0239fbbe70b08cd94edc`.
  Copies, the manifest, `src` and the documents are in `.cc/temp/v4c/`.
- Round one: debug `553c04ef…` (`round1-tsparse`), release `decfd3c8…`
  (`round1-release-tsparse`).
- Code round two: debug `7e207cf4…` (`round2-tsparse`), release `ca4d2fbc…`
  (`round2-release-tsparse`).
- Code round three: debug `4cc334ac…` (`round3-tsparse`), release
  `21c04172…` (`round3-release-tsparse`).
- Final (code round four): debug
  `cb3c6a3978631b4f597e8c999abb960cd9e81f883f05ea96d9df7b284d7a6f92`
  (`cargo build`), release
  `7ab35e66de36950fb78b4643b6df07b81643dfee6add1697892e3596a97a9862`
  (`storage-benchmark-build` `vrun-7151e808`). Manifest
  `.cc/temp/v4c/final-inputs.sha256` (the baseline's 413 inputs), SHA-256
  `665f128ad440ad6c07461d534e96ba23b67db7cace84d6d7a72dc69876ccc8a6`. It differs from the baseline in `cli/registry.rs` and the
  `facts.rs`, `graph.rs` and `solve.rs` of `value_flow`.
- Comparison records on the final binaries: `differential-1794790601240.jsonl`
  (3,144, debug, SHA-256 `60d91365…`), `family2-compare-r4.jsonl` (1,060,
  debug, `e526b640…`), `family-compare-r4.jsonl` (27,004, release,
  `be4b9d3c…`), each byte-identical to every earlier round's.
- Red: `vrun-7c592fb9` (async file, pre-change code), `vrun-f09b66be`
  (review round one's cases on code round one), `.cc/temp/v4c/red-shape.txt`,
  `red-possible-keys.txt`, `red-review-round1.txt`, `red-review-round2.txt`,
  `oracle-baseline-r2.json`, `oracle-round1-r2.json`, `vrun-f103d58c`
  (`cli_registry.rs` before the help text changed).
- Green on the final bytes: `tests/value_flow_async_modules.rs`
  `vrun-6b905f5b`; the 37 `tests/value_flow_*.rs` roots other than
  `value_flow_cli.rs` `vrun-3d77e9c4`; `value_flow_cli.rs` alone
  `vrun-6d9e5613`; `src/lib.rs` (every scaling shape, the producer-bytes and
  determinism tests) `vrun-da6da415`; `cli_registry.rs` `vrun-ab0b41ce`;
  `tools/value-flow-oracle.test.mjs` and
  `tools/value-flow-scoped-boundaries.test.mjs` (33 tests) `vrun-0da82cc5`;
  format `vrun-d3d59858`; lint, the determinism guard included,
  `vrun-8c4724e8`.
- Codex package: regenerated with `skill-sync plugin --from plugins/tsparse
  --to plugins/codex/tsparse --override`, not edited by hand; plugin version
  0.1.25. Code rounds two to four change no distribution surface.
