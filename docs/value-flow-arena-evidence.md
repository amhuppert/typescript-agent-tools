# Value flow V7k: free arena memory given back after fact collection

Increment V7k of `docs/flow-plan.md`, scheduled by the user on 2026-11-30
after V7 and before V8, recorded on 2026-12-01 on the Linux machine named in
`docs/capability-f-handoff.md` (Intel Core i9-9980HK, 16 logical
processors, 62 GB, Linux 6.8, glibc 2.39, rustc 1.97.1, a desktop with a
background load of 2.5 to 3.6 and a processor that throttles; wall times
below are reported but not judged).

The goal was a lower peak for a value-flow request on Linux, with every
answer unchanged. The result: one `malloc_trim(0)` after fact collection
lowers `module-const`'s peak by 625 and 573 MB in two alternating pairs
against V7's release, and on the final source every corpus root gives V7's
answer byte for byte and peaks 391 to 607 MB lower than V7's release in the
same session, with no instruction cost beyond V7's own run-to-run spread.

## Cause

On this machine every corpus root peaked at 7,146 to 7,362 MB resident,
against 5,882 to 6,092 MB on the old Mac for the same answers, and
`MALLOC_ARENA_MAX=1` lowered `module-const` to 6,401 MB with the same
answer (`.cc/temp/perf-investigation/linux-baseline-notes.md`). The
hypothesis given to this increment was that trees built on the parse-ahead
workers are freed into their arenas. The measurements below refute it as
the main cause: the stranded memory is the state only loading used, freed
on a background thread into the arenas of the threads that loaded the
project.

### What is freed, where, and by which thread

A throwaway build (`.cc/temp/v7k/probe-src`, V7's source plus
environment-gated probes) records glibc's `malloc_info`, a copy of
`/proc/self/smaps`, `VmRSS`, a timestamp and the process's thread names at
named points. The second probe binary (`probe2-tsparse`, `6ee863e7…`) adds
two points inside the background release thread around the drop of
`retained::LoadOnly`. Receipts: `.cc/temp/v7k/probe-out/info2/`
(`points.txt` and one XML per point), summarized by
`.cc/temp/v7k/scripts/arenas.py`; the answer was byte-identical
(`6a46ff45…`).

In a `--direct` request, `ProjectSession::for_one_request` loads with
`Release::Background` (`src/project/session.rs`, `src/project/mod.rs`):
once the project is published, a thread named `tsparse-release` drops
`LoadOnly`, the linker's working state and every file's collection recipes,
which the loading thread and the capture workers allocated. Capture workers
drop each file's tree before returning its facts
(`src/project/program/capture.rs`), so no loaded tree survives into the
request, and the request's `Source` starts with no syntax. The points of
one `module-const` request, in time order:

| point | thread | time after drop start | `VmRSS` MB |
| --- | --- | --- | --- |
| drop of `LoadOnly` starts | `tsparse-release` | 0 s | 2,729 |
| request entry (`value_flow::search`) | `tsparse-semantic` | 0.16 s | 2,738 |
| drop of `LoadOnly` done | `tsparse-release` (parse-ahead workers running) | 0.74 s | 2,437 |
| fact collection done | `tsparse-semantic` (release thread gone) | 18.2 s | 4,587 |
| solving done | `tsparse-semantic` | 127.7 s | 6,828 |

The process had five large arenas when the request started: four of the
capture workers (about 300 MB each) and the loading thread's (901 MB).
glibc hands an ended thread's arena to the next new thread; in this run the
request thread took one of the capture workers' arenas, and the other four
it never allocates from. Those four, by `malloc_info` (MB):

| point | free | in use |
| --- | --- | --- |
| request entry | 236 | 1,615 |
| drop of `LoadOnly` done | 785 | 1,065 |
| fact collection done | 785 | 1,066 |
| solving done | 784 | 1,066 |

So the release thread's drop turns 549 MB of those arenas from in use to
free within 0.6 s of the request starting (it also unmaps 365 MB of large
blocks, which glibc returns at once: `VmRSS` falls 301 MB). Adding the 236 MB
those arenas already held free after loading, 785 MB is free in arenas the
request thread does not allocate from, and it stays there, unchanged, to
the end of solving. Meanwhile the request thread's own arena grows from
338 MB at the end of the drop to 1,241 MB after fact collection and
1,944 MB after solving. The arenas left for the parse-ahead workers
(and the main arena) hold 66 MB free after fact collection: each worker
keeps reusing the memory of trees the request has freed, so the trees are
not where the memory sits.

An earlier probe run (`.cc/temp/v7k/probe-out/info/`, binary `1477c7aa…`,
points at entry, after facts and after solving only) shows the same: the
request thread took a fresh arena, and the five loading arenas went from
215 MB free and 1,892 MB in use at entry to 861 MB free and 1,254 MB in use
after fact collection, unchanged after solving. Those snapshots alone show
where the free memory sits, not what was freed or by which thread; the
release-thread points above settle that.

How much of it is resident: a third probe run that called `malloc_trim(0)`
at each point (`.cc/temp/v7k/probe-out/delta/points.txt`) gave back
167 MB at entry, 514 MB after fact collection (`VmRSS` 4,436,684 →
3,934,672 kB) and 225 MB after solving. In the option runs below, the trim
after fact collection gives back 429 to 570 MB.

How long the trim takes: 112 to 130 ms in the option runs without an arena
cap (125 to 130 ms for (b), 112 to 123 ms for (b′), whose trim at entry
leaves less), and 151 ms in the probe run, which ran beside another probe;
19 to 46 ms with an arena cap, which leaves less to give back. So 110 to
150 ms.

The release thread is not ordered with the request: it finished 0.6 s
after the request started here, against about 18 s of fact collection, so
the trim after fact collection meets the dropped state already free. If
loading's state were ever still being dropped then, the trim would give
back less and change no answer.

In the service, `ProjectSession::new` keeps a reuse cache
(`program::Reuse`) holding the captured files' facts, which by our reading
of the code the collection recipes share, so dropping `LoadOnly` frees
less there; this is consistent with the smaller service saving measured
below (peak 332 MB lower, settled 247 MB lower, against 625 and 573 MB
within the two `--direct` pairs).

tsz (GitHub `tsz-org/tsz`; no local clone exists on this machine) replaces
the allocator: its CLI binaries set `mimalloc::MiMalloc` as the
`#[global_allocator]`. A different allocator crate is out of scope here.

## Options measured

All on `module-const`, each a run of the first probe binary (`1477c7aa…`,
the same source for every option) with the remedy selected by an
environment variable, one run at a time; `V7` is V7's accepted release
(`v7-accepted-release-tsparse`, `9f7bbe4f…`). Every answer was
byte-identical (stdout sha256 `6a46ff45…`). Two passes where two figures
are shown. Kernel instructions are total minus user-mode, from each run's
`perf.txt`. Receipts: `.cc/temp/v7k/candidates-p1.txt`,
`candidates-p2.txt`, and `.cc/temp/perf-investigation/v7k-p{1,2}-*/`.

| option | peak RSS MB | total G | user-mode G | kernel G | user s | sys s |
| --- | --- | --- | --- | --- | --- | --- |
| V7 release | 7,347 / 7,149 | 338.9 / 338.7 | 321.8 / 321.8 | 17.07 / 16.92 | 105.8 / 108.6 | 6.0 / 6.0 |
| same source, no remedy | 7,130 / 7,221 | 338.8 / 338.6 | 321.7 / 321.8 | 17.09 / 16.88 | 112.6 / 104.5 | 6.5 / 5.9 |
| (b) `malloc_trim(0)` after fact collection | 6,659 / 6,622 | 338.8 / 338.9 | 321.7 / 321.7 | 17.10 / 17.22 | 110.3 / 111.6 | 6.5 / 6.6 |
| (b′) trims at request entry and after facts | 6,724 / 6,595 | 338.9 / 338.9 | 321.7 / 321.7 | 17.19 / 17.24 | 106.8 / 112.9 | 6.4 / 6.6 |
| (a) `mallopt(M_ARENA_MAX, 1)` | 6,405 | 347.5 | 320.7 | 26.74 | 121.7 | 12.3 |
| (a) `M_ARENA_MAX` 2 | 6,611 / 6,604 | 340.1 / 340.5 | 320.8 / 320.7 | 19.29 / 19.76 | 112.8 / 116.6 | 7.6 / 8.2 |
| (a) `M_ARENA_MAX` 4 | 6,732 | 339.8 | 321.9 | 17.89 | 112.5 | 6.9 |
| `M_ARENA_MAX` 2 and (b) | 6,414 | 340.8 | 320.9 | 19.84 | 115.8 | 7.7 |
| `M_ARENA_MAX` 4 and (b) | 6,565 | 337.8 | 320.7 | 17.12 | 113.2 | 6.5 |

Against the uncapped runs' 16.9 to 17.1 G of kernel instructions, an arena
cap of 1 adds 9.7 to 9.9 G, a cap of 2 adds 2.2 to 3.0 G (with or without
the trim), a cap of 4 alone adds 0.8 to 1.0 G, and a cap of 4 with the trim
adds 0.0 to 0.2 G. Caps of 1 and 2 also retire about 1.0 G fewer user-mode
instructions, so their totals rise by 1.3 to 2.2 G (cap 2) and 8.7 to 8.9 G
(cap 1, over the increment's 342 G stop line). A cap makes the threads
share arenas, so the request reuses the freed memory, but they contend for
the arena locks, which is where the kernel instructions come from. The trim
alone adds 0.0 to 0.3 G of kernel instructions, within the uncapped runs'
own spread, and leaves thread allocation unchanged.

The service's resident memory 30 s after one `module-const` value-flow
request (flat from 0 to 30 s; `.cc/temp/v7k/scripts/service-settled.sh`,
receipts `.cc/temp/v7k/service-*.txt`): V7 4,172 MB; trim after facts
3,946 MB; trims after facts and after solving 3,714 MB.

## The owner's choice

Recorded word for word (answer `b98a7e4a`):

> (b) alone: one malloc_trim(0) after Facts::collect, in one owner that does
> nothing outside Linux glibc. Do not add an arena cap. Reasons: it takes
> 470-700 MB off the peak at no instruction cost and leaves thread allocation
> unchanged; the caps' extra 100-200 MB cost instructions and change every
> operation.
>
> Notes: record the measured trim time (110-150 ms) in the evidence.
> malloc_trim's return value is not an error; the doc comment says so. The
> service's settled RSS (V7 4,172 MB; with this trim 3,946 MB) stays above
> the charter's 2,471,798,784-byte ceiling: report it in the evidence and
> record it in the plan as an obligation for C-V1/V8 (a trim after a served
> request, measured for its per-request latency, off the reply path), not
> for this increment. Proceed with t3 and t4 as the brief says.

The choice was made on the options table above; the review's correction of
the cause (load-only state, not parse-ahead trees) leaves the placement
unchanged, since the trim after fact collection finds that state freed.

## The change

- `src/allocator.rs`, new: the one owner of what the program asks of the C
  allocator beyond allocating and freeing. `release_free_memory` calls
  glibc's `malloc_trim(0)` under `cfg(all(target_os = "linux", target_env =
  "gnu"))` and does nothing elsewhere, so macOS is unchanged by
  construction. Its doc comment names the glibc behavior (a block returns
  to the arena that allocated it; free memory inside an arena goes back
  only on request), what a value-flow request leaves in other threads'
  arenas, and that `malloc_trim`'s result, 1 or 0, says only whether memory
  was released and is not a failure.
- `src/project/semantic/value_flow.rs`: `search` calls it once, after
  `Facts::collect` and before `solve`.
- No solver, fact, search, graph or answer change; no allocator crate; the
  watchdog and its defaults are unchanged.

## Tests

- `allocator::tests::memory_freed_in_another_threads_arena_is_given_back`
  (Linux with glibc): in a process of its own (the test starts its own
  binary again, since other tests allocate concurrently), a thread allocates
  256 Ki blocks of 1,000 bytes, the test thread frees all but every 64th,
  and `release_free_memory` must give back more than half of the 258 MB
  freed. With the call: 270 → 27 MB resident. With the `malloc_trim` call
  removed it fails: "released 0 of 258048000 freed bytes (resident
  270209024 -> 270278656)" (`.cc/temp/v7k/fail-demo.txt`).
- `parse_ahead_tests::a_request_gives_back_free_memory_between_collecting_facts_and_solving`
  (all platforms): a value-flow request on two parse-ahead workers calls the
  owner exactly once, has called it once when the solver starts (a
  test-only observation, `allocator::tests::solving`, at the entry of
  `value_flow::solve::solve` itself, so it records the real solver call
  whatever the order of the statements in `search`), and gives the answer
  of a request on no workers; a request that fails during fact collection
  (an unparsable file) never starts solving and calls it zero times. Shown
  to fail (`.cc/temp/v7k/fail-demo-3.txt`) with the `solve` call moved above
  the trim ("released before solving started", `Some(0)` against
  `Some(1)`) and with the trim removed ("released once", 0 against 1). An
  earlier version recorded the observation in `search` just before the
  `solve` call, which moving only the `solve` call would have passed
  (review round 2).

Each failure was shown on a temporary edit, then reverted.

## Final measurement

### First pass (binary `57361340…`)

Release built before the review's corrections (`0cd8016` plus
`.cc/temp/v7k/final-source.diff` and the new file
`.cc/temp/v7k/final-allocator.rs`; hashes in `.cc/temp/v7k/bin/hashes.txt`),
measured with the owner's `quiet-measure.sh` (receipt
`.cc/temp/perf-investigation/v7k-final-quiet.txt`); the machine never fell
below a one-minute load of 2.5 and throttled throughout.

`module-const` in alternating pairs against V7's release (every answer
`6a46ff45…`):

| run | total G | user-mode G | real s | user s | sys s | peak MB |
| --- | --- | --- | --- | --- | --- | --- |
| pair 1, V7 | 338.7 | 321.8 | 90.42 | 105.34 | 6.05 | 7,259 |
| pair 1, V7k | 338.8 | 321.8 | 89.90 | 104.90 | 5.91 | 6,634 |
| pair 2, V7k | 338.9 | 321.8 | 91.48 | 106.74 | 5.93 | 6,626 |
| pair 2, V7 | 338.6 | 321.7 | 90.03 | 105.52 | 6.23 | 7,199 |

Within each pair the peak is 625 MB (pair 1) and 573 MB (pair 2) lower, at
0.1 G and 0.3 G more total instructions, within V7's own spread (338.6 to
338.9 G in this session).

The six roots once, with the limits `post-accept-corpus.sh` sets, all
`SAME as recorded` by its comparison (sorted result and unknown locations,
outcome and error, which does not compare full bytes):

| root | total G | user-mode G | user s | real s | peak MB |
| --- | --- | --- | --- | --- | --- |
| observe-target | 338.7 | 321.6 | 110.91 | 91.81 | 6,621 |
| gateway-returns | 338.5 | 321.6 | 111.95 | 92.97 | 6,483 |
| predicate-mode | 339.0 | 321.6 | 112.64 | 93.50 | 6,668 |
| factory-deps | 338.7 | 321.6 | 112.21 | 93.70 | 6,635 |
| class-returns | 338.9 | 321.8 | 111.32 | 93.03 | 6,624 |
| module-const | 339.1 | 321.8 | 111.30 | 92.89 | 6,630 |

### Final source, full bytes (binary `cb434ea3…`)

The review's corrections changed only comments and test-only code. The
build embeds a timestamp (`build.rs`, `TSPARSE_SERVICE_BUILD`), so no two
builds share a hash, and the rebuilt binary was measured again: each root
on V7's release and then on the final binary, one run at a time with the
same limits, keeping each full stdout (receipt `.cc/temp/v7k/bytes.txt`,
outputs `.cc/temp/v7k/bytes/`, script `.cc/temp/v7k/scripts/bytes.sh`).
Every root's stdout is byte-identical to V7's:

| root | stdout bytes, sha256 | V7 total / user-mode G | final total / user-mode G | V7 peak MB | final peak MB |
| --- | --- | --- | --- | --- | --- |
| observe-target | 2,140, `f919c43b…` | 338.5 / 321.6 | 338.8 / 321.6 | 7,125 | 6,734 |
| gateway-returns | 4,259, `a3bd3a9f…` | 338.4 / 321.6 | 338.7 / 321.6 | 7,171 | 6,621 |
| predicate-mode | 1,041, `2ce901f7…` | 338.4 / 321.6 | 338.7 / 321.7 | 7,193 | 6,609 |
| factory-deps | 2,804, `b4d7af52…` | 338.5 / 321.7 | 338.7 / 321.6 | 7,120 | 6,630 |
| class-returns | 120,556, `18d6b8be…` | 338.8 / 321.8 | 338.8 / 321.7 | 7,156 | 6,625 |
| module-const | 146,827, `6a46ff45…` | 338.8 / 321.8 | 338.8 / 321.7 | 7,251 | 6,644 |

User time 104.2 to 108.1 s for the final binary against 105.6 to 111.6 s
for V7. Every root is under the 342 G stop line and the 7.9 GB limit, and
every peak is lower than V7's, by 391 to 607 MB per root in this pass.

### Final source after review round 2 (binary `0733e7d0…`)

Round 2's fix moved the test-only observation into the solver's entry
(`#[cfg(test)]` lines only, plus comments), so no release code changed;
because the build stamp makes every binary unique, the release of this
final source (`.cc/temp/v7k/final4-source.diff`,
`.cc/temp/v7k/final4-allocator.rs`) was run once more on all six roots, three
at a time (a byte check, not a timing measurement), and every root's stdout
is byte-identical to V7's release outputs above (receipt
`.cc/temp/v7k/bytes3.txt`, outputs `.cc/temp/v7k/bytes3/`).

### Service

The service's resident memory 30 s after one `module-const` value-flow
request on binary `57361340…`: 3,925 MB (V7: 4,172 MB), not worse; its peak
7,035 MB against V7's 7,367 MB. It stays above the charter's
settled-footprint ceiling of 2,471,798,784 bytes; most of the rest is the
request thread's own arena, which keeps the graph's freed memory after the
request ends. A trim after a served request, measured for its per-request
latency and off the reply path, is recorded in the plan as an obligation for
V8 and C-V1.

## After a served request

(Plan V8b, 2026-12-01; revised after review rounds 1 and 2.) After a
value-flow answer, the project service's serving thread asks its release
thread (`tsparse-trim`) to give the C allocator's free memory back
(`allocator::release_free_memory`; `Answered` in `src/service/mod.rs`). It
asks as soon as the answer has been written and the connection closed, or
has failed to be. It then takes its next connection at once. The design is
in "Memory after a served request".

**Units.** Every size below is in decimal megabytes (MB, 10^6 bytes),
converted from the bytes or kB that `/proc`, `mallinfo2` and the probes
report. The first version of this section mixed MiB from a probe logger,
labeled MB, with decimal MB; the earlier figures it used are restated in
decimal MB below.

### Method

These runs used a release probe of the round-2 source (`e20510fe…`; the
probe's diff is `.cc/temp/v8b/probe3.diff`). With
`TSPARSE_PROBE_RELEASE=off` its release thread skips the allocator call, and
nothing else changes. The probe logs only, from the release thread itself,
the release's duration, its wall-clock start and end, and resident bytes
before and after; one labeled run adds `mallinfo2`. Each run used
`module-const` in its own `TSPARSE_SERVICE_DIR`, with
`TSPARSE_MAX_MEMORY_MB=14000` and `TSPARSE_QUERY_TIMEOUT_MS=600000`. The
receipts are in `.cc/temp/v8b/measure3/`.

- **Cold, single request (V7k's method,**
  `.cc/temp/v8b/scripts/cold3.py`**).** A fresh service whose first and only
  request is the value-flow query (`--at src/lib/git/client.ts:58:14 --sinks
  --json --limit all`). It reads `VmRSS` at 0, 5, 10, 20 and 30 s after the
  answer, as `.cc/temp/v7k/scripts/service-settled.sh` did. Here the service
  ran in the foreground under `perf stat`, so the instructions it retired
  over its whole life are recorded. Release on and off, two passes each,
  alternating.
- **Latency (**`.cc/temp/v8b/scripts/latency3.py`**).** A cold outline,
  warm outlines back to back and one second apart, the value-flow request,
  three warm outlines one after another from the moment the value-flow
  answer arrived, and three warm outlines two seconds later. Release on and
  off, three passes each. Every outline's wall-clock start and end are
  recorded, so its overlap with the release is known.

Every value-flow answer was byte-identical (stdout sha256 `6a46ff45…`, as in
V7k). The processor throttles, so cost is judged by instructions; wall times
are within 1.5% across these passes.

### Cold, single request

| | release on | release off |
| --- | --- | --- |
| resident at 5, 10, 20 and 30 s (flat) | **2,151 / 2,176 MB** | 3,949 / 3,921 MB |
| the release | 127 / 125 ms | — |
| service user-mode instructions, whole life | 323.26 / 323.17 G | 323.16 / 323.19 G |
| service kernel-mode instructions | 17.05 / 17.24 G | 16.46 / 16.46 G |
| value-flow client wall time | 43.0 / 43.5 s | 43.4 / 43.2 s |

- **The service settles at 2,151 to 2,176 MB** with the release: 296 to 321
  MB under the charter's settled-footprint ceiling of 2,471,798,784 bytes
  (2,472 MB). Without the release it holds 3,921 to 3,949 MB, which repeats
  V7k's 3,925 MB.
- **Cost.** The release costs no user-mode instructions (within 0.1 G of
  323.2 G) and 0.6 to 0.8 G of kernel-mode instructions, the work of giving
  1.7 GB of pages back.
- **The pass with `mallinfo2`** (below) settled at 2,165 MB with a 137 ms
  release.

### Caller latency

| | release on | release off |
| --- | --- | --- |
| value-flow client wall time | 37.53 / 38.19 / 37.37 s | 37.60 / 37.67 / 37.66 s |
| warm outline, back to back and 1 s apart | 44–74 ms | 46–70 ms |
| first warm outline, sent as the answer arrived | **126 / 130 / 120 ms** | 46 / 50 / 50 ms |
| second and third, sent right after the first | 46–49 ms | 46–48 ms |
| warm outlines 2 s later | 45–53 ms | 45–50 ms |
| the release | 107 / 106 / 122 ms | — |

- **The value-flow caller waits for nothing.** Its connection is closed
  before the release is asked for, and its wall time is unchanged.
- **Neither does any caller who arrives after the release.**
- **A caller whose request runs while the release does waits for the rest
  of it, about 75 ms.** The first outline started 2.6 to 3.0 ms after the
  release did and ended 0.5 to 26 ms after the release ended. The serving
  thread did not hold it up: it had taken the outline at once. The delay
  comes from glibc's locking. `malloc_trim` holds each arena's lock while it
  trims that arena. The arena the value-flow answering thread used, the
  largest, takes most of the 0.1 s. The new answering thread of the next
  request is given that arena from glibc's list of free arenas, and its first
  allocation waits for the lock.
- **Measured before the release thread,** the serving thread ran the
  release itself and the same caller waited the same way.
  - Inline after the answer, round 1: 124 ms.
  - Inline after a quiet second, round 2: 111 to 114 ms for a caller arriving
    then.
  - Round 2's quiet rule could also put the release off for as long as
    queries kept arriving. Round 3 never does: the service test asks for the
    release while outlines arrive every 300 ms.

### After value flow only, not after every request

The first probe (`a88563cd…`, receipts `.cc/temp/v8b/measure/`) released
right after every answer. It also logged `mallinfo2` after every request,
which added about 50 ms to a warm query sent right after another in every
mode, so its latencies are not used. In decimal MB:
- A release after a warm outline took 1.7 to 3.6 ms, once 49.2 ms, and gave
  back 7 to 21 MB, which the next outline faulted back in.
- Settled resident after value flow was within the same spread whether every
  request released or only value flow: 2,145 to 2,181 MB right after the
  release.
- The one gain of releasing after every request was after the cold load:
  2,253 to 2,258 MB 3 s after it, against 2,403 to 2,418 MB. Once loading's
  background release thread had finished, a second release reached
  2,133 MB, against 2,412 MB without one (279 MB).

So the service releases after value flow only. A release after a request that
published a new generation would capture the post-load gain; that is not
part of V8b.

**Superseded by N-trim (2026-12-02).** The service now also releases after
a construction search, a reference search and a request that loaded a new
generation, the last once the load's background free has ended. Those
requests were measured on the corpus profile with `mallinfo2` and a trim
after each; outlines and `--type` were measured again and still release
nothing. See
[the Linux checkpoint](flow-corpus-checkpoint-linux.md#n-trim-memory-given-back-after-construction-searches-reference-searches-and-loads-2026-12-02).

### What remains

`mallinfo2` at the release in the labeled cold pass (receipt
`measure3/cold-on-mallinfo.txt`):

| | bytes | MB |
| --- | --- | --- |
| ordinary blocks in use | 1,692,449,296 | 1,692 |
| blocks allocated by `mmap` (2) | 258,899,968 | 259 |
| live, total | 1,951,349,264 | 1,951 |
| resident after the release | 2,165,276,672 | 2,165 |
| resident beyond live | 213,927,408 | 214 |

- **What is live.** The same before and after value flow: 1,692 MB plus 259
  MB on every warm request of the first probe. So value flow retains
  nothing, as designed. It is the session's published project generation and
  its reuse cache (`program::Reuse`); how it splits between the two was not
  measured.
- **The 214 MB beyond live.** About 13 MB of file-backed mappings (the
  binary; `smaps` in the first probe's runs), and about 201 MB of resident
  memory outside live blocks: partly used pages in the arenas, which a
  release cannot give back, glibc's bookkeeping, and thread stacks.
- **Nothing faults back in.** No request follows in the cold method, and
  resident memory stays flat from 5 to 30 s.

### Final source

The release of the final source (`fe7a8841…`; diff
`.cc/temp/v8b/final5-source.diff`) ran each script once. By owner ruling
`51227961` the request/answer exchange is b5804cd's, with the client's wait
as its only change, and the release thread is unchanged. Receipts:
`measure3/final5-cold.txt` and `measure3/final5-lat.txt`.

- **Cold, single request.** A byte-identical answer, and 2,178 MB resident at
  30 s: 294 MB under the ceiling and 1,747 MB below V7k's 3,925 MB.
- **Instructions.** User-mode 323.18 G and kernel-mode 17.42 G.
- **Latency.** The outline sent as the value-flow answer arrived ran during
  the release and took 115 ms. The two after it took 47 and 48 ms, and the
  others 45 to 65 ms.

The probe runs above were on round-2 and round-3 builds, which carried a
client-wait protocol that ruling `51227961` reverted; their release thread
is the one kept. The round-3 source's release (`c0126f48…`, source diff
`.cc/temp/v8b/final4-source.diff`) ran each script once (receipts
`measure3/final4-cold.txt` and `measure3/final4-lat.txt`):

- **Cold, single request.** A byte-identical answer, and 2,179 MB resident at
  30 s: 293 MB under the ceiling.
- **Instructions.** User-mode 323.14 G and kernel-mode 17.45 G.
- **Latency.** The outline sent as the value-flow answer arrived ran during
  the release and took 107 ms. The two after it took 47 and 46 ms, and the
  others 45 to 58 ms.

The round-2 source's release (`dd4631e2…`, source diff
`.cc/temp/v8b/final3-source.diff`) ran each script once as well (receipts
`measure3/final3-cold.txt` and `measure3/final3-lat.txt`):

- **Cold, single request.** A byte-identical answer, and 2,185 MB resident at
  30 s: 287 MB under the ceiling and 1,740 MB below V7k's 3,925 MB.
- **Instructions.** User-mode 323.18 G and kernel-mode 17.37 G over the
  service's life.
- **Latency.** The outline sent as the value-flow answer arrived ran during
  the release and took 155 ms. The two after it took 49 and 46 ms, and the
  others 44 to 77 ms.
