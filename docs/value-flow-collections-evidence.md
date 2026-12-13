# V4h-2 evidence for Map and Set summaries

## Production census

On the 2,749-file production scope of the Command Center corpus, 618 Map sites and 787 Set sites resolve to the configured library global. The most frequent receiver operations are Map.get (773 sites) and Set.has (597). The cutoff is Set.clear at five sites. No unlisted receiver method exceeds it. Outside the method list, `Array.from` takes a constructed collection at 20 sites, `useRef` at 16, and `useState` at six. The six Set-to-Set constructor sites also exceed five and are in scope. The five Map-to-Map constructor sites equal the cutoff.

A throwaway build of the pre-change solver tagged the result of each direct library-global construction with a distinct object while retaining its external-call behavior. After solving `module-const`, the counter examined tags on method receivers, size reads, iteration operands and arguments of calls with an external branch. Counts are distinct operation sites per collection kind. Multiple origins of the same kind at one site count once. Argument rows describe the **baseline** external branch, including calls that V4h-2 now summarizes. The production filter takes files in `src/` and excludes tests, specs, test helpers, testing directories and stories as in V4h-1. TypeScript AST spans identify the callee text and iteration syntax. The count of constructor argument forms uses the first argument's syntax.

| Constructor or use | Map | Set |
| --- | ---: | ---: |
| Construction without an argument | 434 | 265 |
| First argument an array literal | 9 | 126 |
| Other first argument | 175 | 396 |
| set | 470 | 0 |
| get | 773 | 0 |
| add | 0 | 332 |
| has | 105 | 597 |
| delete | 96 | 52 |
| clear | 24 | 5 |
| keys | 45 | 0 |
| values | 96 | 0 |
| entries | 20 | 0 |
| forEach | 0 | 0 |
| size | 40 | 87 |
| for … of | 25 | 60 |
| Spread | 14 | 136 |
| Array pattern | 0 | 0 |

| Callee at a baseline external boundary | Map | Set |
| --- | ---: | ---: |
| `Array.from` | 0 | 20 |
| `useRef` | 13 | 3 |
| `Set` | 0 | 6 |
| `useState` | 1 | 5 |
| `Map` | 5 | 0 |
| `setCollapsedFiles` | 0 | 4 |
| `setSelected` | 0 | 4 |
| `Object.fromEntries` | 2 | 0 |
| `StaleLoopFenceError` | 2 | 0 |
| `elementIdsByRevision.set` | 0 | 2 |
| `graphWorkflowExecutionSchema.parse` | 2 | 0 |
| `guard` | 2 | 0 |
| `mutate` | 2 | 0 |
| `registries.set` | 2 | 0 |
| `setInvalidFieldPaths` | 0 | 2 |
| `setSelection` | 0 | 2 |
| `toolOrigins.set` | 2 | 0 |
| `ExecutionTurnoverError` | 1 | 0 |
| `MODEL_DEFINITIONS_BY_BACKEND.set` | 1 | 0 |
| `Object.entries` | 1 | 0 |
| `Object.hasOwn` | 1 | 0 |
| `contract.loadPromptProjection` | 1 | 0 |
| `convsByProjectSession.set` | 1 | 0 |
| `counts.set` | 1 | 0 |
| `elementKindsByRevision.set` | 1 | 0 |
| `mutationGates.set` | 1 | 0 |
| `ordersByContext.set` | 0 | 1 |
| `owners.set` | 0 | 1 |
| `reachable.set` | 0 | 1 |
| `registrations.set` | 1 | 0 |
| `registry.set` | 0 | 1 |
| `repos.graphWorkflowExecutions.setActive` | 1 | 0 |
| `runtimeTierSchema.parse` | 1 | 0 |
| `setExpandedItems` | 0 | 1 |
| `setExpandedKeys` | 0 | 1 |
| `setImagesByScope` | 1 | 0 |
| `setVoiceBusyFields` | 0 | 1 |
| `setWalkProvenance` | 1 | 0 |
| `stamp` | 1 | 0 |
| `state.entries.set` | 0 | 1 |
| `statusChangeWaiters.set` | 0 | 1 |
| `structuredClone` | 1 | 0 |
| `targetsBySource.set` | 0 | 1 |
| `versions.set` | 1 | 0 |
| `warningTraceCounts.set` | 0 | 1 |
| `Promise.all`, `JSON.stringify` (each) | 0 | 0 |

The throwaway patch, AST counter and raw rows are `.cc/scripts-v4h2/usage.py`, `.cc/scripts-v4h2/table.cjs`, and `.cc/temp/v4h2/usage.tsv`. The profile receipt is `.cc/temp/perf-investigation/v4h2-usage/`.

## Rules and representation

tsz's `crates/tsz-core/src/lib-assets/es2015.iterable.d.ts` distinguishes Map keys, values and `MapIterator<T>`. Its default Map iterator yields `[K,V]` and its default Set iterator yields an element. tsz's checker regression `destructuring_binding_element_source_tests.rs` exercises the same yield types for Set and Map rest destructuring. The runtime graph uses those distinctions and reuses the same iteration owner for patterns and loops. From the existing array implementation it takes allocation-site identity, capped owned storage, index-insensitive entry arrays and the links exchanging stored values with an external escape. Collection storage stays outside the public property inventory. A computed-key read or an object spread therefore sees ordinary own fields. A generic static call, including `Object.assign`, retains its external boundary.

| ECMA-262 definition | Flow under `unmodified_builtins` |
| --- | --- |
| [Map constructor](https://tc39.es/ecma262/#sec-map-iterable), AddEntriesFromIterable | One `map` at the direct library-global new. Iterate an argument and apply ordinary element reads at 0 and 1. A pair stored in an array can contribute both positions to both slots. |
| [Set constructor](https://tc39.es/ecma262/#sec-set-iterable) | One `set` at the direct library-global new. Iterate its argument into its elements. Both constructors skip nullish inputs. |
| [Map.prototype.set](https://tc39.es/ecma262/#sec-map.prototype.set), [Map.prototype.get](https://tc39.es/ecma262/#sec-map.prototype.get) | Set writes argument zero to `map_keys` and argument one to `map_values`, then returns the receiver. Get reads the values. Keys are not distinguished by identity. |
| [Set.prototype.add](https://tc39.es/ecma262/#sec-set.prototype.add) | Store the first argument in `set_elements` and return the receiver. |
| [Map.prototype.keys](https://tc39.es/ecma262/#sec-map.prototype.keys), [values](https://tc39.es/ecma262/#sec-map.prototype.values), [entries](https://tc39.es/ecma262/#sec-map.prototype.entries), CreateMapIterator | Allocate one `map_iterator` per call site. Yield keys, values or a fresh-site `entry_pair` array containing both. The iterator has no indexed elements. |
| [Map.prototype.has](https://tc39.es/ecma262/#sec-map.prototype.has), [delete](https://tc39.es/ecma262/#sec-map.prototype.delete), [Set.prototype.has](https://tc39.es/ecma262/#sec-set.prototype.has), [delete](https://tc39.es/ecma262/#sec-set.prototype.delete) | A computed boolean. The key stays in the project. |
| [Map.prototype.clear](https://tc39.es/ecma262/#sec-map.prototype.clear), [Set.prototype.clear](https://tc39.es/ecma262/#sec-set.prototype.clear) | Implicit undefined. Delete and clear preserve possible earlier sources in this flow-insensitive analysis. |
| [get Map.prototype.size](https://tc39.es/ecma262/#sec-get-map.prototype.size), [get Set.prototype.size](https://tc39.es/ecma262/#sec-get-set.prototype.size) | A computed origin at the read. |
| [Map.prototype.@@iterator](https://tc39.es/ecma262/#sec-map.prototype-%symbol.iterator%), [Set.prototype.@@iterator](https://tc39.es/ecma262/#sec-set.prototype-%symbol.iterator%) | Direct iteration creates an entry array per iteration site for Maps and yields elements for Sets. Loops, spread arguments, array spread, destructuring and iterable constructors share `Solver::iterate`. |

The binding lookup is `library_global_at`. One summary table in `solve/builtin_methods.rs` dispatches by receiver origin and method name. An external receiver at the same call contributes the ordinary external result and escape. An uncalled method read resolves to its built-in terminus.

## Run owner's ruling

Run owner's ruling on both questions. Record it in the evidence under its own heading, word for word, so the reviewers judge against it.

**1. Continue the increment. The memory stop line is corrected; no edge-storage change in this run.**

The charter's ceiling is on footprint: request growth over the loaded project. The census sum was my proxy for it, chosen because footprint moves between runs. Here the proxy misleads. 469,762,048 B of the 483,988,068 B rise is the edge vector's capacity going from 16,777,216 to 33,554,432 entries, with 16,898,426 in use. The unused half of an append-only vector is never written, so it is not resident: on both alternating pairs the core's peak footprint is below the baseline's (5,859 against 5,898 MB, 5,918 against 5,946 MB). What the core uses is about 20 MB more: 14.23 MB in the other rows and 213,636 edges of 28 B.

The corrected memory stop line on `module-const`, for the core and for the final candidate:

- the census sum, counting each append-only vector whose capacity doubled by the bytes its length uses instead of its capacity, rises by no more than 300 MB over the pre-change sum (4,871,790,767 B on the repeated baseline); name each vector so adjusted, with its length and capacity on both sides; and
- peak footprint of the plain request, on the mean of two alternating pairs with the pre-change binary, rises by no more than 200 MB.

A hash table or any structure that writes across its capacity counts in full, as before. The instruction stop line (380 G) is unchanged; the core is at 361 to 362 G. If either line is crossed later, ask again.

Do not change how the edge vector grows in this run: it is layout work in `edges.rs`, outside this increment, and footprint does not need it. Record in the evidence, as a candidate for a later cost step, that the vector reserves 940 MB for 473 MB in use and that the pre-change graph was at 99.4% of the previous capacity.

**2. Use the census list.**

The charter's rule governs: a method the corpus does not call keeps today's treatment. With zero production calls on constructed collections, `Map.prototype.forEach`, `Set.prototype.forEach` and `Set.prototype.keys`, `values` and `entries` stay external. Direct iteration of a `Set` and of a `Map` stays in. Assert the five as "kept as today" boundaries in the tests.

This amends the brief and the acceptance criteria, which named those operations before the census existed:

- "every summarized method" and "each iterator" mean the methods and iterators the census list keeps: for `Map`, `set`, `get`, `has`, `delete`, `clear`, `keys`, `values`, `entries` and `size`; for `Set`, `add`, `has`, `delete`, `clear` and `size`;
- the requirements about `forEach` callbacks (the call machinery, the arrow and method-reference tests, the oracle rows) no longer apply, since no `forEach` is summarized;
- the "kept as today" assertions gain the five calls.

Say in the evidence which of the census's external callees take a constructed collection most often (`Array.from` with a `Set` 20 times, `useRef` 16, and so on), as the brief asks; they stay external here.

## Core cost and stop-line referral

The core included construction, set/get/add and direct iteration. The baseline is the accepted release at `d3d7115` (SHA-256 `341573d6…`). The core release is `f288aad5…`. The two pairs ran base/core, then core/base, alone through `profile-run.sh` with a 600,000 ms timeout, 14,000 MiB limit and sampling disabled.

| Pair | Binary | Instructions (G) | Real (s) | User (s) | Sys (s) | Peak footprint (B) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | Baseline | 358.657 | 54.92 | 63.06 | 8.27 | 5,897,502,720 |
| 1 | Core | 361.321 | 54.59 | 63.08 | 7.95 | 5,858,504,704 |
| 2 | Core | 361.913 | 54.60 | 63.14 | 8.00 | 5,918,371,840 |
| 2 | Baseline | 358.592 | 54.50 | 63.18 | 8.07 | 5,945,790,464 |

| End of solving | Baseline | Core |
| --- | ---: | ---: |
| Census sum (B) | 4,871,790,767 | 5,355,778,827 |
| Slots | 7,499,862 | 7,539,794 |
| Full slots | 6,144 | 7,204 |
| Value inclusions | 22,997,042 | 23,638,999 |
| Edges | 16,684,790 | 16,898,426 |
| Edge vector capacity | 16,777,216 | 33,554,432 |

Using live lengths on both sides for `graph.edges.edges` gives a core increase of 20,207,820 B. Mean footprint fell by 33,208,320 B. Of the additional inclusions, 355,702 were in expressions, 64,703 in bindings, 58,428 in fields and 37,229 in array elements. Keys, values and Set elements held 28,480, 11,992 and 28,181 inclusions respectively. The raw census delta triggered the referral before the other methods went in. A later cost step can examine the edge vector's 940 MB reservation for 473 MB in use. The pre-change graph used 99.4% of the previous capacity. Receipts and row deltas are in `.cc/temp/v4h2/measure.log` and `deltas.txt`.

## Behavior and runtime checks

`tests/value_flow_collections.rs` queries final sources and sinks. It follows a class field through two methods, chained receiver returns through another function, a mixed external receiver, external escape followed by a read, own named and computed properties, and object spread. Its iteration matrix covers a Map, a Set and the three Map iterators through for-of, array spread, call spread and an array pattern. It covers array and collection constructor inputs, external iterables passed to both constructors and nullish input. It checks the collection among the sinks of each stored value and exercises the cap at 255, 256 and 257 values.

On the pre-change solver the new positive behavior suite failed (`vrun-514a187f`), as did both counted scaling cases (`vrun-eb92ac09`). The core fixed the field, alias, storage and direct iteration paths. The tests for the remaining methods failed on that core (`vrun-5b50e9d4`). The unchanged-boundary cases assert external calls for project subclasses, weak collections, an external or shadowed constructor, indirect construction, method references, unsummarized methods, iterator helpers and the static/global calls. The five zero-count receiver methods are among those assertions.

The review regressions in `tests/value_flow_collections.rs` populate a collection before each of the five kept external calls. For either `forEach`, the callback's local binding has an `external_code` source at the call, and the stored value (also the key for Map) reaches that call as a sink. For Set `keys`, `values` and `entries`, the stored element reaches the call as a sink and the loop binding reports the external iteration at the loop. Removing just the receiver escape edge made both tests fail on `stored --sinks` returning complete (`vrun-f03be48a`). Restoring it made the same root pass (`vrun-80e4629b`).

Two existing behavioral tests had expectations tied to treating a project collection as an external receiver. Both old assertions failed in `vrun-e6edf9a3`.

- `value_flow_array_patterns::an_operand_that_is_not_an_array_keeps_the_iteration_rules_located_unknown` at both ES2015 and ESNext. `gotMapKey --sources` was partial with no origins. It now completes with the object `mk` and literal `1` from `new Map([[mk, 1]])`. `mk --sinks` changed from partial to complete and reaches `gotMapKey`.
- `value_flow_array_methods::a_summarized_name_read_on_any_other_receiver_keeps_its_unknown_in_both_directions`. Selecting the `forEach` member in either `set.forEach(…)` or `m.forEach(…)` used to report the external receiver in both directions. The read now reports the built-in member and the external call where the receiver escapes. Its sinks complete with no results, as for a built-in member on another known receiver. Calling either member still enters external code.

The CLI help contract changed too (`tests/cli_registry.rs::value_flow_help_supports_object_super_without_obsolete_deferrals`). Its old checks required “every other built-in call (map, set, object, promise, json, other array methods, other receivers) is still external” and “iterating any other value is the located deferral”. It now checks `map_keys`, `map_values`, `set_elements`, `map_iterator`, `entry_pair`, “other built-in calls keep their external boundary”, and “iterating an unmodeled iterable is the located deferral”.

The runtime fixture executes constructor and chaining paths, all four iteration consumers for each of the five operands, and membership, deletion, size and clear checks. Runtime assertions distinguish keys and values. Static expected rows admit both positions of an entry array. Against the accepted binary the amended fixture executed all 23 observations, with 23 missing runtime flows and 46 static differences (`.cc/temp/v4h2/oracle-red-census-scope.json`). At 257 stores the accepted release returned zero origins and only `external_code` for `got` (`cap-before.json`).

## Final corpus measurements

The first full-summary release is `a93700a8…` (build receipt `vrun-5d411d2c`) and its census binary is `b58575c0…`. Subsequent edits to the checked Rust candidate were a Clippy annotation on iteration over a fixed receiver array and test expectations. The measured solver behavior is the final implementation. Each plain request returned the baseline's 36 results and 228 unknowns, byte-identical (SHA-256 `618e1f17336c…`).

| Pair | Binary | Instructions (G) | Real (s) | User (s) | Sys (s) | Peak footprint (B) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | Baseline | 359.097 | 55.06 | 63.14 | 8.30 | 5,951,254,528 |
| 1 | Final | 361.893 | 55.06 | 63.19 | 7.95 | 6,094,897,152 |
| 2 | Final | 362.276 | 55.07 | 63.39 | 8.01 | 5,996,888,064 |
| 2 | Baseline | 358.242 | 54.12 | 62.48 | 7.90 | 6,055,473,152 |

| End of solving | Baseline | Final |
| --- | ---: | ---: |
| Raw census (B) | 4,871,790,767 | 5,358,045,216 |
| Slots | 7,499,862 | 7,545,832 |
| Slots filled past the 256-value cap | 6,144 | 7,245 |
| Value inclusions | 22,997,042 | 23,746,900 |
| Edge vector length | 16,684,790 | 16,911,699 |
| Edge vector capacity | 16,777,216 | 33,554,432 |

The sole adjusted row in both comparisons is the append-only `graph.edges.edges` vector. The final adjusted delta in bytes is `486,254,449 − 469,762,048 + 226,909 × 28 = 22,845,853` against the 300 MB line. The census counts hash tables at full allocation, including `hook_lookups`, `terminus`, `full`, `deferred_iterations` and `builtin_hooks`. Mean plain footprint increased by 42,528,768 B against the 200 MB line. The largest instruction count is 362.276 G against the 380 G stop line. Against the stated freed base of about 1.72 GB, the higher final peak represents approximately 4,375 MB of request growth. Final keys, values and Set elements held 29,445, 12,848 and 29,095 inclusions respectively. Receipts are `.cc/temp/v4h2/measure-final.log`, `deltas-final.txt` and `.cc/temp/perf-investigation/v4h2-census-final/stderr.txt`.

## Counted scaling

Both scaling tests passed in the library root (`vrun-d0628f0e`, 440 tests passed, 2 ignored). Doubling the input stays within the existing linear-work guard of 2.25×. The Map case performs `n` stores, one get and one loop. The Set case constructs `n` successive collections from their predecessors and destructures the last. Both have zero escape links and zero watch replays at all three sizes. Each test also checks the final answer.

| Program | n | Value inclusions | Edges | Worklist steps |
| --- | ---: | ---: | ---: | ---: |
| Map stores | 32 | 624 | 373 | 760 |
| Map stores | 64 | 1,232 | 725 | 1,496 |
| Map stores | 128 | 2,448 | 1,429 | 2,968 |
| Constructor chain | 32 | 204 | 169 | 340 |
| Constructor chain | 64 | 396 | 329 | 660 |
| Constructor chain | 128 | 780 | 649 | 1,300 |

## Validation receipts

Every `tests/value_flow_*.rs` root ran, with the CLI root alone. The final behavior additions exercise a Map constructed from an external iterable and an iterator helper called on a modeled Map iterator. The final oracle fixture also executes the external Map construction and checks the value it retrieves at runtime.

| Check | Passing Command Center receipt |
| --- | --- |
| Format | `vrun-2b4c2965` |
| Lint | `vrun-5576ee6e` |
| Collection, array-method, array-pattern and CLI registry roots | `vrun-92ebe164` |
| Library | `vrun-2a4d53e6` |
| Remaining value-flow roots, in five alphabetical batches | `vrun-6bcf6f24`, `vrun-1f355509`, `vrun-1c04d4db`, `vrun-d31708cd`, `vrun-d9d894e7` |
| Value-flow CLI alone | `vrun-80705f59` |
| Runtime oracle | `vrun-c6c37fe2` (33 executed, 33 passed, zero skipped) |

The collection oracle reported all 23 runtime tags by origin and checked 23 static cases. The generated reference check ran in the CLI registry root. Full validation receipts are in `.cc/temp/v4h2/checks-c3/` and `checks-c4/`. The earlier lint failure on a fixed array iteration and stale assertions about the old boundaries are retained in `checks-c1/` and `checks-c2/`.

After review, format, lint, the touched tests, the library and every value-flow root passed again. The CLI root ran alone. The oracle again passed all 33 tests (`vrun-00207dd5`). All 3,144 strict requests were byte-identical on the review candidate (`8efe8f68…`), with zero `Internal` errors. Full receipts and the strict classification are under `.cc/temp/v4h2/checks-review/`. The token differential and corpus measurements are first-candidate evidence.

## Differential and classification

The strict comparison ran both the accepted binary and the final debug binary (`90ed95b5…`) on the 3,144 recorded requests. The token comparison ran the accepted and full-summary release binaries afresh, checking exit status, stdout and stderr at every sampled token in both directions. The prior samples total 12,040 requests. Supplementary cases take every token of the runtime fixture and both directions at the cap fixture's `got` binding.

The family script parses each program's TypeScript and JavaScript source files beneath its configuration directory, excluding declaration files, dot directories and dependencies. It uses the TypeScript parser's recovery trees. It finds a `NewExpression` with a direct identifier callee whose spelling is `Map` or `Set`, allowing shadowed names into the comparison family. The solver additionally requires the library-global binding. The script checks token alignment, compares both output channels and status, and fails on any difference in a program outside the family. Every one of the 14,972 requests outside it was byte-identical. The historical fixture `auto-accessors-replacement-define` was restored from `d7e7067^` for both comparisons and removed afterwards. [Family script](../tools/value-flow-collections-differential.mjs)

| Set | Requests | Outside family | Byte-identical | Newly modeled | Full slot | Correction | Internal |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Strict | 3,144 | 3,144 | 3,144 | 0 | 0 | 0 | 0 |
| V4d tokens | 9,218 | 9,218 | 9,218 | 0 | 0 | 0 | 0 |
| V4e-1 tokens | 744 | 744 | 744 | 0 | 0 | 0 | 0 |
| V4e-2 tokens | 576 | 538 | 573 | 3 | 0 | 0 | 0 |
| V4h-1 tokens | 1,502 | 1,328 | 1,490 | 12 | 0 | 0 | 0 |
| V4h-2 collection fixture | 574 | 0 | 268 | 306 | 0 | 0 | 0 |
| V4h-2 cap fixture | 2 | 0 | 1 | 0 | 1 | 0 | 0 |
| **Total** | **15,760** | **14,972** | **15,438** | **321** | **1** | **0** | **0** |

**Newly modeled collections (321).** The script identifies 144 directly by a new collection origin or destination, or by a removed external unknown at a construction site. The other 177 were inspected against the two answers and source text. Two select the bound Map or its yielded key in the V4e-2 loop. Six select receivers or member reads of the still-external `forEach` calls in V4h-1. In the new fixture, 28 concern construction or mutation, 23 direct Map iteration, 15 direct Set iteration, 23 Map.values, 23 Map.keys, 31 Map.entries and 26 membership, deletion, clear, size or external Map input. For example, the following V4e-2 program previously returned an external unknown for `mapKey`. Its sources now complete with the `mk` object and the literal `1` because indexing the original entry array merges its two positions.

```ts
export {};
const mk = { tag: "mk" };
const mapped = new Map([[mk, 1]]);
for (const [mapKey] of mapped) {
  const gotMapKey = mapKey;
}
```

The new fixture's five manually reviewed partial-to-partial answers involve an external iterable or the external `Number` call on a computed size. The uncertainty now names the actual external operation. The other 164 reviewed fixture answers complete through the newly modeled receiver or its contents.

**Full slot (1).** The supplemental program has one Map, 257 separate object-literal sites, and `const got = m.get(0)`. This generator produces its complete source. The accepted release reported an external unknown and zero origins. The candidate reports 256 origins and one `too_many_values` at `new Map()` for `got --sources`. The sink direction stays byte-identical.

```js
const source = [
  "export {};",
  "const m = new Map();",
  ...Array.from({length: 257}, (_, i) => `m.set(0, { item: ${i} });`),
  "const got = m.get(0);"
].join("\n");
```

**Corrections (0).** Every difference has one of the two causes above.

The strict result and both answer sets are under `.cc/temp/v4h2/`. `strict.json` records the binary identities, `answers.log` lists the comparisons, `classified.json` preserves the initial classification, and `classified-final.json` assigns each reviewed request its cause. `review.txt` groups the inspected source lines with their old and new results and unknowns.

## Collection cases for later increments

- **Empty Maps.** `const [pair] = new Map()` can report an `entry_pair` even though the binding receives `undefined` at runtime. A precision increment could create the pair when the Map first acquires a possible entry, including one supplied by a later store or external escape. Both direct iteration and `entries()` need that test.
- **Own iterator overrides.** When a Map or Set instance overrides `Symbol.iterator`, direct iteration still uses the modeled collection contents. For `const m = new Map<string, number>(); (m as any)[Symbol.iterator] = () => [["k", 7]].values(); const [y] = m`, `y --sources` reports complete with only the modeled `entry_pair`. At runtime, `y` is the override’s array `["k", 7]`. For `const s = new Set<number>(); s[Symbol.iterator] = () => [7].values(); const [x] = s`, the solver can report complete with no source for `x` although the program yields `7`. A protocol-lookup increment should cover override writes and add a located boundary wherever the yielded value cannot be modeled.
- **Positions in solver-created pairs.** With the `src/lib/workflow-graph/lane-lifecycle.ts:204–230` shape, constructing a Map from `[["g1", new Set()]]` can put the key beside the Set in `get` and loop results. Iterating that possible string escapes the mixed operand, so the stored object can reach both the inner loop and an external unknown at `add`. A later increment could preserve separate key and value positions for pairs produced by direct Map iteration and `entries()`. Original entry *array literals* would still merge their positions during construction. Compare an input built with `set` against the array-literal constructor when measuring that refinement.
