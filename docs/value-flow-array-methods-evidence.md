# Value flow V4h-1: summaries of built-in array methods

Evidence for increment V4h-1 (`docs/flow-plan.md`, V4h; charter decision
"Order of feature work", item 1): calls of the built-in array methods the
reference corpus calls most, on arrays the project created, carry values
instead of ending in an `external_code` unknown. Uncommitted. Pre-change
binary: `.cc/temp/perf-investigation/v4e2-accepted-release-tsparse`
(`0a80faf6…`, commit `963eecb`; `HEAD` adds documents only), byte-identical
to V4e-2's final `.cc/temp/v4e2/c8-release-tsparse`. Scripts in
`.cc/scripts-v4h1/`, outputs in `.cc/temp/v4h1/`, corpus runs under
`.cc/temp/perf-investigation/v4h1-*`.

Four candidates. The first (`c1`) answered a selection of the method's own
read (`xs.map` in `xs.map(f)`) `complete` with nothing, found in its token
differential. The second (`c2`, the one review round 1 read) gave a
summarized call a callee slot of its own, so that read yields the built-in
terminus again, but its read's slot no longer stood for the callee in
`--sinks`, so the same read on any other receiver turned `complete` (review
round 1, below). The third (`c3`) fixed that; the every-token comparison
found that its terminus edge changed one witness, and the final candidate
(`c4`) fixes that and is the one every check, comparison and final
measurement below ran on. First-candidate-only evidence (the census, the
first corpus run) is marked `c1`.

## The census (`module-const`)

A throwaway build (`census-patch.py`, `census-release-tsparse`,
`e15f368e…`) records, after solving the `module-const` request (facts cover
the whole project), every lookup that reached a built-in member at the read
that is a method call's callee (a call whose callee slot is an exact-key
read's value and whose receiver is that read's receiver), with the receiver
whose lookup it was (`census.tsv`, `05bb42d8…`; `census-table.py`). Calls
per method name and receiver kind in the corpus's production code (under
`src/`, not a test, spec, story or test-utility file); a call counts once
under each kind of receiver that reached it. "Project array" is an
`array_literal` or array `rest` origin.

| Method | Calls | Project array | Template array | JSON | Other allocation | Primitive | Unknown |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `push` | 2,094 | 1,934 | 0 | 0 | 0 | 0 | 254 |
| `map` | 2,710 | 872 | 0 | 0 | 0 | 0 | 2,408 |
| `filter` | 1,193 | 451 | 0 | 0 | 0 | 0 | 1,021 |
| `join` | 1,302 | 428 | 0 | 0 | 0 | 0 | 916 |
| `find` | 613 | 196 | 0 | 0 | 0 | 0 | 563 |
| `includes` | 386 | 182 | 0 | 0 | 0 | 22 | 278 |
| `some` | 433 | 161 | 0 | 0 | 0 | 0 | 376 |
| `flatMap` | 268 | 110 | 0 | 0 | 0 | 0 | 226 |
| `forEach` | 111 | 65 | 0 | 0 | 0 | 0 | 105 |
| `slice` | 500 | 57 | 0 | 0 | 0 | 99 | 464 |
| `every` | 65 | 23 | 0 | 0 | 0 | 0 | 56 |
| `indexOf` | 85 | 17 | 0 | 0 | 0 | 25 | 72 |
| `flat` | 6 | 2 | 0 | 0 | 0 | 0 | 4 |
| `concat` | 7 | 0 | 0 | 0 | 0 | 0 | 7 |

**The list implemented** is the scope's methods with project-array
receivers: all of them except `concat`, whose 7 production calls (and 10
elsewhere) are `Buffer.concat` and other external receivers. `flat` (2
calls) is the least frequent method in the list. **Methods outside the list
with more project-array calls than `flat`:** `sort` 163, `at` 21, `shift`
20, `entries` 20, `splice` 19, `pop` 19, `reduce` 19, `findIndex` 14,
`reverse` 14, `unshift` 7, `findLast` 5, `findLastIndex` 3, and the
implicit conversion calls `toString` 22 and `valueOf` 20 (hook calls a
conversion makes, not written calls). They are not summarized here: the
scope lists the methods, and the mutating ones among them (`sort`, `shift`,
`splice`, `pop`, `reverse`, `unshift`) are named for the run owner's
decision. `sort` stands out: 163 calls, 159 of them on project arrays
only.

Receivers mix often: of the production calls with a project-array receiver,
`map` has 302 whose receivers are only project arrays and 570 with another
kind beside them (almost always an unknown, as in `(props.items ?? [])`),
`filter` 172 and 279, `find` 50 and 146, `push` 1,840 and 94. The whole
census, test files included, is in `census-table.txt`.

## What is modeled

One owner, `src/project/semantic/value_flow/solve/array_methods.rs`: its
table maps a receiver kind (`Receiver::Array`: an `array_literal`, an array
`rest` or an `array_method_result`; template strings arrays and JSON values
are not) and a method name to a summary, each taken from its ECMA-262
definition, named in the table's doc comment:

| Method | ECMA-262 | Summary |
| --- | --- | --- |
| `push` | `Array.prototype.push` | every argument, and every value a spread argument's iteration yields, joins the receiver's elements (`elements_store`); value a `computed` number |
| `map` | `Array.prototype.map` | callback called; value a new array of its returns |
| `flatMap` | `Array.prototype.flatMap`, `FlattenIntoArray` | callback called; value a new array of its returns flattened one level |
| `filter` | `Array.prototype.filter` | callback called; value a new array of the receiver's elements |
| `find` | `Array.prototype.find` | callback called; value one of the elements |
| `forEach` | `Array.prototype.forEach` | callback called; value `undefined`, no origin |
| `some`, `every` | `Array.prototype.some`, `.every` | callback called; value a `computed` boolean |
| `slice` | `Array.prototype.slice` | a new array of the elements |
| `flat` | `Array.prototype.flat`, `FlattenIntoArray` | without arguments: a new array of the elements flattened one level; `flat(d)` is not summarized (the depth is not evaluated) |
| `includes`, `indexOf`, `join` | `.includes`, `.indexOf`, `.join` | a `computed` boolean, number or string; nothing flows, nothing escapes |

- **Where the call decides.** `ArrayMethods::new`, first in
  `Solver::new`, finds the method calls whose callee is an exact-key read of
  a listed name with the call's receiver as its receiver, and whose argument
  shape fits (a callback and its `thisArg` are not spreads; `flat` has no
  argument), and gives each a callee slot of its own: the read's results
  reach it and, through it, the read's slot. Once solved, the read's slot
  takes every relation leaving the callee (`ArrayMethods::finish`, through
  `Graph::copy_outgoing`, as a selection's view does), so `--sinks` of the
  read answers as when the read's slot was the callee. When a lookup of such a read on a receiver
  that is itself the candidate reaches `Array.prototype` (`Solver::access`'s
  terminus branch), it asks `Solver::summarize`: for a project array the
  summary is applied for that receiver and the terminus reaches the read's
  slot only (through one node made after the callee's edge, so that a
  search from the read meets the callee's unknowns first, as it did); for every other receiver the terminus reaches the callee too
  (`Solver::builtin`), and the call enters external code as before. No
  other code knows which methods are summarized; `Solver::arrived` only
  runs the one-level flattening (`Table::Flattened`).
- **Callbacks through the call machinery.** A callback method makes one
  `Call` record per method call, registered with `Solver::register_call`
  like an implicit `super(…)`: callee the first argument, receiver the
  `thisArg` argument (none: a free call's receiver), arguments the
  receivers' elements, a `computed` numeric index and the receivers
  (`Filter::Origin` per array), value the callback's return. `dispatch`
  binds parameters, rest parameters, `arguments`, `this` and `async`
  results; a value that is no project function enters external code there
  (`enter_unknown`), as a call to an unknown does.
- **Spread arguments** reach `push` through their slots, which already hold
  what their iteration yields (the iteration row, `Solver::iterate`).
- **New arrays** are one `array_method_result` origin
  (`Allocation::Array`) per call site, so a chain follows each and a later
  `push` into one is summarized too.
- **Mixed receivers.** A receiver slot holding a project array and another
  value gets the summary for the array and today's external entry for the
  call, whose receiver slot escapes as a whole, arrays included (the
  external entry is per call, and an unknown receiver's read already puts an
  unknown in the callee).
- **The value cap** applies unchanged.

## Tests

`tests/value_flow_array_methods.rs` (new, 8 cases, ESNext, each program with
an unrelated read asserted `complete` in both directions):

| Case | Pins |
| --- | --- |
| `push_adds_each_argument_and_each_spread_element_to_the_receivers_elements` | `xs.push(b, ...more)`: an element read and a `for … of` hold all three; the value is `computed`; nothing escapes (`xs`, `b`, `c`, `more` sinks `complete`) |
| `an_array_filled_by_push_in_a_loop_is_read_later` | `rows.push({ wrapped: each })` in a loop, read later by index and by `for … of`; a rest parameter's loop pushing into a local array that is returned |
| `a_callback_given_as_an_arrow_a_function_reference_or_a_method_reference_with_this_arg_is_called` | `map` with an arrow, a function reference receiving element, index (`computed`) and receiver, a method reference with `thisArg` (`this` is the `thisArg`), an `async` callback (its `async_result`); the result is an `array_method_result`; selecting the read `xs.map` still answers the built-in terminus |
| `every_summarized_method_carries_the_values_its_definition_carries` | `filter`, `find`, `forEach` (no value), `some`, `every`, `flatMap` (one level, and a plain return), `slice`, `flat()`, `includes`, `indexOf`, `join`; nothing escapes |
| `a_chain_of_methods_follows_each_new_array` | `xs.filter(f).map(g)`, `xs.slice().filter(f).slice()`, a `push` into a `filter` result read by `find` |
| `a_receiver_that_is_not_a_project_array_or_a_callback_that_is_not_a_project_function_keeps_todays_answer` | an external array's `map`, a string's `slice`, a slot mixing a project array and an external array (summary beside the call's unknown), an ambient callback (`ts.map(transform)`: today's unknowns, the elements escape); `--sinks` and `--sources` of the read `external.map` and `mixed.map` keep the external read's unknown at the read (review round 1) |
| `a_summarized_name_read_on_any_other_receiver_keeps_its_unknown_in_both_directions` | review round 1: the reads `ext.find`, `ext.items.find`, `"a,b".slice(1).indexOf`, `set.forEach`, `m.forEach`, `Object.keys(a).map` and an awaited external array's `threads.map` (the shape of `src/lib/notepads/service.ts:792`) answer `partial` with `external_code` unknowns in both directions; a string literal's `slice` read keeps `--sources` partial at the built-in member and `--sinks` `complete` with nothing, as before |
| `a_method_that_is_not_summarized_or_a_method_read_that_is_not_called_keeps_todays_answer` | `xs.sort()` stays external and the receiver escapes; `const m = ys.map; m.call(…)` stays external; an own function stored under `find` is called beside the summary with the array as `this`, and the read's `--sinks` reach that call |

Red: on `HEAD`'s source the file as it stood before review round 1, seven
cases, fails six and passes the guard
`a_method_that_is_not_summarized_or_a_method_read_that_is_not_called_keeps_todays_answer`
(`red-final.txt`, `red-final.sh`), each at the old external
boundary (for example `fromXs: partial … external_code main.ts:7
xs.push(b, ...more)`). The read-selection assertion fails on `c1`, which
answered `complete` with nothing (`read-selection.txt`: the pre-change,
`c1` and final binaries on `read-probe/`). Review round 1's assertions and
the new case fail on `c2`'s behavior: of the eight cases, those two fail and
six pass (`red-round1-c2src.txt`: the post-solve
copy removed and `c2`'s `Filter::Callables` back-edge restored; first at
`external.map: [] left: Complete right: Partial`, `red-round1.txt`). The
own-function `invoked` assertion failed on `c2` with its back-edge removed
(`red-callables-edge.txt`); in `c4` the post-solve copy carries it.

Library (`solve.rs`): `arrivals_do_flattening_work` (the registry's table
test for `Table::Flattened`). **Scaling** (counted work, asserted linear at
32, 64 and 128 by `linear_pattern_work`; no escape link, no watch replay;
both fail on `HEAD` at "no escape", `red-scaling.txt`):

| Shape | Inclusions | Edges | Worklist steps |
| --- | --- | --- | --- |
| `pushes_into_one_array_then_a_map_are_linear_work`: *n* pushes of distinct objects into one array, one `map`, a `flatMap`-`filter` chain of its result, a loop | 541 / 1,021 / 1,981 | 253 / 445 / 829 | 686 / 1,294 / 2,510 |
| `a_chain_of_maps_is_linear_work`: *n* `map` calls, each on the previous result | 464 / 912 / 1,808 | 427 / 843 / 1,675 | 533 / 1,045 / 2,069 |

Their answers at 32 are asserted: the `map` result's element is the one
wrapper literal, the chain's end is the first literal, the loop yields all
32 objects.

**Oracle:** `fixtures/value-flow/array-methods`, registered in
`tools/value-flow-oracle.test.mjs` (skip count 30 → 31): 19 slots, 19
observed tags (18 by origin, 1 by the declared unknown at the external
callback's call, `fromOutside`), 19 static rows; every summarized method
executed. On the pre-change binary: 17 runtime and 35 static failures
(`oracle-red-baseline.txt`).

**Existing tests that change** (the only root of 41 that failed):

| Test (old name → new) | Old | New |
| --- | --- | --- |
| `value_flow_arrays.rs` `calling_a_built_in_method_is_an_external_call_whose_effects_stay_unknown` → `a_summarized_array_method_carries_values_and_another_built_in_call_stays_external` | `read` (after `arr.push(v)`) `--sources` and `v --sinks`: partial at `arr.push(v)` | `read` `complete` with `v`; `v --sinks` `complete`; an `unshift` beside it keeps the old answer |

`tests/cli_registry.rs` adds help assertions for the new sentences. Every
other expected value is unchanged.

## Differences against the pre-change binary

**The family script** (`methods.mjs`): a program is its configuration's
directory; every source file under it (not under `node_modules`, not a
declaration file) is parsed with tsparse's own JSON AST, and the program is
in the family if any tree holds a `CallExpression` whose callee, after
parentheses, `!`, `as`, `satisfies` and `<T>`, is a property access named,
or an element access with a string-literal key spelling, one of the
summarized names. Only such a call can reach a summary (`ArrayMethods::new`
takes only method calls with an exact-key callee read). A file that does not
parse puts its program in the family (7 programs). 18 of the 2,517 programs
are in it; a plain text search finds one more that only reads, never calls,
such a name (`arr["every"] = own`). `classify.mjs` decides each differing
request's kind: *modeled* when the pre-change answer has an `external_code`
unknown at a summarized call site (a location whose text is such a call)
that the candidate lacks, or the candidate has an origin, destination or
step there that the pre-change answer lacks; *full* when the candidate adds
a `too_many_values` unknown; *other* is read by hand.

| Set | Requests | In family | Identical | Differ | Newly summarized | Full slot | Correction | Outside the family | `Internal` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| strict (`compare-pre.mjs`, both binaries run) | 3,144 | 6 | 3,144 | 0 | 0 | 0 | 0 | 0 | 0 |
| token v4d-1 | 4,610 | 70 | 4,610 | 0 | 0 | 0 | 0 | 0 | 0 |
| token v4d-2 | 4,608 | 24 | 4,607 | 1 | 1 | 0 | 0 | 0 | 0 |
| token v4e1 | 744 | 0 | 744 | 0 | 0 | 0 | 0 | 0 | 0 |
| token v4e2 | 576 | 0 | 576 | 0 | 0 | 0 | 0 | 0 | 0 |
| new V4h-1 sample, every token | 1,502 | 1,502 | 902 | 600 | 600 | 0 | 0 | 0 | 0 |

Final candidate (`c4-release-tsparse`, `2033fc24…`, built in the worktree:
a binary built in a scratch copy finds the TypeScript library under its own
`vendor`, which changes library paths in answers). The strict set ran with
`fixtures/value-flow/auto-accessors-replacement-define` restored from
`d7e7067^` and removed afterwards. The pre-change side of the four earlier
token parts is V4e-2's final records (`.cc/temp/v4e2/token-cand-c8-*.jsonl`,
from the identical binary); the new sample (`token-programs.py`,
`token-differential.mjs sample … 1`, review round 1's advice) is the nine
programs of the new test file and the oracle fixture at every token, 751
tokens, run on both binaries (`token-pre-v4h1-all.jsonl`). Every request
whose program calls no summarized method name is byte-identical. In the
three keep-today programs 38 requests differ (`not_summarized` 22,
`other_receivers` 16, `other_reads` 0), and each selects a project array, a
value one holds, or a value a summary made (`ts.map(transform)`, the mixed
slot's callback, the own `find` beside the summary): none of the 600 is a
read on a receiver that is no project array.

- **Newly summarized:** 601 (1 in v4d-2, 600 in the new sample: 314
  `--sources`, 286 `--sinks`). 528 by the classifier's rule and 73 read by
  hand, each `--sinks` going from partial to `complete` in a program whose
  array the summaries now model, in three groups: 65 select a value a
  summarized call returns or receives, whose pre-change answer listed the
  read of an external value's element (`ys[0]` on the unknown `ys`) as a
  destination with its `external_code` unknown; the value is now a project
  array, whose element read is not a destination of the array itself (the
  rule V4e-2 recorded for a rest binding). 6 select a method read whose
  receiver became a project array (`xs.filter(keep).map`, `kept.push`,
  `kept.find`, …): before, a read on an external value with its unknown;
  now a built-in read on a project array, which nothing leaves. 2 select an
  `async` callback's parameter, which now holds the project element, whose
  async return resolves to it instead of deferring on an unknown. 532 go
  from partial to `complete`, 69 stay partial (mixed receivers, external
  callbacks, the built-in member of a read). Shown program (`.cc/temp/v4d/token-programs/b894a1ec8d0600d7/app.ts`):

  ```ts
  const v = {tag: "v"};
  const arr: any[] = [];
  arr.push(v);
  const read = arr[0];
  ```

  `--sinks` of `v`: before, partial, the unknown at `arr.push(v)`; after,
  `complete`, the elements of `arr` and `read`.
- **Full slot under the value cap:** 0 requests in these sets (the corpus
  root fills more slots, below).
- **Correction:** 0. (The first and second candidates' read answers were
  defects of those candidates, fixed in the final one.)

## Corpus (`module-const`)

Each run alone through `profile-run.sh` (600,000 ms, 14,000 MiB, sampling
0) by `run-mc.sh`, on release builds with a throwaway counting print
(`count-patch.py`); the pre-change tree is `HEAD` with the same print
(`precount-release-tsparse`, and `precount2` with the fuller print). Load
2.4 to 7 (not a quiet machine): compare instructions. `c2`'s runs are kept
for the record; the final candidate's (`c4`) were run paired with the
pre-change binary, alternating.

| | Pre-change (×3, then ×3 paired with `c4`) | First candidate `c1` | `c2` (×3) | Final `c4` (×3, paired) |
| --- | --- | --- | --- | --- |
| build | `62ea717a…`, `4415d619…` | `524f8a8b…` | `922faca7…` | `b6e8fa79…` |
| answer | recorded (partial, 36 results, 228 unknowns) | recorded | recorded | recorded |
| instructions retired | 321.2 / 321.2 / 321.7 G; 325.6 / 321.2 / 321.7 G | 370.5 G | 369.8 / 365.7 / 364.1 G | 365.6 / 365.9 / 366.4 G |
| user / sys | 53.6 / 7.6, 53.5 / 7.7, 52.4 / 7.5 s; 54.7 / 9.2, 54.2 / 7.7, 54.0 / 7.7 s | 71.9 / 11.5 s | 61.9 / 9.6, 61.0 / 8.3, 60.6 / 7.7 s | 62.0 / 8.4, 61.3 / 8.3, 61.4 / 8.4 s |
| wall | 46.7 / 46.6 / 45.2 s; 49.0 / 46.8 / 46.6 s | 68.3 s | 57.4 / 54.9 / 54.1 s | 55.6 / 54.8 / 54.9 s |
| peak footprint | 5,845 / 5,845 / 5,797 MB; 5,965 / 5,843 / 5,811 MB | 6,452 MB | 6,641 / 6,517 / 6,243 MB | 6,601 / 6,344 / 6,436 MB |
| full slots | 3,373 | 6,144 | 6,144 | 6,144 |
| summarized calls (an array receiver reached) | 0 | 12,445 | 12,445 | 12,445 |

Instructions stay within 400 G (+13 to +14% on `c4`). The final
candidate's paired peak rises are +636, +501 and +625 MB, under the 700 MB
stop line; `c2`'s runs ranged +398 to +796 MB (one run at load 7 over the
line), so the margin is small and run-to-run variation of the peak is
about ±150 MB. The whole request stays under the 4.5 GiB growth ceiling
(about 2.06 GB after load, so at most about 4.5 GB of growth at 6,601 MB,
against 4,832 MB). Wall time stays under 60 s on every final run.

**Where the cost is** (`precount2` and `c4count` paired, the fuller print;
`c2count2` gave the same counts but 23 k fewer nodes): edges 14.16 M →
16.65 M (+2.49 M, +17.6%), value inclusions 18.38 M → 23.00 M (+4.62 M,
+25%), inclusions in full slots 0.87 M → 1.59 M (full slots 3,373 → 6,144),
nodes 7.30 M → 7.50 M (+196 k: per call the callee slot, the terminus node and the summary's slots), call records 601,665 → 619,681 (+18,016,
the callbacks' calls). The summaries' own structures are small (per call a
few nodes and one call record); the growth is the values that now flow on
through the elements, callbacks and new arrays of 12,445 calls where they
used to stop at an external boundary, and the slots those values fill. The
answer is unchanged. The other five roots are the run owner's.

## Surfaces

`docs/value-flow.md` (a "Summarized array methods" passage beside the
built-in read rule), the `--value-flow` help in `src/cli/registry.rs` and the
regenerated `docs/cli-reference.md`, `COMMANDS.md`,
`plugins/tsparse/skills/tsparse/SKILL.md`, `SHARED_AGENTS_BLOCK.md` (the
operation's one-line summary and its array passage), `docs/agent-guide.md`
(a `--value-flow` row) and `plugins/tsparse/.claude-plugin/plugin.json`
(0.1.30, scope). The Codex package is regenerated by the pre-commit hook.
`docs/flow-design.md`: the built-in terminus rule gains "Built-in method
summaries (V4h-1)", and the passages that called built-in summaries
deferred say which are taken.

## Receipts

Final candidate `c4`, after the last source edit (`checks.sh c4`,
`checks-c4.log`), each passed: format `vrun-5a67c854`, lint `vrun-91c0cd71`,
the touched roots (`value_flow_array_methods`, `value_flow_arrays`,
`cli_registry`) `vrun-f261e4e4`, the library root `vrun-34da7a9f`, the other
40 `tests/value_flow_*.rs` roots `vrun-c80582c7` (6.9 min),
`tests/value_flow_cli.rs` alone `vrun-96fefaae`, the runtime oracle
`vrun-2e966347`. Strict comparison and classification on the final
candidate: `strict-c4.json`, `classify-c4.json`, families `methods.json`;
token records `token-cand-c4-*.jsonl`, `token-pre-v4h1-all.jsonl`; corpus
runs `v4h1-precount2-r1-{1,2,3}` and `v4h1-c4count-r1-{1,2,3}`. `c2`'s
checks (`checks-c2.log`), comparisons (`strict-c2.json`,
`classify-c2.json`, the every-third-token sample `token-pre-v4h1.jsonl`) and
corpus runs (`v4h1-c2-mc`, `-2`, `-3`, `v4h1-pre-mc`, `-2`, `-3`,
`v4h1-precount2-mc`, `v4h1-c2count2-mc`) are kept; `c3`'s comparison is
`classify-c3.json`.

First candidate: release build `vrun-2e1ff65b` (`c1-release-tsparse`,
`4d5ef0c7…`), strict comparison `strict-c1.json` (3,144 identical), token
differential `token-cand-c1-*.jsonl` with `classify-c1.json` (the same
shape as the final one but for the read-selection rows), census
`v4h1-census-mc` (334.4 G, recorded answer), first corpus run `v4h1-c1-mc`.
Red runs: `red-final.txt`, `red-scaling.txt`, `red-callables-edge.txt`,
`oracle-red-baseline.txt`.

## Review round 1

Blocking finding, fixed: `--sinks` of a summarized-name method read on a
receiver that is no project array (`external.map` with `external` ambient,
`mixed.map`, `ext.find`, `threads.map` on an awaited external array, …)
turned `complete` with nothing on `c2`. `c2` moved the read's results to
the call's own callee slot, and the only relation back from the read's slot
was a `Filter::Callables` edge, so the external read's unknown, exchanged
with the callee, was out of reach of a `--sinks` walk from the read. `c4`
drops that edge and, once solved, copies every relation leaving the callee
onto the read's slot (`ArrayMethods::finish`), so the read's `--sinks` are
the callee's for every receiver kind, and an own function under a
summarized name still gives the read its `invoked` sink. The every-token
comparison of `c3` then showed one more change on such a read: `--sources`
of `mixed.map` kept its unknown but lost that unknown's `escape` witness,
because the array receiver's terminus, at the same place, reached the
read's slot one level before the callee's unknowns. `c4` routes that
terminus through one node made after the callee's edge, and the answer is
byte-identical to the pre-change binary's. Tests: two assertions in the
keep-today case and the new case
`a_summarized_name_read_on_any_other_receiver_keeps_its_unknown_in_both_directions`,
both failing on `c2`'s behavior.

Advice taken: the V4h-1 sample now runs at every token (1,502 requests);
the iteration passages of `docs/value-flow.md` and `SKILL.md` name the
`array_method_result` among the arrays an iteration yields the elements of
(the iteration unknown's message, "other than an array literal or rest
array", is unchanged, since changing it changes answer bytes; the run
owner's call); the hand-read differences are described in their three
groups above.

Advice recorded, not changed (no production case found; each an extra
source or a lost source on rare code):

1. A primitive `thisArg` (`[0].map(function (this: number) { return this },
   7)[0]`): ordinary receiver dispatch drops the primitive and supplies its
   located `unsupported_semantic_form` unknown, so `7` is not a source.
2. An empty array's callback return (`const v = {}; [].map(() => v)[0]`):
   the callback is entered as soon as the receiver arrives, so `v` is an
   extra source of an element that is `undefined` at run time.
3. An ambient scalar through `flat()` (`declare const text: string;
   [text].flat()[0]`): `--sinks` of `text` omits `got`, because the forward
   search prunes the flattening's `Filter::Primitives` edge for a root that
   holds no value (its external value is recorded at its read), as V4e-2
   round 5 recorded for `Filter::Defined`.
