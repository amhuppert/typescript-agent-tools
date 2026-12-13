# Value flow V4h-3: the remaining corpus array methods and `Array.from`

Evidence for increment V4h-3 (`docs/flow-plan.md`, V4h; the user's choice
of 2026-12-02, "one summaries increment before D"): the array methods the
reference corpus still calls on project arrays, and `Array.from` of a
project `Set`, `Map`, array or iterator, carry values instead of ending in
an `external_code` boundary. Uncommitted. Pre-change binary:
`.cc/temp/perf-investigation/o1-accepted-release-tsparse` (`58174eac…`, the
O1 commit `ecd6afe`). Scripts in `.cc/scripts-v4h3/`, outputs in
`.cc/temp/v4h3/`, corpus runs under `.cc/temp/perf-investigation/v4h3-*`.

## The census (`module-const`)

A throwaway build of the O1 source (`census-patch.py`,
`census-release-tsparse`, `974fdf85…`) records, after solving the
`module-const` request (whose facts cover the whole project), every lookup
that reached a built-in member, a JSON terminus, a primitive's prototype or
an external value at a read that is a method call's callee, with the
receiver whose lookup it was; and every call whose callee is an exact-key
read named `from`, or whose callee holds an unknown and one of whose
arguments holds a project array, `Map`, `Set` or iterator, with the kinds of
its first argument (`census.tsv`, `3968f993…`; run
`.cc/temp/perf-investigation/v4h3-census`: 344.2 G instructions, the
recorded answer). `census-table.py` aggregates it (`census-table.txt`).

**Production**, as O1 decided it: a file of the 5,316 that `tsconfig.json`
includes as TypeScript expands it (`.cc/temp/o1/tsconfig-files.txt`) that
O1's test pattern does not match (`*.test.*`, `*.spec.*`, `__tests__/`,
`test(s)/`, `__mocks__/`, `e2e/`, `test-utils`, `testing/`, stories,
`vitest*` setup). A call counts once per kind of receiver that reached it,
by distinct call site. "Project array" is an origin the array summaries
apply to: `array_literal`, array `rest`, `array_method_result` or
`entry_pair`.

| Method | Scope | Project array | Collection | Primitive | Unknown |
| --- | --- | ---: | ---: | ---: | ---: |
| `sort` | V4h-3 | 291 | 0 | 0 | 148 |
| `reduce` | V4h-3 | 44 | 0 | 0 | 53 |
| `at` | V4h-3 | 31 | 0 | 3 | 45 |
| `shift` | V4h-3 | 26 | 0 | 0 | 11 |
| `entries` | V4h-3 | 25 | 23 (Map, V4h-2) | 0 | 226 |
| `pop` | V4h-3 | 24 | 0 | 0 | 11 |
| `splice` | V4h-3 | 19 | 0 | 0 | 15 |
| `reverse` | V4h-3 | 18 | 0 | 0 | 9 |
| `findIndex` | V4h-3 | 15 | 0 | 0 | 46 |
| `unshift` | V4h-3 | 10 | 0 | 0 | 5 |
| `findLast` | V4h-3 | 5 | 0 | 0 | 10 |
| `findLastIndex` | V4h-3 | 3 | 0 | 0 | 0 |
| `reduceRight` | V4h-3 (if used) | 0 | 0 | 0 | 0 |
| `toSorted` | not listed | 2 | 0 | 0 | 4 |
| `toReversed` | not listed | 1 | 0 | 0 | 1 |

Every listed method occurs and is implemented; `reduceRight` has no
production call and is not summarized. The counts are higher than V4h-1's
census (`sort` 163 then) because V4h-1 and V4h-2 made more receivers
project arrays (`array_method_result` and `entry_pair` reach more calls) and
the production rule is O1's. **More frequent than the least frequent listed
method (`findLastIndex`, 3) and outside the list:** no array method (the
implicit conversion hooks `toString` 77 and `valueOf` 75 are calls a
conversion makes, not written calls, as V4h-1 recorded); among external
statics taking a project array, `Map`, `Set` or iterator: `Promise.all` 108,
`JSON.stringify` 87, `Array.isArray` 68, `Promise.allSettled` 30,
`Promise.race` 26, `Object.keys` 16, `Object.fromEntries` 15,
`Buffer.concat` 10, `Reflect.get` 9, `Object.entries` 5, `Reflect.apply` 4,
`Number.isFinite` 4. All stay external (the brief puts `Object.*`,
`Promise.*` and `JSON.*` out of scope; `Array.isArray` yields only a
boolean and is named here for the owner).

**`Array.from` in production, by the kinds of its first argument** (58
calls): a project `Set` only 18, a `map_iterator` only 6, an unknown only
20, an array-like object literal (`{ length: n }`) 9, a `Set` beside an
unknown 2, a `map_iterator` beside an unknown 1, a project array beside an
unknown 1, a primitive beside an unknown 1. So 24 calls become fully
modeled, 4 are mixed (the new array beside today's external call) and 30
keep today's answer.

## Positions in entry pairs

The brief's leftover from V4h-2: `src/lib/workflow-graph/lane-lifecycle.ts`
builds `new Map<string, Set<string>>(openGroups.map((group) => [group.id,
new Set<string>()]))` (line 204), then reads `byGroupId.get(…)?.add(…)` and
`for (const [loopGroupId, laneIds] of byGroupId)`. Two merges make the
value side hold the string key beside the `Set`:

1. The entries are **array literals** returned by a `map` callback. An
   array literal has one index-insensitive elements slot, so the Map
   constructor's `Get(nextItem, "0")` and `"1"` both read every element.
   This is the user's accepted imprecision "mixed positional tuples are not
   modeled" (O1 table, V4e-2), not a property of entry pairs.
2. The `entry_pair` that direct iteration creates has one elements slot too,
   and an array pattern receives the iteration's one yields slot at every
   position (`Solver::iterate`, `Iteration::yielded`).

Exact positions for this shape need both: per-index storage for array
literals (and `entry_pair`) beside the merged elements slot, numeric
exact-key reads choosing it, and array patterns receiving per-position
yields from the iteration owner. That changes the array storage
representation (`Storage::Elements`, one slot per array, which escapes,
copies and hubs all address) and the iteration owner's interface, in every
array program, not a local rule for pairs: a rule confined to solver-created
`entry_pair`s would leave step 1, so the `lane-lifecycle.ts` request would
stay `partial`. **Not done; reported to the owner.** What it would gain: on
the corpus, the `Map`s built from tuples (V4h-2's census: 9 constructions
with an array-literal argument and part of the 175 with another argument)
and the destructured iterations of `Map`s (25 `for … of`, 20 `entries()`)
would keep keys and values apart, so a value-side `Set` would no longer
escape through a key's string at `add` or in a loop. What it would cost: one
more slot per position for every array literal of known length (or a
length bound to limit it) and the per-position iteration, a representation
change measured on all six roots; the size cannot be estimated without
building it. The accepted assumption (tuples are not positional) would
then be withdrawn for literals.

## What is modeled

One owner, `src/project/semantic/value_flow/solve/builtin_methods.rs`. Its
table (`summary`) gains the rows below, each from ECMA-262 and named in the
table's doc comment; the array rows keep V4h-1's shape, with two
generalizations so no second table exists: a method's callback is one of
three kinds (`Callback::Each`, `Compare`, `Reduce`), and argument storage
starts at a position (`stores_from`).

| Method | ECMA-262 | Summary |
| --- | --- | --- |
| `sort` | `Array.prototype.sort`, `SortIndexedProperties`, `CompareArrayElements` | with a comparator: `Call(comparefn, undefined, « x, y »)`, both arguments the receiver's elements; the value is the receiver (`ToString` comparison without one runs no project code, assumption 6) |
| `reverse` | `Array.prototype.reverse` | the value is the receiver |
| `at`, `shift`, `pop` | `Array.prototype.at`, `.shift`, `.pop` | the value is an element |
| `findLast` | `Array.prototype.findLast` | callback called (`Call(predicate, thisArg, « kValue, 𝔽(k), O »)`); the value is an element |
| `findIndex`, `findLastIndex` | `Array.prototype.findIndex`, `.findLastIndex` | callback called; the value is a `computed` number |
| `unshift` | `Array.prototype.unshift` | every argument (and spread yield) joins the elements; the value is a `computed` number |
| `splice` | `Array.prototype.splice` | the arguments from position 2 on (a spread from any position, since it may reach there) join the elements; the value is a new `array_method_result` of the elements |
| `reduce` | `Array.prototype.reduce` | one accumulator per call: `initialValue`, or without it the elements; `Call(callbackfn, undefined, « accumulator, kValue, 𝔽(k), O »)`, whose returns join the accumulator; the value is the accumulator |
| `entries` | `Array.prototype.entries`, `CreateArrayIterator` (key+value) | one `array_iterator` per call site (the `MapIterator` allocation of V4h-2, so its iteration and its escape are V4h-2's), yielding one `entry_pair` (`Graph::entry_pair`) of a `computed` index and the elements |

Removal is not modeled: a `shift`ed, `pop`ped or spliced-out element stays
among the receiver's elements (index-insensitive, an over-approximation).

**`Array.from`** (`Array.from ( items [ , mapfn [ , thisArg ] ] )`).
`facts.rs` marks a call whose callee is `Array.from` with `Array` the
library global (`library_global_at`, the owner V4h-2 uses for `Map` and
`Set`) and whose one to three arguments are not spreads
(`Graph::array_from_calls`); the owner does the rest. `BuiltinMethods::new`
gives such a call a callee slot of its own and one `Iteration` whose operand
is an internal slot, so the call is iterated by the one iteration owner
(`Solver::iterate`: an array's elements, a `Set`'s elements, a `Map`'s pair,
an iterator's yields). Each value arriving at `items` is decided by
`Solver::array_from`:

- a project iterable (an origin the array summaries apply to, a `map`, a
  `set`, a `map_iterator` or an `array_iterator`) passes to the iteration's
  operand; on the first one the call's value gets one `array_method_result`
  per call site, holding the iteration's yields, or with `mapfn` the returns
  of one callback `Call` record (`Call(mapfn, thisArg, « nextValue, 𝔽(k) »)`,
  registered with `Solver::register_call` like an array method's callback);
- any other value (an unknown, an object literal, a string, a template
  strings array, a JSON value) links the read of `Array.from` to the call's
  callee: today's external call, at which `items` escapes as a whole, as a
  mixed receiver's does in V4h-1;
- a call whose `items` holds nothing after the first fixpoint
  (`BuiltinMethods::unreached_froms`, in `propagate_all`) is linked the
  same way, so it keeps today's external call.

The callback calls of both the methods and `Array.from` use one helper
(`call_back`) and the call machinery; the new arrays one helper
(`new_array`). The value cap applies unchanged. `--sinks` names
destinations as V4h-1 and V4h-2 do (`elements` of the receiver,
`map_keys`, `map_values`, `set_elements`).

## Tests

`tests/value_flow_array_methods.rs`, five new cases (ESNext; each program
keeps the unrelated read asserted `complete` in both directions):

| Case | Pins |
| --- | --- |
| `sort_reverse_at_shift_pop_find_last_find_index_unshift_and_splice_carry_their_values` | `sort`'s comparator parameters hold the element; `sort(cmp)`, `sort()` and `reverse()` return the array literal; `at`, `shift`, `pop`, `findLast` an element; `findIndex`, `findLastIndex` and `unshift` a `computed` number; `unshift` stores; `splice(0, 1, c)` stores `c` but not `0` or `1`, returns an `array_method_result` of both elements; `--sinks` of the arrays `complete`, of `a` reaching the reads and the `findLast`, `findIndex` and `findLastIndex` predicates' bindings, and of `b`, `c` reaching the reads |
| `reduce_threads_its_accumulator_and_entries_yields_index_element_pairs` | `reduce` with `initialValue` (accumulator: the initial value and the callback's return), its callback's four parameters, `reduce` without it (an element); `entries()` in a `for … of` (both pattern elements: the element and the `computed` index), the `array_iterator`, and an `entry_pair` destructured from it |
| `array_from_of_a_project_set_map_array_or_iterator_is_a_new_array_of_what_it_yields` | `Array.from` of a `Set`, a `Map` (an `entry_pair` at the call), an array, `map.values()`, `[b].entries()`, with a `function` `mapFn` on a `Set` (its value, its `computed` index and `thisArg` as `this`), an identity arrow on `map.keys()`, and a `mapFn` returning another object on a `Map` (its parameter the `entry_pair`), an array and `map.keys()`: each result holds only that object, and `--sinks` of each object reaches its result; a later `push` and `find` on the new array; `--sinks` of `a` (including the array `mapFn`'s parameter), the `Set`, the `Map` and `thisArg` |
| `a_method_that_removes_or_moves_elements_lets_a_pattern_default_apply` | an array pattern's default after `pop`, `shift`, `splice(0, 1)` (an emptied index), `reverse` and `unshift` (an `undefined` element moved into a defined index), and `sort` (an over-approximation: `sort` moves `undefined` last) holds the default beside the literal; with no call, and after `at`, only the literal; `--sinks` of the default |
| `v4h3_receivers_methods_and_arguments_outside_the_summaries_keep_todays_answer` | a receiver slot mixing a project array and an external array (`sort`: the array and the call's unknown); `Array.from` of a slot mixing a project `Set` and an external one (the new array and the call's unknown; the `Set` escapes there); today's answer for an external receiver's `sort`, `Array.from` of `{ length: 2 }`, of an external array, of a string, with a spread argument, `toSorted`, a `sort` read called later, and a local `Array` (an ordinary project call) |

Every kept-as-today selection of the last case (`extSorted`, `likeFrom`,
`extFrom`, `textFrom`, `copied`, `spreadFrom`, `fromYs`, `viaSortRead`,
`shadowed`, `external`, `outsideSet`, `ys`, `zs`, `sortRead`, both
directions) is byte-identical to the O1 binary's answer.

**Red** (`red.sh`: the O1 commit's tree with the new test file and the
scaling tests, nothing else; `red-array-methods.txt`, `red-scaling.txt`):
the five new cases fail and the eight earlier ones pass. Each fails at the
old external boundary: `total` partial at `xs.reduce(…)`, `fromSet` at
`Array.from(set)`, `left` at `xs.sort(…)`, `afterAt` at `p7.at(0)` and its
pattern, and the kept-as-today case at `sortedMixed` (no array beside the
call's unknown). Both scaling tests fail at "no escape" (escape links 238,
462 and 910 for the `reduce` chain, 300, 588 and 1,164 for the sorts, which
also replay watches).

**The pattern-default correction.** The token differential of the first
candidate (`c1`) showed one answer losing a flow. In V4e-2's `defaults`
program, `const called = [{ called: 1 }]; called.pop(); const [afterPop =
cd] = called;` binds `cd` at run time; the O1 binary answered `partial`
(the receiver escaped at the external `pop`) with both objects, and `c1`
answered `complete` without `cd`: `Graph::defines_index` took index 0 as
present because the literal defines it and nothing resized the array. The
final candidate marks the receiver `resized` (the set an `ArraySetLength`
already fills) for every method that removes elements or moves them to
other indices (`shift`, `pop`, `splice`, `unshift`, `sort`, `reverse`), so
the default applies; `afterPop` is `complete` with `cd` and `{ called: 1 }`.
The new case above and an oracle slot (`fromPopDefault`) pin it.

Library (`solve.rs`): `arrivals_do_array_from_work`, the slot-table test
of `Table::ArrayFromItems` (an arrival that skips the table loses the
`Array.from` result, as for every other table), and counted work asserted linear at 32, 64 and 128 by
`linear_pattern_work`, no escape link, no watch replay, and the answer at
32 asserted:

| Shape | Inclusions | Edges | Worklist steps |
| --- | --- | --- | --- |
| `a_chain_of_reduces_is_linear_work`: *n* `reduce` calls, each on the array the one before returns as its accumulator | 593 / 1,169 / 2,321 | 684 / 1,356 / 2,700 | 663 / 1,303 / 2,583 |
| `sorts_of_one_array_with_their_comparators_are_linear_work`: *n* `sort` calls on one array, each comparator reading both arguments | 593 / 1,169 / 2,321 | 652 / 1,292 / 2,572 | 663 / 1,303 / 2,583 |

**Oracle:** `fixtures/value-flow/array-summaries`, registered in
`tools/value-flow-oracle.test.mjs` (the count of tests that skip without a
binary goes from 35 to 36): 29 slots, 29 observed tags, all by origin, 29
static rows; every summarized method and `Array.from` form executed (the
comparator receives `sb` then `sa` under Node 24), including the emptied
array's pattern default (`fromPopDefault`) and, since review round 1, a
`mapFn` that returns another object for a `Map` (`fromMapMapped`), an array
(`fromArrayMapped`) and an iterator (`fromIteratorMapped`), whose static
rows hold only that object. On the O1 binary all 29 slots fail, at run time
and statically (57 runtime and 57 static failures; `oracle-red-o1.json`,
refreshed for the 29 slots).

**Existing tests that change:**

| Test | Old | New |
| --- | --- | --- |
| `value_flow_array_methods.rs` `a_method_that_is_not_summarized_or_a_method_read_that_is_not_called_keeps_todays_answer` | `const sorted = xs.sort();`: `sorted` partial at `xs.sort()`, `fromXs` holds `a` and that unknown | the program calls `xs.toSorted()` (still external) and asserts the same at `xs.toSorted()`; `sort` is pinned summarized by the new cases |
| `cli_registry.rs` `value_flow_help_supports_object_super_without_obsolete_deferrals` | the summarized-method sentence without `an entry_pair` | with it, and five V4h-3 terms |
| `value_flow_arrays.rs` `a_summarized_array_method_carries_values_and_another_built_in_call_stays_external` | `other.unshift(w)`: `unshifted` `--sources` and `w` `--sinks` partial at `other.unshift(w)` | `other.fill(w)` (not summarized): the same at `other.fill(w)`; `unshift` is pinned summarized by the new cases |
| `value_flow_collections.rs` `unsummarized_calls_and_unconstructed_receivers_still_reach_external_code` | `const result=Array.from(new Set());` partial with an `external_code` unknown | `const result=Array.of(new Set());` (still external); `Array.from` of a `Set` now answers `complete` with an `array_method_result` |
| `value_flow_unknowns.rs` `unsupported_iteration` | `iterable.sort()` escapes the array: `iterable` and `seen` carry the unknowns at `iterable.sort()` and the loop | `iterable.toSorted()` (not summarized), the same unknowns at `iterable.toSorted()` |

Every other expected value is unchanged.

## Review round 1

Blocking findings, fixed:

1. **`mapFn` on a `Map`, an array or an iterator was not pinned.** The
   tests gave a `mapFn` only to a `Set` and an identity arrow to an
   iterator, so a regression that also copied the iterated values into a
   mapped result would pass. Both the behavior case and the oracle now give
   a `Map`, an array and an iterator a `mapFn` returning another object,
   whose result holds only that object. Under exactly that mutation
   (`graph.edge(yielded, elements)` beside the callback's returns,
   `red-mapped-mutation.txt`, `oracle-red-mapped-mutation.json`) the
   behavior case fails and the oracle fails statically at all four mapped
   slots (`fromMapMapped`, `fromArrayMapped`, `fromIteratorMapped`,
   `fromMapFn`); the source was restored.
2. **The forward flow into the index predicates was not pinned.**
   `--sinks` of the element `a` now asserts `inFindLast`, `inFindIndex`
   and `inFindLastIndex` (the corpus's `findLastIndex` predicate reading
   `run.owner` in `markdown-source-map.ts:412` has this shape).
3. **`COMMANDS.md`'s hand-written `--value-flow` section was stale**, and
   this document said it carried no such text. It now names the V4h-3
   methods, the `entry_pair` receiver, `array_iterator`, unmodeled removal
   and the pattern default, `Array.from`, and the calls that stay external.

Advice taken: a slot-table test for `Table::ArrayFromItems`; the oracle
counts, the split table and the plan's count of changed tests corrected.

Advice recorded, not changed (no production case: all 10 two-argument
`Array.from` calls in production pass an inline arrow): a `mapFn` argument
that evaluates to `undefined` (an uninitialized binding, an omitted
optional parameter) makes ECMA-262 `Array.from` copy the values, but the
summary chooses the callback path because the argument is present, so the
result holds nothing (`complete` with no origin, a lost flow on rare code).
A later fix would also route the yields into the result when the `mapFn`
slot may hold `undefined` or nothing.

## Differences against the O1 binary

**The family script** (`methods.mjs`, from V4h-1's): a program is its
configuration's directory; every source file under it (not under
`node_modules` or a dot directory, not a declaration file) is parsed with
tsparse's own JSON AST, and the program is in the family if a
`CallExpression`'s callee, after parentheses, `!`, `as`, `satisfies` and
`<T>`, is a property access named, or an element access with a string-literal
key spelling, one of the names V4h-3 adds (`sort`, `reverse`, `at`, `shift`,
`pop`, `findLast`, `findIndex`, `findLastIndex`, `unshift`, `splice`,
`reduce`, `entries`), or is `Array.from` with `Array` an identifier (any
binding, which only widens the family). Only such a call can reach a new
summary. A file that does not parse puts its program in the family (4
programs). 13 of the 2,373 sample programs are in it. `classify.mjs` decides
each differing request: *modeled* when the O1 answer has an `external_code`
unknown at such a call site that the candidate lacks, or the candidate has
an origin, destination or step there that the O1 answer lacks; *full* when
the candidate adds a `too_many_values` unknown; *other* is read by hand.

Both binaries ran afresh on every sample (`answers.sh`;
`token-differential.mjs` adds `--limit all`). The V4d sample is O1's
remapped copy (its two tokens of the deleted fixture
`auto-accessors-replacement-define` read `.cc/temp/o1/restored`); V4h-2's
cap program, absent from the tree, was regenerated from its recorded
generator. The V4h-3 sample is every token of four V4h-3 programs of the test file
(`REMAINING`, `REDUCE_AND_ENTRIES`, `ARRAY_FROM`, `V4H3_KEPT`), the changed
`NOT_SUMMARIZED` program and the oracle fixture (625 tokens), copied before
the pattern-default case and the fixture's `fromPopDefault` slot were added;
those are pinned by their test and oracle slot and by V4e-2's `defaults`
request in the samples.

| Set | Requests | In family | Identical | Differ | Newly modeled | Full slot | Correction | Outside the family | `Internal` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| V4d | 9,218 | 80 | 9,217 | 1 | 1 | 0 | 0 | 0 | 0 |
| V4e-1 | 744 | 0 | 744 | 0 | 0 | 0 | 0 | 0 | 0 |
| V4e-2 | 576 | 86 | 572 | 4 | 4 | 0 | 0 | 0 | 0 |
| V4h-1 (every token) | 1,502 | 102 | 1,488 | 14 | 14 | 0 | 0 | 0 | 0 |
| V4h-2 collections | 574 | 574 | 574 | 0 | 0 | 0 | 0 | 0 | 0 |
| V4h-2 cap | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| V4h-3 (every token) | 1,250 | 1,148 | 733 | 517 | 517 | 0 | 0 | 0 | 0 |
| **Total** | **13,866** | **1,990** | **13,330** | **536** | **536** | **0** | **0** | **0** | **0** |

Every request whose program has no such call is byte-identical (11,876),
including every V4h-1 program without a V4h-3 name, which checks the
table's refactor (`Callback`, `stores_from`, `call_back`, `new_array`).

- **Newly modeled: 536.** 479 by the classifier's rule and 57 read by hand,
  all in the V4h-3 sample: 54 select, with `--sinks`, a value a summarized
  call returns or an element read of it (`fromSet`, `removed`, `sorted`,
  `pair`, `iterator`, `Array.from(…)[0]`, …); the O1 answer listed the
  element read of the call's external value as a destination with its
  `external_code` unknown at the read, and now the value is a project array,
  whose element read is not a destination of the array itself (V4h-1's
  second group). 3 select, with `--sources`, a value that no longer escapes
  into the external `Array.from` (`map.values()`, `map.keys()`) or a `push`
  whose receiver was the external result (`fromSet.push(b)`). Transitions:
  partial to complete 470, partial to partial 66 (the selected `sort` read
  keeps its built-in member; `a` in the V4h-1 program still escapes at
  `toSorted`-like external calls; mixed receivers). Shown program (V4e-2's
  `defaults` fixture, `fixtures/value-flow/array-patterns`):

  ```ts
  const called = [{ called: 1 }];
  called.pop();
  const [afterPop = cd] = called;
  ```

  `--sources` of `afterPop`: before, partial with both objects and the
  unknowns at `called.pop()` and the pattern; after, `complete` with both
  objects (`cd` applies because `pop` makes the array `resized`; on `c1`
  it was missing, the correction above). The V4d request is `--sources` of
  `other` in `let other: any = {}; … other = [].pop();`: before, partial
  with `{}` and the unknown at `[].pop()`; after, `complete` with `{}` (an
  empty array's `pop` adds no origin).
- **Full slot under the value cap: 0** in these sets; the corpus root fills
  more (below).
- **Correction: 0.**

The table is the final candidate's (`final-release-tsparse`, `e53d3a42…`,
built in the worktree from the final source). The first candidate's run
(`c1`, `21e5f2cc…`) had the same counts; its answers differ from the final
candidate's in one request only, `afterPop` above. Receipts:
`methods.json`, `classify-c1.json`, `classify-final.json`,
`token-pre-*.jsonl`, `token-cand-c1-*.jsonl`, `token-cand-final-*.jsonl`.

## Corpus

**Early measurement, `module-const`** (the brief's stop line: 345 G
instructions, 7.4 GB peak RSS). Taken on the first candidate `c1`
(`21e5f2cc…`) as soon as it built. All twelve methods and `Array.from` were
already in it: they are small rows of one table, so the measurement came
before the tests and documents rather than between methods. Two alternating
pairs with the O1 binary, each run alone through `profile-run.sh` (600,000
ms, 14,000 MiB, sampling 0, `--limit all`), then one run of each counting
build (`count-patch.py` on the O1 source, `precount-release-tsparse`
`4cef96c1…`, and on `c1`'s, `c1count-release-tsparse` `66c9f39c…`), by
`measure-mc.sh` (`c1-measure.txt`). Every run gave the recorded answer
(partial, 36 results, 228 unknowns, identical bytes). A debug build ran
during the first O1 run, so its times are disturbed; instruction counts are
per process.

| Run | Instructions (user) | Real / user / sys | Peak RSS |
| --- | --- | --- | --- |
| p1 O1 | 338.76 G (321.75 G) | 88.94 / 103.03 / 6.17 s | 6,630 MB |
| p1 `c1` | 341.15 G (323.71 G) | 90.60 / 105.84 / 6.24 s | 6,754 MB |
| p2 `c1` | 340.97 G (323.67 G) | 92.21 / 107.41 / 6.27 s | 6,637 MB |
| p2 O1 | 338.86 G (321.72 G) | 91.00 / 105.36 / 6.19 s | 6,678 MB |

`c1` costs +2.1 to +2.4 G instructions (+0.7%) and +0 to +124 MB peak, under
both stop lines. Machine state per run (`linux-lib.sh`): load 1.6 to 2.8,
2.8 to 3.6 GHz, the thermal throttle count rising throughout; the O1
binary's own wall time today is twice its 43.7 to 44.8 s of O1's
measurement, so wall time here reflects the machine, not the change.

| End of solving (counting builds) | O1 | `c1` | Change |
| --- | ---: | ---: | ---: |
| Slots filled past the value cap | 7,459 | 7,589 | +130 |
| Value inclusions | 26,344,232 | 26,824,175 | +479,943 (+1.8%) |
| Inclusions in full slots | 1,930,778 | 1,964,929 | +34,151 |
| Nodes | 7,789,036 | 7,843,584 | +54,548 |
| Edges | 18,327,377 | 18,501,188 | +173,811 (+0.9%) |
| Call records | 625,540 | 637,062 | +11,522 |
| Iterations | 10,436 | 10,716 | +280 |
| Summarized method calls (an array receiver reached) | 13,713 | 15,354 | +1,641 |
| `Array.from` calls with a new array | 0 | 32 | +32 |

Where the cost is: the values that now flow on through 1,641 more
summarized calls and 32 `Array.from` calls (and the 280 iterations V4h-3
adds, one per `Array.from` site) instead of stopping at an external
boundary, and the 130 slots they fill. The structures themselves are small
(per call a few nodes and at most one call record). The final candidate
adds only the `resized` marks, which add no edge or value.

**Final candidate, the six roots** (`final-release-tsparse`, `e53d3a42…`,
once each with `post-accept-corpus.sh` against `.cc/temp/v7b/corpus-answers`,
`--limit all`; `six-final.txt`):

| Root | Answer | Instructions (user) | Real / user / sys | Peak RSS |
| --- | --- | --- | --- | --- |
| `observe-target` | recorded (complete, 3 results) | 340.66 G (323.37 G) | 92.48 / 106.78 / 6.13 s | 6,664 MB |
| `gateway-returns` | recorded (complete, 10) | 340.76 G (323.42 G) | 90.31 / 105.70 / 6.05 s | 6,747 MB |
| `predicate-mode` | recorded (partial, 0, 1 unknown) | 340.79 G (323.30 G) | 90.31 / 105.70 / 6.10 s | 6,671 MB |
| `factory-deps` | recorded (complete, 7) | 340.60 G (323.42 G) | 91.39 / 106.06 / 6.11 s | 6,674 MB |
| `class-returns` | recorded (partial, 37, 228) | 340.84 G (323.63 G) | 93.19 / 109.55 / 5.97 s | 6,648 MB |
| `module-const` | recorded (partial, 36, 228) | 340.71 G (323.58 G) | 92.56 / 108.37 / 6.26 s | 6,658 MB |

All six within 350 G instructions and 7.9 GB peak RSS (O1 measured 337.96
to 338.35 G and 6,606 to 6,633 MB). Machine state: start 03:53 at 3.8 GHz,
load 2.95; end 04:09 at 2.7 GHz, load 2.5; 49,210 thermal throttle events
during the runs. Wall time, 90 to 93 s per root, is above the 65 s median
limit, as is the O1 binary's on this machine today (88.9 to 91.0 s in the
pairs above, against 43.7 to 44.8 s when O1 was measured): judged by
instructions, as the brief directs. A quiet, cool machine should be used to
read wall time against the 65 s limit.

## Surfaces

`docs/value-flow.md` (the summarized-methods passage, `Array.from`, the
iteration passage and the list of calls that stay external), the
`--value-flow` help in `src/cli/registry.rs` with the regenerated
`docs/cli-reference.md`, `COMMANDS.md` (its hand-written `--value-flow`
section names the V4h-3 methods, the `entry_pair` and `array_iterator`
kinds, unmodeled removal and `Array.from`; the regeneration command only
rewrites its display-cap table; review round 1 found the section stale on
the first submission), `plugins/tsparse/skills/tsparse/SKILL.md`,
`SHARED_AGENTS_BLOCK.md` (the operation's one-line summary and its array
passage), `docs/agent-guide.md` (the `--value-flow` row) and
`plugins/tsparse/.claude-plugin/plugin.json` (0.1.35, scope), with the Codex
package regenerated by `skill-sync`. `docs/flow-design.md`: the summaries
rule gains the V4h-3 rows, the `Array.from` rule and the methods left
external.

## Receipts

After review round 1 (tests, oracle fixture and documents changed; the
product source is identical to the final candidate's, so its differential
and corpus runs stand), each passed: format `vrun-de3163b3`, lint
`vrun-7f4f57d9`, the touched roots `vrun-de4e8a3c`, the library
`vrun-da3b8bd2`, the other value-flow roots `vrun-845c8ada`,
`vrun-02655314`, `vrun-03064002`, `vrun-59b697cd`, `vrun-0059d24d`,
`vrun-ec9cb376`, `tests/value_flow_cli.rs` alone `vrun-f9eb4cb3`, the two
harness files directly (42 of 42, none skipped;
`checks-r1/harness-direct.log`) and the complete Rust suite, alone,
`vrun-845ded17`; its `--references-serve` test service was stopped.

Before review round 1:

Final candidate, after the last source edit (the lint fix in `call_back`;
later edits are to documents only), each passed: format `vrun-28eaf53a`,
lint `vrun-27dd7ba2` (the first lint run, `vrun-8f8da845`, failed on a
disallowed `into_iter`, fixed), the touched roots (`value_flow_array_methods`,
`value_flow_arrays`, `value_flow_collections`, `value_flow_unknowns`,
`cli_registry`) `vrun-937293da`, the library `vrun-5a5052f8`, the other
`tests/value_flow_*.rs` roots in six batches `vrun-85cf3fa6`,
`vrun-22552536`, `vrun-9cb16838`, `vrun-a1935c7b`, `vrun-5f2e995d`,
`vrun-fe3d987d`, `tests/value_flow_cli.rs` alone `vrun-5c5f2d7f`
(`.cc/temp/v4h3/checks/`), the two harness files run directly with
`node --test` and the pinned native compiler (42 of 42 pass, none skipped;
`checks/harness-direct.log`), and the complete Rust suite, alone,
`vrun-f1a7f048` (an earlier submission, `vrun-583f16b2`, was cancelled
when its client was interrupted and has no result). The `--references-serve` test
service the suite left was stopped.

Builds: census `census-release-tsparse` (`974fdf85…`), counting builds
`precount-release-tsparse` (`4cef96c1…`) and `c1count-release-tsparse`
(`66c9f39c…`), first candidate `c1-release-tsparse` (`21e5f2cc…`), final
`final-release-tsparse` (`e53d3a42…`; `c2-release-tsparse`, `ae2baada…`,
is the same source before the lint fix and was not measured). Runs:
`.cc/temp/perf-investigation/v4h3-census`, `v4h3-c1-{p1,p2}-{base,cand}`,
`v4h3-c1-count-{base,cand}`, `v4h3-final-six-*`. Red:
`red-array-methods.txt`, `red-scaling.txt`, `oracle-red-o1.json`.
Differential: `answers.sh`, `methods.mjs`, `classify.mjs`,
`token-programs.py`, `token-sample-v4h3-all.json` and the records above.
