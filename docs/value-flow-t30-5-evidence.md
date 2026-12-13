# T30-5 · Reduce repeated property checks in value flow

2026-12-12 · Local receipts are relative to `.cc/temp/t30-5/`. Run
`python3 compose.py` there with this source to recheck the receipts
and regenerate this report and the [plan entry](flow-plan.md).

## Result

Mean warm time to the last byte went from **31.799 s to 31.173 s**.
The candidate answered sooner in 11 of 12 pairs. The head met 30 s in
0 of 12 trials and the candidate in **0 of 12**.
Paired differences ranged from -1.410 to +0.512 s.
The mean difference was -0.626 s and the median was -0.586 s.
The one slower trial was the second `module-const` pair. The goal applies
to each request. Cleanup still runs after the reply.
Load and temperature varied, so the quiet-machine decision remains open.

On `module-const`, direct total instructions fell by 4.839 G (1.61%)
and user instructions by 4.721 G (1.62%). In that pair the change in
whole-process CPU time was -0.120 s. Across all six pairs the mean CPU
change was -1.102 s. A single pair per root under load cannot isolate
the solver's CPU saving. All answer and identity checks passed, and no
cost threshold required escalation.

## Where the time went on T30-4

The two `module-const` profiles used the release optimizer with line tables,
`perf record --call-graph lbr -F 1999` and the same huge-page setting and
request as the direct pairs. Wall times were 44.95 and 41.12 s. The first
overlapped compilation of the counter build. The second ran after both builds
and the census. All three answers matched the archived bytes and exit code.

`breakdown.py` follows the [study's LBR method](value-flow-t30-study.md#2-profile-of-module-const).
It uses the sampled IP as the leaf, cuts at a deeper matching frame, and
excludes unmatched stacks. Each sample counts once at the innermost
`Solver::access` on the request thread, using the call site or leaf's outer
source line. The opening covers head `solve.rs` lines 2756–2806, including
callees. Counts divided by the target frequency estimate CPU seconds.
See `runs/profile/`, `runs/profile-solo/` and `study.json`.
These samples include 7 and 10 ambiguous cuts. Another
42 and 38 unmatched samples would fall here if their recorded
stacks were trusted. Kernel symbols were restricted. The estimates do not
bound all attribution error.

| Opening work | First samples / s | Second samples / s |
| --- | --- | --- |
| Entry | 18 / 0.009 | 16 / 0.008 |
| Optional load and its nullish test | 425 / 0.213 | 404 / 0.202 |
| Direct nullish test | 251 / 0.126 | 279 / 0.140 |
| Runtime key and readiness | 349 / 0.175 | 335 / 0.168 |
| Iteration admission | 200 / 0.100 | 156 / 0.078 |
| Written operation | 46 / 0.023 | 60 / 0.030 |
| Key operand | 743 / 0.372 | 619 / 0.310 |
| Resolved operation | 64 / 0.032 | 70 / 0.035 |
| Watches::first | 1,106 / 0.553 | 1,015 / 0.508 |
| Total | 3,202 / 1.602 | 2,954 / 1.478 |

`probe.py` instrumented a disposable source copy. `census.cpp` and
`guard.cpp` grouped the events (`census.log`, `guard.log`). The clock starts at entry
and stops at the indicated exit or just after the first successful watch
check, before writing the event. Use these timings only to distinguish paths.
Distinct counts below use the incoming operation ID. They overlap across rows.

| Path | Calls | Properties | Probe seconds |
| --- | --- | --- | --- |
| Optional nullish | 13,027 | 3,065 | 0.0018 |
| Other direct nullish | 49,774 | 12,135 | 0.0046 |
| Pending key | 10,171 | 2,122 | 0.0019 |
| Iteration rejected | 26,632 | 13,040 | 0.0069 |
| Already watched | 1,170,901 | 11,534 | 0.2231 |
| Continue | 3,936,406 | 679,185 | 1.2321 |

- 5,206,911 calls used 688,047 properties and 123,007 receivers.
  4,728,889 calls targeted the 210,025 properties accessed at least twice.
  1,270,505 calls returned early. Of the 5,107,307 calls reaching
  the watch, only 3,386,819 had distinct resolved property, receiver and
  origin triples. The probe counted 481,902 escape and 39,274 relink
  replays. There were 6,402 calls to forget a watch. A triple may run
  again after invalidation.
- The optional check ran on 5,012,502 loads, including
  2,827,472 with identical receiver and origin. None of the
  2,185,030 inherited loads stopped at an optional nullish
  receiver. The inherited guard is covered by a focused test.
- The opening key lookup found an operand 749,144 times. Only
  725 calls reached the member branch that examined
  it. At every watch check the census also asserted the same written ID
  and operand presence before and after redirecting to the exact operation.
  The separate trap and store paths made 1,907,011 and 79,249 operand
  lookups. Those paths still ask for the key.
- Catch overlap is included in these totals. Using the study's labels from
  before fact collection, only an actual insertion of the transfer's exact
  slot and origin inherits a catch step or labelled source. The census found
  1,341,325 labelled arrivals and 1,058,169 labelled calls
  (475,092 early, 583,077 continuing), accounting for
  16.2% of the opening probe time. No separate saving
  is assigned to them.

## Decision and implementation

Before tracked edits the owner chose the first option in `proposal.json`
over leaving the solver unchanged (`answer:b8e77199-3d16-494c-bb11-bf98bf32b1d1`,
`decision.txt`). The owner approved deferring the operand lookup, skipping
the redundant direct optional check and consolidating property state.
The estimate was a saving of 0.45–0.70 CPU seconds per request.
The owner's source review at tsz commit `0b4641a` and the earlier survey
are in `../perf-investigation/t30-5-tsz.md` and the adjacent
`tsz-survey-notes.md`. The local checkout was absent.
tsz's [PredicateCacheEntry](https://github.com/tsz-org/tsz/blob/0b4641a/crates/tsz-solver/src/intern/core/interner.rs#L235-L274)
distinguishes unknown from known negative results. Its
[member index](https://github.com/tsz-org/tsz/blob/0b4641a/crates/tsz-solver/src/intern/core/interner.rs#L1265-L1294)
weighs construction against reuse. Here the repeated operations justify one
indexed entry for each property that needs state. An empty runtime key must
remain distinct from a widened one. Caching the result of an entire lookup
would also depend on mutable receiver and watch state.

`solve/property_state.rs` under `src/project/semantic/value_flow/`
replaces `ready_keys`, `resolved_keys`, `widened_keys`, `written`,
`protocols` and `iteration_reads` with one vector. Runtime-key facts,
membership operands and literal element operands are fixed during collection.
Built-in method setup redirects callee slots and copies optional flags before
the table is built. The solver marks runtime parents pending and registers
the two iteration operations at creation. The separate protocol value-slot
index still drives iteration effects. A later conversion, copy or resolution
read defaults to ordinary, even beyond the current end of the table.

The census saw 847 parents resolve to one exact child and 2,984 go
directly wide. Of the former, 140 later widened. No empty key waited
until finish on this input. Both resolution and finishing update the parent
before replay. Exact children retain their own keys and written parent links.
The graph still owns the names used by search. `keyed_operations` still
interns each (parent, key) pair, including dynamic descriptor candidates.
Each access reads current state, including retries and dynamic lookups.

The direct nullish check covers both optional and ordinary accesses on the
receiver itself. With a different origin the optional load still checks the
actual receiver. Iteration admission still checks the live allocation kind.
`Watches::first` receives the resolved operation at the same point and its
invalidation rules are unchanged. A member definition consults the key only
on an allocation. `key_operand` maps an exact child back to the written
operation for definitions, traps and stores. The worklist, control checks,
failure paths, limits and service lifetime are unchanged.

The table starts with 504,308 entries for 482,876 collected properties plus
10,716 iterator lookups and 10,716 numeric reads.
During propagation the solver added 303,285 more properties.
These were 124,437 conversion hooks, 58,838 resolution probes,
118,413 copy reads and 1,597 exact children.
430,245 calls used a late property. Appending a child fills any
intervening ordinary entries. `layout.py` compiled
the enum and modeled vector growth on this machine. At 16 bytes per entry,
the initial allocation is 8,068,928 bytes. Growing through all 807,593
properties would reserve 16,137,856 bytes with this allocator and toolchain.
This model excludes the removed maps and any transient allocation. The
release timings and RSS include construction, updates and growth.

## Source and inputs

The worktree started at `85394fb52ee77ed1d23b81abb2ff8a01cf31fea7`.
`identity.log` records the reviewed manifest and the owner's binary checksum,
then the decision before implementation. `head.sha256` matches
`../t30-4/review/after.sha256` byte for byte. The only differences from
T30-4's measured source were allocator comments and a lock in a service
test (`../t30-4/review/changes.diff`).

`build-both.py` and `build.sh` built separate offline release targets,
one with `solution-digest`. `product.sha256` covers `src`, `tests`, Cargo
metadata, Cargo configuration and the build script, excluding just the new
test file. `final.sha256` includes its pre-review version. `source.sh` checked the source
against the manifests around the builds, measurements and validations
(`source.log`). `machine.log` records the toolchain, machine and run scripts.

| File | SHA-256 |
| --- | --- |
| head.sha256 | ded302536f83d4c98256cb12b1971530a237a0fb129f1d63801618d2bbec1723 |
| product.sha256 | 4af34ebae5ff245fa2b195a14a42477084daad7bc8f73c09e38dfa9da28d611c |
| final.sha256 | 9791e33751df41b8d92f11d6159a127fe218512c7bab003274b1b05337a36fee |
| ../perf-investigation/t30-4-accepted-release-tsparse | ea9ebf83d22d0753094df800fee2dd409da9cf370278f59df98550cb34d7c5ee |
| after-tsparse | e3588cfd16014e1896ed3fa5c3d6aa45ae42ec9a3dc58fb3089de8f877658665 |
| after-digest-tsparse | 8f02272dd863e8b88d227dbc7f75ffff090146818f7892ad8a5955c479785150 |
| fixtures/value-flow/command-center-c-v0/requests.json | 5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c |
| ../t30-4/v4d.json | 2cf39d997613fe6903428f2df61eeaeec23e174336734bc1319f7d85f2cb017d |
| ../t30-4/v4e1.json | 81e133a7154f56e548a3b6e6f8b4af3d50fed387b4f09b64ccdb3b5231762a3d |

`common.py` checks the configuration and requested files in
`.cc/temp/command-center-aa484f4-corpus` against the frozen fixture.
Each run stores the input hashes and arguments in `receipt.json`.
Every value-flow command used `--limit all`. The warm requests omitted
`--direct`. Both releases used `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`,
a 600,000 ms query timeout and a 14,000 MiB memory setting.

## Answers and solver identity

For each root, the complete `answer.json` and exit code matched across
both direct releases, both rounds on both services, the digest build and
`../t30-4/runs/digest-<root>-after/`. Each answer also matched
`../v7b/corpus-answers/accepted-<root>.json` on its recorded fields
(outcome, error, sorted result kinds and locations, and sorted unknown
reasons, locations and messages).

`runs/digest-<root>-after/stderr` matched T30-4 at both checkpoints,
including all component hashes and counts, excluding only the trailing
elapsed times. The table shows the combined hashes. The two checkpoints
for `class-returns` differ on both builds.

| Root | Outcome, results, unknowns | Exit | After solve | At request end | Answer SHA-256 |
| --- | --- | --- | --- | --- | --- |
| observe-target | complete 3 0 | 0 | e77368a02f009acf | e77368a02f009acf | f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea |
| gateway-returns | complete 10 0 | 0 | aeb0a879fd73191e | aeb0a879fd73191e | a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4 |
| predicate-mode | partial 0 1 | 1 | 177775a81263dbbb | 177775a81263dbbb | 2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751 |
| factory-deps | complete 7 0 | 0 | 2f0da80b2fd01b74 | 2f0da80b2fd01b74 | b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da |
| class-returns | partial 37 228 | 1 | 99ec90d9435df8e8 | 6ea9714440162356 | 18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41 |
| module-const | partial 36 228 | 1 | aa6a3dedb413c669 | aa6a3dedb413c669 | 6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea |

`tokens.sh` used the original directories and file names in T30-4's
`v4d.json` and `v4e1.json`. Both directions for each token kept the original
index, exit status and output. All 9,962 records in
`token-after/<part>.jsonl` were byte-identical to `../t30-4/token-after/`.

| Part | Records | Shared SHA-256 |
| --- | --- | --- |
| v4d-part1 | 4610 | 5f30961c50ee0a57983296a45ee83b5584acf94f0562f19b9867c8124a21dc3d |
| v4d-part2 | 4608 | bbeac95ef28ddbf5f7529ad681ed913066b8869cc40aa876c8fc48f7cb2d7857 |
| v4e1 | 744 | 742cf0936241fd87cbb5b0b38c01106e449208b2b6a62c0414d46451a5fb4d0f |

## Focused tests and seeded defects

All 6 tests in `solve/property_state/tests.rs` passed before review
and on the unmodified control path of a disposable copy. The sparse
`BTreeMap` reference checks an empty table, ordinary defaults, the
insertion boundary, gaps and growth, pending and resolved parents,
widening and retained children. The solver tests check values that must
arrive and values that must stay absent. One registers the exact child's
watch, widens the parent and then follows the original child to a new
prototype candidate.

`mutate.py` enabled one of 13 defects at a time in that copy.
Every selected test failed with exit 101. `sticky` tripped the debug
assertion in `PropertyStates::resolve`. The other failures were test
assertions. See `focused.log`, `mutations.diff`, `mutations.log` and
`defect-<seed>.log`. The probes and mutation switches are confined to
the disposable builds.

| Test | Detected defects |
| --- | --- |
| `sparse_reference_agrees_before_and_after_growth_and_widening` | `gap` (fill an intervening gap as pending) |
| `late_reads_distinguish_direct_and_inherited_nullish_receivers` | `late` (treat a late read as pending), `optional` (ignore the inherited guard), `direct` (drop the direct guard) |
| `a_resolved_definition_supplies_the_written_key_to_the_owner` | `written` (lose the child’s parent), `operand` (skip key propagation) |
| `empty_key_waits_for_finish_then_stays_dynamic` | `finish` (leave the key pending), `sticky` (resolve a wide key again) |
| `widening_replays_the_parent_and_keeps_the_watched_exact_child` | `early` (run before the key arrives), `widen` (retain the old child on the parent), `redirect` (watch the parent in place of its child) |
| `iteration_reads_the_protocol_and_only_inherited_numeric_properties` | `admit` (admit plain objects), `numeric` (read own elements twice) |

## Release measurements

`cost.py` adapts T30-4's runner. Each adjacent pair used one frozen request.
The prefix in each table expands to `runs/<prefix>-head` and
`runs/<prefix>-after`. H denotes the owner's uninstrumented T30-4 release
and C the new release. Δ is C minus H. All times to last byte use the
monotonic clock from before client or wrapper launch to the last nonempty
stdout read. EOF and exit are separate in `receipt.json`.

### Warm service

Each release had a private service loaded by a cold type request. The runner
checked executable identity, service tunable, build, generation and PID.
Each root ran twice per service. The first release alternated by root and
reversed in round two. `runs/<release>-status.json` and
`runs/<release>-end.json` bracket the trials. Both services were stopped
after the measurements. Their lock directories are archived under
`service-locks/`.

| Release | Service PID | Build | Directory |
| --- | --- | --- | --- |
| head | 1912102 | 18f0a4e1a1216988-13fa08 | .cc/f5h |
| after | 1912123 | 18f0a64f51c31cac-1ac3ae | .cc/f5a |

The runner resets VmHWM before each request to measure peak RSS.
Immediate RSS is
sampled just after client exit. The runner waits for cleanup between trials,
recording RSS at 5, 8 and 10 seconds from the last byte. Settled is the
larger of the latter two. The highest settled readings were 2,374,877,184 and
2,303,660,032 bytes, both within 5,071,266,816 bytes. Maximum peaks were
6,969,348,096 and 6,967,209,984 bytes. The largest paired
peak change was +64.8 MB.

| Prefix | First | Last byte s H / C | Δ s | Peak MiB H / C | Immediate MiB H / C | Settled MiB H / C |
| --- | --- | --- | --- | --- | --- | --- |
| warm-1-observe-target | H | 31.924 / 30.836 | -1.088 | 6477.1 / 6523.9 | 6425.3 / 6468.2 | 2065.5 / 2083.4 |
| warm-1-gateway-returns | C | 31.968 / 31.726 | -0.242 | 6512.8 / 6564.0 | 6502.7 / 6561.4 | 2120.0 / 2116.3 |
| warm-1-predicate-mode | H | 31.939 / 31.423 | -0.516 | 6550.4 / 6612.2 | 6543.6 / 6604.0 | 2139.5 / 2165.3 |
| warm-1-factory-deps | C | 32.468 / 31.058 | -1.410 | 6568.5 / 6603.9 | 6553.1 / 6579.7 | 2157.2 / 2173.0 |
| warm-1-class-returns | H | 31.239 / 30.705 | -0.534 | 6582.6 / 6614.4 | 6576.0 / 6611.2 | 2177.2 / 2173.4 |
| warm-1-module-const | C | 32.101 / 31.233 | -0.868 | 6603.9 / 6621.8 | 6581.1 / 6597.8 | 2236.4 / 2176.2 |
| warm-2-observe-target | C | 31.572 / 31.280 | -0.292 | 6625.5 / 6624.9 | 6589.9 / 6616.1 | 2245.8 / 2175.3 |
| warm-2-gateway-returns | H | 31.769 / 30.815 | -0.954 | 6625.4 / 6631.7 | 6590.0 / 6623.4 | 2233.9 / 2189.5 |
| warm-2-predicate-mode | C | 31.515 / 30.967 | -0.548 | 6641.8 / 6644.4 | 6634.1 / 6636.5 | 2232.1 / 2196.9 |
| warm-2-factory-deps | H | 31.819 / 30.874 | -0.945 | 6633.9 / 6617.2 | 6610.9 / 6592.6 | 2239.1 / 2188.1 |
| warm-2-class-returns | C | 31.519 / 30.895 | -0.624 | 6636.4 / 6632.4 | 6624.0 / 6624.0 | 2242.2 / 2190.5 |
| warm-2-module-const | H | 31.751 / 32.263 | 0.512 | 6646.5 / 6594.3 | 6625.2 / 6572.3 | 2264.9 / 2183.9 |

Mean service CPU went from 37.884 to 37.230 s (-0.654 s). This sums user and
system ticks from the service's `/proc/<pid>/stat`, starting before the
client launch and ending just after client exit. It can include the start
of cleanup. It excludes work after the sample.

### Direct release

One pair per root, with order alternating. `perf stat` launched GNU time
and the command together. Instructions include that small wrapper and all
threads from launch. Both counters ran for the full interval. GNU time
reports CLI wall time through exit, user and system CPU (summed below)
and maximum RSS in KiB. The last-byte column includes wrapper startup.
See `perf` and `time` in each run directory.

| Prefix | First | All G H / C | User G H / C | Wall s H / C | Last byte s H / C | CPU s H / C | Peak MiB H / C |
| --- | --- | --- | --- | --- | --- | --- | --- |
| direct-1-module-const | H | 301.247 / 296.407 | 291.171 / 286.450 | 38.120 / 37.560 | 37.924 / 37.381 | 51.740 / 51.620 | 6220.5 / 6252.1 |
| direct-1-class-returns | C | 301.063 / 296.548 | 291.135 / 286.461 | 39.530 / 38.440 | 39.331 / 38.242 | 54.960 / 52.570 | 6239.2 / 6237.7 |
| direct-1-factory-deps | H | 300.983 / 296.332 | 291.058 / 286.425 | 38.370 / 37.590 | 38.172 / 37.401 | 51.510 / 50.830 | 6197.0 / 6241.4 |
| direct-1-predicate-mode | C | 301.150 / 296.683 | 291.038 / 286.334 | 38.520 / 38.200 | 38.323 / 37.998 | 52.600 / 53.030 | 6218.3 / 6221.6 |
| direct-1-gateway-returns | H | 301.010 / 296.300 | 291.047 / 286.315 | 38.810 / 37.950 | 38.604 / 37.743 | 54.040 / 51.530 | 6212.2 / 6221.7 |
| direct-1-observe-target | C | 301.059 / 296.332 | 291.097 / 286.399 | 38.900 / 37.520 | 38.694 / 37.325 | 52.770 / 51.430 | 6225.1 / 6226.4 |

Mean direct CPU went from 52.937 to 51.835 s (-1.102 s). Mean direct time to
last byte went from 38.508 to 37.682 s (-0.826 s). Both user and total instructions
fell on all 6 roots.
Mean counts were 301.085 → 296.434 G total and
291.091 → 286.397 G user.
On `module-const` the reductions were 4.839 G total
and 4.721 G user. The largest direct instruction count
was 301.247 G. The largest peaks were
6,542,245,888 and 6,555,791,360 bytes. The largest paired peak change was
+46.6 MB. Both builds stayed within
350 G instructions and 7.9 GB. Neither mode crossed the 300 MB increase
threshold.

### Machine state

The one-minute load average was 1.94–7.63. Package temperatures were
97–100 °C. Values below are snapshots immediately before launch.
MHz is the rounded mean across logical CPUs in `/proc/cpuinfo`. It cannot
establish a worker's clock while executing. Each receipt also records a
post-request snapshot. No warm clock was inferred from counters.

| Prefix | Load H / C | Package °C H / C | Mean MHz H / C |
| --- | --- | --- | --- |
| warm-1-observe-target | 2.48 / 2.29 | 100 / 100 | 1769 / 2201 |
| warm-1-gateway-returns | 2.07 / 2.3 | 100 / 99 | 1804 / 3217 |
| warm-1-predicate-mode | 2.02 / 2.0 | 100 / 100 | 1796 / 1807 |
| warm-1-factory-deps | 2.36 / 2.06 | 99 / 99 | 1807 / 1817 |
| warm-1-class-returns | 2.14 / 2.09 | 100 / 100 | 2452 / 1663 |
| warm-1-module-const | 2.58 / 2.31 | 99 / 97 | 2245 / 2374 |
| warm-2-observe-target | 2.22 / 2.18 | 100 / 100 | 1855 / 2254 |
| warm-2-gateway-returns | 2.13 / 2.09 | 100 / 100 | 2456 / 1832 |
| warm-2-predicate-mode | 1.94 / 1.94 | 100 / 100 | 2041 / 3187 |
| warm-2-factory-deps | 2.33 / 2.16 | 100 / 100 | 1831 / 1829 |
| warm-2-class-returns | 2.24 / 2.32 | 97 / 100 | 2787 / 1625 |
| warm-2-module-const | 2.14 / 1.98 | 100 / 99 | 1419 / 1214 |
| direct-1-module-const | 7.63 / 5.21 | 100 / 100 | 2025 / 1601 |
| direct-1-class-returns | 3.33 / 4.06 | 100 / 99 | 2000 / 2001 |
| direct-1-factory-deps | 2.73 / 2.46 | 100 / 100 | 2608 / 1821 |
| direct-1-predicate-mode | 2.72 / 2.85 | 100 / 100 | 1593 / 1786 |
| direct-1-gateway-returns | 2.77 / 2.64 | 100 / 100 | 1200 / 2000 |
| direct-1-observe-target | 2.53 / 2.49 | 100 / 100 | 2009 / 1805 |

## Validation before review

`validate.sh` ran the full format and lint checks. After measurements the
complete Rust suite ran alone, including the solver scaling tests. The
scoped harness then ran `tools/value-flow-oracle.test.mjs` in the foreground.
All four registered runs passed. The oracle passed all 37 tests with zero
skips. Rust reported three skips on this case-sensitive filesystem.

- `folded_case_extensions_follow_the_file_system_case_policy`
- `declaration_files_are_named_by_their_exact_spelling`
- `input_extensions_follow_the_file_system_case_policy`

| Check | Validation ID | Output |
| --- | --- | --- |
| format | vrun-061eff8c-40ae-4356-86a7-3f709c5f7241 | format.log |
| lint | vrun-fc6aa469-f4d2-4dc8-a354-e6e893cff53b | lint.log |
| test | vrun-efe83d5b-901f-4007-8ea6-4bd2079856aa | test.log |
| oracle | vrun-2323a7a8-1cd7-4f7e-b5b6-0f3318200584 | oracle.log |

`measure.sh` sequenced the identity, direct, warm and test phases.
The comparison logs are `digest.log`, `tokens.log`, `direct.log` and
`warm.log`. Scratch Cargo targets were removed after their builds and
focused checks. The independent upstream sweep remains with the owner.

## Review · Widening followed by relink

The owner requested one additional check in
`widening_replays_the_parent_and_keeps_the_watched_exact_child`.
After the second key widens the parent, the test links a fresh prototype
with fields `a` and `b`. `Solver::relink` schedules the lookups and
`propagate` drains the queue. Both fields reach the shared result. The
wide parent can supply both by itself, so the test also verifies that the
new prototype registers the original receiver for both the parent and
its previously watched child. The separate child-only check still accepts
`a` and excludes `b`.

The extended test passed in a disposable control build. In the same copy,
`review/seed.py` made `relink` skip an exact child whose written parent
had widened. Both fields still arrived and the parent registered, but
the child had no registered receiver. That assertion failed with exit 101
(`review/control.log`, `review/relink.diff`, `review/relink.log`,
`review/seed.log`). This is the fourteenth seeded defect across both rounds.

### Source and checks after review

`review/check.sh` compared the manifests around each check
(`review/source.log`). Only `solve/property_state/tests.rs` changed in the
source and test manifests (`review/tests.diff`). The only other worktree
edits in this round were this report and the plan. The product manifests
are byte-identical, so the release measurements, answer comparisons, digests
and token records above still apply. The full Rust suite and oracle results
above refer to the source before the test extension.

| Manifest | SHA-256 |
| --- | --- |
| product.sha256 | 4af34ebae5ff245fa2b195a14a42477084daad7bc8f73c09e38dfa9da28d611c |
| review/product.sha256 | 4af34ebae5ff245fa2b195a14a42477084daad7bc8f73c09e38dfa9da28d611c |
| final.sha256 | 9791e33751df41b8d92f11d6159a127fe218512c7bab003274b1b05337a36fee |
| review/final.sha256 | 85a282c0a2b5ab5db48324f63d92efd17ca9bc40a5bb975c0498b2170cf35bea |

`review/validate.sh` ran the affected library target (`src/lib.rs`)
with zero skips, then full format and lint. All three passed.

| Check | Validation ID | Output |
| --- | --- | --- |
| Library tests | vrun-e9198498-9311-4f79-880f-8d1d4b255ea8 | review/test.log |
| format | vrun-a18a7530-38dd-4666-83bd-9c4dad4533f9 | review/format.log |
| lint | vrun-ab73c802-046d-44ff-b93f-2c7d513018a8 | review/lint.log |
