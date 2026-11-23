# C-V0d: value-flow design checkpoint

**C-V0 remains failed; V4 remains gated.** Retain the request-local ownership
boundaries provisionally and attribute fact-storage growth before changing the
solver architecture. The marked reproduction terminates inside `Facts::collect`,
before solving, root projection or search. Demand-driven expansion remains the credible fallback,
not an implementation authorized by this checkpoint. This is a diagnostic and
design deliverable, not a passing envelope result.

The accepted failure is C-V0c candidate 1, tree
`055a9715d47642b38a5b18a63034d1ed0e62abaf`: `observe-target` ended after
60.887690636 seconds with SemanticMemoryLimit and no returned root. Its
4,184,530,944-byte same-child lifetime RSS is not growth above a loaded baseline.
Nothing here overwrites that evidence or the six frozen requests. The original
process has no phase trace; attribution below comes from same-request diagnostic
reproductions, not a retroactively measured phase of that original process.

## Scope and operating conditions

Reviewed accepted V3af implementation on the source-bound C-V0c inputs, active
Alignment, `ENVELOPE.md`, the C-V0d plan, preparation owner addenda and the
algorithm/resources/alternatives in `flow-design.md`. Applied the
post-implementation-review and Ousterhout reviewing/performance routes.
The envelope is a local agent-driven CLI/service on macOS/Linux, one large
4,000–8,000-input project, with two services on a 16 GiB machine. No distributed
coordination, persistent solved graph or new public telemetry is warranted.

The unchanged C-V0 gate is measured plus projected ≤30 seconds direct and
≤2 GiB request RSS growth above the same process's loaded project, for all six
roots. C-N1/F, BackendModelInfo, V7/C-V1 and the 2,471,798,784-byte settled-footprint
obligation remain open. The member-query exception changes none of these.
The frozen roots remain `observe-target`, `gateway-returns`, `predicate-mode`,
`factory-deps`, `class-returns` and `module-const`; only the first was run here.

## Actual execution and ownership

1. `src/cli/query.rs::{project,here,one_shot}` chooses direct execution and
   `ProjectSession::for_one_request`. Its `ManuallyDrop` retains the loaded
   project until process exit; this is deliberate one-shot teardown policy.
2. `src/project/session.rs::execute` calls `reload` before `answering`.
   `reload` calls `Project::load_here` on the loading thread, records and
   validates inputs, then publishes `current`. Loading includes binding and
   semantic initialization; a `Source` frame alone does not identify value-flow.
3. `semantic::value_flow` uses the shared semantic worker with a request-local
   `Source` and `Control`, without a query checker. `value_flow.rs::search`
   calls `select`, validates the selected syntax, releases its syntax, then
   invokes `Facts::collect`. Syntax selection is distinct from returned root
   mapping, which happens after solving.
4. `value_flow/facts.rs::Facts::collect` enumerates the binding owner's searched
   files in display order. For each it obtains intrinsic reads and captured
   syntax, emits facts, resolves property metadata, then releases that file's
   syntax. Default exports and undefined-binding effects finish collection.
   `Source::release_syntax` removes the captured tree; the shared `Parser` is
   thread authority, not an accumulating AST arena. Cross-file syntax acquired
   by metadata resolution is a separate lifetime question to measure.
5. `solve.rs::solve` initializes dependency indexes, propagates, computes export
   closure, adds external entries for uncalled exports, propagates again and
   finalizes keys, descriptors and references. Measuring only the first worklist
   would omit required work. `Graph::include` admits unique slot/origin entries;
   `Graph::transfer` deduplicates filtered edges and replays values. These shared
   owners preserve dynamic dispatch, storage and uncertainty semantics.
6. Root mapping/projection precedes `search::search`, then answer assembly and
   delivery. Current search is a filtered breadth-first graph walk; the planned
   call/return pairing is V6, not an existing completed feature.

`src/process_limits.rs` owns the process watchdog: 60,000 ms, 6,144 MiB
physical footprint, 25 ms polling. `resources.rs::Control` currently owns
recursion/supersession; it does not measure process memory. Graph-specific
entry/edge budgets remain V7 work, not implemented C-V0 controls. Preserve
whole-query resource failures; unsupported runtime forms remain located
unknowns. None may become a successful empty answer.

## Diagnostic evidence

Artifacts and exact reproduction records are under
`.cc/temp/c-v0/20261101-v0d-01/` (`A/`).

### Attempt 1: sample the unchanged release executable

`A/prepare.py` verified all 422 source/build inputs, the original source index,
build receipt and executable before reuse. `A/reuse-verification.json` records
zero mismatches. Bindings:

- Executable `.cc/temp/c-v0/20261101-v0b-01/tsparse`:
  `c1c6ee0e9ca23e6d452bbf1709310d7ed753e960fb84b039d7da1e8322f4ea74`.
- Original source index:
  `4e6c8ed21f1fc78e1cc21f390af2f2533191151a4f68bf07a5155971d81fa43d`.
- Original registered build receipt:
  `10a041bc8703d29525aeaf73cd0f9c13ea7385d85c9915395aa55ef9e30154b3`.
- Unchanged six-root request manifest, copied to `A/requests.json`:
  `5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`.

Run: `python3 A/capture.py observe-target` from the worktree. Exact absolute
paths are in `A/paths.json`; the child cwd is
`.cc/temp/command-center-aa484f4-corpus`, and executable arguments are:

```text
--value-flow --project tsconfig.native-corpus.json --at src/lib/specs/workflow-cleanup-port.ts:24:15 --sources --direct --json
```

The capture preserves the existing fork/setsid/exec, monotonic timing,
PID-matched `wait4`, and 90-second kill/reap policy. It checks the config and
all six source hashes before spawning. Added sampling launches
`/usr/bin/sample PID 2 10 -file ABSOLUTE_OUTPUT` at elapsed 8.002632679,
25.003897818 and 45.011959941 seconds; all three sampler exits were 0.
`A/sampling.json`, `sample-{8,25,45}.{txt,log}`, raw request stdout/stderr,
`observe-target.json`, and the modified capture script retain every attempt.
Sampling is three two-second windows at 10 ms intervals, not continuous tracing.
Raw streams and stack reports have no byte truncation; the outer time limit
bounds the query. No other root, build or corpus check overlapped it.

| Window | Observed active analysis phase | Limits on inference |
| --- | --- | --- |
| ~8–10 s | `tsparse-project-load`, `ProjectSession::reload`, binding and `initialize_loading` | Loading was active here; this is not total load time. |
| ~25–27 s | All 185 semantic-thread samples under `Facts::collect` (file emission, syntax/property work) | Selection and load had completed before this window. |
| ~45–47 s | All 183 semantic-thread samples under `Facts::collect` | Fact construction is materially expensive before solving; no evidence of solver work in this window. |

The Rust symbol names are mangled but preserve `value_flow5facts`, `Facts7collect`
and callers; raw files retain offsets and loaded-image identities. Sample
footprints are rounded (2.1G, 2.8G, 4.5G), not exact loaded RSS baselines.
This attempt exited 1 with SemanticMemoryLimit after **59.907792441 s**,
physical footprint **6,446,370,816 bytes**, same-child lifetime peak RSS
**4,563,148,800 bytes**. PID and wait4 PID were both 52200; outer deadline
was not reached. No selected result was returned. Stdout SHA-256:
`401beb0da64f4b0cab8c79f795ca0b54dd6c4da0be2ef5e586e2eba8e7a4f5f6`.

**Inference boundary:** the samples discriminate a substantial fact-construction
cost from a solver-only hypothesis, but leave the final ~13 seconds unsampled.
They do not prove the termination phase or the dominant memory allocation.
This is why a second, minimally marked diagnostic was justified. Neither
sampled elapsed time nor RSS replaces the accepted C-V0c gate evidence.

### Attempt 2: reversible phase boundaries

Saved the exact current bytes of `src/project/session.rs` and
`src/project/semantic/value_flow.rs` to `A/saved/` before changing either.
`A/instrument.py` and `A/instrumentation.patch` add only stderr phase boundaries,
monotonic elapsed timestamps and graph node/edge counts on facts completion.
There are no per-event logs, semantic changes or altered limits. The end markers
follow the successful calls, so an absent end marker plus a watchdog termination
locates the unfinished call, not a partial successful result.

Registered `benchmark-build` **passed**, run
`vrun-50249859-f1d4-4a89-840d-0857a07e5bae`, using
`cargo build --offline --release --jobs 2 --bins --examples --benches`;
default features, opt-level 3, thin LTO, one codegen unit. Source hashes matched
before and after the build. `A/finish-build.py` copied `target/release/tsparse`
to `A/tsparse-diagnostic` and then restored both source files **before capture**.
No HEAD checkout or reset was used. `A/diagnostic-binding.json` binds:

| Artifact | SHA-256 |
| --- | --- |
| Instrumentation patch | `53f9b6b1ad65cc27c2b86e4ef3ec15d80547e6dc4e09f77e0d4c723f937cd5d2` |
| Patched 422-input manifest | `7a81e890ba854582a618aceaf25da29389d98e251de98a2f4ee8da18c33b7139` |
| Registered build receipt | `b53fa4ab87f329c23637058497921083462608f0665fc6fe65143626e5c658a0` |
| Copied diagnostic executable | `646163b8339cf2e3bd15ed6af9c1962c64f920ebd29f39cada8b96a138a92282` |

`A/instrumentation-record.json` records before/patched hashes;
`A/restoration.json` verifies exact restoration and all 422 original inputs.
Restored `session.rs` SHA-256 is
`3fc63060aea4ed8cc4ef6a51f9cdad55de89752c6307011d7967c1f7c662779f`;
restored `semantic/value_flow.rs` SHA-256 is
`b392fe3fd7e4bf0ecbfe826a8ebef8bf517c11bf9ea80f7314e270f8ee9fba2b`.

Run: `python3 A/marked/capture.py observe-target` from the worktree, using the
same copied manifest, corpus cwd and arguments as attempt 1; only the executable
path changes to the bound diagnostic copy. The original capture/reap algorithm
is reused, adding only the inherited environment record. It runs no sampler.
Both attempts preserve full raw streams with no byte cap. Environment and
rlimits are recorded per attempt; `A/host.json` records platform/toolchain and
effective limits. No `TSPARSE_*` override is inherited; `RUST_MIN_STACK=8388608`.
Pre-spawn `*.load.txt` files retain uptime and full process-load snapshots.
These are non-isolated-host diagnostic observations, not a benchmark comparison.

The marked attempt exited 1 with **SemanticMemoryLimit** after
**35.990386304 seconds**, PID/wait4 PID **52990/52990**, outer timeout false.
The reported physical footprint was **6,453,792,768 bytes** against the unchanged
6,442,450,944-byte threshold. Lifetime peak RSS was **4,979,216,384 bytes**;
again there is no loaded RSS baseline, so no request-growth result is inferred.
Raw `A/marked/observe-target.stderr` contains exactly:

```text
CV0D load.begin
CV0D load.end elapsed=10.366387667s
CV0D select.begin
CV0D select.end elapsed=230.414µs
CV0D facts.begin elapsed=377.754µs
```

Load elapsed uses a timer around `reload`; subsequent elapsed values share a
new timer at value-flow entry. They are not one common timeline. No facts-end,
solve-begin, solve-end or search marker appeared. The memory error is the normal
watchdog response, not a fact-collection semantic error.

**Established attribution:** this same-input diagnostic reproduction exhausts
the process footprint while `Facts::collect` is unfinished. Loading and syntax
selection returned; solve, root projection, search and answer assembly were not
reached. It supports the uninstrumented samples' fact-phase diagnosis. The graph
counts placed at facts completion were never emitted and remain unavailable.
The historical C-V0c termination phase itself remains unmeasured.

**Not established:** which allocations dominate the footprint, exact fact-phase
completion time, loaded RSS or request growth, completed root kind/location,
solver cost, solution expansion, or any V4/V5 projection. Loaded project memory
still contributes to total footprint; this is not proof that facts alone use
6 GiB. The substantially different wall times across attempts are not an
optimization result: the binary was perturbed, sampling differs and host load
is uncontrolled. No additional request is needed merely to reconfirm failure.

Marked stdout SHA-256:
`45f9993704f6f3859fa281f082ed3e3b22d827e06070ce159f349c2ac3c1854d`;
marked stderr SHA-256:
`7e909a060ca2b52edf92b71d958ef124761a0e3ae9a85d014d7aa1223595cd1d`.

## Design comparison and recommendation

**Design fit:** the simple query interface and request-local facts/graph/solve/
search ownership remain useful. They keep syntax transfer, exact identities,
propagation and presentation decisions in their existing owners. Whole-universe
collection avoids an additional completeness protocol for discovering incoming
relationships. Its current implementation has failed the envelope; that is a
real design constraint, not a reason to accept slower exploratory queries.

**Implementation fit:** `Facts::file` (near line 1350) allocates a graph node for
**every non-erased walked syntax node**, inserts its `(file, token span)` into
`expressions`, and later assigns runtime meaning. `Graph::node` (near line 520)
adds a Node, incoming/outgoing vectors and a BTreeSet value container for each.
`semantic::location` allocates the display-file string for each location;
transfers also own witness metadata. These are inspectable potential costs,
not measured allocation attribution. File-local syntax release does not release
these accumulated graph products. The observed stacks make this a stronger
first investigation than tuning solution-set propagation, but do not prove that
interning, lazy slots, or any single representation change will meet the gate.

| Dimension | Retain whole universe; targeted correction | Demand-driven expansion |
| --- | --- | --- |
| First plausible benefit | Reduce unnecessary fact representation, duplicated locations or excess syntax lifetime at the observed stage, while retaining all examined files. | Avoid materializing irrelevant runtime facts and solving irrelevant constraints, if a sound dependency closure is much smaller. |
| Shared owners | Keep binding/searched-file policy, Source spelling and syntax, Facts transfer rules, Graph identity/storage, Solver dispatch/escape, Search witnesses. Put any compact identity or allocation policy inside the existing owner. | Reuse those same transfer/dispatch/storage owners. Add one expansion owner for discovery and readiness, rather than duplicating runtime rules in a root-specific walker. |
| Coverage risk | Removing a syntax slot can break expression selection, effect coverage or a later implicit operation. Compacting provenance must preserve exact paths, spans, keys, ordering and witness identity. | Forward imports or currently known callees alone are insufficient. A sources query needs incoming writers/callers, including files that import the selected file. Late receiver/key/target arrivals must reopen the closure. |
| Memory and lifetime | Still retains all facts until request completion; lower constants may be insufficient. It leaves loading cost unchanged. No persistent cache or lifetime extension. | Saves graph memory only if closure is sparse. Requires a conservative universe-wide discovery index or equivalent scan; loading and index cost remain. Worst case is still the whole universe plus scheduling metadata. Keep everything request-local. |
| Migration cost | Bounded owner-local change with before/after behavioral and resource evidence. Existing V3 semantics can largely remain untouched. | Material change to collection scheduling, incremental solver registration, stable identity/order and finalization. Current `Solver::new` indexes collected vectors; simply appending files after it runs misses dependencies. Reconcile export/uncalled classification after discovery closure, not prematurely. |
| Evidence here | Facts stage is active well after loading; exact allocation contributors remain unmeasured. No speedup demonstrated. | No closure-size experiment or completeness prototype exists here. A failed envelope enables reconsideration, not proof that expansion is cheaper. |

Demand-driven expansion is credible only with an explicit completeness argument:

- Discover incoming assignments, stores and callers from the entire admitted
  universe. A file's outbound imports are not a sound backward slice.
- Preserve allocation-site × key identities and all prototype alternatives,
  actual receivers, accessors, computed/dynamic/unknown keys, private identities,
  implicit conversion/iteration calls and late arriving dispatch targets. Types,
  including `any` or asserted structural types, cannot guess runtime targets.
- Preserve escaped values, external callbacks/writes, exported containers and
  uncalled exports. Current graph effects conservatively join the runtime
  envelope; dropping an unexpanded file's effect changes current answers.
  Either discover those effects conservatively or make an explicitly reviewed
  semantic change later under V5. Do not silently narrow uncertainty.
- Expansion must reach a fixed point before absence or completeness is claimed.
  Missing discovery, depth/resource exhaustion and I/O failure remain failures;
  genuinely unsupported runtime syntax remains a located unknown. No truncated
  solution or unexplored region can masquerade as no path.
- Deterministic file/site identities, witness order and direct/service parity
  survive expansion order. No solved graph persists across requests or edits.

Existing behavior-level anchors inspected here include
`tests/value_flow_mixed_dispatch.rs::mixed_dispatch_enters_only_flowing_bodies_with_payload_and_actual_this`
(two flowing implementations receive the payload; the allocated idle
implementation does not) and
`tests/value_flow_selection.rs::a_member_declaration_selects_its_field_with_alias_stores_and_reads`
(the selected field includes both initializer and alias-store origins).
These are preserved obligations, not tests rerun by this documentation task.
They illustrate why type guesses and an outbound-only expansion are inadequate.

This is Ousterhout's performance discipline applied to the operating envelope:
locate the cost before adding an expansion protocol, and hide a representation
correction in the owner rather than imposing new obligations on every transfer
producer. Work already invested in V3 is not the reason to retain it; the smaller
migration and the observed pre-solve cost are. Conversely, lower constants are
not a reason to retain a design that still cannot satisfy the fixed gates.

## Smallest next increment and stopping rule

Recommend **one bounded fact-storage discrimination experiment on the same
observe-target request**, before any production correction or demand-driven
rewrite. No six-root census is needed for this experiment.

Use the established phase markers plus one scalar summary after load and at
coarse file-count intervals inside `Facts::collect` (for example every 128 files,
with a hard maximum of 64 records). Record files processed/current file, graph
nodes by report kind, slots, edges, dynamic-template counts, total unique seeded
value entries and pending entries, and retained Source syntax file/node counts.
Report vector lengths/capacities and inline layout sizes separately from owned
string bytes; a capacity estimate is not process memory. Obtain same-child RSS
and physical footprint at these boundaries using the existing platform owners,
without confusing either with lifetime peak RSS. Do not add template replay
attribution, per-event logging or a generic profiling framework. Keep the same
90-second kill/reap deadline, default product limits, source binding and exact
restoration protocol.

This experiment distinguishes (a) growing retained syntax, (b) graph/fact
representation growth, and (c) an unexplained process-memory contributor. It
need not explain every byte. If syntax residency is unexpectedly broad, inspect
and correct the acquisition/release owner before changing the graph. If graph
metadata clearly dominates, propose a single compact provenance/slot-storage
increment inside Graph/Facts, preserving the existing eager universe. If neither
accounts for the trend, stop and name the missing allocation evidence; do not
pick a rewrite by elimination. If minimal safe representation already exceeds
the envelope or one justified correction still cannot fit, bring a separate
bounded demand-discovery design/prototype for review with the closure proof above.

Acceptance for a subsequent production correction requires a failing
behavior-level reproduction where behavior/lifetime is wrong, scoped registered
red/green tests and final query assertions across affected selection, field,
prototype, call/return, external/escape and unknown cases. A representation-only
change must preserve final answers and exact identities against the existing V3
fixtures and pinned compiler/runtime evidence where applicable. All changed
owners must keep explicit failures; passing a microbenchmark is insufficient.
Then rerun the unchanged observe-target as an uninstrumented source-bound release
request. A failure stops advancement. A favorable single-root result only
justifies resuming the reviewed six-root C-V0 measurement/projection protocol;
it does not pass C-V0 or authorize V4. Every attempt remains recorded.

## Preservation and validation

Corpus verification commands, serialized with builds and captures:

```sh
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0d-20261101-01-before
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0d-20261101-01-after
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0d-20261101-01-after-marked
```

The first and second bracket the sampled attempt; the second also precedes
the marked attempt, with only the diagnostic build between them. The third
follows the marked attempt. The capture rechecks all six anchors' source hashes
and the config before each spawn. Logs and verifier JSON receipts are retained
in `A/`. `A/preserve.py` checks every pre-existing tracked/untracked file against
`before-files.json`, allowing only plan/inventory updates; it separately checks
all original C-V0b artifacts, the accepted C-V0c artifact index and each indexed
file, and all 422 original source/build hashes. All accumulated uncommitted
production changes are preserved. No source instrumentation remains.

All three corpus verifications passed with zero failures: 73,482 files,
103 symlinks, 7,968 captured inputs (7,879 inside and 89 outside prefix).
Content digest remains
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
Registered full format passed after source restoration and report/plan/inventory
edits, run `vrun-abeddf6c-466b-42d2-a471-9cfc5fb82ffa`;
receipt `A/format-receipt.json`. No behavior tests were required or claimed.

Final preservation checked 7076 pre-existing worktree files: only
`docs/flow-plan.md` and `docs/value-flow-v3-completion.md` differ. The checkpoint
is the sole new durable document. All 45 old C-V0b files, all 21 indexed C-V0c
artifacts and the accepted C-V0c index, and all 422 source/build inputs match.
`A/artifact-hashes.json` indexes the complete new scripts, backups, patched
manifest, copied diagnostic executable, captures and receipts (excluding itself).
Its SHA-256 is
`052465991bfd0f65989ae74cadd43b6cb793b0a3cd5c9ac2597a96c35a1dac1b`.
Restoration-record SHA-256:
`bca5516a069ed21e0180c9b5438eeedb0a545b758cefbcd348b70b54194482d4`.

## Effect on remaining work and cleanup

V4 stays blocked: async/modules/patterns/exceptions add facts and dynamic work,
so their missing costs cannot be treated as zero. Under a targeted correction,
V4/V5 keep their current owners but their projection must use the new measured
representation. Under demand expansion, both require discovery triggers and
incoming-relationship tests before they can safely use it. V5 retains the full
boundary/escape audit, including the present conservative effect envelope.
V6 call/return pairing is still required; expansion must not confuse solving
with paired search or omit incoming callers needed for summaries. V7 retains
measurement, representation and graph-budget proof; the current BTreeSet/usize
representation is not proof of the planned compact storage or a calibrated
budget. V8 retains caps, edit refresh, direct/service parity and distribution
updates. Neither alternative closes final footprint or BackendModelInfo work.

No production cleanup is justified solely by these samples. Keep the semantic
owners and remove all temporary markers. Update the current plan/inventory to
point here, preserving historical reports. Avoid a general telemetry layer,
persistent solved-graph cache, type-based target guessing, or a second syntax
classification owner. No CLI or behavioral contract changes occur in this task,
so external agent distribution surfaces require no modification.

The diagnostic build also leaves generated files under `target/release`; they
are not a production release or an uninstrumented measurement executable. Use
the explicitly bound copies for reproducing these attempts; rebuild restored
source before treating a target-directory executable as production.

No behavior change or test-first loop was needed for temporary markers,
throwaway capture scripts and documentation. No production optimization,
full six-root census, oracle campaign, commit, merge or release was performed.
Completion of this run certifies only the diagnostic/design deliverable;
sole engine Astra xhigh review and owner acceptance are not presumed.

## Owner acceptance (2026-11-01)

Run `run-2b12935c-c7ed-41ad-94f8-3e9350473d41` accepted candidate 1,
tree `6e4dc67d1fa35abadb0254ac704aaa0b69959fe4`, with format and full
sole Astra xhigh review passed. The owner verified the three delivered documents
against that tree, all 49 indexed artifacts and all 422 original build inputs.
The raw marked stderr confirms the reported phase boundaries. Acceptance covers
the diagnostic/design deliverable; C-V0 remains failed and V4 remains gated.

Proceed with the bounded fact-storage discrimination experiment described above.
No production correction or demand-driven rewrite is selected yet. The next
result must distinguish measured growth from representation estimates and name
any unexplained contribution before recommending a change.
