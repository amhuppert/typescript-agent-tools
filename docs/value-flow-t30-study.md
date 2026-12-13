# Value flow T30-0: measuring the 30 s levers

Increment T30-0 of `docs/flow-plan.md`, the implementer-study half of the
design run the user chose on 2026-12-03. It measures the levers that the
design study `.cc/temp/t30/fable-design-study.md` proposed for value flow's
30 s final gate. The study estimated them from the code without running
anything. No product code changed. Everything was built and run on
2026-12-03 under `.cc/temp/t30/`, on the Linux machine of
`docs/capability-f-handoff.md` (i9-9980HK, Linux 6.8, glibc 2.39).

This is the fifth round. Reviews 1 to 4 found figures in the earlier
rounds incomplete or inexact. The owner's ruling on round 1 replaced the
digest requirement; the ruling after round 4 fixed the last two
attribution rules and ended attribution refinement. Each figure below
names the round it comes from:
- **round 5:** profile attribution and forecasts;
- **round 4:** census, digest and catch probe;
- **round 2:** huge pages and cycles.

## Binaries and runs

| Binary | sha256 | Use |
| --- | --- | --- |
| `head-release-tsparse` | `dd3ff9dc…` | timed runs: branch head `0720f6c`, shipped release profile |
| `head-release-lines-tsparse` | `e2a2c5ef…` | profiles: the same source and profile, plus `debug = "line-tables-only"` and `strip = "none"`. Its `.text` is the same size (`0xa8e977`); its instruction counts were not measured, and the profile figures use shares, not counts |
| `census4-release-tsparse` | `8204b91f…` | census, digest and catch probe: head plus `.cc/temp/t30/census-patch4.py`, applied to a scratch copy by `make-census4.sh` (diff: `census4-vs-src.diff`) |
| `census2-release-tsparse` | `013ed8dc…` | round-2 census without the probe. Only its phase times are used: they scale the profile shares, because the probe slows solving |

Earlier census binaries are kept as receipts:
- **Round 3 (`6949bb6f…`):** its cone and SCC output is line-for-line
  identical to round 4's.
- **Rounds 1 and 2:** no figure below comes from them.

80 runs produced an answer, all with `--limit all`. All 80 gave
`SAME as recorded` against `.cc/temp/v7b/corpus-answers` under the
comparison `post-accept-corpus.sh` uses, and each root's answer bytes
were identical in every run, binary and variant (`answers-all.txt`, made
by `compare-answers.py`).

**Machine state.** Every run throttled: the core throttle counter rose by
954 to 15,034 per run across all receipts, and the package reached
100 °C within seconds of a run starting.

In the round-2 huge-page runs the state is controlled, not assumed:
- Before each run, the runner waited for a package reading below 60 °C,
  for at most 6 minutes.
- The reading logged just before each launch was 59–64 °C; two of the
  twelve were below 60 °C.
- Each run's effective clock is recorded as user cycles divided by user
  time.

## Summary against the study

"In path" below is the cool-run time that the lever's code takes on the
request thread. Removing all of that code is the most the lever could
save; it is not a gain. Only the huge-page figure is a measured gain.

| Lever (study section 4) | Study's gain | Measured | Source |
| --- | --- | --- | --- |
| Huge pages (`glibc.malloc.hugetlb=1`) | 2–5 s | **gain 2.70–4.29 s** of wall time in six complete pairs (at most 1.9% clock difference within a pair); inside the study's range | section 1 |
| Integer keys and `Place`-built nodes (string keys, `Graph::storage`, step and node text interning) | 3–5 s | **6.26 s** in path (solve 4.92 s, facts 1.35 s; attribution range 6.24–6.34 s) | LBR, rules L1–L2 |
| Access-opening probes (`solve.rs:2749–2793`) | 1.5–2.5 s | **1.56 s** in path (range 1.55–1.56 s) | LBR, rule L3 |
| Value-set clone per new edge | 0.5–1 s | **0.37 s** in path, below the study's range | LBR, rule L4 |
| Catch-derived lookups | 1–2 s | **1.18–1.22 s** in path: 1,058,169 of 5,206,911 access calls; 4.15–4.30% of solving | census probe |
| Answer before the free (`execute_then`) | 1.3 s | **1.72 s** of `Graph` and `Facts` drops, all **before** the answer is written; under the credit rule, 0 s comes off any forecast | DWARF timeline |
| Fact tape | 3–4 s | the fact walk (`Facts::file`) takes **4.57 s** in path, of which **4.09 s** is outside the L1–L2 samples (range 4.07–4.27 s) | LBR |
| Cycle collapsing | 3–7 s | unfiltered copy edges form SCCs holding **49,540 nodes (0.63%)** and **8.2% of entries**; in 22 of them a full slot's kept values are at risk | section 4 |
| Demand-driven facts | — | the kill rule is met: the hub roots' seeds already hold a full slot, and their cones hold **80.4% of entries and 6,463 full slots** (stored in-edges alone: 65.9% and 6,208) | section 3 |

Two costs that the study does not list (LBR):
- `Edges::add` takes 17.99% of solve, about 5.09 s, plus 0.32 s in facts.
- `Graph::include` / `ValueSet::insert` take 13.35% of solve, about
  3.78 s.

## 1. Huge pages

THP is `always [madvise] never`, defrag `madvise`, and `vm.nr_hugepages` is 0
(left as it was), so `hugetlb=2`, which needs reserved pages, gets none.

**Command Center disables THP for everything it starts.** Its server
process (`bun run start`) has `THP_enabled: 0` in `/proc/<pid>/status`
(`PR_SET_THP_DISABLE`). Every descendant inherits that, including agent
shells, measured runs and any service they start. The user's terminal
shells and `gnome-shell` have `THP_enabled: 1`. Under Command Center,
`GLIBC_TUNABLES=glibc.malloc.hugetlb=1` did nothing: `AnonHugePages` stayed
at 0 kB, the run took 340.0 G instructions, and the answer was identical
(receipts `runs/ccthpoff-*`, `hp-pairs-ccthpoff.log`).

For every run below, `.cc/temp/t30/thp-on.py` clears the flag with
`prctl(PR_SET_THP_DISABLE, 0)` and then executes the owner's
`profile-run.sh`. Both variants run through it, and every sample showed
`THP_enabled:1`. glibc's default never calls `madvise`, so the default
variant stays at 0 kB.

The runner is `hp-pairs2.sh`, with log `hp-pairs2.log` and one receipt
directory per run in `runs/hp2-<root>-p<pair>-<variant>-<time>/`. Each
run:
- starts after the cool-down wait described under "Machine state";
- goes through `profile-run.sh`, for wall, user and sys time,
  instructions (user and kernel) and peak RSS (GNU time's maximum);
- has a `perf stat` attached to the query process for user and kernel
  cycles, dTLB misses and page faults;
- samples `/proc/<pid>/smaps_rollup` every 2 s for `AnonHugePages`.

Each pair is two consecutive runs of one root; the order alternates
between pairs. MB means 10⁶ bytes throughout.

| Run | °C before | Wall s | User s | Sys s | Instr G user / kernel | Cycles G user / kernel | Clock GHz (cycles:u ÷ user s) | dTLB load / store misses M | Page faults M | Peak MB | AnonHugePages MB |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `module-const` p1 default | 62 | 44.81 | 53.14 | 3.34 | 323.4 / 17.1 | 226.2 / 13.5 | 4.257 | 257.4 / 68.9 | 2.09 | 6,678 | 0 |
| `module-const` p1 hugetlb=1 | 62 | 42.11 | 49.65 | 3.70 | 323.6 / 19.0 | 210.7 / 15.3 | 4.244 | 152.1 / 37.5 | 1.06 | 6,700 | 1,837 |
| `observe-target` p1 default | 64 | 44.49 | 52.30 | 3.46 | 323.4 / 17.1 | 227.4 / 13.8 | 4.347 | 257.1 / 68.7 | 2.09 | 6,672 | 0 |
| `observe-target` p1 hugetlb=1 | 62 | 40.20 | 49.43 | 2.55 | 323.6 / 10.4 | 212.6 / 10.0 | 4.300 | 148.1 / 33.9 | 0.94 | 6,682 | 2,208 |
| `module-const` p2 hugetlb=1 | 59 | 40.85 | 50.11 | 2.41 | 323.7 / 10.1 | 215.9 / 9.8 | 4.309 | 160.2 / 31.1 | 0.91 | 6,678 | 2,160 |
| `module-const` p2 default | 60 | 44.98 | 53.31 | 3.52 | 323.5 / 17.1 | 231.9 / 13.9 | 4.349 | 264.6 / 69.3 | 2.10 | 6,717 | 0 |
| `observe-target` p2 hugetlb=1 | 59 | 40.74 | 49.93 | 2.42 | 323.5 / 10.2 | 212.6 / 9.7 | 4.258 | 156.7 / 31.6 | 0.93 | 6,750 | 2,305 |
| `observe-target` p2 default | 61 | 44.80 | 53.64 | 3.51 | 323.4 / 16.8 | 228.7 / 13.7 | 4.264 | 256.9 / 68.6 | 2.09 | 6,670 | 0 |
| `module-const` p3 default | 62 | 44.70 | 53.28 | 3.52 | 323.6 / 17.2 | 225.1 / 13.7 | 4.224 | 256.1 / 69.0 | 2.13 | 6,681 | 0 |
| `module-const` p3 hugetlb=1 | 62 | 40.83 | 50.18 | 2.56 | 323.5 / 10.6 | 215.3 / 9.9 | 4.292 | 146.1 / 34.6 | 0.94 | 6,668 | 2,166 |
| `observe-target` p3 default | 63 | 44.14 | 51.97 | 3.56 | 323.4 / 17.1 | 226.4 / 13.9 | 4.357 | 256.8 / 69.0 | 2.12 | 6,676 | 0 |
| `observe-target` p3 hugetlb=1 | 61 | 41.07 | 50.66 | 2.57 | 323.5 / 10.2 | 216.5 / 9.8 | 4.274 | 161.7 / 34.9 | 0.91 | 6,679 | 2,240 |

| Pair | Wall gain s | User gain s | Clock difference within the pair |
| --- | --- | --- | --- |
| `module-const` p1 | 2.70 | 3.49 | 0.3% |
| `module-const` p2 | 4.13 | 3.20 | 0.9% |
| `module-const` p3 | 3.87 | 3.10 | 1.6% |
| `observe-target` p1 | 4.29 | 2.87 | 1.1% |
| `observe-target` p2 | 4.06 | 3.71 | 0.1% |
| `observe-target` p3 | 3.07 | 1.31 | 1.9% |

Result:
- **Time.** `hugetlb=1` gains 2.70–4.29 s of wall time per pair
  (`module-const` 2.70–4.13 s, `observe-target` 3.07–4.29 s), which is
  inside the study's 2–5 s.
- **Memory and counters.**
  - It puts 1,837–2,305 MB of the heap on 2 MB pages.
  - User cycles fall from 225.1–231.9 G to 210.7–216.5 G (−6.0% on the
    means).
  - dTLB load misses fall from 256–265 M to 146–162 M, and store misses
    from 68.6–69.3 M to 31.1–37.5 M.
  - Page faults fall from 2.09–2.13 M to 0.91–1.06 M, and kernel
    instructions from 16.8–17.2 G to 10.1–10.6 G.
- **The one exception** is `module-const` p1, which spent 19.0 G kernel
  instructions and 3.70 s in the kernel. That is consistent with
  compaction at fault time under defrag `madvise`, and it is the pair with
  the smallest gain.
- **Unchanged.** User instructions (323.4–323.7 G) and peak RSS (default
  6,670–6,717 MB, hugetlb=1 6,668–6,750 MB) are unchanged, and the answers
  are byte-identical.

Round 1's runs (`hp-pairs.log`, `hp-cycles.log`, `runs/hp-*`, `runs/cyc-*`)
did not control machine state, so their wall times are not used. Its
single `hugetlb=2` run (`runs/hp-hp2-module-const-1`, 44.89 s, 0 kB
`AnonHugePages`) behaved as the default, as expected with no reserved
pages.

## 2. Profile of `module-const`

Three profiles of the line-table build, each run from the corpus directory
with `--limit all`, all `SAME as recorded`:

| Profile | Command | Run | Used for |
| --- | --- | --- | --- |
| `runs/perf-self-module-const` | `perf record -F 999` | cool, 43.78 s | top self symbols |
| `runs/perf-dwarf-module-const` | `perf record --call-graph dwarf,32768 -F 97` | cool, 44.32 s | the tail after solving (`tail-timeline.py`, `tail.txt`) |
| `runs/perf-lbr-module-const` | `perf record --call-graph lbr -F 499` | hot, 100.3 s | every lever share except the catch probe (`lbr-levers5.py`, `levers5.txt`) |

**How the LBR samples are read.**

- **The sampled instruction is the leaf.** An LBR call stack lists the
  most recent call's target entry first and the recorded call sites
  (branch sources) below it. The sampled IP comes from a second dump of
  the same samples (`perf script -G`, `script-ip.txt`, one line per sample
  in the same order). Four cases:

  | Case | Samples | Treatment |
  | --- | --- | --- |
  | The IP is in the first entry's function | 58,131 | it replaces that entry |
  | The IP equals a deeper recorded call site (round 3 prepended these and invented a caller) | 399 | the entries above are a call just made or returned from; they are dropped, and that frame becomes the IP |
  | The IP is in a deeper entry's function at another address (ambiguous) | 238 | the stack is cut at the first such frame, as above |
  | The IP is in no function the stack lists | 2,531 | **unattributed** (owner's ruling after round 4): the sample stays in its phase's count and matches no rule. Prepending it could invent a caller, as round 4 did |

  Of the phase samples, 1,216 in solve (1.05 s) and 394 in facts (0.37 s)
  are unattributed; 103 and 57 are ambiguous cuts.
- **Caller lines.** A caller frame's own line is `addr2line -i`'s
  outermost entry for its recorded branch-source address, the call
  instruction itself. The leaf's own line is the sampled IP's.
- **Phases match the census timers they are scaled by**, on the request
  thread (the one with `Solver` frames; `solve::solve` and `search` are
  inlined into the request function):
  - **Facts** runs from the first `Facts` sample through the last
    `malloc_trim` sample, because the facts timer includes
    `release_free_memory()`, with its 79 `malloc_trim` samples: 8,705
    samples.
  - **Solve** runs from there through the last sample with a `Solver`
    frame or the `Solver` drop, because the solve timer includes the
    solver's destructor (608 drop samples): 32,681 samples.
- **Stacks are complete.** None of the solve-period samples lacks the
  request frame, and the deepest has 31 entries, below the 32-entry depth
  limit.
- **Scaling.** The run was hot, so only its shares are used. Each share is
  multiplied by the median of the 12 round-2 census runs, whose timers
  sit at the same places and carry no probe: solve 28.3 s (range
  28.01–28.90), facts 8.25 s (range 8.04–8.49).
- **Own crate.** A frame belongs to this crate when the first crate in its
  Rust v0 symbol is `typescript_parser`.

**Rules** (`lbr-levers5.py`; L1–L4b were also in round 4's `lbr-levers4.py`):
- **L1a** — any frame is `Graph::storage`.
- **L1b** — any frame is `Key`'s `PartialEq::eq`, `Ord::cmp`,
  `Equivalent::equivalent`, `Clone::clone` or `Hash::hash`, or the
  `Storage` key equivalence.
- **L1c** — the leaf is SipHash itself: `core::hash::sip`, or
  `RandomState`'s `BuildHasher::hash_one`. The stack has neither
  `Watches::owner_part` nor an L2 frame. Round 3 also matched any leaf
  whose name merely mentioned `RandomState`, such as hash-table insertion
  and resizing.
- **L2** — any frame is `Graph::step_id`, `StepIndex::find` or `intern`,
  `Steps::intern` or `key`, `Texts::intern`, `Nodes::push`,
  `intern_place`, `find_place_of` or `intern_text`.
- **L3** — some `Solver::access` frame's own line is in
  `solve.rs:2749–2793`, the opening probes. This includes the self time
  there and everything called from there: `Solver::key_operand` at
  `:2781`, `Watches::first`, and the map and set probes.
- **L4a** — a `ValueSet` clone frame called from `solve.rs:1099` (the
  replay over an edge into an unknown) or `graph.rs:3338`, inclusive.
- **L4c** — the clone inlined in `Graph::link` with `Graph::link` itself as
  the leaf (round 5): the sampled instruction's own line is
  `graph.rs:3338`, and its inline chain (`addr2line -f -i`) contains a
  `clone`, such as `ValueSet`'s `Clone::clone` or a vector or B-tree
  clone.
- **L4b** — the clone inlined in `Graph::link`: a leaf outside this crate
  whose first frame of this crate is `Graph::link` at `graph.rs:3338` or
  `:3342`.
  - At `:3338`, `for origin in self.values[from].clone()`, the leaf is a
    B-tree `clone_subtree`, an allocation, a copy, or the B-tree's
    consuming iteration (`dying_next`, which frees the copy as it walks
    it).
  - At `:3342`, the loop's end, the leaf is the free of the copy.
  - The `dying_next` samples (37) are listed separately, because part of
    them is iteration that a borrowed walk would still do.
- **Own row** — `Watches::owner_part`, called from later lines of
  `Solver::access` (`:2878`, `:2900`, `:2984`, `:3162`) and from
  `:1790`. It is neither an opening probe nor string-key hashing.

Overlaps between the rules:
- **Solve:** L1–L2, L3 and L4 share no samples, and the `owner_part` row
  shares none with them.
- **Facts:** 508 samples match both `Facts::file` and L1–L2, about
  0.48 s.

Seconds are samples × 28.3 s ÷ 32,681 in solve, and samples × 8.25 s ÷
8,705 in facts.

**Remaining uncertainty** (owner's ruling after round 4), per rule, as
"+u / −a" in the table:
- **u** is the unattributed samples that would match the rule if their IP
  were prepended, so the rule could gain up to u.
- **a** is the ambiguous cut samples the rule counts, so it could lose up
  to a.

| Rule | Solve samples (of 32,681) | Share | Facts samples (of 8,705) | Share | Seconds in path (solve + facts) | Uncertainty, solve; facts (samples) | Uncertainty, seconds | Study's gain |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| L1a `Graph::storage` | 1,773 | 5.43% | 576 | 6.62% | 1.54 + 0.55 | +34 / −11; +14 / −8 | +0.04 / −0.02 | |
| L1b `Key` and `Storage` comparison, cloning, hashing | 1,379 | 4.22% | 351 | 4.03% | 1.19 + 0.33 | +8 / −1; +0 / −0 | +0.01 / −0.00 | |
| L1c SipHash elsewhere | 369 | 1.13% | 328 | 3.77% | 0.32 + 0.31 | +9 / −0; +2 / −0 | +0.01 / −0 | |
| L2 interning | 3,383 | 10.35% | 741 | 8.51% | 2.93 + 0.70 | +20 / −3; +18 / −2 | +0.03 / −0.00 | |
| **L1+L2 union (integer keys and `Place` nodes)** | **5,678** | **17.37%** | **1,420** | **16.31%** | **4.92 + 1.35 = 6.26** | +59 / −15; +32 / −10 | **+0.08 / −0.02** | 3–5 s |
| **L3 opening probes** | **1,801** | **5.51%** | 0 | — | **1.56** | +2 / −10; 0 | **+0.00 / −0.01** | 1.5–2.5 s |
| … of which `Solver::key_operand` | 292 | 0.89% | | | 0.25 | 0 | 0 | |
| **L4 clone per new edge (L4a 225 + L4b 146 + L4c 52 in solve; L4c 9 in facts)** | **423** | **1.29%** | **9** | **0.10%** | **0.37 + 0.01 = 0.37** | +2 / −2; 0 | **±0.00** | 0.5–1 s |
| … of which `dying_next` | 37 | 0.11% | | | 0.03 | 0 | 0 | |
| `Watches::owner_part` (own row) | 1,117 | 3.42% | 0 | — | 0.97 | +12 / −5 | +0.01 / −0.00 | — |
| `Solver::access`, any frame | 10,998 | 33.65% | | | 9.52 | +228 / −33 | +0.20 / −0.03 | |
| **`Facts::file`, any frame (the fact walk)** | | | **4,824** | **55.42%** | **4.57** | +193 / −32 | +0.18 / −0.03 | 3–4 s (fact tape) |
| … without the samples it shares with L1–L2 | | | 4,316 | 49.58% | 4.09 | +191 / −26 | **+0.18 / −0.02** | |
| `Edges::add`, any frame | 5,879 | 17.99% | 341 | 3.92% | 5.09 + 0.32 | +18 / −30; +7 / −2 | +0.02 / −0.03 | — |
| `Graph::include` / `ValueSet::insert`, any frame | 4,364 | 13.35% | 46 | 0.53% | 3.78 + 0.04 | +44 / −10; +21 / −0 | +0.06 / −0.01 | — |
| glibc allocator leaf | 1,611 | 4.93% | 785 | 9.02% | 1.40 + 0.74 | +40 / −7; +25 / −2 | +0.06 / −0.01 | — |

These ranges are sensitivity to the two stated stack treatments: leaving
unmatched samples out against assigning them through their recorded
frames, and allowing for the counted ambiguous cuts. No lever's range
exceeds 0.26 s. A missing caller could escape both treatments, so the
ranges are not a bound on attribution error. The broader totals are the
unattributed samples themselves: 1.05 s in solve and 0.37 s in facts.

**Catch-derived lookups** (round-4 census probe; the profile cannot
separate them, because they run the same code as every other access).
`census-patch4.py` works as follows:
- **Reset.** The probe resets its labels before fact collection, so
  transfers that collection makes through a catch binding keep their
  labels into solving. Round 3 reset at solve entry and lost them.
- **Labelling.** A (slot, origin) arrival is labelled when it crosses an
  edge whose step is `catch` (a catch clause's binding transfer). It is
  also labelled when it comes from a labelled (slot, origin) over an
  identity-transferring edge: the solver's arrival loop, or
  `Graph::link`'s initial transfer, in facts or in solving.
- **Exact target.** The labelling context names the exact (slot, origin)
  that the transfer includes. A marker that `Graph::fill` creates while
  that context is active, or an unknown converted to its reason's marker,
  is not labelled. In round 3 a marker could inherit the label.
- **New paths.** Arrivals made by any other rule start unlabelled, as
  V4f's provenance probe did.
- **Not labelled.** A catch clause with a destructuring pattern receives
  its value over an unstepped edge.
- **Counting and timing.** Every `Solver::access` call is counted, and the
  outermost call is timed, by whether the receiver identity's arrival in
  the operation's receiver slot is labelled.

In all 12 census runs:
- 5,206,911 access calls, of which 1,058,169 are catch-labelled. V4f's
  probe counted 1,058,169 of 5,156,417 on its frozen candidate.
- 1,341,325 labelled arrivals.
- The catch-labelled calls take 1.280–1.321 s of the 9.61–9.88 s of timed
  access, which is 13.1–13.6%.
- That is 4.15–4.30% of the probe build's solve phase (30.35–31.16 s).
  At the uninstrumented 28.3 s this is **1.18–1.22 s** in path.

This time is inclusive access time, so it overlaps L3, the `owner_part`
row and the L1–L2 samples inside access.

**The tail after solving** (DWARF, cool run, request thread 2502979; the
last `Solver` sample is at 41.797 s):

| Interval | Duration | Samples | Content |
| --- | --- | --- | --- |
| last `Solver` sample → first search sample | 0.525 s | 50 | the `Solver` drop (46 drop samples) |
| search | 0.114 s | 11 | witness search |
| end of search → the answer | **1.722 s** | 167 | `Graph` (78) and `Facts` (25) drops, `ValueSet` and `Key` drops, glibc free; 145 drop samples, 21 allocator leaves with truncated stacks |
| after the answer is written | 0 s | 0 | the process ends |

All of today's tail lies before the answer is written; nothing comes
after it. Moving the 1.72 s of drops after the answer would shorten the
time to the answer by up to 1.72 s. The process would end no sooner
unless it exited without freeing. Under the owner's rule (credit only time
after the answer is written), the forecasts below credit this lever 0 s.

**Top self time** (`perf-self`, all threads; for reference only):
`Edges::add` 8.4%, `Solver::propagate` 5.1%, `Lexer::next_controlled` 4.9%
(loading and parse-ahead), `ValueSet::insert` 3.5%, `Ast::walk` 2.7%,
SipHash `write` 2.7%, `memcmp` 2.3%, `SourceText::utf16_offset` 2.3%,
`_int_malloc` 2.1%, `StepIndex::find` 2.1%, `Graph::include` 2.1%.

## 3. Cone census

`census-patch4.py` adds throwaway hooks to a scratch copy:
- right after solving, before root setup: the digest (section 5) and the
  SCCs (section 4);
- at the request end: the digest again, and the cone.

Every census scan is outside the timed phases. Each of the six roots ran
twice through `profile-run.sh` (`census-runs4.sh`; receipts
`runs/census4-{a,b}-<root>/stderr.txt`, `t30:` lines). Both runs of every
root print the same cone and SCC lines, and they equal round 3's. After
solving the graph holds:
- 7,843,584 nodes and 18,553,812 edges;
- 26,824,175 value-set entries and 7,589 full slots;
- 3,353,358 steps;
- 5,512 distinct file names among node locations.

These counts are the same for every root. At the request end,
`class-returns`' view adds one edge and two entries.

**How the cone is computed** (`Graph::t30_cone`). The seeds are every node
that a walk of this request's search processes after its visited check
(the root's walk, the guard's walk, a `--sinks` relay walk, and the walk
that root setup of a selected read runs), every hub that `neighbors`
expands, and the root. Three closures are computed, each to a fixpoint:

- **E, stored in-edges only:** for a cone node, the source of every edge
  stored into it (any filter).
- **R1:** E, plus the operands of a relay unknown and the search-only
  origins in `report_sources`. These two are transitions without a stored
  edge (`add_relay_operand` records an operand without an edge).
- **The study's cone, R1–R4:** R1 plus three rules.
  - **R2, operations touching it.** For each operation any of whose slots
    is in the cone, its control slots join:
    - **calls:** control slots are the callee, instance and receiver;
      touched slots also include the value, `invoked` and the arguments;
    - **property operations:** each is grouped with the operations the
      solver derived from it (`Solver::written`, 1,597 links) and the one
      it resolved to (`Solver::resolved_keys`, 707 links). That gives
      805,996 groups from 807,593 operations. A group's control slots are
      every member's receiver and every key slot the solver can read for
      a member: the dynamic key (`runtime_keys`), the `in` key
      (`memberships`) and the key operand (`key_operands`), each with its
      key-value slot (`key_values`);
    - **initializations:** receiver, key operand and its key-value slot;
    - **deletions:** receiver and key;
    - **iterations, resolutions and conversions:** the operand;
    - **copies:** the source;
    - **pattern defaults:** the read;
    - **`__proto__` initializers and `super` lookups:** both slots.

    The index holds 1,571,422 operations.
  - **R3, owners.** For each owner O of a cone node, every owner and not
    only the first, O and every slot whose solved values hold O join. A
    slot's owners are the origins it is storage of (`owned`), the
    functions it is a parameter of (fixed, rest, receiver, `arguments`,
    `new.target`), and the classes it is a construction receiver or input
    of. There are 1,379,520 slot-owner pairs, and 155 slots have more than
    one owner.
  - **R4, hub partners.** A hub node brings both hubs of its pair and the
    pair's origin.

**Approximation and its direction.**
- **E involves no approximation.**
- **R1's extra transitions** can only add nodes. They make R1 an upper
  bound of closure over stored edges alone, and E is the exact figure.
- **R2 is a lower bound** in one respect: it does not cover tables that
  only the solver keeps (watch tables, built-in method summaries,
  iteration protocol reads, implicit conversion requests).
- **R2 is an upper bound** in another: it takes all three key slots where
  the solver reads the first present one, and it groups derived and
  resolved operations.
- **The kill-rule verdict depends on none of these.** Both hub roots'
  seeds, the nodes their own search visits, already contain a full slot.
  Their exact E closure holds 65.9% of entries and 6,208 full slots.

| Root | Seeds: nodes, full | E: nodes, entries, files, full | R1: nodes, entries, full | Cone R1–R4: nodes | entries | files | full slots |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` | 12, 0 | 12, 18, 5, 0 | 12, 18, 0 | 983 | 1,936 (0.007%) | 17 | 0 |
| `gateway-returns` | 35, 0 | 37, 39, 4, 0 | 37, 39, 0 | 4,105,811 (52.3%) | 21,572,599 (80.4%) | 4,874 (88.4%) | 6,463 (85.2%) |
| `predicate-mode` | 3, 0 | 3,129,681, 17,667,995 (65.9%), 4,681, 6,208 | 3,206,099, 17,946,984 (66.9%), 6,211 | 4,105,811 | 21,572,599 (80.4%) | 4,874 | 6,463 |
| `factory-deps` | 8, 0 | 8, 14, 3, 0 | 8, 14, 0 | 27 | 33 | 3 | 0 |
| `class-returns` (hub) | 13,153, 1 | 3,131,744, 17,680,938 (65.9%), 4,681, 6,208 | 3,206,103, 17,947,047 (66.9%), 6,211 | 4,105,811 | 21,572,601 (80.4% of 26,824,177) | 4,874 | 6,463 |
| `module-const` (hub) | 13,148, 1 | 3,131,744, 17,680,936 (65.9%), 4,681, 6,208 | 3,206,103, 17,947,045 (66.9%), 6,211 | 4,105,811 | 21,572,599 (80.4%) | 4,874 | 6,463 |

The full slot among both hub roots' seeds is
`src/lib/shared/route-resolution.ts:194:3` (a `variable` slot).

The census also prints a digest of each cone's node set:
- `module-const` and `class-returns` close on the same set (`f1a8e823…`).
- `gateway-returns` (`be837d88…`) and `predicate-mode` (`00f3f6f5…`)
  close on sets of the same size whose members differ.

**Kill rule.** The study rules demand-driven facts out if either hub
root's cone holds more than about 30% of entries or contains a full slot.
Both hub roots' cones hold 80.4% of entries and 6,463 of the 7,589 full
slots, so the rule is met on both counts. Even the exact E closure and the
seeds alone meet it.

## 4. Cycles

`Graph::t30_scc` is an iterative Tarjan computed right after solving and
before root setup, so no view edge enters. Its output is identical in all
36 census runs of rounds 2 to 4.

The population is the **unfiltered copy edges**: an edge with filter
`All` whose target is not a terminal. `Graph::link` copies values only
into a non-terminal; an outbound hub, an unknown or the thrown exit
receives none. These edges include edges between hubs, which carry
markers. Two further rows show what each excluded edge kind would add.

| Edges | Count | Non-trivial SCCs | Nodes in them | Sizes (count) | Entries in members | If each member held its component's union | Members differ | With a full member | Union above 256 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **unfiltered copy edges** | 12,187,300 | **6,674** | **49,540** (0.63%; 5,606 hubs) | 2: 3,826; 3–4: 1,564; 5–16: 662; 17–256: 619; 257–4,096: 3 (3,390, 359, 325) | 2,201,133 (8.2%) | 3,943,837 | 22 | 78 (1,045 full members) | 22 |
| + `All` edges into terminals | 17,072,796 | 437,347 | 2,898,681 (929,563 terminals) | … > 4,096: 2 (1,347,941 and 13,070) | 15,869,404 | — | 146,086 | 906 | 73 |
| + filtered edges into non-terminals | 13,220,962 | 6,723 | 50,985 | … 257–4,096: 6 (largest 3,426) | 2,309,274 | 5,942,717 | 92 | 93 | 40 |

Edges into terminals copy nothing, so the second row's giant component
does not describe what collapsing would merge. It is shown only as the
figure round 1 reported.

In the copy-edge population, 6,652 of the 6,674 components already hold
identical sets in every member. In the other 22 the members differ, every
one of them contains full slots, and its union exceeds the 256-value cap.
The largest has 3,390 nodes, a 768-value union and 639 full members.
Collapsing those 22 would change which values a full slot keeps. That
identifies a risk to retained values. **No collapsed solver was run, and
no answer was compared.**

## 5. Solution digest

`Graph::t30_digest` hashes with `DefaultHasher::new()` (SipHash-1-3 with
fixed zero keys, so the result is fixed for one binary). It has four
components, combined into one.

**Framing.** Every table and every variable-length list is written with a
tag naming it and its length, and every optional part with a presence
byte. So no two different tables produce the same input. For example, an
entry cannot move between the full and standing tables, or between two
nodes' lists, and leave the input unchanged; round 3 wrote neither tags
nor lengths.

**What it covers.**

- **nodes:** per node in id order, its whole public site as serialized
  (kind, role, name, property key, key kind, key class, owner kind and
  location, location), report, role, its unknown record (reason, location,
  message as made) and, for an unknown, the message an answer reports
  (`Graph::message`);
- **edges:** per edge in creation order, its endpoints, filter and the full
  serialized content of its step (name, index, key, key kind, key class,
  location);
- **values:** per slot in id order, its values in stored order;
- **search tables:** every table that search can read besides nodes,
  edges and values. That set is derived, not chosen:
  `reachable-fields.py` follows every `graph.…` use in `search.rs` through
  the bodies of the Graph methods it reaches, with the dot and the name
  allowed to be split across lines. Its output is `reachable-fields.txt`:
  28 fields, from 25 Graph methods. Round 3's scan missed the multiline
  `relays` and `escape_reasons`, both of which the digest already hashed.
  The component hashes:
  - full and standing slots with their unknowns and step contents;
  - relays, and report edges and sources;
  - the thrown exit and thrown sites;
  - functions and calls;
  - dispatched pairs, super calls, captured slots, callback calls and the
    authored-call count;
  - hubs and escape reasons;
  - callables, constructors and nullish origins;
  - allocation kinds;
  - every step's content in id order (the whole step table);
  - `key_classes`, `handlers` (each file's exception regions: position,
    target, function) and `markers`;
  - the per-place `messages` table by location;
  - primitive kinds.

**What it does not cover:**
- the payload of a primitive kind (only its variant is hashed), which
  search cannot reach;
- Graph tables that search cannot reach (operation records and solver
  tables), which act only through the edges and values above;
- the `Facts` tables outside the graph that resolve the selection to a
  root, whose effect the census prints as the root id.

Within that coverage, equal digests mean every table search can read from
the graph is equal. The reachability is a static, name-based analysis of
`graph.rs` and `search.rs` (`Graph` has no impl block elsewhere). It can
include more than search reads, but it does not leave out a name that
search reaches through Graph methods.

| Root | After solve: run a = run b | nodes | edges | values | search tables | Request end: run a = run b |
| --- | --- | --- | --- | --- | --- | --- |
| `observe-target` | `975ec844131c3d9a` | `f6e5c6c5…` | `3b42537d…` | `99800c54…` | `9f24c948…` | `975ec844131c3d9a` |
| `gateway-returns` | `48d98eb86efe9074` | `beddd765…` | `1c42f970…` | `e3ff0835…` | `1cf3b056…` | `48d98eb86efe9074` |
| `predicate-mode` | `9cb72ef2e51aeff9` | `b5199604…` | `c386a6ac…` | `7a890acd…` | `263eef61…` | `9cb72ef2e51aeff9` |
| `factory-deps` | `2a5ce66637495d09` | `ce3f0d3a…` | `1c42f970…` | `e3ff0835…` | `1cf3b056…` | `2a5ce66637495d09` |
| `class-returns` | `13f1ad80ed166e44` | `dd3a7911…` | `fe518f7d…` | `f5f8ecb5…` | `f1925c6d…` | `5382dc764907c7d7` |
| `module-const` | `4b5374173091e1bd` | `668d84ed…` | `fe518f7d…` | `f5f8ecb5…` | `f1925c6d…` | `4b5374173091e1bd` |

**Each root's two runs on one binary give the same digest**, both after
solving and at the request end. The round-2 and round-3 binaries' digests
also repeated per root. The digest differs between roots by design, as the
owner ruled after round 1. Fact collection reads the selection:
- `facts.rs:1174`, `selected_binding`;
- `:3839`, `match_selected_read`;
- `:7803`, the selected token's slot ("A public selection is itself a
  consumer");
- `:1244`, `select_denoted`.

Roots in the same file share their edge, value and search-table digests
but differ in nodes. `class-returns`' digest changes at the request end
because its root setup adds a view. Identity for a later increment is
therefore proved root by root, with six digests.

## Revised estimates

**Baseline:** the six round-2 default runs, 44.14–44.98 s direct.

The ranking by measured time in path:

| Rank | Lever | Time | What it is |
| --- | --- | --- | --- |
| 1 | Integer keys and `Place` nodes | 6.26 s (6.24–6.34) | in path |
| 2 | Fact walk, outside L1–L2 | 4.09 s (4.07–4.27; 4.57 s with the overlap) | in path |
| 3 | Huge pages | 2.70–4.29 s | measured gain |
| 4 | Free before the answer | 1.72 s | before the answer, so 0 s credited |
| 5 | Opening probes | 1.56 s (1.55–1.56) | in path |
| 6 | Catch-derived lookups | 1.18–1.22 s | in path; overlaps 5 and 1 inside access |
| 7 | Clone per new edge | 0.37 s | in path |

Outside the study's list: `Edges::add` (5.41 s) and `Graph::include` /
`ValueSet::insert` (3.82 s).

Ranges add lower bounds to lower bounds and upper bounds to upper bounds.
Two readings follow.

**A. Measured bounds only.**
- Huge pages count at their measured gain.
- Every in-path lever counts as 0 up to its whole time in path.
- The fact tape counts only the walk outside the 0.48 s it shares with
  L1–L2.
- Paths are the attributed figures. With each lever at the top of its
  range under the stated stack treatments instead, every upper bound
  below rises by at most 0.26 s. The unattributed samples (1.05 s in
  solve, 0.37 s in facts) are the broader totals.
- Catch-derived lookups are not added, because their time lies inside
  `Solver::access` together with L3 and part of L1–L2.

**B. The study's estimates, capped at the measured path.**
- Keys and nodes: 3–5 s, within the 6.26 s path.
- Probes: 1.5–1.56 s (the study's 1.5–2.5 s, capped).
- Clones: 0.37 s (the study's 0.5–1 s exceeds the 0.37 s path).
- Fact tape: 3–4 s, within its 4.09 s non-shared path.
- Catch is not added, for the same overlap.

The free is credited 0 s in both readings.

| Direct request | Gains, low – high | Reached, from 44.14–44.98 s |
| --- | --- | --- |
| A, study steps 2–6 (huge pages, keys and nodes, probes, clones) | 2.70 – 12.48 s | **31.7 – 42.3 s** |
| B, study steps 2–6 | 7.57 – 11.22 s | **32.9 – 37.4 s** |
| A, plus the fact tape | 2.70 – 16.57 s | **27.6 – 42.3 s** |
| B, plus the fact tape | 10.57 – 15.22 s | **28.9 – 34.4 s** |

Limits of these sums:
- **Overlap.** Huge pages overlap every other lever, because fewer TLB
  misses make the same paths cheaper, so the sums overstate the upper
  bound. L1–L2, L3 and L4 share no samples in solve. In facts, L1–L2 and
  the fact walk share 508 samples, which reading A excludes from the tape.
- **Catch-derived lookups (1.18–1.22 s)** are a subset of access time. If
  that lever removed time outside L3 and L1–L2, the upper bounds would
  grow by at most that amount.
- **The free (1.72 s)** is not in any row. It would shorten the time to
  the answer, not the time to the process's end.

**Warm service.** Not measured here. The service runs the request in
`session.execute`, where `value_flow::search` drops `Facts` and the graph
before returning (`src/project/semantic/value_flow.rs`). It builds its
response only after `execute` returns (`src/service/mod.rs:1743`). So
today the service delivers after the same 1.72 s free as direct mode.

A warm request skips loading, which took 5.76 s before the request in the
cool DWARF run and 6.07–6.27 s in V7's census. On the assumption that the
service adds nothing beyond that, today's warm request is about
44.14 − 6.27 to 44.98 − 5.76 = **37.9–39.2 s**.

The same levers and credits apply, so the free counts 0 s here too:

| Warm request | Gains, low – high | Reached, from 37.9–39.2 s |
| --- | --- | --- |
| A, study steps 2–6 | 2.70 – 12.48 s | **25.4 – 36.5 s** |
| B, study steps 2–6 | 7.57 – 11.22 s | **26.7 – 31.7 s** |
| A, plus the fact tape | 2.70 – 16.57 s | **21.3 – 36.5 s** |
| B, plus the fact tape | 10.57 – 15.22 s | **22.7 – 28.7 s** |

Reached times are rounded half up to 0.1 s; several warm results fall
exactly on .x5 (for example 37.87 − 11.22 = 26.65).

Moving the service's free after delivery would shorten each warm request's
time to the answer by up to 1.72 s more.

A service that an agent starts under Command Center inherits THP
disabled, which takes the huge-page gain to 0 unless the flag is cleared.

## Receipts

Under `.cc/temp/t30/`:
- **Round-5 script and receipt:** `lbr-levers5.py`,
  `runs/perf-lbr-module-const/levers5.txt`.
- **Round-4 scripts:** `census-patch4.py`, `make-census4.sh`,
  `census-runs4.sh`, `lbr-levers4.py`, `reachable-fields.py`.
- **Round-4 logs and receipts:** `census4-a.out`, `census4-b.out`,
  `runs/census4-*`, `runs/perf-lbr-module-const/levers4.txt`,
  `levers4--drop-ambiguous.txt`, `reachable-fields.txt`,
  `answers-all.txt`.
- **Round-2 and round-3 scripts:** `census-patch2.py`,
  `census-patch3.py`, `make-census2.sh`, `make-census3.sh`,
  `census-runs2.sh`, `census-runs3.sh`, `hp-pairs2.sh`, `thp-on.py`,
  `lbr-levers2.py`, `lbr-levers3.py`, `resolve-callsites.py`,
  `tail-timeline.py`, `compare-answers.py`.
- **Round-2 and round-3 logs and receipts:** `hp-pairs2.log`,
  `census2-*.out`, `census3-*.out`, `runs/hp2-*`, `runs/census2-*`,
  `runs/census3-*`, `runs/perf-lbr-module-const/script-ip.txt`,
  `runs/perf-dwarf-module-const/tail.txt`.
- **Round-1 (superseded):** `census-patch.py`, `make-census.sh`,
  `census-runs.sh`, `hp-pairs.sh`, `hp-cycles.sh`, `perf-levers.py`,
  `lbr-levers.py` and their logs.
- **Profiles:** `perf-profile.sh` and `perf-profile2.sh` made the three
  profiles in `runs/perf-*`.

The owner's `profile-run.sh` was used unchanged, with labels under
`../t30/runs/`.
