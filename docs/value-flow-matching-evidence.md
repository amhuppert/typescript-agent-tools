# V6 call/return matching evidence

## Baseline reproductions

The new wrapper source and sink tests failed against the unchanged search in registered run `d90c5147`. The sources of `a` included both string literals, and the sinks of `x` included `v`, `a` and `b`. The earlier run `ba17b075` stopped at a test-module import and provides no behavior evidence.

## Shared thrown exit and compatibility

The accepted `deaeb3f` release answered `--name x --sinks --direct --json` on this module.

```ts
export {};
function wrap(v: string) { return v; }
const x = 'x';
const y = 'y';
async function first() {
    const a = wrap(x);
    const kept = a;
    throw kept;
}
first();
throw wrap(y);
```

| Baseline query | Reported external exit | Witness |
| --- | --- | --- |
| `x --sinks` | File, “an uncaught top-level exception reaches the host” | Argument at line 6, return at line 2, throw at line 11, escape at file |
| `kept --sinks`, same file | `first`, “the host may receive an unhandled rejection from this async function” | Throw at line 8, escape at lines 5–9 |
| `x --sinks`, replacing only `throw wrap(y);` with `throw (  y  );` | `first`, same range and message | Argument at line 6, return at line 2, initializations at lines 6 and 7, throw at line 8, escape at lines 5–9 |

The original answer also reports `kept` as a destination of `x`. The ordinary wrapper's local parameter and return have no intervening global slot. Pairing therefore removes the route from the call at line 6 to the throw at line 11. The path to line 8 remains. The existing graph gives every external thrown slot an edge into one shared terminal. The first incoming witness selects the public location and message. Reporting the remaining reachable exit would introduce a new unknown under the requested location/reason/message comparison, even though the count stays at one. Omitting it would give a complete answer for a value thrown out of `first`.

Inputs and raw CLI answers are in `.cc/temp/v6/throw-witness/` and `.cc/temp/v6/throw-control/`. The focused comparisons below use both controls.

## Run owner's ruling on the shared thrown terminal

Run owner's ruling. Record it in the evidence under its own heading, word for word.

**Allow the verified exit replacement.** V4f-c's rule is that a value leaving the project through the shared thrown terminal is reported at one reachable exit, the first the walk meets. Which exit that is was never part of the contract; that there is one, located, with the answer `partial`, is. When pairing removes every path to the exit the pre-change binary showed and another exit of the same terminal stays reachable by a paired path, the candidate reports that one. That is the same unknown with a different representative, not a new flow.

This adds a third kind of accepted difference, beside "removed by pairing" and "a correction":

- **thrown exit replaced:** the request's pre-change answer had one unknown for the shared thrown terminal, the candidate has one for the same terminal at another exit, and the outcome stays `partial`.

For each such request the classification shows three things: the pre-change exit is reachable only by a path that enters a function at one call and leaves it at another; the candidate's exit is reached by a paired path to the same terminal; and nothing else in the answer is new. Count them separately and show one program. Add the focused test you propose, in both the shape of your reproducer and its mirror where the paired path is the shorter one, so that the choice is pinned as "first reachable under pairing" and stays deterministic.

"No answer grows" stands for everything else: any other result or unknown the pre-change binary did not report is a defect. If another shared or representative unknown shows the same effect (the storage or entry unknown of an escaping object, a relay of a full slot), do not extend this ruling by analogy: ask with the program.


Decision record `answer:476142b6-0976-4727-952e-f089c4c99c0e`.

## Designs consulted

tsz's checker uses an iterative worklist in `flow/control_flow/core/flow_traversal.rs`. Its CALL nodes test whether invocation can narrow a reference or divert control, including assertion signatures and never-returning functions. The pass-through case follows the antecedent. V6 keeps the iterative worklist. A narrowing predicate cannot connect actual arguments to value-return edges in this graph. The local tsz checkout was read without building or executing it.

Reps, Horwitz and Sagiv's tabulation algorithm joins incoming calls with same-level paths from entry to exit. V6 uses that join in either arrival order, so a recursive call can wait for an exit discovered later. Dispatch and the escape/storage paths still use the original solved graph. The paper's execution-path precision claim does not apply to these witnesses. [Precise Interprocedural Dataflow Analysis via Graph Reachability, section 5](https://research.cs.wisc.edu/wpis/papers/popl95.ps)

## Early wrapper checkpoint

Registered test `055abeff` failed on the cross-caller source, sink and file throw exit. Test `e9419011` passed the same assertions plus the mirrored throw and repeated answers. Release build `b8d22ea1` includes the search timer. The patch is preserved in `.cc/temp/v6/early.diff`.

| Root | Order | Binary | Load before | Wall s | Instructions G | Peak MB | Search s | Summaries | Results / unknowns |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| module-const | 1 | baseline | 4.06 | 113.05 | 386.935 | 6097.74 | — | 0 | 36 / 228 |
| module-const | 2 | candidate | 4.47 | 107.55 | 382.873 | 5856.77 | 0.390253 | 2 | 36 / 228 |
| module-const | 3 | candidate | 4.03 | 111.28 | 383.850 | 5931.80 | 0.374280 | 2 | 36 / 228 |
| module-const | 4 | baseline | 4.43 | 111.25 | 382.688 | 5795.12 | — | 0 | 36 / 228 |
| class-returns | 1 | baseline | 3.51 | 100.17 | 386.932 | 6023.61 | — | 0 | 37 / 228 |
| class-returns | 2 | candidate | 4.38 | 60.82 | 382.916 | 5854.81 | 0.185820 | 2 | 37 / 228 |
| observe-target | 1 | baseline | 3.69 | 60.29 | 381.311 | 5894.54 | — | 0 | 3 / 0 |
| observe-target | 2 | candidate | 3.24 | 60.63 | 381.600 | 5901.78 | 0.085587 | 1 | 3 / 0 |

All eight launches and finishes reported CPU speed limit 100. Each process ran alone under the specified 600,000 ms deadline and 14,000 MiB budget, with sampling disabled. The timer brackets the witness query and sums summary counts across its walks. The baseline release has no timer. The original instruction comparison used all four early pairs. Under the later under-70-second ruling, only the early observe-target pair qualifies. The final paired measurements below qualify on all three roots.

The mean candidate deltas were −1.450 G / −52.15 MB for module-const, −4.016 G / −168.80 MB for class-returns and +0.290 G / +7.25 MB for observe-target. Receipts were `9c448294`, `a2f7f755` and `51faf319`, respectively. The raw profiles are in `.cc/temp/perf-investigation/v6-early-*/`.

The baseline and early candidate SHA-256 prefixes were `384f28145c95` and `c6d90d1aa34e`. The first census build reused a Cargo target directory and produced the same executable on both sides. Its candidate census reading is excluded.

The verified census used separate build directories. At the end of solving, the baseline held 5,320,807,906 bytes and the early candidate held 5,320,881,611 bytes, a difference of +73,705 bytes. Receipt `d92dfc11` covers both runs. The census binaries have SHA-256 prefixes `fabd3e47` and `933deef3`.

## Behavior controls

The accepted binary failed 10 of 21 tests in `1b65ec7d`. It combined the two callers of ordinary and nested wrappers, a method, a constructor/factory, a map callback and a recursive call. It also reached the other caller's unknown, returned 256 origins for a call through a full parameter, and reported the file exit in the thrown test. The remaining 11 tests preserve behavior. The early candidate failed three of those controls in `b93f3a93` because its first locality rule lost the nested read, write and lexical receiver captures.

All 21 matching tests passed in `f605d10b` after capture handling. The runtime oracle executed both object identities at each of four call shapes against the accepted binary. All eight observations identified their own argument, and all eight exact static source assertions rejected the other argument. In the same registered check, the accepted CLI failed the exact-origin assertion on all nine generated scaling programs (three sizes for three shapes). Receipt `399eb59e`. An earlier diagnostic invoked the oracle with an incorrect fixture path and exercised no cases.

The final scale checks count indexed dispatches, visited nodes, examined graph edges and summary continuation work. Each also requires the selected result to have exactly its own origin and zero unknowns. The counts below passed the existing bound of at most 2.25 times the previous count when size doubles (`896688c6`). The complete library root passed in `2bfa4137`.

| Shape | 16 | 32 | 64 |
| --- | ---: | ---: | ---: |
| Many calls of one wrapper | 71 | 119 | 215 |
| Nested wrappers | 231 | 439 | 855 |
| Mutually recursive functions | 231 | 439 | 855 |

## Shared thrown terminal when the old exit still has a paired path

In this extension of the ruling's reproducer, the conditional throw has two inputs. Its right operand comes directly from `x` through nine module bindings. The left operand calls `wrap(y)`. The async function also calls `wrap(x)`.

```ts
export {};
declare const choose: boolean;
function wrap(v: string) { return v; }
const x = 'x', y = 'y';
async function first() {
    const a = wrap(x);
    const kept = a;
    throw kept;
}
first();
const p1 = x;
const p2 = p1;
const p3 = p2;
const p4 = p3;
const p5 = p4;
const p6 = p5;
const p7 = p6;
const p8 = p7;
const p9 = p8;
throw choose ? wrap(y) : p9;
```

For `--name x --sinks`, the accepted release and candidate report the same 13 results with byte-equal result records. Both answers are partial and contain exactly one unknown. The accepted release reaches the file exit at line 1 by entering `wrap(x)` on line 6 and leaving through `wrap(y)` on line 20. The candidate first reaches the rejection of `first` at line 5 by returning to line 6. The candidate's result for `p9` still shows all nine initializations from `x`. Selecting `p1` in the same file shows the remaining steps through the right operand to the file exit. Receipt `f3feb143`.

A same-position control replaces only `throw kept;` with `void  kept;` inside `first`. Selecting `x` then reports the original file exit with nine initializations, a select, a throw and an escape. Two runs have identical output bytes. The baseline and candidate SHA-256 prefixes were `384f28145c95` and `b941f38bb12e`. Receipt `6d397640`. Programs and raw answers are under `.cc/temp/v6/throw-reachable/` and `.cc/temp/v6/throw-reachable-control/`.

The old exit therefore fails the ruling's condition that it be reachable only through mismatched calls. Preserving the earlier public representative would require preferring the longer binding path over the first reachable exit under pairing. The second ruling admits this case and counts it separately.

## Run owner's ruling on a still-reachable thrown exit

Run owner's ruling. Record it in the evidence under its own heading, word for word.

**Use the first paired exit.** The rule for the shared thrown terminal is one rule, with no memory of what an earlier binary showed: the exit reported is the first one the paired walk reaches, in the traversal's order. A rule that prefers "the baseline's exit when still reachable" cannot be stated from the program alone, so it is not a rule.

This amends the first ruling's condition for the kind "thrown exit replaced". It no longer requires the pre-change exit to be unreachable under pairing. For each such request the classification shows: the pre-change answer's witness to its exit is unpaired (it enters a function at one call and leaves it at another); the candidate's exit is the first reached by a paired path to the same terminal; the outcome stays `partial`; and nothing else in the answer is new. Count separately the requests where a longer paired path still reaches the pre-change exit, and show one program for each of the two cases. Pin both in the focused test.

Everything else in the first ruling stands, including that other representative unknowns are not covered by analogy.

Decision record `answer:c6e7e7c4-6d83-4ce9-b2b8-9e6c7687bd6f`.

## Matching facts and traversal

The search reads the dispatcher's existing set of (call, function) pairs. The producing transfer adds exactly the same pair as before. The set moves to the graph so dropping the solver still leaves it available for the search. On this host each pair occupies 16 bytes before hash-table overhead. It occupied 4,456,448 bytes in the early solved census. The cutoff between original and solver-created calls is one 8-byte count. The synthetic calls made for array callbacks are identified by a sparse set of 8-byte call indices. At the early checkpoint that set occupied 73,724 bytes. The solver's collection methods currently dispatch no project callback.

For each eligible dispatch the search indexes the callee's entries, synchronous return and the call's interned source range. An argument or receiver step into an entry identifies the call. An unlabelled transfer from the return must lead to that call's exact result slot. Distinct functions at the same site keep separate lookup keys. Ambiguous keys stay free. Edges and nodes retain their existing layouts.

A parameter, receiver or binding used by a nested function is shared, including a write-only capture and an arrow's use of its enclosing receiver. The collector records just those identities in a sparse set (8 bytes per identity before hash-table overhead). A source-position lookup in the existing exception-region table locates the function that evaluates each expression or binding. Parameters, defaults, bodies and instance initializers establish owners. A catch changes where a throw goes and preserves its enclosing function's ownership. The owner adds one 8-byte function identity per existing region boundary. An uncaptured parameter, receiver, local binding, local expression or synchronous return is local. A field, element, rest-array storage, module binding, thrown slot, catch input or slot with uncertain ownership releases the pending call.

The witness queue carries either Free or the identity of a summary. The summary key includes its function, entry slot, restriction, marker reasons and surviving values. An exit and the caller waiting for it can arrive in either order. Their join resumes only the recorded site in its caller's mode. A nested or recursive call can reuse a summary already in progress. Growing a summary schedules newly available continuations on the same queue. Paths store pairs of witness segments so resuming a call shares the callee's steps. Public witnesses expand the segments iteratively. Source search reverses both boundary roles. The marker guard and the reason-filtered lookup used to recover selection sites still traverse the solver's unpaired graph.

| Free path | Why it combines callers | Behavior control |
| --- | --- | --- |
| Object field, array element, captured binding | Multiple invocations can address the same storage | Fields, elements, nested reads and writes, arrow receiver |
| Async result and await | The graph stores a function's resolution in shared storage | Async resolution and await from two calls |
| Thrown value and handler | Several calls can throw into one handler or host terminal | Catches and both shared-terminal programs |
| Accessor and implicit conversion hook | Lookups create calls at the operation's span. A conversion can call several hooks there and produces a computed result | Getter on two receivers and two numeric conversions using the same hook |
| Explicit and forwarded `super()` construction | These calls can use the derived class’s shared receiver as their continuation | Explicit and implicit derived constructors with a base replacement object |
| Generator | Iteration is deferred and the call returns a located unknown | Two generators and the yield operand |
| Escaped function | External code can enter the function and retain its results | Project invocation after passing the function to external code |

The possible targets of a call through a parameter or field still come from the context-insensitive solution. The callback dispatch test calls two different project functions through the same parameter.

## How the differential classifies an answer

`tools/value-flow-matching-diff.py` reads the strict comparator's complete byte differences or the two complete token JSONL streams. A changed request must preserve the selected root, selection, project, universe and assumptions. The classifier compares full result sites, including owner and key metadata, and full unknown sites, including reason, location and message. It compares witness steps separately. It requires each side's status and exit code to agree with its outcome.

For each byte difference, a diagnostic replay records actual dispatch and the entry, exit and global-slot boundaries along the old witness. Its unpaired output must reproduce the accepted binary's status and both output streams, after removing diagnostic lines. A changed request whose graph has zero project dispatches fails the check, which also proves byte identity for the subset without project calls. The trace resets at shared storage. The script compares an old public item and its exact witness to the traced item. It attaches the two call sites and function to a crossed witness and lists unmatched cases individually for reading. A changed thrown representative additionally requires a replay of the paired public answer. The first incoming edge to the shared terminal must give its reported exit. The trace of subsequent arrivals distinguishes an old exit that stays reachable.

To reproduce the diagnostic, apply `tools/value-flow-matching-audit.patch` to the candidate source in a disposable checkout and build the CLI there. Pass that executable to the script with `--audit`. The release and diagnostic have separate output directories. The diagnostic patch is used only for comparisons.

The existing generators produce the strict report and token streams consumed by these commands.

```sh
python3 tools/value-flow-matching-diff.py --audit "$audit" --strict "$report" --out strict-classified.jsonl
python3 tools/value-flow-matching-diff.py --audit "$audit" --tokens "$sample" "$old" "$new" --out token-classified.jsonl
```

The two ruling examples supply positive controls. Both produced just one changed item and identical bytes across repeated paired runs. The classifier proved one former exit unreachable and one still reachable (`c3a0ec80`). The focused Rust test passed both, including the selection where the paired file exit is already shortest (`946f6bc5`).

The matching root now also checks explicit and implicit `super()` with replacement receivers and a numeric conversion hook used at two sites. All 23 cases and the located-boundaries root passed in `f0a14372`.

## Existing expectations

In the basics fixture the sources of `resultA` previously had to include A and could include B. The new expectation is exactly A. The mirror row now requires exactly B for `resultB`. The fixture also excludes `resultB` from the sinks of `first`. The free `--returns` selection still requires A and B. The oracle enforces the same projection on its runtime fixture.

In the tagged-template test, `viaAlias` previously expected the strings arrays from sites x and y. It now expects x alone. `viaChosen` previously expected the object literal a and both arrays. It now expects a and y. The tagged-templates fixture previously expected both template arrays for each of `rendered`, `renderedAgain` and `valid`. The first two now expect only the first array and `valid` expects only the second. The old assertions failed in `65d4c324`. The tightened root passed in `c4daa638`.

The library's destructuring-helper scaling test expected 66 unknowns for the first caller at size 64. The two reads and that caller's own external call remain. The other 63 external calls left through a different caller's result. Library run `353803de` failed that assertion with 3. The updated assertion requires 3 at every size and retains all the solver work bounds.

The located-boundaries guard test formerly expected `a = identity({})` to be partial with the unknown of `b = identity(external())`. Run `8c639576` returned complete with just the object literal. The updated test requires that outcome, checks the full unknown witness on `b`, and still checks both directions at the shared parameter.

The receiver root previously expected `one` and `two` each to contain both receiver objects. The local `return this` now gives `one` just the object behind `alias` and `two` just `b`. Selecting `seen` or `this` inside the function still gives both. The four results `fromArray`, `fromRest`, `fromStrings` and `fromRaw` also formerly expected all four receivers. Each now expects its own array literal, rest array, template strings array or raw array, respectively. The old receiver assertions failed in `b8ce229f`.

Five value-limit tests had cross-caller expectations in `dba5cf31`. With 259 arguments, the sources of the first and last calls formerly included all 256 kept allocations. They now include just the first allocation and no allocations, respectively. Both calls still report the full parameter. For a call passing a mix of `o0` and a refused value, the former 256 sources reduce to `o0`. At the limit `r0` loses the external and generator unknowns of the two marker-bearing calls and becomes complete. Above the limit it loses those same two and retains the full-parameter unknown. Selecting the shared parameter still recovers the two markers in each program. The initial controls in `8046203e` failed before querying because their selection text ended before the parameter name. The corrected controls select the name inside its declaration.

For both the 255-site and 256-site CLI fixtures, the sinks of the first and last arguments formerly included the helper return, its parameter and every result binding. Each now includes the return, the parameter and its own result binding. The sources of the first and last result formerly included all 255 or 256 objects. Each now includes its own object. The four full answers from roots inside the shared function are identical to their V7a fixtures. The oracle’s missing-binary control also counts the new test, changing its expected number of skips from 33 to 34 (failed in `71241eaf`). The eight revised fixture answers were derived by deleting other call sites from the frozen JSON. The comparison still asserts every output byte.

## Differences against the accepted release

| Set | Requests | Byte-identical | Changed | Removed results | Changed witnesses of kept results |
| --- | ---: | ---: | ---: | ---: | ---: |
| Strict | 3,144 | 3,135 | 9 | 9 | 0 |
| V4d tokens | 9,218 | 9,205 | 13 | 19 | 1 |
| V4e-1 / V4e-2 / V4h-1 tokens | 744 / 576 / 1,502 | 744 / 576 / 1,502 | 0 | 0 | 0 |
| Collections / collection cap | 574 / 2 | 574 / 2 | 0 | 0 | 0 |
| Exceptions / exception cap | 440 / 2 | 440 / 2 | 0 | 0 | 0 |
| Expanded / generator | 562 / 2 | 562 / 2 | 0 | 0 | 0 |

Every removal and the single changed witness had a traced pair of different calls. No item required manual classification. Across the strict set and 13,622 token samples there were zero new results, changed or removed unknowns, outcome changes, corrections, thrown-exit replacements (including the still-reachable subcase), and `Internal` failures. The thrown programs above exercise both replacement categories outside those sets. The behavior suite separately exercises an unknown that disappears from one caller's answer.

Three strict removals came from the basics fixture. Its two calls illustrate the change.

```ts
const first = {tag: "A"};
const second = {tag: "B"};
function identity(value: unknown) { return value; }
const resultA = identity(first);
const resultB = identity(second);
```

Selecting `resultA` loses B, selecting `resultB` loses A, and the sinks of `first` lose `resultB`. The six other strict removals select either of two results of the same tagged-template function by name or position.

The changed witness came from token sample `b567b2f86cf449de`. In the sinks of `a`, the old witness for `typed` passed through the first tag's argument and the second tag's return. The candidate enters and leaves through the second tag.

```ts
const a = {tag: "a"};
function pass<T>(strings: any, value: T) { const s = strings; return value; }
const same = pass`${a}`;
const typed = pass<object>`x${a}`;
```

Strict comparison and classification receipts were `e055c425` and `92715f6e`. The V4d receipts were `1cbb822f` and `7817c6f1`. The remaining token receipts were `d05bd5b1` and `7c8beb6e`. The strict comparison ran both releases. The token comparison used the saved accepted outputs in `.cc/temp/v5/*-old.jsonl`. Full per-request proofs are in `.cc/temp/v6/final-*-classified.jsonl`. Each comparison restored the historical auto-accessors fixture from `d7e7067^` for its run and removed it on exit.

## Release pairs

Release `37289a5aab47` was built in `2fe33b89`. Each run used sampling 0, 14,000 MiB and 600,000 ms. The CPU speed limit was 100 before and after each process. Baseline instructions qualified for every pair.

| Root | Pair and order | Load before (baseline / candidate) | Instructions G (baseline / candidate) | Peak MB (baseline / candidate) | Wall seconds (baseline / candidate) | Receipt |
| --- | --- | --- | --- | --- | --- | --- |
| module-const | 1, baseline first | 3.27 / 3.11 | 382.323 / 381.963 | 5897.45 / 5831.45 | 60.96 / 60.31 | `fa77c3b8` |
| module-const | 2, candidate first | 3.02 / 3.57 | 383.002 / 382.013 | 5863.48 / 5840.35 | 60.27 / 60.41 | `683902f7` |
| class-returns | 1, baseline first | 3.13 / 2.95 | 381.653 / 382.313 | 5890.89 / 5857.29 | 61.11 / 61.51 | `37937f6e` |
| observe-target | 1, baseline first | 3.04 / 3.46 | 382.545 / 382.946 | 6002.39 / 5959.29 | 61.25 / 60.56 | `78dd4fe7` |

Mean instruction and peak differences were −0.674 G and −44.57 MB on module-const, +0.660 G and −33.60 MB on class-returns, and +0.401 G and −43.10 MB on observe-target. The full public answers of all three requests were byte-identical to the accepted binary.


## Final census and search timing

The separate diagnostic releases have SHA-256 prefixes `fabd3e47424c` (accepted source) and `c47d3dd80ba1` (candidate search and facts). Candidate build receipts are `6f2fdcda` and `b2ea72f2`. Each solved census frees its tables immediately after solving. Each timer run brackets the public witness search with two readings of the monotonic clock. Instruction pairs and wall medians use the plain release.

On module-const the raw census sum grew from 5,320,807,906 to 5,325,015,717 bytes. The lexical boundary vectors have 331,265 entries and space for 479,899. Charging their additional 8 bytes per live entry deducts 1,189,072 bytes of unused capacity from the raw difference. The adjusted increase is **3,018,739 bytes** against the 50 MB stop line. The capture set occupies 294,914 bytes, the callback set 73,724 bytes, and the dispatch index 4,456,448 bytes, previously charged to the solver. The final module search took 0.342521 s with two summaries. The baseline search took 0.026323 s. Receipt `f51492f6`.

| Root | Baseline search s | Candidate search s | Candidate summaries | Raw census delta B | Charged delta B | Candidate freed base B | Receipt |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| module-const | 0.026323 | 0.342521 | 2 | 4,207,811 | 3,018,739 | 1,694,679,040 | `f51492f6` |
| class-returns | 0.072178 | 0.485946 | 2 | 4,207,811 | 3,018,739 | 1,689,464,832 | `08a4e0ef` |
| observe-target | 0.002964 | 0.428080 | 1 | 4,207,811 | 3,018,739 | 1,700,302,848 | `31e21d49` |

The raw and length-charged census differences agree across all three roots. The class and observe diagnostic timers ran during desktop animation. The baseline class census took 141.28 s in that interval, against 62.70 s for the preceding candidate module census. A quiet-run attempt deferred before launching a query (`ae39ace4`).

## Instruction stop on predicate-mode

The first additional median run for predicate-mode took 98.22 s. A baseline control immediately followed to check whether this was a quiet observation. Both ran alone under the same profiling wrapper, with sampling disabled. The candidate came first. Its starting and ending one-minute loads were 2.90 and 4.42. The baseline’s were 4.42 and 4.59. The CPU speed limit was 100 at all four readings.

| Release | Instructions G | Wall s | Peak MB |
| --- | ---: | ---: | ---: |
| Candidate `37289a5aab47` | 388.226905 | 98.22 | 5,976.33 |
| Accepted `384f28145c95` | 385.234816 | 116.48 | 6,014.92 |

This was the first plain release pair on predicate-mode. The candidate retired **2.992089 G more instructions**, above the +2 G stop line. Its peak was 38.59 MB lower. The original admission rule counted this pair. The ruling below excludes it. The predicate-mode retry is recorded below. Receipt `9b7583c5`. Profiles are in `.cc/temp/perf-investigation/v6-final-predicate-mode-median-1/` and its `-control/` sibling. The validation sequence stopped at this measurement.

## Run owner's ruling on counting performance pairs

Run owner's ruling. Record it in the evidence under its own heading, word for word.

**Take the reverse-order pair when the machine is quiet, and do not count the pair you have.** Its runs took 98 and 116 s of wall time where a quiet run takes about 60 s, so the machine was busy whatever the processor limit and the load average said, and a busy machine inflates instructions unevenly. The rule for a counting pair gains a condition: the processor limit is 100, the baseline reads 388 G or less, and both runs finish in under 70 s of wall time.

The three roots you measured quietly show no cost: −0.67 G, +0.66 G and +0.40 G, with the search at 0.34 to 0.49 s. There is no reason yet to investigate `predicate-mode`.

What to do:

1. Resume the validation sequence now; it does not depend on this reading.
2. When the machine is quiet, run `predicate-mode` baseline first, then candidate, and if you can, a second pair candidate first. Judge the +2 G line on the counting pairs only.
3. If the counting pairs for `predicate-mode` exceed +2 G, stop and ask, with the search phase's time and the number of summaries for that root, because its answer has one unknown and no results and should cost the search almost nothing.
4. If the machine has not been quiet by the time everything else is done, finish and say so; the run owner's six-root pass on the final bytes then decides.

Decision record `answer:3bfcccf4-a25f-4b5c-b948-d7ca6d24ce67`.

## Six frozen corpus answers and quiet costs

The counts are results / unknowns. Each row with a quiet median gives all three plain release timings, their median, and the highest instructions and footprint growth among the three. Growth uses the freed footprint measured on the same root. The CPU speed limit was 100 at the start and finish of each counted observation. Launch and finish loads are in the individual profile directories.

| Root | Before | After | Outcome | Wall s (three runs) | Median s | Max G | Max growth MB | Receipt |
| --- | ---: | ---: | --- | --- | ---: | ---: | ---: | --- |
| module-const | 36 / 228 | 36 / 228 | partial | 60.31, 60.41, 62.15 | 60.41 | 384.007 | 4,235.62 | `2ffc270f` |
| class-returns | 37 / 228 | 37 / 228 | partial | 61.51, 61.09, 61.14 | 61.14 | 383.461 | 4,293.69 | `ad0779ba` |
| observe-target | 3 / 0 | 3 / 0 | complete | 60.56, 60.71, 61.06 | 60.71 | 383.160 | 4,258.98 | `ca3e5f46` |
| gateway-returns | 10 / 0 | 10 / 0 | complete | 60.69, 61.26, 61.83 | 61.26 | 382.329 | 4,172.65 | `b835d642` |
| factory-deps | 7 / 0 | 7 / 0 | complete | 60.44, 60.19, 60.80 | 60.44 | 382.487 | 4,203.42 | `26f3a6c0` |
| predicate-mode | 0 / 1 | 0 / 1 | partial | — | — | — | — | see predicate-mode measurements |

Every root retained every result and unknown. Module-const and class-returns each retain 220 external-code unknowns and eight full-slot unknowns. Predicate-mode retains one external-code unknown. There were zero removals, corrections and thrown-exit replacements. For the three paired roots the release outputs also match byte for byte. The other three match the accepted site lists, reasons, messages and outcomes recorded under `.cc/temp/perf-investigation/post-v7j-answers/` for release `384f28145c95`. Every repeat on the candidate matched its first answer byte for byte. The recorded corpus answers belong to the run owner.

Pairing removes a result only if it loses every witness. The three instrumented roots computed two, two and one summaries respectively. A two-caller exercise on the frozen corpus's `src/lib/agent-backends/claude/background-task-tracker.ts` shows how a result can survive. At line 158, `applyTaskMessage` passes its state to `reconcileWithLevelSignal`. The inner arrow `mutable` reads that helper's `state.tasks` at line 186. The captured parameter switches the search to Free, even on the branch that returns `state` directly at line 221.

With distinct initial states, the sources of both `afterA` and `afterB` contained both states on each release. The baseline's witness from the other caller used the early return at line 96. The paired search excluded that witness and reached the same state through lines 158 and 221. This exercise isolates one mechanism that preserves answers. The six-root comparison did not assign a cause to each retained item. The exercise kept the corpus function bodies and substituted `any` for two imported types. Receipt `77cfbcf2`.

Comparison receipt `03d10772`. Freed-base probes for gateway-returns, factory-deps and predicate-mode ran in `0a5a66e0`, `468d6961` and `7130b9b4`. Raw measurements and machine conditions are under `.cc/temp/perf-investigation/v6-*`. The measured production release was `37289a5aab47`. Subsequent edits cover test expectations, documentation and the wording of CLI help.

## Predicate-mode after the quiet-pair ruling

After the validation sequence, the processor speed limit was 100 and desktop animation was idle. The accepted baseline ran first, followed by final release `12bb6a1c7f6f`. No test binary or service was running from this worktree.

| Release | Wall s | Instructions G | Peak MB | One-minute load before / after |
| --- | ---: | ---: | ---: | --- |
| Baseline | 64.43 | 387.006 | 6,045.65 | 3.62 / 3.30 |
| Candidate | 112.52 | 386.885 | 6,007.11 | 3.30 / 3.82 |

Receipt `055ee2ee`. All four speed-limit readings were 100. The candidate exceeded 70 s, so the pair is excluded. The measured answers were byte-identical. Chrome’s renderer and graphics helper together used about one CPU core as the candidate finished. Neither order yielded a counting pair, and the busy desktop precluded a second pair after the ruling. Predicate-mode has no qualifying instruction delta or quiet three-run median. Under the owner’s ruling, the six-root acceptance pass on the final bytes decides this remaining measurement.

## Final validation receipts

The final release SHA-256 is `12bb6a1c7f6f69fb57557099bc9465a0088327779a7341854bd8fcef0cd5fca0`. The search and fact sources match the measured release. The strict comparison used the final binary. The token streams came from the measured candidate and were classified again with the final checker.

| Check | Registered run |
| --- | --- |
| Format and lint | `cdaf1137`, `9a82c15b` |
| Matching, located boundaries, basics and the CLI registry | `0fffe44a` |
| Library, including counted scaling | `272bd603` |
| All other value-flow integration roots, six files per batch except the final two | `b0a2370c`, `5a9e3e09`, `ef5a3120`, `8eb66d60`, `cfbd2b36`, `bf6581d7`, `91dfefbd`, `22871891` |
| Value-flow CLI alone | `c5b8ade4` |
| Runtime oracle, including all eight matching observations | `d9a2d70e` |
| Release library and release binary | `6d5522fe`, `4b20b8d1` |
| Strict comparison and classification | `8bf5a92a`, `d4c8c1a5` |
| Token classification, V4d and remaining samples | `27d836aa`, `0e868d4e` |
| First thrown exit controls and complete matching suite against the accepted binary | `db3cbbcc`, `38995fcb` |
| Six corpus answer comparisons | `03d10772` |

The accepted binary failed ten matching tests and passed thirteen controls for flows the search must retain. The candidate passed all 23. Failed development runs and the expectations they exposed are listed above.

## Post-review regression tests

Three further tests cover flows in both directions. In `pick(a, b, again)`, only the recursive call passes `b` into the returned parameter `a`. Selecting the result must include the argument originally passed as `b`, and selecting that argument must reach this caller's result. A scratch build that stopped when it re-entered its current summary passed the original recursive test. It failed the new one by returning only `'x'` and losing `'y'` (`a1808453`).

For `wrap(wrap(x))`, both witnesses must show the inner and outer argument steps in order. A separate project calls the same imported wrapper at identical line and column ranges in two files. Each caller must reach its own result in each direction. The unpaired release failed all three new tests (`04aeba43`). The reviewed search passed all 26 matching tests (`a7028dc9`). Format and lint passed in `19409efd` and `173d0c77`.
