# C-V0o: indexed effect admission

Graph now indexes effect membership by existing dense node ID while retaining
its ordered effect vector. This is a representation correction, with no measured
speedup or passing gate claim. C-V0 remains failed and V4 gated. Sole Astra xhigh
engine review and engine format/lint finish this submission; owner measurement
of accepted final bytes remains a later step.

## Mechanism and ownership

The pre-change search found three vector writes: `boundary` appended new global
boundaries, `promote_effect` extended activation candidates and then used linear
`effects.contains` before appending a promoted unknown. All writes now pass
through private `Graph::admit_effect`. It lazily grows a `Vec<u64>` bitset, tests
and sets the ID's bit, and appends only on first admission. No caller updates the
index, and node creation needs no extra field or synchronization.

`promote_effect` still detects activation from an empty ordered vector and admits
`global_candidates` in their existing order before the requested ID. `boundary`
still canonicalizes locations, records scoped boundaries/candidates, and admits
new boundaries only when global mode is already active. Existing-boundary
promotion and `effect` use the same owner. `register_boundary` still records
external boundary identity only; it does not independently enable global mode.
Facts' external read sites, Solver's external call admission and envelope replay,
Graph's selection projection, and Search/Solver relations are unchanged. The
vector remains the source of order and empty-envelope state, including the first
effect consumed by conversion activation. Duplicate promotion cannot reorder it.

The bitset uses one bit per dense ID through the highest admitted effect,
rounded to a 64-bit word, with normal vector capacity growth. It avoids a hash
index's per-entry overhead and a byte-per-ID vector's larger backing allocation.
Its inline header is 24 bytes on this platform; scoped-only graphs allocate no
backing buffer. Sparse effects at high IDs still pay for intervening words.
There is no new policy, public switch, cache, or expression metadata.

## Preservation and validation

This behavior-preserving representation change uses the requested test-first
exception. No semantic defect was invented or discovered. The baseline is the
existing debug binary bound to accepted C-V0m candidate 2, tree
`2a28c869ceed3b0db072d01266db6477afcb189d`, SHA-256
`22bd5f767040760f86922511152f99d42da0d374119d9204a9c7eb29b49602b4`.
Before edits, all 1,014 production/build inputs in the C-V0n accepted-production
manifest matched that tree; [baseline binding](../.cc/temp/c-v0o/baseline-binding.json)
records their hashes. Accepted C-V0n diagnostic tree
`be8f72578a0d0604d34819530bfc1981ce35450f` did not change production.

The existing C-V0m 802-case comparator passed, with 16 additional comparisons
for two admission histories. Each compares complete stdout, stderr, exit and
signal without normalization. Missing fixtures fail rather than skip.
The new scoped/global fixture pair differs only at a prototype write that causes
late fallback; both include earlier external reads/calls, multiple locations,
late receiver/key/callable values, callbacks and later calls. The Rust final-answer
check asserts canonical located unknown order and exact escape witnesses, then
compares complete library/direct/service answers twice per query. Existing
scoped-boundary regressions retain independent-literal, late fallback, external
read/call, callback and activation coverage. Graph unit checks additionally pin
first-admission order, empty activation, repeated promotion, post-activation
boundaries and membership across 64-bit word boundaries.

The test-only storage accounting extends the existing collector to record
post-solve storage and adds the existing auto-accessor collision fixture to its
four fixtures; it is not a new allocation campaign.

Final registered Rust checks passed with zero skips:

- 33 non-CLI value-flow roots: `vrun-a5fbed5d-490c-4cf4-b139-adf8b6db917b`.
- CLI root: `vrun-3c36da5b-9d3b-4b81-a137-2b1b2cc187df`.
- Library, including Graph invariants and extended storage accounting:
  `vrun-b5d34467-bb4b-4cb3-932d-6d2f81a34468`.

The initial 35-root aggregate attempt, `vrun-bc5687fd-8dca-4f21-bc72-aaa044c79dc2`,
failed one existing CLI service deadline assertion at its 20-second limit;
the other 34 executables passed. The isolated CLI rerun above passed unchanged
limits. The final non-CLI roots and library were separately rerun after the
accounting extension. This is not a claim that the aggregate attempt passed or
proof of why it timed out. The focused scoped-boundary root also passed before
those checks (`vrun-25a6daf4-1a6d-4f90-a4d8-b91bc422025b`).

All **818 exact comparisons** and the **five scoped-boundary oracle/runtime
checks** passed, zero skips: `vrun-c0b8400e-afc1-45a5-9492-d9e106d69c47`.
[Comparison records](../.cc/temp/c-v0o/differential-summary-1793596309814.json),
[raw answers](../.cc/temp/c-v0o/differential-1793596309814.jsonl), and the
[archived comparator](../.cc/temp/c-v0o/value-flow-effect-comparison.test.mjs)
retain the proof. Its temporary `tools/` entry was removed after validation.
Format precheck passed: `vrun-85309cef-fc4a-4f4d-98fa-d2d93d31c374`; the initial
format-only failure was corrected. Engine format/lint and sole review remain
pending at submission.

## Retained storage

[Accounting](../.cc/temp/c-v0o/storage.json) records actual retained lengths and
capacities, using the production on-use allocation mode (the existing eager
control is also retained). After solving:

| Existing fixture | Nodes | Effects | Index words | Index capacity bytes |
| --- | ---: | ---: | ---: | ---: |
| basics | 106 | 0 | 0 | 0 |
| tagged-templates | 243 | 0 | 0 | 0 |
| private-members | 228 | 0 | 0 | 0 |
| scoped-boundary-stop | 42 | 0 | 0 | 0 |
| auto-accessors-normalized-collisions | 236 | 16 | 4 | 32 |

The collision fixture already has 8 effects after Facts: 3 words (24 logical
bytes), with 32 bytes of capacity. The other four have no effects at that phase.
Graph inline size rises from 2,056 to 2,080 bytes. Facts rises from 2,568 to 2,592
bytes because it embeds Graph: these are the same 24 bytes, not two costs.
The four original fixtures retain the preceding Facts node counts and dense
vector capacities. Capacity bytes exclude allocator overhead, nested allocations,
temporary peaks and total process RSS; no request-delta or footprint gate is
established.

## Checked bytes

[Final binding](../.cc/temp/c-v0o/final-binding.json) ties the comparator to the
preserved final debug binary, SHA-256
`f22aa491433cc0be88509e080dabee54bc7fb1ed8bacbdd788f30a2d292de31a`.
All 6,355 validation input hashes stayed unchanged through the final checks;
the removed temporary comparator is archived byte-for-byte. Of the 1,014
baseline production/build files, only Graph has production-code changes;
the `facts.rs` change is confined to test-only accounting. No release build ran.

The [checked-byte manifest](../.cc/temp/c-v0o/checked-bytes.json) binds source/configuration, tests, fixtures,
current plan/inventory, relevant temporary comparison fixtures, binaries and
validation artifacts. This evidence file is excluded to avoid self-reference.

6460 files; manifest SHA-256:
`67f82d4e93d21f8e9caac521cb4f42cc7ec6b06b1a45ac5855d15f3c5b006e27`.

## Limits

C-V0n observed Facts at 33.52 s and initialization at 1.75 s before censored
propagation. Its single sample contained `Graph::promote_effect` in 22/90 semantic
worker stacks during Facts. This does not establish a whole-request fraction or
propagation attribution. The linear membership scan is source-supported; this
correction's benefit remains unmeasured. No frozen request or timing step ran.

All six measured plus projected ≤30 s direct / ≤2 GiB request-delta requirements,
the 2,471,798,784-byte settled-footprint limit, C-N1/F and final obligations remain.
No scheduler, V4 work, further boundary narrowing, persistent semantic cache,
commit, merge or release. Public semantics and guidance stay unchanged, so no
distribution-surface update is needed.


## Owner acceptance (2026-11-02)

Run `run-a2e72f5a-ea5f-4acf-90a2-2cc495bf4cf3` accepted candidate 1,
tree `b7dfc5db31365278c7426451b03cd5825f5e059a`, with full sole Astra
xhigh review and engine format/lint passed. The owner verified all 6,460
checked hashes and accepted production/status documents. This note postdates
review. The indexed admission correction is accepted; performance remains
unmeasured. C-V0p will build these final production bytes and run the unchanged
first frozen request once under explicit normal limits. A single short sample
is allowed only if the request remains active beyond 30 seconds, to inform
a failed timing outcome; it cannot establish an unperturbed slow duration.
No production change or full gate campaign is selected.
