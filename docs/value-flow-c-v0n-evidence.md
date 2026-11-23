# C-V0n: remaining first-root cost

**The single diagnostic request failed with SemanticDeadline at 60.493392780 s.**
Facts collection completed in 33.519723362 s; initialization took 1.751956896 s;
first propagation did not complete. The one stack sample identifies repeated
`Graph::promote_effect` membership checks as a concrete correction candidate.
This is perturbed diagnostic evidence, not production performance acceptance.
C-V0 remains failed; V4 remains gated. No optimization was implemented.

## Complete aggregate phase record

All seven emitted records are below, before any sampled attribution. Times use
one process-wide monotonic `Instant` initialized at load start, shared across the
load and semantic threads. The fork-to-wait4 clock is separate: its startup and
exit overhead cannot be assigned to a phase by subtracting these origins.
Memory is current bytes, sampled through the existing C-V0h `proc_pid_rusage`
mechanism, with RSS and physical footprint kept distinct.

| Boundary | Seconds from load start | Current RSS bytes | Current footprint bytes |
| --- | ---: | ---: | ---: |
| Load start | 0.000000159 | 1,318,912 | 811,008 |
| Load ready | 8.821575310 | 2,168,963,072 | 2,047,098,880 |
| Facts start | 8.824119172 | 2,154,733,568 | 2,036,539,392 |
| Facts end | 42.343842534 | 3,048,796,160 | 4,312,985,600 |
| Initialization start | 42.344932160 | 3,048,804,352 | 4,312,985,600 |
| Initialization end | 44.096889056 | 3,771,285,504 | 5,086,695,424 |
| First propagation start | 44.097425634 | 3,771,285,504 | 5,086,695,424 |

Propagation end, finalization start/end, solve end and search start/end are
**censored**, not zero-duration phases. No end-state counters or propagation
memory peak are available. The completed facts interval alone exceeds 30 s in
this diagnostic; completed phases are lower bounds on total completed work.
They do not establish uninstrumented timings. No propagation duration is
assigned across the unmatched parent and marker clock origins.

Only five O(1) lengths were collected; start/end duplicates are in the raw data:

| State | Nodes | Edges | Calls | Properties | Functions |
| --- | ---: | ---: | ---: | ---: | ---: |
| Facts end / initialization start | 4,537,912 | 1,623,571 | 475,581 | 464,041 | 74,167 |
| Initialization end / propagation start | 4,604,748 | 1,914,692 | 475,601 | 464,074 | 74,167 |

No membership totals, queue peaks, allocation categories or full-graph scans
were collected. These are retained container lengths, not sizes or allocations.

## One sample and source-supported recommendation

The sampler targeted the query PID **78257**, with command:

```text
/usr/bin/sample 78257 1 10 -file <worktree>/.cc/temp/c-v0n/sample.raw.txt
```

The requested sampling window is **1 second**, interval **10 milliseconds**,
once. Parent monotonic sampler launch/reap timestamps are **133987901623886**
and **133993970340058 ns**, or **30.007871107–36.076587279 s after fork**.
This 6.068716172 s is sampler process lifetime, including startup and symbol
processing, not six seconds of stack sampling or measured query delay. The raw
report dates the analysis at `2026-11-01 23:49:31.104 -0500` and records 90 samples
per thread. Exact first/last stack timestamps and suspension durations are not
provided by `sample`; they remain unavailable. Raw report and command output
are preserved, with the full absolute command in `sample.json`. The sampler
returned 0, was reaped inside the capture runner, and stayed below its 10-second
lifecycle guard and 2-MiB per-file output cap. Neither guard fired.

The semantic worker has 90 sampled stacks within value-flow fact collection.
`Facts::populate` → `Facts::file` → `Graph::promote_effect` appears in **22** of
those samples (13 + 4 + 2 + 2 + 1); the report also lists 22 collapsed top-of-stack
observations for that owner. Other stacks include syntax parsing, location
conversion and ordinary fact construction. The main/answer threads wait for
workers; the watchdog waits normally. This is a qualitative sample of one
interval, not 24% of whole-request CPU or a complete profile. Propagation was
not sampled and its remaining cost is unresolved.

The restored source explains a removable cost without weakening boundaries:

- `facts.rs:715–760` collects/populates files; many `Facts::file` emission rows
  call `Graph::effect`, including the deferred async row at `facts.rs:1789`.
- `graph.rs:1772–1775` creates an unknown then calls `promote_effect`.
  `graph.rs:1722–1728` activates prior global candidates when needed, then
  linearly tests `effects.contains(&unknown)` before appending.
- `graph.rs:1695–1710` also directly appends newly created boundaries when the
  global envelope is active. Solver paths at `solve.rs:554` and `:2012` promote
  existing boundary identities. The ordered effect vector has multiple entry
  paths; changing only the freshly created effect path would miss ownership.

**One recommended next correction:** give the existing Graph effect-admission
owner an O(1) identity-membership index while retaining the ordered effect vector.
Route activation/backfill, new boundaries and existing-boundary promotion through
that owner. Preserve precisely the same IDs, first-admission order, global
fallback activation, scoped boundaries, late promotions and solver/search
relations. Any implementation must account for the index's retained cost and
prove those behaviors; no representation or capacity saving is established here.
The source's repeated linear test and sampled owner support this local correction;
the sample does not establish its whole-request benefit or that it can meet C-V0.
No scheduler, broader demand closure or automatic profiling campaign is selected.

## Memory and diagnostic overhead

Relative to the same-process load-ready baseline, facts end is **+879,833,088
RSS bytes** and **+2,265,886,720 footprint bytes**. Initialization/propagation
start is **+1,602,322,432 RSS bytes** and **+3,039,596,544 footprint bytes**.
These sampled deltas are lower bounds on the corresponding post-load maxima,
not measured request peaks. Compression/page residency can separate RSS from
footprint; the observations do not isolate that mechanism or justify a saving.

PID-matched `wait4` lifetime peak RSS is **5,128,843,264 bytes**, separately from
current RSS and request delta. No same-process post-load peak recorder ran;
do not subtract the load baseline from lifetime peak and call it request peak.
No ≤2-GiB claim follows. User/system CPU were **61.776507 / 9.460279 s**.

The seven probes report a combined **836,565 ns** before emission, which includes
memory access and record construction inside the probe. It excludes caller-side
length JSON construction, formatting, stderr writes, sampling interference and
other instrumentation effects. No full overhead measurement or subtraction is
possible without the forbidden baseline rerun. Sampling's 6.069-s process
lifetime is observed overhead work alongside the query, not attributable query
slowdown. No performance comparison with C-V0m candidate 1 is made.

## Binding, validation and preservation

Artifacts are under **`.cc/temp/c-v0n/`** (`A` below).

- All **1,014 current saved production/build inputs** match accepted C-V0m
  candidate-2 tree `2a28c869ceed3b0db072d01266db6477afcb189d`.
  `accepted-production.json` and `original-inputs.json` bind them. Instrumentation
  is a four-file reversible patch, saved alongside exact originals. It changes
  no semantic decisions, slots, edges, ordering, operations or resource checks.
- Exactly one registered `storage-benchmark-build` passed:
  `vrun-6d9ac5f0-5d35-4c5c-9978-a98ab6e107a7`. `binding.json`, build receipt,
  instrumented inputs, fingerprints, toolchain and copied executable bind it.
  Diagnostic executable SHA-256:
  `f6986370dd9717326af0c93f63bfa451b8ff9f8a88b16db08e8a0541cf185525`.
  All four files and all 1,014 inputs were restored exactly **before runtime**.
- Eight exact exit/signal/stdout/public-stderr comparisons passed on basics,
  conversions, scoped-boundary-stop and the existing deferred async-key fixture,
  both directions: `vrun-c95cb935-d48d-4f30-856e-d8a682e45c1e`. All 13 expected
  markers, ordered shared-clock timestamps and positive memory records passed.
  Baseline executable `22bd5f767040760f86922511152f99d42da0d374119d9204a9c7eb29b49602b4`
  matches accepted C-V0m's final comparison binary. Only complete `CV0N ` JSON
  lines are excluded from stderr equality. No production TDD loop was applicable.
- One initial small-fixture harness failed because its parser skipped six bytes
  instead of the five-byte marker prefix (`vrun-0df17b95-71e5-47cc-9222-0c97a38a1ddc`).
  Original harness/output/receipt are retained. Only harness prefix parsing was
  corrected; no instrumentation change, rebuild or frozen capture preceded it.
- The one capture harness passed lifecycle/binding checks:
  `vrun-dc994e09-0266-4148-92d4-e2bb2c217bad`; **the query failed**.
  Request SHA-256 is unchanged:
  `5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`.
  Cwd is `.cc/temp/command-center-aa484f4-corpus`; the exact frozen argv was used.
  Child `execve` explicitly asserts/records `TSPARSE_QUERY_TIMEOUT_MS=60000`
  and `TSPARSE_MAX_MEMORY_MB=6144`; unrelated environment secrets are not logged.
  Query/wait4 PID **78257/78257**, exit **1**; the 90-second process-group guard
  did not fire. No detached child/sampler remains, other root or retry ran.
- Unique verifier labels `c-v0n-once-20261101-before` and
  `c-v0n-once-20261101-after` passed serially with zero failures. Frozen corpus
  digest remains `0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
  `observe-target.{json,stdout,stderr}`, `timeline.json`, `sample.{json,raw.txt}`,
  `sample-command.log`, `analysis.json` and `source-trace.json` retain raw outcome,
  complete aggregates, exact lifecycle bounds and the source basis.

Registered final preservation passed
`vrun-4f84e2c0-7947-4b80-b945-45065451bc3d`: **7,826 saved files** unchanged,
including all 1,014 production/build inputs, tests, fixtures and historical
artifacts. Only plan/inventory status documents changed among saved files.
`final-restoration.json` confirms all temporary harness wrappers are removed;
the new evidence document is the remaining delivery file. The 58-artifact index
`A/artifact-hashes.json` has SHA-256
`4335b71b1a31448da653fce393cc3b8adcfc5b14dd4dd6b51961eebd50fde16f`.
Final registered format passed `vrun-e46f9a33-3a29-483a-a3ca-3b67d0c97376`
(receipt `.cc/temp/c-v0n-format-receipt.log`, outside the artifact index).
Sole Astra xhigh engine review is pending.

All six measured-plus-projected ≤30-s direct / ≤2-GiB C-V0 obligations, V4/V5
projection, V6–V8, V7/C-V1, final C-N1/F, BackendModelInfo and the
2,471,798,784-byte settled-footprint obligation remain open. No production
optimization, scheduler, boundary change, persistent cache, public switch,
commit, merge or release was made. This run ends with diagnosis only.


## Owner acceptance and correction selection (2026-11-02)

Run `run-bddd4161-fd86-47c0-bb92-8cf24987b422` accepted candidate 1,
tree `be8f72578a0d0604d34819530bfc1981ce35450f`, with full sole Astra
xhigh review and format passed. The owner verified all three delivered
documents against the accepted tree and all 58 indexed artifact hashes.
This note postdates review. The diagnostic proves no passing C-V0 gate.

Select C-V0o: implement the recommended Graph-owned effect membership index,
preserving the ordered vector and every effect-admission path. The sample
was taken during Facts, not propagation; the correction targets an observed
facts cost and a shared owner, with no asserted propagation speedup. Keep its
added storage explicit. Final-answer preservation and affected validation
precede sole review. No new frozen capture is selected inside this correction;
a subsequent measurement must bind the accepted final bytes. No further
optimization or scheduler follows automatically.
