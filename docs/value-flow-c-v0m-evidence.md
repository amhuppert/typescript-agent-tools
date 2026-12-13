# C-V0m: avoid unused syntax value slots

The blocking review finding exposed a late key-consumer ownership gap. The
correction routes every pending property operation through the value-slot owner;
refreshed semantic checks pass. Sole Astra xhigh re-review is pending. The one
frozen request **failed at the normal deadline** on the preceding candidate. Its capture is historical, not a measurement
of these revised bytes. No second release build or capture is authorized or run.
C-V0 remains failed and V4 stays gated.

## Mechanism

`Facts::file` now owns runtime syntax slots through its local `value!` operation,
keyed by `NodeId`. Existing emission rows, operands, metadata, calls, storage,
optional guards and public selection request slots there. Allocation is stable
first-use order, independent of whether an origin or edge has arrived. Distinct
nodes and generated values at the same site keep distinct graph identities.
Structural no-op rows no longer allocate merely because traversal reaches them.
Some semantic rows still reserve placeholders; this is not a claim that every
possible unused slot has been removed.

The complete eager walk, erasure, intrinsic processing, class/function passes,
operations, effects and semantic templates remain. No solver or boundary rule
changed. In particular, async declarations in the frozen root's own file still
install the shared global fallback. Auto-accessor transformation tests runtime
membership through the existing erasure result, rather than sparse slot presence.

The existing runtime vector reconstructs the retained expression map in traversal
order, including removal when an unallocated node wins a span collision. Public
selection explicitly consumes that last winning node, preserving an empty slot
instead of accidentally exposing another value or manufacturing a deferred
unknown. No second span map, retained container or production node field was added.
The existing file-local slot map is sparse and dies with the file.

## Blocking-review correction

The new `pending!` operation records all seven property-emission sites. Recording
an element operation consumes its key; recording a computed definition consumes
the computed name's expression. Both request `slot!` / `value!` immediately,
independent of incoming facts and the expression's emission row. The existing
late property-name owners still decide exact spelling, static/dynamic keys and
dispatch. Normal dynamic-key and unrepresentable-name fallback paths consume
these same owned operands. No `await`/`yield` classification was added, no operation was
skipped, and no retained field or map was added. Expression-map publication and
its traversal tie rules are unchanged.

A single explicit `tests/value_flow_classes.rs` regression failed in all 24 cases
before the fix: await/yield keys in object definitions, class methods, fields,
auto-accessors, element reads and stores, selecting the unrelated `result` in both
directions. It now asserts a partial final answer with located uncertainty.

## Validation

The allocation change used the behavior-preserving test-first exception: exact
baseline/final public answers are the semantic proof, not numeric node IDs.
A regression exposed during implementation did use red/green: allocating an
identifier only when it had a lexical target lost unresolved computed-key slots.
The existing identifier evaluation row now requests its value before that test.
A focused regression covers six class/object/element forms, name and position
selection, and both directions; it asserts located uncertainty rather than an
internal failure. Its named-root variants failed before the correction.

[Prior evidence](../.cc/temp/c-v0m/review-1/prior-evidence.md) preserves the original
730 comparisons and validation receipts. That coverage missed deferred key
consumers; the refreshed checks below supersede the earlier preservation claim.

## Refreshed review validation

- Explicit regression red: `vrun-5cf3a7a1-e883-4f6a-801c-b7854d3c6566`;
  same file green: `vrun-63056d4a-5c86-4b70-879b-75020a6f4791`.
- **802 exact baseline/final comparisons** and all five scoped-boundary oracle/
  runtime checks pass with zero skips: `vrun-ff145e3c-2de6-4cdc-9f70-470f842366f7`.
  The 72 new comparisons cover the deferred-key fixtures, both directions,
  unrelated name selection, key position selection and returns selection.
  Complete Site/Unknown records and witnesses are compared without normalization.
  The previous matrix remains included: all selector/returns forms, exact Unicode
  and private names, span collisions, same-site generated values, late lookup/
  dispatch, scoped/global fallback, and unrelated-file syntax, binding, unsupported,
  resource/depth and I/O failures. This is bounded coverage.
- All 34 value-flow integration roots and library pass with zero skips:
  `vrun-c6d73b33-6e8e-4995-9b6d-b9e6a2f34b38`. The refreshed storage control
  retained the same reductions shown below.
- Format passes: `vrun-ea36e78a-c13a-430d-a76e-bd0024282232`; full lint passes:
  `vrun-a108dc57-daff-4ce4-bad4-206da2260206`.
- [Counts and raw output](../.cc/temp/c-v0m/review-1/comparison-counts.json),
  [archived comparator](../.cc/temp/c-v0m/review-1/value-flow-slot-comparison.test.mjs),
  [two changed source/test bindings](../.cc/temp/c-v0m/review-1/review-change-binding.json)
  and [historical preservation check](../.cc/temp/c-v0m/review-1/preservation.json).

## Storage observations

The refreshed accounting matches the prior four-fixture results exactly.
A test-only eager-allocation control runs the same collector over four small
fixtures. It reinstates the old all-runtime-node preallocation, not a different
semantic classifier. These are actual retained lengths/capacities after facts
collection, not estimates from syntax counts or a benchmark of the old executable.
The control and accounting are absent from the CLI/release build.

| Input | Total graph nodes: eager → on use | Expression-map entries | Four dense vector capacity bytes |
| --- | ---: | ---: | ---: |
| basics | 218 → 102 | 165 → 50 | 40,960 → 20,480 |
| tagged-templates | 394 → 227 | 265 → 98 | 81,920 → 40,960 |
| private-members | 337 → 193 | 242 → 98 | 81,920 → 40,960 |
| scoped-boundary-stop | 77 → 35 | 54 → 14 | 20,480 → 10,240 |

[Refreshed full accounting](../.cc/temp/c-v0m/storage/1793593739953293000.json) records all 58 Graph collection lengths; the
54 other collection lengths are equal, retaining calls, effects, operations and
future dispatch work. It also records expression-map capacities/entry size and
unchanged inline Graph/Facts sizes (the latter includes the test-only control).
The four vectors are nodes, incoming/outgoing lists and value sets. Their backing
capacity bytes exclude nested allocations and allocator overhead. There is no new
retained map to offset the reduction; the runtime vector and erasure map retain
their existing types/lifetimes. This is fact-storage evidence, not total process
memory, peak temporary allocation, solved-graph memory or a performance claim.

## Byte bindings and one frozen request

Before edits, the existing executable was copied and 1,173 source/config/test/tool
hashes saved, plus the copied binary hash. All 1,173 subsequently matched accepted
C-V0l candidate 2 tree `0b9d90514c73f4e8edb362aac217c2029caf0d69`.
The 94-file manifest initially differed only at the owner's later plan update.

- [Baseline source binding](../.cc/temp/c-v0m/baseline-source-hashes.json):
  `7ac593d58a53b18202ff964372a5ecedf9df1088726a3e2fe11dc19212117543`.
- Copied baseline executable: `a237c6d91866532d8e459764e3fd1391b13f789f524634115db2a54cb26cb33e`.
- [Accepted-tree verification](../.cc/temp/c-v0m/accepted-tree-verification.json)
  and [563 preserved historical file bindings](../.cc/temp/c-v0m/history-bindings.json).
- [Eligibility](../.cc/temp/c-v0m/request/eligibility.json) precedes the sole
  registered `storage-benchmark-build`, receipt `vrun-770c0c30-bc86-4e5a-bb7b-fff8763cc738`.
- [Release binding](../.cc/temp/c-v0m/request/binding.json) binds all 1,014
  production/build inputs, receipt, toolchain/fingerprint evidence and copied
  executable `441f7837c27634596cc29f805aac13452679dcfb92abb1d4540ddd6172bc3745`.

The unchanged `observe-target` request manifest SHA-256 is
`5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`;
cwd was `.cc/temp/command-center-aa484f4-corpus`. The adapted existing bounded
runner uses `execve` with the explicitly constructed child environment:
`TSPARSE_QUERY_TIMEOUT_MS=60000`, `TSPARSE_MAX_MEMORY_MB=6144`. Both values appear
in the captured allowlist and are asserted against the launcher; they are normal
defaults. The 90-second outer kill/reap guard was preserved and did not fire.
No sampler, allocation instrumentation, other frozen root or second capture ran.

| Observation | Actual result |
| --- | --- |
| Query result | `SemanticDeadline`, `outcome: error`, exit 1 |
| Child monotonic wall time | 60.462442584 s |
| Child user / system CPU | 63.00153 / 7.815021 s |
| Lifetime peak RSS | 5,370,519,552 bytes |
| Fork PID / wait4 PID | 61907 / 61907 |
| Corpus before/after | Same digest `0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a` |

[Raw result](../.cc/temp/c-v0m/request/observe-target.json),
[stdout](../.cc/temp/c-v0m/request/observe-target.stdout),
[child limits](../.cc/temp/c-v0m/request/child-environment.json), and
[verification](../.cc/temp/c-v0m/request/verified.json) retain the failure.
Capture harness receipt `vrun-f3c7c90a-3587-485b-be2a-11375c1a602d` passed **capture,
reaping and preservation checks**, not the query. Both corpus verifiers passed;
production/build inputs and copied binary remained bound and unchanged during
that capture. The review fix changes production bytes; those historical build
inputs are not presented as a build of the revised candidate.

The request did not produce a relationship result or meet the 30-second target.
Lifetime RSS is not request delta; no same-process loaded baseline was measured,
so no ≤2 GiB claim is made. One root cannot pass C-V0. All six measured plus
projected ≤30 s direct / ≤2 GiB request-delta obligations remain, along with the
2,471,798,784-byte settled-footprint limit, C-N1/F and all final gates. V4 remains
gated and remaining V5 stays after V4. No scheduler, boundary expansion, cache,
public switch, guidance-contract change, commit, merge or distribution release.

[Pre-review checked bytes](../.cc/temp/c-v0m/checked-bytes.json) bind the earlier correction,
validation inputs and delivery artifacts; this evidence file is excluded from
that manifest to avoid a self-reference. The blocking finding supersedes its semantic-preservation claim; re-review is pending.

Checked-byte manifest SHA-256: `a8b7513e2ea009ab833345a2a39e475920e009ea8be1b9f966215a911af14927`.

[Revised checked bytes](../.cc/temp/c-v0m/review-1/checked-bytes.json) bind the final
correction, current plan/inventory, validation and preserved historical inputs
(1445 files; evidence excluded to avoid self-reference). SHA-256:
`d7ede00afbdc5ad21f1ce9565154b587084af85a7faf8567ad72c8948031b420`. No new release build or frozen request ran.


## Owner acceptance (2026-11-01)

Run `run-9b9327cf-7382-4455-87f9-287b6a94115d` accepted candidate 2,
tree `2a28c869ceed3b0db072d01266db6477afcb189d`, after full sole Astra
xhigh review round 2 and engine format/lint passed. The owner verified all
1,445 revised manifest hashes and delivered source/test/status documents
against the accepted tree. This note postdates review. The late key-consumer
correction is accepted; 802 exact comparisons, 35 Rust roots and five bounded
oracle/runtime checks substantiate the reported scope.

The only frozen capture remains historical, from candidate 1. It hit
SemanticDeadline; it does not measure candidate 2. No C-V0 success follows.
The next selected step C-V0n is one bounded diagnostic of the accepted final
code, with phase markers and one short stack sample to identify the remaining
owner cost. It is not another optimization, a repeated success attempt, or a
full gate campaign. Preserve all original captures and normal limits.
