# C-N1f: exact relation and variance demand observation

**Stopped; first-use versus repeated work remains inconclusive. No product optimization is justified by this attempt.** The immutable baseline completed all thirteen fixed requests. The first instrumented direct annotated-member Q3 request returned `SemanticDeadline` after **60,254.537 ms**, under the unchanged 60,000-ms limit. It left an incomplete **35,913,098-byte** worker JSON file. Collection stopped immediately: **14 requests attempted, zero complete instrumented observations, twelve instrumented requests skipped**. There was no retry, favorable-row selection, raised limit, extra case, fresh sampler or acceptance run.

The corresponding stdout differs from the baseline. Both processes exited 1 with empty stderr and no signal, but equal exit codes do not make these outcomes equal: baseline Q3 is a partial reference answer; the instrumented outcome is a deadline error. The observation cannot establish public compatibility or any relation/variance demand distribution. Partial serialized counters are deliberately not salvaged into quantitative claims.

All four temporary source files were restored exactly; all **986** build inputs match their saved pre-increment hashes. Only this report and current C-N1f status in `flow-plan.md` are permanent changes. Build, validation and review status are recorded below. **C-N1 remains FAILED; Q5/settled-footprint acceptance remains blocked; Part V remains stopped.** Original correctness, 1.5× time and **2,471,798,784-byte** footprint gates stand.

## Governing contract and operating envelope

[Selected C-N1f](flow-plan.md#c-n1f-identify-type-relation-and-variance-work) and the [run charter](../.cc/run-docs/run-6b5868e6-eec5-4222-8f31-903adb602f47.relation-census/charter.md) require a stopped/inconclusive result on incomplete observation, resource termination or output drift. That rule governs this disposition; it does not authorize another instrumentation attempt here. The later bounded Capability F implementation authority governs historical proposal-only language. C-N1d and C-N1e recommendations are context, not additional mandatory experiments.

The Ousterhout skill was applied within ENVELOPE.md's local, single-operator CLI/service, concurrent-worktree and large-project constraints. Observing the existing owners preserves information ownership better than introducing a second semantic cache, guessed identity or new query. The chosen collector was request-local aggregation at those owners, with parent-linked candidate/call/variance scopes. This implementation did not produce a complete observation within the ordinary deadline. No additional product abstraction survives.

There is no new product behavior to pin with a semantic RED. Test-first and a broad compiler/test rerun were intentionally skipped. Source restoration, public equality checks and registered release builds are the executable controls; the instrumented public-equality control **failed** and is retained as such.

## Historical call-graph reanalysis

[profiles.py](../.cc/temp/c-n1f/profiles.py) and [profile-ancestry.py](../.cc/temp/c-n1f/profile-ancestry.py) read the immutable C-N1c files and verify each hash against the existing `profile-index.json`. [profile-analysis.json](../.cc/temp/c-n1f/profile-analysis.json) and [profile-ancestry.json](../.cc/temp/c-n1f/profile-ancestry.json) retain every selected raw line, count and ancestry. The original index and profiles were not rewritten.

Parsing starts after `Call graph:` (line 23 in all four files), and stops **before** `Total number in stack` or `Sort by top`, whichever comes first. The separate recursive-total and top-of-stack summaries contribute nothing. The tree regex is `^([ +!:|]*)(\d+) (.+)`; prefix length determines depth. Ancestors at equal or greater depth are popped; thread headers reset the stack. Only `tsparse-semantic` branches are counted. All nonempty call-graph lines parsed.

The relation group matches the exact function-name substrings `raw_type_related_completion`, `recursive_relation_completion`, `structured_relation_completion`, and `check_relation_session_completion`, including their mangled closure frames. Variance matches `variances_worker_completion`; call matches `resolved_signature_completion`; candidate/site matches `reference_symbol_at_site`. For each group, a matching ancestor suppresses a descendant's inclusive count. Joint groups count the first node on a path where both memberships are present. Different groups overlap and **must not be added**.

| Historical case | Relation group | Variance | Relation ∩ call | Variance ∩ call | Relation ∩ variance | Stop before line |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| sampled-1-member-annotated-member.sample.txt | 1928 | 1174 | 1487 | 733 | 1174 | 112833 |
| sampled-2-member-contextual-member.sample.txt | 1932 | 905 | 1646 | 619 | 905 | 118352 |
| sampled-3-member-jsx-member.sample.txt | 1616 | 946 | 1236 | 566 | 946 | 119092 |
| sampled-4-type-annotated-member.sample.txt | 0 | 0 | 0 | 0 | 0 | 156 |

These are historical inclusive sampled ancestry counts, not current/exclusive milliseconds, comparison counts, cache misses or evidence of redundancy. Missing/truncated callers are not reconstructed. Relation/call and relation/candidate membership differ because some reported branches lack those ancestors; absence does not establish work outside a call/candidate. Q4 has no matching semantic frames in its sampled window, which does not establish zero query work. Source changes and host/order differences prevent historical-to-current causal attribution.

| Raw profile | SHA-256 | Largest relation root (line/count) | Largest variance root (line/count) |
| --- | --- | --- | --- |
| sampled-1-member-annotated-member.sample.txt | `29b71ba3597423d7f12e19948b77c22cad00346c5bb1187bf3d8cc975d49ed26` | 15029 / 538 | 15028 / 538 |
| sampled-2-member-contextual-member.sample.txt | `035b3a16cfae4419e55f3166acfc6fa3d02aff3dc860c442f92ae4a5fb6318bb` | 17134 / 434 | 17133 / 434 |
| sampled-3-member-jsx-member.sample.txt | `1da00146677a06aa2d2dc358113054e0ed04f28545c4fdd47ca8b4b267af9fd1` | 12609 / 394 | 12658 / 277 |
| sampled-4-type-annotated-member.sample.txt | `09dab75cb3f914f0193a2c0b5bdcc7a383e7b8db48b0dc2dfc99fe3c910ceac5` | none observed | none observed |

For example, JSX's line 12609 relation root carries 394 samples with 189 retained ancestors; its largest variance root is line 12658, 277 samples, with 238 retained ancestors. The full trees locate relation and marker-variance work inside the observed call preparation, while preserving the truncation limitation. This supports the choice of observation owners, not a cache or optimization recommendation.

## Temporary observer: exact definitions and scope

The complete [observation.patch](../.cc/temp/c-n1f/observation.patch), [instrument.py](../.cc/temp/c-n1f/instrument.py), [census.rs](../.cc/temp/c-n1f/census.rs), [paired hashes](../.cc/temp/c-n1f/patch-manifest.json), `originals/` and `instrumented-source/` are archived. The patch compares saved working bytes above HEAD, not HEAD alone. `instrument.py` resolves its scratch path from the current worktree; the archived patch includes this run's absolute collector path. Reproduction needs the archived working sources and a newly authorized scratch destination; never rerun the exclusive-output controller over these receipts.

Only four product files were temporarily edited:

| File/owner | Observation |
| --- | --- |
| `semantic/mod.rs::worker_until` | Start TLS collector on the semantic parsing worker, copy already-loaded file IDs/paths, serialize after the existing catch/cleanup boundary; loading and freshness threads have no collector. |
| `evaluation/reference_symbols.rs::reference_symbol_at_site` | Parent-linked scope using the existing exact selection Location. These are reference-site scopes, including selected/candidate sites, not a new semantic name identity. |
| `evaluation/calls.rs::resolved_signature_completion` | Parent-linked exact CallRoot file/span/kind scope, read from the existing root/site fields. No new recipe or call resolution. |
| `evaluation/relations.rs` | Both installed lookup sites; shared `RelationsState::store`; recursive comparison/Maybe/overflow branches; variance entry/provisional/final lifecycle. |

The source premises were checked in the restored owner: `KeyPart` near line 313, `RelationKeyValue`/`RelationKey` near 350/358, `CheckedKey::equivalent` near 391, `RelationsState::store` near 486, `variances_worker_completion` near 610, raw lookup near 1392, recursive lookup near 2718, and `reset_relation_maybe` near 2902. The raw/restored files and hashes preserve exact line binding independently of the later instrumentation offsets.

**Exact relation identity.** The observer interns `(RelationKind, RelationKey)`. Hashing uses the existing fingerprint and relation kind; equality delegates to the owner's exact `CheckedKey::equivalent`. An ordinary key retains ordered source/target TypeIds and IntersectionState. A generic key retains every ordered `KeyPart` and IntersectionState. Equal fingerprints alone never merge keys. Original raw-call TypeIds are retained separately before literal normalization; recursive source/target arguments are also retained. Type IDs, generic parameters and symbol identities are copied as existing values, with exact variant/ID serialization after request work. No type rendering, name, source spelling or hash substitutes for identity. All numeric IDs are request-local; different IDs cannot establish semantically redundant types.

**Event families, which must not be summed as disjoint work.** Lookup events (`absent`, `returned_hit`, `reporting_recheck`) are separate from comparison starts/completions and stores. Both lookup sites retain site/report mode and cached true/false, clean/recovered and overflow state. The cache classification reads the already-cloned entry, then **copies** the reporting-recheck decision as `site == "recursive" && report && !value && overflow.is_none()` before the original branch. It does not read a recorded branch outcome or perform another native lookup. This expression exactly negates the current owner's returned-hit condition for a present recursive entry, so the copy introduces no classification discrepancy in these archived sources; it still duplicates a decision and could drift. Any separately authorized future observer should record the branch taken at the owner's own branch point. The archived observer is unchanged, and no valid runtime counts are inferred from that predicate equivalence. Raw and recursive invocations record clean/recovered/outer-failure exits. Recursive comparisons record True/False/Maybe/Unknown or outer failure before the existing ordered reset/store operations. Maybe exact/broadest hits, complexity/depth overflow, early pre-key overflow, commit decisions, commit-ready writes and discards have separate counters. Broadest assumption identity is retained separately from the requested installed key. Store events observe the actual entry before the shared insertion; store-site rows have no reporting invocation of their own.

The existing policy deliberately recomputes an ordinary failed cached comparison when reporting. `recursive_relation_completion` returns that cached False only when not reporting or when the entry has overflow; a successful cached comparison returns in either mode. Per-invocation Maybe assumptions are not installed-cache hits. `reset_relation_maybe` commits successful/root-Maybe assumptions in native order, and discards failed/dependency-aborted assumptions. These are source-supported distinctions, **not measured repetition distributions from this stopped trace**. Changing the policy needs separate native-backed behavior proof.

**Variance identity/lifecycle.** The actual `NativeSymbolIdentity` is the equality key. An observation-only active set brackets first-use computation and is removed by a scope guard, including unwinding. Entry distinguishes first use, active/in-progress hit, and completed clean/recovered/failure hit. Empty-vector length is never used to infer cache state: completed zero-parameter results can be empty too. Native provisional installation, final clean/recovered/failure installation and final-empty result are separate events. Existing parameter count is recorded at entry; modifiers and parameter IDs are copied only from the native modifier operation already executed in the loop. No extra modifier query is made. The native resolution window, provisional cache, final insertion, recovery order and reliability accumulation are unchanged.

**Nesting and resources.** Rows aggregate by current parent-linked context, event, exact identity, available original pair, lookup site and report mode. Reentrant call/variance scopes restore their parents through guards. An event belongs to one immediate context; an offline inclusive roll-up may also include its ancestors, so ancestor totals overlap. “Inside variance” would count an event once if any variance ancestor exists, rather than once per active variance. There is no per-node timing or unbounded event log. Aggregate counts use checked addition; dropped records, counter overflow, incomplete operation/scope exits, remaining active variance identities and current context are explicit. Each identity/context/row/parameter map has a 500,000-entry ceiling; request IDs are process-local and the fixed schedule bounds their use. Missing labels would not remove identities.

The collector serializes one scratch JSON after semantic work, using `serde_json::to_writer` directly on a bare File; this is **unbuffered output on the semantic worker before the answer returns to the CLI**. It never writes stdout/stderr, but delivery remains inside the product process's ordinary deadline. `resources.rs::Limits` (lines 27–33) contains only a depth budget; `Control` also checks supersession, but carries no elapsed-time budget. `process_limits.rs::run` (lines 380–428) owns the watchdog that exits the process on a deadline. The existing “deadline observation” comment in `worker_until` does not add a deadline check to `Control`.

The archived worker hook calls `census::finish` with `"ok"` only after `work(...)` and the final `control.check()` have returned `Ok`. The trace contains `"outcome":"ok"` at zero-based byte offset **4,595,863**, establishing that the instrumented semantic work had returned successfully before trace delivery was interrupted. An `Ok` reference answer may still be partial; this fact establishes neither public output equality nor completed demand accounting. The default serde_json object representation serializes these top-level keys alphabetically. The `"rows":[` field starts at zero-based byte offset **4,600,440**; **31,312,650 row-payload bytes** follow before the file ends mid-string. Thus roughly 31 MB of rows were written unbuffered while the completed semantic answer was still held on the worker's return path, until the process watchdog fired.

These facts identify the observer's output placement and unbuffered delivery as major contributors to the stop. Serialization occurred after semantic computation, **not after request delivery**; the implementation did not realize the contract's guidance that keys/IDs “may be serialized after the request.” Activation, copying, aggregation, retention and teardown add other overhead, and no exclusive serialization duration or precise causal percentage was measured. Host conditions also differ: the instrumented request started at one-minute load **6.9331**, **19.213256 seconds** after the registered instrumented build ended; baseline before/after request observations ranged **2.1860–3.5303**. These archived conditions prevent attributing the entire elapsed-time difference to one observer operation. [The review evidence check](../.cc/temp/c-n1f/review-advice-01/before-verification.json) reproduces offsets, byte counts, load observations, build/query timestamps and owner hashes. No retry or observer repair was made; a different delivery design requires a separate owner-authorized diagnostic.

The raw trace's `"complete":true` at zero-based byte offset **36** is a **hard-coded constant** constructed in `census::finish` before serialization and emitted near the beginning of the file. It is not a completion acknowledgement. The truncated file is incomplete regardless of that field, and none of its partial counters is accepted as quantitative evidence.

## Completeness and demand-distribution disposition

[accounting.py](../.cc/temp/c-n1f/accounting.py) defines independent row/totals, operation-enter/exit, scope-enter/exit, comparison-start/outcome, store-value/recovery and variance-first/provisional/final reconciliations. Exact key uniqueness, lookup site/report distributions, first/distinct/repeated key frequencies, comparison multiplicities, variance nesting and full per-key/per-context distributions are specified for a complete trace. Prefix dependency exits are separated from started comparisons. [analyze.py](../.cc/temp/c-n1f/analyze.py) retains the actual failed parsing outcome rather than asserting those checks passed.

| Requested evidence | Result |
| --- | --- |
| First-use/repeated exact relation questions and comparisons | Unavailable: zero complete instrumented traces. |
| Actual installed-cache decision distributions and Maybe/store reconciliation | Unavailable; instrumentation is archived but no complete runtime accounting passed. |
| Variance first-use/completed/in-progress hits, final outcomes and parameter distributions | Unavailable; no counts inferred from a partial file or empty vectors. |
| Relation work within first-use variance computations | Unavailable; historical ancestry remains the only quantitative location evidence. |
| Most-demanded exact identities and candidate/call contexts | Unavailable; partial identity tables are not selected as favorable evidence. |
| Dropped/overflow/incomplete-scope totals | Cannot be validated from the malformed trace; zero is not claimed. |
| Public correspondence | One attempted pair differs in stdout; all completed baseline repeat/direct-service checks match. |

[stop-disposition.json](../.cc/temp/c-n1f/stop-disposition.json), [analysis-summary.json](../.cc/temp/c-n1f/analysis-summary.json), the [controller failure](../.cc/temp/c-n1f/instrumented/controller-failure.txt) and [raw truncated trace](../.cc/temp/c-n1f/traces/worker-49784-1.json) retain the negative evidence. Trace SHA-256 is `22a4d07c54c591e2483d0493aaf70fd1c18daffdc5c248dafd5641f0c9ad8a07`; JSON parsing fails at its final unterminated string. The controller's `completedRequests: 0` means zero **accepted instrumented observations**, not zero attempted product queries: the direct request's full receipt/stdout/stderr exists. Its trace check failed before live equality bookkeeping, so the offline byte comparison explicitly records stdout false, stderr/exit/signal true. No subsequent query was issued.

## Images, source, compiler and wrapper provenance

All new scratch files are under [`.cc/temp/c-n1f`](../.cc/temp/c-n1f/). [before-manifest.json](../.cc/temp/c-n1f/before-manifest.json), the [source archive](../.cc/temp/c-n1f/baseline-source.tar.gz), [archive hash](../.cc/temp/c-n1f/baseline-source-archive.json), `pre-status.bin` and `pre-diff.bin` bind the accumulated work above unchanged HEAD `1d203535f29620e7c2c131ac127fafcad05e519f`.

Baseline reuse was allowed only after all 986 current input hashes matched C-N1e's restored manifest and restored image receipt. [baseline-reuse.json](../.cc/temp/c-n1f/baseline-reuse.json) and `builds/baseline/inherited-*` preserve the original successful registered build's raw receipt, source map, compiler/process observations and executable binding. This uses C-N1e's **restored** image, not its measured baseline/prototype image. The restored compiler path/hash still matches its archived record. Baseline, instrumented and restored images have separate immutable names and manifests; identical source does not imply identical build identity or executable bytes.

Both new release builds use only `cctl validate run storage-benchmark-build --queue-if-busy --scope full --json`, through [build.py](../.cc/temp/c-n1f/build.py). Raw `stdout.bin`/`stderr.bin` and before/after source inventories are bracketed by UTC receipt times; later status-only receipts are not substituted for ordering. The actual wrapper executes `cargo build --offline --release --jobs 2 --bin tsparse --bench references`. No direct cargo or detached command was used; no same-worktree test/build overlapped product runtime collection. The corpus verifier is a read-only input check, separate from product runtime.

The live canonical wrappers are actually under `scripts/validate/`; [registered-wrapper/manifest.json](../.cc/temp/c-n1f/registered-wrapper/manifest.json) and byte copies preserve those exact inputs. `common.sh` is `0c037062344075b766c94b663ae3c0ff10601f11c8a3826387c744d7bb6865c2`, differing from C-N1e's original experiment wrapper (`8f9a387e8e4798cf0621ea322987e0524370014d7b57c5bc7c0452d6c0f6bad8`) and this worktree's copy. This is the pre-existing external drift; the canonical checkout was not edited. The storage build wrapper remains `b37ba1d5e5aa856f00d73270790181fc6bdc271dc87b765dab9a6e089579d49d`.

Actual build-process PATH/overrides, command ancestry, mapped executables and `rustc -Vv` metadata are preserved per build in `compiler.json` and `process-environment.json`, with observer errors separately retained. The observed compiler is `/usr/local/Cellar/rust/1.99.1/bin/rustc`, SHA-256 `b81938e1cb5bc1459f11f2b7dfff3c7655ffdb739bd106fdfde40f7e31f7c4cd`, Homebrew 1.99.1, commit `58cf8f9c35b355199727627d07ae34a4e2846d67`, x86_64-apple-darwin / LLVM 23.1.4. [provenance-checks.json](../.cc/temp/c-n1f/provenance-checks.json) checks mapped actual compiler records and archived image hashes. Caller PATH is not substituted for the build environment. Both new builds observed RUSTC, RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS, RUSTC_WRAPPER, RUSTC_WORKSPACE_WRAPPER, RUSTUP_TOOLCHAIN and CARGO_TARGET_DIR unset; RUST_BUILD_JOBS=4, FORCE_COLOR=0 and NO_COLOR=1. Explicit build --jobs 2 still governs. Observer-error arrays are empty; 0.2-second process sampling cannot rule out uncaptured short-lived processes. The extra scratch collector is bound by the patch manifest and [during-build hash check](../.cc/temp/c-n1f/extra-inputs-during-build.json); it is additional to the 986 ordinary inputs.

| Image | Registered run | UTC interval | Executable SHA-256 |
| --- | --- | --- | --- |
| baseline (reused C-N1e restored) | `vrun-ef387969-1403-47f5-831d-8aeacc7bc885` | 2026-10-27T19:17:53.070951+00:00 → 2026-10-27T19:23:21.892539+00:00 | `a33bb6b2d4a17a25d6705712e9d314846f3c29afcb7a9cb82ab4881c626dbf70` |
| instrumented | `vrun-748125d0-8cd5-4767-a661-440db2ca3a4b` | 2026-10-27T20:04:11.277962+00:00 → 2026-10-27T20:10:16.524559+00:00 | `d42a71439ad657ee77f34cbf1575a7ea666b0be3891359cd6e7237eeb62ab11d` |
| restored | `vrun-7f80fd30-0547-4f31-8539-26370b81d186` | 2026-10-27T20:11:59.556318+00:00 → 2026-10-27T20:17:28.195406+00:00 | `bec7734002df5a0525db67c1d6b48da7ef24ae053481f2a739b98b25c9ec8fd8` |

## Fixed matrix, inputs and services

The fixed order was four direct requests, annotated Q3 private-service initialization, then two warm rounds of the same four. Planned total was 13 per image. The instrumented stop leaves the other twelve slots explicitly unexecuted. [controller.py](../.cc/temp/c-n1f/controller.py) adds completeness/reconciliation checks to the inspected C-N1e controller; [baseline-controller-used.py](../.cc/temp/c-n1f/baseline-controller-used.py) preserves the baseline's pre-trace-check version. Exact argv is copied from the **C-N1e baseline request receipts**:

```text
EXECUTABLE [--direct] --project tsconfig.native-corpus.json OP --json --limit all --at POSITION FILE
```

| Case | OP | POSITION | FILE |
| --- | --- | --- | --- |
| Q3 annotated | --references | 236:3 | src/lib/specs/execution-service.ts |
| Q3 contextual | --references | 24:5 | src/lib/specs/workflow-cleanup-port.ts |
| Q3 JSX | --references | 7:3 | src/components/CollapsibleText.tsx |
| Q4 annotated | --type | 236:3 | src/lib/specs/execution-service.ts |

Query cwd is `.cc/temp/command-center-aa484f4-corpus`. TSPARSE_MAX_MEMORY_MB and TSPARSE_QUERY_TIMEOUT_MS remain unset, retaining 6144 MiB / 60000 ms. Each image has a short private runtime reservation and idle timeout 120 seconds. Query/admin/monitor children are awaited; full raw outcomes, receipts, start times, environment, argv and cwd are retained under each image's `requests/`, `identity/`, `host/` and cleanup files.

All baseline repeats and direct/service comparisons match raw stdout/stderr, exit and signal. Q3 remains partial exit 1; Q4 exits 0. Baseline PID/executable/hash/start/build/generation 1/configuration/limits checks pass throughout, including absence checks around direct runs and after cleanup. The instrumented image never reached service initialization. The controller stopped on malformed observation before its post-query identity check; the direct-child receipt proves exit, and final process auditing verifies no task process remains. A second service was never started, so a stable instrumented service identity is not claimed.

Baseline service: PID **34586**, build `18e2790739c58668-12403`, started-unix `1793131391`, runtime `/tmp/cn1f-ffgdi32a`. Exact-endpoint shutdown, PID exit, post-stop absence and runtime removal completed before the instrumented build. Instrumented runtime reservation was `/tmp/cn1f-owcuqj05`; no service was attempted, all children exited, and the reserved runtime was absent at cleanup. No fallback signal or unrelated process termination was used.

[verify-local-corpus.mjs](../.cc/temp/c-n1f/verify-local-corpus.mjs) is an inspected scratch adaptation that writes only C-N1f paths. Before, between images and after the stopped attempt, it retains the immutable C-N0 original comparison and verifies original/local/remapped identities. Original snapshot path comes from `fixtures/types/command-center/aa484f4-2026-10-12/snapshot-provenance.json`. Both content digests are `0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`: each tree has 8,071 directories, 73,482 files and 103 symlinks. All 7,968 captured union inputs match (7,879 original-prefix remaps and 89 external libraries), with Git identity, independent inodes, native-capture hashes, manifests/locks and generated/absent-input checks intact. See `corpus-verification-{before,between,after}.json` and their separate raw verifier streams. Neither corpus nor native captures were written; acceptance runners were not invoked.

## Every collected duration

Foreground controller wall durations include process launch/reaping and receipt/timer overhead. Baseline precedes instrumented; host/order/thermal conditions are uncontrolled. Instrumented time includes the collector, retained tables and unfinished JSON serialization. There are no exclusive owner times and no inferred optimization benefit. Every collected product-query duration is below; administrative/host child elapsed values remain in their complete raw receipts. Em dashes mean **not run after the mandatory stop**. [durations.json](../.cc/temp/c-n1f/durations.json) preserves UTC endpoints and per-request before/after host load; raw ps/vm_stat/swap observations are retained, not relabelled settled footprint.

| Request | Baseline ms | Instrumented ms | Outcome |
| --- | ---: | ---: | --- |
| direct-1-member-annotated-member | 13213.902 | 60254.537 | stdout differs: instrumented deadline |
| direct-2-member-contextual-member | 12677.282 | — | baseline only; instrumented skipped |
| direct-3-member-jsx-member | 11236.227 | — | baseline only; instrumented skipped |
| direct-4-type-annotated-member | 9749.987 | — | baseline only; instrumented skipped |
| init-member-annotated-member | 13380.099 | — | baseline only; instrumented skipped |
| warm-1-1-member-annotated-member | 4422.445 | — | baseline only; instrumented skipped |
| warm-1-2-member-contextual-member | 4899.205 | — | baseline only; instrumented skipped |
| warm-1-3-member-jsx-member | 2456.105 | — | baseline only; instrumented skipped |
| warm-1-4-type-annotated-member | 188.690 | — | baseline only; instrumented skipped |
| warm-2-1-member-annotated-member | 4347.989 | — | baseline only; instrumented skipped |
| warm-2-2-member-contextual-member | 4882.396 | — | baseline only; instrumented skipped |
| warm-2-3-member-jsx-member | 2427.644 | — | baseline only; instrumented skipped |
| warm-2-4-type-annotated-member | 193.910 | — | baseline only; instrumented skipped |

The instrumented error message suggests increasing the timeout as a generic remedy. This run did **not** follow that suggestion: selected C-N1f requires unchanged ordinary limits and a stop. The historical ~0.67-second JSX baseline and C-N1e's ~2.34-second JSX baseline remain context, not a timing claim closed by this failed census.

## Restoration, concrete invariant checks and disposition

[restore.py](../.cc/temp/c-n1f/restore.py) verifies every temporary file against its archived instrumented hash, then copies back only its saved pre-increment bytes. [restoration.json](../.cc/temp/c-n1f/restoration.json) verifies all 986 ordinary build inputs. No reset, checkout, clean, corpus write, original evidence edit or build.rs timestamp change was used. [restored-audit.json](../.cc/temp/c-n1f/restored-audit.json) checks 6,800 pre-existing nonignored worktree files, **21,699** protected evidence files, unchanged HEAD and the entire pre-existing tracked binary diff, wrapper stability during this increment and task-process absence. It found zero changes before report/plan writing. C-N1e baseline/prototype/restored images, patches, all C-N0–C-N1e evidence and old native-corpus reports remain unchanged.

The [final audit](../.cc/temp/c-n1f/final-audit.json) permits only this report and the current C-N1f plan status. [invariant-checks.json](../.cc/temp/c-n1f/invariant-checks.json) records the concrete checks, and [evidence-seal.json](../.cc/temp/c-n1f/evidence-seal.json) indexes the new scratch evidence. Concrete controls are source-manifest equality and a search for surviving census hooks (`preservation`); archived patch review for unchanged native queries/branches and complete raw failed-attempt retention (`observation-only`); exact equality implementation, namespace-tagged key serialization and refusing partial counts (`exact-identity`); and unchanged explicit FAILED/blocked/stopped declarations in report/plan (`gates`). Because the attempt stopped, `observation-only` does not imply that the instrumented public deadline outcome was preserved: that control failed and is exposed above. No CLI/distribution surface was changed or regenerated.

| Final registered check | Run | Result | UTC interval |
| --- | --- | --- | --- |
| format | `vrun-a71f1f4d-19af-43da-90b7-c3b82dcf9d4f` | passed | 2026-10-27T20:18:05.412649+00:00 → 2026-10-27T20:18:15.470650+00:00 |
| lint | `vrun-1a032f1e-db02-4a44-9c35-a44a645fe576` | passed | 2026-10-27T20:18:15.707176+00:00 → 2026-10-27T20:20:17.565173+00:00 |

Raw timestamped validation tails and before/after source inventories are under `validation/`; they validate restored product sources, not incomplete demand counts. The owner reports that the work **passed round-one Opus 5.5 xhigh review**, with three optional advisories. The documentation-only follow-up below addresses all three; no fresh review of these revisions is claimed.

**Disposition: no supported product optimization or additional owner experiment is selected.** The historical graphs justify looking at relation/variance owners, but this attempt cannot distinguish first-use work from repeated exact comparisons. Required diagnostic rechecks, recursive Maybe work and first-use marker work are source-supported possibilities, not measured shares. Neither hot historical frames nor partially serialized distinct IDs prove a missing cache. A different observer-delivery design would be a separate owner-authorized diagnostic, not an automatic retry or a new mandatory backlog item.

C-N1 remains **FAILED**. Q5/settled footprint remain **blocked**, Part V **stopped**. No permanent optimization, cross-request cache, delivered change to native/public semantics, compiler experiment, blocked N8c work, acceptance rerun, commit, merge or release is included. The selected C-N1f stop rule governs the unresolved demand question.


## Round-one optional advice dispositions

The review passed; diagnostic status remains **stopped/inconclusive**. Each disposition below changes the report using archived evidence only. Original raw traces, source/build images, scripts, patches and the original evidence seal remain untouched. Pre-revision document copies, the exact documentation patch and before/after preservation receipts are under [review-advice-01](../.cc/temp/c-n1f/review-advice-01/). The original closure manifest and seal describe the pre-review document revision; the follow-up receipts bind the revised documents. No new product query, source instrumentation, build, compiler experiment or acceptance check was run. Semantic test-first is inapplicable to this prose-only clarification; existing registered restored-build/format/lint results retain their source binding because all 986 build-input hashes are unchanged.

| Advisory id | Disposition | Change |
| --- | --- | --- |
| `run-6b5868e6-eec5-4222-8f31-903adb602f47.relation-census:round:1:reviewer-1:1` | addressed | Identified the process-watchdog boundary, successful semantic-work return, alphabetical serialization, exact rows offset and 31,312,650 written row-payload bytes; added post-build timing/load context and acknowledged that serialization remained before request delivery. Exclusive causal timing remains unmeasured; no retry is authorized or performed. |
| `run-6b5868e6-eec5-4222-8f31-903adb602f47.relation-census:round:1:reviewer-1:2` | addressed | Corrected “reads the owner's report predicate” to an explicit copied decision, documented equivalence to the archived native branch and its duplication/drift risk, and stated that any separately authorized future observer should record the owner's actual branch. The archived observer remains unchanged. |
| `run-6b5868e6-eec5-4222-8f31-903adb602f47.relation-census:round:1:reviewer-1:3` | addressed | Explained that `complete:true` is a hard-coded pre-serialization constant at offset 36, not evidence of successful trace completion. The malformed trace remains unusable for counts. |

The selected C-N1f stop rule and charter's observation-only, exact-identity, preservation and gates invariants continue to govern. First-use/repeated demand remains unresolved, no optimization or further experiment is selected, C-N1 remains FAILED, Q5/footprint blocked and Part V stopped.
