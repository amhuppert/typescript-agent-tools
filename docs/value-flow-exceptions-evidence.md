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

## V4f-c first candidate, November 30

The reviewed solver linked **805 distinct hub-owning origins to 22,841 nonempty thrown exits in 3,031,286 pairs** on `module-const`. The diagnostic tagged destinations at `Graph::escape_thrown`, joined each destination to the origins its thrown slots held after solving, and counted each origin once at each destination. It also walked the actual outgoing edges of the instance allocated at `src/lib/state-store/sessions-repo.ts:421:9`. The generator call’s iteration deferral is a separate destination kind.

| Destination | Nonempty exits | Origin–exit pairs | Exits holding the line-421 instance |
| --- | ---: | ---: | ---: |
| Async host | 10,906 | 1,563,719 | 8,924 |
| Escaped function | 11,849 | 1,459,822 | 8,908 |
| Uncalled export | 64 | 7,476 | 44 |
| File | 22 | 269 | 0 |
| Generator iteration | 0 | 0 | 0 |

Of the hot hub’s **10,519 unknown targets**, 8,924 were async exits and 44 were uncalled exports. The remaining 1,551 comprised 920 ordinary external boundaries and 631 value-cap unknowns. Of its **8,956 hub targets**, 8,908 belonged to escaped functions whose thrown slots held this instance. One other escaped function held it by another route. The other 47 holders were 23 instances, 22 object literals and two arrays. The full breakdown by reason and operation is in `.cc/temp/perf-investigation/v4fc-head-detail/stderr.txt`. The two instrumented reviewed builds were `68bc7d36…` (exit attribution) and `163e460f…` (ordinary target breakdown).

Direct pairs occupy `graph.direct_escapes` and install two directed edges. Held pairs occupy `graph.held_escapes`, add a child to `graph.held_of` and install two hub edges. The edges also enter the adjacency and duplicate-edge indexes. The 1,807,136 inclusions in thrown slots belong to handler routing. Property-lookup replay has its own table, `watches.owner_parts`, keyed by property operation, visited origin and lookup part.

The first candidate gives external thrown slots a shared terminal. An incoming edge names its actual exit. A sinks walk reports the first reachable such witness. An escaping object or callable reaches one storage or entry unknown at its origin, which its ordinary hubs then share with its fields and held values. Generator iteration retains the existing edge to the unknown at its call. The reviewed build and candidate release used for the following CLI probes were `.cc/temp/perf-investigation/v4f-accepted-release-tsparse` (`4e92e6ae…`) and `.cc/temp/v4fc/candidate-tsparse` (`166ec5f0…`, release build `vrun-2ef4fbd9`).

| Frozen corpus query | Reviewed | First candidate |
| --- | --- | --- |
| Sinks at the line-421 `new` | 4,114 destinations and 55,554 unknowns | 4,114 destinations and 28,179 unknowns |
| Sources of `const { failure } = error` at `src/lib/specs/route-handlers.ts:4078:13` | 81 origins and 48,709 unknowns | 81 origins and 12,290 unknowns |

Both field answers include the object literal passed to the line-421 constructor at column 30. Both are partial. The candidate field answer has 9,692 external, 2,579 value-cap and 19 deferred-form unknowns. These are whole-query counts. Other escape routes and other possible receivers contribute. The raw JSON and conditions are under `.cc/temp/perf-investigation/v4fc-{head,candidate}-{hot,field}/`.

The failing scaling regression on the reviewed solver is recorded in `vrun-0fdc0acc`. Going from 16 to 64 async links and the same number of uncalled exports added 6,000 edges and 2,352 escape pairs with 16 allocations. With 32 allocations it added 10,608 edges and 4,656 pairs. The other 443 executed library tests passed.

| Solved allocation | Before V4f | Reviewed | First candidate |
| --- | ---: | ---: | ---: |
| Census sum, B | 5,358,045,256 | 5,762,374,460 | 5,656,350,657 |
| Graph edges | 16,911,699 | 24,468,275 | 18,377,853 |
| Edge vector capacity | 33,554,432 | 33,554,432 | 33,554,432 |
| Property lookup parts, B | 239,075,325 | 478,150,653 | 478,150,653 |

The first-candidate census binary was `.cc/temp/v4h2/v4fc-first-census-release-tsparse` (`3298253c…`). The hot hub retained 48 outgoing edges to other hubs and 1,547 to unknowns. Across the graph, the candidate retained 1,717,793 direct and 714,006 held escape pairs. Its census exceeded baseline by 298,305,401 B with hash tables counted at full allocation. The edge vector required zero capacity adjustment. The property lookup table alone contributed 239,075,328 B of growth. Its 3,727,428 live records exceed the preceding capacity of 3,670,016 by 57,412. The next capacity is 7,340,032. The candidate also retained 16,127,712 B of additional value storage and 16,020,823 B of handler tables. The census receipts are `.cc/temp/perf-investigation/{v4f-pre-census,v4f-review-census,v4fc-candidate-census}/stderr.txt`.

Four smaller census rows also grew by powers of two. The census charges all four increases in full. The two append-only vectors have wider records at the same capacity.

| Census row | Storage | Increase over the pre-V4f census |
| --- | --- | ---: |
| `solver.lookups` | `VecDeque` of pending property lookups, drained from the front during solving | 2,097,152 B |
| `graph.functions` | Append-only `Vec<Function>`. Each function gained its thrown-slot ID. | 1,048,576 B |
| `graph.resolution_slots` | Hash table keyed by async-result ID. The entry now includes its optional rejection slot. | 1,048,576 B |
| `graph.resolutions` | Append-only `Vec<Resolution>`. The async-return variant now carries a slot ID. | 524,288 B |

The candidate’s catch inputs held 72,889 values and markers in aggregate, compared with 72,898 on the reviewed solver. Identity-level routing verification, the classified comparisons and the runtime oracle are pending at the first-candidate cost gate.

### Alternating release pairs and owner decision

Both baseline runs on `.cc/temp/perf-investigation/v4h2-accepted-release-tsparse` (`fe9c43f7…`, `a1c1401`) qualified under the 368 G instruction limit. The first-candidate release was `166ec5f0…` in both pairs. Each request ran alone with `profile-run.sh`, a 600,000 ms timeout, 14,000 MiB and sampling disabled. macOS reported a 100% processor speed limit, all 16 CPUs available and a 100% scheduler limit at all four launches. The conditions and process measurements are under `.cc/temp/perf-investigation/v4fc-pair-{1,2}-{base,candidate}/`.

| Run order | Release | G instructions | Real s | Peak MB | Launch load, 1 / 5 / 15 min |
| --- | --- | ---: | ---: | ---: | --- |
| 1 | Baseline | 363.043 | 55.26 | 5,860.4 | 2.94 / 3.55 / 3.68 |
| 2 | Candidate | 381.864 | 59.90 | 6,336.9 | 2.53 / 3.34 / 3.59 |
| 3 | Candidate | 382.039 | 59.59 | 6,478.0 | 2.78 / 3.28 / 3.53 |
| 4 | Baseline | 362.499 | 56.00 | 5,885.7 | 3.23 / 3.30 / 3.52 |

The mean increases were **19.180 G instructions** against 12 G and **534.426 MB peak** against 150 MB. The census increase was **298.305 MB** against 200 MB. All use decimal units. The candidate reproduced the recorded `module-const` answer, including its 36 destinations and 228 located unknowns. Further solver work awaits the run owner's decision.

### Run owner's ruling on the first V4f-c candidate

Run owner's ruling. Record it in the evidence under its own heading, word for word.

**Measure the remaining costs on the frozen sources, change no production code, and report back with a question.** The stop lines and the routing contract stay in force. The first candidate stays frozen as it is: it did what the brief asked (6.09 M edges gone, answers kept), and what remains is a different cost.

Where things stand against the charter's ceilings, so the report can speak to them: on `module-const` the candidate is inside 400 G (382 G), at the edge of 60 s (59.6 to 59.9 s; the slowest root runs about 3 s behind `module-const`) and near 4,832 MB of growth (4,617 to 4,758 MB over a freed base of about 1.72 GB; other roots peak up to 180 MB higher). The stop lines are those ceilings less the spread between roots. Whether the remainder is removed, bounded, or put to the user as a ceiling decision depends on what it is. That is what this measurement is for.

Answer these, with throwaway builds and switches only:

1. **The property-lookup table (`watches.owner_parts`).** Its record layout and size per slot, its live records and capacity before V4f, as reviewed and on the candidate, and which operations and origins the 57,412 records over the old capacity come from. Say what a denser table (a higher load bound, as the duplicate-edge index got in V7i) or a smaller record would save in requested bytes and, by one footprint measurement of a throwaway build if it is cheap, in peak footprint. Do not ship it.
2. **Where the 19 G go.** By phase (facts, solving, search, free) with two-timestamp markers, and inside solving by cause, using counters: worklist steps and inclusions by slot kind against the baseline, the escape pairs that remain (1,717,793 direct and 714,006 held) by the kind of site, and lookup work caused by values that arrived through a thrown slot or a `catch` binding.
3. **What-ifs, each one throwaway switch, each measured once on `module-const` for instructions, peak footprint, inclusions, edges and the census sum:**
   - a thrown slot and a `catch` binding hold at most 32 values, then one `too_many_values` unknown (and the same at 64);
   - the rejection of an async result is routed only for a decided resolution, as on V4f's first candidate, with the new exit representation kept (this isolates what review round 1's fix costs now);
   - a value that reaches a `catch` binding does not flow on from it (not a candidate rule, only the size of what flows on).
4. From 1 to 3, the smallest set of changes that would put `module-const` under the three stop lines, and what each would change in answers.

Measurement rules as in the brief: pairs count only with a baseline run of 368 G or less; record `pmset -g therm` and the load with each run; a single run per what-if is enough because the counters decide. When done, put the results to the run owner as a question and wait.

## Frozen-source cost investigation, November 30

### Property lookups

The property-watch table suppresses replay of the same operation on the same owner in the same state. Its key is a property operation index and an origin index (two 64-bit words) plus an eight-bit lookup part, padded to 24 B. Its 32 B value is an `OwnerRead`. The largest variant stores a 24 B `Member` and four flags for unknown keys, descriptors, field data and own data. Some member variants carry a static string. A bucket holds a 56 B record aligned to 8 B, plus one control byte in the hash table. The capacity below counts usable records at its 7/8 load bound.

| Source | Live records | Peak live records | Capacity | Requested B |
| --- | --- | --- | --- | --- |
| Before V4f | 3,460,665 | 3,460,665 | 3,670,016 | 239,075,325 |
| Reviewed V4f | 3,727,477 | 3,727,477 | 7,340,032 | 478,150,653 |
| Frozen candidate | 3,727,428 | 3,727,428 | 7,340,032 | 478,150,653 |

Two counts identify what drove the resize and what happened to be inserted last. From before V4f to the candidate, the table gained **266,763** records. Exact loads and key-escape loads on class instances added 101,861 and 102,999. Three prototype load parts added another 39,463. At the end of solving, 57,412 surviving records were over the old capacity. Those last insertions span 14,755 property operation IDs at 11,325 source positions and 3,007 visited origins at 3,005 positions. They comprise 56,822 load parts and 590 store parts. Of the 43,580 parts on object literals, 21,434 are exact loads and 20,533 check whether the key escapes.

Three reads in `src/lib/conversations/transcript-render.ts`, at 463:9, 468:34 and 472:11, account for 1,424 each. The most frequent keys are `length` (2,955), `then` (1,802) and `constructor` (1,744). The largest groups by visited origin location are unknowns at `.next/types/cache-life.d.ts:3:1` (4,316) and `scripts/pre-merge-hermetic.test.ts:33:20` (1,211), and object literals at `src/lib/specs/authoring-service.ts:1330:10` (678) and `src/lib/specs/spine-test-fixture.ts:1676:26` (652). The tail tracks insertion order of live keys and excludes updates and deleted keys.

Lookup parts in the tail comprise 29,310 key-escape, 24,346 exact, 1,946 inherited, 1,698 primitive, 112 dynamic.

Visited origins in the tail comprise 43,580 `object_literal`, 5,857 `unknown`, 3,280 `array_literal`, 1,796 `async_result`, 1,692 `literal`, 438 `array_method_result`, 429 `prototype`, 274 `instance`, 38 `map`, 14 `rest`, 6 `set`, 6 `computed`, 2 `function`.

The high-water mark would occupy 88.87% of 4,194,304 buckets. With the current record, a table allowing 90% occupancy could save **239,075,328 B** on this request if it can retain that bucket count through deletions. That would leave the frozen candidate about 59.23 MB above the baseline census. The footprint comparison below measures a smaller record. Probe cost at 90% occupancy remains unmeasured.

A throwaway build instead stored the two indices as checked 32-bit integers and interned complete, equality-compared `OwnerRead` states behind a 16-bit index. It saw 16 distinct states. The key took 12 B and the record 16 B. The table requested 142,606,333 B and the state vector 498 B, saving **335,543,822 B** at the same capacity. Its single census-build peak was 5,896.5 MB against 6,406.3 MB for the control, a 509.8 MB reduction. The probe uses checked narrowing and a linear search on state insertion. A production representation would need a defined path for inputs exceeding the compact indices.

### Instructions by phase

The marker-only binaries bracketed each operation with readings of retired process instructions (`proc_pid_rusage`) and monotonic time. Each pair used marker-only binaries. The solver was dropped at its normal return point, and facts and graph after answer assembly. The remainder includes project loading, selection, output and other process teardown. Both baseline runs qualified. Decimal G instructions and seconds below are means of the alternating pairs. Differences are computed before rounding.

| Bracket | Baseline G | Candidate G | Change G | Baseline s | Candidate s |
| --- | --- | --- | --- | --- | --- |
| Facts | 102.366 | 103.033 | +0.667 | 10.859 | 11.083 |
| Solving | 148.020 | 165.504 | +17.483 | 33.695 | 37.347 |
| Search and answer assembly | 0.167 | 0.156 | -0.011 | 0.032 | 0.028 |
| Free solver | 0.808 | 0.884 | +0.075 | 0.313 | 0.343 |
| Free facts and graph | 5.302 | 5.254 | -0.049 | 1.901 | 1.913 |
| Remainder | 105.426 | 105.868 | +0.442 | 9.056 | 8.710 |
| Total | 362.091 | 380.699 | +18.608 | 55.855 | 59.425 |

Solving accounts for 17.483 G of the 18.608 G marker-build increase (94%). The corresponding uninstrumented frozen-release increase was 19.180 G. Search and destruction together account for under 0.016 G of the marker-build difference.

### Work inside solving

One pop removes one queued (slot, origin) arrival. For every slot kind, the number popped equaled the final number of inclusions. The solver tick also counts other scheduled work. Of the 2,597,332 additional pops, 1,807,073 occurred in thrown slots and 72,889 in catch inputs. Expression, field, unknown and variable slots account for another 709,459.

| Source | Solver ticks | Worklist pops / inclusions | Property access invocations | Invocations with receiver transferred through a catch binding |
| --- | --- | --- | --- | --- |
| Before V4f | 42,980,286 | 23,746,900 | 4,034,275 | 1,498 |
| Reviewed V4f | 50,423,422 | 26,268,324 | 5,157,938 | 1,059,300 |
| Frozen candidate | 47,439,560 | 26,344,232 | 5,156,417 | 1,058,169 |

<details>
<summary>All slot kinds, including unchanged counts</summary>

| Slot kind | Before V4f, pops = inclusions | Candidate, pops = inclusions | Change |
| --- | --- | --- | --- |
| thrown | 0 | 1,807,073 | 1,807,073 |
| expression | 11,955,205 | 12,314,523 | 359,318 |
| field | 6,067,547 | 6,207,964 | 140,417 |
| unknown | 1,226,637 | 1,335,908 | 109,271 |
| variable | 1,368,706 | 1,469,159 | 100,453 |
| caught | 0 | 72,889 | 72,889 |
| return | 226,961 | 228,698 | 1,737 |
| escape_hub | 354,292 | 355,915 | 1,623 |
| prototype_link | 6,300 | 7,324 | 1,024 |
| this | 94,545 | 95,500 | 955 |
| keys | 148,712 | 149,485 | 773 |
| callee | 277,828 | 278,595 | 767 |
| elements | 488,496 | 489,197 | 701 |
| computed | 162,609 | 162,871 | 262 |
| receiver | 64,701 | 64,747 | 46 |
| invoked | 191,308 | 191,316 | 8 |
| array_method_result | 4,868 | 4,875 | 7 |
| getter | 194 | 198 | 4 |
| map_values | 12,848 | 12,850 | 2 |
| map_keys | 29,445 | 29,446 | 1 |
| set_elements | 29,095 | 29,096 | 1 |
| array_literal | 57,427 | 57,427 | 0 |
| async_result | 28,804 | 28,804 | 0 |
| class | 225 | 225 | 0 |
| constructed | 1,047 | 1,047 | 0 |
| entry | 738 | 738 | 0 |
| entry_pair | 91 | 91 | 0 |
| fields | 176,965 | 176,965 | 0 |
| function | 102,215 | 102,215 | 0 |
| instance | 1,044 | 1,044 | 0 |
| iterator_values | 4,464 | 4,464 | 0 |
| json_module | 6 | 6 | 0 |
| literal | 472,098 | 472,098 | 0 |
| map | 977 | 977 | 0 |
| map_iterator | 224 | 224 | 0 |
| namespace | 200 | 200 | 0 |
| object_literal | 172,678 | 172,678 | 0 |
| prototype | 15,692 | 15,692 | 0 |
| rest | 495 | 495 | 0 |
| set | 1,194 | 1,194 | 0 |
| symbol | 3 | 3 | 0 |
| template_raw | 8 | 8 | 0 |
| template_strings | 8 | 8 | 0 |
| thrown_exit | 0 | 0 | 0 |

</details>

The provenance probe labels the first new inclusion of a receiver identity on both existing and late identity-transfer edges. A catch-binding transfer replaces an earlier thrown label. In the candidate, 1,058,169 of 5,156,417 property accesses read a receiver transferred through a catch binding. None retained only a thrown label. Relative to baseline, 1,056,671 of the 1,122,142 extra accesses had a catch label. A property operation creating a different identity begins a new path, so this measures direct ancestry. Suppressing all onward catch flow also captures indirect effects and reduces the access count by 1,078,350 to 4,078,067. These counters locate the work. They count arrivals and lookups independently of instruction timing.

The direct-pair count groups each distinct (value, unknown) by the operation described by the destination, including external, deferred and value-limit variants of the operation.

| Direct escape site | Pairs |
| --- | --- |
| Call and callee overflow | 574,388 |
| External property read | 469,377 |
| Property lookup with escaped or external owner | 375,947 |
| Value-set overflow | 119,246 |
| Iteration | 107,418 |
| Await | 25,691 |
| JSX factory | 23,496 |
| Async return | 14,439 |
| Property write to unknown storage | 6,327 |
| Origin leaving through thrown slot | 805 |
| Uncalled export | 482 |
| Field initialization | 107 |
| Generator yield | 70 |
| Total | 1,717,793 |

A held pair connects a holder to a held origin. Grouping by the source slot of the transfer that first inserted the pair gives the storage or return operation responsible.

| First held transfer | Pairs |
| --- | --- |
| field | 589,896 |
| elements | 59,693 |
| return | 39,130 |
| async_result | 23,841 |
| prototype_link | 1,035 |
| map_values | 134 |
| getter | 69 |
| iterator_values | 62 |
| set_elements | 60 |
| expression | 57 |
| map_keys | 29 |
| Total | 714,006 |

The largest holder groups are object literals (557,028), functions (58,085), array literals (33,650), array-method results (26,209) and instances (24,297). Full direct message × reason and holder kind × held kind counts are in the detailed candidate receipt. The insertion-source receipt also counts first transfers for direct pairs, including 1,481,843 from expressions, 4,493 from thrown slots and 805 from the shared terminal.

### Isolated switches and their answers

Each row is one `module-const` process on the same captured project. The switch build includes the counting allocator and a destructive solved census. Compare instructions and peak within this table using its own control. Plain release pairs below determine stop-line results. The census counts hash tables at their full requested sizes. The append-only edge vector retained its original capacity in every row, so it received no length adjustment. Every row reproduced the recorded partial answer of 36 destinations and 228 located unknowns.

| Switch | G instructions | Peak MB | Inclusions | Edges | Solved census B | Lookup calls | Catch-binding inclusions |
| --- | --- | --- | --- | --- | --- | --- | --- |
| control | 391.313 | 6,406.3 | 26,344,232 | 18,377,853 | 5,656,350,529 | 5,156,417 | 72,889 |
| cap32 | 386.959 | 6,111.9 | 24,564,800 | 17,612,267 | 5,390,257,674 | 4,308,625 | 16,558 |
| cap64 | 387.197 | 5,893.7 | 25,006,963 | 17,786,971 | 5,395,672,541 | 4,476,796 | 29,273 |
| decided | 376.438 | 5,939.2 | 24,424,724 | 17,350,385 | 5,387,417,980 | 4,167,810 | 8,235 |
| cut | 379.616 | 5,939.9 | 24,952,106 | 17,240,679 | 5,388,388,677 | 4,078,067 | 0 |
| packed | 389.525 | 5,896.5 | 26,344,232 | 18,377,853 | 5,320,806,683 | 5,156,417 | 72,889 |

The switch-build control differs from the frozen-candidate census by 128 B. Temporary diagnostic maps used only for instrumentation are excluded from the solved sum. The catch-cut sum includes the private collection slots introduced by that switch. The census and macOS peak footprint measure separate quantities.

- **32 or 64 origins per thrown slot and catch binding.** The existing fullness rule keeps the first distinct modeled origins, accepts reason markers separately, and makes one located `too_many_values` site on overflow. At 32, 3,411 thrown slots and 110 bindings filled. At 64, 3,296 and 107 filled. In a function with 80 branches of the form `if (choice === i) throw {tag:i}`, querying `observed` in `try { fail(0) } catch (e) { const observed = e }` returned 80 candidate origins on the control, 32 or 64 on the capped builds. Both caps added the overflow unknown at the function. Both retained the existing external unknown. They keep the rejection connections but change which identities the handler can name.
- **Decided resolutions only.** `const payload = {tag:1}; async function fail(){ throw payload } const original = fail(); void original.catch(() => {}); try { await original } catch(e) { const observed = e }`. The frozen rule included the payload in `--sources` of `observed`. Requiring decided fulfillment removed the sole known origin. Both answers retained one external unknown. This repeats the review-round-1 rejection defect. On the corpus, the switch reduced thrown inclusions from 1,807,073 to 382,599 and catch-binding inclusions from 72,889 to 8,235.
- **Suppress flow onward from catch.** `const payload = {tag:1}; try { throw payload } catch(e) { const observed = (e as {tag:number}).tag }`. Sources changed from partial with one known origin and two external unknowns to complete with zero origins. The switch collected 28,985 incoming values and markers on unobserved slots and disabled each consumer of the real binding. It measures work downstream of catching and is unsuitable as a routing rule.
- **Compact property records.** The throwaway kept the full equality test for every lookup state. The corpus graph, inclusions, lookup calls and raw answer bytes matched the control. Its intended effect is on storage alone.

The reduced corpus answers were compared by `diag/answer.py`. Small program source and raw answers are in `diag/examples/{cap,decided,cut}/`. These checks cover the diagnostic examples and the measured root. The strict differential and the runtime oracle remain pending at the cost gate.

With instrumentation held fixed, the facts-end to solve-end bracket fell by 5.081 G at cap 32, 4.124 G at cap 64, 13.960 G with decided-only rejection, and 10.772 G when catch flow stopped. Compact records alone saved 0.899 G in that bracket. The switch results overlap because rejection routing supplies catch bindings that property operations then use.

### Cost gate and owner decision

The three plain diagnostic comparisons used the frozen pre-V4f release as baseline, each in baseline–switch, switch–baseline order. Every baseline was at or below 368 G. Instructions and peak come from these plain binaries. The census differences use the corresponding instrumented binary against the original 5,358,045,256 B baseline. The stop lines are +12 G instructions, +150 MB peak and +200 MB solved census.

| Plain throwaway | Baseline G | Throwaway G | Change G | Change in peak MB | Change in solved census MB |
| --- | --- | --- | --- | --- | --- |
| Decided resolutions only | 362.385 | 368.940 | +6.555 | +21.191 | +29.373 |
| Compact lookup records | 362.350 | 382.674 | +20.324 | -16.710 | -37.239 |
| 64-origin cap and compact records | 362.536 | 379.995 | +17.460 | -77.249 | -130.144 |

The combined census process retired 386.901 G instructions and peaked at 5,862.1 MB. Its solved census was 5,227,900,855 B, with 25,006,963 inclusions and 17,786,971 edges. It retained the cap-64 graph and the recorded `module-const` answer. The paired comparison measures the two changes together.

Each cap also ran alone without the counting allocator or compact records, in one pair per cap. The sequence used the last preceding baseline, cap 32, cap 64 and a closing baseline. These are single observations for the bounded-precision alternatives.

| Single-switch pair | Baseline run | Baseline G | Switch G | Change G | Change in peak MB | Change in solved census MB |
| --- | --- | --- | --- | --- | --- | --- |
| cap32 | confirm-cap64-compact-2-pre | 361.830 | 377.809 | +15.979 | -15.442 | +32.212 |
| cap64 | caps-final-pre | 361.760 | 378.480 | +16.720 | -2.531 | +37.627 |

A single switch sufficed for cost alone. Decided-only rejection cleared all three limits and dropped a runtime-reachable thrown identity. Suppressing onward catch flow also produced a wrong complete answer. Both conflict with the routing contract. Compact records preserved the measured answers and brought peak and census below their limits, with 8.324 G instructions remaining over the allowance. Keeping every rejection edge and combining the 64-origin cap with compact records still exceeded the instruction allowance by 5.460 G. The observed bound changes handler answers as well.

The owner decision is whether to scope work on the solve cost of the 1.06 M catch-derived property accesses while retaining the reviewed routing, or take a precision or time-ceiling decision to the user. The measured evidence establishes the memory saving of compact records. The cost of an exact optimization of those lookups remains open. Production sources remain at the first-candidate checkpoint.

### Diagnostic receipts

Each process ran alone through `bash .cc/temp/perf-investigation/profile-run.sh` with 600,000 ms, 14,000 MiB and sampling disabled. The launcher checked for test binaries and recorded `pmset -g therm`, load and executable SHA-256 before each request. Every launch reported 100% CPU speed, 100% scheduler limit and 16 available CPUs. Each receipt is under `.cc/temp/perf-investigation/v4fc-diag-<run>/` with `conditions.txt`, raw JSON, stderr and the exit record.

In `.cc/temp/v4fc/diag/`, `binary-hashes.txt` identifies the throwaway releases. `phase.py`, `details.py`, `pair-kinds.py`, `switch.py` and `packed.py` contain the measurement patches. `tail-counts-cand.tsv` lists every surviving insertion over capacity with its property, owner, lookup part, locations and insertion order. The three detailed builds use the original census sources for `a1c1401`, reviewed `840aaa4` and the frozen candidate. The marker builds and plain releases supply the paired instruction results. The worktree source diff matched the pre-investigation snapshot byte for byte (SHA-256 prefix `7af1db68`).

<details>
<summary>Launch conditions and absolute measurements, in run order</summary>

| Run | Binary SHA-256 prefix | G instructions | Real s | Peak MB | Load 1 / 5 / 15 min |
| --- | --- | --- | --- | --- | --- |
| counts-pre | 96c0c93e | 396.764 | 60.86 | 5,869.6 | 3.90 / 4.54 / 4.72 |
| counts-reviewed | fc7c8733 | 429.261 | 70.48 | 7,044.5 | 3.63 / 4.30 / 4.61 |
| counts-cand | f8b4a056 | 418.351 | 66.53 | 6,425.0 | 2.95 / 3.96 / 4.46 |
| pair-kinds | ae2aeed3 | 393.526 | 63.15 | 6,410.3 | 3.20 / 3.84 / 4.37 |
| control | ae2aeed3 | 391.313 | 62.33 | 6,406.3 | 3.20 / 3.74 / 4.30 |
| cap32 | ae2aeed3 | 386.959 | 60.14 | 6,111.9 | 3.87 / 3.87 / 4.30 |
| cap64 | ae2aeed3 | 387.197 | 60.35 | 5,893.7 | 3.49 / 3.77 / 4.24 |
| decided | ae2aeed3 | 376.438 | 58.93 | 5,939.2 | 3.90 / 3.81 / 4.22 |
| cut | ae2aeed3 | 379.616 | 59.00 | 5,939.9 | 3.43 / 3.71 / 4.15 |
| packed | 81d42f22 | 389.525 | 61.17 | 5,896.5 | 2.97 / 3.54 / 4.06 |
| marker-1-pre | 3e03dca4 | 361.652 | 55.59 | 5,880.5 | 2.94 / 3.42 / 3.98 |
| marker-1-cand | e48a5bfe | 380.393 | 59.20 | 6,221.4 | 3.09 / 3.40 / 3.93 |
| marker-2-cand | e48a5bfe | 381.004 | 59.65 | 6,210.0 | 3.18 / 3.32 / 3.86 |
| marker-2-pre | 3e03dca4 | 362.530 | 56.12 | 6,009.4 | 3.15 / 3.28 / 3.80 |
| confirm-decided-1-pre | fe9c43f7 | 362.717 | 55.38 | 5,870.9 | 2.88 / 3.21 / 3.70 |
| confirm-decided-1-cand | fe75ef9a | 369.127 | 56.03 | 5,904.1 | 2.52 / 3.07 / 3.62 |
| confirm-decided-2-cand | fe75ef9a | 368.752 | 56.85 | 5,921.1 | 2.66 / 3.02 / 3.56 |
| confirm-decided-2-pre | fe9c43f7 | 362.052 | 55.68 | 5,911.9 | 2.61 / 2.98 / 3.51 |
| confirm-packed-1-pre | fe9c43f7 | 363.079 | 55.68 | 5,890.3 | 2.91 / 3.03 / 3.47 |
| confirm-packed-1-cand | 0300508d | 382.693 | 59.31 | 5,849.5 | 2.94 / 2.99 / 3.42 |
| confirm-packed-2-cand | 0300508d | 382.655 | 59.03 | 5,847.3 | 2.64 / 2.88 / 3.35 |
| confirm-packed-2-pre | fe9c43f7 | 361.621 | 55.18 | 5,839.9 | 3.52 / 3.11 / 3.40 |
| cap64-compact-census | 81d42f22 | 386.901 | 59.37 | 5,862.1 | 3.43 / 3.20 / 3.42 |
| confirm-cap64-compact-1-pre | fe9c43f7 | 363.241 | 55.80 | 6,097.6 | 2.83 / 3.10 / 3.36 |
| confirm-cap64-compact-1-cand | 0300508d | 380.832 | 58.00 | 5,962.4 | 2.65 / 2.98 / 3.30 |
| confirm-cap64-compact-2-cand | 0300508d | 379.159 | 57.63 | 5,850.8 | 2.87 / 2.99 / 3.28 |
| confirm-cap64-compact-2-pre | fe9c43f7 | 361.830 | 55.29 | 5,870.1 | 2.83 / 2.95 / 3.24 |
| cap32-release | fe75ef9a | 377.809 | 56.79 | 5,854.6 | 2.83 / 2.91 / 3.21 |
| cap64-release | fe75ef9a | 378.480 | 57.17 | 5,837.4 | 2.94 / 2.91 / 3.19 |
| caps-final-pre | fe9c43f7 | 361.760 | 55.16 | 5,839.9 | 3.00 / 2.93 / 3.17 |

</details>

### Run owner's ruling on finishing the frozen candidate

Run owner's ruling. Record it in the evidence under its own heading, word for word.

**Finish this run on the frozen first candidate. The memory lines are met by the next increment, and the instruction line is replaced by a six-root pass that the charter's ceilings decide.**

Your measurements settle what remains:

- Memory is one table. Compact property-lookup records save 335.5 MB and put peak footprint at the baseline. That is layout work behind the watches owner with unchanged answers, and it gets its own reviewed increment directly after this run. Do not put it in this one.
- Time is solving: 17.5 of the 18.6 G, and 1.06 M of the 1.12 M extra property accesses read a receiver that came through a `catch` binding. That is the routing doing what it should on a corpus where a `catch` binding holds 70 values on average. A cap of 32 or 64 does not reach the line and changes what a handler can name; routing only decided resolutions reaches it and loses the flow review round 1 restored. Neither is adopted, and an exact optimization of those lookups is not started here.
- The stop lines were the ceilings less a guessed spread between roots. I measured the spread instead: all six roots on your compact throwaway (`0300508d…`, the first candidate with compact records), each alone, processor limit 100 and load 2.8 to 3.0. Every root keeps its recorded answer, in 381.8 to 384.0 G instructions (ceiling 400 G), 59.2 to 59.8 s (ceiling 60 s) and peaks of 5,833 to 6,001 MB, which is 4.1 to 4.3 GB of growth (ceiling 4,832 MB). Receipt: `.cc/temp/perf-investigation/v4fc-packed-six.txt`. So the candidate with compact records is inside all three ceilings, with almost nothing left on time.

For this run that means:

1. The first candidate (`166ec5f0…`) is the candidate. Change no solver code further.
2. The three stop lines are recorded as missed on this candidate alone, with this ruling; acceptance criterion 5 is met by that record. State plainly in the evidence and in your result what the candidate measures against each line, and that it is accepted against the ceilings only together with the compact records, by the run owner's six-root pass on the final bytes.
3. Complete everything else the brief asks: routing verification against `tests/value_flow_exceptions.rs`, the behavior tests for the three points that must stay true, the scaling test, the runtime oracle, the strict and token comparison with its classification against V4f's binary, the design and guide entries for the rule you chose (a shared terminal for external thrown slots, one storage or entry unknown per escaping object or callable), the plan entry and the evidence.
4. Keep the investigation section as it is; it is the basis of the next increment. Add, for that increment, what a production compact record needs that the throwaway did not have: a defined failure for an index beyond 32 bits and for more than 65,536 states, as V7d did for its limits.

### V4f-c acceptance boundary

On `module-const`, frozen candidate `166ec5f0…` missed **all three** stop lines against the pre-V4f release `fe9c43f7…`. The instruction and peak deltas are means of the two qualifying alternating pairs. The census delta is the end-of-solve allocation difference.

| Measure | Candidate minus baseline | Stop line | Over line |
| --- | ---: | ---: | ---: |
| Retired instructions | +19.180 G | +12 G | 7.180 G |
| Solved census | +298.305 MB | +200 MB | 98.305 MB |
| Peak footprint | +534.426 MB | +150 MB | 384.426 MB |

The owner accepts the candidate against the charter ceilings **only together with compact property-lookup records**, on the strength of the six-root pass on `0300508d…`. All six answers matched on those bytes. The worst measured root for each ceiling took 384.0 G instructions, 59.8 s, or about 4.3 GB of growth. The ceilings are 400 G, 60 s and 4,832 MB. The six absolute measurements and conditions are in `.cc/temp/perf-investigation/v4fc-packed-six.txt`. The memory change belongs to the next reviewed increment. Its production representation needs defined failures for a property or origin index beyond 32 bits and for more than 65,536 distinct lookup states, following V7d's treatment of representation limits.

### Differential against reviewed V4f

The strict set used `4e92e6ae…` and `166ec5f0…` directly. All 3,144 requests matched in status, stdout and stderr. The token sets replayed both directions at every recorded position against those same releases. The classifier's `--thrown-exits` mode loads each configured TypeScript program and its project dependencies, recognizes an actual `ThrowStatement`, and checks every differing answer. Each comparison run restored the historical fixture from `d7e7067^` and removed it afterwards. [Comparison script](../tools/value-flow-exceptions-differential.mjs)

| Set | Requests | Without a throw, all identical | Byte-identical | Changed exit | Changed storage |
| --- | ---: | ---: | ---: | ---: | ---: |
| Strict | 3,144 | 3,140 | 3,144 | 0 | 0 |
| V4d tokens | 9,218 | 9,112 | 9,218 | 0 | 0 |
| V4e-1 tokens | 744 | 744 | 744 | 0 | 0 |
| V4e-2 tokens | 576 | 576 | 576 | 0 | 0 |
| V4h-1 tokens | 1,502 | 1,502 | 1,502 | 0 | 0 |
| V4h-2 collections and cap | 576 | 2 | 576 | 0 | 0 |
| V4f exceptions and cap | 442 | 0 | 427 | 13 | 2 |
| Expanded V4f exceptions and generator supplement | 564 | 0 | 547 | 13 | 4 |
| **Total** | **16,766** | **15,076** | **16,734** | **26** | **6** |

The original and expanded exception samples overlap. The 32 differing requests cover 17 distinct selectors and directions. Every difference was confined to the unknowns array. Known origins, destinations, their witness paths, outcome and other response fields matched. There were zero corrections, zero unclassified differences and zero `Internal` failures.

- **Thrown exit, 26 requests.** In `fixtures/value-flow/exceptions/main.ts`, `function fail() { throw payload }` is passed to `runOutside(fail, payload)`. The same payload is also thrown from a rejecting function and by another module. Its sinks used to list the file and three async exits. They now give one reachable thrown exit at `fail` on line 3. Its other external operations and destinations still appear.
- **Escaped storage, 6 requests.** In the same program, `const generatorPayload = { origin: "iteration" }` on line 137 is thrown by `async function* asyncRecords() { throw generatorPayload }` on line 141. The sources of its `origin` field moved the host uncertainty from line 141 to the object on line 137. The generator iteration boundaries are present on both sides.

The paired token JSONL files, `strict.json`, the per-request classifications in `classified.json` and the registered comparison verdicts are in `.cc/temp/v4fc/final/`.

### Routing and final-answer assertions

Two assertions about external thrown exits in `tests/value_flow_exceptions.rs` changed. Every existing assertion about a catch binding's contents and the bindings reached by a thrown value kept its reviewed expectation.

| Existing case | Reviewed unknown expectation | Frozen candidate expectation |
| --- | --- | --- |
| External callback throws | At the external call `register(() => { throw payload; })` | At the escaped function `() => { throw payload; }` |
| Await catches rejection and async return bypasses its try | Host exits on lines 3 and 4, at `fail` and `relay` | One host exit on line 3, at `fail` |

In the added regression, `fail` throws `payload = { detail: stored }`, `relay` awaits it, and an uncalled async export awaits `relay`. A separate caller catches the rejection from `relay`. The catch still holds the object and the object's sinks still include the observed binding. Its sinks are partial with a host exit at `fail`. Sources of `payload.detail` include the known stored object and an external unknown at the payload's allocation. Sinks of `stored` reach that same unknown. In the synchronous control, a handler catches the object before any exit. Its sinks, its field read and the stored value's sinks are all complete.

All six frozen corpus roots on `166ec5f0…` reproduced their recorded V4f answers. In manifest order their destination/origin and unknown counts are 3/0, 10/0, 0/1, 7/0, 37/228 and 36/228. The five additional release processes ran individually, with the original qualifying run reused for `module-const`. The comparisons are in `.cc/temp/v4fc/final/six.txt`. `observe-target` on the frozen candidate alone took 61.42 s. The owner's six-root ceiling result applies to the compact build.

The negative controls exercised each final-answer assertion independently. Without the shared terminal's search witness, the chain's `--sinks` incorrectly answered complete while still reaching the handler. Without the escaping object's storage link, both the field read and the stored value's sinks incorrectly answered complete. Before V4f, the chain's catch had zero known origins, and the caught-before-exit control incorrectly reported a deferred throw on all three queries. The reviewed release reported three external sites for the chain. The frozen release passed all nine checks in `.cc/temp/v4fc/final/negative.txt`. The two omitted operations were switches in a disposable copy. The production sections of the worktree solver matched the frozen snapshot byte for byte. The final test-only edit counted the exit witness table and checked the intermediate size on both axes.

The scaling test counts graph edges and the sum of direct/held escape pairs, external thrown-slot witnesses, thrown-origin registrations and constructor `new.target` registrations. Each chain length also supplies that many uncalled exports. The cells below give edges / records. Adding 48 links and 48 exports cost exactly **1,344 edges and 144 records** at all three object counts. Adding 48 objects cost **960 edges and 192 records** at each chain length. The reviewed solver failed this assertion in `vrun-0fdc0acc`.

| Distinct thrown allocations | 16 links | 32 links | 64 links |
| --- | ---: | ---: | ---: |
| 16 | 797 / 117 | 1,245 / 165 | 2,141 / 261 |
| 32 | 1,117 / 181 | 1,565 / 229 | 2,461 / 325 |
| 64 | 1,757 / 309 | 2,205 / 357 | 3,101 / 453 |

The corpus catch census resolves the nine-entry aggregate difference. At the end of solving, both releases had **the same 70,751 known origin inclusions across all 1,037 catch bindings**, compared per binding as multisets of full source sites. Both retained 1,037 `external_code` and 521 `unsupported_semantic_form` markers. Nine bindings each lost a `too_many_values` marker (589 to 580). This was the only change to the solved binding sets. A marker represents a reason, so losing one marker can remove many located unknowns from a query. The paired throwaway builds `1fdb3c42…` and `d6a63c0a…` wrote the binding's source location and each origin or marker before search. The nine affected source locations and raw binding sets are in `.cc/temp/v4fc/final/bindings-delta.txt` and `{reviewed,candidate}-bindings.jsonl`. The process receipts are in `.cc/temp/perf-investigation/v4fc-bindings-{reviewed,candidate}/`.

V4f put an object thrown by an escaped function on that function's escape hub. The object inherited every reason the function had escaped, including `too_many_values` when a full slot turned the function away. On V4f-c the function's thrown slot reaches the shared external terminal. The object's sinks report the function exit, and its field reads report possible external writes at the object. Both reasons are `external_code`, whichever exit the function escaped through.

For `--sources` at the catch binding in `src/lib/session-alignment/snapshot.ts:220:16`, both releases returned a partial answer with the same single instance from line 172. V4f reported 2,802 unknowns (2,580 `too_many_values` and 222 `external_code`). The frozen candidate reported 16, all `external_code`. The paired responses and process receipts are in `.cc/temp/perf-investigation/v4fc-advice-snapshot-{reviewed,candidate}/`.

This generator produces the comparison program with 300 distinct arrow expressions assigned to one binding. The last function throws the object.

```js
const program = [
  "export {};",
  "const payload = { detail: 123 };",
  "let pool: () => void;",
  ...Array.from({ length: 299 }, (_, i) => `pool = () => ${i};`),
  "pool = () => { throw payload; };",
  "const read = payload.detail;",
].join("\n");
```

V4f reported `too_many_values` at `pool` for both `--sinks` of `payload` and `--sources` of `read`. The candidate reported one `external_code` at the throwing arrow for the sinks and one at `{ detail: 123 }` for the read. All four answers were partial, and both reads retained the literal `123`. No strict or token-sample request lost a `too_many_values` unknown. The classifier would flag such a removal for review because it accepts only removed `external_code` witnesses at recognized exits.

A separate callable regression throws `const f = (arg: unknown) => arg` from a file with no project call to `f`. The sources of `arg` are partial with one `external_code` at the arrow and no known origins. Sinks of `f` are partial with one `external_code` at the file. In the disposable negative controls, omitting the per-origin escape registration made the parameter complete, and omitting the terminal's search witness made the callable's sinks complete. The comparison programs and JSON answers are in `.cc/temp/v4fc/final/advice/`.

### Validation receipts

All 45 value-flow integration roots passed. The exception root ran 39 tests before review and 40 after the callable regression was added. The runtime oracle passed all 34 harness tests with zero skips, including 24 exception observations explained by their originating values. The exception root covers rejection through both `await` and async `return` on observed promises, the sync and async generator iteration boundaries, and field reads after project `Error` construction. The six-root comparisons and the frozen-candidate cost pairs used the release binaries named above.

| Registered check | Passing verdicts |
| --- | --- |
| Format | `vrun-6d3cbc28` |
| Lint | `vrun-03665201` |
| Exception integration root | `vrun-66fde083` |
| Library | `vrun-9ca600ff` |
| Other value-flow roots in six batches | `vrun-ab66c174`, `vrun-310b9124`, `vrun-406ffe6b`, `vrun-ac1bcde3`, `vrun-f75f4e35`, `vrun-47f0db1e` |
| Value-flow CLI alone | `vrun-3716252a` |
| Runtime oracle | `vrun-8407c709` |
| Strict replay and classification | `vrun-677d4ecd`, `vrun-6c7e9e0d` |
| Token replay, reviewed and candidate | `vrun-3735eb8c`, `vrun-c4a48d87`, `vrun-3feccb7a`, `vrun-78f88e71` |
| Negative controls and scaling counters | `vrun-3df5ebcf` |

The focused run `vrun-dd0dc2ea` exposed the two reviewed exit expectations listed above and an over-specific draft assertion expecting a storage witness on the thrown object itself. The final assertion checks that witness on the field read and the stored value. In the first negative-control run (`vrun-02604ca1`), the behavioral counterexamples reproduced, then the scaling replay picked up the earlier library executable during its rebuild. The passing replay used the rebuilt library. Lint `vrun-1a978cc7` flagged the test’s counter-index loop. The final test iterates the counters directly. All verdicts, including the earlier passes and failures, are retained in `.cc/temp/v4fc/final/`.

After review, format (`vrun-7d2f2bbb`), lint (`vrun-3d6efbaf`) and the exception integration root (`vrun-7a054257`) passed. The advisory probe (`vrun-3133f69b`) recorded the callable negative controls and the 300-function comparison on both releases. Its initial run (`vrun-c4feb937`) used name selection for an arrow parameter and received `not_found`. The successful replay and regression select its declaration by position. Receipts are in `.cc/temp/v4fc/final/advice/`.
