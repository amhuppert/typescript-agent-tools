# T30-9 · Searching sorted value sets

2026-12-13 · [Flow plan](flow-plan.md)

**Neither release met 30 s in any of the 12 warm trials per build.**
Every trial recorded thermal throttling. The window reduced direct user
instructions on all six roots by 0.42% on average and finished sooner
in 10 warm pairs. Peak service RSS rose in all 12 pairs, by up to
64.4 MB. Settled RSS rose by up to 72.6 MB. All identity checks passed.

[T30-7](value-flow-t30-7-evidence.md) met the deadline once in 12 trials
under load. [T30-8](value-flow-t30-8-evidence.md) found no consistent
benefit from moving fact preparation to workers. In the earlier
`module-const` solve profile, 1,027 of 13,344 samples included the
sorted insertion search and 322 included `ValueSet::contains`. These
counts motivated a trace and a direct comparison. They give no estimate
of time saved.

## Decision and behavior

On 2026-12-13 the owner selected mode 5 for implementation and a
six-root evaluation in question batch
`5b785ed0-e308-41ba-affb-bd41efd17c6c` after reviewing the pilot.
The order experiment was authorized for offline study. The owner
reserved final adoption and the 30 s judgment. The question preceded
all tracked edits. See `scope.json` and `study.sha256` under
`.cc/temp/t30-9/`, the base for receipt paths below.

Only `src/project/semantic/value_flow/value_set.rs` changed in the
product. Its private `window` needs at least 16 IDs. Smaller sorted
vectors still use Rust binary search. At 16 or more, membership finishes
with one fixed-width equality scan. Only a missed insertion searches
that window again for its exact gap. Translating that gap back to a
vector index preserves ascending order. Exact narrowing, overlarge
lookup failure, the first three inline IDs, the 512-entry vector limit,
tree promotion and 24-byte set layout stay intact.

`Graph::admits` still owns the cap. Markers are admitted and excluded
from the count. A Held decision avoids insertion. Only a successful
insert queues an arrival. After solving, new views can grow without
the cap, unfilled solved slots can accept replay without filling and
a full slot still refuses new non-markers without reissuing escapes.
The product keeps the original propagation order and witnesses.

## What the solver asked

One direct `module-const` request on the frozen corpus. A disposable
observer put an ID on a sorted vector at first probe, copied its initial
contents once and logged the operation, argument, length and Rust binary
search result including index. A clone starts with a fresh ID. The ID
survives vector growth and moves. One thread produced all the records.
Logging and the larger observed representation make this run unsuitable
for timing. Independent replay from the snapshots used `partition_point`
and equality and checked **all 123,926,197** lengths, positions and hit
bits before updating each set. Counts agree with the separate counters.

| Phase, representation | Insert duplicate | Insert new | Contains yes | Contains no |
| --- | ---: | ---: | ---: | ---: |
| Before solve, inline | 28,761 | 1,853,932 | 0 | 0 |
| Before solve, sorted | 0 | 213 | 0 | 0 |
| Solve, inline | 9,855,207 | 7,602,741 | 0 | 0 |
| Solve, sorted | 78,090,165 | 17,367,289 | 24,759,116 | 3,699,261 |
| After solve, inline | 0 | 0 | 64,954 | 45,659 |
| After solve, sorted | 0 | 0 | 6,541 | 3,612 |

Neither digest stage called insert or contains. No probe used the tree. The 392,680 IDs
identify probed sorted sets across the request. The operation starts in
the representation shown, so an insert that creates a vector counts as
inline. After solve, a view can outgrow 512 even though none did here.
The maximum length probed in solve was 259.

Of the 123,915,831 sorted solver probes, 62,280,668 were at length 129
or more. Only 9,354,098 were shorter than 16. At lengths 256 and up
`Graph::admits` checks for an already held non-marker and `Graph::include`
skips insertion on Held. The counts include other membership checks,
including marker probes. They don't identify which slots are full.
The cap is 256 **non-markers**. See [assumption 7](flow-design.md)
and [T30-3 P2](value-flow-t30-3-evidence.md).

### Positions by length during solve

Each cell gives **first / interior / last** counts. For a hit, last
means the last element. For a miss it means the gap after that element.
Only a missed insert writes to that gap. The 17,367,289 writes shifted
440,149,882 existing IDs. `positions` gives the exact joint distribution.

| Length | Insert hit | Insert miss | Contains hit | Contains miss |
| --- | ---: | ---: | ---: | ---: |
| 4–8 | 776,933 / 1,500,134 / 632,735 | 62,859 / 523,723 / 887,746 | — | — |
| 9–15 | 519,996 / 2,588,343 / 442,336 | 22,406 / 667,180 / 729,707 | — | — |
| 16 | 41,052 / 220,661 / 29,695 | 2,376 / 93,123 / 80,811 | — | — |
| 17–32 | 491,043 / 5,619,986 / 471,758 | 17,364 / 1,378,004 / 951,162 | — | — |
| 33–64 | 485,130 / 15,320,807 / 713,093 | 8,638 / 2,081,832 / 1,129,317 | — | — |
| 65–128 | 357,729 / 17,981,031 / 888,008 | 5,365 / 2,788,495 / 1,124,585 | — | — |
| 129–255 | 257,571 / 27,246,975 / 684,301 | 455 / 3,729,220 / 1,000,318 | — | — |
| 256 | 1,763 / 4,162 / 530 | 0 / 22,306 / 6,165 | 28,356 / 291,757 / 13,078 | 48 / 36,019 / 17,213 |
| 257–259 | 208,193 / 390,730 / 215,470 | 59 / 38,200 / 15,873 | 39,396 / 24,352,254 / 34,275 | 193 / 3,098,376 / 547,412 |

In the stream of sorted operations, 45.29% used the preceding set and
52.61% the preceding ID. Only 0.84% repeated both. Looking back to the
last probe **on this set**, 28.63% used the same ID, 59.35% landed one
position later, and 95.12% found a previous probe within 4,096 records.
Here a position is the index before mutation. Locality includes the last
probe before solve if present. `local` also covers distances 8 and 64.

## Replaying search and mutation

Same rustc 1.97.1, generic x86-64 Linux, release optimization, thin LTO
and one codegen unit throughout. Load all events, seed vectors with their
first snapshots, apply pre-solve inserts, then replay solve in original
order, except for G. Verification passes check each length, membership,
insert outcome and every new position. Exact hit indices are immaterial
to callers. Each mode counted 102,849,281 hits including membership.
Separate timed passes do the same work without those assertions. Include
reading the trace in memory, dispatch, probing, finding missing positions,
allocation, shifts and writes. Read hits and keep final vectors observable.
Exclude file decoding, initial cloning, verification and destruction.
Packing by first use, different capacities and allocation order, and the
absence of the rest of the graph change cache pressure. Replay differences
are measured on this loop only.

* **0** uses Rust `binary_search` for both operations.
* **1** first tests the last value on insert for equality or append.
  It resolves 4,077,926 duplicates and 5,925,684 appends directly but
  adds a test to all 95,457,454 sorted inserts.
* **2** tries slice `contains` and pays for a full binary search on
  every insert miss. The supplied tsz review at `0b4641a` describes
  this kind of exact duplicate test in `try_union2_insert`. Our larger
  vectors and need for the insertion position make misses expensive.
* **3** halves the interval while longer than 16. It tests a 16-element
  slice for equality and binary searches only that slice on an insert
  miss. Shorter sets stay with the original search. The choice of 16
  matches the compiler's observed group size for ordinary u32 slice
  membership (`asm.s`). No CPU-specific flags or intrinsics. Other
  toolchains and processors may generate different code.
* **G** uses 0 after a stable sort by set within 4,096-probe batches.
* **4** puts a position in an extra u32 at the start of each vector, initially zero.
  Insert checks the previous insert position and its successor for
  equality or the gap between them, then falls back to the original
  search. Contains searches the data slice as before. Of the inserts,
  28,143,783 hit that position, 40,871,692 the next one, 14,037,661
  found the next gap, and 12,404,318 needed fallback. This costs an
  extra word plus possible capacity changes and makes every vector
  consumer responsible for excluding metadata unless encapsulated.
  Creating the word at initial setup is outside the replay clock.
* **5** refines 3 by expressing the width as a constant for all
  long inputs and separating membership from insertion. Same algorithm
  and branching rule. Uses the exact functions from the scratch query.
  The interval always covers the sought value if present and includes
  the missing value's gap, possibly at an endpoint. Comparing against the
  midpoint discards only a half that cannot be needed. Round the retained
  length up, and extend the final interval to 16, shifting it left only
  at the right boundary. Neither step discards candidates.

CPU seconds from Linux thread scheduling statistics. Each row lists
unmetered trials in execution order within that mode, then the median.
The last four columns are a separate perf pass with counters enabled
around replay, including counter control overhead. User instructions
and cycles in billions, branch misses in millions. The grouped timings
exclude sorting. Two binaries, each with its own control. Orders were
0 1 2 3 G, reversed, 2 0 3 1, reversed, then for the second binary
0 4 5, reversed, 4 0 5, reversed. No frequency or affinity control.

| Mode | CPU s | Median | Perf CPU s | G insn | G cycles | M misses |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 3.220, 3.010, 2.923, 2.945 | 2.978 | 3.234 | 12.288 | 9.763 | 11.408 |
| 1 | 3.269, 2.855, 2.937, 2.888 | 2.912 | 3.307 | 12.105 | 9.697 | 11.248 |
| 2 | 3.193, 3.296, 3.263, 3.279 | 3.271 | 3.659 | 19.397 | 10.676 | 33.933 |
| 3 | 2.787, 2.807, 2.846, 2.853 | 2.827 | 3.028 | 12.187 | 9.046 | 52.712 |
| G | 2.766, 2.859 | 2.813 | 3.065 | 12.271 | 9.423 | 9.120 |
| 0 | 2.824, 3.111, 3.367, 3.141 | 3.126 | 3.220 | 12.288 | 9.818 | 11.502 |
| 4 | 2.244, 2.451, 2.547, 2.531 | 2.491 | 2.549 | 10.024 | 7.671 | 11.823 |
| 5 | 2.319, 2.411, 2.300, 2.322 | 2.320 | 2.771 | 11.827 | 7.966 | 32.833 |

The last-element shortcut won two of four replay comparisons.
Scanning the full slice raised
user instructions by 58%. The window approach saved a median 0.151 s
in the first comparison and 0.805 s in the second (differences of
medians). The wide spread and increased branch misses argue for an
application check. The cursor saved 0.635 s in replay with fewer
instructions, at a higher design cost. It would alter storage and
require revisiting length, iteration, cloning and promotion.

### What grouping changes

Sorting alone took 2.767 CPU s (2.998 in the perf run before counters
started). It outweighed the 0.454 and 0.151 s saved on probes in the
two comparisons. Of 123,915,831 probes, 112,951,834 moved, including
22,376,174 of 29,361,828 at lengths ≥256. Of these, 112,703,039 positions changed record contents
(`order.log`). Among only the 17,367,289 successful inserts, 15,213,754
sequence positions changed. The first change in batch one replaced
set 51, ID 12470 with set 50, ID 12685 at that position.

Every set kept the identical sequence of probes, outcomes and stored
IDs, including around 256. This replay starts **after** the graph
decided which operations to issue. It cannot measure how global event
order would change propagation, first witnesses or retained origins in
a live solver. No changed-order solver was run.

## Pilot before the owner decision

One root, separate scratch source. Release binaries use ordinary
`cargo build --release`. Direct wall covers the process. Warm wall
ends at the last byte. CPU is user plus system. Memory in decimal MB.
The full protocol below also applies here, except that the pilot did
not record throttle counters or skin temperature.

| Trial | Wall s | CPU s | Peak | Immediate | Settled | Total G | User G | Load | °C | MHz | ≤30 warm |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | --- | --- |
| Direct H | 33.43 | 45.52 | 6505.0 | — | — | 293.736 | 283.734 | 1.80/1.83 | 100/95 | 1446/2558 | — |
| Direct W | 33.04 | 45.25 | 6461.9 | — | — | 292.399 | 282.499 | 1.83/1.84 | 100/96 | 1273/2352 | — |
| Warm H1 | 27.0335 | 32.47 | 6769.7 | 6737.1 | 2173.0 | — | — | 1.76/1.62 | 99/100 | 2161/2953 | yes |
| Warm W1 | 26.4056 | 31.93 | 6788.1 | 6755.8 | 2191.9 | — | — | 1.53/1.35 | 99/93 | 1478/2395 | yes |
| Warm W2 | 26.5334 | 31.90 | 6777.1 | 6777.1 | 2216.1 | — | — | 1.29/1.18 | 100/92 | 1481/2915 | yes |
| Warm H2 | 27.2224 | 32.56 | 6774.9 | 6774.9 | 2219.6 | — | — | 1.14/1.24 | 100/98 | 1711/2423 | yes |

H was the owner release. W was the mode 5 scratch build. Warm service
PIDs 1625501 and 1625544 stopped after the trials. W saved 0.628
and 0.689 s warm. Direct user instructions fell by 0.44%. Both the
observer and the scratch W diagnostic matched the two digest lines
for `module-const` excluding only elapsed seconds. All eight queries
matched the same exit 1 and 146,827 bytes, 36 results and 228 unknowns.

Separate owner readings on the old release, excluded from every pair,
were 61.422 s for observe-target and 62.199 s for gateway-returns.
Both missed 30 s and ended at 100 °C with increased throttle counters.
See `../perf-investigation/t307-window-7c-notes.md`.

## Full comparison protocol

H is the supplied T30-7 release. W is a fresh release from the
tracked source. The registered tests, digest runs, tracing and token
work ran outside timing. `full.py` uses the pilot driver `app.py` and
T30-7's `cost.py` adapted to the current inputs. One direct pair per
root in reverse manifest order, alternating which build goes first.
Then two passes in manifest order with adjacent warm pairs, alternating
first build and reversing on pass two. All timings retained.

* Linux x86-64, i9-9980HK, rustc 1.97.1, THP madvise,
  `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`. Watchdog 14,000 MiB and
  600,000 ms, idle timeout 14,400 s. One cold type query per private
  foreground service. Before and after each trial check doctor, status,
  generation 1, PID, build, live executable path and SHA-256, limits,
  THP and tunable. See `runs/full-{head,after}/` for start, end,
  trial checks, locks, logs and stop receipts.
* Direct uses `perf stat` from launch around GNU time and the CLI,
  total and user instructions in billions. Wall, user and system
  seconds and peak RSS from GNU time. No perf attachment to services.
  Warm times run from monotonic time immediately before client launch
  to the last nonempty stdout read, with EOF and exit timestamps in
  each receipt. Service CPU uses process tick differences through client
  exit and can include initial cleanup. Reset only the service's own
  high-water mark for each trial. Peak includes settling. Immediate
  RSS is at client exit, settled the larger of +8 and +10 s from last
  byte, also sampled at +5. Memory in decimal MB.
* Load is the one-minute average, °C the package, MHz the mean across
  logical CPUs. Each is a before/after snapshot. Throttle is the change
  in summed per-CPU core throttle counts. It can include shared cores
  and other activity and gives no slowdown factor. `before.skin` and
  `after.skin` record TSKN in °C. No correction for load or throttling.
  The deadline applies to each warm request through the last byte.

## Full release results

The tables follow execution order. User and Sys are CPU seconds. The
warm service for H used `.cc/f9h`, PID 2082769 and build
`18f0bc6b510ecd11-11e226`. W used `.cc/f9a`, PID 2082802 and build
`18f0c1d11e68132f-18d7af`. Each passed 26 paired `--doctor` and
`--references-status` checks including start and end. Both stayed at
generation 1 and stopped after the series. See `verify.log`.

### Direct

| Root | Build | Wall s | User | Sys | Total G | User G | Peak | Load | °C | MHz | Throttle |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| module-const | H | 77.49 | 96.18 | 5.35 | 294.495 | 283.754 | 6459.9 | 2.98/3.69 | 100/85 | 3418/2450 | 1912 |
| module-const | W | 74.57 | 97.22 | 5.56 | 293.160 | 282.640 | 6486.4 | 3.69/3.61 | 100/84 | 3772/2900 | 420 |
| class-returns | W | 76.55 | 99.98 | 5.57 | 293.058 | 282.522 | 6456.7 | 3.61/3.33 | 98/92 | 3365/3562 | 654 |
| class-returns | H | 76.02 | 96.59 | 5.44 | 294.224 | 283.743 | 6483.1 | 3.38/3.3 | 99/87 | 3520/3125 | 2858 |
| factory-deps | H | 77.27 | 97.22 | 5.39 | 294.177 | 283.603 | 6484.8 | 3.3/3.48 | 100/83 | 3000/2383 | 530 |
| factory-deps | W | 74.43 | 94.46 | 5.27 | 293.131 | 282.402 | 6469.8 | 3.48/3.35 | 100/89 | 2852/2924 | 516 |
| predicate-mode | W | 74.25 | 95.84 | 5.43 | 292.916 | 282.424 | 6461.7 | 3.35/3.37 | 98/93 | 3579/3865 | 2442 |
| predicate-mode | H | 76.93 | 97.26 | 5.32 | 294.132 | 283.647 | 6486.1 | 3.37/3.63 | 100/95 | 2793/3631 | 2046 |
| gateway-returns | H | 75.45 | 94.34 | 5.17 | 294.163 | 283.652 | 6468.4 | 3.63/3.45 | 98/85 | 3484/3794 | 976 |
| gateway-returns | W | 72.50 | 90.43 | 5.06 | 292.854 | 282.412 | 6486.9 | 3.45/3.86 | 100/83 | 2918/2750 | 238 |
| observe-target | W | 73.11 | 94.17 | 5.31 | 292.839 | 282.375 | 6481.2 | 3.71/3.6 | 100/82 | 2914/2750 | 356 |
| observe-target | H | 75.62 | 96.65 | 5.51 | 294.307 | 283.600 | 6488.4 | 3.6/3.45 | 89/82 | 3371/3050 | 3088 |

Both instruction counts fell on every root. Mean reductions were
1.257 G total and 1.204 G user. On `module-const` the respective
reductions were 1.335 G and 1.114 G. Its wall time fell by 2.92 s
but CPU rose by 1.25 s. Across the six pairs, wall fell by 2.23 s
and CPU by 1.02 s on average. Only `class-returns` took longer
(+0.53 s wall, +3.52 s CPU). Peak RSS rose most on `module-const`
(+26.5 MB). All trials stayed below 350 G instructions and 7.9 GB.

### Warm service

| Root | Pass | Build | Last s | ≤30 | User | Sys | Peak | Immediate | Settled | Load | °C | MHz | Throttle |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| observe-target | 1 | H | 62.3874 | miss | 70.04 | 2.51 | 6803.7 | 6771.3 | 2194.4 | 3.4/3.49 | 98/81 | 3020/2600 | 212 |
| observe-target | 1 | W | 59.8110 | miss | 66.81 | 2.33 | 6818.2 | 6783.8 | 2198.7 | 3.34/3.32 | 99/81 | 2674/2668 | 70 |
| gateway-returns | 1 | W | 62.5050 | miss | 69.51 | 2.47 | 6799.2 | 6799.2 | 2270.2 | 3.19/3.43 | 99/85 | 3431/2600 | 390 |
| gateway-returns | 1 | H | 62.4185 | miss | 70.90 | 2.34 | 6798.4 | 6798.4 | 2244.5 | 3.28/3.3 | 99/95 | 3448/3678 | 644 |
| predicate-mode | 1 | H | 61.9321 | miss | 70.39 | 2.45 | 6810.9 | 6810.9 | 2236.7 | 3.09/3.12 | 99/84 | 2848/2669 | 242 |
| predicate-mode | 1 | W | 60.8956 | miss | 69.59 | 2.52 | 6823.6 | 6823.6 | 2262.0 | 3.32/3.16 | 99/86 | 2870/3156 | 826 |
| factory-deps | 1 | W | 65.2305 | miss | 73.60 | 2.63 | 6839.9 | 6839.9 | 2270.3 | 2.98/3.37 | 99/83 | 2967/2956 | 140 |
| factory-deps | 1 | H | 64.2363 | miss | 71.79 | 2.38 | 6803.6 | 6803.6 | 2256.3 | 2.98/3.22 | 97/84 | 3086/2669 | 3600 |
| class-returns | 1 | H | 63.3801 | miss | 71.82 | 2.55 | 6845.3 | 6845.3 | 2284.9 | 3.02/3.45 | 91/83 | 2744/2957 | 3712 |
| class-returns | 1 | W | 61.6273 | miss | 70.29 | 2.59 | 6873.6 | 6873.6 | 2328.3 | 3.22/3.38 | 99/93 | 2845/3677 | 154 |
| module-const | 1 | W | 62.7526 | miss | 71.40 | 2.45 | 6884.3 | 6884.3 | 2331.1 | 3.16/3.44 | 98/92 | 3030/3621 | 380 |
| module-const | 1 | H | 64.5701 | miss | 72.72 | 2.44 | 6848.7 | 6848.7 | 2291.8 | 3.37/3.38 | 98/87 | 3002/3600 | 84 |
| observe-target | 2 | W | 63.7191 | miss | 72.49 | 2.54 | 6880.4 | 6880.4 | 2320.1 | 3.47/3.39 | 98/100 | 3150/3565 | 3146 |
| observe-target | 2 | H | 64.7410 | miss | 73.58 | 2.57 | 6850.9 | 6850.9 | 2291.9 | 3.47/3.26 | 99/95 | 3126/3275 | 498 |
| gateway-returns | 2 | H | 66.3556 | miss | 74.94 | 2.58 | 6855.5 | 6855.5 | 2337.2 | 3.29/3.42 | 98/86 | 2964/3164 | 758 |
| gateway-returns | 2 | W | 63.2774 | miss | 71.06 | 2.52 | 6892.3 | 6892.3 | 2330.3 | 3.35/3.29 | 98/83 | 3217/2769 | 2028 |
| predicate-mode | 2 | W | 63.7176 | miss | 71.48 | 2.54 | 6900.7 | 6900.7 | 2360.9 | 2.93/3.56 | 99/83 | 2986/2812 | 1010 |
| predicate-mode | 2 | H | 64.8677 | miss | 73.24 | 2.45 | 6852.7 | 6852.7 | 2308.3 | 3.31/3.44 | 98/82 | 2944/2900 | 210 |
| factory-deps | 2 | H | 64.3599 | miss | 72.09 | 2.46 | 6850.5 | 6850.5 | 2296.7 | 3.22/3.36 | 98/84 | 2589/2381 | 618 |
| factory-deps | 2 | W | 63.5393 | miss | 71.37 | 2.46 | 6893.7 | 6893.7 | 2326.6 | 3.23/3.41 | 99/83 | 3100/2812 | 288 |
| class-returns | 2 | W | 63.1765 | miss | 70.83 | 2.42 | 6907.5 | 6907.5 | 2338.6 | 3.35/3.46 | 98/88 | 2534/2956 | 2512 |
| class-returns | 2 | H | 64.5579 | miss | 73.08 | 2.61 | 6852.0 | 6852.0 | 2286.4 | 3.39/3.43 | 98/84 | 3082/2669 | 648 |
| module-const | 2 | H | 65.6517 | miss | 74.14 | 2.58 | 6854.6 | 6854.6 | 2293.0 | 3.36/3.27 | 99/99 | 2761/3675 | 232 |
| module-const | 2 | W | 64.0157 | miss | 72.23 | 2.49 | 6918.9 | 6918.9 | 2365.6 | 3.46/3.02 | 98/82 | 2924/2956 | 774 |

Mean time through the last byte went from 64.122 to 62.856 s. The
paired saving averaged 1.266 s (median 1.266 s, sample standard
deviation 1.085 s). EOF followed the last byte by 0.155–0.740 ms,
client exit by 0.192–0.799 ms. Service CPU fell in 11 pairs, by
1.503 s on average over all 12. On `module-const`, W saved 1.818
and 1.636 s through the last byte and 1.31 and 2.00 CPU s.
`gateway-returns` and `factory-deps` took 0.086 and 0.994 s longer
in pass one and 3.078 and 0.821 s less in pass two. That leaves
`factory-deps` 0.087 s slower on average over just two pairs.

Peak RSS rose by 33.8 MB on average. Settled RSS rose in 11 pairs,
averaging +31.7 MB across all 12. Both largest increases came in the
last pair. Peak growth stayed below 300 MB. The highest settled
reading was 2,365,640,704 bytes, below 5,071,266,816 bytes.
Each series reused one process per release. Both retained more memory
late in the series. These measurements cannot distinguish a persistent
difference from allocation history or establish long-term growth.

### Interpretation and recommendation

TSKN before launch ranged from 55.05 to 59.05 °C direct and 58.05
to 71.05 °C warm. Throttle counts rose in every trial, often by very
different amounts between adjacent builds. For example, the mean
increase during direct queries was 1,902 for H and 771 for W.
These readings, changing load and only two warm pairs per root limit
the timing comparison. The pilot and full series ran in different
conditions. Neither supports extrapolating a quiet-machine result.

I recommend keeping the window for the small, consistent reduction
in instructions, subject to review and the owner's independent check.
It keeps one representation and preserves the solver's decisions.
The main costs are extra search logic, more branch misses in replay
and the higher observed warm RSS. The owner should recheck RSS over
repeated requests and latency at sustained speed before judging the
30 s target. The fallback is the original Rust binary search. The
evidence for a specific latency saving is weaker than the instruction
counts.

## Identity and test coverage

All 50 value-flow queries matched full output and exit, including
the eight pilot queries, six final digest runs and 36 full timed
queries. All eight diagnostic runs matched both digest stages.

`inputs.py` checked the owner release, inputs and prior receipts.
`proof.py` compares full answer bytes and exits with
`../perf-investigation/post-t30-7-<root>/{stdout.json,request.json}`.
Both diagnostic stages compare every field, including the component
hashes and counts, with `../t30-7/runs/digest-<root>-after/stderr`
after removing only the elapsed seconds. `verified-identity.log` has
the full lines and answer hashes. All six after-solve graphs have
7,843,584 nodes, 18,553,812 edges, 26,824,175 entries, 7,589 full
slots and 3,353,358 steps. Only class-returns changes at request end,
adding one edge and two entries, just as in the reference.

| Root | Exit | Answer SHA-256 prefix | After solve | At request end |
| --- | ---: | --- | --- | --- |
| observe-target | 0 | f919c43b6b4260df | e77368a02f009acf | e77368a02f009acf |
| gateway-returns | 0 | a3bd3a9f5bf1657f | aeb0a879fd73191e | aeb0a879fd73191e |
| predicate-mode | 1 | 2ce901f77cfceccc | 177775a81263dbbb | 177775a81263dbbb |
| factory-deps | 0 | b4d7af528bc66aa3 | 2f0da80b2fd01b74 | 2f0da80b2fd01b74 |
| class-returns | 1 | 18d6b8bec06cf86b | 99ec90d9435df8e8 | 6ea9714440162356 |
| module-const | 1 | 6a46ff458905811c | aa6a3dedb413c669 | aa6a3dedb413c669 |

All 9,962 token records, including status and stdout, were byte-identical
to `../t30-7/token-after/`. The original samples in `../t30-4/` were
`v4d.json` (4,609 tokens) and `v4e1.json` (372). Both directions,
4,610 + 4,608 + 744 records. `tokens.log` records the runner hash,
samples and outputs. `identity-check.py` also checks indices and direction.

* `focused.log` records 14 passing unit tests. The new test compares
  each held ID and a probe in every gap against a BTreeSet starting
  each mutation on a fresh clone. Ordered and scrambled arrivals at
  lengths 15–17, 31–33, 255–261 and 511–513 exercise misses, duplicates,
  extreme IDs, insertion order in the resulting vector, promotion and
  lookup in the tree. Existing tests exercise checked conversion,
  all representations, iteration, step bounds, preservation of the
  large tree, queued and refused arrival order and markers at the cap.
* `seeded.py`, `mutations.diff`, `fault-*.log` and `seeded.log` cover a
  disposable source copy. The control passed. Each separate fault made
  the new test fail with exit 101. Rounding the retained length down,
  clamping one too far left and missing the largest ID all broke lookup.
  Omitting the slice offset broke iteration at length 17, ID 65.
  Treating every long insert as held broke insertion. The first
  receipt parser expected the word “assertion” even for the custom
  iteration failure. `seed-recheck.py` recognized its actual diagnostic
  and reran the same binary. See `initial-seeds/`.
* The unoptimized diagnostic integration run completed 28 rows. I stopped
  it after 18 min 49 s with the class-lookup row still running. The
  registered test runner then ran the entire 29-test
  `tests/value_flow_value_limit.rs` target with normal optimization.
  It passed without skips, including under, at and over 256, late
  markers, views of full slots and replay into an unfilled solved slot.

### Overflow probe after review

The initial sets omit zero. A lookup that truncated `u32::MAX + 1`
to zero could therefore pass the original absence check. Under owner
decision 1 after review, the test repeats that check immediately after
inserting zero and confirming its presence in the same clone. It forms
the out-of-range value in the graph's `Id` type. Both arrival orders
exercise every listed size, including promotion when zero is the
513th ID.

`revision/fault.py` ran just this test on a disposable copy. The
control passed. Replacing the checked conversion in `contains` with
`value as u32` made the test fail at the new assertion with exit 101.
See `revision/{control.log,truncation.diff,truncation.log,fault.log}`.
This is a sixth seeded fault, separate from the five original cases.

### Registered validation

| Check | Run ID | Result | Receipt |
| --- | --- | --- | --- |
| Value-limit integration file | `vrun-8770b367-85b5-4bf1-8713-339eba657a4b` | Passed, 1 matched, 0 skipped | `limit.log` |
| Full Rust suite alone | `vrun-102c7ddf-825b-4953-a2ad-c51fda4fd4d4` | Passed, 3 platform skips | `test.log` |
| `tools/value-flow-oracle.test.mjs` | `vrun-c92e909d-92f9-4816-8988-b0bbd1e03ce2` | 37 passed, 0 skipped, Node v24.16.0 | `oracle.log` |
| Round-one full format | `vrun-17a35b58-6d1a-48d9-854c-30f07b444807` | Passed | `format.log` |
| Round-one full lint | `vrun-0eccf5bc-9435-4f96-b396-bb101c82c101` | Passed | `lint.log` |
| Revised library tests (`src/lib.rs`) | `vrun-f930846c-4885-40f2-91e2-713eeb0a61be` | Passed, 1 matched, 0 skipped | `revision/test.log` |
| Revised full format | `vrun-3e524c0e-113b-4647-9171-e5e373303461` | Passed | `revision/format.log` |
| Revised full lint | `vrun-99cba863-362f-46cd-9f3c-ca80a3dcd9b5` | Passed | `revision/lint.log` |

The case-sensitive filesystem skipped
`folded_case_extensions_follow_the_file_system_case_policy`,
`declaration_files_are_named_by_their_exact_spelling` and
`input_extensions_follow_the_file_system_case_policy`.

The first full build filled the disk during linking with 23 GiB free
at launch. See `test-space.log`, `vrun-06a567f3-2133-4e73-a061-9afe8ebaebde`.
I reclaimed the disposable T30-9 Cargo targets. Two retries hit
undefined symbols linking the binary and library tests, even after
removing the newly failed objects (`test-link.log`,
`vrun-586fd111-f0aa-4c2c-8258-c05c8c703bd3`, `test-link2.log`,
`vrun-ca2f1f9c-3709-40ff-9575-f53c6abba8c8`). Preserving both incremental
directories separately during the rebuild cleared the problem. These
three attempts failed before test execution. After validation I restored
the older cache entries and reclaimed 25,827,472,112 bytes of newly
linked integration binaries, checking name, timestamps, dependency
file and link count (`cleanup.py`, `cleanup.json`). The successful full
suite and scoped oracle run used the same source as the release trials.

## Source and binaries

| SHA-256 | Artifact |
| --- | --- |
| `57ab7da12f8341a03df8957d1225d157b2416c237690547ab979970fe16efcc7` | H, owner release |
| `d0bbe93d53ab5779991c3fe8efe4419c5016c212eea0af252092a3dbc50dcd3f` | Observer with digests |
| `3e74cb946088c6e643ae029c0a60034452c801a90e6a9d5ba735bd3e98d9c1e3` | Pilot W |
| `b8b198066e5b54ad6049767bac8659b0dfa54f79e2ff3da84a4c5ee702d2ec70` | Pilot W with digests |
| `232b189a715f11c1cfd78284e16146d657cbad75343915dff901f024d5005823` | Full W |
| `ee3e32907388845ad8605eb212778a76bf386b51d359658dccf9225c8d5cdbaf` | Full W with digests |
| `ed69ef0fcd0580f32960ab21abe16a27533814d2a563b8f9a4dba4626648b709` | Measured source manifest `product.sha256` |
| `652d06ce052cfc97bef67fa17667ea776a0505a202ea12c4e87e7640c2d69d1c` | Round-one source manifest `round-one/final.sha256` |
| `4ce7347015c80c5d78900382734e5a8fb79c228e40fb17621ce1fe9b89692056` | Revised source manifest `final.sha256` |

### Reconstructing the three versions

From the worktree root run `python3 .cc/temp/t30-9/revision/sources.py`.
It applies the following patches in order, checks every resulting
`value_set.rs` byte for byte and verifies the three manifests. The
other 1,385 inputs are identical. See `revision/sources.log` for the
file hashes.

1. `production.diff` on the starting revision gives `measured.rs`.
   This is the source of the full comparisons, Rust suite and oracle.
2. `attribute.diff` adds a Clippy allowance on the new test for
   deterministic iteration over ranges, arrays, sorted IDs and a
   BTreeSet. This gives `round-one/value_set.rs`.
3. `revision/test.diff` adds the overflow assertion in the same
   test. The production code is byte-identical across all three.
   The owner retained the original full checks and measurements.

The round-one report and original 510-entry delivery manifest are in
`round-one/`. Run `bash revision/check-round-one.sh` from the evidence
directory to verify those hashes using the saved copies for changed
files. The saved plan also applies to the 528-entry manifest in
`round-two/`. Run `bash revision/check-round-two.sh` to verify it.
Use `revision/sources.py` and `revision/seal.sh` for this
revision. The earlier `lint-inputs.py`, `compose.py` and
`seal-delivery.sh` belong to round one.

## Reproduction and receipts

All study paths below start at `.cc/temp/t30-9/`. Use a new sibling for
a rerun. Keep the raw receipts in place. This worktree started at
`fc81c57d421849ec978d47e04c4931e47a399206`, tree
`221f3d26e6f2b3778ef4932d9705271d38a38ead`. From the worktree root
`sha256sum -c .cc/temp/perf-investigation/{t30-7-accepted-release-tsparse,t30-8-source}.sha256`
checked the release and all 1,010 manifest entries (`check`).
Manifest SHA-256 `d0189344b55949a9224f7e789903a699bc47c6330575111c3a46f1067f635bac`.
The supplied tsz source review is `../perf-investigation/t30-9-tsz.md`.
See `machine` for toolchain, host, disk and THP.

* Run `python3 inputs.py`. It checks the clean tracked state of corpus
  `aa484f422f00dfb64967d2008fac3c4f9a92538e` with the extra configuration,
  each selected source and request manifest
  `5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`.
  For example, the module-const commands run from `../command-center-aa484f4-corpus` with
  `--value-flow --project tsconfig.native-corpus.json --at src/lib/git/client.ts:58:14 --sinks --json --limit all`.
  Direct commands add `--direct` before `--json`.
* Make `runs` and `scratch`, then
  `git -C ../../.. archive HEAD src vendor Cargo.toml Cargo.lock build.rs .cargo benches | tar -xC scratch`
  at the starting revision. Verify the source manifest inside scratch.
  `python3 observe.py` adds the observer (`trace.rs`, `trace.patch`).
  Run `bash build.sh trace --features solution-digest`, then
  `python3 -c 'from inputs import *; run("trace","module-const","trace",digest=True)'`.
  The preliminary compile in `trace.initial` failed on a pattern in
  the observer and ran no query. `trace.build` is the successful build.
  Both pilot diagnostic builds used opt-level 2, 32 codegen units and
  `CARGO_PROFILE_RELEASE_LTO=false`, only for identity and observation.
* `bash census.sh`, `python3 distribution.py` and `python3 lengths.py`
  produce the counts (`census.log`, `table`, `distribution`, `lengths.table`).
  See `read.rs` for the trace layout. Columns in `positions` are phase
  (0 before solve, 1 solve, 2 and 3 digests, 4 after solve), insert bit,
  hit bit, length, zero-based position, frequency. `local` has the
  same first four columns and the counts named in `distribution.py`.
  SHA-256 of the trace `58950a4bf04b19cc8ff8d74294bdde1dd2e7a702860c569874a9ddf17e6e1e09`.
* Run `bash bench.sh`, then `python3 extra.py` and `bash extra.sh`.
  See `bench.log`, `extra.log`, `perf-*`, `extra-perf-*` and
  `python3 passtable.py`. Use `rustc --edition=2024 -O order.rs` then
  `./order runs/trace/*.bin` for `order.log`. `boundary.rs` built with
  the same flags compares both block decisions to Rust binary search
  for every length 4–512, each position, adjacent gaps and both u32
  extremes (789,968 probes, `boundary.log`).
* `bash candidate.sh block` checks a fresh archive and uses `prepare.py`
  to make `block.patch`. It builds the standard release and a separate
  diagnostic binary and runs the latter with both digests. See
  `candidate.log`, `block.build`, `block-digest.build` and the matching
  source manifests. Then run `python3 -u app.py block pilot direct`
  and `python3 -u app.py block pilot warm`. The harness adapts T30-7
  `cost.py` and T30-8 foreground service handling. Use `python3 proof.py`
  and `python3 receipt.py` to audit the trials.
* The final product used `source.sh` to pin the Rust sources, tests,
  build inputs, fixtures' request manifest and token and oracle runners.
  `production.diff` is the measured change. For the exact build
  and `source.sh` checks, apply only this diff to a fresh copy of the
  starting revision. Omit both later test-only edits, the Clippy
  allowance in `attribute.diff` and the overflow assertion in
  `revision/test.diff`. I stopped the initial build launcher when
  I found it still referenced the observer script.
  No queries used that attempt (`initial-build/`). `python3 build-both.py`
  calls `release.sh` from this worktree, default release with thin LTO
  and one codegen unit and separately with `--features solution-digest`.
  Check space before each build. See `build-after*.log` and `source.log`.
* `python3 identity.py` runs six direct diagnostic queries with
  `TSPARSE_VALUE_FLOW_DIGEST=1` and the archived token runner with
  `VF_LIMIT_ALL=1` on the ordinary release. For focused tests see the
  library filters in `focused.sh` and run `python3 seeded.py` from a
  fresh directory. Use registered `test` scoped to the limit file,
  `test --scope full` alone and `harness-test` scoped to the oracle,
  with receipts above.
* Run `python3 -u full.py direct warm` in isolation, then
  `python3 verify.py`, `python3 tables.py` and `python3 summary.py`.
  See `full.log`, `verify.log` and `summary.log`. Under `runs/`, each
  trial has `receipt.json`, `answer.json`, `stderr` and, for release
  direct pairs, raw `perf` and `time` files. Recheck archived files
  in place with `sha256sum -c --quiet delivery.sha256`. All service
  directories and stops refer only to these private processes.
* `sha256sum -c --quiet study.sha256` rechecked all 86 pilot entries.
  `recheck.log` reproduces `verify.log`. The source copies and build
  caches are outside the delivery manifest. The manifest includes
  the scripts, patches, raw trace, trial and token receipts, binaries,
  delivered Rust file and both documentation files.
