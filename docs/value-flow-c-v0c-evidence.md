# C-V0c: corrected request exceeds the staged envelope

**Disposition: failed staged C-V0; return Phase V to design before V4.**
The first corrected frozen request, `observe-target`, did not complete within
30 seconds. It terminated after **60.887690636 seconds** with
`SemanticMemoryLimit` / `semantic_memory_limit`, exit 1. This is resource
exhaustion, not semantic partial success, CLI admission refusal or a completed
slow query. No runtime root kind/location was returned. No completed selection,
project-load or phase metric is inferred from this termination. The remaining
five roots and detailed instrumentation were stopped under the owner's staged
execution rule. No passing claim or memory-growth claim is established.

The gate remains measured plus projected ≤30 seconds per direct query and
≤2 GiB request RSS growth above the same process's loaded project, for every
frozen root. The unsuccessful initial request already supplies no completion
within the time ceiling; added projected work cannot remedy that observation.
The RSS-growth gate and projection remain **unestablished**, not zero or passed.
Final C-N1/F, BackendModelInfo, V7/C-V1 and the 2,471,798,784-byte settled-footprint
gate stay open. This report is submitted to the configured sole engine Astra
xhigh reviewer; no review approval is claimed.

## Inputs and source-bound reuse

New artifacts: `.cc/temp/c-v0/20261101-v0c-01/` (`A/` below).
Historic [C-V0b evidence](value-flow-c-v0-evidence.md), accepted report tree
`1ebbaf76636ba4a11b7d04840a2ecf09e36daa12`, and all six old admission failures
remain intact. They are not performance observations. Production remains
accepted V3af; no production code was changed.

`A/prepare.py` compares the new manifest with that tree and asserts that the
only JSON change is removing the trailing `--limit all` pair from each of six
argv arrays. Root identities, modes, anchors and corpus/config hashes match.
The corrected manifest SHA-256 is
`5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`.
`A/requests.json` preserves its exact bytes; capture uses that copy.

`A/reuse-verification.json` records all **422 source/build input hashes**
rechecked without mismatch, the original binding and the original build path.
The reused executable is `.cc/temp/c-v0/20261101-v0b-01/tsparse`, SHA-256
`c1c6ee0e9ca23e6d452bbf1709310d7ed753e960fb84b039d7da1e8322f4ea74`.
The original `source-hashes.json` hash remains
`4e6c8ed21f1fc78e1cc21f390af2f2533191151a4f68bf07a5155971d81fa43d`;
original `build-receipt.json` hash remains
`10a041bc8703d29525aeaf73cd0f9c13ea7385d85c9915395aa55ef9e30154b3`.
That receipt binds registered `benchmark-build` run
`vrun-51c32d17-3056-4673-a814-d127f4a3ff80`:
`cargo build --offline --release --jobs 2 --bins --examples --benches`,
default features, opt-level 3, thin LTO, one codegen unit. No rebuild was needed.

## Raw request and termination

Execution: `python3 A/capture.py observe-target`. `A/paths.json` records absolute
paths; `A/observe-target.json` records the exact executable argv and cwd:

```text
cwd: .cc/temp/command-center-aa484f4-corpus (absolute path in raw JSON)
--value-flow --project tsconfig.native-corpus.json --at src/lib/specs/workflow-cleanup-port.ts:24:15 --sources --direct --json
```

Intended root: implementation `observe` arrow parameter `target`, sources.
Returned root kind/location: **unavailable**. Raw stdout is an error document;
raw stderr is empty. The exact diagnostic reports physical footprint
**6,443,720,704 bytes**, above `TSPARSE_MAX_MEMORY_MB`
6144 MiB (**6,442,450,944 bytes**). Its suggested retry with a larger limit
was not followed. The 90-second outer deadline did not fire.

| Measurement | Observation |
| --- | ---: |
| Child PID / wait4 PID | 47627 / 47627 |
| Wait status / exit code | 256 / 1 |
| Monotonic start ns | 106173285260064 |
| Monotonic end ns | 106234172950700 |
| Process wall seconds | 60.887690636 |
| Same-child lifetime peak RSS bytes | 4184530944 |
| User / system CPU seconds | 63.487875 / 16.25452 |

Darwin `wait4` returns `ru_maxrss` in bytes. RSS is distinct from the product's
macOS physical-footprint watchdog. With no loaded RSS baseline, neither the
4,184,530,944-byte lifetime peak nor the footprint diagnostic establishes a
2 GiB request-growth breach. This is not a completed-query time or a proved
post-load solve duration. Error path and position are null.

`A/capture.py` is the unchanged capture implementation, SHA-256
`9d2ef39eba9593d5ef295fd04ddd21bdf83d696fafb8adc5215e4e8b894d19a9`.
It rechecks config and all six source hashes before spawning, captures raw
streams, uses monotonic timing and PID-matched wait4, and kills/reaps the child
process group at the 90-second deadline. Nothing was detached or retried.
Stdout SHA-256:
`35d5087bfd6b32fb5260b44d50aa3d1033d32cb7574832f99d95f2ca83cbc491`.
Empty stderr SHA-256:
`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.

Host: macOS 15.7.7, Darwin 24.6.0, x86_64; original build toolchain rustc
1.99.1 / cargo 1.99.1. `A/environment.json` records current platform/overrides.
No `TSPARSE_*` override was inherited. Normal limits remain 60000 ms watchdog,
6144 MiB process physical footprint, 25 ms polling, native recursion depth
1024; `RUST_MIN_STACK=8388608`. Raw JSON retains inherited OS rlimits.
`A/observe-target.load.txt` records the full pre-spawn process snapshot and
load averages **3.53/3.83/3.54**. Competing work included wallpaper video,
signpost reporting, WindowServer, APFS, video decoding and Command Center.
This is a host-load observation, not an isolated-host benchmark. No verifier,
build or other measured root overlapped the request.

## Unmeasured categories and next boundary

`gateway-returns`, `predicate-mode`, `factory-deps`, `class-returns` and
`module-const` were not attempted in C-V0c. Their prior C-V0b refusals remain
historic admission failures. No favorable-only rerun or root substitution occurred.

For all six: completed runtime selection, semantic complete/partial status,
load time, facts/solve/search/remainder times, graph origins/slots/constraints,
template counts and unique solution entries, generated-edge/replay attribution,
loaded RSS, post-load RSS high-water growth and phase physical footprint are
unmeasured. No V4/V5 additional-site census or comparable-unit mapping was
performed. `N_c`, `E_c`, `S_c`, `E`, `P`, completed query `T` and request-growth
`M` are unavailable; the observed process wall is not substituted for a complete
projection. Missing metrics are not assigned zero. No permanent telemetry,
framework, product optimization, V4 work or altered default limit was introduced.

## Preservation

The corpus verifier ran with unique labels, strictly before and after the
single request:

```sh
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0c-20261101-01-before
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0c-20261101-01-after
```

Both receipts/logs are retained in `A/`. The before/after result and final
artifact hashes are recorded below. `A/preservation-before-docs.json` checks
7,075 pre-existing tracked/untracked file hashes with no changes, all 45 files
in the old C-V0b artifact directory unchanged, and zero source/build mismatches.
`A/preservation-final.json` checks again after documentation, permitting only
this task's updates to the current plan and inventory. No temporary source
instrumentation was applied, so no restoration was necessary: exact pre-existing
source bytes stayed unchanged. No restore from HEAD, commit, merge or release
occurred. TDD was skipped for throwaway capture/documentation with no semantic
change; no behavior test or compiler oracle run is claimed.

Both corpus checks passed with zero failures: 73,482 local files, 103 symlinks,
7,968 captured inputs (7,879 inside prefix, 89 outside). Content digest remains
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
Final preservation found only the two intended existing-document updates;
all 45 old artifacts and all 422 source/build inputs remain unchanged.
`A/artifact-hashes.json` indexes every new raw capture, script, copied manifest,
receipt and preservation record (excluding itself). This binds the new scripts
and manifest without modifying or appending to the old evidence index.

Registered format passed after the report/plan/inventory edits: `vrun-a3fe866f-33ea-4773-abdf-63c1474cfcc7`
(`A/format-final-receipt.json`). No behavior suite was required for this
measurement-only change.

Artifact index SHA-256: `5cb24f4cd1f9e08945c648e360b455031d86a2307164790b3bf72a15bc1aa14f`.

## Owner acceptance (2026-11-01)

Run `run-fdff11c4-1f17-40dd-993e-124e3c7def33` accepted candidate 1,
tree `055a9715d47642b38a5b18a63034d1ed0e62abaf`, with format and full
Astra xhigh review passed. The owner verified the report, plan and inventory
against that tree, the artifact-index hash and every indexed artifact.
Acceptance certifies the failed-gate evidence, not C-V0 success.

Next is a bounded post-implementation design checkpoint: localize the failed
request by phase before attributing it to whole-universe solving; compare a
targeted implementation correction with demand-driven expansion while preserving
coverage and failure semantics. No V4 implementation or gate relaxation follows
from this failure. Request-growth and completed phase metrics remain unestablished.
