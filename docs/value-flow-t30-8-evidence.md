# T30-8 · Can more fact collection run in parallel?

2026-12-13 · [Flow plan](flow-plan.md) · Feasibility study on T30-7

**Defer ordered replay. Keep the current collector.** A scratch change
moved erasure and delete discovery to the existing workers on 5,318 of
5,319 code files. Collection was 0.323 s faster in one pair and 0.451 s
slower in the other. The original 3–4 s replay estimate remains
undemonstrated. On the faster serial trace, moving 3.925 s of work in
a generous model saves **1.759 s** after ordered application and waiting.
Even a relaxation with no transport cost and no fixed writer share
allows at most 2.815 s there if CPU demand stays fixed. Slower
conditions give more seconds to save and a much larger shortfall.

**Next action** — measure a cheaper sorted-vector membership
probe in `ValueSet` on the real solver arrival sequence. Keep ascending
iteration, insertion order of events, `Graph::admits` and limits intact.
Of 13,344 solve samples, 1,027 include the sorted insert binary search
and 322 include `ValueSet::contains`. The edge-pair probe outside growth
has 836. The larger `Solver::access` path (3,878) includes other work
and offers no equally specific saving here. A local membership experiment
can check hit rate by length and total cost including misses and inserts
without a new graph protocol. These are paths to investigate, with no
saving assumed. The solver took 22.761 s of the 30.827 s serial1 request.

## Timing context

Reuse of [T30-7](value-flow-t30-7-evidence.md), warm seconds through the
last byte, two trials per root from its `warm-*-after` receipts.

| Root | First | Second |
| --- | ---: | ---: |
| observe-target | 33.864 | 33.937 |
| gateway-returns | 34.099 | 34.512 |
| predicate-mode | 33.363 | 35.205 |
| factory-deps | 34.918 | 33.339 |
| class-returns | 29.948 | 33.888 |
| module-const | 31.711 | 34.361 |

Only 1 of 12 met 30 s (mean 33.595 s, sample SD 1.454).
The individual misses were 1.711–5.205 s. A real 1–2 s saving could
matter near 30. There is no evidence here that replay would reliably
supply it across roots. No new all-root baseline. The criterion stays
at most 30 s **each** through a warm service. Final timing belongs
to the owner.

### New module-const trials

Intel i9-9980HK, 8 cores, 16 logical CPUs, Linux 6.8, rustc 1.97.1.
One scratch build and one measurement sequence. Each foreground service
loaded the configuration with the same cold type query as T30-7.
Profile ran separately first. Then three resident services ran one
query at a time in the order below and its reverse, each allowed to
settle. Accepted is the supplied unmodified T30-7 binary. Serial and
Move are the instrumented control and prototype. Profile uses Serial
under perf. The owner-built release and the earlier T30-7 measured
binary have different stamps. The historical numbers above are reused
as recorded.

| Service | PID | Build | Private directory under .cc |
| --- | ---: | --- | --- |
| accepted | 1613856 | 18f0bc6b510ecd11-11e226 | f8a |
| serial | 1613884 | 18f0bd93cad6ab71-189b5a | f8s |
| move | 1613920 | 18f0bd93cad6ab71-189b5a | f8m |
| profile | 1613729 | 18f0bd93cad6ab71-189b5a | f8p |

* Accepted SHA-256 `57ab7da12f8341a03df8957d1225d157b2416c237690547ab979970fe16efcc7`.
  Scratch SHA-256 `9c34afc79db4092a255456c531aecc336d33201c409ed8ab178d653aa18988e7`.
* `--doctor`, `--references-status` and live `/proc` checks bracketed
  each trial. Same PID, executable, build and generation 1 within
  each service. Memory watchdog 14,000 MiB, query timeout 600,000 ms,
  idle 14,400 s. `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`, system THP
  `madvise`, live THP enabled and heap advised. Rollup AnonHugePages
  before/after trials ranged from 36,864 to 276,480 KiB. This isn't
  peak huge-page residency. See `runs/<trial>/{before,after}.{doctor,json}`
  and `runs/<service>/` for start/end, log, stop and archived locks.
  All four services stopped.

Times in seconds. Last byte uses CLOCK_MONOTONIC immediately before
client launch to last nonempty stdout read. EOF followed 0.30–1.03 ms
later and exit 0.32–1.11 ms later. Client CPU was 3.46–11.28 ms.
Service CPU sums user and system ticks (100 Hz) from before launch
through just after client exit, including any initial cleanup. Post
CPU covers the next interval through 10 s from last byte. Reset VmHWM
on our service per trial. Peak, immediate after exit and settled RSS
(larger of +8 and +10 s, also sampled at +5) are MiB. All settled
below 5,071,266,816 bytes. No direct performance gates inferred from
diagnostic runs. Load (one minute), package °C and mean logical CPU
MHz are before/after snapshots, not executing thread frequencies.

| Trial | Last byte | Service CPU | Post CPU | Peak | Immediate | Settled | Load | °C | MHz |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | --- |
| accepted1 | 28.9524 | 34.87 | 1.91 | 6569.5 | 6538.8 | 2082.9 | 3.0/2.72 | 99/100 | 2604/2872 |
| serial1 | 30.8266 | 36.99 | 2.12 | 6483.6 | 6452.8 | 2093.1 | 2.53/2.73 | 99/94 | 1803/2400 |
| move1 | 45.7155 | 52.27 | 5.95 | 6421.6 | 6388.7 | 2069.1 | 2.66/4.03 | 98/98 | 2240/3332 |
| move2 | 78.4075 | 90.91 | 6.08 | 6445.0 | 6445.0 | 2092.1 | 4.27/4.8 | 96/86 | 2830/2226 |
| serial2 | 78.7075 | 89.79 | 6.62 | 6451.6 | 6451.6 | 2136.2 | 4.99/5.0 | 100/82 | 2956/2394 |
| accepted2 | 76.9501 | 89.59 | 5.79 | 6579.4 | 6579.4 | 2088.9 | 4.76/4.98 | 82/82 | 2019/2700 |
| profile1 | 31.0764 | 37.49 | 2.2 | 6479.7 | 6448.8 | 2099.2 | 3.05/2.81 | 100/100 | 2060/2619 |

Sample SD for two runs each is 33.94 s accepted, 33.86 serial and
23.12 move (sample variances 1,151.89, 1,146.29 and 534.38 s²).
The release itself went from 28.952 to 76.950 s.
Load rose and CPU costs changed sharply even in the unchanged solver.
The first move trial spent 15.080 s longer solving than serial1.
The next pair ran at over twice serial1's solve cost in both modes.
No controlled explanation of the change in machine speed is available.
No trials were discarded. The shared host, differing heap placement,
brief analysis commands and sampling (including two-second snapshots
in `environ.log` starting during move2) prevent a clean A/B estimate.

### Reconciling elapsed time and CPU

`trace.rs` logs monotonic and thread CPU clocks to buffered per-thread
files. The following consecutive wall intervals sum to last byte before
rounding. Setup includes launch, socket, watchdog startup and selection
through entry to populate. Trim is the allocator release before solve.
Root setup after solve took 6–20 µs. Assemble includes answer construction,
thread return, join and any remaining validation before the callback.
Delivery includes watchdog finish, socket write and shutdown, client
decoding, formatting and reading the final stdout bytes.

| Trial | Setup | Populate | Trim | Solve | Root | Search | Assemble | Delivery |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| serial1 | 0.0067 | 7.9808 | 0.0022 | 22.7606 | 0.0000 | 0.0730 | 0.0003 | 0.0029 |
| move1 | 0.0068 | 7.6573 | 0.0030 | 37.8407 | 0.0000 | 0.1993 | 0.0008 | 0.0075 |
| move2 | 0.0725 | 20.0182 | 0.0336 | 58.0677 | 0.0000 | 0.2105 | 0.0007 | 0.0043 |
| serial2 | 0.0601 | 19.5674 | 0.0287 | 58.7905 | 0.0000 | 0.2523 | 0.0003 | 0.0082 |
| profile1 | 0.0081 | 8.2932 | 0.0029 | 22.6927 | 0.0000 | 0.0754 | 0.0003 | 0.0039 |

`ProjectSession::answer_if_current` validates disk observations while
the answer thread runs. From `prepare` through validation was
0.0565–0.1035 s, finishing during populate. The service calls
`execute_then` under `process_limits::run` and ends its write before
dropping state. From callback entry to drop took 0.5–1.1 ms.
Drop began 2.4–7.5 ms **before** the client's last byte. Only this
small overlap falls within the response. Full state drop took
2.001, 5.678, 5.752, 6.204 and 2.040 s in table order. Subsequent
`tsparse-trim` took 0.127, 0.289, 0.333, 0.428 and 0.158 s. The next
query could queue behind cleanup. No credit for removing it.

CPU reconciliation uses the last four columns together. Answer spans
selection through search. Its first four components below omit selection.
Serving spans prepare through callback return. Workers span entry to
exit of both work loops. Residual includes disk validation helpers,
watchdog, startup and shutdown outside markers, tick rounding, any
early drop and unclassified CPU. It isn't available serial time.

| Trial | Populate | Trim | Solve | Root + search | Answer | Serving | Workers | Residual |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| serial1 | 7.7380 | 0.0022 | 22.7476 | 0.0729 | 30.5659 | 0.0569 | 5.9184 | 0.4488 |
| move1 | 7.3170 | 0.0030 | 37.8206 | 0.1993 | 45.3453 | 0.0670 | 6.1985 | 0.6591 |
| move2 | 19.5935 | 0.0330 | 57.9720 | 0.2105 | 77.8691 | 0.0618 | 11.8210 | 1.1580 |
| serial2 | 19.2730 | 0.0287 | 58.7819 | 0.2523 | 78.3915 | 0.0722 | 10.1881 | 1.1382 |
| profile1 | 8.0089 | 0.0029 | 22.6911 | 0.0754 | 30.7835 | 0.0605 | 6.1698 | 0.4761 |

Instrumentation includes per-file counters, thread logging, the extracted
function, container handoff and changed code layout. Serial exceeded
accepted by 1.874 and 1.757 s elapsed, 2.12 and 0.20 CPU. Profile
exceeded serial1 by 0.250 s elapsed and 0.50 CPU. These gross differences
include host variation. The isolated logging loop (`clock.log`) took
67–72 ms for 132,975 four-field markers versus 108,495–109,625 total
markers per request of varying widths. That measures direct clock and
buffer work in isolation. There is no reliable correction for changed
cache behavior or sampling. No overhead was subtracted.

### Inside populate

Disjoint answer-thread wall seconds. Acquire includes local capture,
take, adoption and locks excluding actual condition waits. Intrinsic
starts after capture. Prepare includes pulling any worker result and
getting positioned syntax. Walk runs from prepared runtime IDs through
selection forcing. Publish includes expression updates and local drops.
Other includes ordering, gaps, worker lifecycle and post-loop work.

| Trial | Acquire | Wait | Intrinsic | Prepare | Walk | Publish | Properties | Pair | Release | Other |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| serial1 | 0.0167 | 0.2230 | 0.4217 | 0.3839 | 3.6738 | 0.7014 | 1.9533 | 0.0070 | 0.2014 | 0.3987 |
| move1 | 0.0173 | 0.3302 | 0.4068 | 0.0088 | 3.6289 | 0.6985 | 1.9332 | 0.0067 | 0.2116 | 0.4153 |
| move2 | 0.0512 | 0.3876 | 1.3992 | 0.0196 | 9.0845 | 1.8769 | 5.1531 | 0.0157 | 0.7490 | 1.2814 |
| serial2 | 0.0460 | 0.2536 | 1.3830 | 1.0793 | 8.2504 | 1.7726 | 4.8368 | 0.0153 | 0.7102 | 1.2202 |
| profile1 | 0.0168 | 0.2716 | 0.4403 | 0.3917 | 3.7683 | 0.7179 | 2.0285 | 0.0066 | 0.2168 | 0.4348 |

On serial1, 0.0445 s of Other went to declarations through selection
and new-target handling, 0.3407 to reads, writes and script globals,
leaving 0.0135 outside file intervals and those passes. Serial2 had
0.1232, 1.0270 and 0.0700 s respectively. Serial1's 154 condition
waits on 54 files used 0.0009 CPU. Its per-file wall times had median
0.660 ms, p99 12.71 ms and max 78.65 ms, top 20 totaling 0.739 s.
Worker jobs had median 0.508 ms, p99 9.89 ms and max 41.33 ms.

The two workers supplied all but file zero on each traced trial.
Parse CPU includes job setup, capture CPU includes token positions.
Extra is the post-capture hook. Ready ends on reacquiring the lock.
Job sum adds both workers' job wall intervals. Union merges overlapping
intervals. Wait overlap intersects that union with consumer condition
waits. Sleep sums worker wait intervals at the window limit across
both threads. Total CPU also includes queueing and wakeup outside jobs.

| Trial | Jobs | Parse CPU | Capture CPU | Extra CPU | Ready CPU | Job sum | Union | Wait overlap | Sleep sum | Total CPU |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| serial1 | 5318 | 2.0687 | 3.8075 | 0.0040 | 0.0038 | 5.8960 | 3.9359 | 0.2225 | 9.2580 | 5.9184 |
| move1 | 5318 | 2.0375 | 3.7586 | 0.3651 | 0.0046 | 6.1765 | 3.9921 | 0.3296 | 8.2977 | 6.1985 |
| move2 | 5318 | 3.4401 | 7.0675 | 1.2149 | 0.0114 | 11.7581 | 8.0006 | 0.3870 | 25.6886 | 11.8210 |
| serial2 | 5318 | 3.3080 | 6.7752 | 0.0091 | 0.0085 | 10.1295 | 7.1205 | 0.2531 | 26.5393 | 10.1881 |
| profile1 | 5318 | 2.1627 | 3.9589 | 0.0039 | 0.0041 | 6.1431 | 4.0568 | 0.2710 | 9.5634 | 6.1698 |

For example, serial1 had both workers in jobs for 5.8960 − 3.9359 =
1.9601 s. Some worker was in a job for 3.7134 s outside consumer
condition waits. These are overlapping wall intervals, including any
off-CPU time. Window sleep often comes too late to help a blocked
reader. None of the worker columns adds to the response wall time.

## Where a file can separate

The earlier numbers price different things. [V7g](value-flow-fact-time-evidence.md)
overlapped parsing. V7i already moved token positions into capture and saved
about two seconds then. [T30-0](value-flow-t30-study.md) attributed 4.57 s
to stacks **containing** `Facts::file` (4.09 s outside its key samples).
That includes the functions it calls. It never measured recording those
calls or executing them again. The supplied tsz comparison at `0b4641a`
shows independent file results reduced by index, including ordered
re-export decisions. Here the result of a graph operation often determines
the very next input.

Paths below start at `src/project/semantic/` except where indicated.

* `value_flow.rs::search` selects first, handles refusals, releases the
  selected syntax, then populates private state. `value_flow/facts.rs`
  (`populate`, lines 1158–1295) takes the selected name's denotation and
  symbols, sorts searched files by display name, checks control even on
  JSON, and sends only code to `Source::parse_ahead`. JSON gets origins
  through its own module operations. A worker must receive the same
  selection context if it prepares selection-dependent operations.
* `source.rs` (`Tree::build`, `CapturedSyntax::capture`, `Positions::of`)
  already parses, computes parents and attachments, and records start
  and end positions at final token spans on the workers. Missing entries
  and local builds compute positions on read. `intrinsic_reads` first
  takes syntax. Its candidate walk, access kind, receiver checks and
  `binding/retained.rs::library_global_at` use the tree and immutable
  resolved occurrences, declarations and library provenance. Spelling
  and well-known-name tests can in principle travel too. They need the
  same Source operations and exact errors. An unrepresentable intrinsic
  key falls through to ordinary handling.
* In `file` (2946–7820) erasure inherits parent state. Runtime order and
  delete targets are local. After that, the first surviving use of each
  intrinsic allocates the shared symbol, includes it and records its key.
  `value!` allocates an expression slot only on demand. Classes precede
  functions, constructors reuse class identity, receiver and prototype
  slots feed later operations, function indices and thrown slots feed
  handlers, and the handler map feeds the transfer walk. The same file
  can ask twice for a slot. An identifier may reuse a binding first
  created in another file, including by an earlier use of a later
  declaration. Namespace and alias objects also have first-use effects.
  A selected span forces the last matching runtime node's slot. The
  final forward pass inserts **or removes** the expression entry by
  span. Denotation matching, declared members and later root construction
  (including return and overload roots) must see those exact choices.
* `properties` (1482–1968) consumes the file's queues before release.
  Name decoding, syntax classification and many operand relationships
  can be prepared. Effective and runtime names differ even for fixed
  keys (`source/property_names.rs`, signed zero, BigInt and identifier
  escaping). Keep private declaration lookup, exact spelling failures
  and the distinct dynamic, unknown, exclusion and deletion cases in
  their original positions. Reverse mappings and computed names consume
  expression slots. Resolution can emit immediately. Collision checks
  use resolved groups, accumulated class receivers and allocation kinds.
  Definition and accessor decisions return properties and storage,
  and operand and membership maps depend on property indices.
  `pair_accessors` compares effective names in pair order (dynamic
  doesn't pair, unrepresentable can pair conservatively), then adds
  edges. Spell the second only with the first error precedence intact.
* `value_flow/graph.rs` owns node and storage identity, step and key
  interning, definition collisions and inclusion. `link` checks for an
  existing edge, handles terminal destinations and propagates existing
  source values immediately. Replaying only final edges loses decisions
  made between insertions. Preserve ID order, first witnesses, cap
  admission, events and all returned IDs or branches. Even local symbolic
  references would need ordered resolution and conditional operations.
  After the join, declarations, namespace preparation, defaults and
  namespace completion, denoted selection, `new.target`, sorted unresolved
  reads, external writes and script globals still need the whole pass.

### Failure and lifetime contract

`src/analysis/ahead.rs` starts up to two parsing workers, leaving a
processor for the consumer when possible. A worker claims the next
index strictly below `next + 8`. A matching take advances `next`
**before** waiting, so the current item plus eight successors can be live.
A non-next access doesn't advance. Even a cached capture calls take.
If nobody started the item, the consumer claims it. Failed spawns reduce
capacity. An item's quiet caught panic is distinct from unclaimed work,
but both are redone locally. An actual input failure stays a failure.

`Built::adopt` compares entry depth and checks the request. It accepts
a matching tree or input failure, meets a matching depth stop on the
request, and rebuilds on changed depth, stopped request or worker
supersession. Detached controls copy limits, depth and supersession and
also see pass closure. A future split must buffer speculative outcomes by
file **and operation**, preserve checks and first errors on the consumer,
and keep later stops from winning. Don't meet a speculative depth failure
early. Keep bounded polling in new walks, including wide lists. The
process watchdog still owns wall and memory failure. Close and join
workers on success, failure or unwind, including thread-local destruction.
Drop unused results. Preserve `release_syntax` after each file and retain
no borrowed tree references in facts.

## What is in the walk

The extra serial trial (`profile1`) ran under `perf record` from before
service startup until stop. DWARF, 32 KiB stacks, 601 Hz software
`cpu-clock:u`, monotonic timestamps. Filter to the service and the
client launch through last byte, then use the thread that logged
`populate` and the preceding marker on that thread. The recording spans load through teardown and has
31,295 samples. 21,669 fall in the response interval,
17,948 on the answer thread, 3,666 on Ahead workers and 55 elsewhere.
Another 1,240 fall between the last byte and the 10 s sample.
No losses reported by perf. `unfold.py` uses the executable mapping,
sample IP and DWARF callers from `perf script --no-inline`, expanding
inline frames with `addr2line -afiC`. No LBR reconstruction.

Of the answer samples, 4,557 land in populate, 13,344 in solve, 43 in
search, three in selection and one in trim. Each elapsed tenth of
populate has 435–472 samples and of solve 1,301–1,355. All populate
stacks and all but three solve stacks contain the outer search routine.
User samples exclude kernel work and don't price waits. They locate
work within the timers. They aren't elapsed or CPU seconds.

Disjoint breakdown of three mixed regions on that thread. Walk starts
after erasure and delete targets and stops before publishing expressions.
Properties here includes pairing. Each column sums to its sampled total.

| First matching rule in `classify.py` | Walk | Publish expressions | Properties |
| --- | ---: | ---: | ---: |
| Read prior calls for `super` | 156 | 0 | 0 |
| Graph mutation path | 591 | 0 | 664 |
| Reference insertion site | 43 | 0 | 0 |
| Binding lookup and possible creation | 152 | 0 | 0 |
| Other graph modules | 83 | 0 | 36 |
| Syntax, source and immutable input helpers | 548 | 158 | 214 |
| Mixed or unassigned | 592 | 259 | 199 |
| Timer | 4 | 2 | 5 |
| Total | 2,169 | 419 | 1,118 |

The first and third rules match instrumented `facts.rs` lines 4595
and 6422 in a stack. Mutation paths include callers such as `Graph::node`,
`edge`, `define_key` and `definite`, including their own internal probes.
The other graph bucket includes helpers like constructing a site.
The local bucket matches the innermost project frame after those tests,
including AST, lexer, Source, binder, JSX and selected syntax predicates.
A helper may depend on a question asked by the writer. A Source lookup
can use a mutable cache. Moving even this bucket intact is optimistic.
The mixed row includes direct map accesses, control, allocation, drops
and instructions without a precise line. For example, 124 and 108
expression samples land on the final insert and remove respectively.
Position tables don't eliminate `Ast::token_span`. It still appears on
160 expression stacks and 297 populate stacks overall, overlapping
the table.

## Scale of an ordered reduction

All instrumented warm runs have the same file order and per-file
counts (`proof.py`). There are 5,712,956 runtime nodes, 440,163 erased
nodes, 329 distinct delete targets and 2,785,490 lazy expression slots.
44 intrinsic candidates yield 42 reads and just three shared symbols.
Of 1,279,938 calls to `binding` during `file`, 248,782 return IDs below
the file's starting node count. This is a direct count of prior-file
reuse. There are 209,383 distinct binding entries by the end of the
loop. Recording a binding per use would require resolution on replay.

| Stage | New nodes | New retained edges | Property records |
| --- | ---: | ---: | ---: |
| File through expression publication | 3,979,876 | 1,328,492 | 2,018 |
| Properties | 443,622 | 443,622 | 480,858 |
| Pairing | 0 | 0 | 0 |
| Post-loop | 180,184 | 180,495 | 0 |

The counts are deltas of dense tables. They exclude suppressed edges,
reads and branches. A synthetic transport test takes one 32-byte record
per runtime node, new loop node, retained loop edge, loop property and
binding call. Some actions could combine. Real descriptors, sites, key
text, errors, dependent operations and rejected adds could cost much
more. This is a size scenario, not an encoding or minimum.

* 13,671,382 records, 437,484,224 bytes over the pass. Median 1,255
  per file, p99 21,664, max 86,542. Largest consecutive nine total
  164,678 (5,269,696 bytes). Add up to 8 bytes per node for one
  temporary ID vector, plus allocation overhead. The trees are
  already held and are outside these incremental figures.
* `transport.cpp` feeds these actual file sizes through two producers,
  an eight-item window and an ordered reader. Allocate and fill fixed
  records by kind, move the buffer, dispatch and translate synthetic
  local indices through a dense vector, checksum and free. Five runs
  (`transport.log`) took 30.3–33.4 ms elapsed, 38.8–45.1 ms summed
  producer CPU and 25.4–26.9 ms consumer CPU, with 4,992,192–5,145,632
  payload bytes live. These overlap. The checksum agreed across runs.
  Grouped tags, sequential references, no parsing, graph, name payloads
  or random shared lookups make this a cheap transport calibration.
  Real serial graph application remains in the writer times below.

## Narrow experiment

One disposable build, two modes. Serial extracts the original production
erasure pass and delete-target discovery into a function at the same
point in the walk. Move calls that same function after successful worker
capture, moving the runtime vector, erasure map and target set with the
tree through adoption. The caller takes them out after intrinsic reads
and before positioned access. If absent, compute them locally. No extra
graph writer, queue or deep copy. Existing graph application, expression
publication and destruction stay on the consumer.

* Serial1 prices just that function at 0.3802 s wall, 0.3776 CPU.
  Move1 pays 0.3651 CPU on workers between attached and built
  (the corresponding serial boundary costs 0.0040 CPU). Consumer
  preparation including fallback falls to 0.0051 wall. Pull through
  preparation entry, including moving the containers, costs 0.0037 s
  in both. Built through ready takes 0.004–0.005 summed wall.
  This includes lock acquisition and excludes final insertion.
  The rest of handoff is included in worker residuals and consumer
  acquisition. Wait rises by 0.1073 s. Collection falls 0.3235 s.
* Serial2 prices the function at 1.0720 s wall, 1.0673 CPU.
  Move2 pays 1.2149 worker CPU and 0.0112 s consumer wall for that
  step. Wait rises 0.1340 s. The remaining walk through expressions
  alone rises from 8.2504 to 9.0845 s before publication. Collection
  rises 0.4509 s. Measured serial preparation is the gross opportunity
  with everything else fixed. It doesn't price cache and allocation
  changes.
* Estimate backing storage at handoff using reported capacities,
  8 bytes per vector element, 17 per erased-map bucket and 9 per
  set bucket (padded entry plus control byte, next power of two above
  nonzero usable capacity). 78,826,940 bytes over all files,
  593,956 max for one file. Charging the final buffers from start of
  preparation through return from `file` gives 971,812 peak in both
  Move trials. Even the largest consecutive nine total 1,029,316.
  This counts the consumer's current file too. It excludes table
  tails, metadata, growth transients, later write-only set growth and
  allocator effects. RSS covers the process.

The prototype measures successful paths only. The worker still has
the consumer's coarse 65,536-node erasure check and no new check in
the delete scan. The scratch hook puts a preparation stop in
`Unbuilt::Failed` instead of retaining a separate preparation outcome. It also skips original consumer checks on a hit and
omits the test-only eager allocation branch. These shortcuts are
unsuitable for production. Keep speculative stops distinct, preserve
the original checks and precedence, and poll both walks promptly
on workers. The digest on this root cannot prove those cases.

**Proposed cancellation test for worker erasure (not run here).** Give
a later file a non-ambient namespace starting with `export { Outer }`
followed by thousands of unrelated type aliases. Declare `Outer` only
at file scope. One `erasure` call (`value_flow/facts.rs:110`) invokes
`module_instance_state`. In `binding/instances.rs`, `Frame::export`
drives `Lookup::advance` through the entire statement list. The local
miss triggers `enclosing_containers`, which walks the whole file.
Neither traversal polls `Control`, so even checking every outer node
would leave both uninterrupted. In separate runs, fail an earlier file
while the worker is inside each traversal. Verify the worker stops
within a bounded number of steps, joins before return and leaves the
earlier failure unchanged.

Before any implementation could ship, compare per-operation order,
IDs, first uses, queue and cap decisions, all six roots' bytes and
both digest stages, token differential and oracle. Exercise both
directions, return roots, equal spans, erased and ambient selections,
shadowed symbols, cross-file uses before definitions, JSON, merged
namespaces, private and computed collisions and exact-name failures.
Race earlier input errors against later errors, cancellation and
worker panics. Test zero, one and two workers, no start, local and
cached trees, changed depth, immediately below, at and above limits,
long shallow lists, stop while waiting, shutdown and unwind. Verify
release and subsequent requests under the same watchdog and RSS limits.

## How much could replay remove?

### A ceiling conditional on unchanged work

`bound.py` uses thread CPU, separately from the simulation below.
Let Wᵢ be CPU seconds from worker job start through capture plus
consumer CPU from the intrinsic scan through syntax release for file i.
Ignore take, local parsing, publication of worker results, queue costs,
worker startup and shutdown. Assume these retained costs are fixed,
one CPU second per second per thread, no new work, and allow the entire
file to move. If a worker can do the same work faster, eliminate it,
or split one file across cores this ceiling need not hold.

Let tⱼ be the earliest consumer take of file j, starting at zero with
tₙ the end. Use zero-based indices. The first eight jobs can start at
zero. For each j take the largest of

* tⱼ itself,
* tₘ + Wⱼ where m = max(0, j − 8), since file j can't start before
  that take and its own stages run in sequence,
* the sum of W₀ through Wⱼ divided by three, and
* for every i with i + 8 ≤ j, tᵢ plus the sum of W[i + 8] through W[j]
  divided by three. None of those files could have started before tᵢ.

Use this as tⱼ₊₁. This relaxation ignores even the need for a writer,
and allows perfect balancing where those constraints permit. Compare
with summed file wall time. The small gaps between files and the
global tail are held fixed. The `free` rows in `bounds` use this rule.

| Trace | File wall s | W CPU s | W/3 s | Window floor s | Gain at most s |
| --- | ---: | ---: | ---: | ---: | ---: |
| serial1 | 7.582 | 13.198 | 4.399 | 4.768 | 2.815 |
| serial2 | 18.347 | 28.101 | 9.367 | 10.386 | 7.961 |
| profile1 | 7.858 | 13.678 | 4.559 | 4.969 | 2.890 |

Even assigning the remaining gaps to the saving (under 0.015 s on
serial1 and profile1) leaves the two faster ceilings below 3 s. This
doesn't rule out three seconds on serial2, where **solve alone** took
58.790 s. All bounds are on these traces, subject to timer costs,
fixed CPU demand and the stated dependency model.

### Replaying observed file durations

`simulate.py` keeps each file's measured **wall** duration on its
original path, exclusive of traced consumer condition waits. Use job
through ready as worker service time P. For a local build charge
begin through scan as P and remove that interval from consumer work B.
Keep the other takeover overhead in B. For file i, the earlier free
worker starts at max(its availability, take of i − 8), zero window
constraint for the first eight. Advance take before waiting. If both
workers are still occupied at take the consumer does P + B itself.
For work X moved from B to a worker and R records, readiness follows
P + rate × X + build × R. The reader starts application at the later
of readiness and take, and spends B − X + apply × R. File release is
included. Compare with observed summed begin-to-end intervals.
No artificial sleep, extra threads or transfer between requests.

* Narrow takes the measured erasure and delete pass. Both takes it
  and the intrinsic scan through spelling. Give these zero added costs.
* Helper takes both plus the local sample fractions of each file's
  walk, expression and property durations (548/2169, 158/419 and
  214/1118). Plus also gives away all mixed and other graph samples
  in walk and properties (1,223/2169 and 449/1118 total). It still
  leaves expression updates with the writer.
* These fractions are scenarios. They assume CPU sample mix transfers
  to elapsed work in each interval and every file has the same mix.
  In particular a long graph rehash may get spurious parallel credit.
  Model times include no feedback on cache, memory bandwidth, allocator,
  frequency or solver speed. Normal rate is 1. Zero assumes free transport. Cal uses 3.2/1.9 ns
  build/apply per record from the cheap transport medians. Mid uses
  8/4 ns as sensitivity. Slow uses rate 1.2 and 16/12 ns. Fast uses
  rate 0.8 and free transport. Neither the rates nor these extra
  costs were demonstrated by a full collector.

First six numerical columns use serial1. The last two repeat the
saving calculation with the other traces. Times in seconds. Worker
is summed demand. File elapsed is writer plus wait.

| Case | Moved X | Worker | Writer | Wait | File elapsed | Saved serial1 | Saved serial2 | Saved profile1 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Control | 0.000 | 5.899 | 7.356 | 0.226 | 7.582 | 0.000 | 0.003 | 0.000 |
| Narrow | 0.380 | 6.280 | 6.976 | 0.296 | 7.272 | 0.310 | 0.884 | 0.308 |
| Both | 0.802 | 6.701 | 6.554 | 0.374 | 6.928 | 0.654 | 2.085 | 0.661 |
| Helper zero | 2.370 | 8.269 | 4.986 | 0.951 | 5.937 | 1.645 | 4.717 | 1.655 |
| Helper cal | 2.370 | 8.313 | 5.012 | 0.956 | 5.968 | 1.615 | 4.687 | 1.625 |
| Helper mid | 2.370 | 8.379 | 5.041 | 0.965 | 6.006 | 1.576 | 4.649 | 1.586 |
| Helper slow | 2.370 | 8.962 | 5.150 | 1.104 | 6.254 | 1.328 | 4.208 | 1.334 |
| Helper fast | 2.370 | 7.795 | 4.986 | 0.821 | 5.807 | 1.776 | 5.013 | 1.792 |
| Plus zero | 3.925 | 9.824 | 3.431 | 2.324 | 5.755 | 1.827 | 5.760 | 1.874 |
| Plus cal | 3.925 | 9.868 | 3.457 | 2.327 | 5.783 | 1.799 | 5.731 | 1.845 |
| Plus mid | 3.925 | 9.934 | 3.485 | 2.337 | 5.823 | 1.759 | 5.692 | 1.806 |
| Plus slow | 3.925 | 10.828 | 3.595 | 2.679 | 6.274 | 1.308 | 4.716 | 1.344 |
| Plus fast | 3.925 | 9.039 | 3.431 | 1.966 | 5.397 | 2.185 | 6.599 | 2.242 |

The control is within 3 ms on all three traces. The model starts
workers immediately and gives ties to workers. They claim all jobs,
where the real reader claimed the first. The control uses measured
durations and checks the schedule arithmetic only. Narrow predicts
0.310 and 0.884 s, against observed collection changes of +0.323 and
−0.451 s saved. The second miss alone exceeds a second. The modeled
savings have no demonstrated positive lower bound.

On serial1 moving 3.925 s in Plus mid leaves 3.485 s applying and
doing the remaining file work. Waiting rises to 2.337 s. Even with
free transport, giving both workers the entire walk and properties
as well as erasure and intrinsics (`both1.0`, deliberately impossible)
saves just 1.117 s. In the equal-fraction 20 to 100% sweep with
free transport, serial1 peaks at 1.826 s among the five grid points.
Work finishes unevenly and can't be borrowed arbitrarily far ahead.
The larger modeled gains on serial2 reflect much higher cost per
operation. They don't establish a repeatable saving at the target.

## Reproduction and checks

Receipts are in this worktree under `.cc/temp/t30-8/`. Relative paths
below start there. Keep these receipts and use a **new sibling directory**
for reruns. The scratch build stamps a fresh service identity.

1. At repository root check `git log -1 --format='%H %T'` for
   `d6c305a404388af002261b6451beea747a47c456` and
   `4486545586e8f3ac02e60eb3307b69262eca533c`. Run `sha256sum -c` on
   `.cc/temp/perf-investigation/t30-8-source.sha256` (1,010 entries,
   manifest SHA-256 `d0189344b55949a9224f7e789903a699bc47c6330575111c3a46f1067f635bac`)
   and the adjacent `t30-7-accepted-release-tsparse.sha256`.
   See `check` and `machine`, including disk checks, toolchain, corpus
   status and hashes of external inputs. `../perf-investigation/t30-8-tsz.md`
   is the supplied tsz review.
2. To audit in place run `sha256sum -c --quiet delivery.sha256` and
   `python3 proof.py`. For a fresh measurement copy the scripts,
   `trace.rs`, `clocks.rs` and `transport.cpp` into the new directory.
   Save the source and release verification output as `check`.
   Create `runs` and `scratch`. From the new directory run
   `git -C ../../.. archive HEAD src vendor Cargo.toml Cargo.lock build.rs .cargo benches | tar -xC scratch`.
   Check the source manifest again inside scratch. Run
   `bash build.sh >build.log 2>&1` (check space first). This uses
   `inject.py`, writing only in scratch, normal optimized thin LTO,
   line tables and `solution-digest`. Inspect `scratch.diff` plus the
   added `trace.rs`. `scratch.sha256` covers the inputs.
3. Run `bash measure.sh >measure.log 2>&1`. `common.py` is from T30-7.
   `runner.py` verifies the frozen revision
   `aa484f422f00dfb64967d2008fac3c4f9a92538e`, the extra configuration,
   all selected sources and the request manifest
   `5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`.
   Working directory is `../command-center-aa484f4-corpus`. The warm
   client uses `--value-flow --project tsconfig.native-corpus.json --at src/lib/git/client.ts:58:14 --sinks --json --limit all`.
   Direct identity checks add `--direct` before `--json` and set
   `TSPARSE_VALUE_FLOW_DIGEST=1`. They run together before measurements.
   The service trials have that variable absent.
4. Each `runs/<trial>/receipt.json` includes argv, binary, inputs,
   monotonic timestamps in ns, ticks, machine snapshots, memory, exit
   and hash. Compare `answer.json` byte for byte and exit against
   `../perf-investigation/post-t30-7-module-const/{stdout.json,request.json}`.
   **All nine** matched exit 1, partial, 36 results, 228 unknowns,
   146,827 bytes, SHA-256
   `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea`.
   `runs/digest-{serial,move}/stderr` both match
   `../t30-7/runs/digest-module-const-after/stderr` at **after solve**
   and **at request end**, excluding only the trailing seconds.
   Both stages have all `aa6a3dedb413c669`, nodes `ac0088913fbac44d`,
   edges `fe518f7dc54a7e8f`, values `f5f8ecb5158bc2d8`, search
   `f1925c6dd8d90a4c`, with 7,843,584 nodes, 18,553,812 edges,
   26,824,175 entries, 7,589 full slots and 3,353,358 steps.
5. Run `python3 data.py serial1 move1 move2 serial2 profile1`,
   `python3 table.py`, `python3 unfold.py` then `python3 classify.py`.
   `runs/profile/perf.data` is the raw recording. `dump` is a cache
   for that recording only. Thread logs in each service's `events/<tid>`
   have monotonic ns, thread CPU ns, event name and integers from
   `scratch.diff`. Run `python3 simulate.py serial1 serial2 profile1`
   to produce `rows`, then `bash calibrate.sh` and
   `python3 bound.py serial1 serial2 profile1`. See `timing.log`,
   `tables`, `summary`, `model.log`, `transport.log`, `bounds`
   and `proof.log`. For the marker loop use `rustc -O --edition=2024 clocks.rs`,
   create `clocklogs` and run `T8_LOG=$PWD/clocklogs ./clocks` three times.
