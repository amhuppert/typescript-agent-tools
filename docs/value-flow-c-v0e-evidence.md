# C-V0e: bounded fact-storage attribution

**Accumulated graph/fact representation is the principal identified retained
contributor; sampled retained syntax is zero.** Recommend one owner-local
compact node-provenance increment, preserving eager-universe coverage. No
physical saving or credible final gate fit is established.

C-V0 remains failed and V4 remains gated. This diagnostic follows the
[accepted C-V0d checkpoint](value-flow-c-v0-design-checkpoint.md#owner-acceptance),
candidate 1 tree `6e4dc67d1fa35abadb0254ac704aaa0b69959fe4`. It certifies only
attribution and a recommendation, not a production correction or an envelope
pass. The original C-V0c failure and all six frozen roots remain authoritative.

## Scope and protocol

Applied the post-implementation-review and Ousterhout reviewing/performance
routes: locate the cost in the actual implementation before adding complexity,
preserve the baseline, and distinguish a representation estimate from measured
physical savings. The operating envelope remains a local CLI/service on
macOS/Linux, one 4,000–8,000-input project and two services on a 16 GiB machine.
The unchanged C-V0 gate is measured plus projected ≤30 seconds direct and
≤2 GiB request RSS growth above the same process's loaded project, for every
frozen root. Perturbed diagnostic timings cannot pass it.

All new artifacts are under `.cc/temp/c-v0/20261101-v0e-01/` (`A/`).
`prepare.py` checks the original 422-input manifest, saves current worktree
hashes and hashes all existing C-V0 evidence before instrumentation. Six exact
current source files are saved under `A/saved/`; `instrument.py` records the
before/patched hashes and unified patch. No restoration uses HEAD.

The registered build is `cctl validate run benchmark-build --scope full
--queue-if-busy --json`, whose wrapper runs `cargo build --offline --release
--jobs 2 --bins --examples --benches` with default features, opt-level 3, thin
LTO and one codegen unit. `finish-build.py` requires a passing receipt and
unchanged patched inputs, copies `target/release/tsparse` to
`A/tsparse-diagnostic`, and restores saved bytes before capture. The target
release directory remains diagnostic; it is not a production measurement build.

The only runtime request is the unchanged manifest's `observe-target`:

```text
--value-flow --project tsconfig.native-corpus.json --at src/lib/specs/workflow-cleanup-port.ts:24:15 --sources --direct --json
```

Child cwd is `.cc/temp/command-center-aa484f4-corpus`; `paths.json` records
absolute paths. The frozen manifest SHA-256 is
`5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`.
The C-V0d capture/reap script is reused with the new paths: fork, setsid,
exec, monotonic time, PID-matched wait4, 90-second outer kill/reap deadline.
Raw streams have no byte truncation. Host load, full inherited environment,
rlimits, exact argv/cwd and binary/script hashes are retained. Normal product
limits remain 60,000 ms and 6,144 MiB physical footprint at 25 ms polling.
There is no six-root campaign, sampling subprocess or resource override.

## Metric definitions and limits

One load-end memory record plus at most 63 fact summaries: empty facts before
the first file, then after every 128 enumerated searched files, after current
file syntax release. The current-file field names the just-completed file,
not the file active at watchdog termination. JSON files retain their original
continue branch; they count in enumeration but do not emit a boundary on that
branch. Phase markers do not carry storage summaries. No per-event scans,
permanent counters, allocator framework or template-replay attribution exists.

| Metric | Definition and interpretation |
| --- | --- |
| Current RSS / footprint | One `proc_pid_rusage(getpid(), RUSAGE_INFO_V0)` snapshot; `ri_resident_size` and `ri_phys_footprint` in bytes. A temporary library bridge copies the existing `process_limits::memory_bytes` ABI/error handling, exposing both fields. The SDK layout is retained. Errors are recorded explicitly. Footprint includes compressed memory. |
| Lifetime RSS | Same child's `wait4.ru_maxrss` on reap; distinct from both boundary metrics and never used as a loaded baseline. |
| Syntax files/nodes | `Source.syntax.len()` and summed AST arena lengths, not a tree walk. Selected byte estimate is arena node capacity × inline node size plus parent capacity × inline parent size. |
| Graph nodes/slots | Node count by Internal/Origin/Destination report kind; values/incoming/outgoing vector lengths show associated slot containers. |
| Dynamic templates | Counts of calls, functions, properties, conversions, deletions, initializations, iterations and reference evaluations; separately allocated nested payloads are excluded from their inline estimates. |
| Values/pending | Unique `(slot, origin)` memberships admitted so far and queued memberships. Collection can replay existing values during transfer insertion; these are not globally unique origin counts or solver work. |
| Selected vector estimate | Capacity × inline element size for each reported vector, plus adjacency ID payload and pending deque payload. Node/edge inline layouts already include nested Site/Step/Unknown and String/Vec headers. These headers are not counted again. BTree backing allocations and hash-table overhead are excluded. |
| Selected strings | Separate length/capacity sums for node Site strings (including location, owner and key-class paths), node Unknown reason/message/location, and edge Step strings. Equal text in separately owned Strings counts separately. Unknown path strings and other map/template strings are excluded. |

Syntax estimates exclude AST field spill buffers, JSDoc, owned literal payloads,
attachments and allocator overhead. Source text is borrowed from loaded Project
inputs. Facts maps report counts/capacities, not complete allocation estimates.
Post-release snapshots cannot rule out a transient peak inside a file, including
the unfinished final file. Snapshot scans/formatting add work and can touch cold
pages. Capacities are neither committed physical bytes nor promised savings.
The report need not explain every byte; `metric-definitions.md` and the patch
retain the exact measured subset.

## One diagnostic result

Registered build `vrun-7d9f9e9b-cb79-45b6-ac13-9be16010fb6b` passed in
758.205 seconds (2 ms queue). Exactly one runtime attempt began at
2026-11-01T22:01:21Z. It exited **1 / SemanticMemoryLimit** after
**28.167249136 seconds**, PID/wait4 PID **57950/57950**, outer timeout false.
The child was reaped; no retry is needed. The watchdog reported
**6,472,163,328 bytes** physical footprint against **6,442,450,944 bytes**.
Same-child lifetime peak RSS was **6,631,800,832 bytes**. No root was returned.
There were 32 fact summaries plus one load-end memory record, below the hard
64-record bound, and five phase markers; the memory-bearing load-end marker
is counted only once. Facts-end and solve-begin were absent.

Load returned after **9.453080055 seconds**, with current RSS
**2,140,602,368 bytes** and footprint **2,007,650,304 bytes**. Selection took
209.141 µs on its separate value-flow timer. Fact elapsed times below begin
inside collection and must not be mistaken for process elapsed times.
Pre-spawn host load averages were 3.62 / 3.95 / 3.93; the full process snapshot
is retained. There were no inherited `TSPARSE_*` overrides;
`RUST_MIN_STACK=8388608`. Host is macOS 15.7.7, x86_64. These conditions and
temporary scanning differ from old attempts, so the shorter failure time is
not an optimization result or a C-V0 time pass.

All sampled syntax file/node/attachment counts were **zero**, including empty
facts and every completed 128-file boundary. The final sampled current file
was `src/lib/state-store/migrations/0016-validation-run-scopes.ts`; the exact
termination file is unobserved.

| Completed files | Fact elapsed (s) | Nodes | Current RSS (GiB) | Footprint (GiB) | Selected vector capacity (GiB) | Selected strings capacity (GiB) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0.000 | 0 | 1.983 | 1.861 | 0.000 | 0.000 |
| 1,024 | 2.605 | 920,088 | 2.442 | 2.296 | 0.604 | 0.062 |
| 2,048 | 6.440 | 2,138,782 | 2.520 | 2.329 | 2.233 | 0.168 |
| 3,072 | 11.428 | 3,431,294 | 4.633 | 4.486 | 2.411 | 0.255 |
| 3,584 | 14.157 | 4,134,798 | 5.261 | 5.113 | 2.453 | 0.294 |
| 3,712 | 14.902 | 4,280,731 | 3.447 | 3.259 | 4.486 | 0.303 |
| 3,968 | 17.598 | 4,834,038 | 5.694 | 5.546 | 4.797 | 0.338 |

At the last boundary, current RSS was **6,113,927,168 bytes**, growth of
**3,973,324,800 bytes** above this child's loaded baseline; footprint was
**5,954,560,000 bytes**, growth of **3,946,909,696 bytes**. These are diagnostic
same-process deltas, not the original C-V0c request growth or a completed gate.

| Last-boundary storage | Length / count | Capacity | Inline bytes per element |
| --- | ---: | ---: | ---: |
| Nodes | 4,834,038 | 8,388,608 | 448 |
| Edges | 1,051,522 | 2,097,152 | 232 |
| Each of incoming / outgoing / values outer vectors | 4,834,038 | 8,388,608 | 24 |
| Adjacency ID payload, both directions | 2,103,044 | 6,938,920 | 8 |
| Seeded memberships / pending deque | 1,066,843 each | 2,097,152 pending | 16 pending |
| Calls | 307,956 | 524,288 | 136 |
| Properties | 293,188 | 524,288 | 256 |
| Functions | 50,085 | 65,536 | 72 |
| Conversions / deletions | 31,293 / 205 | 32,768 / 256 | 80 / 80 |
| Initializations / iterations | 465 / 174 | 512 / 256 | 176 / 72 |

Additional counts: 288,988 reference evaluations, 2,327 runtime keys,
3,644,916 expression-map entries (capacity 3,670,016; entry inline size 32),
137,782 bindings and use-map keys, and 246,977 member entries. Facts' temporary
pending, literal-key and private-check lists are empty at this boundary.
Graph report kinds are 3,472,816 Internal, 557,509 Origin and 803,713 Destination:
**71.84% are Internal**. This does not mean those slots are unnecessary.

Selected live vector elements/payloads occupy **2,914,705,176 nominal inline
bytes**; their capacity estimate is **5,150,671,168 bytes**. The node vector
alone accounts for **2,165,649,024 length-based bytes** and **3,758,096,384
capacity-based bytes**. Separately counted selected strings have
**362,540,159 length bytes / 362,764,138 capacity bytes**. Node inline storage
is thus the largest identified representation category, substantially larger
than these selected string payloads. The report does not add String headers
again or treat maps/BTree structures as fully accounted allocations.

## Attribution and inspected owners

The observed retained growth is chiefly consistent with graph/fact accumulation,
not a growing retained Source AST population. Across 31 completed-file
boundaries, syntax residency stays zero while slots, edges, templates and
seeded memberships accumulate into millions. `Source::syntax` acquires one
captured AST/parent table on demand; `Source::release_syntax` removes the entry.
`Facts::collect` calls `properties` before releasing each file. The inspected
acquisition/release path and zero samples provide no evidence for a broad
syntax-retention correction in this task. They do not rule out transient
within-file syntax or other loaded-project storage.

`Facts::file` allocates an expression slot and inserts `(FileId, Span)` into
`expressions` for every non-erased walked node. `Graph::node` retains a full
`Node { site, report, unknown, view }` plus incoming/outgoing/value containers.
The public `Site` carries optional key, class and owner metadata inline even
for an internal expression. `semantic::location` separately allocates the
file display string, and `graph::site` owns kind/role strings. `Graph::include`
retains unique memberships and pending entries; `Graph::transfer` can replay
values during collection. These explain why counts grow before solve begins.
Search later clones Sites for reporting, while Graph/Solver also read kind and
location internally: a compact representation must preserve those decisions,
not merely change rendering or drop Internal slots.

The snapshot at 3,712 files illustrates the inference limit: node capacity
has doubled while current RSS/footprint fall sharply, then rise again. Capacity
is not resident commitment; allocator reuse, page residency and measurement
ordering can affect the relationship, and this experiment does not attribute
that dip. Selected live inline bytes plus selected strings are about 3.28 GB,
but subtracting them from RSS growth would not yield a valid allocation residual:
loaded allocations can be released/reused, capacity may be untouched, and
nested collections, maps, allocator slack and in-flight work are unmeasured.
No exact percentage of physical memory is attributed. The post-last-boundary
increase to termination is also unassigned. The remaining uncertainty does
not erase the positive evidence of large retained graph metadata.

## One smallest next increment and stopping rule

Recommend **compact node provenance and optional report metadata inside the
request-local Graph owner**, leaving the existing eager universe and slot/edge
identities intact. Replace the always-wide public Site/optional Unknown layout
on every node with a compact internal record and request-local handles to
provenance/optional metadata; reconstruct the exact public Site at the existing
presentation boundary. Exact location, kind, owner, key and unknown identity
must remain available to Graph/Solver/Search through the owner. This is one
representation increment, not slot deletion, solver rescheduling, an adjacency
rewrite or a cache. The concrete layout needs a bounded design before coding;
no particular size reduction is claimed here.

This follows Ousterhout's measurement and information-hiding discipline: the
wide per-node representation is positively measured, and one shared owner can
hide a correction without making transfer producers remember storage policies.
Keeping the existing layout has the lowest migration cost but retains the
identified multi-gigabyte category. Compacting only selected string payloads
would address a smaller measured category; demand discovery has no measured
closure size and would add a completeness protocol. Neither is selected by
eliminating unexplained alternatives.

Success criteria for that future increment:

- Preserve all final V3 fixture answers and exact names, paths, locations,
  deterministic identities/order, selection, incoming writers/callers,
  allocation × key storage, prototypes/receivers, escaped and unknown effects.
  Keep all explicit I/O, unsupported-identity, recursion and resource failures;
  no missing relationship becomes a successful empty result. Use the existing
  pinned compiler/runtime evidence where applicable, plus focused behavior-level
  tests for any changed reconstruction boundary. If behavior/lifetime is fixed,
  begin with its failing final-outcome reproduction and scoped registered
  red/green checks.
- Show lower retained node representation cost on the same counts without
  widening another owner or duplicating semantic rules. A compact inline type
  that simply moves equally large allocations elsewhere is not sufficient.
- Run the unchanged observe-target once on a restored, source-bound,
  **uninstrumented** registered release build, normal limits, same corpus and
  kill/reap policy, retaining every attempt. Demonstrate actual same-process
  memory benefit and completed answers, then assess ≤30 s / ≤2 GiB with the
  required remaining-feature projection. A favorable single root only permits
  resuming the reviewed six-root C-V0 protocol; it does not pass C-V0 or allow V4.

Stop advancement if semantic/identity/failure checks regress, storage merely
moves elsewhere, or the uninstrumented request still fails the envelope.
Do not chain speculative compactions or select demand expansion automatically;
return the measured residual and one separately reviewed next decision. This
experiment has no completed facts/solve/root, no solver expansion measurement,
and no V4/V5 cost projection. Even eliminating a large node category would
leave loaded memory, other graph structures and future solving costs. Therefore
it establishes neither physical savings nor credible final gate fit.

## Validation and remaining obligations

Test-first is skipped because temporary instrumentation and documentation change
no production behavior. No behavior tests, oracle campaign or optimization are
claimed. Full registered format is the engine check after exact restoration.
No external agent distribution surfaces change because no CLI, service, failure
or editing contract changes.

The six roots remain `observe-target`, `gateway-returns`, `predicate-mode`,
`factory-deps`, `class-returns` and `module-const`. C-N1/F, BackendModelInfo,
V7/C-V1 and the 2,471,798,784-byte final settled-footprint obligation remain
open. No V4 implementation, persistent cache, gate relaxation, production
correction, commit, merge or release is included. Sole engine Astra xhigh
review and owner acceptance must be recorded separately; they are not presumed.

## Preservation, checks and raw bindings

Before and after verifier commands ran serially with the build and capture:

```sh
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0e-20261101-01-before
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0e-20261101-01-after
```

Both passed with zero failures: 73,482 files, 103 symlinks, 7,968 captured inputs
(7,879 under prefix, 89 outside). Content digest remains
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
The verifier receipts and logs are copied into A. Exact restoration passed for
all six edited files and all 422 original build inputs. Final preservation
checked 7,077 pre-existing worktree files; only the plan and V3 inventory differ.
All 117 files in prior C-V0 attempt directories, including the accepted C-V0d
index and its evidence, remain byte-identical. The sole new durable file is
this evidence document. `restoration.json` lists each restored source hash.

Registered full format passed after restoration and report/plan/inventory work,
run `vrun-3442b854-3163-4f0f-b0a5-2cdc403c07a9`. This final receipt/hash appendix
records that check; it adds no production changes. `artifact-hashes.json` indexes
all new scripts, snapshots, backups, raw streams, executable and receipts,
excluding itself. Commands were run from the recorded worktree; capture was
`python3 A/capture.py observe-target`. There was one build and one runtime
attempt, with no capture defect or second attempt.

| Artifact under A | SHA-256 |
| --- | --- |
| `original-source-hashes.json` | `1a7fb16b3f6b0a0641be0ea6d576ce704043a01ad88e51157cb8d8f1dacab831` |
| `instrumentation.patch` | `76ef5f57e08276e98dd868ca3457f3e1fcb0b679df89c13f08cd5d69465532ec` |
| `instrumentation-record.json` | `6ce7873fb437313f0034b8a52ea41ba05023550922eae0db59d1df086cf575d3` |
| `instrumented-source-hashes.json` | `179defea8c4428f0fc0ec70602d93729e002838795fc69ba213a951a7f18ac04` |
| `build-receipt.json` | `653c0c78d501d5aaa4ce7617fade5347ec6748c351124c48c72c627ad052d971` |
| `tsparse-diagnostic` | `64b5b0284b830da25175927df52029fca07b2f093f0b927415bdeaf36b177e39` |
| `capture.py` | `06a6644cc5a19bc3f37586a48abc9a9a7537887638bbe5763a1a45f89d674f12` |
| `observe-target.json` | `46927df381e0a6c58f73585aa4687b6d03ab13d6220f8b84232fd912b8e0a35c` |
| `observe-target.stdout` | `82d2fe5623bba21b0970fc511b2381769106e8f2dcc59b61eda2c56c8c2f337d` |
| `observe-target.stderr` | `ee11eca07e5c447165e0d0212f2d94ad5d86642e99920b9c087d6730fcf149a5` |
| `analysis.json` | `d6a8b6d2306be2ddb28bbc7d8a7612a4e7ea82c6f0a7ae47891281ccde0d25ee` |
| `restoration.json` | `2afe8e6a67f6a876dbd0bf1cb21d399f72d321c1d68658932c50ca0f276d5071` |
| `preservation-final.json` | `ab34c7232039f381658443fdd8a2074a69bcae200017a4ff0fb93be5ea5ee563` |
| `format-receipt.json` | `c693a03439ba4191870a515e089088d7e622d3fb4b0fefe96fc29f8365b90926` |
| `artifact-hashes.json` | `1183bdcccbc43d83d4c918bf1f90957840c575ce57564cc0c653450a10bddbe0` |

## Owner acceptance and next increment (2026-11-01)

Run `run-ba4848a8-98eb-4ee0-bb6b-c0c44343c67f` accepted candidate 1,
tree `396ec4004621269ee0f6b7bab438e1c229937ad8`, with format and full sole
Astra xhigh review passed. The owner verified the report, plan and inventory
against that tree, all 43 indexed artifacts and all 422 original build inputs.
Acceptance covers attribution and the recommendation, not C-V0 success.

Proceed with one bounded compact-node representation increment in the existing
Graph owner, settling the concrete layout and reconstruction boundary before
coding. Keep eager coverage and stable slot/edge identity. Validate final query
behavior and the total retained representation, then capture the unchanged
observe-target on a source-bound uninstrumented release build. A remaining
failure ends that increment with the residual reported; it does not authorize
chained speculative optimizations or V4.
