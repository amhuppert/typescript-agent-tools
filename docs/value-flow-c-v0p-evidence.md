# C-V0p: accepted indexed effect admission measurement

**The one first-root request failed with SemanticDeadline, exit 1, after
60.707653537 seconds.** It was still active at 30.006094183 seconds before the
single authorized sample began. The executable is uninstrumented; the final
duration is sample-perturbed. C-V0 remains failed and V4 gated. No fix, second
request, baseline rerun, higher limits or further profiling followed.

## Binding and capture

All **1,016 current production/build inputs** match accepted C-V0o candidate-1
tree `b7dfc5db31365278c7426451b03cd5825f5e059a`, including the current source,
Cargo/configuration, benchmarks and validation wrappers. No source changed.
[Input manifest](../.cc/temp/c-v0p/original-inputs.json) and
[binding](../.cc/temp/c-v0p/binding.json) connect those bytes to exactly one
registered `storage-benchmark-build`,
`vrun-d0125b2f-a45a-4f76-9833-79a151022a71` (passed), its receipt, build
fingerprints, toolchain and copied executable. Release SHA-256:
`317ced09743fd5b84cee424eaee00a3cc190f438479a9c80c2f47ce41fd6491e`.
No production TDD loop applies to measurement/preservation; no correctness suite
was rerun. C-V0o's accepted 818 comparisons, 34 value-flow roots/library and five
oracle/runtime checks remain historical, including its initial aggregate CLI
timeout and isolated unchanged pass. Its owner acceptance notes postdate review.

The registered single-file capture harness reused C-V0m's capture and C-V0n's
sampler lifecycle, removing diagnostic marker polling. It ran unchanged
`observe-target` once from `fixtures/value-flow/command-center-c-v0/requests.json`,
SHA-256 `5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`,
with cwd `.cc/temp/command-center-aa484f4-corpus`. Fixed configuration and root
hashes were asserted. Unique serial verifier labels
`c-v0p-once-20261102-before` and `c-v0p-once-20261102-after` passed with zero
failures; corpus digest remained
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
Build, harness, verifiers and query were serialized.

The actual `execve` environment explicitly asserted and recorded
`TSPARSE_QUERY_TIMEOUT_MS=60000` and `TSPARSE_MAX_MEMORY_MB=6144`; no secret
environment dump was made. Query/wait4 PID was **99404/99404**. The 90-second
outer process-group kill/reap guard did not fire. Raw stdout contains the error
JSON (`outcome: error`, `kind: SemanticDeadline`); stderr is empty. Capture
lifecycle/binding success is separate from the **failed query**.

## Timing, memory and short sample

[Raw capture](../.cc/temp/c-v0p/observe-target.json) records monotonic fork-to-wait4
wall time **60.707653537 s**, user CPU **60.151596 s**, system CPU **9.270413 s**,
and PID-matched lifetime peak RSS **5,199,114,240 bytes**. No same-process loaded
baseline exists: this peak is not a request delta, and no unrelated observation
is subtracted. No ≤2-GiB or settled-footprint claim follows.

The only sample targeted PID 99404 with `/usr/bin/sample 99404 1 10 -file …`:
requested window **1 second**, interval **10 ms**. Parent monotonic launch/reap
were **136538665441281 / 136540276296598 ns**, or
**30.006094183–31.616949500 s after fork**. Sampler PID 99411 exited 0 and was
reaped within **1.610855317 s**, below N's 10-second lifecycle guard and 2-MiB
per-file output bounds. No guard fired, retry occurred or child remains.
[Sample record](../.cc/temp/c-v0p/sample.json),
[raw stacks](../.cc/temp/c-v0p/sample.raw.txt) and command output retain the exact
command, PID, interval and results. The report dates analysis at
`2026-11-02 00:32:01.995 -0500`; exact first/last stack timestamps and suspension
durations are unavailable. Sampler process lifetime is not query slowdown.

One concrete owner observation: **Graph::transfer** appears in **19 collapsed
top-of-stack observations** among the semantic worker's 88 sampled stacks.
Stacks include `Solver::register_call` → `Solver::dispatch` → `Graph::transfer`.
The source at `graph.rs:1652–1694` owns duplicate-edge admission, adjacency
updates and initial source-value transfer; `solve.rs:1163–1183` calls it for
return and callable flow during dispatch. This is a short interval observation,
not a whole-request CPU fraction, exact sub-operation attribution or measured
phase duration. It does not establish a remedy. Prior N diagnostic phase times
remain historical: different revisions/instrumentation do not support a
comparable speedup claim. Sampling began only after the already-observed
30.006094183-second lower bound; subsequent timing is perturbed.

## Preservation and disposition

Artifacts are under `.cc/temp/c-v0p/`. The saved-file manifest retains existing
production, tests, fixtures and histories; only plan/inventory status documents
are intentionally updated. The temporary capture and preservation wrappers are
archived and removed from `tools/` after their registered checks. Final
preservation, artifact-index and format receipts are recorded below.

No all-six-root measured-plus-projected ≤30-second direct / ≤2-GiB request-delta
obligation passes here. The remaining five roots, projection and same-process
memory proof remain open; this failure stops measurement. V4 stays gated,
remaining V5 and final footprint/C-N1/F obligations are unchanged. No scheduler,
cache, boundary change, new switch, optimization, commit, merge or release.
Sole Astra xhigh review follows the finished candidate.

Final registered preservation passed `vrun-cfb5dc41-3aa0-47c0-8ea5-9c47a9929ebc`: **7,929 saved files** unchanged, including all **1,016 production/build inputs**; only the two status documents changed. Capture harness passed `vrun-1d512715-96b3-4bbe-b5c5-934bac9aae12`, while the query failed. `final-restoration.json` confirms both temporary wrappers removed and both query/sampler PIDs absent.

Sole registered format passed `vrun-e6966bc6-cb2f-4c02-a7c0-51c87f178d08`. The [artifact index](../.cc/temp/c-v0p/artifact-hashes.json) binds **36 artifacts**, SHA-256 `0b9d8461b59d11f3837ed9fd4ecda872e41920e393379bae878a211dc2fcd1f9`; it includes receipts, raw outputs, executable, inputs/toolchain, capture and preservation machinery, and final status-document hashes. This evidence file is excluded from the index to avoid self-reference.

Sole Astra xhigh review approved with no findings. The read-only review independently
verified all 36 indexed artifacts, 1,016 accepted production/build inputs, 7,929
preserved files, both status-document hashes, the executable and 46 build
fingerprints, and the capture/sampler lifecycle. No execution was repeated.
Reviewed evidence SHA-256 was
`2405ebbaa6c379781a040d59fad79a747dd8f450887d76676d9e2e042bcd3562`;
this review-disposition note postdates that reviewed document and the sole format.


## Owner acceptance and next step (2026-11-02)

Run `run-fb5e44e3-f1e4-4c86-b35d-5ab38c005106` accepted candidate 1,
tree `bf14fe5a2a7ee800660a2ff1f91abdba7a3b8cba`, after full sole Astra
xhigh review and format passed. The owner verified the three delivered
documents against that tree and all 36 indexed artifact hashes. This note
postdates review. The failed measurement is accepted as evidence, not as
C-V0 success.

Select C-V0q: use the existing bound release and recorded stack offsets for
offline attribution inside Graph::transfer, then make at most one justified
local correction in that owner. The sample alone does not distinguish edge
admission, adjacency growth and initial value replay. Do not replace data
structures speculatively or broaden into the solver. Preserve ordering,
filters, unknown-terminal escape edges and late replay. If offline evidence
does not support a correction, report the exact gap; no new corpus run or
profiling campaign is authorized inside this step.
