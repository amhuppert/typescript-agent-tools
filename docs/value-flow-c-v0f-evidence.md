# C-V0f: compact request-local node representation

**The compact representation reduces nominal retained node storage, but the
unchanged uninstrumented request still fails the envelope. Stop this increment;
C-V0 remains failed and V4 gated.** All final-outcome, runtime-oracle,
direct/service, differential, lint and format checks passed on the production
source bytes. At the old 4,834,038-node boundary, the new total estimate is
934,986,581 bytes versus 3,758,096,384 bytes for the old node vector alone
(at least 75.12% lower nominal storage). The production request terminated with
`SemanticMemoryLimit` after 32.967607546 seconds. No physical-memory benefit,
speedup, completed-query gate pass or independent review acceptance is claimed.

Baseline is accepted C-V0e candidate 1, tree
`396ec4004621269ee0f6b7bab438e1c229937ad8`. Its attribution and the original
C-V0c red resource evidence are preserved. The layout decision below was
recorded before coding; measured implementation results follow it.

## Bounded decision

Apply the post-implementation-review and Ousterhout discipline to the measured
node category. The operating envelope is the existing request-local eager
analysis of the full searched universe, on the existing local CLI/service,
with normal resource limits. Preserve every expression slot, stable usize node
and edge IDs, allocation/key identity, scheduling, adjacency and deterministic
witness order. No cache or demand expansion is part of this change.

Choose a compact node inside Graph: exact start/end SourcePositions, shared
exact path text, shared exact kind text, Report and view flags, and optional
boxed metadata and Unknown. Graph owns one request-local set of shared path/kind
strings. Sharing uses exact Rust string equality: no normalization, case folding,
lossy decoding or numeric narrowing. Every coordinate remains its existing
usize. This is a private Graph representation, not a general storage framework.

The optional metadata record stores role, name, key, key_kind, key_class and
owner exactly as supplied, including Some(empty string) versus None. It is
allocated only if at least one field exists. Unknown is separately sparse and
retains reason, message, location and path exactly; semantic consumers borrow
it. The existing Graph::node and Graph::unknown operations own compaction, so
producers keep providing their existing Site and uncertainty arguments.
Graph kind/role mutations retain unrelated fields. No producer decides which
metadata is worth preserving.

Graph supplies borrowed kind and unknown access, exact owned Location when a
step/call requires one, location comparison without reconstruction, and owned
Site reconstruction only for existing public records or new derived Sites.
Search ordering uses a Graph comparison over the same tuple as before
(location, kind, name, key, key_kind, key_class, role, node ID), without making
an owned Site per comparison. Result assembly reconstructs Site; Unknown is
cloned only for a returned witness. Graph/Facts/Solver use the same access
owner, including primitive classification, escape effects, declaration sorting,
construction kind changes and parameter roles. Optional metadata is semantic
state, not merely rendering data.

Alternatives: leaving the layout retains the measured 448-byte inline cost.
Boxing Site per node relocates that cost and adds allocations, so is rejected.
A packed integer pool for every field could reduce the common record further,
but adds indices, reverse tables and mutation policy; the simpler sparse record
plus shared path/kind addresses the dominant inline waste without that protocol.
Keeping a full Location per node would preserve one owned filename per slot;
sharing that repeated exact text is included in this single provenance change.

Expected x86_64 layout (to verify, not a private-layout test contract):
48-byte location (16-byte Arc<str> plus four usize coordinates), 16-byte kind,
two 8-byte optional box pointers, two flags plus padding: approximately 88 bytes
per node. Sparse metadata is approximately 232 bytes; Unknown 128 bytes. Total
retained nominal representation is node capacity × actual node size + metadata
count × actual metadata size + unknown count × actual Unknown size + all sparse
owned string capacities and Unknown path allocations + the shared-text table
bucket/control capacity and each distinct shared text allocation (reference
counts, payload and alignment). Headers already inline are not counted twice.
Allocator bookkeeping/slack is separate and is not known exactly.

At the old 8,388,608 node capacity, the anticipated common vector is 738,197,504
bytes versus 3,758,096,384 bytes. This is NOT a total saving: measured sparse
counts, strings and pool capacity must be added at comparable node counts before
concluding. RSS/footprint and diagnostic overhead remain separate. The old
4,834,038-node sample and 71.84% Internal fraction do not establish sparse
metadata counts.

## Validation and stopping rule

Existing final-outcome checks run before and after. This representation change
uses the frozen resource failure as its baseline; no false semantic RED is
manufactured. New boundary coverage is warranted only where reconstruction adds
a gap; any discovered behavior bug requires a failing final-query reproduction.
Only registered checks run, serially, with explicit Rust and harness file roots.
The final checkpoint includes all value-flow integration roots, library tests,
the runtime oracle with zero skips, direct/service parity, format and lint.

Artifacts for this increment are under `.cc/temp/c-v0/20261101-v0f-01/`.
Initial worktree/build-input and old-evidence hash manifests were saved before
editing. Old indexed artifacts are not modified. Any accounting instrumentation
must save and restore exact current bytes; target/release is initially diagnostic
and cannot stand in for the new uninstrumented registered release build.

After correctness and storage proof, capture observe-target once with the
unchanged manifest/argv, normal limits and 90-second kill/reap policy. A residual
failure ends this experiment without another optimization. A favorable root
only permits owner resumption of all six roots and measured/projected C-V0;
it does not pass C-V0 or authorize V4. C-N1/F, BackendModelInfo, V7/C-V1 and the
2,471,798,784-byte final settled-footprint obligation remain open. No public
contract or distribution surface change, commit, merge or release is intended.
Sole engine Astra xhigh review and owner acceptance remain pending.

## Implementation checkpoint

The chosen representation is implemented in Graph. Node metadata fields are
private; Facts, Solver, Search and answer assembly use the owner operations.
The existing report flag updates remain unchanged. All earlier direct Site and
Unknown reads/mutations were audited; the only direct Unknown assignment is
inside Graph::unknown. No external surfaces changed.

Before edits, registered test `vrun-998b466e-0fd5-481c-b7c8-58ddc7a9cc1f`
passed the library and all 32 original value-flow integration roots (zero skips).
The new final-query boundary test in `tests/value_flow_provenance.rs` passed
both before (`vrun-4d7c6766-b3a3-45b7-9a0c-3757dbc66759`) and after
(`vrun-99de96db-9636-4a9a-b990-d74a9f967050`) compaction. It asserts complete
public field Sites and key witnesses across two distinct Unicode paths, empty
versus absent keys, case distinctions and composed/decomposed Unicode keys,
including exact source coordinates and owning allocation. Existing private,
symbol, receiver, prototype, uncertainty and mutation tests cover the remaining
metadata variants. No semantic bug has been discovered or behavior RED claimed.

### Correctness checkpoint on production bytes

All checks below passed, serialized through the registered commands:

| Check | Receipt | Scope/result |
| --- | --- | --- |
| Rust final outcomes | `vrun-ea8f7f30-9a57-4875-98ea-d8fcd4b49d16` | Explicit `src/lib.rs` plus all 33 current `tests/value_flow_*.rs` roots; zero skips. Includes direct/service parity and existing failure tests. |
| Runtime oracle | `vrun-fd248676-b552-4495-a05d-276ee19dca21` | Explicit `tools/value-flow-oracle.test.mjs`, `HARNESS_REQUIRE_COMPILERS=1`; 26/26 passed, zero skips. |
| Exact CLI differential | `vrun-62254390-8e05-4324-81a7-b6f2502aaf62` | 694 source/sink requests across 40 authored fixture families; exact stdout, stderr and exit equality, including metadata, uncertainty and witnesses; zero skips. |
| Lint | `vrun-c06be098-a1d5-4d83-af60-3a6b97e8f827` | Full registered Clippy check. |
| Format | `vrun-fff7f6f3-e064-4dbf-8c16-9b677b833e7c` | Full registered format check. |

The differential used the original bound C-V0b production executable,
SHA-256 `c1c6ee0e9ca23e6d452bbf1709310d7ed753e960fb84b039d7da1e8322f4ea74`,
after verifying all 422 original build inputs equal the pre-change baseline.
It compared the current debug CLI on every authored `expected.json` source row
in both directions, plus the wrapper/first-sink/identity-return rows. This is
behavior-preservation evidence, not new semantic expectations from the old tool.
The existing runtime oracle and final-query expectations remain the semantic
proof. No compiler goldens were recaptured or changed.

`differential-outputs.jsonl` retains every pair of complete raw outputs;
`differential-summary.json` records argv, family and executable hashes. The
throwaway comparison test ran through registered `harness-test`, then was moved
to the artifact directory; no extra permanent test framework remains. The new
provenance Rust test remains. `production-inputs.json` binds the 422 validated
inputs; `production-build-inputs.json` additionally binds vendor sources,
examples and benches (1,014 files total). Source bytes are fixed from this
checkpoint through instrumentation/restoration and production measurement.

## Retained representation: measured nominal reduction

The bounded diagnostic is justified to count sparse allocations and shared text
at comparable graph boundaries, rather than assuming Report::Internal means
metadata-free. It adapts C-V0e's post-release 128-file sampling, capped at 63
summaries, with no permanent counters or per-event tracing. It adds five
source-file instrumentation changes, saving exact pre-instrumentation bytes
and hashes in `diagnostic/saved/` and `instrumentation-record.json`. The
registered diagnostic build passed (`vrun-dfc21607-28fe-4810-8f82-29d25b3f7858`),
and its executable was copied and bound to the patched 1,014-input manifest.
All five files were restored exactly before runtime capture, and all 1,014
production build inputs matched afterward. No restoration used HEAD.

At **all 31 shared completed-file boundaries**, current file, node count,
node capacity, Internal/Origin/Destination counts and edge count equal C-V0e.
The new total estimate is lower at every boundary. It includes node vector
capacity, metadata and Unknown box payloads, every owned string capacity,
Unknown path vector capacity and nested strings, distinct shared Arc text
payloads/refcounts/alignment, a conservative hash-table bucket/control allowance,
and vector/table headers. No wide Site allocation is moved into a per-node pool.

| Completed files | Nodes | Capacity | Old node vector only (bytes) | New total node representation estimate (bytes) |
| ---: | ---: | ---: | ---: | ---: |
| 1,024 | 920,088 | 1,048,576 | 469,762,048 | 131,231,982 |
| 2,048 | 2,138,782 | 4,194,304 | 1,879,048,192 | 472,805,951 |
| 3,072 | 3,431,294 | 4,194,304 | 1,879,048,192 | 517,589,297 |
| 3,968 | 4,834,038 | 8,388,608 | 3,758,096,384 | 934,986,581 |

The last comparable boundary establishes **at least 2,823,109,803 fewer nominal
bytes (75.12%)**: the old side excludes its separately owned strings, while the
new side includes all node-owned payloads and a conservative table allowance.
Actual inline sizes are Node **88**, sparse metadata **232**, Unknown **128**
bytes on this x86_64 build. This is diagnostic accounting, not a layout-pinning
test or a portable ABI promise.

At that boundary the common node vector is 738,197,504 bytes; 448,015 metadata
records plus 247,295 Unknowns occupy 135,593,240 bytes. Metadata strings use
23,517,480 capacity bytes and Unknown strings 37,130,283. Graph Unknown paths
have zero capacity. The shared pool has 4,456 distinct texts, capacity 7,168,
304,192 bytes of aligned Arc allocations and a 243,810-byte conservative
bucket/control allowance. Vector/table headers account for the remaining 72
bytes. These components sum to the reported total without counting String,
Vec or Arc headers twice.

The table allowance is `2 * (capacity + 1) * (size_of::<Arc<str>>() + 1) + 64`
for a nonempty table, above the backing bucket/control requirement of the
pinned standard library's hash table; shared allocations include two usize
reference counts, text bytes and alignment. Box payload sizes and String/Vec
capacities are nominal requested representation. Allocator bookkeeping, size
class slack, page residency and compression are not measured by this sum.
Consequently **no physical-memory saving or speedup is established by it**.
`storage-method.txt`, the retained instrumentation patch and
`storage-analysis.json` expose the complete arithmetic and all boundaries.
`pool-accounting-basis.md` retains the installed rustc 1.99.1/hashbrown 0.17.1
source excerpts and hashes for the capacity/control and Arc-layout allowance.

### Separate diagnostic runtime observation

One diagnostic attempt started 2026-11-01T22:55:48Z and failed with
`SemanticMemoryLimit`, exit 1, after 33.735907618 seconds. PID/wait4 PID was
72821/72821; outer timeout false, child reaped. The watchdog reported
6,447,472,640 physical-footprint bytes against the unchanged 6,442,450,944-byte
limit. Lifetime peak RSS was 6,745,726,976 bytes. These perturbed diagnostic
numbers are not a production gate result.

There were 41 storage summaries. The final sampled boundary was 5,248 files,
7,228,152 nodes, capacity 8,388,608, with total nominal node representation
1,020,515,037 bytes. `facts.end` and `solve.begin` were observed; `solve.end`
was absent. Thus the diagnostic reached solving, unlike C-V0e. No completed
answer, final solution count, solver-cost attribution or V4/V5 projection is
inferred from this fact. The loaded snapshot was current RSS 2,116,853,760 and
footprint 1,987,928,064 bytes after 9.125652383 seconds. It belongs only to this
diagnostic process, not the uninstrumented request. C-V0c has no loaded RSS
baseline; lifetime peaks cannot substitute for one.

## Post-implementation design assessment

The chosen representation remains a proportionate correction to the measured
category. It reduces total nominal retained node storage, not just the inline
struct, while the observed final semantics and exact CLI documents stay equal.
Keeping the original wide record would retain the measured multi-gigabyte
capacity cost. Boxing a Site per node would retain that payload; a broader
integer-interning framework is unnecessary for this measured reduction.

Graph now owns the storage choice, exact comparison and reconstruction.
Producers still provide the existing Site/Unknown arguments; consumers obtain
borrowed semantic fields or the owned records they actually need. The migrated
call sites cover Facts primitive/key classification and role/kind mutations,
Graph storage/projection/envelope logic, Solver uncertainty/escape decisions,
and Search/result assembly. No caller must remember sparse-allocation policy.
All obsolete direct metadata access was removed, with private fields preventing
new bypasses. No unrelated cleanup or abstraction expansion is justified here.

The diagnostic reaching solve.begin does not show that the remaining solver,
other graph storage, loaded project or later V4/V5 work fits the envelope.
Retain the compact representation as this experiment's candidate for sole engine
review; do not chain another optimization or treat the smaller nominal category
as a completed performance gate. The uninstrumented result below owns the stop
disposition. Independent review and owner acceptance are not presumed.

## One source-bound uninstrumented production request

After correctness and representation proof, registered `benchmark-build`
`vrun-5b6b1952-69e4-4095-830d-243c32630d05` passed in 639.646 seconds (4 ms
queue), on the exactly restored, uninstrumented source. The command was
`cargo build --offline --release --jobs 2 --bins --examples --benches`, normal
default features and release profile. The 1,014-input manifest was checked
before and after the build. `production/tsparse` is a copy of that new image,
not the prior diagnostic target/release image.

| Binding | SHA-256 |
| --- | --- |
| Uninstrumented executable | `a04114fafa20d3e80dfecc8a4d86e00d35a0e9ce6cf6a8e5f48b20b9d649025a` |
| Production build-input manifest | `dbe9283a4ebd37f3b7b1df72d7204f08a0a0ecd3a43d419336b250e2aef56528` |
| Registered build receipt | `8f68e597e2857ac11bc6ef62cc894b78123d3625b0059a53f4341ba53f402a15` |
| Frozen request manifest | `5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c` |
| Capture script | `06a6644cc5a19bc3f37586a48abc9a9a7537887638bbe5763a1a45f89d674f12` |

The capture reuses C-V0c's exact argv/cwd and fork/setsid/exec, monotonic,
PID-matched wait4, 90-second outer kill/reap policy; C-V0e's sole script addition
records the full inherited environment. The six source hashes and configuration
hash are checked before spawning. Invocation: `python3 A/production/capture.py
observe-target`, where A is this increment's artifact directory. Exact child:

```text
cwd: .cc/temp/command-center-aa484f4-corpus (absolute path in paths.json)
--value-flow --project tsconfig.native-corpus.json --at src/lib/specs/workflow-cleanup-port.ts:24:15 --sources --direct --json
```

There was exactly one production attempt, beginning **2026-11-01T23:08:30Z**.
It failed with **SemanticMemoryLimit / semantic_memory_limit**, exit **1**,
after **32.967607546 seconds**. No runtime root or completed answer was returned.
The stdout error reports physical footprint **6,444,396,544 bytes** against
**6,442,450,944 bytes** (6144 MiB). Its suggested larger-limit retry was not
followed. Stderr is empty.

| Observation | Value |
| --- | ---: |
| Child PID / wait4 PID | 73467 / 73467 |
| Wait status / exit | 256 / 1 |
| Outer timeout | false; child reaped |
| Monotonic start / end ns | 113528127900975 / 113561095508521 |
| Lifetime peak RSS bytes | 6,771,675,136 |
| User / system CPU seconds | 36.298780 / 6.802994 |

Raw stdout SHA-256 is
`6747d5354be007559b3d770a5987a3d608bb189fc89f889e7811f0949a4b7f81`;
empty stderr SHA-256 is
`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
Full streams, argv, cwd, limits, environment, executable/script hashes and
wait4 accounting are retained under `production/`; no output truncation was
used. Host is macOS 15.7.7, x86_64; pre-spawn load averages were
**4.10 / 3.71 / 3.91**, with the full process snapshot retained. No inherited
`TSPARSE_*` override was present; `RUST_MIN_STACK=8388608`. Product defaults
remain 60,000 ms, 6144 MiB physical footprint, 25 ms watchdog polling and native
recursion depth 1024. The raw record includes all inherited OS rlimits. No
build, test, verifier, other root or sampling process overlapped the request.

**Residual disposition:** no completion within the 30-second direct ceiling,
and an explicit normal-limit resource failure. Added V4/V5 projection cannot
turn this into a time pass. The uninstrumented process has no loaded RSS
snapshot; the diagnostic's loaded snapshot is a different process and cannot
be subtracted from its lifetime peak. C-V0c likewise lacks a loaded baseline.
Thus request RSS growth and any comparable physical-memory benefit remain
unestablished. Neither the shorter time-to-failure nor the differing lifetime
peak is sold as a speedup or memory improvement. Uninstrumented phase times,
final counts and solve completion are unavailable.

No retry, easier root, increased limit, additional optimization or full campaign
follows. Preserve all six frozen roots: `observe-target`, `gateway-returns`,
`predicate-mode`, `factory-deps`, `class-returns`, `module-const`. C-V0 remains
failed, V4 gated, and C-N1/F, BackendModelInfo, V7/C-V1, remaining-feature
projection and the 2,471,798,784-byte final settled-footprint obligation remain
open. A residual-failure experiment is complete engineering evidence, not a
performance success. Sole engine Astra xhigh review and owner acceptance are
pending; no additional reviewer, commit, merge or release was used.

## Final preservation and handoff

The four verifier labels were unique and ran without overlap with either build
or request:

- `c-v0f-20261101-01-diagnostic-before`
- `c-v0f-20261101-01-diagnostic-after`
- `c-v0f-20261101-01-production-before`
- `c-v0f-20261101-01-production-after`

All four passed with zero failures: 73,482 files, 103 symlinks and 7,968 captured
inputs. Corpus content digest remains
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
Receipts and logs are copied into each attempt directory. There was one
diagnostic request and one production request, and no measurement retry.

Final registered format passed after exact restoration and plan/inventory
updates: `vrun-d6c71506-860b-4da3-9663-a26244988cad`. The final production source
matches the previously passed behavior/oracle/lint inputs exactly; no repeated
semantic run on unchanged bytes is claimed. `checked-files.json` binds 651
source/test/fixture inputs. `preservation-final.json` checks 7,078 pre-existing
files: only the five intended value-flow source files, `docs/flow-plan.md` and
`docs/value-flow-v3-completion.md` changed. The only durable new repository
files are this evidence document and `tests/value_flow_provenance.rs`.
All 161 pre-existing C-V0 artifact files remain byte-identical, and all 1,014
production build inputs still match their binding. No accumulated unrelated
work was overwritten, staged, committed, merged or released.

`A/artifact-hashes.json` indexes all 84 new scripts, source backups, raw outputs,
receipts, executable copies and accounting/binding records (excluding the index
itself). Its SHA-256 is
`682df10a57b55fc337cc0a7dd9b1ad1c550834961b63b1b197e84623834d1b53`.
The indexed `implementation.patch` is the exact production delta from the
verified baseline; instrumentation patches are separate and fully restored.
The plan and inventory retain all later acceptance obligations. T1/T2/T3 are
complete as this bounded representation experiment; sole engine review and
owner acceptance remain pending.

## Owner acceptance (2026-11-01)

Run `run-352ed401-99fc-4003-86f0-25ec28c16e2f` accepted candidate 1,
tree `ffdcbb8e06a5b179f9297b7be6d40ed13851a98b`, with full sole Astra
xhigh review and format/lint passed. The owner verified the delivered documents,
Graph implementation and provenance test against that tree, all 84 indexed
artifacts, 1,014 production build inputs and 651 checked source/test/fixture
inputs.

Retain the reviewed compact representation. This accepts correctness and
nominal storage reduction, not physical savings or a passing envelope. The
bounded correction is complete; the unchanged production request still fails.
A separate residual design checkpoint will evaluate remaining eager-analysis
cost against the documented demand-discovery alternative before further
production changes. No V4 advancement or gate relaxation is authorized.
