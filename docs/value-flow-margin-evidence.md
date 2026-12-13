# Value flow V7i: margin restored under the ceilings, answers unchanged

Cost increment V7i of `docs/flow-plan.md`'s V7 section, recorded 2026-11-28.
Pre-change binary: `.cc/temp/perf-investigation/v4h1-accepted-release-tsparse`
(`2033fc24…`, commit `1115218`; `HEAD` `271586a` adds documents only).
One candidate:
- first source `.cc/temp/v7i/c1.diff` (`42857957…`, equal to `git diff --
  src tests` then);
- release binary `.cc/temp/v7i/c1-release-tsparse` (`1c6a6588…`), built in
  the worktree;
- after review round 1, `c2.diff`, which changes only test code
  (`c1-to-c2.diff`: `parse_ahead_tests.rs`, a `#[cfg(test)]` module, and
  one hunk of `source.rs`'s `captured_syntax_tests`).

The code compiled outside tests is the same in both. So the release binary,
answers, census and timing receipts, all taken on the first source, stand
for the final source. The checks ran again on the final source ("Receipts").
Scripts are in `.cc/scripts-v7i/`, records in `.cc/temp/v7i/`, and corpus
runs under `.cc/temp/perf-investigation/v7i-*`.

No behavior changes, so there is no failing answer test to write.

## Where V4h-1's memory went

The census is V7f's (`.cc/temp/v7f/gen-census.py`, `census.rs`), rebuilt as
a throwaway (`.cc/temp/v7i/gen-census.py`). It adds a census of
`ArrayMethods`'s tables, which V4h-1 added, where they exist, and a finer
count of the side-table records. It was built twice:
- on `HEAD`: `census-head-release-tsparse`, `651c8d60…`;
- on V4e-2's accepted source, commit `963eecb`: `census-v4e2-release-tsparse`,
  `0d1d4b79…` (`make-census-src.sh`).

Each run was at the end of solving on `module-const`, alone, through
`profile-run.sh` (600000 ms, 14000 MiB, sampling 0), and gave the recorded
answer. V7f's census is the earlier record. V7f to `HEAD` spans three
increments, V7g, V4e-2 and V4h-1. The V4e-2 census, run after review, splits
off V4h-1: V4e-2 to `HEAD` is V4h-1 alone, and V7f to V4e-2 is V7g and
V4e-2 together. Requested bytes are deterministic: the two `HEAD` runs' rows are equal
to the byte, and the V4e-2 run's load (8.5 to 10.1) bears only on its
footprint, which is not used here.

| Census sum at the end of solving | Bytes | Change |
| --- | --- | --- |
| V7f (`v7f-census-linked-1`) | 4,891,386,470 | |
| V4e-2 (`v7i-census-v4e2-1`) | 4,949,150,326 | +57,763,856 (V7g and V4e-2) |
| `HEAD` (`v7i-census-head-1`) | 5,325,465,787 | +376,315,461 (V4h-1) |

**V4h-1's memory, V4e-2 to `HEAD`** (`census-compare-v4e2-head.txt`):

| Table | V4e-2 | `HEAD` | Change |
| --- | --- | --- | --- |
| `graph.edges.parallel` (duplicate-edge index) | 218,103,804 | 436,207,612 | +218,103,808 |
| `graph.turned_away` | 33,554,415 | 67,108,847 | +33,554,432 |
| `graph.into_unknowns` | 33,554,413 | 67,108,845 | +33,554,432 |
| `graph.values` | 270,178,036 | 298,622,308 | +28,444,272 |
| `solver.copy_reads` | 14,030,326 | 26,858,883 | +12,828,557 |
| `watches.owners` | 55,180,130 | 66,386,786 | +11,206,656 |
| `solver.external` | 8,912,897 | 17,825,793 | +8,912,896 |
| `graph.public_names` | 257,147,047 | 262,791,164 | +5,644,117 |
| 13 other rows of 1.0 to 2.7 MB each | | | +19,184,674 |
| rows changing by under 1 MB | | | +4,881,617 |
| **census sum** | **4,949,150,326** | **5,325,465,787** | **+376,315,461** |

- **58% of V4h-1's growth is one table doubling its capacity.** V4e-2's
  index held 13,932,032 pairs in 2^24 hashbrown buckets (room for
  14,680,064), and V4h-1's 16,375,446 pairs (14.16 M edges to 16.68 M)
  crossed that, to 2^25 buckets of 13 B.
- **`turned_away`, `into_unknowns` and `solver.external` doubled their
  capacity too** (+76 MB). The census measures what each holds at the end
  of solving: `turned_away` is an empty `VecDeque` there, so its row is
  retained capacity. It records neither that queue's peak length nor how
  full the two sets are.
- **Value sets grew 28 MB.**
- **Nodes and steps are unchanged** (+96 B and 0 B).
  - `HEAD`'s side-table records were 3,263,683 in a capacity of 4,194,304 at
    68 B (285 MB): 1,221,657 held only an unknown, 2,042,023 only metadata
    (1,244,941 with an owner), 3 both, and none a key class.
  - V4e-2's were 3,211,099 in the same capacity.

**V7f to V4e-2, V7g and V4e-2 together** (`census-compare-v7f-v4e2.txt`,
+57.8 MB; no census separates them):
- `direct_escapes` doubled (+17.8 MB);
- `public_names` +16.5 MB and value sets +10.5 MB;
- 8 other rows of 1.4 to 3.6 MB each (+17.5 MB), `graph.iterations` among
  them;
- rows under 1 MB +4.3 MB;
- `solver.external` −8.9 MB.

**`HEAD`'s margin:** on its first run, growth over the freed base was
4,705 MB, a margin of 127 MB (over the load line, 104 MB).

**The order this gives.** The index is a private field of the edge owner,
`Edges`, as local as the side-table records and larger, so it was taken
first, as the scope allows:

| Order | Change | Estimated from the census |
| --- | --- | --- |
| 1 | the duplicate-edge index (new) | 436 MB to 168 MB (2^25 slots of 5 B) |
| 2 | side-table records (candidate 1 of the scope) | 285 MB to about 101 MB |
| 3 | the steps' file table (candidate 2) | 0.69 MB |
| 4 | locations with each tree (candidate 3) | a time change |

## What changed

**1. The duplicate-edge index** (`src/project/semantic/value_flow/edges.rs`,
`Pairs`, private to `Edges`). It still maps each ordered node pair to its
first edge, and `Edge::parallel` still chains the rest. In place of
`FastMap<(u32, u32), u32>`, it uses an open-addressing table with linear
probing over a power of two, at most three quarters full. A slot is an edge
id and a one-byte tag from the pair's hash (SplitMix64's finalizer: slot
from the low bits, tag from the top seven). The table stores no pair: a
slot's pair is its edge's, read only when the tag matches. The tag, not the
id, marks an empty slot, so every edge id is usable. Nothing removes from or
iterates the table, so its layout decides no order. `Edges::add` walks the
same parallel chain as before, so the scaling tests' counts are unchanged.

**2. Side-table records by kind** (`nodes.rs`). A node's record lives in one
of three tables, and the node's flag byte names which, in the two bits the
record flag had:

| Kind | Holds | Size |
| --- | --- | --- |
| `Record::Unknown` | an unknown's reason and message | 8 B |
| `Record::Metadata` | role, name, key, key kind, owner | 40 B |
| `Record::Full` | a key class, or metadata and an unknown together | 68 B |

A node that outgrows its kind (a marker made an unknown, a hub given a role)
moves to a full record, and the record it leaves stays unused: 3 on
`module-const`. `Nodes`' operations and the node's 28 bytes are unchanged.

**3. The steps' file table** (`graph.rs`). `StepParts` holds a `Place` (a
file handle into the nodes' text table and the two points, 20 B) in place of
its file index and points, and is still 32 B. `Steps::files` and
`Steps::file_ids` are gone. `Graph::step_id` finds a stored file without a
copy (`Nodes::find_place_of`) and interns a new one through
`Nodes::intern_place`. `public_step` reads the location through
`Nodes::location_of`.

**4. Token positions with each tree** (`src/project/semantic/source.rs`).
`CapturedSyntax::capture`, the walk that already computes every final
node's `token_span` for the attachment table, also records that span's
positions in a `TokenPositions` table when it is given the text. Coordinates
are stored less one in 32 bits; a coordinate past that, which no program
input has, is left out and computed on read. `Source::parse_ahead`'s workers
build trees with the table (`Built::build`). A tree the request builds
itself has none.

- `Source::positioned_syntax` returns the tree with a `Positions` view.
  `Positions::of` reads the table, or computes as the table does, so there is
  one rule: `semantic::span_positions`, which `location_parts` now also
  calls.
- `Facts::file`'s `loc` and `place` closures read `Positions::of` and build
  the same `Location` and parts as before. Node ids and their order do not
  change.
- The table lives with the capture and is freed when `Facts::populate`
  releases the file's syntax. The walk polls the request as `attach` did
  (V7g's stop rule).

No owner's interface changed for its callers. Node ids, iteration orders,
messages and witness paths do not move (below).

## Memory

Census build of the candidate: `census-c1-release-tsparse` (`874c8489…`,
`gen-census-cand.py`, the HEAD generator with the new tables' rows). A
census build of the memory changes alone (1 to 3, `census-mem-release-tsparse`,
`e5e03e48…`, from source `mem-c1.diff`, before candidate 3 and two lint
fixes) ran once. A second `HEAD` census ran after the candidate's first two,
because one `HEAD` run is a single sample of a base that moves.

**Requested bytes at the end of solving**, the same on the three candidate
runs (`census-compare-head-c1-1.txt`):

| Table | `HEAD` | Candidate |
| --- | --- | --- |
| `graph.edges.parallel` | 436,207,612 | 167,772,140 (2^25 slots × 5 B) |
| `graph.nodes.rare` | 285,212,643 | (replaced) |
| `graph.nodes.unknowns` | | 16,777,186 (1,221,657 in 2,097,152 × 8 B) |
| `graph.nodes.metadata` | | 83,886,050 (2,042,026 in 2,097,152 × 40 B) |
| `graph.nodes.full` | | 246 (3 in 4 × 68 B) |
| `graph.steps.file_ids` | 559,428 | (removed) |
| `graph.steps.files` | 131,055 | (removed) |
| `graph.nodes.texts` (interned) | 4,877,804 | 4,877,796 |
| `source.syntax` (request-parsed files at the census) | 560 | 656 |
| **census sum** | **5,325,465,787** | **4,871,790,759** |

Every figure is the measured row (`census-rows-head-c1.txt`): the fall in
live bytes when the table is taken out. The census's own row name counts
against each row, so a row reads a few bytes under its table's capacity.
`graph.nodes.full`, for example, is 246 B, against a capacity of 272 B.

- **Savings in requested bytes:**
  - index: 268,435,472 B;
  - records: 184,549,161 B (285,212,643 less 16,777,186, 83,886,050 and
    246);
  - steps' file table: 690,483 B;
  - interned texts: 8 B;
  - `source.syntax`: −96 B.

  That is 453,675,028 B in all, the fall in the census sum. These nine rows
  are the only ones that differ. Each census has 254 rows; across their
257 names, 3 rows were added, 3 removed and 3 changed value, and the other
248 are equal to the byte.
- **Candidate 3 leaves nothing at the end of solving.** The memory-only
  census differs from the candidate's only in `source.syntax`, +96 B: the
  captures still held carry the table's field.

**Footprint growth at the end of solving** (bytes; ceiling 4,831,838,208;
`census-table.txt`):

| Run | Load line | End of facts | End of solving | Freed base | Growth over the freed base | Margin | Growth over the load line | Load average, swap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `HEAD` 1 (`v7i-census-head-1`) | 1,694,601,216 | 3,580,502,016 | 6,422,634,496 | 1,717,383,168 | 4,705,251,328 | 126,586,880 | 4,728,033,280 | 2.6 to 2.5, 4.7 to 6.6 GB |
| `HEAD` 2 (`v7i-census-head-2`) | 2,013,585,408 | 3,521,732,608 | 6,561,845,248 | 1,699,491,840 | 4,862,353,408 | −30,515,200 | 4,548,259,840 | 2.3, 6.1 to 6.7 GB |
| memory changes only (`v7i-census-mem-1`) | 1,934,368,768 | 3,508,760,576 | 6,110,048,256 | 1,693,310,976 | 4,416,737,280 | 415,100,928 | 4,175,679,488 | 5.4 to 3.4, 6.3 to 6.2 GB |
| candidate 1 (`v7i-census-c1-1`) | 2,026,987,520 | 3,477,340,160 | 5,965,889,536 | 1,713,233,920 | 4,252,655,616 | 579,182,592 | 3,938,902,016 | 2.1 to 2.3, 5.7 to 6.6 GB |
| candidate 2 (`v7i-census-c1-2`) | 1,920,188,416 | 3,468,017,664 | 6,126,104,576 | 1,669,808,128 | 4,456,296,448 | 375,541,760 | 4,205,916,160 | 2.3 to 2.6, 6.6 to 6.5 GB |
| candidate 3 (`v7i-census-c1-3`) | 2,021,740,544 | 3,486,924,800 | 5,813,723,136 | 1,686,679,552 | 4,127,043,584 | 704,794,624 | 3,791,982,592 | 2.3, 6.7 to 6.6 GB |

**The memory target, a fall of at least 250 MB over the freed base on two
candidate runs, is met on two of three runs against each `HEAD` run, and on
all three against the second.**

| Candidate run | Fall from `HEAD` 1 | Fall from `HEAD` 2 | Fall from their mean |
| --- | --- | --- | --- |
| 1 | 452,595,712 | 609,697,792 | 531,146,752 |
| 2 | 248,954,880 | 406,056,960 | 327,505,920 |
| 3 | 578,207,744 | 735,309,824 | 656,758,784 |

- **The one shortfall:** candidate run 2 against `HEAD` run 1 falls by
  249.0 MB, 1.0 MB short of 250 MB.
- **How far the base moves:** the two `HEAD` runs, with equal census sums,
  differ by 157 MB, and the three candidate runs span 329 MB.
- **The ceiling:** every candidate run is under it from both baselines. The
  smallest margin is 376 MB, over the freed base on run 2. The second `HEAD`
  run was 31 MB over the ceiling.

## Time

Marker builds (V7g's `marker-hooks.py`: two clock reads around
`Facts::populate` and one stderr line, nothing else), built in scratch
copies:
- pre-change marker: `marker-pre-release-tsparse` (`f68a108d…`, `HEAD`'s
  source);
- candidate marker: `marker-c1-release-tsparse` (`896c982d…`);
- marker of the memory changes alone, to give candidate 3 its own
  measurement: `marker-mem-release-tsparse` (`6c8e250e…`, `HEAD`'s
  `source.rs`, `mod.rs`, `facts.rs` and `parse_ahead_tests.rs` over the
  candidate).

Each run was alone, through `run-mc.sh` (`profile-run.sh`, 600000 ms,
14000 MiB, sampling 0), in the order listed; the second pair of each set ran
in reverse. Every run gave the recorded `module-const` answer.

**Fact collection, marker pairs against the pre-change source**
(`corpus-c1.log`):

| Pair | Pre-change | Candidate | Fall | Load average, pre / cand |
| --- | --- | --- | --- | --- |
| m1 | 12.850 s | 10.985 s | 1.865 s | 2.56 to 2.41 / 2.41 to 2.00 |
| m2 (candidate first) | 13.384 s | 10.811 s | 2.573 s | 2.74 to 2.52 / 2.00 to 2.74 |
| m3 | 13.036 s | 10.818 s | 2.218 s | 2.52 to 2.68 / 2.68 to 2.51 |

**Candidate 3's own gain: marker pairs of the memory changes alone against
the candidate** (`corpus-c1b.log`):

| Pair | Memory changes only | Candidate | Fall | Instructions, memory only / candidate |
| --- | --- | --- | --- | --- |
| l1 | 12.893 s | 10.780 s | 2.113 s | 366.31 / 357.77 G |
| l2 (candidate first) | 12.929 s | 10.857 s | 2.072 s | 366.68 / 358.77 G |
| l3 | 12.908 s | 10.733 s | 2.175 s | 367.89 / 360.04 G |

The memory changes alone leave fact collection where `HEAD` has it
(12.89 to 12.93 s, against 12.85 to 13.38 s). So the fall is candidate 3's.
It is the about 2 s V7g's profile put in locations.

**The plain request, shipped binaries** (`corpus-c1.log`):

| Run | Wall | User | Sys | Instructions | Peak footprint | Load average | Swap |
| --- | --- | --- | --- | --- | --- | --- | --- |
| p1 pre | 55.06 s | 61.60 s | 8.63 s | 367,078,380,488 | 6,451,773,440 | 2.51 to 2.76 | 6.5 to 6.9 GB |
| p1 cand | 54.15 s | 62.88 s | 8.11 s | 359,229,944,834 | 5,779,861,504 | 2.76 to 2.87 | 6.9 to 6.8 GB |
| p2 cand | 54.19 s | 63.02 s | 7.97 s | 358,379,006,614 | 5,786,873,856 | 2.87 to 2.77 | 6.8 to 6.7 GB |
| p2 pre | 54.87 s | 61.71 s | 8.28 s | 365,568,421,159 | 6,389,649,408 | 2.77 to 2.27 | 6.7 GB |

- **Instructions fall** by 2.14% and 1.97%, so they do not rise.
  Candidate 3's pairs above put the fall in candidate 3: the collecting
  thread no longer lexes a first token and searches the line table at each
  location, and the workers add two position lookups per final node to a
  walk that already computes the span.
- **User time rises** by 1.28 and 1.31 s: the workers do the work the
  collecting thread did.
- **Peak footprint** is 672 and 603 MB lower.
- **Wall time** is 0.91 and 0.68 s lower. No claim rests on it: one wall
  pair is not judged, and the request is 54 s against the 60 s interim
  limit.

The machine is an i9-9880H (8 cores, 16 hardware threads). Load stayed at
2.0 to 4.2 through the timing runs, with 6.3 to 6.9 GB of swap in use.

## Answers

- **Strict set:** all 3,144 requests byte-identical to the pre-change
  binary, with 0 `Internal` before and after (`compare-pre-c1.json`). Fixture
  `fixtures/value-flow/auto-accessors-replacement-define` was restored from
  `d7e7067^` for the run and removed afterwards.
- **Token sample:** all 9,962 requests (v4d parts 1 and 2, v4e1)
  byte-identical to the pre-change binary, which ran the same sample: `cmp`
  of each part's records (`answers.sh c1`, `answers-c1.log`;
  `token-c1-{cand,pre}-*.jsonl`). The parts hold 4,610, 4,608 and 744
  records on each side, with 0 `Internal` on either side. The candidate's
  SHA-256 values are `24aab9d8…`, `f48b7242…` and `804e5648…`.
- **`module-const`:** every census, marker and plain run gave
  `.cc/temp/v7b/corpus-answers/accepted-module-const.json` (`partial`, 36
  results, 228 unknowns). The plain, marker and memory-only runs' stdout is
  byte-identical, `618e1f17…` (`determinism-module-const.txt`), on the
  candidate's two plain runs (two runs of one request) and on the
  pre-change binary's.
- **Counted solver work:** `cargo test --lib value_flow -- --nocapture
  --include-ignored --test-threads 1` on `HEAD`'s source and the candidate's
  (`counts.sh`, `counts-head.txt`, `counts-c1.txt`), compared with
  `.cc/temp/v7b/count-lines.py`. On one test thread a test's first output
  line is printed on its `test … ...` header line, which the script skips.
  `.cc/scripts-v7i/split-headers.py` moves those 71 lines on each side onto
  lines of their own, named by test (`counts-{head,c1}-split.txt`). That
  gives 410 count lines on each side, all equal (`counts-compare-c1-split.txt`),
  every scaling shape's series included, the traversed-chain search's too.

## Tests

Each new test is shown to fail without the behavior it pins:
- a test that pins a layout or a cost ran red on `HEAD`'s code;
- a test that pins behavior `HEAD` already had (a guard) fails under
  mutants of the new code;
- one test ran red on a skeleton.

| Test | What it pins | Shown to fail |
| --- | --- | --- |
| `edges.rs` `the_pair_index_takes_5_bytes_a_slot_and_is_at_most_three_quarters_full` | for 1 to 100,000 pairs, the index's capacity is 5 B a slot in the smallest power-of-two table (≥ 16) at most three quarters full. Reason given: 16.4 M pairs at 13 B a bucket was 436 MB | `HEAD`: 851,968 B against 327,680 B at 49,152 pairs, and likewise at each size (`red-pairs-head.txt`) |
| `edges.rs` `a_pair_is_found_exactly_when_an_edge_joins_it_across_growth` | 20,000 × 5 pairs sharing a source or a target, reversed, or a node to itself, across every growth: each new pair adds an edge, a repeat adds none, a parallel edge leaves the first in place, and an absent pair is not found | guard; fails under a mutant comparing only the source, and one losing entries on growth (`mutants-pairs.txt`) |
| `nodes.rs` `a_record_takes_8_bytes_for_an_unknown_40_for_metadata_and_68_for_more` | each kind's bytes, including a record left behind on a move. Reason given: the census's counts by kind | `HEAD`: `[68, 136, 204, 272, 340]` against `[8, 48, 116, 224, 300]` (`red-records-head.txt`) |
| `nodes.rs` `a_record_of_each_kind_round_trips_what_its_node_needs` | no record; an unknown of each reason; metadata with every field, an empty text and an owner; a key class alone and with everything; metadata then an unknown; an unknown then a role; a role twice; an owner, an unknown and a role; an unknown renewed. Each gives back its site, reason, message, public unknown, report, role and site order, and its record has the smallest kind that holds it | guard; fails under three mutants: a move dropping the unknown, a move dropping the metadata, a full record's unknown unread (`mutants-records.txt`) |
| `graph.rs` `a_step_at_a_stored_file_stores_no_text_and_names_its_places_file` | steps at six files the nodes store (differing only in case, separator or Unicode normalization) allocate nothing and store no text; each gives back its exact file; a new file is stored once | `HEAD`'s source: 7 allocations against 0 (`red-step-file-head.txt`) |
| `source.rs` `token_positions_built_with_a_tree_equal_those_computed_on_read` | for every final node, the table's positions equal those computed on the collecting thread and `SourceText::position` of the token span. The table is built twice, without a control and under a request's control, as a worker builds it: the controlled lexer scans trivia on its own path. The two tables are equal. Covers LF, CRLF, CR, U+2028 and U+2029 breaks, breaks inside a template, a leading BOM (decoded as loading decodes; the first token at column 1), a two-unit character, a file's last position with and without a final break, and an empty file. Every node is read from the table | skeleton, which records nothing: "node 11 is recorded" (`red-positions-skeleton.txt`); a column off by one (`mutants-positions.txt`); the two worker-only mutants below (`mutants-worker-breaks.txt`) |
| `source.rs` `a_coordinate_past_32_bits_is_left_to_be_computed` | coordinates 1 and `u32::MAX + 1` kept; one past, in each of the four fields, left to be computed on read | written after the code; fails under a wrapping mutant (`mutants-positions.txt`) |
| `source.rs` `a_capture_without_positions_has_no_table` | a capture without the text has no table, and its positions are computed | guard |
| `parse_ahead_tests.rs` `a_tree_built_ahead_carries_the_token_positions_the_request_computes` | runs on a fixture of 24 files: the selected value passes through all of them, each file's lines end with LF, CRLF, CR, U+2028 or U+2029 in turn, every sixth starts with a BOM, every file holds a non-ASCII and a two-unit character, and odd files end without a final break (the test checks the bytes on disk). Every file of the pass is a worker's and carries a table; built again on the request's thread it has none. For every final node the positions are the same both ways and equal `SourceText::position` of its token span, and each file's last position is some node's end | fails with workers building without positions, under the column mutant (`mutants-positions.txt`), and under the two worker-only mutants below |
| `parse_ahead_tests.rs` `files_with_every_line_break_give_the_same_answer_built_ahead` | on that fixture, the value-flow answer with one and with two workers (every tree a worker's) is byte-identical to the answer of a request that builds every tree itself, and it names a location in each of the 24 files | the two worker-only mutants below |

**Worker-only faults** (review round 1, `mutants-worker-breaks.txt`). Two
mutants of `CapturedSyntax::capture` shift the recorded column only when a
request control is present, the worker's path:
- a token after a U+2028;
- a token after a CR.

Each fails the three tests above that build under a control. Each passes
the previous candidate's tests, whose control-free capture and LF-only
worker fixture the review found could not see such a fault.

`Facts::file` reading positions through the table is covered end to end by
these answer tests and by the comparisons above. On `module-const`, all but
the first of the pass's files are workers' (V7g). Most of the strict set's
requests are one-file projects, where the request usually builds the tree
itself.

**Existing assertions that changed**, each about a layout this increment
replaces; no other expected value changed:

| Test | Before | After |
| --- | --- | --- |
| `nodes.rs` `role_and_record_flag_share_a_byte` → `role_and_record_kind_share_a_byte` | each role with and without the record flag | each role with each record kind |
| `nodes.rs` `a_site_comes_back_as_supplied` | `rare.len() == 63`, node 0 without the flag | 0 unknowns, 31 metadata and 32 full records; node 0 `Record::None` |
| `nodes.rs` `kind_and_site_role_changes_keep_the_rest` | `rare.len()` 0, then 1 | record kind `None`, then `Metadata`, one metadata record |
| `nodes.rs` `an_unknown_keeps_its_reason_message_and_metadata` | `rare.len() == 2` | one record of each kind; the marker `Full`, the plain unknown `Unknown` |
| `graph.rs` `two_steps_share_a_handle_exactly_when_their_public_steps_are_equal` | `steps.files.len() == 3` | interning the steps again stores no text |
| `graph.rs` `compact_step_parts_keep_every_field_apart` | file indexes 0, 1, `u32::MAX` | files `a.ts`, `b.ts`, `A.ts`, read back through the place |
| `graph.rs` `the_step_index_returns_the_same_handle_across_growth` | file index `n % 7` | a place at file `n % 7` |

The size test `a_step_is_32_bytes_and_its_index_slot_4` keeps its values;
its reason now names the place.

## Receipts

**Checks on the final source** (`checks.sh c2`, `checks-c2.log`, whole
outputs in `checks-c2/`). They ran in this order after the last source edit,
on source hash `4d6307ce…` (`git diff -- src tests`), and each passed:
- format `vrun-90bb528b`;
- lint `vrun-f6a57974`;
- the library root, which holds every test file touched, `vrun-d47daeb4`;
- the 42 other `tests/value_flow_*.rs` roots in two runs, `vrun-5c444d72`
  (21) and `vrun-d47820b4` (21);
- `tests/value_flow_cli.rs` alone, `vrun-d2e5c721`;
- `tests/process_limits.rs`, `vrun-acd8146f`;
- the runtime oracle, `vrun-7cd57a09` (32 of 32 run, 0 skipped).

Just before them, the strict comparison passed on the release binary, whose
compiled code the final source does not change: 3,144 of 3,144 identical, 0
`Internal` (`strict.sh`, `compare-pre-c2.json`).

The first source's checks (`checks.sh c1`, on `42857957…`) had passed too:
- format `vrun-a761323c`, lint `vrun-26046680`;
- library `vrun-a2304a26`, roots `vrun-61c967aa` and `vrun-4ca00cd8`;
- CLI `vrun-b57d27ff`, process limits `vrun-a854d90c`;
- oracle `vrun-362fb04f`.

**First-candidate runs**, all on the first source:
- release build (`c1-release-cargo.log`);
- census runs `v7i-census-head-{1,2}`, `v7i-census-mem-1`,
  `v7i-census-c1-{1,2,3}` and, after review, `v7i-census-v4e2-1`;
- marker pairs `v7i-m{1,2,3}-{pre,cand}` and `v7i-l{1,2,3}-{mem,cand}`;
- plain pairs `v7i-p{1,2}-{pre,cand}`;
- token differential `token-c1-*.jsonl`.

Machine files are `.cc/temp/v7i/<run>-machine.txt`. The first build attempt was
stopped when lint failed (an unused import, a test-only function, and
iteration methods the module denies), before any run used it.

## Scope

- **No behavior, output or distribution surface changes:** `git diff --stat
  HEAD -- plugins SHARED_AGENTS_BLOCK.md COMMANDS.md docs/cli-reference.md
  tests fixtures` prints nothing.
- **Out of scope, not shipped:** the value cap, collapsing cycles, adjacency
  lists, the solver's rules, and any new modeling.

## For a later step (not done here)

- **Capacity doublings:** the metadata records, 2,042,026 in 2,097,152, are
  near their next doubling. That is measured: length and capacity at the end
  of solving. The index has room for 25.2 M pairs (16.4 M now). For
  `turned_away`, `into_unknowns`, `direct_escapes` and `solver.external` the
  census shows only that their capacity doubled. A census that records
  their lengths, and `turned_away`'s peak length, would say how near the
  next doubling each is.
- **The baseline:** the freed base and the load line still move by 150 to
  330 MB between runs of one binary, more than the margin a feature
  increment is judged by.

## V7j. Compact property-lookup records (2026-11-30)

The key in `Watches::owner_parts` stores the property and origin as checked
32-bit indices and the lookup part as one byte. The value is a 16-bit ID.
A repeated lookup compares the previously indexed `OwnerRead` directly.
A new or changed record interns the full value by its existing derived
equality, including both string-carrying `Member` variants. Each request
owns its state IDs until it finishes. Pair and operation removal discard
the same records as before.

From `edges.rs` this takes the compact handle and the equality check against
its referent. The watch table has deletions, so it retains its existing hash
table. From `nodes.rs` it takes a checked index into a side vector.
tsz's `crates/tsz-solver/src/intern/core/interner/storage.rs` keeps a full-value
map to IDs and a vector for the reverse lookup. Here both are request-local.

Property and origin indices through 4,294,967,295 use `graph::narrow`.
State IDs 0 through 65,535 represent 65,536 distinct reads. At capacity a
known read still gets its original ID. The next distinct read fails the
checked conversion before insertion. As in V7d, the semantic worker turns
an exhausted representation into the request failure `Internal`.

No behavior changes, so there is no failing answer test to write. No existing
test expectation or distribution surface changed.

The five tests added to `watches.rs` on the measured candidate cover the actual map's key and record
size, 182 distinct states (all variants, every member, both field termini,
both string payloads, and all 16 flag combinations), all four parts across
pair and operation removal, and the three representation limits. The state
limit test occupies the earlier vector slots and exercises the last two IDs,
reuse at capacity and the first unrepresentable ID.

The old layout and test scaffold failed four assertions in `vrun-9cc4d385`,
including 24/56 B against 12/16 B. The measured candidate’s library passed in
`vrun-4eae834d`. Throwaway faults in
`vrun-1fb94b3f` retained a forgotten pair or operation, stored the wrong
state, or wrapped the property, origin or state ID. Each of the six ran
the intended test and failed its assertion.

### Measured cost on `module-const`

| End-of-solve census | Key / record B | Live records | Usable capacity | Row B |
| --- | ---: | ---: | ---: | ---: |
| Baseline `45f0517f99d6` | 24 / 56 | 3,727,428 | 7,340,032 | 478,150,653 |
| V7j `2e1a0b6138b9` | 12 / 16 | 3,727,428 | 7,340,032 | 142,606,333 |

The table row fell by **335,544,320 B**. The 16 distinct states cost 498 B in the vector and 1,311 B in its index. Each census row is the allocator’s fall in live requested bytes on dropping the table, less the census row name. The neighboring `looked_up` set still stores three word-sized indices per key, 3,343,469 live keys and 104,857,599 B on both sides. Other word-indexed watch rows include `owners` (74,149,250 B) and `runtime` (3,658,357 B). Both censuses counted 47,439,560 solver ticks, 26,344,232 inclusions and 18,377,853 edges.

The plain binaries were `.cc/temp/perf-investigation/v4fc-accepted-release-tsparse` (baseline) and `.cc/temp/v7j/candidate-tsparse` (V7j). Each request ran alone through `profile-run.sh` with 600,000 ms, 14,000 MiB and sampling disabled. Peak is the process’s peak memory footprint from `/usr/bin/time -l`, in decimal MB. Conditions below are from launch. The closing processor limit was also 100 on each run.

| Pair / order | Binary SHA-256 prefix | CPU limit | Load 1 / 5 / 15 min | Instructions G | Real s | Peak MB |
| --- | --- | ---: | --- | ---: | ---: | ---: |
| b1 | `9f3a2e945e17` | 100 | 3.42 3.24 3.31 | 381.340 | 59.91 | 6,427.861 |
| c1 | `ffb0d7d372ce` | 100 | 3.08 3.17 3.28 | 381.711 | 59.31 | 5,875.446 |
| c2 | `ffb0d7d372ce` | 100 | 3.47 3.26 3.30 | 381.223 | 59.43 | 5,905.703 |
| b2 | `9f3a2e945e17` | 100 | 3.20 3.21 3.28 | 381.940 | 59.83 | 6,412.882 |

Mean peak fell from 6,420.371 to 5,890.574 MB, a saving of **529.797 MB**. Mean instructions went from 381.640 to 381.467 G (−0.172 G), meeting the mean-instruction target. The paired differences were +0.372 G and −0.717 G. Repeat runs differed by 0.488 G on the candidate and 0.600 G on the baseline, so these measurements do not establish an instruction saving. Both baselines qualified at or below 386 G.

All six `module-const` processes reproduced the recorded 36 destinations and 228 unknowns. Their full stdout had one SHA-256, `618e1f17336cfedb…`, including both plain candidate runs. Raw conditions, stderr, JSON and exit records are in `.cc/temp/perf-investigation/v7j-*`; the build and comparison receipts are in `.cc/temp/v7j/`. The census executables there are `{baseline,candidate}-census/target/release/tsparse`.

### Answer and work comparisons

The plain releases matched in exit status, stdout and stderr on all 3,144
strict requests and all 13,622 token requests across the ten samples in
`.cc/temp/v4fc/final/samples.txt`. Neither binary returned `Internal`.
The historical fixture came from `d7e7067^` for each comparison and was
removed afterwards. `strict.json` and the ten pairs of token JSONL files in
`.cc/temp/v7j/` identify the results. The runtime oracle passed all 34 tests.

The library value-flow tests ran one thread at a time, including ignored
tests, on scratch copies of `480fdf6` and the measured candidate. Both
copies printed the solver tick and all ten scalar watch counters at the
end of propagation. The comparison keyed output by test name, including
the first output line. All 1,015 numeric lines from the 189 existing tests
matched, including 581 per-solve counter rows and every printed scaling
series. The candidate also passed the five new tests. The logs and
`equal-count-lines.txt` are in `.cc/temp/v7j/`.

| Check | Passing receipts |
| --- | --- |
| Release and census builds | `vrun-10146b75`, `vrun-53da22b3`, `vrun-9ca45ba4` |
| Format, lint and library (both touched modules) | `vrun-b042658e`, `vrun-123173ac`, `vrun-4eae834d` |
| 44 value-flow roots in batches of 8/8/8/8/8/4 | `vrun-d15f9934`, `vrun-ea92f581`, `vrun-a55dd5bd`, `vrun-c6e1a733`, `vrun-8954e5e8`, `vrun-01c90f8b` |
| Isolated value-flow CLI, process limits, runtime oracle | `vrun-1930f7f4`, `vrun-b00a2d18`, `vrun-2131c28a` |
| Strict set and token sample comparisons | `vrun-ec37af18`, `vrun-a60580d1`, `vrun-98b3239b` |
| Baseline, candidate and per-test count comparison | `vrun-d1695bd3`, `vrun-bcfbff36`, `vrun-3b56079d` |

The measured source diff is `.cc/temp/v7j/candidate.diff` (SHA-256
`ea48458120e5…`). The final process check found zero worktree test
executables or reference services running. Final acceptance of V4f, V4f-c
and V7j together remains with the run owner on the final bytes.

### Review follow-up

A sixth test calls `OwnerParts::forget_operation` directly. It records all
four lookup parts for operations 1 and 2 on origins 1 and 2, then forgets
operation 1. Its four parts run again on both origins and skip on the next
visit. Operation 2 continues to skip on both origins. With the scan
filtering by origin, the new test alone failed on the crossed key (1, 2)
(`vrun-82b72603`). The review change is confined to the test module and
documentation. The cost, token and scaling measurements above use the
first candidate.

The library passed with the reviewed predicate (`vrun-9f4cef5a`). All 3,144
strict responses again matched on the measured releases (`vrun-af087b46`).
The final checks passed for format and lint (`vrun-7cccdd2c`, `vrun-0b23664c`),
the value-flow integration roots (`vrun-7241c659`, `vrun-fed1158e`, `vrun-211c10df`, `vrun-43aec3c9`, `vrun-1e161232`, `vrun-82254e6b`),
the isolated CLI, process limits and runtime oracle (`vrun-ed4cdfc0`, `vrun-d9301168`, `vrun-5512f5f4`).
Full receipts and the test-only diff are in `.cc/temp/v7j/advice/`.
