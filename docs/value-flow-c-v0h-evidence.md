# C-V0h: bounded residual allocation diagnostic

**Completed the one discriminator: completed facts already exceed the diagnostic
request-memory allowance; startup generates substantial work, and propagation
continues growing before the normal memory limit stops it. No eager correction
or demand implementation is selected.** No identified removable category has a
conservative bound sufficient for the observed excess plus remaining work.
The precise remaining gap is affordable avoidance: whether whole-universe
discovery and mandatory global-effect/export closure can exclude enough fact
and solution materialization after charging their own costs. This census does
not measure that closure, completed propagation or future-feature projection.
Stop here; C-V0 remains failed and V4 gated.

Scope and completeness obligations remain in the accepted
[residual design](value-flow-c-v0-residual-design.md#owner-acceptance-and-diagnostic-scope-2026-11-01),
candidate 1 `f6681c1e79b0ef15e9d9c70f1f78b81a93141590`. Production remains the
accepted C-V0f compact Graph, tree `ffdcbb8e06a5b179f9297b7be6d40ed13851a98b`.
This is perturbed diagnostic evidence, not a new production gate measurement.

## One request, separated phases

Exactly one unchanged `observe-target` ran at **2026-11-01T23:49:30Z**, from
`.cc/temp/command-center-aa484f4-corpus`, using the frozen request argv and normal
60,000 ms / 6144 MiB product limits. It returned **SemanticMemoryLimit**, exit 1,
after **33.189699017 s**, without an answer. The error reports footprint
**6,446,710,784** against **6,442,450,944 bytes**. PID and wait4 PID both **84341**;
the 90 s outer kill was unused and the child was reaped. Lifetime peak RSS was
**6,674,857,984 bytes**, separately from the current samples below. User/system
CPU: 36.810922 / 6.619754 s; pre-spawn load: 2.00 / 2.51 / 2.72. No limit
override, other root, sampler, overlapping check/build, retry or baseline rerun.

Seconds are **parent monotonic receipt times** from pre-fork. Load and semantic
work run on different threads: sanity exposed that the temporary executable's
`elapsed_s` clocks are thread-local. The existing capture parent was extended
to timestamp complete `CV0H ` lines while forwarding every stderr byte, with
nonblocking bounded drains and the same PID/deadline/wait4 policy. Receipt times
include serialization, pipe and scheduling latency; they are not exact boundary
instants. Never subtract the two thread clocks. The original capture script and
its bounded extension are retained. Memory columns are current GiB (2^30 bytes),
not lifetime peaks or nominal representation estimates.

| Phase / storage boundary | Receipt s | RSS GiB | Footprint GiB | Retained state or generated work |
| --- | ---: | ---: | ---: | --- |
| Load end | 8.240 | 2.004 | 1.887 | Same-process loaded baseline: 2,152,136,704 RSS bytes |
| Facts end, before scan | 27.698 | 4.561 | 4.419 | 7,520,886 nodes; 1,622,452 edges; 1,782,739 memberships |
| Facts storage scan end | 28.020 | 5.132 | 4.991 | **0.319892680 s scan**; zero retained syntax files; node representation estimate 1,088,048,001 bytes |
| Startup begin | 28.021 | 5.132 | 4.991 | Facts maps remain live and unchanged through startup |
| Dependency indexes end | 28.154 | 5.265 | 5.068 | No Graph admission growth; functions/properties/initializations/iterations indexed |
| Runtime keys end | 28.157 | 5.265 | 5.068 | +33 property templates; 52 queued lookups; includes key-index construction |
| Static initialization end | 28.159 | 5.265 | 5.068 | +4 nodes, +4 edges, +3 memberships; includes heritage indexing |
| Call registration / startup end | 28.770 | 5.625 | 5.348 | Startup total: +66,836 nodes, +291,121 edges, +249,300 memberships, +1,485 storage slots, +20 calls, 70,646 successful dispatches |
| Startup storage scan end | 28.894 | 5.625 | 5.348 | **0.119938804 s scan**; Solver collection payload 83,096,576 bytes plus 39,725,952 nested Vec-capacity bytes |
| Propagation progress, 2^20 admissions | 29.785 | 5.896 | 5.618 | 2,367,471 memberships; 3,252 successful lookups |
| Last progress, 2^21 admissions | 30.799 | 5.853 | 5.576 | 7,682,289 nodes; 2,209,807 edges; 2,898,017 memberships; 106,081 dispatches; 72,694 lookups |
| Resource termination | 33.190 | — | 6.004 error sample | First propagation fixpoint and later finalization/search are censored/unmeasured |

Facts-end RSS exceeds its own load sample by **2,745,102,336 bytes (2.557 GiB)**,
before either full scan. This is separate from C-V0f's approximately **2.74 GiB**
last pre-solve diagnostic delta; they are different processes and boundaries.
Solver-only savings cannot establish fit. Startup takes about 0.749 s on its
single worker clock and adds 529,174,528 current RSS bytes between its endpoints,
with both indexing and generated constraints. From startup end to the last
progress record, propagation admits another **865,978 memberships**, 94,567
nodes, 296,234 edges, 48,952 storage slots, 77 calls and 2,698 effects. These are
observed prefixes, not final totals. The unrecorded last 2.391 s and every missing
end marker mean censored work, never zero growth.

## Nominal storage and perturbation limits

At facts end, nodes have capacity 8,388,608 at 88 inline bytes; edges have
capacity 2,097,152 at 232 bytes. In addition to the node estimate, the edge
vector is **486,539,264** nominal capacity bytes; incoming/outgoing outer headers
are **402,653,184**, their inner capacities **86,062,400**, and value-set headers
**201,326,592**. Template vectors total **220,459,008**; call arguments/function
parameters add **27,234,704**. Pending arrivals reserve **33,554,432** and public
changes **184,549,376**. The 1,782,739 value memberships contain **14,261,912** live
ID bytes, excluding BTree backing.

Facts collections total **318,373,960** nominal capacity-payload bytes, led by
5,545,914 expressions (capacity 7,340,032; **234,881,024** payload bytes) and
400,010 members (**69,730,304**). Uses add **55,438,152** live Location-entry
bytes; their strings and BTree backing are unaccounted. At startup end, Solver's
largest table payloads are calls/properties (**29,360,128 each**) and receivers
(**14,680,064**); watches/dedup collections, including empty ones, are in the raw
census. Graph node representation rises to **1,104,914,933**, inner adjacency to
**100,334,496**, and memberships to 2,032,039. No large vector is thereby proven
removable, and hypothetical removal of all slot headers would not establish fit
once startup, propagation and future projection are charged.

Capacity payload is capacity × inline size; it is not allocated or resident
memory. Hash tables separately use the prior conservative bucket/control model
`2*(capacity+1)*(inline+1)+64` when nonempty: Facts **653,780,148**, Graph
**644,702,228 → 795,378,310**, Solver **171,775,582** bytes. These estimates include
payload: do not add them to payload rows. Graph node/pool rows overlap the node
representation estimate. BTree live payload excludes backing. Nested Key,
String and Location allocations, edge witnesses, descriptor/definition storage,
reference guards, nested BTree watches/values, transient clones, allocator slack
and loaded-project owners remain unaccounted; the artifact accounting note
names these gaps rather than modeling every allocation.

The first scan correlated with **+613,445,632 RSS** and **+613,421,056 footprint
bytes**, with unchanged admission totals. Page touching, compression and other
transient effects are not disentangled. Do not attribute that jump to new graph
work or subtract it as a proven production saving. The second scan correlated
with +94,208 RSS bytes. The separately timed **0.439831484 s** of scan work,
serialization, counters and pipe capture perturb execution; none is production
time. Current RSS even declines between the final two progress snapshots while
admissions grow. Neither this run nor comparison with C-V0f proves physical
savings, production speed, completed cost, or affordable demand closure.

Counters are O(1) in existing admission owners; the first seven equal retained
node/edge/membership/storage/call/effect/property totals. Lookup admissions minus
invalidation removals equal live dedup entries. Six geometric records (2^16 to
2^21) and eleven boundaries were emitted, below the 16+16 caps. No progress
record scans value sets. At the last record, pending arrivals are 218,850
(observed peak counter 2,032,066), and lookup queue 0 (peak 52); later peaks are
censored. **Public-change queue coverage is incomplete:** pushes in
`store_field`, `record_own_definition`, `define_intrinsic` and `define_auto_key`
were missed. Its recorded live value can lag and its peak is only a sampled
lower bound. The full scans give exact lengths 1,331,239 and 1,333,448. This gap
was found after the one build started; no input mutation or rebuild followed.
Local export queues, rejected attempts and transient clone peaks are also gaps.

## Binding, sanity and preservation

Test-first was skipped for this throwaway diagnostic. One registered
`benchmark-build` passed: `vrun-60e09630-3c1a-42dd-92c6-264726b93d8e`.
Diagnostic executable SHA-256:
`c3603d3a72bed959c78dd4d5d8690f96b718c0de8dd6721d202723610a9e9e72`.
Original/patch/patched-input hashes, toolchain, build environment and receipt
bind all 1,014 inputs. Eight source files were restored from **exact saved
current bytes, never HEAD**, before runtime. No new uninstrumented build ran.

Registered single-file sanity passed
`vrun-4dd6a340-4859-4613-90b4-d2b442d79f06`: eight sources/sinks comparisons across
basics, dynamic keys, inheritance and conversions against bound C-V0f production
SHA-256 `a04114fafa20d3e80dfecc8a4d86e00d35a0e9ce6cf6a8e5f48b20b9d649025a`.
Exit/signal/stdout/public stderr match exactly; only full `CV0H ` JSON lines are
excluded. Counter totals match direct enumeration at facts/startup and small
solve completion, exercising 3,242 lookup removals. Two failed harness attempts
are preserved: a marker-prefix slicing error and an incorrect exit-0 assumption
for supported partial results. Both were harness-only corrections; no image
change or production bug is claimed.

The registered capture harness passed
`vrun-601019f2-4c7f-421a-aff9-7a8ecd3adc9b`. Unique before/after verifier labels
`c-v0h-20261101-01-before` and `c-v0h-20261101-01-after` both passed with zero
failures; corpus digest remains
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
Frozen requests SHA-256 remains
`5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`.
Full raw streams, argv/cwd/environment/load, limits and PID-matched wait4 are saved.

Registered preservation passed `vrun-f74aca07-1f1b-4959-b5b3-df4753d7040b`: 7,081
pre-existing files checked, 249 historical artifact files unchanged, all 1,014
production build inputs and 651 C-V0f checked inputs unchanged. Only this new
evidence document and current plan/inventory updates remain; temporary harness
files were removed.

Artifacts: **`.cc/temp/c-v0/20261101-v0h-01/`** (`A` below).

- `A/artifact-hashes.json`: complete delivery index; `binding.json`,
  `original-inputs.json`, `instrumented-inputs.json`, `instrumentation.patch`,
  `saved/`, `restoration.json`, `build-receipt.json` bind build and restoration.
- `A/sanity-summary.json`, `sanity-outputs.jsonl`, `sanity-receipt.json` and
  `sanity-attempt{1,2}-*` preserve small proof and harness failures.
- `A/observe-target.{json,stdout,stderr,load.txt}`, `timeline.json`, `environment.json`,
  `paths.json`, `capture-original.py`, `capture.py`, `capture-timeline.patch`,
  `capture-receipt.json`, `{before,after}-verifier.{json,log}` preserve the one capture.
- `A/analysis.json`, `accounting-basis.md` define estimates, scan overhead,
  clocks, counter semantics and gaps. `preservation-final.json` and its registered
  receipt establish exact production/test/fixture and historical preservation.

All six frozen roots, ≤30 s / ≤2 GiB measured-plus-projected criteria, V4/V5
projection, V6–V8, V7/C-V1, final C-N1/F, BackendModelInfo and the
2,471,798,784-byte settled-footprint obligation remain open. Format is the engine
check; sole engine Astra xhigh review is pending. No production/test/fixture
change, new architecture, optimization, commit, merge, release or V4 advancement.
Completion certifies this bounded diagnostic only.

## Owner acceptance and next experiment (2026-11-01)

Run `run-22672a9b-8ba4-43cd-9d60-eeda5d1d8e53` accepted candidate 1,
tree `2d88ad3f856ebe60007ec4bbcc54a5a1f05fa815`, with format and full sole
Astra xhigh review passed. The owner verified the delivered documents against
that tree, all 60 indexed artifacts, 1,014 production build inputs and 651
checked inputs. The artifact-index SHA-256 is
`be27e8b597bcae432272e603f3b7096b964ce54c619da8f78ea725a96b00d267`.

The residual census is complete. Proceed to a separate disposable file-level
demand-discovery feasibility experiment under the reviewed completeness
obligations. Test whether upfront discovery and mandatory effect/export closure
leave meaningful avoided work; do not implement a production demand engine or
continue allocation profiling. An all-universe closure rejects this coarse
candidate, not every possible demand algorithm. C-V0 remains failed and V4 gated.
