# Value flow V4e-2: array patterns, array rest and spread, and `for … of`

Evidence for the second part of V4e (`docs/flow-plan.md`, V4e, as re-scoped
by "Order and scope of the remaining V4 and V5 work"): the array half of
rows 4 and 6 and row 8's `for … of` leave their interim deferrals.
Uncommitted; this record is for the candidate after review round 5,
unchanged through review round 6 (below). Pre-change binary: V7g's accepted release
`.cc/temp/perf-investigation/v7g-accepted-release-tsparse` (`e02e29c8…`,
commit `6a77f71`; `HEAD` adds documents only). Scripts in
`.cc/scripts-v4e2/`, outputs in `.cc/temp/v4e2/`.

## What is modeled

Every form reads its operand through the iteration spread arguments already
use (`Iteration`, `Solver::iterate`, its `Symbol.iterator` protocol lookup
and its numeric read; ECMA-262 `GetIterator`, `IteratorStepValue`). That
rule is unchanged: an array literal or rest array yields its elements, a
JSON value yields itself and its unknown-key field, an escaped array or one
whose `Symbol.iterator` lookup may find project code or an unknown is a
deferral beside its elements, and any other operand is a located unknown
at the iteration (`external_code` for an external value, else the operand's
reason or `unsupported_semantic_form`), into which the operand escapes.

- **Array patterns** (`destructure!`'s array arm in `facts.rs`; ECMA-262
  `IteratorBindingInitialization`, `IteratorDestructuringAssignmentEvaluation`)
  in declarations, parameters (rest parameters included) and assignments,
  nested in array or object patterns, and in a `for … of` head. One
  iteration per pattern; every element receives its yields
  (index-insensitive). A hole binds nothing; a nested pattern destructures
  the yields; an assignment target may be a member, written only (marked
  write-only, so an array rest's member, whose `SpreadElement` parent
  TypeScript `accessKind` reads, neither loads its old value nor calls its
  getter): the target's own slot receives the yield and the store writes
  it, as for a `=` target (V3b), so selecting it answers what is assigned.
  The `=` of a
  default in an array assignment pattern assigns nothing itself
  (`modeled_assignment_pattern`, which now climbs array literals, spreads
  and a non-`await` `for … of` head).
- **Defaults** (`PatternDefault::element`, `Solver::may_yield_undefined`,
  `Graph::defines_index`, `Graph::array_literals`). A default reaches its
  element unless every value the operand holds is an array literal that
  always defines the element's position: one of its leading ordinary
  elements, before its first hole or spread (`ArrayLiteral::prefix`),
  written from a value that is never `undefined` (`Graph::never_undefined`,
  the one predicate object and array defaults share), no `delete`, no
  `length` store (`Graph::resized`, recorded at ArraySetLength) and no
  escape, every other value stored into its elements the literal's own
  (`ArrayLiteral::sources`: a later element or a spread, which writes a later
  position) or never `undefined`, and nothing stored under an unknown key.
  The iteration must also run only the standard array iterator: a
  deferral of the iteration for any reason (`defer_iteration` marks it in
  `iterations_deferred`) applies the default, while
  an unknown that a later element or spread yields does not, since it
  cannot reach the guaranteed position. The literal's own edges come first
  among its elements' incoming edges, in the order of its sources, so each
  edge is matched by position: a decision inspects each edge once
  (`Solver::default_work`). Decided as each operand value arrives; the end
  pass of `finish_defaults` decides again for later changes, as for object
  patterns.
- **An `undefined` element binds its default instead** (`Filter::Defined`
  on the edge from the yields, or from an object pattern's read when that
  pattern is reached through an array pattern or a `for … of` head, or
  to a defaulted element; ECMA-262
  `KeyedBindingInitialization`, `IteratorBindingInitialization`). A known
  `undefined` is a `computed` origin of class `Undefined` (`void e`,
  `Graph::is_undefined`). `Filter::DefinedPrimitives` is its intersection
  with `Primitives`, so that a search keeps exactly what both edges accept.
- **Array rest** (`[a, ...rest]`, `[...r] = …`): a new `rest` array
  (`Allocation::Array`) at the element, whose elements receive the yields.
- **Array spread** in an array literal (`[...xs, y]`): an iteration whose
  yields reach the literal's elements beside its ordinary elements.
- **`for … of`** (not `for await`, `modeled_for_of`): an iteration at the
  statement; each yield is the head's value. A declaration binds or
  destructures it (the declaration row now destructures the header value),
  an expression head is assigned or destructured (`destructure!` with
  assignment, which also handles a name with no examined binding, rows 5
  and 32).
- **An array pattern behind a default never iterates the `undefined` it
  replaces** (review rounds 4 and 5, one rule in one place:
  `Solver::iterates`, asked by `Solver::iterate` and by the element
  defaults' decision, does nothing for a known `undefined` at an iteration
  whose pattern has a default in front, `Iteration::defaulted`, which
  `destructure!` sets from a defaulted parameter, element or key; a
  pattern with no default in front, and call and array spreads and
  `for … of`, keep the iteration's located unknown). GetIterator of `undefined` throws a runtime-created
  TypeError (row 9), so wherever a default stands in front of an array
  pattern (a parameter, a binding element, an object key, an array
  element) the pattern iterates only what replaces the `undefined`:
  `function first([id]: number[] = [7])` called with `void 0`, and
  `{ ids: [id] = [7] }` over `{ ids: void 0 }`, iterate only `[7]`. It
  replaces round 3's object-key case.
- **Scope of the two shared fixes.** `destructure!` carries, per target,
  whether it is reached through a newly modeled form (an array pattern or a
  `for … of` head). Only there do a member target's routing and write-only
  mark and the `undefined` filter apply. A plain object pattern keeps
  V4e-1's answers, byte for byte: its member target's selection holds
  nothing (the later read sees the store), and a key whose value is
  `undefined` binds both it and the default. Tests pin both; both are
  recorded for a later increment.
- **Falls out for free, tested:** `for … of`, array patterns and array
  spreads over a JSON value give the JSON value (V4d left these deferred);
  over an escaped array they keep the elements beside the deferral.

## What stays deferred (today's treatment, asserted)

- `for await` (the deferral at the statement), the patterns of `for … in`
  and `catch` heads (row 4's interim deferral at the pattern,
  `header_declaration`), and a JSX child spread (`{...xs}`, its interim
  deferral).
- Every non-array operand: strings, `Map`s and other external values,
  objects with a project `Symbol.iterator`, generator objects. Each is the
  iteration rule's located unknown; for a string, a plain object and a
  generator call the reason and site equal the old `for … of` deferral's.
- `using` (V4e-3), `throw` and `catch` (V4f). Nothing new is modeled for
  these. A `using` or `await using` head of a `for … of` over an array keeps
  the declaration's deferral: each yield escapes into it, as a `using`
  initializer does (review round 1). Elements stay index-insensitive:
  tuples are not positional.

`docs/flow-design.md` is unchanged: its rows already describe these forms'
target treatment; the plan's re-scope table governs what this increment
covers (strings and project iterators stay deferred).

## Tests

`tests/value_flow_array_patterns.rs` (new, 13 cases, each at ES2015 and
ESNext, which must agree, with an unrelated `complete` read):

| Case | Pins |
| --- | --- |
| `an_array_pattern_element_receives_the_iterated_elements_in_declarations_parameters_and_assignments` | declaration, function and arrow parameter, assignment with a member target, both directions; `--at` on an array pattern's member target, an object pattern's nested in an array pattern, and an array rest's member (`[...state.items] = [1]`: only the `rest` array) answers what is assigned; an array rest's member getter is not called; a plain object pattern's member target keeps V4e-1's empty selection |
| `holes_bind_nothing_and_nested_array_and_object_patterns_destructure_each_yield` | hole; nested array and object patterns; an array pattern in an object pattern, in declarations and assignments |
| `a_default_applies_unless_every_iterated_array_defines_its_position` | defaults that apply (`[]`, short literal, empty argument, assignment, value from a variable, `length = 0`, `pop()`, nested, a position past a spread, a later store from a variable) and ones that cannot (`[{ kept: 1 }]`, a two-element literal at position 1, an argument literal, `["run", ...more]`, `[{ h: 1 }, , { h: 3 }]`, `["run2", ...later]` where `later` holds an external value) |
| `an_array_rest_element_is_a_new_array_of_the_iterated_elements` | `rest` origin, its elements, parameter, assignment and nested rests |
| `an_array_spread_adds_the_iterated_elements_to_the_literal` | `[...xs, ...ys, y]`, spread of a rest array |
| `for_of_over_an_array_binds_each_element_through_a_plain_object_or_array_head` | `const`, `var`, object and array pattern heads; name, member, array and object assignment heads (`--at` on the member head); a rest array operand |
| `the_corpus_common_shapes_answer_complete` | `const [first, ...others] = items`, `for (const [key, value] of pairs)`, `for (const { id } of rows)`, `[...a, ...b]`, a returned tuple |
| `an_operand_that_is_not_an_array_keeps_the_iteration_rules_located_unknown` | external value (`external_code` at the pattern), `Map`, string, project iterator, a spread beside it |
| `out_of_scope_iterations_keep_their_deferrals` | `for await`, a generator, `for … in`, a `catch` pattern (guard: passes before and after) |
| `iterating_a_json_value_yields_the_value_as_a_spread_argument_does` | falls out: `for … of`, pattern and spread over a JSON array |
| `an_escaped_array_keeps_its_elements_beside_the_iterations_deferral` | falls out: escaped array, both forms |
| `an_undefined_element_or_key_takes_its_default_instead` | `[void 0]`, `[void 0, mx]` and `[{ key: void 0 }]` under a default bind only the default (and `mx`); without a default `void 0` binds; a plain `{ only: void 0 }` keeps V4e-1's answer (both); `{ ids: [id] = [7] }` and its assignment form over `{ ids: void 0 }` iterate only the default (`complete`, `7`); a defaulted array parameter and a nested one called with `void 0` iterate only the default |
| `a_using_head_of_a_for_of_keeps_the_using_deferral` | `for (using h of pool)` and `for (await using h of [r])`: the resource's sinks and its dispose method's `this` stay partial at the declaration's deferral |

Red: on `HEAD`'s source, the final file fails every case but the guard,
each on the old deferral (`.cc/temp/v4e2/red-final-r2.txt`; earlier runs,
`red-baseline-array-patterns.txt`, `red-final.txt`, `red-final-r1.txt`). On
review round 1's candidate (`round1-src`), the three cases carrying review
round 2's assertions fail, each on its finding: `--at items` holding the
old `[0]`, `fromFirst2` holding `"help2"`, and the plain object pattern's
`fromOnly` differing from V4e-1's answer (`red-round2.txt`). On review
round 2's candidate (`round2-src`), the one case carrying review round 3's
assertion fails on it: `fromNestedId` partial with the deferral at `[id]`
beside `7` (`red-round3.txt`). On review round 3's candidate
(`round4-src`), the case carrying round 4's assertions fails on the
parameter (`fromParam` partial with the deferral at `[pid]`,
`red-round4.txt`); the nested parameter, checked directly with that
candidate's release binary (`nested-probe`), answers partial with
deferrals at `[[nid]]` and `[nid]`, and `complete` with `6` now. On the source review round 1 found
(`.cc/temp/v4e2/round0-src`), the five cases carrying the round's new
assertions fail, each on its finding: `res` sinks `complete` without the
`using` deferral, `fromValue` holding `void 0`, `--at slot` empty,
the `for … of` member head empty, `fromCommand` holding `"help"`
(`red-round1.txt`).

Library: `defined_filters_intersect_every_filter_exactly_in_both_orders`
(`graph.rs`) checks both new filters against every filter, in both orders,
on a `null`, a number, a `computed`, a `void` result, a function and an
unknown; `a_packed_filter_keeps_every_filter_apart` (`edges.rs`) counts the
two new packed tags.

**Scaling** (`solve.rs`, `linear_pattern_work`, counted work, asserted
linear at 32, 64 and 128; red on the baseline, where the arrays escape into
the deferrals, `red-scaling.txt`):

| Shape | Inclusions | Edges | Worklist steps | Escape links |
| --- | --- | --- | --- | --- |
| `a_flat_destructured_array_is_linear_work_and_yields_its_elements`: one literal of *n* objects, destructured once (hole, default, rest), looped and spread | 696 / 1,368 / 2,712 | 101 / 165 / 293 | 780 / 1,516 / 2,988 | 0 |
| `nested_array_patterns_are_linear_work_and_read_their_leaf`: *n* nested `[{ a: … } = d, ...r]` levels, and a chain of *n* defaults that apply | 634 / 1,242 / 2,458 | 598 / 1,174 / 2,326 | 1,125 / 2,213 / 4,389 | 0 |

Default work (`Solver::default_work`, the edges the array defaults'
decisions inspect, asserted linear since review round 2): 64 / 128 / 256 for
both shapes (one decision on arrival, one in the end pass). Watch replays
are 0 throughout. The flat shape's leaf answers hold the *n*
elements, no default; the nested one's leaf is the innermost literal and
its chain the last default.

**Oracle:** `fixtures/value-flow/array-patterns`, registered in
`tools/value-flow-oracle.test.mjs` (skip count 29 → 30): 22 slots, 22
observed tags (21 by origin, 1 by the declared unknown at the iteration of
an external value, `[gotOutside]`), 22 static rows. On the baseline: 22
runtime and 43 static failures (`oracle-red-baseline.txt`).

**Existing tests that change**, each from the interim deferral to the
modeled flow (the first red runs record the old answers):

| Test (old name → new) | Old | New |
| --- | --- | --- |
| `value_flow_arrays.rs` `deferred_forms_and_unrepresentable_keys_stay_located_unknowns` → `unrepresentable_keys_stay_located_unknowns_and_array_iteration_yields_elements` | `[...xs, v]`, `[x] = source` and `for (const item of [v])`: partial at `...xs`, `[x]`, the statement | each `complete`, `[v]`; the unrepresentable key unchanged |
| `value_flow_located_deferrals.rs` `an_array_pattern_is_a_deferral_and_an_object_pattern_reads_its_keys` → `an_array_pattern_iterates_its_value_and_an_object_pattern_reads_its_keys` | `fromDefault` partial at `[first = fallback]`; `fallback` sinks partial | `complete`, `{ d: 4 }`; sinks `complete` |
| `…` `an_array_spread_is_a_deferral_and_an_object_spread_copies_own_properties` → `an_array_spread_adds_its_elements_and_an_object_spread_copies_own_properties` | `fromArray` partial at `...items`; `items` sinks partial | `complete`, `{ i: 1 }`; sinks `complete` |
| `…` `iteration_is_a_deferral_and_for_in_keys_are_computed` → `for_of_yields_array_elements_other_iteration_is_a_deferral_and_for_in_keys_are_computed` | `fromLoop` partial at the statement; `list` sinks partial | `complete`, `{ e: 1 }`; sinks `complete`; the object spread argument unchanged |
| `…` `a_rest_pattern_receives_every_argument_from_its_position` | `seen` partial at `[a, b]`; `first`, `second` sinks partial | `complete`, both literals; sinks `complete`, reaching `seen` |
| `value_flow_patterns.rs` `an_array_pattern_inside_an_object_pattern_keeps_its_interim_deferral` → `an_array_pattern_inside_an_object_pattern_iterates_the_read` | `fromList` partial at `[firstOfList]`; `listed` sinks partial | `complete`, `{ l: 1 }`; sinks `complete` |
| `value_flow_rest_parameters.rs` `functions_without_rest_ignore_extras_and_unsupported_rest_forms_stay_deferred` | `...[first]` partial at `[first]`, no result | `complete`, `a` (moved out of the deferred table) |
| `value_flow_spread_arguments.rs` `other_iteration_and_spread_forms_stay_located_deferred_effects` → `array_literal_spreads_and_for_of_iterate_arrays_as_spread_arguments_do` | `ys`, `zs` sinks partial at `...ys` and the statement | sinks `complete`, no unknown; the loop's and the copy's reads `complete`, `a` |

`tests/cli_registry.rs` adds help assertions for the new sentences. Every
other expected value is unchanged.

## Differences against the pre-change binary

`classify.mjs` decides, for each request whose status or stdout bytes
differ, its kind; `forms.mjs` decides each program's family. **The family
script:** a program is its configuration's directory; every source file
under it (not under `node_modules`, not a declaration file) is parsed with
tsparse's own JSON AST, and the program is in the family if any tree holds
an `ArrayBindingPattern`, an `ArrayLiteralExpression` that is a
destructuring target (TypeScript `IsAssignmentTarget`'s climb), a
`SpreadElement` whose parent is an `ArrayLiteralExpression`, or a
`ForOfStatement` (`for await` included); a file that does not parse puts
its program in the family (7 programs, all syntax-error fixtures), which
can only widen it. A differing request outside the family is a defect;
there are none.

| Set | Requests | In family | Identical | Differ | Newly modeled | Full slot | Correction | `Internal` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| strict (V4c's, `compare-pre.mjs`, both binaries run) | 3,144 | 36 | 3,144 | 0 | 0 | 0 | 0 | 0 |
| token v4d-1 | 4,610 | 122 | 4,599 | 11 | 11 | 0 | 0 | 0 |
| token v4d-2 | 4,608 | 116 | 4,602 | 6 | 6 | 0 | 0 | 0 |
| token v4e1 | 744 | 32 | 738 | 6 | 6 | 0 | 0 | 0 |
| new V4e-2 sample | 576 | 576 | 349 | 227 | 217 | 0 | 10 | 0 |

Final candidate (after review round 5, `c8-release-tsparse`), whose every
record, the 576-request sample's included, equals rounds 2's to 4's. Its three token-sample parts are byte-identical
to the first candidate's records; in the new sample it adds the 4
member-target corrections to the first candidate's 223 differing
requests.

The pre-change token records are V7f's (`86d1acf0…`, `75f11658…`,
`71a76d92…`), run again here. The strict set ran with
`fixtures/value-flow/auto-accessors-replacement-define` restored from
`d7e7067^` and removed afterwards. The new sample (`token-programs.py`,
`token-differential.mjs sample … 3`): the ten programs of
`value_flow_array_patterns.rs`'s first nine cases and the oracle fixture,
every third token, 288 tokens.

- **Newly modeled** (classifier: the pre-change answer reports a
  destructuring, array-spread or `for … of` deferral that the candidate no
  longer reports there): 240, 23 of them in the token sample, all of the
  token sample's differences. 221 go from partial to `complete`; 19 stay
  partial with the deferral replaced by the iteration rule's unknown at
  the same site (an external, `Map`, string, project-iterator or generator
  operand), or, for an accessor in a `for … of` assignment pattern, by
  row 31's deferral at the member. Shown program
  (`.cc/temp/v4d/token-programs/c1a66ca5e806b156/main.ts`):

  ```ts
  const first = { f: 1 };
  const second = { s: 2 };
  function take(...[a, b]: object[]) { const seen = b; }
  take(first, second);
  ```

  `--sources` of `b` (line 4): before, partial, no result, the deferral at
  `[a, b]`; after, `complete`, both literals (index-insensitive).
- **Full slot under the value cap:** 0 requests. No program of either set
  fills a slot through these forms.
- **Correction:** 10, all in the new sample, all `complete` before and
  after.
  - 4 member targets of an array assignment pattern, selected with `--at`:
    the pre-change answer had no value and no destination; the candidate
    answers what is assigned and reaches the later read. Shown program
    (the `FORMS` program, `.cc/temp/v4e2/token-programs/forms/main.ts`,
    lines 22 and 24):

    ```ts
    [x, holder.slot] = [xv, mv];
    const fromMember = holder.slot;
    ```

    `--sources` at `slot`: before none; after `xv` and `mv`
    (index-insensitive). `--sinks`: before none; after the field and
    `fromMember`. The same selection in a plain object pattern (the V4e-1
    fixture's `({assigned, member: holder.slot} = …)`) is outside the
    family and unchanged.
  - 6 `--sinks` of a rest binding: the pre-change answer reached the read of an element (`tail[0]`)
  only because the binding held the deferral's unknown, whose element read
  yields itself. In JavaScript the array is not its element, so the
  candidate's answer, without that read, is the right one. Shown program
  (the `REST` program, `.cc/temp/v4e2/token-programs/rest/main.ts`):

  ```ts
  const [head, ...tail] = [h1, t1];
  const fromTail = tail;
  const tailItem = tail[0];
  ```

  `--sinks` of `tail` at line 7: before, `fromTail` and `tailItem`; after,
  `fromTail`.

  No program of either sample holds a defaulted `undefined` element or a
  `using` loop head, so the round's other corrections change no request
  there; the tests above pin them.

Read by hand for a missed flow or an unwarranted `complete`: the 20
`partial → complete` rows of the existing samples, with their programs.
Each follows the modeled flow; an array that is only iterated (`items`,
`list`) reaches nothing itself, as in JavaScript.

## Corpus (`module-const`)

Each run alone through `profile-run.sh` (600,000 ms, 14,000 MiB, sampling
0) by `run-mc.sh`, on a release build of the source with one throwaway
print after solving (`count-patch.py`: full slots, iterations, defaults);
the machine was not quiet (load about 4 to 6), so compare instructions.

| | Pre-change (`6a77f71` + print) | First candidate | Round 0 final | Round 1 final | Round 2 final | Round 3 final | Round 4 final | Final (review round 5) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| build (`make-release.sh`) | `55429e63…` | `5047a045…` | `077d1b9e…` | `1b2da788…` | `52801dfa…` | `b4695486…` | `2b3a28c0…` | `139125a4…` |
| answer | recorded (partial, 36 results, 228 unknowns) | recorded | recorded | recorded | recorded | recorded | recorded | recorded |
| instructions retired | 313.5 G | 325.3 G (+3.8%) | 326.6 G | 325.7 G | 324.4 G | 324.3 G | 325.8 G | 329.7 G (+5.2%) |
| user / sys | 51.7 s / 8.6 s | 53.9 s / 9.3 s | 140.0 s / 24.2 s | 53.8 s / 9.4 s | 53.7 s / 8.9 s | 53.9 s / 8.9 s | 63.5 s / 11.2 s | 72.0 s / 13.3 s |
| wall | 44.2 s | 47.2 s | 126.9 s | 48.0 s | 47.2 s | 47.0 s | 56.5 s | 69.9 s |
| peak footprint | 6,042 MB | 5,996 MB | 6,015 MB | 5,987 MB | 5,980 MB | 6,035 MB | 6,033 MB | 5,993 MB |
| full slots | 2,365 | 3,373 | 3,373 | 3,373 | 3,373 | 3,373 | 3,373 | 3,373 |
| iterations / pattern defaults | 394 / 572 | 9,236 / 591 | 9,236 / 591 | 9,236 / 591 | 9,236 / 591 | 9,236 / 591 | 9,236 / 591 | 9,236 / 591 |

Within 400 G instructions, and the peak did not rise (the ceiling is
4,832 MB of growth over the loaded project; the whole request's peak stays
below the pre-change one). The 1,008 more full slots hold values that now
flow through patterns and loops; the answer is unchanged. The round-0
final run's time is not a measurement against the 60 s limit: swap grew from 4.8 GB to
7.0 GB used during it (load 5.1 to 5.4), and three orphaned library test
processes of this worktree, started 13 to 16 hours before by an earlier
session (`typescript_parser-772c87bea89c8d27 analysis::ahead::tests parse_`,
two at about 92% CPU each), ran through both candidates' runs. They were
left running and are reported to the run owner. Instructions, the steadier
measure, agree with the first candidate's within 0.4%. The round-1 and
round-2 and round-3 final runs (load about 4 to 6, swap 4.8 to 5.5 GB
used, the orphaned processes still running) took 48.0 s, 47.2 s and
47.0 s; the round-4 final run took 56.5 s and 63.5 s user with swap 4.4 GB
used of 5.1 GB and the orphaned processes running, and its instructions are
within 0.5% of round 3's. The round-5 final run took 69.9 s and 72.0 s
user with swap 5.8 GB used of 6.1 GB after a load of 7, the orphaned
processes still running: not a quiet machine, and not a measurement
against the 60 s limit; its 329.7 G instructions stay within 400 G. None of these is a quiet machine. The other five roots are the
run owner's.

## Mixed tuples (not modeled; counted)

A throwaway build (`tuple-patch.py`, `census-release-tsparse`) recorded,
after solving the corpus project once (the `module-const` request; facts
cover the whole project), every array pattern's iteration and the values
its operand holds (`.cc/temp/v4e2/tuples.tsv`). Of 2,043 array patterns
(test files, scripts and `for … of` heads included), **104** iterate at
least one array literal of the project with a fixed length of 2 to 8
elements (no spread, no hole), so their positions mix; 81 iterate only
such literals. Outside test files: 31 of 1,329 (24 only such literals).
First literal lengths: 2 (90), 3 (12), 4 (2). Examples:

1. A hook returning a tuple:
   `src/hooks/use-sidebar-persistent-filters.ts:29`
   `return [value ?? ACTIVE_LIST_FILTER_DEFAULT, setValue];`, destructured
   at `src/components/session/sidebar/ConversationSidebar.tsx:409`
   `const [activeListFilter, setActiveListFilter] = useSidebarActiveListFilter();`
   (and two more callers): both names hold the value and the setter.
2. A table of pairs: `src/components/workflow-graph/derive-graph.ts:446`
   `for (const [field, label] of AUTHORED_OVERRIDE_LABELS)` over
   `["implementer", "implementer"]`-shaped entries (line 348).
3. An inline table of triples:
   `src/lib/agent-backends/codex/app-server-client.ts:555`
   `for (const [signal, timeout, phase] of [["SIGTERM", limits.termGraceMs, 2], …])`.

Mixing can also cost completeness, not only precision: in
`for (const [name, [min, max]] of [["cpu", [lo, hi]]] as const)` the
nested pattern also iterates the name string, so `[min, max]` is the
iteration's located unknown (review round 1 advice). The corpus has 1 array
binding pattern nested directly in another of 2,040
(`nested-count.mjs`: `src/lib/specs/spine-test-fixture.ts:1950`, outside
test file names), so this cost is small there.

Arrays built with `push` (`const q = []; q.push(x); for (const i of q)`)
stay partial with no origin: `push` is an external call into which the
array escapes. The corpus's production code has about 2,100 `.push(` calls
beside about 2,000 `for … of` loops, so this limits what the modeling
yields on real code more than tuples do (review round 1 advice; a candidate
for a later increment, not changed here).

## Surfaces

`docs/value-flow.md` (a V4e-2 section and the passages that called these
forms deferred), the `--value-flow` help in `src/cli/registry.rs` and the
regenerated `docs/cli-reference.md`, `COMMANDS.md`,
`plugins/tsparse/skills/tsparse/SKILL.md`, `SHARED_AGENTS_BLOCK.md` and
`plugins/tsparse/.claude-plugin/plugin.json` (0.1.29, scope). The Codex
package is regenerated by the pre-commit hook.

## Review round 1

Blocking findings, all fixed:
- **A member target lost its selection** (`[x, holder.slot] = …`, also an
  object pattern's and a `for … of` member head): the pattern stored the
  yield directly. The target's own slot now receives it and the store
  writes from it, as a `=` target does; `--at` answers what is assigned.
- **A later spread or hole discarded the guaranteed prefix**
  (`["run", ...tail]`): the literal now records its prefix and its own
  sources (`ArrayLiteral`), so a leading element written from a defined
  value excludes its default while a spread writes only later positions.
- **An explicit `undefined` passed through a default** (`[void 0]` under
  `= 7`): the edge into a defaulted element now carries `Filter::Defined`,
  in object and array patterns.
- **Surfaces still said "Array destructuring … remain deferred"**: the
  sentence is corrected in `docs/value-flow.md`, `SKILL.md`,
  `SHARED_AGENTS_BLOCK.md`, `COMMANDS.md` and the help text, and a key
  conversion passage no longer calls array destructuring staged.
- **A `using` loop head lost its deferral**: the `using` row escapes the
  head's value, field or iteration header, into the declaration's deferral.

Advice taken: one predicate for "never `undefined`" (`Graph::never_undefined`);
the default rule now records the prefix the text describes; the tuple
completeness case and the `push` limit are recorded above.

## Review round 2

Blocking findings, all fixed:
- **Two token answers changed outside the four forms** (the V4e-1
  fixture's object-pattern member target): round 1 had applied the member
  routing and the `undefined` filter to every pattern. They now apply only
  under an array pattern or a `for … of` head; a plain object pattern's
  answers are byte-identical to the pre-change binary's again, and the
  family script is again the four forms only.
- **An array rest's member target loaded its old value** (`[...state.items]
  = [1]`): a member target under a modeled form is marked write-only, so no
  load (and no getter call) is registered for it.
- **An unknown in a later element enabled a default at a guaranteed
  position** (`["run", ...tail]` with `tail` holding an external value):
  the decision now asks whether the iteration was deferred, not whether
  any yield is unknown.
- **The default check was quadratic and uncounted**: the literal's own
  edges are matched by position, a decision inspects each edge once, and
  the scaling tests assert that count (`default_work`) linear.

## Review round 3

Blocking finding, fixed: a defaulted object key whose target is an array
pattern (`const { ids: [id] = [7] } = { ids: void 0 }`) passed the
`undefined` into the pattern, whose iteration of it added a deferral. Such
a key's default edge now carries `Filter::Defined` too: the nested array
pattern is itself a modeled form, so the program is in the family and
plain object patterns are untouched. Advice taken: `defer_iteration` marks
the iteration in `iterations_deferred`, which the default decision asks,
instead of probing each reason by hand.

## Review round 4

Owner ruling `876e78d2` (2026-11-27): two attempts are granted to close
round 4, and the review is bounded from here (charter, "Capability F Part
V: review bound"). Under it:
1. **Fixed:** a default replaces `undefined` before an array pattern
   iterates it, as one rule in one place (above), covering round 3's case;
   tests for a parameter and a nested parameter fail on the round-4 source.
   A first attempt put a `Filter::Defined` edge in front of the pattern's
   operand; the family check found it lost a sink (`--sinks` of an ambient
   `declare const outside: any[]` no longer reached the iteration's unknown
   at `[fromOutside]`, because the forward search prunes a filtered edge
   when the root holds no value the filter accepts). The rule moved into
   the solver, and the operand test now asserts that sink.
2. **Fixed:** the shared agents block's "Semantic Results and Failures"
   list no longer names array-literal spreads and array patterns among the
   located-unknown forms; a search of the agent-facing documents found no
   other copy.
3. **Recorded, not fixed:** a default nested inside a defaulted object
   pattern whose outer default already defines the inner position still
   lists the inner default (an extra source; nothing missed). Program and
   obligation in the plan's V4e-2 entry.
4. **Stay recorded:** V4e-1's plain object patterns' member target and
   `undefined` key (a separate increment).
5. Checks once after the last source edit, below. The rule sits in
   `Solver::iterate`, which every request with an iteration runs, so
   `module-const` was run once more.

## Review round 5 (owner ruling `876e78d2`, second attempt)

Blocking findings, both fixed:
- **A sink query lost an ambient value at a defaulted element**
  (`declare const token: string; const [selected = "fallback"] = [token]`):
  the forward search drops a filtered edge when the root holds no value the
  filter accepts, and an ambient root holds none (its external value is
  located at its read). For `Filter::Defined`, which refuses only a known
  `undefined`, the search now drops the edge only when the root holds
  values and every one is a known `undefined`. `Defined` edges exist only
  in programs with the newly modeled forms. `--sinks` of `token` reaches
  `selected`, `result` and, through an object pattern's defaulted key in an
  array pattern, `k` and `fromK`.
- **A pattern with no default lost its located warning**
  (`const [id] = xs!` with `xs` `undefined`): round 4's rule skipped a known
  `undefined` at every array pattern. It now applies only to a pattern with
  a default in front (`Iteration::defaulted`); this one answers partial
  with the iteration's `unsupported_semantic_form` at `[id]` again.

Advice taken: the element defaults' decision asks the same rule, so
`function firstD([inner = 9]: number[] = [7])` called with `void 0`
answers `complete` with only `7`. Test:
`defaults_keep_every_real_flow_and_only_a_default_replaces_undefined`
(`tests/value_flow_array_patterns.rs`, now 14 cases), which fails on the
round-4 candidate's source at its first assertion (`red-round5.txt`:
`token` reaches only the element and field slots). Its later assertions,
checked directly on that candidate's release binary (`r5-probe`), fail
too: `fromUndefined` `complete` with nothing, `fromInner` with `9` beside
`7`.

## Review round 6 (owner ruling `32c931ef`)

Owner ruling `32c931ef` (2026-11-28): six rounds have failed, the last two
on two findings each; both round-6 findings are on programs that are not
ordinary code in the charter's sense, so they are advice, recorded with
their programs, and no source changes (two attempts granted; checks:
format). From here a counterexample blocks only if a newly modeled form
loses a real flow, or answers `complete` although a flow is not followed,
and the reviewer names one place in the corpus's production code
(`.cc/temp/command-center-aa484f4-corpus/src`, not a test file) with the
same forms, arrangement and operand kinds. An extra source or unknown, a
program that throws at run time, an ambient or uninitialized binding as a
query root, positional tuples, out-of-scope constructs and remarks on
process or wording are advice.

Both findings are recorded in the plan's V4e-2 obligations:
1. A `--sinks` root whose slot is empty or holds only `undefined` is pruned,
   or not, on a defaulted element by its own values. Ambient and cleared:
   `declare let token: string | undefined; const [selected = "fallback"] = [token]; const result = selected; token = void 0;`
   omits `selected` and `result`; an uninitialized `let token` reports them
   although only `"fallback"` reaches them.
2. A parameter default that itself evaluates to `undefined` behind `!`
   (`function first([id]: number[] = cachedIds()!)`, `first()`): the
   pattern throws at run time; the answer is `complete` with no origin, not
   the iteration's located unknown, because the iteration is marked
   defaulted as a whole.

The source is unchanged since the round-6 candidate: the worktree's `src`
equals the round-5 final build's source (`scratch-c8count`, without its
counting print), and the release binary equals `c8-release-tsparse`. The
receipts below are that candidate's.

## Receipts

Final candidate (after review round 5's last source edit, `checks.sh c8`,
`checks-c8.log`), each check passed: format `vrun-e9f7ff90`, lint
`vrun-48b9069a`, the touched roots (`value_flow_array_patterns`,
`value_flow_arrays`, `value_flow_located_deferrals`, `value_flow_patterns`,
`value_flow_rest_parameters`, `value_flow_spread_arguments`,
`cli_registry`) `vrun-ed111a90`, the library root `vrun-01e52b02`, the
other 35 `tests/value_flow_*.rs` roots `vrun-0827f6ed` (10.0 min),
`tests/value_flow_cli.rs` alone `vrun-03646823`, the runtime oracle
`vrun-4586b22d` (31 of 31). Release build `vrun-88b88608`
(`c8-release-tsparse`); strict comparison on it, 3,144 of 3,144 identical,
none `Internal` (`strict-c8.json`); the family check on the token sample
and the 576-request sample (`token-cand-c8-*.jsonl`, `classify-c8.json`,
families `forms-r2.json`); the final `module-const` run `v4e2-c8-mc`.
Round 4's candidate: `checks-c7.log`, `strict-c7.json`, `classify-c7.json`,
`v4e2-c7-mc`; its first attempt, which the family check rejected,
`c6-release-tsparse`, `classify-c6.json`.

First candidate (release `vrun-d6d4c55f`, `c1-release-tsparse`,
`2afb1a87…`): the first strict comparison (`strict-c1.json`), token
differential (`token-cand-c1-*.jsonl`, `token-pre-*.jsonl`,
`classify-c1.json`, `classify-c1-v4e2.json`), the first `module-const` run
(`v4e2-c1-mc`) and the tuple census (`census-release-tsparse`,
`v4e2-census-mc`, 325.0 G, the recorded answer). Earlier finals:
`checks-c2.log`/`v4e2-c2-mc` (round 0), `checks-c3.log`/`v4e2-c3-mc`
(round 1), `checks-c4.log`/`classify-c4.json`/`v4e2-c4-mc` (round 2),
`checks-c5.log`/`classify-c5.json`/`v4e2-c5-mc` (round 3).

Red runs: `red-final-r2.txt` (the final file but rounds 3's to 5's
assertions, on `HEAD`), `red-round5.txt` and `r5-probe`, `red-round4.txt`
and `nested-probe`,
`red-round3.txt`, `red-round2.txt`,
`red-round1.txt`, `red-scaling.txt`, `oracle-red-baseline.txt`. Corpus runs
under `.cc/temp/perf-investigation/v4e2-{pre,c1,c2,c3,c4,c5,c7,c8}-mc`.
