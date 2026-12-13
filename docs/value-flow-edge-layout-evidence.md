# Value-flow edges and adjacency: compact layout behind one owner (V7f)

Increment V7f of `docs/flow-plan.md`'s V7 section, recorded 2026-11-27. It is
the third layout step toward the 4.5 GiB request-growth ceiling (charter,
"Value-flow memory limit"): step 2 of the V7c census's "What it suggests"
(`docs/value-flow-memory-evidence.md`). No answer changes.

Pre-change binary: `.cc/temp/perf-investigation/v7e-accepted-release-tsparse`
(`a3c1c464…`, V7e's accepted bytes). One candidate, in `.cc/temp/v7f/`:

| Candidate | Source | Release binary |
| --- | --- | --- |
| 1 | `c1.diff` (`462fb0a7…`) | `c1-release-tsparse` (`6f3595f0…`) |
| 1, after review (final) | `c3.diff` (`c23f0bdd…`) | the same: the code compiled outside tests is unchanged |

**What changed after review:**
- Only `edges.rs` changed, and only in test-only code: `#[cfg(test)]`
  items, the test module, and comments.
- Each file's hunks in `c3.diff` equal `c1.diff`'s except `edges.rs`
  (compared file by file), and `diff .cc/temp/v7f/edges-c1-checked.rs
  src/project/semantic/value_flow/edges.rs` shows only those lines.
- So the release binary, answers and memory figures of candidate 1 stand
  for the final source.
- Receipts for the final source: counted work, the scaling-test mutant, and
  the checks required by owner ruling 1, point 5. Every other receipt is for
  `c1.diff`, after its last edit, unless it names the layout not chosen.

## Owner ruling 1 (2026-11-27, `ruling:341afa7e-b3fb-4fed-95cd-6485c5d64fc8`)

The review's first finding was a defect in the brief. The other three stood
and are closed below. No answer or memory figure was in question.

1. **Existing tests that assert the replaced layout may change.** Criterion
   4 reads: every existing test passes with its expected values unchanged,
   except assertions about the layout this increment replaces. The list
   under "Existing tests" below is that exception.
2. **The scaling test counts the walk:** each advance of a walk inside the
   owner, in test builds. See "Tests".
3. **The size test has a failing case,** in a scratch copy. See "Tests".
4. **The pre-change footprint is measured once,** with V7e's saved census
   binary. See "Memory".
5. **Checks:** with only tests and test-only code changed, format, lint and
   the library root were rerun. See "Receipts".
6. **The layout choice stands,** with the unexplained census footprint
   difference stated.
7. **Review scope:** remarks on process, scripts, labels or wording that do
   not bear on byte-identical outputs or the memory figures are advice.

## How edges were ordered and read before

From `HEAD`'s code:
- **`Graph::link`** pushed each new edge's id onto `outgoing[from]` and
  `incoming[to]`, so every list was in creation order. A duplicate (same
  pair, step and filter) added nothing.
- **`Solver::propagate`**, for each arrival at a slot, ran
  `for index in 0..graph.outgoing[slot].len()`. Rust evaluates that range
  once, so the arrival crossed the edges that left the slot when it began
  (V7a: "read by index up to their length when the arrival began").
  - Crossing an edge may add one from the same slot (escape linking through
    `cross`). That edge was **missed** by the arrival in progress.
  - It is not lost: `Graph::link` carries the source's values over a new
    edge when it is made, and an edge into an unknown is replayed through
    `into_unknowns`.
- **`Solver::hold`** walked a hub's outgoing edges with the same range form,
  so it also missed edges added during the walk.
- **`Graph::copy_outgoing`** cloned the list before linking, so it also
  missed edges added during the copy.
- **Search** (`search.rs`) does not change the graph. It walked whole lists
  by index, depth-first, in list order.

**The rule kept:** a node's edges are visited in creation order, in both
directions. A walk visits the edges the list held when the walk began, and
misses any edge added during the walk.

## The layout

`src/project/semantic/value_flow/edges.rs` is the one owner of edges,
adjacency and the duplicate-edge index (`Edges`, a field of `Graph`).

**Interface:**
- `add_node` gives each new node empty lists;
- `add(from, to, step, filter)` returns the new edge id, or None for a
  duplicate;
- `outgoing(node)` and `incoming(node)` return a `Walk`;
- `edges[id]` reads one edge's ends, step and filter.

**Callers:**
- Each traversal reads a node's lists only through a `Walk`, and no caller
  touches the storage:
  - the solver's arrival loop;
  - `Solver::hold`;
  - the `undefined` check's incoming reads;
  - `Graph::copy_outgoing` and `Graph::connected`;
  - search.
- `Graph::link` keeps its checks and value transfer, and delegates the edge
  itself to `add`.

**Lists are linked through the edges:**
- **Per node:** `Ends` holds the first and last edge in each direction, as
  four 32-bit edge ids (16 B), with no heap block.
- **Per edge:** the next edge leaving its source, and the next reaching its
  target. `add` appends through the last edge, so each list stays in
  creation order at constant cost.
- **Snapshot:** a `Walk` records the list's first and last edge when it
  begins, and stops after that last edge. Whatever is appended later is not
  in the walk, which is the rule above.
- **A walk borrows nothing,** so the solver can change the graph between
  steps.

**An edge is 28 B,** down from 32 (`an_edge_is_28_bytes_and_a_node_s_ends_16`,
whose comment gives the reason). It is seven 32-bit fields:
- its source and target;
- its step handle (`Option<StepId>`, 4 B);
- its filter, packed;
- the next edge of its pair, of its source's list and of its target's list.

**The filter is packed in 32 bits** (`PackedFilter`):
- `Origin(id)` is stored as the id itself.
- The 14 other filters (10 without a payload, plus a `Reason` filter for
  each of the 4 reasons) take the 14 values at the top of the 32-bit range,
  all of them. `Empty` is `u32::MAX`, so a new filter or reason needs
  `FIRST_TAG` lowered by one.
- So an origin filter's id must lie below `u32::MAX − 13`, just under the
  32-bit node-id limit that `narrow` already enforces. Beyond that it fails
  with the same checked panic (`an_origin_filter_beyond_its_range_fails_instead_of_wrapping`).
- Packing is injective, so the duplicate check compares packed words
  (`a_packed_filter_keeps_every_filter_apart`).

**The duplicate-edge index is unchanged in behavior.** It is the same
`FastMap<(u32, u32), u32>` from a pair to its first edge, with later edges
chained, now inside the owner. `add` walks the whole chain, as before, and
reports what it examined so that `escape_counts.transfer_examined` counts
exactly as it did. It was not shrunk.

**From tsz:** nothing was taken. The two layouts compared below are the two
the increment named.

## The layout not chosen: one flat 32-bit store per direction

**The variant** (`.cc/temp/v7f/edges-flat.rs`, behind the same interface):
- 20-B edges: the same fields, without the two list links;
- per node, a start and a length per direction (16 B);
- per direction, one `Vec<u32>` arena of power-of-two blocks. A full block
  moves to one twice its size, and freed blocks are reused by size.

It returned the recorded `module-const` answer on every run (census and
plain).

**Requested bytes at the end of solving:**

| Rows | Linked (chosen) | Flat |
| --- | --- | --- |
| edge array | 469,762,023 (16,777,216 × 28 B) | 335,544,295 (16,777,216 × 20 B) |
| per-node ends | 134,217,701 (8,388,608 × 16 B) | 134,217,701 |
| id arenas | none | 67,231,794 out + 68,231,155 in |
| duplicate-edge index | 218,103,804 | 218,103,804 |
| **total** | **822,083,528** | **823,328,749** |

- **Arena occupancy (flat):**
  - outgoing: 16,401,687 ids used of a capacity of 16,777,216, with 148,096
    ids in 5,933 free blocks;
  - incoming: 16,394,213 used, with 110,280 ids in 10,797 free blocks.
- **Linked is 1,245,221 B smaller,** a tie.
- **Footprint, census runs:** flat read lower. Growth over the freed base
  was 4,269,744,128 and 4,219,940,864 B (two runs). Linked's was
  4,382,818,304 to 4,417,232,896 B (three runs), a gap of 113 to 197 MB.
  Live bytes at the end of solving were equal within 1.2 MB, so the
  allocations do not explain the gap. It was not attributed.
- **Plain runs do not repeat the census gap** (table below). Without the
  counting allocator, peak footprint was 5.97 and 6.02 GB for flat, and 5.99
  and 6.00 GB for linked. Instructions were 313.80 and 318.10 G for flat, and
  316.46 and 314.45 G for linked.

**Why linked:**
- it is smaller by requested bytes, and ties in plain-run instructions and
  peak footprint;
- it needs no block moves, copying or free lists.

The census footprint gap is recorded here unexplained (owner ruling 1,
point 6). It may lie inside one binary's spread: the review reported a
fourth linked census run at 5.857 GB at the end of solving and 4,167 MB over
the freed base, below the flat runs' 4,220 to 4,270 MB. That run's receipt
is the review's, not this run's.

**Process:**
- The first flat census build did not compile (`[Vec<u32>; 33]` has no
  `Default`).
- The build script piped Cargo through `grep | head`, so it did not stop,
  and it copied the previous linked binary.
- The run it then made is a third linked census run, `v7f-census-linked-3`,
  confirmed by the binary's hash (`3e84e567…`), and is used only as such.
- The script now uses `pipefail`, deletes the old binary first, and stops
  on a failed build. The flat census binary is `e7630bd0…`, and the flat
  plain binary `3e740ee1…`.
- One flat census attempt was killed after about a minute, during solving,
  at 3.2 GB RSS, together with the shell that ran it. The cause was not
  recorded (`v7f-census-flat-killed`). It was rerun.
- One flat plain run was stopped when the job running it ended; that run
  was repeated alone.

## Answers

- **Strict set:** 3,144 of 3,144 requests byte-identical to the pre-change
  binary, with 0 differing, 0 `Internal` before and 0 after
  (`compare-pre-c1.json`: `identicalBytes` 3144, `layer1Differing` 0,
  `differing` empty). It was repeated in the final check sequence
  (`compare-pre-c1-final.json`).
- **Token sample:** `cmp` finds each part identical to the pre-change
  binary's output (`c1-answers.log`):
  - v4d-1: 4,610 records, `86d1acf0…`;
  - v4d-2: 4,608 records, `75f11658…`;
  - v4e1: 744 records, `71a76d92…`.

  These are V7e's hashes. The candidate also equals V7b's records. The
  escaped-`Internal` count is 0 on each side of each part; the same pattern
  matches 14,232, 11,993 and 1,596 `kind` fields.
- **Fixture:** `fixtures/value-flow/auto-accessors-replacement-define` was
  restored from `d7e7067^` for each comparison and removed afterwards.
- **`module-const`:** every census and plain run of the candidate gives
  `.cc/temp/v7b/corpus-answers/accepted-module-const.json` (`partial`, 36
  results, 228 unknowns).
- **Counted work, on the final source** (`edges.rs` `19aa1127…`):
  `cargo test --lib value_flow -- --nocapture --include-ignored
  --test-threads 1` (`counts-c3.txt`; headers split off as V7e did,
  `counts-c3-split.txt`). Compared with `.cc/temp/v7b/count-lines.py`
  against V7e's `counts-c1-split.txt`:
  - all 378 of V7e's count lines are present and equal, every scaling
    shape's series included;
  - the two extra lines are the `time` footer and the new should-panic
    test's message.

  The first run (`counts-c1.txt`) predates the lint fixes and gave the same
  result.

## Memory

**Method:**
- V7e's census module, unchanged; generator `.cc/temp/v7f/gen-census.py`,
  which is V7e's plus rows for the owner's tables and a count line. Applied
  patch: `census-linked.diff`.
- Binary: `census-linked-release-tsparse` (`3e84e567…`), built by
  `make-census.sh` calling Cargo directly.
- Each run used `TSPARSE_V7C_CENSUS=solved`, alone, through `profile-run.sh`
  (600000 ms, 14000 MiB, sampling 0).
- Comparison: `census-compare-linked.txt` and `census-compare-linked-3.txt`.

**Requested bytes at the end of solving** (identical on the three runs):

| Rows | V7e | V7f |
| --- | --- | --- |
| edges | 536,870,901 | 469,762,023 |
| `outgoing` + `incoming` | 880,335,908 | (lists) 134,217,701 |
| duplicate-edge index | 218,103,810 | 218,103,804 |
| **edges, adjacency and index** | **1,635,310,619** | **822,083,528** |
| census sum, all tables | 5,704,613,505 | 4,891,386,470 |

- **Saving:** 813,227,091 B on these rows, against V7c's estimate of about
  0.75 GB.
- **What the edge array holds for adjacency:** 8 B of each 28-B edge are the
  two list links, which is 134 MB of the array's capacity.
- **Counts:** 13,482,075 edges in a capacity of 16,777,216; 7,234,962 nodes;
  13,245,855 joined pairs.
- **Degrees:** out-degree is at most 71,398. 1,341,877 nodes have no
  outgoing edge and 1,916,789 no incoming edge.
- **Other rows:** 242 of the 243 are equal to the byte. The node texts row
  grew by 56 B (4,877,756 to 4,877,812). The review found the cause:
  - a census build embeds its scratch directory in the paths of vendored
    library files, which are stored as node texts;
  - the review's reproducer is `const k = Symbol.toPrimitive;` under the two
    census builds.

  **The size, from the review's correction:**
  - Each stored text is rounded up to a multiple of 8 B, so a longer path
    grows by 8 B or not at all. 56 B is seven paths that crossed a boundary,
    not eight paths each 7 B longer.
  - The directory lengths fit only that reading. V7f's linked scratch
    directory (`census-scratch-linked`) is 7 bytes longer than V7e's
    `census-scratch`, and the flat one (`census-scratch-flat`) only 5 bytes
    longer. The flat census row shows the same +56 B
    (`census-compare-flat.txt`).
  - On the review's three-line reproducer, the row is 1,260, 1,268 and
    1,260 B for path lengths 227, 234 and 232.

  This run did not reproduce it. The same mechanism probably explains
  V7e's 168 B drift.
- **Live bytes at the end of solving** fell from 7,142,533,522 to
  6,329,311,540, by 813 MB.

**Footprint by phase (bytes):**

| Phase | V7e, recorded | V7e, fresh | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- | --- | --- |
| project loaded | 1,787,375,616 | 2,013,376,512 | 1,983,471,616 | 2,191,777,792 | 2,548,142,080 |
| fact collection done | 3,682,217,984 | 3,629,424,640 | 3,560,902,656 | 3,559,419,904 | 3,571,900,416 |
| solving done | 6,839,623,680 | 6,754,562,048 | 6,132,617,216 | 6,056,599,552 | 6,102,769,664 |
| search done | 6,840,279,040 | 6,755,082,240 | 6,133,186,560 | 6,056,734,720 | 6,103,216,128 |
| request's data freed | 1,733,140,480 | 1,682,866,176 | 1,715,384,320 | 1,673,781,248 | 1,688,551,424 |

**The fresh pre-change run** (owner ruling 1, point 4):
- **Binary:** V7e's saved census binary `.cc/temp/v7e/census-release-tsparse`
  (`d58be588…`), no build.
- **Run:** once, alone, with V7e's wrapper and invocation
  (`TSPARSE_V7C_CENSUS=solved`, `profile-run.sh`, 600000 ms, 14000 MiB,
  sampling 0), as `v7f-census-pre-v7e`.
- **Answer:** it exited 1 like every census run (a `partial` answer), in
  52 s, and gave the recorded `module-const` answer.
- **Census:** its census sum equals V7e's record to the byte
  (5,704,613,505), as do its live bytes at the end of solving
  (7,142,533,522).
- **Machine:** load average 9.0 to 5.5, swap 6.5 to 6.9 GB
  (`v7f-census-pre-v7e-machine.txt`).

**Growth at the end of solving, against 4.5 GiB (4,831,838,208 B):**

| Run | Over the load line | Margin | Over the freed base | Margin |
| --- | --- | --- | --- | --- |
| V7e, recorded | 5,052,248,064 | −220,409,856 | 5,106,483,200 | −274,644,992 |
| V7e, fresh | 4,741,185,536 | 90,652,672 | 5,071,695,872 | −239,857,664 |
| 1 | 4,149,145,600 | 682,692,608 | 4,417,232,896 | 414,605,312 |
| 2 | 3,864,821,760 | 967,016,448 | 4,382,818,304 | 449,019,904 |
| 3 | 3,554,627,584 | 1,277,210,624 | 4,414,218,240 | 417,619,968 |

**The candidate's growth is under 4,832 MB on every run, from either
baseline.** The smallest margin is 415 MB, over the freed base on run 1.

**Against the pre-change binary, on the freed base:**
- the fresh V7e run is 240 MB over the ceiling, and V7e's recorded run 275
  MB over;
- the candidate's runs are 654 to 689 MB below the fresh V7e run.

**On the load line,** the fresh V7e run reads 91 MB under the ceiling, while
its recorded run was 220 MB over. That is the load line's movement, not a
change in the binary: its census sum and live bytes equal the record.

**Machine during the census runs:**

| Run | Load average | Swap in use |
| --- | --- | --- |
| 1 | 11.0 to 6.0 | 4.7 to 6.8 GB |
| 2 | 6.0 to 4.0 | 6.8 to 6.7 GB |
| 3 | 3.2 to 4.2 | 6.6 to 6.7 GB |

**The load line still moves.**
- **Footprint at the load line** spans 1.98 to 2.55 GB across the three
  runs.
- **Live bytes there** are 1,714,865,448 on run 1, and 2,335,864,071 and
  2,335,885,647 on runs 2 and 3.
- **Live bytes after fact collection** are equal to the byte on all three
  (3,810,512,434).
- So something about 621 MB is sometimes still live at the load marker. It
  was not identified.
- **Growth over the freed base moves too.** It spanned 4,383 to 4,417 MB on
  these three runs. The review's fourth linked run read 4,167 MB, about
  216 MB lower. Neither baseline is steady to better than a few hundred MB,
  so the ceiling statement rests on every run and both baselines.

## Plain `module-const` runs

Each run was alone, through `run-mc.sh` (`profile-run.sh`, 600000 ms,
14000 MiB, sampling 0), alternating as listed. The flat binary is the layout
not chosen. Machine files: `v7f-plain-*-machine.txt`.

| Run | Binary | Instructions | User (s) | Sys (s) | Peak footprint | Load average | Swap in use |
| --- | --- | --- | --- | --- | --- | --- | --- |
| cand-1 | candidate | 316,458,044,146 | 125.20 | 23.82 | 6,002,786,304 | 4.3 to 3.9 | 5.5 to 7.3 GB |
| pre-1 | V7e accepted | 319,632,329,103 | 130.48 | 22.79 | 6,720,720,896 | 3.9 to 4.5 | 7.3 to 7.7 GB |
| flat-1 | flat | 313,796,673,082 | 111.28 | 18.17 | 6,023,159,808 | 4.5 to 4.0 | 7.7 to 7.5 GB |
| cand-2 | candidate | 314,454,901,537 | 117.62 | 21.44 | 5,986,951,168 | 4.0 to 3.4 | 7.5 to 7.2 GB |
| pre-2 | V7e accepted | 320,168,038,214 | 134.02 | 23.47 | 6,663,843,840 | 3.4 to 4.0 | 7.2 to 7.3 GB |
| flat-2 | flat | 318,101,363,726 | 117.67 | 21.43 | 5,973,651,456 | 3.9 to 4.1 | 6.5 to 7.0 GB |

- **Instructions:** −0.99% on pair 1 and −1.78% on pair 2, within the 2%
  bound on both. No claim is made that they fall: V7d recorded one binary
  spanning 331 to 354 G.
- **Peak footprint:** 677 to 718 MB below the pre-change binary.
- **flat-2:** the first flat-2 run was stopped with its job before it
  finished (`v7f-plain-flat-2-stopped`). The run in the table was repeated
  alone after pre-2.
- **No claim rests on wall time,** and none is made about the 30 s limit.
  User times above 100 s reflect a machine with 5.5 to 7.7 GB of swap in
  use.

## Tests

**Nine new unit tests** in `edges.rs`:
- `edges_come_back_in_insertion_order_in_both_directions`;
- `a_walk_misses_edges_added_after_it_began`, which pins the rule: in both
  directions, including an edge added while the walk stands on its last
  edge and one added to an empty list; a walk begun afterwards sees them
  all;
- `a_node_with_no_edges_has_empty_walks`;
- `the_last_node_id_keeps_its_lists`, including a node added after edges
  exist;
- `a_duplicate_edge_is_not_added_and_parallel_edges_keep_their_order`;
- `a_packed_filter_keeps_every_filter_apart`;
- `an_origin_filter_beyond_its_range_fails_instead_of_wrapping`;
- `an_edge_is_28_bytes_and_a_node_s_ends_16`, the size pins with their
  reason;
- `adding_n_edges_to_one_node_is_linear`, the scaling test:
  - `n` edges leave one node and `n` reach another, for `n` = 1,000 to
    8,000;
  - the counted measure, in test builds, is each edge or end record that
    `add` reads or writes to keep the lists, plus each advance of any walk
    inside the owner (owner ruling 1, point 2);
  - so an append that finds a list's end by walking the list is counted;
  - each doubling of `n` must cost at most twice the work, plus 16. The
    candidate counts 6n − 2.

**Each is shown to fail without the behavior it pins:**
- **Red first:** all but the size test ran red on `todo!()` bodies
  (`edges-skeleton.rs`); the size test held once the types existed.
- **Mutants:** after green, each test was run against mutants chosen by an
  environment variable, in one test build (`mutation.diff`,
  `mutation-check.log`). Each test fails under the mutant aimed at it:

  | Mutant | Fails |
  | --- | --- |
  | `prepend` | order, during-walk, duplicate, last-node, scaling |
  | `no-snapshot` (follow links to the end) | during-walk only |
  | `zero-ends` (new lists not empty) | empty-node and five others |
  | `lazy-ends` (lists grown on use, one short) | last-node and five others |
  | `walk-append` (append by walking the list, counting its own scan) | scaling only |
  | `reasons` (reasons share one value) | packed-filter only |
  | `range` (no origin range check) | out-of-range only |

- **After review, the scaling test and its mutant** (`mutation-walk-tail.diff`,
  `mutation-check-3.log`):
  - **The mutant is the review's:** `add` finds each list's tail with
    `outgoing(from).iter(self).last()` (and the same for incoming), then
    links as before.
  - It needs no counting of its own; the owner's walk counts it.
  - **It fails** with work 1,004,998, 4,009,998, 16,019,998 and 64,039,998
    for `n` = 1,000 to 8,000, which is quadratic. Every other test passes
    under it.
  - **Without the mutant,** in the same build, all nine tests pass.
  - **Where it ran:** on the final source (`edges-c3.rs`, `19aa1127…`),
    restored afterwards to the same hash.
  - **The earlier counted measure missed it:** before review, a walk's
    advance was not counted, so this mutant would have passed. The
    `walk-append` row above counted its own scan.
- **The size test's failing case** (owner ruling 1, point 3):
  - **Mutant:** a scratch copy of the tree whose `Edge` has one more `u32`
    field (`size-mutant.diff`).
  - **Result:** `an_edge_is_28_bytes_and_a_node_s_ends_16` fails there,
    `left: 32, right: 28`, and the other eight pass (`size-mutant-check.log`).
  - **Source:** it ran on `edges-c2.rs`, whose `Edge` is the final one.
  - The scratch copy and its build were deleted afterwards.
  - Before that, the only failing case was `HEAD`'s own assertion,
    `size_of::<Edge>() == 32`.
- **The mutants ran on an earlier state of `edges.rs`** (`edges-c1.rs`,
  `670868a…`), before the lint fixes. They were then removed, restoring that
  file exactly.
  - The lint fixes changed no code that the tests or mutants exercise:
    - `#[cfg(test)]` on four test-only items;
    - one test building its filter list with `concat` in place of `extend`,
      with the same filters;
    - formatting.
  - The final file is `c195e9ad…`.

**Existing tests: what changed.** Owner ruling 1, point 1, reads criterion 4
as: every existing test passes with its expected values unchanged, except
assertions about the layout this increment replaces. These are the
exceptions:
- **One expected value changed:** `an_edge_is_at_most_forty_bytes` now
  asserts 28 B, not 32, with its comment updated, because the edge shrank.
- **Three tests changed only how they read edges,** with their expected
  values unchanged:
  - `graph.rs`, the parallel-edge test: `edge.filter()` and two walks in
    place of `edge.filter` and `graph.outgoing[from]`/`graph.incoming[to]`;
  - `solve.rs`, a graph dump: `edge.filter()`;
  - `solve.rs`, the value-limit test's reachability walk: a `Walk` in place
    of `&graph.outgoing[slot]`.

  The interface rule leaves no other way to read the lists.
- **Every existing test passes.**

**Registered checks after the last source edit**, run in sequence by
`c1-checks.sh`, which writes each output whole and stops at a failure:
- format, lint;
- `test` on `src/lib.rs` and the other `tests/value_flow_*.rs` roots;
- `tests/value_flow_cli.rs` alone;
- the runtime oracle `tools/value-flow-oracle.test.mjs`;
- the strict comparison.

Receipts: see "Receipts" below.

## Receipts

**Final source (after review), by `c3-checks.sh`** (`c3-checks.log`,
`checks-out-c3/`), whose first line is the hash of `git diff -- src`,
`c23f0bdd…`, equal to `c3.diff`. Each step exited 0:
- **format:** `vrun-b58049de…`;
- **lint:** `vrun-eda7da9a…`;
- **`test` on `src/lib.rs`:** `vrun-684d3e30…`.

Owner ruling 1, point 5, asks for these three when only tests and test-only
code change. That holds: no other code changed since the checked candidate
(see the comparison at the top).

**Candidate 1 (`c1.diff`),** recorded by `c1-checks.log` (`checks-out/`), whose first line is the hash of
`git diff -- src`, `462fb0a7…`, equal to `c1.diff`. Every step exited 0:
- **format:** `vrun-fa058553…`;
- **lint:** `vrun-380d966b…`. It ran in 3 s because Clippy found nothing to
  rebuild since the earlier pass on the same source (`vrun-ea47a4fc…`);
- **`test` on `src/lib.rs` and the 40 other `tests/value_flow_*.rs`
  roots:** `vrun-cc21a554…`, 41 files. It took 908 s, at the
  fifteen-minute guideline;
- **`tests/value_flow_cli.rs` alone:** `vrun-abc99e02…`;
- **runtime oracle:** `vrun-bc125203…`, 30 of 30 run and passed, 0 skipped;
- **strict comparison:** 3,144 of 3,144 identical, 0 `Internal`
  (`compare-pre-c1-final.json`).

The scope check that followed printed nothing, and the restored fixture was
removed.

Earlier runs on this source, before the lint fixes:
- format `vrun-188ddf37…` failed on unformatted code, then passed after
  `cargo fmt` (`vrun-dc9e229b…`);
- lint `vrun-58212104…` failed on three test-only items and one `extend`.

The release binary was built after both fixes, from `c1.diff`. The
after-review changes are test-only, so it is also the final source's
binary.

## For a later step (not done here)

- **The load line:** find what is sometimes live at the load marker (about
  621 MB of live bytes on two of three runs, absent on the other).
- **The census footprint gap between the two layouts,** with equal live
  bytes, is unexplained. It may lie inside one binary's run-to-run spread
  (the review's fourth linked run), or come from the allocator, not the
  layouts.
- **Only `Graph` should add edges (review advice).** `Graph::edges` is
  `pub`, and `Edges::add` is visible to the solver and the search. A direct
  `graph.edges.add(..)` would compile and skip `Graph::link`'s value
  transfer and `into_unknowns` entry. Today only `link` calls it. Making
  `edges` a child module of `graph`, or narrowing `add` and `add_node`,
  would enforce that. It was not done here, because it changes non-test
  code and so would need the full candidate checks.
- **The duplicate-edge index** (218 MB, 13.2 M pairs in a capacity of
  14.7 M) is now the largest row of the owner's tables.
- **Earlier items still open:**
  - the unknown-only rare records (about 126 MB, an existing test's
    assertion);
  - the steps' second file table.

## Scope

- **No behavior, output or agent surface changes,** so no distribution
  surface changes: `git diff --stat HEAD -- plugins SHARED_AGENTS_BLOCK.md
  COMMANDS.md docs/cli-reference.md tests fixtures` prints nothing.
- **Unchanged:** cycle or chain collapsing, value sets, storage and name
  maps, the watch tables, the side-table records, fact collection order and
  parallelism.
