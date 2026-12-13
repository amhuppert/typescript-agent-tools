# C-N1d: request-local member acquisition census

**Census complete; historical regression causation remains inconclusive.** All
26 requests completed with byte-identical corresponding current-source outputs,
exits and signals. Every repeated/direct/service result matched its case. All
13 instrumented workers reconciled, with no dropped counts, saturation, unknown
operation identities, aborted workers or discarded speculative attempts. Their
complete distributions repeat exactly across execution paths and rounds.

At the counted `resolved_signature_completion` owner, each distinct CallRoot
enters absent once, and all subsequent entries are Resolved/Failed hits. The
larger open question is
acquisition work below those distinct demands: declaration predicate scans and
token/anchor rescan volume. Rescan rows lack node identity, so they do not
establish repeated lexing of the same node or token. This experiment implements
no optimization and does not show that work can safely be memoized.

The 12 temporary source edits were restored byte for byte. Only this document,
current C-N1d status in the plan, and new `.cc/temp/c-n1d` evidence remain from
this increment. The registered restored build and final format/lint receipts
are recorded below. The owner reports that round-one Opus 5.5 xhigh review
passed. The documentation follow-up below addresses three optional advisories
and records the deferred compiler-provenance improvement; no fresh review of
these revisions is claimed.

**C-N1 remains FAILED; Q5 and settled footprint remain blocked; Part V remains
stopped.** Original correctness, 1.5× time and **2,471,798,784-byte** settled-footprint
gates are unchanged.

## Authority and bounded design

[Selected C-N1d](flow-plan.md#c-n1d-count-request-local-member-acquisitions)
supersedes the historical C-N1c-only restrictions on instrumentation/builds.
The accepted [sampling diagnosis](flow-member-performance-diagnosis.md), current
call owner, and capability F contract constrain interpretation. Later authorized
implementation governs historical proposal-only wording. The run
[charter](../.cc/run-docs/run-3881cf32-c9f2-4ae1-a87a-981c0f660883.acquisition-census/charter.md)
retains behavior, restoration, provenance and gate invariants.

The Ousterhout skill was applied within ENVELOPE.md's local single-operator
CLI/service model. A flat total loses nesting; per-event tracing adds unnecessary
volume and ordering machinery. The chosen temporary collector aggregates cheap
counters in a thread-local parent-linked scope tree at current owners. It adds
no dependency, product flag/API, persistent cache, manager, build configuration
or semantic query. No source architecture is changed. The permanent behavior
RED/GREEN test and full Rust/compiler rerun are intentionally skipped because
no product behavior survives this spike; exact experimental output preservation,
accounting and restoration are its proof.

## Reproduction and provenance

All evidence is under [`.cc/temp/c-n1d`](../.cc/temp/c-n1d/). Important entry points:

- [Baseline source archive](../.cc/temp/c-n1d/baseline-source.tar.gz),
  [pre-spike manifest](../.cc/temp/c-n1d/before-manifest.json), and
  [archive identity](../.cc/temp/c-n1d/baseline-source-archive.json): all 986
  build inputs, including untracked source, above unchanged HEAD
  `1d203535f29620e7c2c131ac127fafcad05e519f`.
- [Full observation patch](../.cc/temp/c-n1d/observation.patch),
  [paired source/patch hashes](../.cc/temp/c-n1d/patch-manifest.json),
  [collector](../.cc/temp/c-n1d/census.rs), and
  [hook definitions](../.cc/temp/c-n1d/hooks.md). `originals/` and
  `instrumented-source/` retain the exact paired files. The patch includes
  the scratch collector and applies to the baseline archive, not HEAD.
- [Foreground controller](../.cc/temp/c-n1d/controller.py),
  [build driver](../.cc/temp/c-n1d/build.py),
  [corpus verifier](../.cc/temp/c-n1d/verify-local-corpus.mjs), and
  [exact restoration driver](../.cc/temp/c-n1d/restore.py). Drivers use new,
  exclusive evidence destinations; reproduce in a new disposable evidence
  location, preserving the archived paths and receipts here.
- [Per-request analysis](../.cc/temp/c-n1d/analysis/),
  [summary](../.cc/temp/c-n1d/analysis-summary.json),
  [full reconciliation and identity mappings](../.cc/temp/c-n1d/deep-accounting.json),
  and raw [traces](../.cc/temp/c-n1d/traces/). `analyze.py`, `accounting.py` and
  `deep-accounting.py` define the reductions without another product query.

Before each build, the historical `.cc/temp/c-n1c/bin/tsparse` was checked against
`960af041beae11b8416f569a8421a1865061a3ee4d006c82b13a8218e3204fa8` and left intact.
Each build uses exactly
`cctl validate run storage-benchmark-build --queue-if-busy --scope full` (JSON
representation retained). Every build has before/after source manifests,
UTC-labelled terminal streams and receipts in `builds/NAME/`, and a separately
named executable in `bin/`. The instrumented build also depends on the collector
hash in `patch-manifest.json`; `patch-check-during-build.json` confirms it.

| Image | Registered run | UTC interval, 2026-10-27 | Executable SHA-256 |
| --- | --- | --- | --- |
| baseline | vrun-50926fcf-2dce-41db-8689-bde058e99e6c | 17:59:23.338991+00:00 → 18:05:06.549930+00:00 | `35918774d83cc27da91187b00d7417bf46b2de773f79fc2f5748f7267ba6d9ac` |
| instrumented | vrun-288a1f2a-ed0c-414b-87c9-fa9e82f9dd6a | 18:06:58.329148+00:00 → 18:12:27.676840+00:00 | `004c947046ae934c5e4e39c1c58550fa1af32180683904e58aae1e41ebaac61b` |
| restored | vrun-2f8f91f9-c9ef-4062-97cc-52fe7f41f2fb | 18:18:15.943835+00:00 → 18:25:06.584259+00:00 | `d2a03bffb6f5e596c9c028497ce9559100b74a873d772a28dc016ac4b5983559` |

The actual registered wrapper and common script are copied and hashed in
`registered-wrapper/`; their bytes equal the worktree versions. Process
observations show `cargo build --offline --release --jobs 2 --bin tsparse --bench
references`, without the release test harness. The wrapper exports
`RUST_BUILD_JOBS=4` for test machinery, but explicit `--jobs 2` governs this build.
No compiler environment was passed to cctl. Actual wrapper/cargo environment
observations show RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS, RUSTC and CARGO_TARGET_DIR
unset; empty observations after a process exits are not used to establish that.
`toolchain.json` records rustc/cargo 1.99.1, Node v24.16.0, Darwin 24.6.0 x86_64,
and the caller environment separately, during the first build. The rustc version
comes from the caller's PATH, not a compiler identity captured from the build.
The build observer's `/rustc ` pattern matched no process in any of the three
builds. The recorded cargo PATH and caller PATH indicate the same Homebrew
toolchain, but that is an inference, not observed compiler identity. A future
authorized build should capture `rustc -Vv` using its own recorded build PATH
(and any compiler override), alongside the executable path and hash. No new
capture can retroactively close this provenance gap, so no rebuild or compiler
invocation is added here. `build.rs` embeds a fresh service identity; restored
executable bytes need not equal the baseline even though restored source bytes do.

The scratch verifier changes C-N1c output paths to new C-N1d paths and retains
the mandatory immutable C-N0 original-baseline comparison. Before, between
images, and after runtime, all checks pass: each original/local tree has 8,071
directories, 73,482 files and 103 symlinks; the shared content digest is
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
All 7,968 captured union inputs match: 7,879 original-prefix paths remapped to
local bytes, plus 89 unchanged external libraries. Original/local Git identities,
independent-inode checks, native captures, generated/absent inputs, locks and
manifests remain checked. Reports and raw verifier streams use only new paths;
no earlier script that writes archived reports was executed.

## Exact matrix and public results

The exact child cwd for queries and administration is
`.cc/temp/command-center-aa484f4-corpus` under this worktree. Original snapshot
location remains in `fixtures/types/command-center/aa484f4-2026-10-12/snapshot-provenance.json`.
For each image: four direct queries in the order below, one service initialization
using annotated Q3, then two warm rounds of the same four. No sampled, replacement
or additional timing query occurred. Each expanded argv is retained in
`IMAGE/schedule.json` and `IMAGE/requests/LABEL/{started,receipt}.json`:

```text
EXECUTABLE [--direct] --project tsconfig.native-corpus.json OP --json --limit all --at POSITION FILE
```

| Case | OP | POSITION | FILE |
| --- | --- | --- | --- |
| Q3 annotated | --references | 236:3 | src/lib/specs/execution-service.ts |
| Q3 contextual | --references | 24:5 | src/lib/specs/workflow-cleanup-port.ts |
| Q3 JSX | --references | 7:3 | src/components/CollapsibleText.tsx |
| Q4 annotated | --type | 236:3 | src/lib/specs/execution-service.ts |

TSPARSE_MAX_MEMORY_MB and TSPARSE_QUERY_TIMEOUT_MS were unset: ordinary 6144 MiB /
60000 ms limits apply. Service clients alone receive their private runtime and
120-second idle timeout. Doctor/status, executable hash, `lsof` mapping, PID,
process start, generation 1, compiled identity and limits are checked after every
query, including direct absence checks and expected partial exit 1. Baseline
service PID 96161, build `18e274bef13c1e80-15b04`, runtime `/tmp/cn1d-dj0nj_tx`
exited before the instrumented service started. Instrumented PID 4872, build
`18e27528a01baa60-17b83`, runtime `/tmp/cn1d-rkoal28d` also stayed stable.
The exact second runtime is recorded in its service identity receipt.

All 26 raw stdout/stderr streams, exits and signals are retained. The 13
corresponding baseline/instrumented results match byte for byte; each image's
repeats and direct/service results match too. All Q3 results remain partial exit
1, Q4 exit 0, with no signals and empty stderr. Partial gaps and recovery causes
are included in comparison; no JSON normalization substitutes for raw equality.

`historical-comparison.json` and three retained diffs explain current versus old
C-N1 outputs. Annotated/contextual Q3 remove two pending async-annotation gaps and
their two causes (C-N1a); JSX changes one gap and its cause from
`unsupported_semantic_form` to `jsx_typing_required` (C-N1b). Q4 is unchanged.
Historical stderr/exit/signal also match. No native golden is regenerated and
these expected historical differences are not current-source drift.

## Call acquisition distribution

Every table below describes one request of that case. The complete grouped
root/mode/candidate/source distributions, not just totals, are identical across
that case's direct, initialization where present, and both warm observations.
CallRoot is exactly file/start/end/kind; check mode is an invocation dimension,
not a new cache key. Parent scope chains retain containing calls and the current
candidate or selected site. Stored field access supplies labels; no additional
semantic/source query does.

| Case | Distinct roots | Roots entered >1 time | Total entries | Entries after first | Max per root |
| --- | --- | --- | --- | --- | --- |
| Q3 annotated | 4,629 | 1,994 | 6,717 | 2,088 | 22 |
| Q3 contextual | 4,629 | 1,994 | 6,717 | 2,088 | 22 |
| Q3 JSX | 2,116 | 895 | 3,017 | 901 | 4 |
| Q4 annotated | 0 | 0 | 0 | 0 | 0 |

| Case | Absent | Resolved hits | Failed hits | Signature outcomes¹ | Error outcomes¹ |
| --- | --- | --- | --- | --- | --- |
| Q3 annotated | 4,629 | 2,087 | 1 | 4,627 | 2 |
| Q3 contextual | 4,629 | 2,087 | 1 | 4,627 | 2 |
| Q3 JSX | 2,116 | 901 | 0 | 2,115 | 1 |
| Q4 annotated | 0 | 0 | 0 | 0 | 0 |

¹ Non-hit resolution outcomes. Resolved and Failed entry counts equal their hit
counts. Each root has exactly one absent entry at the counted owner. Resolving
entries at that owner, Deferred outcomes, active-loop restore/remove,
nested-installed observations,
overload-recovery installs and IIFE contextual installs/restores/removes are
**zero** throughout this matrix; their hooks exist but these paths are not
exercised here. Their absence does not show that native semantics can omit them.
Normal installs equal absent entries. Annotated/contextual also execute ten
independent-preparation resolving writes and ten restores of prior entries;
JSX and Q4 execute none. Thus total resolving writes are 4,639 / 4,639 / 2,116 / 0.
The ten independent preparations are a different question from normal call
resolution and are not evidence of a missing cache.

Two bypasses limit these conclusions. In `calls.rs`,
`contextual_argument_type_at_index_completion` (lines 204–209 of the restored
source) checks `calls.resolved` for Resolving and returns Any without entering
`resolved_signature_completion`. Also, `independent_candidate_completion`
(lines 789–791) returns cached `calls.independent` results before the instrumented
`independent_prepare` scope. Neither bypass is counted as an owner entry.
Therefore zero Resolving entries here does not mean there was no re-entrant
contextual call demand, and independent-preparation counts omit independent-cache
hits. This census does not count every call-related acquisition path.

The most-repeated annotated/contextual root is `CallExpression` (kind 214),
`src/lib/conversation-checkpoints/admission.test.ts`, byte range `[2439,10384)`:
one absent entry and 21 resolved hits. JSX's maximum is four entries, including
`src/lib/workflow-graph/config-schemas.ts [3189,3439)` and `[8182,8654)`: each has
one absent entry and three hits. Full root lists contain every exact identity,
not only these examples. File/label IDs are request-local; `files`, `labels`,
`syntax-kind-map.json` and source hashes provide exact mappings.

The mode totals below give absent / resolved-hit / failed-hit entries; missing
modes are zero. Annotated and contextual mode distributions are identical.
`CheckMode` raw bits remain mapped to the bound contextual owner (0 NORMAL,
1 CONTEXTUAL, 2 INFERENTIAL, 4 SKIP_CONTEXT_SENSITIVE, 8 SKIP_GENERIC_FUNCTIONS,
64 TYPE_ONLY; combinations are bitwise unions).

| Mode bits | Annotated/contextual | JSX |
| --- | --- | --- |
| 0 | 2,633 / 176 / 1 | 1,221 / 3 / 0 |
| 1 | 84 / 1,900 / 0 | 1 / 892 / 0 |
| 3 | 9 / 4 / 0 | 2 / 3 / 0 |
| 5 | 0 / 5 / 0 | 0 / 3 / 0 |
| 7 | 1 / 0 / 0 | 0 / 0 / 0 |
| 11 | 1,895 / 1 / 0 | 889 / 0 / 0 |
| 15 | 4 / 1 / 0 | 3 / 0 / 0 |
| 64 | 3 / 0 / 0 | 0 / 0 / 0 |

All resolved-table writes were inspected: normal resolution, independent
preparation, overload-recovery installation and temporary IIFE contextual
installation. See `resolved-table-access-audit.json` and the full patch.
Observations are aggregated visits to those mutation sites, not an event-ordered
trace of all state transitions; destruction of the request's table is not an
observed mutation. No cache policy, resolution begin/end ordering, control check,
return value, catch, recovery multiplicity or final admission is changed.

## Capture, declaration and rescan accounting

| Case | Syntax hits | Capture misses/completions | Captured bytes | Declaration lookups | Actual outer predicates | Actual nested predicates |
| --- | --- | --- | --- | --- | --- | --- |
| Q3 annotated | 5,047,095 | 418 | 12,318,412 | 149,964 | 142,785,319 | 4,747,023 |
| Q3 contextual | 5,047,098 | 418 | 12,318,412 | 149,964 | 142,783,888 | 4,747,023 |
| Q3 JSX | 2,867,727 | 240 | 8,404,825 | 65,046 | 54,481,437 | 325,786 |
| Q4 annotated | 1,846 | 39 | 1,728,863 | 158 | 196,151 | 1,452 |

Every missed file is captured once within its worker. Attempted and completed
capture bytes match the existing file inventory. The declaration counters execute
inside the actual outer `.filter` and nested parameter-property `.any`
predicates, with local checked counters flushed on scope disposal. They preserve
short circuiting and do not use iterator length. These large visit counts do not
identify identical lookup predicates: the census does not record each requested
anchor/native-site predicate. That is an explicit limit on a redundancy claim.

| Case | Token-span calls | JSX fast paths | First-token lexer constructions | Declaration-anchor calls | First-token inside capture | First-token outside capture |
| --- | --- | --- | --- | --- | --- | --- |
| Q3 annotated | 3,066,876 | 1,017 | 3,753,478 | 1,066,169 | 1,884,896 | 1,868,582 |
| Q3 contextual | 3,057,344 | 1,017 | 3,743,946 | 1,066,169 | 1,884,896 | 1,859,050 |
| Q3 JSX | 1,227,356 | 753 | 1,632,164 | 602,498 | 1,100,952 | 531,212 |
| Q4 annotated | 166,513 | 0 | 261,600 | 114,572 | 251,060 | 10,540 |

Capture construction includes parse plus attachment work. First-token counts
under capture are rescans during that construction, **not** all parser lexer
work. Later rescans remain separate. Token-span delegates to first-token except
its JSX fast path; anchor delegates to token-span or first-token. For annotated
Q3, 3,065,859 first-token operations are under token-span, 1,066,169 under anchor,
and 388,586 under both. Those inclusive groups overlap and must not be summed.
The full nesting reductions retain capture, anchor, token and call ancestry.
No event count is an exclusive cost or elapsed-time attribution.

Rescan counters group by file and enclosing scope ancestry, not AST node identity
or token span. The 3,753,478 annotated first-token lexer constructions may cover
mostly distinct nodes; these rows cannot establish how often the same node or
token is re-lexed. Aggregate rescan volume alone does not justify a node cache.

The retained nesting reductions also connect this volume to the call-prelude
location in C-N1c:

| Case | Outer predicates under call scopes / total | First-token lexes under call scopes / total |
| --- | --- | --- |
| Q3 annotated | 142,602,781 / 142,785,319 | 2,836,847 / 3,753,478 |
| Q3 contextual | 142,601,329 / 142,783,888 | 2,836,842 / 3,743,946 |
| Q3 JSX | 54,206,731 / 54,481,437 | 1,372,725 / 1,632,164 |
| Q4 annotated | 0 / 196,151 | 0 / 261,600 |

These counts include each operation once when any ancestor is a call scope;
nested call frames are not added again. Resolved/Failed hits return immediately,
and the observed non-hit entries are all absent. Thus the work under these call
scopes occurs during first-time absent resolutions at the counted owner. This
supports investigating declaration acquisition beneath those demands, while
establishing neither exclusive cost nor historical regression causation. The
retained per-request `analysis/*.json` files supply these figures; the follow-up
hashes and extracts them without executing another query.

## Candidate and source distributions

Annotated and contextual each visit 119 candidate scopes plus one selected
reference scope; JSX visits 12 plus one. All 6,717 / 6,717 / 3,017 call entries
occur under candidates. Selected-site scopes have zero call entries for these
positions. Q4 has no call entry and a separately labelled selected-type scope.
Outside candidate/selected scopes, initialization and selection setup remain
explicitly unattributed rather than silently assigned to a candidate.

| Case | Outer predicates under candidates | Under selected site/type | Outside those scopes | Captures candidate / selected / outside |
| --- | --- | --- | --- | --- |
| Annotated | 142,624,235 | 1,452 | 159,632 | 382 / 1 / 35 |
| Contextual | 142,621,331 | 21 | 162,536 | 381 / 1 / 36 |
| JSX | 54,321,780 | 25 | 159,632 | 204 / 1 / 35 |
| Q4 | 0 | 35,067 | 161,084 | 0 / 3 / 36 |

Largest candidate groups (inclusive descendant operations, attributed to the
candidate token that demanded them):

| Case | Candidate site | Outer predicates | Call entries |
| --- | --- | --- | --- |
| Annotated/contextual | src/features/spec-studio/SpecDetailPage.tsx:161:14 | 50,342,402 | 1,319 |
| Annotated/contextual | src/lib/specs/spine-test-fixture.ts:780:13 | 34,441,994 | 3,247 |
| Annotated/contextual | src/lib/memory/telemetry.ts:173:21 | 22,587,403 | 34 |
| JSX | src/features/session-workflow/components/inspector/TasksSection.tsx:309:38 | 52,704,842 | 3,012 |
| JSX | src/components/CollapsibleText.tsx:22:40 | 1,501,889 | 4 |

Largest scanned-source groups:

| Case | Source file | Lookup invocations | Outer predicates |
| --- | --- | --- | --- |
| Annotated/contextual | src/lib/specs/schemas.ts | 40,131 | 42,298,074 |
| Annotated/contextual | node_modules/zod/v4/classic/schemas.d.cts | 26,807 | 29,380,472 |
| Annotated/contextual | src/lib/workflow-graph/schemas.ts | 24,669 | 19,661,193 |
| JSX | node_modules/zod/v4/classic/schemas.d.cts | 22,634 | 24,806,864 |
| JSX | src/lib/workflow-graph/schemas.ts | 24,662 | 19,655,614 |
| JSX | src/lib/workflow-graph/definition-schemas.ts | 8,201 | 3,674,048 |
| Q4 | vendor/typescript-7.0.2-lib/lib.es5.d.ts | 57 | 172,995 |

Each per-request analysis retains **all** root, candidate and source groups;
`deep-accounting.json` joins candidate tokens to file identities and observed
reference-site locations. Full parent contexts expose nested calls. A source
file's scan work can serve a candidate in a different file; the two tables are
different partitions of the same observations, not disjoint work.

## Completeness, timing and limits

There are 13 worker traces and eight warm speculative-admission receipts. Each
worker completes normally; all eight speculative workers are admitted, with no
freshness discard/retry. The collector starts only in `worker_until` on its
parsing thread. Loading and freshness-validation threads have no active counters;
separate post-join admission receipts record final disposition. Activation,
serialization and disposal have overhead, but do not alter limits or native
admission.

Map bounds are 250,000 contexts, rows and labels each. Observed maxima are
43,129 contexts, 192,953 counter rows and 246 labels; dropped counts, saturation,
source-pointer aliases, unknown operation file IDs, truncated files and I/O
error sidecars are all zero. Missing/malformed output or any such evidence
failure would have stopped the controller. Root context returns to zero and
scope entries equal exits. `root-repetition-check.json` separately verifies
one absent entry per exact root and that every remaining entry is a cache hit. Grouped totals equal independent aggregate counters;
call entries match outcomes and cache-hit states. The offline stronger check
also reconciles declaration invocations, token-span/JSX/first-token delegation,
anchor delegation, unique capture misses, and captured byte lengths.

No observer output reaches stdout/stderr or the product protocol. The collector
uses no per-event file I/O or recursive-frame timing. Its row, label and context
maps are request-local; this is not a persistent service semantic cache.
Only named owners are observed. No count measures the complete evaluator,
exclusive CPU cost, all lexical work, or every cache transition. Unexercised
error/discard/loop paths are not validated by successful fixed-input runtime.

The following controller wall times include launch/reap overhead; Python's
wait polling may add roughly 50 ms. They are diagnostic overhead context only.
They do not pass any time/footprint gate or establish a C-N0→C-N1 cause.

| Request | Baseline ms | Instrumented ms | Exit both |
| --- | --- | --- | --- |
| direct-1-member-annotated-member | 13566.608 | 37579.204 | 1 |
| direct-2-member-contextual-member | 13129.599 | 36290.850 | 1 |
| direct-3-member-jsx-member | 11359.365 | 22137.915 | 1 |
| direct-4-type-annotated-member | 8688.448 | 9708.932 | 0 |
| init-member-annotated-member | 12863.338 | 37215.544 | 1 |
| warm-1-1-member-annotated-member | 4659.730 | 28789.518 | 1 |
| warm-1-2-member-contextual-member | 4796.142 | 28862.617 | 1 |
| warm-1-3-member-jsx-member | 2498.551 | 13583.433 | 1 |
| warm-1-4-type-annotated-member | 194.646 | 918.856 | 0 |
| warm-2-1-member-annotated-member | 5024.823 | 28135.234 | 1 |
| warm-2-2-member-contextual-member | 4633.087 | 28086.328 | 1 |
| warm-2-3-member-jsx-member | 2492.276 | 13280.754 | 1 |
| warm-2-4-type-annotated-member | 196.547 | 905.274 | 0 |

The baseline query window is 18:05:11.101855–18:06:40.943981 UTC;
the instrumented window is 18:12:46.310157–18:17:43.136651 UTC on 2026-10-27.
`host-summary.json` indexes 70 baseline and 169 instrumented timestamped snapshots
with exact ps/vm_stat/swap commands and raw streams. No cargo/rustc/clippy/nextest/
vitest process was observed in them; snapshots cannot exclude a short unrelated
process between observations. This task started no build/test during measurement.
Host load and process activity are context, not causal attribution. No settled
footprint or Q5 measurement is inferred from incidental host observations.

## Smallest justified next step

Leave call resolution and its request-local cache unchanged. The observed
repeated CallRoots already hit existing states; a new cache or checker redesign
would add ownership and invalidation complexity without evidence of benefit.
Leaving all code alone is valid until a proposed change meets the original gates.

The next bounded experiment should stay at `binding/native_inputs.rs`'s existing
`declaration_symbol_matching` owner and its two callers: count **existing requested
anchor/native-site predicate identities**, distinguishing raw and parameter-property
roles, and pair each lookup key with its current containing CallRoot and parent
call context. Correlate repeats and actual predicate visits for these same cases,
keeping nested ancestry rather than summing each enclosing frame.
The present 142.8-million/54.5-million visit totals and concentrated source files
justify investigating that owner, but do not yet prove repeated identical
questions or exclusive cost. This narrowly fills the missing lookup-key evidence;
it does not authorize another runtime round here or a new tracing platform.

If that later evidence supports a per-file lookup index, keep it inside the
existing binding owner and compare it with the unchanged scan. A subsequent
repair would need pinned TypeScript 7.0.2 proof and public failing-then-passing
behavior tests for exact anchors/native spans and kinds, merged/multiple roles,
function/constructor-type overwrites, parameter-property local/property roles,
not-retained and ambiguous failures, plus unchanged member/type outputs,
recovery multiplicity, control/failure propagation and ordering. Only a later
authorized acceptance attempt can establish correctness, the 1.5× time bound and
settled footprint. This census performs none of those compiler experiments or
product changes. Historical causation remains unproved without matching
before/after source-bound images.

## Restoration and closure checks

`restoration.json` verifies the exact saved temporary bytes before restoring
only those 12 files, then compares all 986 current source hashes with the
pre-spike inventory. No reset, checkout or clean was used. Both controllers
awaited every query/administrative child and monitor. Exact endpoint shutdown,
PID exit, post-stop doctor/status absence and runtime removal succeeded for both
services; no fallback signal or unrelated-process termination was needed.

`restored-audit.json` and `final-audit.json` compare all pre-existing tracked and
untracked worktree files, protected historical evidence (including 13,675 entries
from the predecessor preservation inventory), all old `native-corpus-*.json`
reports, HEAD and historical executable. They also seal every trace hash and
check no experiment executable remains running. `final-worktree-manifest.json`
is the post-change byte inventory: 6,798 pre-existing files are preserved except
for the allowed plan-status update, and this evidence document is the sole new
nonignored file. All 15,304 protected archive files match. `git-preservation.json`
additionally confirms the entire tracked binary diff is byte-identical to its
pre-spike value, with Git status unchanged except for the two permitted documents.
`invariant-checks.json` records concrete behavior/restoration/provenance/gate
checks, including patch and paired-source hashes, accounting, raw output equality,
corpus brackets, trace cardinality and the absence of temporary source hooks. The post-runtime corpus bracket passes.
A search for the temporary `crate::census` / `c-n1d/census` hooks in `src` returns
no matches; source identity is the stronger check that original failure/control,
CLI/build/tool/guidance behavior is restored.

| Registered engine check | Run | Result |
| --- | --- | --- |
| format | vrun-b3d29a90-d545-4ec6-86a3-103de094f39e | passed |
| lint | vrun-3ab5995f-6224-46af-97c9-a813d0050e01 | passed |

UTC-labelled raw validation tails sit beside checked source manifests under
`builds/` and `validation/`; cctl status alone is not used for ordering evidence.
The only permanent edits are this evidence document and current C-N1d plan status.
No acceptance checkpoint, native compiler experiment, blocked N8c retry, Q5,
settled-footprint sequence, Part V implementation, commit, merge or release ran.

## Round-one review advice

The owner reports that the census passed round-one Opus 5.5 xhigh review.
This follow-up uses retained evidence and restored source reads only; no query,
instrumentation, build experiment or native compiler run is repeated. No product
behavior changes, so no behavior RED/GREEN test is warranted. The original
source-restoration and runtime evidence remain intact. New follow-up records are
under `.cc/temp/c-n1d/review-advice-01/`; earlier closure manifests describe the
pre-review document revision and are not overwritten.

| Advisory id | Disposition | Result |
| --- | --- | --- |
| run-3881cf32-c9f2-4ae1-a87a-981c0f660883.acquisition-census:round:1:reviewer-1:1 | addressed | Names the contextual Resolving shortcut and independent-cache hit bypass; confines zero-Resolving and repeated-entry claims to the counted owner. |
| run-3881cf32-c9f2-4ae1-a87a-981c0f660883.acquisition-census:round:1:reviewer-1:2 | addressed | Removes the headline's repeated-rescan claim and states that file/scope counters do not establish repeated node/token lexing. |
| run-3881cf32-c9f2-4ae1-a87a-981c0f660883.acquisition-census:round:1:reviewer-1:3 | addressed | Publishes retained call-scope correlations and pairs lookup identities with containing call roots in the next-experiment recommendation. |
| run-3881cf32-c9f2-4ae1-a87a-981c0f660883.acquisition-census:round:1:reviewer-1:4 | deferred | Clarifies the inferred compiler identity now; capture rustc version/path/hash from the actual build environment during the next authorized build. A later probe cannot prove which compiler the archived builds used. |

Follow-up registered format (`vrun-25109bbd-fd88-482b-a508-d01cac463753`)
and lint (`vrun-8347e2ae-29ed-43e9-8b75-b8fbd53c2161`) passed. Their
UTC-labelled receipts, raw tails and checked source hashes are under
`review-advice-01/validation/`. `review-advice-01-audit.json` and
`review-advice-01/preservation.json` record the follow-up preservation checks.

C-N1 remains FAILED; Q5/settled footprint remain blocked and Part V stopped.
Review acceptance and these clarifications do not waive any original gate.
