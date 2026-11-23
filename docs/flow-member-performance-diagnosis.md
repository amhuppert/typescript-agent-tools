# C-N1c: recorded member-query cost

**Diagnostic complete; historical regression attribution remains inconclusive.**
The fixed 17-request experiment completed on 2026-10-27 with the preserved C-N1
executable. Every query reproduced its immutable C-N1 stdout/stderr bytes,
exit and signal. One service retained its PID, generation 1, build, limits and
start identity throughout; scoped shutdown succeeded. The profiles locate
substantial work in member-candidate call preludes and their semantic demands.
They do not establish which pre-C-N1 change caused the historical regression,
or whether that work is redundant. The owner reports that round-one Opus 5.5
xhigh review passed. The six optional advisories below are addressed through
documentation and read-only evidence checks; no fresh review of these revisions
is claimed.

**C-N1 attempt-01 remains FAILED.** Its 10/16 journeys per path, five warm-Q3
breaches and passed evidence workflow/Opus review remain historical outcomes.
C-N1a and C-N1b remain intact and uncommitted, with their accepted public
RED/GREEN, native proof, compatibility, isolated full Rust, format/lint and
Opus reviews; C-N1b's four advisory dispositions and documentation follow-up
remain unchanged. Neither correction nor this diagnostic establishes current
corpus acceptance. Q5 and settled footprint remain blocked; Part V stays
stopped. The 1.5× bound and **2,471,798,784-byte** settled-footprint ceiling
are unchanged.

The governing scope is [selected C-N1c](flow-plan.md#c-n1c-diagnose-member-query-cost-without-changing-the-product)
and the run charter's historical-binding, fixed-experiment, evidence-limits and
preservation invariants. Their later implementation authorization governs over
historical proposal-only ticket wording. The envelope is the existing local,
single-operator CLI/service on a shared macOS machine, with hostile project data
and large projects. Ousterhout's owner/cost reasoning is used to locate a
bounded next investigation; no new cache, interface or production abstraction
is introduced. There is no new behavior to pin with RED/GREEN and no reason
for a full Rust/compiler rerun.

## Executable and historical source binding

All new scratch receipts are in [`.cc/temp/c-n1c/`](../.cc/temp/c-n1c/).
Before any query, `target/release/tsparse` was verified and copied with executable
permissions to `.cc/temp/c-n1c/bin/tsparse`. Both SHA-256 values are:

`960af041beae11b8416f569a8421a1865061a3ee4d006c82b13a8218e3204fa8`.

`binary-preservation.json` records that first verification. `source-binding.json`
binds the copy to all 986 historical build-input hashes, both immutable raw
reports and the registered C-N1 receipt/terminal response. Both reports carry
the same executable hash and exactly the same source map as the archived build
manifest. This is a source-manifest/receipt binding, not a claim that current
HEAD represents the binary's source.

The historical registered command was
`cctl validate run native-corpus-journeys --queue-if-busy --scope full`,
run `vrun-2e028135-b79b-4b7d-99fe-f0922e2ed3ca`, terminal failed, between
2026-10-27T14:18:26.799706Z and 14:28:39.925833Z. Its unchanged wrapper recorded
inputs, built release with two jobs, then ran direct/service resources replays.
That command was **not** repeated here. Recorded toolchain: rustc/cargo 1.99.1,
Node v24.16.0, x86_64 Darwin 24.6.0; RUSTFLAGS/encoded flags unset.

| Archived C-N1 file under `attempt-01/journeys/` | SHA-256 |
| --- | --- |
| native-corpus-build-inputs.json | `fa1994337b2dfd2b50de8716226c38c27ed6864aac9ac66d1ba1bc21277ddb15` |
| native-corpus-current.json | `84bf606d32d0d7a438e91cd32d05abba8c725d7575e12549f3afa49a21dc6cf5` |
| native-corpus-service-current.json | `3cf8eeb4e0fd763710ac089a3a681bec50c74a6910cbc945d3f0e842919b66c5` |

Seven manifest entries differ from current working source; the other 979
match. No production file has been added since that manifest. Full historical
and current hashes are retained below and in `source-binding.json`.

| File | C-N1 SHA-256 | Current SHA-256 |
| --- | --- | --- |
| `src/cli/registry.rs` | `59ed41ebd376c2ad19e1b773a0a5cc16c2ff5e33caafd03e2ebe9e44f0ea7cd2` | `d4a0485b02024c118674d5ccdf00667c72a237982fab8074d13e853134fbd5a7` |
| `src/project/semantic/evaluation/contextual.rs` | `468c6500e65f8d68afa71bb0d405937666f3d874c8f645be216171e76de13c73` | `227b38104dd4d420b7d8d7686169672c20266bad50f3abafcb4cd80e5b49f401` |
| `src/project/semantic/evaluation/iteration.rs` | `778947cbe316478a4c0ecac334709bc34e2d871c5a11ccc507a584ce0d68109a` | `9ad2dbb6b9772e261c8953b137947a462a518f621d95cbc192bfb7cab9a977ec` |
| `src/project/semantic/evaluation/promises.rs` | `fbc91d56a479715728cded33d165ae6562bbcbd7c9239c3af04225189f05479a` | `4c612314c29c0f7e21e77208ca7586c434d5d86f8bf9578ca722381888e4cab9` |
| `src/project/semantic/evaluation/type_checks/signatures.rs` | `570585f7f2fadf362a7087702c3917dcd004ad009b1776c351d145ee8c814024` | `71c59518b113ecaffc68dd989e5b6626d5593d883047f9a989b2efa9c9014755` |
| `src/project/semantic/model.rs` | `df51933406c8b28abd396302a4030c28d4f55a7771dea858a5fd440486455359` | `9f856e60bf811a572d13676d22717c98dda566ef0b3a32f80790e2bab80a95c1` |
| `src/project/semantic/source/narrowing.rs` | `d20f2218dc65e0ddb87910a60d3d3cada5d9cbd0ed7003558d7af80df7e25779` | `e575a2227b3c58d6d8c74e5f9c765602c3f06fdcb6d363c2e7317d769f6168fe` |

The newer async/JSX implementations are not attributed to the historical binary.
For reference only, `historical-source/` contains exact hash-verified text for
these seven files, recovered from HEAD plus the immutable C-N1
`pre-checkpoint.diff` where needed. `historical-source-map.json` records each
basis. These are scratch source excerpts, not a checkout, rebuild or altered
working source. The old signature checker still emits the pending
async/generator-annotation refusal; the old contextual Pending consumer still
uses `UnsupportedSemanticForm`. Those historical gaps match all new outputs.

## Original, local and remapped input bracket

`verify-local-corpus.mjs` is a scratch adaptation of the immutable C-N0 verifier.
Only the report directory, explicit required original-baseline path, read-only
Git option and explanatory comments differ. The baseline remains
`.cc/temp/c-n0/corpus-verification-original-baseline.json`; absence now fails
rather than silently omitting that comparison. `git --no-optional-locks diff`
keeps the local index read-only. No corpus writes were authorized or performed.

Exact verifier invocations, from the session worktree:

```text
node .cc/temp/c-n1c/verify-local-corpus.mjs before
node .cc/temp/c-n1c/verify-local-corpus.mjs after
```

Both exited 0, `passed:true`, no failures. The after bracket follows service
shutdown and runtime removal. Original root comes from the immutable
`snapshot-provenance.json`:

```text
/Users/alex/github/typescript-agent-tools/.worktrees/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-f03075/.cc/temp/command-center-aa484f4-corpus
```

The child cwd, throughout every diagnostic query and administrative invocation:

```text
/Users/alex/github/typescript-agent-tools/.worktrees/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-3-746a03/.cc/temp/command-center-aa484f4-corpus
```

Both HEADs remain `aa484f422f00dfb64967d2008fac3c4f9a92538e`. Before and after:

| Identity | Digest / count |
| --- | --- |
| Both content digests | `0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a` |
| Original Git digest | `04d63c92fc716a4be4ec0af70cd8d9efc4f4965dca9de4f200a8a6cb5fc17d37` |
| Local Git digest | `c0edcc4b9db41c6794e7877f62343acf5cbd1132b0bf60b13dde9233e1c386e9` |
| Each full tree | 8,071 directories, 73,482 files, 103 symlinks |
| Commit blob checks | 6,258 tracked entries in each tree |
| Captured input union | 7,968: 7,879 original-prefix inputs remapped to identical local bytes; 89 unchanged external libraries |
| Program manifests | Both 7,639-file manifests, generated inputs and locks verified |
| Dependency inventory | 61,710 files, 103 symlinks, 1,518,400,874 bytes |

The pre-existing local/original index difference remains the only allowed Git
difference; neither tree's Git digest changed during this increment. The
verifier also retains independent-inode, symlink, generated/absent-input,
exact accounting and immutable native-capture hash checks. Checking only the
captures' original absolute paths was not substituted for local-input proof.
Full reports: `corpus-verification-before.json` and
`corpus-verification-after.json`, with separate stdout/stderr files.

## Fixed schedule, argv and environment

The sole foreground controller invocation was:

```text
python3 .cc/temp/c-n1c/controller.py
```

`schedule.json` records the planned 4 direct + 1 initialization + 8 warm +
4 sampled requests; `controller-result.json` confirms exactly those counts.
There were no replacements, timing retries, refreshes or restarted services.
The four immutable round-1 rows were selected in this order:

| Case | Operation | Original relative file | Original position |
| --- | --- | --- | --- |
| Q3 annotated-member | `--references` | `src/lib/specs/execution-service.ts` | `236:3` |
| Q3 contextual-member | `--references` | `src/lib/specs/workflow-cleanup-port.ts` | `24:5` |
| Q3 jsx-member | `--references` | `src/components/CollapsibleText.tsx` | `7:3` |
| Q4 annotated-member | `--type` | `src/lib/specs/execution-service.ts` | `236:3` |

Every actual argv uses the absolute preserved executable path, followed by:

```text
[--direct] --project tsconfig.native-corpus.json OPERATION --json --limit all --at POSITION FILE
```

Brackets above mean `--direct` appears only in the first four requests; no
literal brackets were passed. Each expanded exact argv/cwd/environment is in
`requests/<label>/started.json` and `receipt.json`. The corresponding raw
`stdout.bin`, `stderr.bin` and `equality.json` are retained. Before runtime,
the controller also verified that all four archived counterparts per case
(two paths × two rounds) have identical full outputs/exits/signals and that
the only argv difference is `--direct`.

`TSPARSE_MAX_MEMORY_MB` and `TSPARSE_QUERY_TIMEOUT_MS` were unset throughout,
as in C-N1; no runtime limit changed. The direct environment had no service
overrides. Only the private service and its clients received
`TSPARSE_SERVICE_DIR=/tmp/cn1c-316wwq_x` and
`TSPARSE_SERVICE_IDLE_SECS=120`. The short name was reserved before direct
queries but its private mode-0700 directory was created only afterward.
The initialization request was the annotated-member Q3 case, excluded from
warm timing interpretation. Its elapsed value is retained for lifecycle audit.
Relevant nonsecret locale, PATH, temporary-directory, Rust and allocator
settings are recorded for every invocation; allocator instrumentation and
DYLD injection were unset. This Python controller did not inherit the old
Node wrapper's 512 MiB heap setting; it does not run Node to execute queries.
The query binary's four process settings match C-N1.

## Every elapsed and host observation

These are separately labeled diagnostic wall observations, not acceptance
measurements. UTC and `monotonic_ns` bound each launch/completion observation;
wall time includes process launch/reap overhead. Python's timed wait polls
completion, so its observation can lag actual exit by up to approximately
50 ms. This matters particularly for the short Q4 control. No phase times
were derived by subtraction, and no ratios to C-N0 are used to pass a gate.
Historical C-N1 used its resource wrapper; this diagnostic records the exact
executable argv directly without that wrapper.

| Request | UTC start → end, 2026-10-27 | Controller elapsed ms | Exit | Load 1/5/15 min before → after |
| --- | --- | --- | --- | --- |
| direct-1-member-annotated-member | 17:24:16.056984 → 17:24:30.011389 | 13953.972855 | 1 | 2.305/2.780/3.315 → 2.501/2.805/3.315 |
| direct-2-member-contextual-member | 17:24:30.191865 → 17:24:42.572936 | 12380.711163 | 1 | 2.501/2.805/3.315 → 2.417/2.778/3.300 |
| direct-3-member-jsx-member | 17:24:42.750133 → 17:24:53.188992 | 10438.563201 | 1 | 2.417/2.778/3.300 → 2.325/2.739/3.276 |
| direct-4-type-annotated-member | 17:24:53.368351 → 17:25:01.566411 | 8197.825027 | 0 | 2.325/2.739/3.276 → 2.298/2.727/3.269 |
| init-member-annotated-member | 17:25:01.758913 → 17:25:15.847952 | 14088.627463 | 1 | 2.298/2.727/3.269 → 2.293/2.706/3.251 |
| warm-1-1-member-annotated-member | 17:25:16.170546 → 17:25:21.238304 | 5067.615434 | 1 | 2.293/2.706/3.251 → 2.510/2.744/3.261 |
| warm-1-2-member-contextual-member | 17:25:21.537267 → 17:25:26.506452 | 4969.048938 | 1 | 2.510/2.744/3.261 → 2.389/2.714/3.247 |
| warm-1-3-member-jsx-member | 17:25:26.813716 → 17:25:29.716181 | 2902.411388 | 1 | 2.389/2.714/3.247 → 2.918/2.818/3.281 |
| warm-1-4-type-annotated-member | 17:25:30.024878 → 17:25:30.247241 | 222.385755 | 0 | 2.918/2.818/3.281 → 2.918/2.818/3.281 |
| warm-2-1-member-annotated-member | 17:25:30.569614 → 17:25:35.794027 | 5224.262062 | 1 | 2.918/2.818/3.281 → 2.764/2.788/3.267 |
| warm-2-2-member-contextual-member | 17:25:36.096192 → 17:25:41.163275 | 5066.943957 | 1 | 2.764/2.788/3.267 → 2.863/2.808/3.271 |
| warm-2-3-member-jsx-member | 17:25:41.468788 → 17:25:44.106250 | 2637.379359 | 1 | 2.863/2.808/3.271 → 2.713/2.778/3.257 |
| warm-2-4-type-annotated-member | 17:25:44.382271 → 17:25:44.575715 | 193.465313 | 0 | 2.713/2.778/3.257 → 2.713/2.778/3.257 |
| sampled-1-member-annotated-member | 17:25:44.963631 → 17:25:53.576496 | 8612.605966 | 1 | 2.713/2.778/3.257 → 2.844/2.802/3.260 |
| sampled-2-member-contextual-member | 17:25:54.220098 → 17:26:01.381254 | 7160.928662 | 1 | 2.844/2.802/3.260 → 2.856/2.805/3.258 |
| sampled-3-member-jsx-member | 17:26:02.474061 → 17:26:07.161186 | 4686.956059 | 1 | 2.856/2.805/3.258 → 3.268/2.891/3.285 |
| sampled-4-type-annotated-member | 17:26:08.598552 → 17:26:08.850843 | 252.291261 | 0 | 3.166/2.875/3.277 → 3.166/2.875/3.277 |

Full-precision load triples and monotonic endpoints are in each receipt and
`observations.json`; the table rounds load only. `host/` retains 90 timestamped
snapshots: before/after each request plus observations approximately every two
seconds, each with exact `ps`, `vm_stat` and `sysctl vm.swapusage` commands,
streams and receipts. `host-summary.json` indexes concurrent process evidence.
The one/five/fifteen-minute load ranges were respectively
2.293457–3.267578, 2.706055–2.890625 and 3.247070–3.331055.
No cargo/rustc/clippy/nextest/vitest process was observed in those snapshots;
this task launched no build or test suite during measurement. Snapshots cannot
exclude an unrelated short-lived process between observations.

Concurrent activity included next-server PID 63764 (observed CPU up to 295.1%),
Chrome renderer PID 18630 (200.3%), other Codex and browser-tool processes,
and the controller/sampler themselves. These are instantaneous `ps` observations,
not integrated CPU attribution. Host swap usage rose from 2699.25 to 3149.25 MiB
(total 4096 MiB); `vm_stat` and per-process RSS remain raw supporting context.
No unrelated process was stopped. Neither these host observations nor the lower
load than the historical run establish a causal explanation or waive a gate.
Sampler-supplied footprint fields are retained incidentally in raw reports;
they are not a Q5 sequence, settled-footprint measurement or gate result.

Historical failed warm timings remain exactly as recorded:

| Q3 case / round | C-N0 ms | C-N1 ms | Ratio |
| --- | --- | --- | --- |
| contextual / 1 | 3000.695642999999 | 6386.747672999998 | 2.128422350 |
| JSX / 1 | 673.1195820000012 | 3679.3312430000005 | 5.466088555 |
| annotated / 2 | 2993.771527000001 | 5468.878135999999 | 1.826752004 |
| contextual / 2 | 3063.8943880000006 | 5502.6061830000035 | 1.795951650 |
| JSX / 2 | 668.0789210000003 | 3234.942891999999 | 4.842156803 |

The first historical annotated service call was cold and excluded. Every direct
ratio and warm Q4 ratio was ≤1.461638929. Direct execution includes a fresh
session/project load, so a smaller relative direct increase cannot by itself
identify a service-specific defect. There is no verified C-N0 executable for a
contemporaneous A/B comparison.

## Output and service identity checks

All 17 raw stdout/stderr byte comparisons, exit codes and signals equal the
immutable C-N1 counterparts. Each new request also matches every preceding
request for its own case across paths/repeats. JSON parsing is used for
administrative status only, not as a substitute for query byte comparison.
The archived journey rows retain stdout/stderr as decoded strings, not original
stream files or per-stream byte hashes. The controller compares each new raw
`.bin` stream with the UTF-8 encoding of the corresponding archived string
(`controller.py` line 116), without JSON normalization or selected-field
comparison. A read-only follow-up checked that none of the archived C-N1
stdout/stderr strings contains U+FFFD; there is no replacement-character
ambiguity in these records. Comparisons between new requests use raw bytes
on both sides. `review-advice-01/evidence-check.json` retains these checks.
Q3 exits are 1 with the old partial results; Q4 exits are 0. Every stderr is
empty and every signal is null. Stdout SHA-256 values are:

| Case | SHA-256 |
| --- | --- |
| member / annotated-member | `404af0695ed33657489899eb6e432165f2cf0120421088999c7d36a3f33cfc45` |
| member / contextual-member | `1bef44ec11c83ca856e465765c81259c7f218c891b215e61908d8b30e8830e88` |
| member / jsx-member | `920b0443b5fab58bd76102b84d7436ee63b51d38853286f3eefb297e443b4f14` |
| type / annotated-member | `7bcc547df70c7ddc8f9dd04e36ff16c413248efb265b4117e04679704594736c` |

`identity/<label>/` retains status and doctor bytes after each query, including
partial exits, plus process start/config/executable verification for every
service query. Direct checks confirm no private service. Exact administrative
argv: `--project tsconfig.native-corpus.json --references-status --json` and
`--doctor --project tsconfig.native-corpus.json --json`, on the preserved binary
with the same cwd/private environment. Every doctor reports pass.

Service identity: PID **41835**, generation **1**, build
`18e268b07fa02c18-2bad`, started_unix **1793121901**; sampler launch-time header
13:25:01.765 -0400. Limits: 6144 MiB / 60000 ms; idle timeout 120 s.
`ps -p 41835 -ww -o pid=,lstart=,command=` verifies the stable start and exact
`bin/tsparse --references-serve --project <absolute-local-config>` command.
`lsof -a -p 41835 -d txt -Fn` verifies the mapped preserved executable on each
check; the copy's hash is rechecked. `service-identity.json` owns exact strings.
The generation, limits, PID, build and process start stayed unchanged; no
repeated startup or stale-generation discard is evidenced.

## Sampling and its limits

The installed `/usr/bin/sample` usage and local man page were read before use;
`sample-man.txt` preserves its suspension/sampling semantics. Each ordinary,
unprivileged attach targeted PID 41835 on the same service. Actual argv:

```text
/usr/bin/sample 41835 DURATION 1 -fullPaths -file ABSOLUTE_PROFILE_PATH
```

The predetermined rule was `max(1, ceil(max(two preceding warm seconds) + 0.75))`:
6, 6, 4 and 1 seconds in case order. The controller launched each sampler,
waited 100 ms, launched its sole query, awaited both and checked outputs/identity
before moving on. No sampler was detached; there was no collection fault or
replacement. Collector exit status 0 and nonempty raw files are recorded in
`samplers/<label>/collection.json`, alongside raw collector streams/receipts.
Raw files below live under `profiles/` with suffix `.sample.txt`:

| Profile basename | Requested window / interval | Collector UTC start → observed completion | Raw bytes | SHA-256 |
| --- | --- | --- | --- | --- |
| [sampled-1-member-annotated-member](../.cc/temp/c-n1c/profiles/sampled-1-member-annotated-member.sample.txt) | 6 s / 1 ms | 17:25:44.855388 → 17:25:53.577225 | 75,192,625 | `29b71ba3597423d7f12e19948b77c22cad00346c5bb1187bf3d8cc975d49ed26` |
| [sampled-2-member-contextual-member](../.cc/temp/c-n1c/profiles/sampled-2-member-contextual-member.sample.txt) | 6 s / 1 ms | 17:25:54.113682 → 17:26:01.828573 | 75,509,746 | `035b3a16cfae4419e55f3166acfc6fa3d02aff3dc860c442f92ae4a5fb6318bb` |
| [sampled-3-member-jsx-member](../.cc/temp/c-n1c/profiles/sampled-3-member-jsx-member.sample.txt) | 4 s / 1 ms | 17:26:02.370297 → 17:26:07.948597 | 85,812,268 | `1da00146677a06aa2d2dc358113054e0ed04f28545c4fdd47ca8b4b267af9fd1` |
| [sampled-4-type-annotated-member](../.cc/temp/c-n1c/profiles/sampled-4-type-annotated-member.sample.txt) | 1 s / 1 ms | 17:26:08.492663 → 17:26:09.853353 | 30,540 | `09dab75cb3f914f0193a2c0b5bdcc7a383e7b8db48b0dc2dfc99fe3c910ceac5` |

The query UTC windows are in the timing table. Profile header start times
(converted from -0400) are 17:25:44.997, 17:25:54.184, 17:26:02.439 and
17:26:08.557 UTC. Collector start/completion timestamps bracket execution;
completion is observed after waiting for the query and can lag the sampler's
actual exit. Symbol processing/report writing is included in collector
lifetime, not necessarily in active stack collection. The reports do not
provide a timestamp for every stack event or an exact active-window endpoint.

The Q3 sampling windows excluded request start, freshness validation and final
response serialization/teardown. In each profile the per-request watchdog,
`tsparse-answer` and `tsparse-semantic` totals equal the main/accept totals:
3664, 3976 and 2405 respectively. Those request threads are present in every
sample; the main thread is already in `session::answered → join` throughout,
after validation, and the semantic worker is still evaluating the answer.
The annotated profile's header time is also 33.369 ms after client launch
(17:25:44.963631 UTC). The observed Q3 intervals are therefore interior semantic
execution, not full-request profiles. Final evaluator disposal, serialization
and worker teardown lie outside those observed intervals; allocator/drop frames
inside ongoing evaluation are a separate cost. The queries also outlasted their
nominal 6/6/4-second windows. These facts do not give exact phase boundaries or
measure earlier validation overlap.
The Q4 profile mostly captures idle time and only nine observations per visible
validation thread; its semantic worker is absent from the report. It cannot
quantify Q4 semantic cost. No favorable replacement was attempted for these
honest sampling limitations.

Symbols are Rust-v0 mangled names with readable module/function components,
addresses and offsets, not source-line debug information. Some semantic
backtraces begin inside deep evaluator functions rather than at thread entry;
those truncated ancestry paths cannot all be assigned to a specific candidate.
`profile-index.json` retains raw line numbers, branch counts, ancestors and the
first top-of-stack entries; it is an index, not a replacement for raw stacks.
Whole-process totals include concurrent waiting threads and recursive frames.
Counts below are individual inclusive branches or reported leaves, never
operation counts, exclusive phase milliseconds or additive CPU percentages.

## Observed cost and actual owners

| Observation | Raw evidence | Interpretation limit |
| --- | --- | --- |
| Active Q3 semantic worker | 3664 / 3976 / 2405 observations on `tsparse-semantic` in annotated/contextual/JSX profiles | These are sampling counts, not elapsed milliseconds. |
| Candidate prelude dominates the large connected subtree | `reference_symbol_at_site → check_site_prelude`: 2922 / 3422 / 1771 inclusive branch observations (raw lines 90 / 89 / 81) | Other fragmented ancestry exists; do not assign every sample to this branch. |
| Call resolution and downstream demands | Largest `resolved_signature_completion` branches 2760 / 3059 / 1505; overload branches 2274 / 2738 / 1480 | Nested branches overlap and must not be added. JSX's overload work is deeper under identifier/value acquisition, not necessarily the same immediate call as the other two. |
| Parsing, token-span rescans and binder work | Top-of-stack `Lexer::next_controlled`: 180 / 225 / 129; a `declaration_symbol_matching` iterator: 157 / 165 / 81; `Source::syntax`, `Ast::token_span` and `declaration_anchor_worker` are visible | Lexer work includes capture parsing and token/anchor rescans; it is not a file/parse count or proof of duplicate captures. See the overlapping ancestry counts below. |
| Allocation/release | `nanov2_malloc_type`: 190 / 218 / 129 leaves; `_nanov2_free`: 115 / 128 / 81, plus memmove and smaller drop/NativeSequence frames | Allocations occur under many semantic operations. No evidence isolates recovery bookkeeping as the dominant cost; final evaluator disposal is outside these observed Q3 intervals. |
| Waiting | Q3 main and `tsparse-answer` are in join/`__ulock_wait`; accept thread in `__accept`, watchdog mostly condition wait | Parent waiting is consistent with the semantic worker owning the outstanding answer, not independent additional CPU cost. |
| Filesystem validation | Q4 main has nine `Observations::unchanged_with` observations; seven visible workers have nine each under `first_decisive → still → entry/metadata/stat` | This is evidence of ordinary parallel validation. The Q3 main thread has already reached the post-validation join throughout; validation is outside those sampled intervals. Earlier overlap/contention remains unmeasured. |
| Serialization and final disposal | Q3 request threads persist in every sample, with main/answer joining and semantic demand still active | These late phases are outside the observed Q3 windows. Their cost is unmeasured, not zero. |

The annotated profile has 210 inclusive `Lexer::next_controlled` observations,
versus the report's 180 top-of-stack leaves (some lexer frames have sampled
children). Of the inclusive observations, 111 have `Source::syntax` ancestry,
62 have `Ast::token_span` ancestry and 58 have `declaration_anchor_worker`
ancestry. These groups overlap: 22 have both syntax and declaration-anchor
ancestry, so they must not be added as disjoint work. The corresponding leaf
counts are 92, 53 and 53, with 19 shared syntax/anchor leaves. The retained
`review-advice-01/evidence-check.json` records each matched line and ancestry.
The distinction matters: capture cache-miss counts alone omit token-span
rescans during later semantic operations.

The following source map uses hash-identical C-N1 files unless explicitly
marked historical. The complete hashes are in `source-binding.json`.

| Owner | Source-supported role |
| --- | --- |
| `src/cli/query.rs::here`, `src/project/session.rs::execute` | Direct uses a fresh one-shot session; its first request loads. A service retains the loaded project. |
| `src/project/session.rs::answer_if_current` | Starts speculative `tsparse-answer` while validating disk observations; returns it only after current-generation confirmation and discards stale work. |
| `src/project/program/disk.rs::Observations::unchanged_with`, `still` | Repeats captured operations with up to eight workers, preserving their ordered decision. |
| `src/service/mod.rs::handle`, `Action::Query` | Calls session execution under existing process limits; serde_json response serialization follows it. |
| `src/project/semantic/mod.rs::references`, `type_of_here`, `worker_until` | Creates and initializes a fresh request-local Evaluator; worker owns captures/caches and releases them before returning. Warm service does not retain the previous semantic answer. |
| `src/project/semantic/reference_search.rs::member_search`, `SearchState::run/candidate`, `ledger.rs` | Owns selection/related symbols, candidate work and final established/gap ledger. |
| `src/project/semantic/evaluation/reference_symbols.rs::reference_symbol_at_site`, `calls.rs::check_site_prelude` | Candidate acquisition demands actual enclosing calls outermost first before the selected root. This demanded native ordering cannot simply be skipped for speed. |
| `calls.rs::resolved_signature_completion` | Request-local CallRoot cache already handles Resolved/Failed/Resolving states; active-loop restoration and deferred completion matter. A hot function does not demonstrate a missing cache. |
| `evaluation/expression.rs`, `object_literals.rs`, `functions.rs`, `returns.rs`, `relations.rs`, `reads/narrowed.rs` | Observed downstream contextual argument, return/expression, relation and narrowed-read work. The profiles show paths, not a native conformance result. |
| `src/project/semantic/source.rs::syntax`, `CapturedSyntax::new` | Lazily parses a file from captured text on a request-local cache miss; builds syntax attachments. Source shows reuse within that request, with no cross-request syntax cache. |
| `src/ast.rs::token_span_worker/first_token_span_worker`, `src/project/binding/member.rs::declaration_anchor_worker` | Token/anchor queries invoke the shared lexer to locate the first token; this can occur outside capture parsing. These files also match the C-N1 manifest. |
| `src/project/binding/native_inputs.rs::declaration_read_origin`, `declaration_symbol_matching` | Maps declaration kind/span to native owner with a declaration scan and special-role rules. Visible cost is a later possible indexing target, not an established regression cause. |
| Historical `evaluation/contextual.rs`, `model.rs`, `source/narrowing.rs` | Any sampled contextual/recovery/narrowing interpretation uses `historical-source/`, whose hashes match C-N1, not the newer current async/JSX code. |

## Ranked explanations and smallest justified next step

1. **Strongly supported cost location: demanded semantic work under candidate
   call preludes.** All three member profiles show it. Source explains why a
   candidate can trigger overload/contextual/expression/return/relation work,
   including demands that ultimately produce a partial gap. Read-only comparison
   of `.cc/temp/c-n0/native-corpus-service-c-n0.json` with the immutable
   C-N1 `journeys/native-corpus-service-current.json` shows stdout changed for
   exactly the three Q3 member cases, in both rounds. All five Q4 cases retain
   byte-identical UTF-8 stdout/stderr and exit channels in both rounds; their
   warm ratios remain 1.228156522–1.461638929. `review-advice-01/evidence-check.json`
   records each pairing, exact report hashes and full-precision ratios.
   The same historical C-N1 binary here reproduces warm annotated/contextual
   magnitudes of 4.969–5.224 s and JSX magnitudes of 2.637–2.902 s at lower
   load averages than the historical failed warm-member rows. During the sampled
   intervals the semantic worker performs the sustained query work, while
   main/answer/accept wait and the watchdog mostly waits with brief limit checks.
   Together these observations favour newly demanded semantic work over host
   contention alone: that explanation is supported, not merely speculative.
   They still do not identify which demands are new, distinguish necessary work
   from redundancy, or causally assign the C-N0→C-N1 time delta.
2. **Supported contributors: request-local source capture/parsing, token-span
   rescans and declaration lookup, plus allocation.** Lexer/capture/lookup/allocator
   frames occur inside semantic demand. They justify measuring those costs with the calling work,
   not changing service freshness or guessing a global cache. Neither the
   number of captures nor avoidable rework is established by sampling.
3. **Open discriminator: distinct necessary demands versus repeated work within
   one request.** Recursive and nested stacks show broad acquisition, not
   invocation identities or cache hit/miss counts. Existing call, loop and
   syntax caches make a blanket missing-cache diagnosis unjustified.
4. **Possible modifier, not a sufficient attribution: host/freshness contention.**
   Source establishes overlap and Q4 samples show validation. Shared-host CPU
   and swap activity are real. The member samples' main thread is waiting for
   semantic completion after validation throughout, so filesystem validation
   does not account for work inside the sampled Q3 interval. Earlier overlap and
   scheduling sensitivity remain unmeasured; no exclusive contention time is available.
5. **Not established as primary: recovery handling; final disposal and wire
   serialization unmeasured.** Allocation/recovery frames exist during semantic
   work but do not isolate recovery bookkeeping's contribution. Final disposal
   and serialization are outside the observed Q3 intervals, not absent costs.
   No precise contribution to the complete request is claimed.

**Recommend one later owner-selected request-local acquisition census at
`evaluation/calls.rs`, not an optimization yet.** On the then-current source
(including C-N1a/b), use the same three Q3 rows and Q4 control in a separately
bounded four-case experiment. At existing CallRoot identities, record normal
resolved/failed cache hits, missing/resolving entries, deferred results and
active-loop restoration/removal, with counts tied to exact file/token roots
and the invoking candidate. Separately count request-local `Source::syntax`
cache misses, declaration-lookup work, and token-span/first-token rescans through
`Ast::token_span_worker/first_token_span_worker` and `declaration_anchor_worker`
for those demands. Retain the calling context so anchor work nested inside
capture is not counted twice, and distinguish capture parsing from rescans
outside capture. Keep inclusive
elapsed observations explicitly nested; do not sum them into exclusive phase
costs. The question is whether cost follows many distinct demanded roots/files
or repeated acquisition of the same identity/state within one request.

If roots are mostly distinct, compare an owner-local declaration lookup/index
or capture representation change with leaving behavior unchanged; do not
remove native demanded checking. If the same roots are repeatedly acquired,
first establish whether resolving/loop/deferred semantics require that work
before proposing memoization. This is narrower than a persistent service
semantic cache, whose generation invalidation, memory and contextual-state
obligations the present evidence has not justified. The current boundaries
already hide the relevant lifecycle decisions; an extra manager is unnecessary.

A later diagnostic must prove its accounting preserves complete outputs/exits
against an uninstrumented build of the **same current source**, including
partial/failure channels and repeated requests. Any resulting optimization
needs public failing behavior/reproduction evidence where applicable, pinned
TypeScript proof for ordinary/recursive/contextual/loop/deferred/unsupported
paths, complete group/range/cause-order equality, and direct/service plus
freshness preservation. It must retain distinct resource/internal failures.
Performance benefit and footprint still need separately authorized measurement;
this recommendation neither authorizes nor performs that experiment. No
historical A/B cause can be recovered merely by adding current counters.

## Preservation, cleanup and delivery checks

`preservation-before.json` fingerprints 20,473 pre-existing files/symlinks,
including tracked/nonignored work, old scratch evidence, C-N0, C-N1 attempt-01,
C-N1a/b receipts, native captures, blocked N8c assets, current corpus reports,
maintained source/tests/tools/guidance/generated files and the release binary.
The corpus trees are bracketed separately. `pre-diagnostic.diff` and
`git-status-before.txt` preserve the accumulated working state above HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`.

`preservation-after.json` and `invariant-audit.json` record the final comparison:
only current C-N1c status in `docs/flow-plan.md` is allowed to differ among
pre-existing files; the only new maintained file is this report. Scratch code
and receipts live only under C-N1c. No maintained tool, test, source, registry,
CLI guidance, build configuration, old report or native capture was changed.
The original `artifact-hashes.json` indexes the submitted diagnostic revision;
its document hashes are historical after the review follow-up. New hashes and
preservation checks for the revised documents live in
`review-advice-01/verification.json`. The original artifact index, raw profiles,
receipts and native capture inventories remain immutable.

Exact cleanup: at 17:26:10.077723 UTC the preserved binary ran
`--project tsconfig.native-corpus.json --references-stop` in the frozen local
cwd with the same private runtime environment. It exited 0 at observed
17:26:11.559688 UTC, stdout `stopped: pid 41835\n`, empty stderr, no signal.
PID absence was verified before deleting `/tmp/cn1c-316wwq_x`; status then
reported no service and doctor passed. Cleanup completed 17:26:11.680463 UTC.
No fallback signal was needed. All query/sampler children were awaited in the
foreground controller's finally paths; final PID checks are in
`process-cleanup-audit.json`. Its 23 PIDs cover the 17 queries, four samplers,
service and controller. Administrative children are a separate proof: every
status, doctor, ps, lsof, vm_stat, sysctl and scoped-stop invocation uses
`run() → finish() → wait()`, synchronously waiting/reaping before returning;
the host-monitor thread is joined before cleanup finishes. The read-only
follow-up enumerates 335 completed administrative/host receipts, all exit 0
with no signal, in `review-advice-01/evidence-check.json`. Those children were
reaped by construction rather than enumerated in the 23-PID absence audit.
No task process remains.

No full Rust/compiler/acceptance command is part of this increment. The owner
reports that round-one Opus 5.5 xhigh review passed. The optional-advice changes
below refine documentation only; no fresh review of those revisions is claimed.

Registered checks ran serially after collection and cleanup:

| Registered check | Run | UTC interval, 2026-10-27 | Result |
| --- | --- | --- | --- |
| `cctl validate run format --queue-if-busy --json` | `vrun-49426b0e-31c1-4893-bce0-9fd6f986f047` | 17:33:41.793932–17:33:45.525777 | PASS; changed scope |
| `cctl validate run lint --queue-if-busy --json` | `vrun-ac6f95e7-e2b8-4fc0-ba3d-6a851caf3fea` | 17:33:45.526689–17:33:47.742118 | PASS; effective full scope |

These engine checks validate Rust formatting/lint, not the causal claims or
corpus acceptance. `validation/` retains exact receipts and terminal JSON.
Final documentation/audit additions afterward do not alter checked Rust bytes.

Selected preservation receipt hashes (SHA-256):

| Receipt | SHA-256 |
| --- | --- |
| `binary-preservation.json` | `148d4503c8adaced06784d5ceeafc0fe17fe862b63de1a2ffec8b3c0912e44a0` |
| `source-binding.json` | `731b8272370ff3b23b4bc08b9732bba562d59f3540831bc090f57d4b5b12489b` |
| `corpus-verification-before.json` | `e91ba51fa2b3602f1911cad72b05a3458a392f77cefadaf53798574507105c84` |
| `corpus-verification-after.json` | `26dc6d1c30fdcba578106543a9bc686feb7adde0c1ead861505e69dbb4805dfc` |
| `preservation-before.json` | `5cbca881fb58f4652691945c15571cb63d53d2126b45f14e5a6a08e39671a95f` |
| `preservation-after.json` | `90f19a8e51f2fb6bdaf3cd189cede50a0270cae4f4468e90837e96030df74ea2` |
| `invariant-audit.json` | `026ffdf97f83646dafdb4d3e48db6928b23fac219e10843a0c29594a72a38774` |
| `process-cleanup-audit.json` | `917abf288a0f5fb48ce1925ae1252328b1b864bc1700620561c33e944c5a6222` |
| `cleanup.json` | `b0000184d2cd95ee67258fc8035f1d3af20ed9cfa1df21a3fae8b303d1160be5` |

**Final verdict: diagnostic complete, with causal attribution inconclusive.**
No optimization, compiler experiment, blocked N8c work, Q5/settled-footprint
measurement, checkpoint rerun, Part V work, commit, merge or release occurred.
Those follow-ups remain outside the charter's non-goals boundary and require
separate owner selection. C-N1 is still failed.

## Round-one optional advice

All six IDs below share the prefix
`run-4da8338c-7cbb-498e-a922-6ad0786f93d2.member-cost:round:1:reviewer-1:`.

| Advisory suffix | Disposition | Change |
| --- | --- | --- |
| 1 | addressed | States that the observed Q3 intervals exclude request start/validation and final disposal/serialization/teardown, with equal thread totals and main-thread join evidence. Earlier overlap and unmeasured late costs remain explicit. |
| 2 | addressed | Separates lexer leaves from inclusive observations and overlapping syntax/token-span/anchor ancestry; extends the proposed census to token-span rescans. No additional experiment was performed. |
| 3 | addressed | Cites the paired C-N0/C-N1 service output changes, unchanged Q4 channels/timings, lower-load diagnostic magnitudes and semantic-worker stacks as evidence favouring newly demanded semantic work, without claiming causation. |
| 4 | addressed | Names UTF-8 re-encoding of archived decoded stdout/stderr strings as the historical byte-comparison representation and records the absence of U+FFFD. New-to-new comparisons remain raw bytes. |
| 5 | addressed | Distinguishes the 23-PID absence audit from the 335 synchronously awaited/reaped administrative and host children. |
| 6 | addressed | Separates the validation introduction into paragraphs and removes the extra blank line before its table. |

The follow-up uses only retained evidence and hash-identical source reads. It
adds no runtime request, sampler, compiler experiment or product change. No
behavior changed, so there is no new behavior-level RED/GREEN obligation.
`review-advice-01/` retains the pre-revision documents, read-only checks,
follow-up validation receipts and preservation verification. C-N1 remains
FAILED; Q5/settled footprint remain blocked and Part V stopped.

Documentation follow-up checks passed through registered validation:

| Check | Run | Result |
| --- | --- | --- |
| format | `vrun-73b21f13-1389-4d70-aac0-3ce0a898c60e` | PASS |
| lint | `vrun-fcb385d0-714e-4077-a7f5-b73e34cc2e44` | PASS |
