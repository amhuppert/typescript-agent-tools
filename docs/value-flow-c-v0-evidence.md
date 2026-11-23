# C-V0b: blocked at frozen request admission

**Disposition: blocked/unestablished, not passed and not a measured timing-gate
failure.** On 2026-11-01 every frozen request exited 2 with
`usage.flag_scope`: `--limit` is not accepted for `--value-flow`. No project
loaded and no runtime root was returned. Millisecond refusals are not favorable
query timings. Phase V cannot advance to V4: reconcile the frozen argv with the
accepted CLI contract through the owner/review process before another attempt.
No root or argv was substituted and no product change was made.

The unchanged gate requires measured plus projected ≤30 seconds per direct
request and ≤2 GiB request RSS growth above its loaded baseline. A future
measured failure returns Phase V to design before V4; this attempt instead
establishes an admission prerequisite. C-N1/F, BackendModelInfo, V7/C-V1 and
final 2,471,798,784-byte settled-footprint obligations remain open. Submitted
for the sole engine Astra xhigh review; no review success is claimed.

## Inputs, build and capture

Artifacts are under `.cc/temp/c-v0/20261101-v0b-01/` (abbreviated `A/` below).
The six-row manifest remains byte-identical to accepted preparation tree
`f35c3c2df1a01779271d5cdb4483d7032e9e399d`; SHA-256:
`66a0b8220bd4c52ee95d837970a5b40846d9f635c06f52d1795380306dd87e5b`.
`A/input-checks.json` verifies the config, all source hashes and source-line
anchors. `A/baseline-comparison.json` reports **no source/build-input mismatch**
against that accepted tree, which carries accepted V3af production.
`A/source-hashes.json` includes all current `src/` files, Cargo.toml/Cargo.lock,
registered build configuration and validation scripts; its SHA-256 is
`4e6c8ed21f1fc78e1cc21f390af2f2533191151a4f68bf07a5155971d81fa43d`.

The serialized build command was:

```sh
cctl validate run benchmark-build --scope full --queue-if-busy --json
```

It passed as `vrun-51c32d17-3056-4673-a814-d127f4a3ff80`, exit 0,
787811 ms execution. `A/build-receipt.json` SHA-256:
`10a041bc8703d29525aeaf73cd0f9c13ea7385d85c9915395aa55ef9e30154b3`.
The registered wrapper executes
`cargo build --offline --release --jobs 2 --bins --examples --benches`:
release default opt-level 3, thin LTO, one codegen unit, default features.
`A/bind-build.py` verified unchanged source hashes across the build and copied
`target/release/tsparse` to `A/tsparse`; both executable hashes are
`c1c6ee0e9ca23e6d452bbf1709310d7ed753e960fb84b039d7da1e8322f4ea74`.
`A/binary-binding.json` retains that binding. No stale binary was used.

Execution was `python3 A/capture.py ID`, sequentially in manifest order,
starting `observe-target`. `A/paths.json` resolves absolute paths; each child
executes the copied binary with exactly its manifest `argv`, cwd
`.cc/temp/command-center-aa484f4-corpus/`. `A/capture.py` SHA-256:
`9d2ef39eba9593d5ef295fd04ddd21bdf83d696fafb8adc5215e4e8b894d19a9`.
It verifies corpus hashes before each spawn, records monotonic nanoseconds,
redirects raw stdout/stderr, and reaps that exact child with `wait4`. Its
90-second outer deadline kills the process group and reaps the child; no
attempt reached it. No process was detached and no request was retried.

Host: macOS 15.7.7, Darwin 24.6.0, x86_64; rustc 1.99.1
(58cf8f9c3, LLVM 23.1.4), cargo version in `A/environment.txt`.
`RUST_MIN_STACK=8388608` was inherited; no Cargo/Rust flag override was set.
No `TSPARSE_*` override was present. Existing defaults remain 60000 ms
query watchdog, 6144 MiB process memory, 25 ms watchdog polling, native
recursion depth 1024. The macOS product watchdog measures physical footprint;
it is distinct from captured RSS. Admission failed before the watchdog/query
work began. Per-request JSON records inherited OS rlimits.

`A/ID.load.txt` retains host load and process snapshots. Before the first
request load averages were 4.29/4.25/3.48; Command Center/Next, browser and
macOS desktop processes were present. The build had finished. An intermediate
preservation verifier overlapped the remaining immediate usage refusals;
those are not performance measurements. The final preservation verifier runs
after all captures, without overlap.

## Observations and missing metrics

| Frozen root / mode | Exit | Process wall seconds | Same-child peak RSS bytes |
| --- | ---: | ---: | ---: |
| observe-target, parameter `target` at workflow-cleanup-port.ts:24:15, sources | 2 | 0.011215015 | 1228800 |
| gateway-returns, function at route-handlers.ts:38:17, sinks/returns | 2 | 0.015870024 | 1228800 |
| predicate-mode, parameter at notepads/service.ts:389:24, sources | 2 | 0.011080767 | 1228800 |
| factory-deps, parameter at route-handlers.ts:38:44, sources | 2 | 0.012723378 | 1228800 |
| class-returns, class at git/client.ts:41:7, sinks/returns | 2 | 0.012991203 | 1228800 |
| module-const, const at git/client.ts:58:14, sinks | 2 | 0.011329727 | 1228800 |

These are **intended anchors, not successfully selected roots**. Each
`A/ID.json` records argv, PID equal to wait4 PID, wait status 512, exit 2,
`timedOut:false`, Darwin `ru_maxrss` units (bytes), CPU time and output hashes.
Each `A/ID.stdout` contains the same error document, SHA-256
`2942473c3418c9500e2dc5e36369c8de675cb9af03a01d9480e5b68261b7c552`;
each stderr is empty. Registry inspection confirms
`OperationId::ValueFlow` has `limits: &[]`; all six frozen argv contain
`--limit all`. This is the precise prerequisite, not a project-load failure,
semantic partial answer, resource exhaustion, 90-second noncompletion or
completed request exceeding 30 seconds.

For **all six**, selection kind/location, complete/partial status, load and
facts/solve/search/remainder times, graph/template/entry counts, originating
attribution, loaded RSS, request-growth bound and physical footprint remain
unmeasured. No V4/V5 census or projection is established: `N_c`, `E_c`, `S_c`,
`E`, `P`, query `T` and request `M` are unavailable. Refusal wall time/RSS
cannot supply them. Detailed instrumentation would not cure request admission,
so no throwaway source patch was applied. No projection was fabricated.

## Preservation and validation boundary

The existing verifier was run with unique labels:

```sh
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0b-20261101-01-before
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0b-20261101-01-after
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0b-20261101-01-final
```

All three verifier runs passed with zero failures, 73,482 files, 103 symlinks
and 7,968 captured inputs (7,879 under prefix, 89 outside). The unchanged
content digest is
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
The final artifact index SHA-256 is
`c944363656ceb36e18796e5dd17b53aa454b5aafe594a3ac9bdd84c6e0e4a65e`.

Logs and copied receipts, plus all attempt artifact hashes, are retained in
`A/`; `A/artifact-hashes.json` indexes them. Before/after checks retain the
frozen corpus rather than regenerating it. `A/preservation-before-docs.json`
checks 7,074 original tracked/untracked file byte hashes before documentation edits;
`A/preservation-final.json` identifies only the two intended existing-document
updates. All production, tests, frozen manifest and accumulated unrelated work
remain unchanged. No restoration was needed because no source was edited.

TDD was skipped for measurement scripts and documentation: no semantic behavior
change is in scope. No unrelated full suite, persistent telemetry, optimization,
commit, merge or release was performed. Build success and corpus preservation
are the successful observations; request admission is the blocked prerequisite.

## Owner acceptance and argv correction (2026-11-01)

C-V0b run `run-86d42021-d188-4009-9fc8-09e9c3f391f2` candidate 1 at
tree `1ebbaf76636ba4a11b7d04840a2ecf09e36daa12` passed format and full
Astra xhigh review of its blocked disposition. This does not pass C-V0.
The owner verified the three report/plan files against that accepted tree.

The owner corrected the request manifest by removing only the trailing
`--limit all` pair from each argv, as required by the existing ValueFlow registry
contract (`limits: &[]`). Roots, anchors, source/config hashes, directions,
returns modes and thresholds are unchanged. The original manifest is preserved
at the accepted tree and all six rejected attempts remain in the immutable
C-V0b evidence directory. The copied release binary and all recorded source/build
inputs still match; the next attempt may reuse them after rechecking that binding.
This is command admission repair, not a product change or favorable-result retry.
