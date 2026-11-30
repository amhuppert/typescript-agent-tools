# V4f exception flow

## How values reach a handler

A throw transfers the operand’s identity. A catch protects exactly its try block. Its own clause and finally block run outside that protection. A bindingless catch consumes the completion. The catch input includes a located `external_code` unknown for runtime failures and external calls. Witnesses identify both the throw and the binding. [ECMA-262 ThrowStatement](https://tc39.es/ecma262/#sec-throw-statement) · [TryStatement](https://tc39.es/ecma262/#sec-try-statement)

Each function has an internal thrown slot beside its return slot. Function bodies and defaults belong to that function. An instance initializer runs with the explicit or implicit constructor. Static code, computed names and heritage execute around the class. A dispatched synchronous call connects its callee’s thrown slot to the handler at the operation. This includes constructors, getters, setters and callbacks. A synthesized super call shared by several new expressions forwards to the derived constructor, which connects to each calling site. [EvaluateCall](https://tc39.es/ecma262/#sec-evaluatecall) · [InitializeInstanceElements](https://tc39.es/ecma262/#sec-initializeinstanceelements)

The resolution entry for an async function records its fulfillment and rejection slots. Await transfers a rejection to its own handler. Returning the promise from an async function transfers its rejection directly to the returning function. Escaped functions use their existing escape hubs, and uncalled exports use their external entries. A module or script exposes uncaught values at the file. An async function exposes a possibly unhandled rejection at its declaration, even when another path awaits it. [Await](https://tc39.es/ecma262/#await) · [Promise Resolve Functions](https://tc39.es/ecma262/#sec-promise-resolve-functions) · [HostPromiseRejectionTracker](https://tc39.es/ecma262/#sec-host-promise-rejection-tracker)

The read-only tsz reference was `crates/tsz-binder/src/binding/declaration.rs::bind_try_statement`. Its protected block, catch variable, catch body and finally body have distinct flow entries. V4f takes those lexical boundaries. It omits the narrowing CFG’s normal-exit labels and finally continuation copies because this analysis is flow-insensitive. Facts keep ordered source-position boundaries so calls synthesized after syntax release can find the same handler. The existing return representation supplied the pattern for a capped graph slot owned by each function.

One construction correction preserves the concrete receiver when a project class directly extends the configured library’s `Error`. Its super call can supply the instance on which project fields initialize. The ordinary external-base uncertainties still appear alongside the field value. [Error constructor](https://tc39.es/ecma262/#sec-error-message)

## Behavior and runtime evidence

The initial seven exception tests failed because the selected catches had no origins (`vrun-7e16879e`). They passed on the core (`vrun-736c14c0`). The expanded test run against the baseline failed all 28 positive cases (`vrun-7f59e849`). The three scaling shapes also failed on missing origins at size 16 (`vrun-69abe0b8`). Each shape checks the final source count and counts solver steps, value inclusions and graph edges at 16, 32 and 64.

`tests/value_flow_exceptions.rs` checks sources and sinks across nested handlers, calls, accessors, callbacks, both constructor forms, class evaluation, async relay and await, external callback entry, uncalled exports and top-level and host escape. It also checks the 255, 256 and 257 origin boundary. The kept-boundary cases assert the baseline’s locations for disposal, async iteration, promise methods and statics, and generator methods.

The pinned emitter and Node executed 22 tagged observations in `fixtures/value-flow/exceptions`. The baseline explained zero by origin, the core 17 and the full implementation all 22. The host fixture also receives the exact object thrown through an external callback, an unawaited rejection and a top-level module failure. Reports are under `.cc/temp/v4f/oracle-{red,core,new}.json`.

Two existing expectations in `tests/value_flow_located_deferrals.rs` failed in `vrun-7342c14a`.

- `a_nullish_read_inside_try_leaves_the_catch_its_own_unknown` still has zero caught project origins. Its sole catch unknown changed from `unsupported_semantic_form` to `external_code`.
- `a_thrown_value_escapes_at_its_throw_and_a_catch_binding_is_its_own_unknown` became `a_caught_value_reaches_its_binding_beside_the_external_unknown`. The object’s sinks formerly ended at an unsupported throw and now complete at the binding. The catch sources formerly listed only the unsupported catch and now include the original allocation and the catch’s external unknown.

The runtime harness also pins the number of compiler-dependent tests skipped in its intentionally missing-binary child process. Adding the exceptions fixture raises that inventory from 32 to 33. The old count failed in `vrun-c553f19a`. Updating the inventory changed no flow expectation or production binary.

## Early cost on module-const

The accepted binary at `a1c1401` has SHA-256 prefix `fe9c43f7`. The core binary is `a854fc08`. It contains the handler index, synchronous dispatch and catch inputs. It predates rejection, instance initializers, thrown-slot escapes and the Error receiver correction. Each direct request ran alone through `profile-run.sh` with 600,000 ms, 14,000 MiB and sampling disabled. Peak is the process footprint in decimal MB. Load gives the one-, five- and fifteen-minute averages at launch.

| Pair | Binary | G instructions | Real s | User s | Sys s | Peak MB | Load |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | Accepted | 366.531 | 57.03 | 63.85 | 9.30 | 6,158.9 | 2.88 / 4.07 / 4.55 |
| 1 | Core | 364.141 | 55.82 | 63.79 | 8.48 | 6,105.4 | 2.39 / 3.71 / 4.38 |
| 2 | Core | 363.999 | 56.03 | 64.23 | 8.48 | 6,178.9 | 2.63 / 3.58 / 4.29 |
| 2 | Accepted | 364.479 | 56.85 | 64.15 | 8.74 | 6,217.9 | 2.59 / 3.41 / 4.19 |

| Solved graph | Accepted | Core |
| --- | ---: | ---: |
| Census bytes | 5,358,045,256 | 5,375,859,692 |
| Slots | 7,545,832 | 7,649,177 |
| Full slots | 7,245 | 7,245 |
| Value inclusions | 23,746,900 | 23,753,785 |
| Edges in use | 16,911,699 | 17,062,700 |
| Edge vector capacity | 33,554,432 | 33,554,432 |

The repeated baseline census is 40 B above the brief’s prior baseline. The mean footprint fell 46,196,736 B. The unadjusted census rose 17,814,436 B, including 15,976,791 B for the handler tables. No capacity discount was needed. The core census began at load 2.03 / 3.12 / 4.02 and the baseline census at 3.04 / 3.21 / 3.99.

| Solved slot family | Count | Inclusions | Mean | Maximum | Full |
| --- | ---: | ---: | ---: | ---: | ---: |
| Accepted catch bindings | 1,037 | 1,037 | 1.000 | 1 | 0 |
| Core catch bindings | 1,037 | 1,047 | 1.010 | 4 | 0 |
| Core function thrown slots | 102,440 | 14,584 | 0.142 | 19 | 0 |
| Core thrown slots including top levels | 107,759 | 14,648 | 0.136 | 19 | 0 |

The baseline has no thrown slots. The raw pairs and instrumented censuses are under `.cc/temp/perf-investigation/v4f-*`. The load log and row deltas are `.cc/temp/v4f/core-measure.log` and `core-summary.txt`.

The full library exposed an additional scaling regression in the existing `null_prototype_stores_and_reads_are_linear_work` test (`vrun-01fa06cc`). Its program repeatedly calls the same two helpers from the same top level. Distinct call-site witness steps on otherwise identical thrown-slot transfers made duplicate-edge lookup examine 10,277, 28,709 and 90,149 edges and values at 64, 128 and 256 repetitions. Synchronous dispatch now connects the callee’s thrown slot directly to the handler, as ordinary dispatch connects return slots. Calls that reach the same pair of slots share an edge. Throw statements, catches and awaited rejections retain their witnesses. The early measurement predates this correction.

## Deferred forms

A disposal scope retains the located declaration deferral. Async iteration, rejection from dynamic import, promise methods and statics, and generator protocol methods keep their prior treatments. A catch whose head is a destructuring pattern retains the existing pattern boundary. This increment does not narrow caught values by type or predict which statement executes first. All six production roots remain the run owner’s acceptance check.

## Counted work after the repeated-call correction

The library passed in `vrun-6d919d0b`. The existing repeated-call test examined 6,371, 12,707 and 25,379 transfers at 64, 128 and 256 repetitions. Each entry below gives the counts at 16, 32 and 64 functions. The test asserts the source count at each size and permits at most 2.25× growth on each doubling. The raw counts are in `.cc/temp/v4f/work-counts.txt`.

| Program | Solver steps | Value inclusions | Edges |
| --- | --- | --- | --- |
| Chain, first caller catches | 238 / 462 / 910 | 173 / 333 / 653 | 134 / 262 / 518 |
| Many throwers called in one try | 313 / 617 / 1,225 | 248 / 488 / 968 | 149 / 293 / 581 |
| One thrower called by many catching functions | 416 / 816 / 1,616 | 347 / 683 / 1,355 | 277 / 549 / 1,093 |

## Answer comparison

The strict runner replayed 3,144 requests against the accepted release and the corrected debug build (`6c038831…`). All exit statuses and output bytes matched. The family script loads each fixture’s parsed TypeScript configuration, follows its imports and walks the program’s implementation source trees. It recognizes `ThrowStatement` and `CatchClause` nodes, so a comment, string or call to `p.catch` cannot qualify a program. Declaration files and external libraries are excluded. The strict and token runs each restored the historical `auto-accessors-replacement-define` fixture from `d7e7067^` for comparison and removed it afterwards. The script verifies token positions and directions, compares status, stdout and stderr, and fails on an outside-family difference, an unclassified difference or an internal error. [Family script](../tools/value-flow-exceptions-differential.mjs)

The frozen candidate release (`322b39ee…`) answered 13,058 token requests. Across both sets, all 15,010 requests outside the exception family matched byte for byte. Among the 108 changes, 104 route a thrown value or report its catch uncertainty, one reports a full slot and three correct the receiver of a project Error subclass. Every request completed without an internal error. The aligned comparison and individual changes are in `.cc/temp/v4f/classified.json` and `inspected.json`.

| Set | Requests | Outside family | Byte-identical | Routed | Full slot | Correction | Internal |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Strict | 3,144 | 3,128 | 3,144 | 0 | 0 | 0 | 0 |
| V4d tokens | 9,218 | 9,088 | 9,217 | 1 | 0 | 0 | 0 |
| V4e-1 tokens | 744 | 744 | 744 | 0 | 0 | 0 | 0 |
| V4e-2 tokens | 576 | 546 | 576 | 0 | 0 | 0 | 0 |
| V4h-1 tokens | 1,502 | 1,502 | 1,502 | 0 | 0 | 0 | 0 |
| V4h-2 collections | 574 | 0 | 569 | 5 | 0 | 0 | 0 |
| V4h-2 cap | 2 | 2 | 2 | 0 | 0 | 0 | 0 |
| V4f exceptions | 440 | 0 | 339 | 98 | 0 | 3 | 0 |
| V4f cap | 2 | 0 | 1 | 0 | 1 | 0 | 0 |
| **Total** | **16,202** | **15,010** | **16,094** | **104** | **1** | **3** | **0** |

- **Routed flow.** In `function fail() { throw payload; } try { fail(); } catch (e) { const one = e; }`, sources of `one` gain the original payload allocation. The catch’s own unknown changes to `external_code`.
- **Full slot.** The cap fixture calls one function with 257 conditional throw sites, each throwing a distinct object literal. In `try { fail(0); } catch (error) { const observed = error; }`, sources of `observed` now include `too_many_values` from the saturated slot. The behavior test also checks the adjacent limits.
- **Corrected construction.** In `class ProjectError extends Error { detail = payload; }` followed by `throw new ProjectError()`, the previous sources of the construction had only the external-base unknown. Sources now include the allocated instance. Selecting the field declaration now finds `payload` and its sinks on the constructed receiver. The runtime fixture observes the original object when it reads the caught error’s `detail`.

## Final module-const measurements on the throttled host

Both runs of the final release (`322b39ee…`, build `vrun-bcbbd83c`) exceeded 376 G and triggered the referral below. The owner excluded both pairs because the paired accepted release exceeded its quiet baseline on each run. They used the same direct request and profiler arguments as the early gate. No test binary was running. Peak is in decimal MB.

| Pair | Binary | G instructions | Real s | User s | Sys s | Peak MB | Load |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | Accepted | 393.182 | 185.20 | 166.94 | 39.41 | 6,244.3 | 3.48 / 7.11 / 9.67 |
| 1 | Final | 378.284 | 163.11 | 175.73 | 30.31 | 5,952.1 | 8.54 / 7.75 / 9.40 |
| 2 | Final | 392.747 | 179.21 | 173.01 | 36.38 | 6,089.6 | 4.69 / 6.59 / 8.64 |
| 2 | Accepted | 382.854 | 165.81 | 161.54 | 32.27 | 6,157.8 | 6.09 / 6.85 / 8.39 |

Mean peak footprint fell 180,224,000 B. The larger final peak represents about 4,370 MB growth over the stated 1.72 GB freed base, against the 4,832 MB ceiling. The accepted binary averaged 388.018 G in the final pairs and 365.505 G in the early pairs. The final candidate averaged 385.515 G. During the first final baseline replay, macOS reported a 41% CPU speed limit and 261,118 involuntary context switches, versus 19,220 on the first early baseline. These shared-machine timings leave quiet-machine wall time unverified. Receipts are under `.cc/temp/perf-investigation/v4f-final-*`, with load and power readings in `.cc/temp/v4f/final-measure.log` and `final-power.txt`.

| Final solved graph | Accepted | Final |
| --- | ---: | ---: |
| Census bytes | 5,358,045,256 | 5,410,567,344 |
| Slots | 7,545,832 | 7,690,749 |
| Full slots | 7,245 | 7,270 |
| Value inclusions | 23,746,900 | 24,354,575 |
| Edges in use | 16,911,699 | 18,275,341 |
| Edge capacity | 33,554,432 | 33,554,432 |

The census rose 52,522,088 B against the 200 MB line, with zero vector discounts. The `held_escapes` hash set accounts for 17,825,792 additional bytes and counts in full. The handler index adds 16,020,823 B and the reverse held-value map adds 7,666,976 B. The final instrumented build was `3d82866d…`, launched at load 4.42 / 5.95 / 7.75. Its freed footprint was 1,699,557,376 B.

| Final solved slot family | Count | Inclusions | Mean | Maximum | Full |
| --- | ---: | ---: | ---: | ---: | ---: |
| Catch bindings | 1,037 | 8,257 | 7.962 | 135 | 0 |
| Function thrown slots | 102,440 | 382,663 | 3.735 | 141 | 0 |
| Thrown slots including top levels | 107,759 | 383,020 | 3.554 | 141 | 0 |

Relative to the accepted binary the final graph has 1,363,642 additional edges and 607,675 additional inclusions. The census identifies the storage cost. It does not attribute retired instructions to a particular operation. A quiet replay of the identical binaries would separate the host effect from repeatable candidate cost. If a code change is needed, one target to measure is the cost of connecting empty thrown slots to external escape hubs, preserving replay when a value eventually arrives.

At referral, format (`vrun-e8d47f28`), lint (`vrun-f00a3875`), the three touched roots (`vrun-c8677278`), the library (`vrun-6d919d0b`), the first eight additional value-flow roots (`vrun-3a77630d`) and the strict set had passed. The remaining tests and token comparison were paused for the owner’s decision. No worktree test binary remained running at referral.

## Run owner's ruling on the final pairs

Run owner's ruling. Record it in the evidence under its own heading, word for word, so the reviewers judge against it.

**These two pairs do not count against the instruction stop line. Continue the remaining checks now, and repeat the pairs when the machine is quiet.**

Why they do not count: the pre-change binary itself read 393.2 and 382.9 G in these pairs, against 362 to 367 G on every quiet run, and wall time was 163 to 185 s against 54 to 58 s. `final-power.txt` shows the processor limited to 41% of its speed, and the load average was 4 to 9. A throttled, loaded machine inflates instructions for both binaries, and the two pairs disagree in sign (the candidate is 14.9 G below the baseline in one and 9.9 G above it in the other). What does not move says the cost is modest: the census sum rose 52.5 MB, inclusions 2.6% and edges 8%, no thrown slot or `catch` binding is full, and on the quiet core pairs the candidate read 364.0 and 364.1 G against 364.5 and 366.5 G.

The instruction stop line, restated so that it survives a loaded machine:

- a pair counts only if its pre-change run reads 368 G or less; record `pmset -g therm` and the load average with each run;
- on two counting pairs, the candidate's mean may be at most 12 G above the pre-change mean, and no candidate run may read above 376 G.

The two memory stop lines are unchanged, and both passed.

What to do:

1. Continue now with the token comparison and its classification, the remaining test roots, the runtime oracle, the surfaces and the documents. None of them depends on the reading. A test that fails only by a timeout while the processor is limited is rerun once, not treated as a defect; say so where it happens.
2. Before finishing, repeat two alternating pairs with the frozen binaries when the processor limit is back at 100 and the load average is under 3. If they pass the restated line, record them as the final measurement.
3. If the machine has not been quiet by the time everything else is done, do not wait for it: finish, and state in the evidence and in your result that the final instruction pairs are missing and why. The run owner's six-root pass on a quiet machine then decides the ceilings before any commit.
4. If a counting pair crosses the restated line, ask again with the numbers.

## Validation after the ruling

The final source candidate passed format, lint, the full library, the CLI registry and all 45 value-flow integration roots. The 42 roots outside the two touched value-flow files and the CLI root ran in six alphabetical batches. The CLI then ran alone. Each batch finished within fifteen minutes and passed on its first run. The generated CLI registry reference matched. Full receipts are in `.cc/temp/v4f/checks/` and `.cc/temp/v4f/library-after-call-fix.txt`.

| Check | Command Center receipt |
| --- | --- |
| Format and lint | `vrun-e8d47f28`, `vrun-f00a3875` |
| CLI registry, exception flow and located deferrals | `vrun-c8677278` |
| Library | `vrun-6d919d0b` |
| Other value-flow roots | `vrun-3a77630d`, `vrun-df55c1a3`, `vrun-df134c37`, `vrun-27075bfd`, `vrun-5b802d8b`, `vrun-fbeda299` |
| Value-flow CLI alone | `vrun-e0512acc` |
| Runtime oracle, including 22 exception observations and 22 static cases | `vrun-20ffdb0c` (34 executed, 34 passed, zero skipped) |

## Quiet instruction pairs and handoff

The final counting instruction pairs are missing. At the first isolated replay opportunity after the oracle, 23:41:40 EST on November 29, `pmset -g therm` reported a 100% speed limit, and `uptime` reported 4.40 / 7.03 / 10.77. The one-minute load exceeded the owner's limit of 3. A lower reading during the oracle could not serve as an isolated corpus run. The power and load receipt is `.cc/temp/v4f/v4f-quiet-p1-pre-power.txt`. Under the ruling above, the run owner’s six-root pass on a quiet machine decides the ceilings before any commit. The final process check found no worktree test binary running.

## Review corrections on November 30

The release submitted for the first review was `322b39ee…`. Six regressions failed in `vrun-1d9e49ca` on missing data in the final answers. Direct await and async adoption of an observed project promise had zero payload origins. Sinks of payloads thrown by synchronous and asynchronous generators, a function called from a generator and a `yield*` delegate had no located boundary. All six passed on review debug binary `18677a2f…` (`vrun-cc55027d`).

- When a known async result arrives at an await or async return, the solver now routes its possible rejection before probing `constructor` or `then`. The existing probe still decides the fulfillment contribution. In the runtime fixture, `original.catch(() => {})` observes the promise, then both `await original` and `await adoptObserved()` receive the original object. The expanded fixture executed all 24 tags on the first candidate but could explain only 20 by origin after the shared promise escaped. [ECMA-262 Await](https://tc39.es/ecma262/#await)
- Generator dispatch connects the callee’s thrown slot to the existing row-16 unknown at the generator call. The async host exit also applies to an async generator. The fixture advances a generator that delegates to another generator calling a throwing function, and uses `for await` to advance an async generator. Both runtime catches check the exact payload. Static sinks report the deferred iteration boundary. [GeneratorResume](https://tc39.es/ecma262/#sec-generatorresume) · [AsyncGeneratorResume](https://tc39.es/ecma262/#sec-asyncgeneratorresume)
- A missing handler table now fails the operation with `Internal` naming the file. A bindingless catch has a table entry that successfully consumes the exception.
- The classifier flags a sinks answer that becomes complete without a result witnessing a throw or catch. Replaying the original generator regression against the old classifier yielded “routed”. The revised classifier flags that same frozen pair for review. The raw regression and classifier receipts are under `.cc/temp/v4f/review2/`.

A separate diagnostic establishes the scope of the Error construction correction outside the sampled sets. In `class E extends Error {} const observed = new E()`, the accepted binary supplied only the external-base unknown. The review candidate also supplies the constructed instance. This example contains no throw or catch. In the two-site diagnostic, `a()` and `b()` throw distinct instances of `D extends Error`. A catch protecting only `a()` lists both allocations, because construction shares the class receiver. The files and comparison outputs are `.cc/temp/v4f/review2/error-{only,sites}*`. As a control, selecting the first of two `new D()` expressions for `class D extends Base {}` with a project-defined `Base` reports both allocations on the accepted and review binaries (`project-base-sites-{accepted,review}.json`). The guide explains this limit on interpreting a catch’s allocation list.

The review candidate matched all 3,144 strict requests byte for byte, with zero internal errors. Applying the strengthened classifier to the saved first-candidate token answers preserves all 108 classifications above. The fresh review token sample covers every selected identifier and closing call/element token of the expanded exception fixture (562 requests) plus both directions on the minimal generator regression. Of these 564 requests, 435 were byte-identical to the accepted binary, 126 changed to routed flow or its generator iteration boundary, and three changed through corrected Error construction. No slot filled in this supplement, no difference remained unclassified and neither binary reported an internal error. In the minimal generator case, the accepted sinks answer ended at the throw, the first candidate incorrectly answered complete with no sinks, and the review candidate reports the iteration boundary at `g()`. Receipts are `strict.json`, `hardened-first.json`, `fixture-classified.json`, `lost-class.json` and `gen-{pre,first,review}.jsonl` in `.cc/temp/v4f/review2/`. These supplemental samples overlap the first-candidate set.

### Review candidate validation and cost handoff

All 37 exception tests passed. The full library, all 45 value-flow roots, the CLI registry, format and lint passed. The isolated CLI root passed, and the registered runtime oracle executed all 34 tests with zero skips. The exception fixture verified 24 runtime tags by origin and 24 static cases, with zero unknown or assumption excuses. The review checks required no timeout retry.

| Check | Command Center receipt |
| --- | --- |
| Format and lint | `vrun-2dbd370d`, `vrun-6c0619b3` |
| Exceptions, then CLI registry and located deferrals | `vrun-cc55027d`, `vrun-1b6b362d` |
| Full library | `vrun-2d60494b` |
| Additional value-flow roots in alphabetical batches | `vrun-ffc7f34b`, `vrun-d989bdde`, `vrun-a739945a`, `vrun-8198b994`, `vrun-f6ca70d5`, `vrun-1bd4d44e` |
| Value-flow CLI alone | `vrun-e5873fa5` |
| Runtime oracle | `vrun-00f21253` |

The core counters and release measurements above are first-candidate evidence. The two counting instruction pairs are still missing. At the isolated replay opportunity after review validation, 00:15:34 EST on November 30, the processor speed limit was 100% and the one-minute load was 3.61 (five- and fifteen-minute averages 3.90 and 4.80). The ruling requires a load under 3. The frozen-binary replay therefore did not start. The owner’s quiet six-root pass decides the ceilings before any commit. The power and load receipt is `.cc/temp/v4f/review2/quiet.log`. The historical comparison fixture was removed and the final process check found no worktree test binary running.

**Performance handoff for the reviewed source.** Build a release from the current reviewed source and record its SHA-256 before running either the owner's six corpus roots or any quiet instruction pairs intended to measure this revision. The review fix can install a rejection edge even when an await or async return has a deferred fulfillment lookup. The accepted comparison binary is `fe9c43f7…`. At handoff, both `target/release/tsparse` and the candidate selected by `.cc/temp/v4f/review2/quiet-pairs.sh` (`.cc/temp/v4f/final-tsparse`) hash to `322b39ee…`, the first candidate. The reviewed changes were validated with debug binary `18677a2f…`. Record the reviewed release's path and hash with the measurements so the owner can identify which code ran.

At 00:23 EST on November 30, an isolated replay of the frozen baseline started at 100% processor speed and load 2.63 / 2.84 / 3.89. It retired 368.556 G instructions, above the 368 G counting limit (59.14 s real, 65.09 s user, 10.08 s sys, 6,098.6 MB peak). Before the candidate run, load reached 3.38 / 3.02 / 3.89 at 100% speed. The replay ended there. Final counting pairs remain missing. The run log and per-run power readings are in `.cc/temp/v4f/advice/quiet.log` and the adjacent power files.

### Generator defaults for future generator work

In `function* g(x = fail()) {}`, a throw from `fail()` reaches a catch around `g()` before the caller receives an iterator. A Node probe confirmed the caught object was the original payload without any call to `next()`. On reviewed binary `18677a2f…`, the catch had zero project origins and its own `external_code` unknown. The payload’s sinks reported `unsupported_semantic_form` at `g()`. Future generator work should route exceptions from parameter initialization to the synchronous call handler while retaining the iteration boundary for body exceptions. Pin both paths with the same payload and separate catches around creation and iteration. Probe receipts are under `.cc/temp/v4f/advice/`. [ECMA-262 EvaluateGeneratorBody](https://tc39.es/ecma262/#sec-runtime-semantics-evaluategeneratorbody)
