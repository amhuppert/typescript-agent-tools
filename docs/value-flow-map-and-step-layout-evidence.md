# Value-flow location maps and steps: compact layout (V7e)

Increment V7e of `docs/flow-plan.md`'s V7 section, recorded 2026-11-26. It is
the second layout step toward the 4.5 GiB request-growth ceiling (charter,
"Value-flow memory limit"): steps 3 and 4 of the V7c census's "What it
suggests" (`docs/value-flow-memory-evidence.md`). No answer changes.

Pre-change binary: `.cc/temp/perf-investigation/v7d-accepted-release-tsparse`
(`ac93a5ee…`, V7d's accepted bytes). One candidate, in `.cc/temp/v7e/`:

| Candidate | Source | Release binary |
| --- | --- | --- |
| 1 (final) | `c1.diff` (`1a783c98…`) | `c1b-release-tsparse` (`a3c1c464…`), the binary of record |

**Two release builds of the one source.**
- **First build** (`c1-release-tsparse`, `4b54b5bb…`): Cargo invoked
  directly, not through the required wrapper. It took the first strict
  comparison, an unwrapped token run and the first plain run, and no other
  receipt.
- **Second build** (`c1b-release-tsparse`): after review, Cargo ran through
  `profile-run.sh` (600000 ms, 14000 MiB, sampling 0), alone, as
  `v7e-c1-release-build`. It compiled for 6 m 01 s, exited 0, and peaked at
  2.30 GB RSS.
  - The wrapped command enters the worktree before calling Cargo
    (`bash -c 'cd … && exec cargo build …'`), because Cargo reads the
    worktree's `.cargo/config.toml`, which points crates at `vendor/`, from
    its working directory.
  - A first wrapped attempt was a no-op: Cargo found the build fresh in
    0.52 s and produced identical bytes (`c1-wrapped-runs-noop-build.log`).
    That attempt was ended, the crate's release artifacts were cleaned, and
    the build was run again; its log shows `Compiling typescript-parser`.
- **The two binaries differ in 119,693 bytes.** Every build of this tree
  differs in its build stamps (V7d); this difference was not analyzed
  further.
- **Every answer receipt below was taken on both builds.** The second
  build's receipts come from `c1-wrapped-runs.sh`, logged in
  `c1-wrapped-runs.log`.
- **What the comparison scripts do with a difference.** `compare-pre.mjs`
  records a differing answer in its report and exits zero. The driver prints
  the counts and continues. So the verdict rests on the recorded counts, not
  on any exit status. On the binary of record (`a3c1c464…`), against the
  pre-change binary (`ac93a5ee…`):
  - **Strict set:** `compare-pre-c1b.json` lines 11, 12 and 15 read
    `"identicalBytes": 3144`, `"layer1Differing": 0` and `"internal": 0`, and
    its `differing` list is empty. `c1-wrapped-runs.log` line 10 prints the
    same counts for all 3,144 requests (`internalBefore` 0).
  - **Token sample, each part:** `c1-wrapped-runs.log` lines 17 to 19 read
    `v4d-1 identical`, `v4d-2 identical` and `v4e1 identical`, from `cmp` of
    the candidate's and the pre-change binary's outputs. Lines 20 and 21
    show the candidate equal to V7b's records, and line 25 reads
    `Internal: 0` over all 9,962 records.
  - **Per part, the files** (`tokenw-{cand,pre}-*.jsonl`): v4d-1 has 4,610
    records on each side (SHA-256 `86d1acf0…`), v4d-2 has 4,608
    (`75f11658…`), and v4e1 has 744 (`71a76d92…`). Each part counts 0
    `Internal` on each side.
  - **What the `Internal` count matches:** an escaped `"kind\":\"Internal`.
    The same escaping matches thousands of `kind` fields in each part, so
    an `Internal` kind would be counted.

The first check run of candidate 1 (`c1-attempt1.diff`, `897ea1ae…`) failed
lint and both Rust test runs: the non-test library did not compile, because
the step index called `Result::expect_err`, which needs `Debug` on `StepId`,
and `StepId` derives `Debug` only in tests. Clippy also rejected four
iterations in the new tests. That source was never built as a release binary or compared. The fix
is a `match` and four rewritten test iterations, all in `c1.diff`. Every receipt
below is for `c1.diff`, after its last source edit.

## The layouts

**Location-keyed maps** (`Graph::messages`, `Graph::boundary_sites`):
- **Key:** the nodes' `Place`, 20 B: a file handle into V7d's one text table,
  and start and end as V7d's 32-bit line and column `Point`s. Places are
  equal exactly when locations are. No key owns a file name.
- **Messages:** a `FastMap<Place, [Option<Text>; 4]>`, one slot per reason,
  each a handle into the same text table. A winning message is interned
  there, and a losing offer stores nothing.
- **Boundaries:** a `FastMap<Place, u32>` holding the boundary's node id,
  narrowed as edges narrow ids.
- **One text owner.** `Nodes` gained four operations: `node_place`,
  `find_place` (a lookup that stores nothing; no entry can be at a file that
  is not stored), `intern_text` and `text_of`. `Place` and `Text` are opaque
  outside `nodes.rs`.
- **Order of offers.** The offer sequence and `message_precedence` are
  unchanged. `offer_message_at` keeps its signature and debug assertion. It
  now keys on the unknown's own place, which that assertion already required
  to equal the record's.
- **Iteration.** Neither map is iterated, before or after. The standard
  hasher gives way to FxHash, as `src/hash.rs` allows for fixed-size keys of
  ids.

**Steps** (`Steps`):
- **A step's parts are 32 B,** down from 64 B (`StepParts`; pinned by
  `a_step_is_32_bytes_and_its_index_slot_4`, whose comment gives the reason):
  - the step file index (4 B) and two `Point`s (16 B);
  - the argument index and the key index, 4 B each. An absent one is a clear
    bit in a presence byte with its field zero, so derived equality stays
    exact, and the last value of each 32-bit range stays usable;
  - the name byte.
- **Why not 24 B:** the index and the key are independent in `StepSpec`, so
  each needs its own field. 28 B would have needed a new invariant that no
  step has both, or a new 24-bit limit.
- **The index stores each part once** (`StepIndex`). Open addressing with
  linear probing, at most half full. Each slot is an `Option<StepId>` of 4 B,
  and a probe compares through `Steps::parts`. Handles still count from one
  in first-interning order. A lookup of a stored step allocates nothing,
  because the table grows only to insert.
- **Unchanged:** the steps' own file table (an existing test asserts
  `graph.steps.files.len()`) and key table.

**Callers.** No code outside `graph.rs` and `nodes.rs` names `Place`, `Text`,
`Point`, `StepParts`, `StepIndex` or the two maps. Producers, the solver and
search call `unknown`, `boundary`, `boundary_at`, `offer_message_at`,
`message`, `register_boundary`, `step_id` and `public_step` as before.

**The rare-data record (item 3) is unchanged.** The census below counted its
records by field for the first time. Splitting unknown-only records into
their own table is local to `nodes.rs`. It would still change an existing
assertion: `an_unknown_keeps_its_reason_message_and_metadata` asserts
`nodes.rare.len() == 2`. This increment keeps existing tests unchanged, so
the split is left for a later step, with the counts below.

**From tsz:** nothing. Its solver interner keys sharded `DashMap`s by the
value itself (`crates/tsz-solver/src/intern/core/interner.rs:279`), which
stores the second copy this increment removes.

## Answers

- **Strict set:** all 3,144 requests byte-identical to the pre-change
  binary, with 0 `Internal` before and after, on each build
  (`compare-pre-c1b.json`; first build `compare-pre-c1.json`).
- **Token sample, the receipt of record:** all 9,962 requests (v4d parts 1
  and 2, v4e1), byte-identical to the pre-change binary and equal to V7b's
  records, with 0 `Internal` (`tokenw-*.jsonl`).
  - Each of the six runs (three parts, each on the second build and the
    pre-change binary) ran through `profile-run.sh` (600000 ms, 14000 MiB,
    sampling 0), alone, as `v7e-token-{cand,pre}-{v4d-1,v4d-2,v4e1}`. All
    exited 0, in 14 to 51 s each.
  - The earlier run on the first build invoked Node directly under `time`,
    not through the wrapper (`token-run.log`). It gave the same result, and
    it is superseded.
- **Fixture:** `fixtures/value-flow/auto-accessors-replacement-define` was
  restored from `d7e7067^` for both runs and removed afterwards.
- **`module-const`:** the census run and both plain runs give
  `.cc/temp/v7b/corpus-answers/accepted-module-const.json` (`partial`, 36
  results, 228 unknowns).
- **Counted work:** `cargo test --lib value_flow -- --nocapture
  --include-ignored --test-threads 1` (`counts-c1.txt`), compared with
  `.cc/temp/v7b/count-lines.py` against V7d's `counts-c4.txt`.
  - Run on one thread, each test's first printed line joins its `test …
    ...` header, which the script skips. `counts-c1-split.txt` splits those
    headers off and changes nothing else.
  - All 377 of V7d's count lines are present and equal, every scaling
    shape's series included.
  - The one extra line, `eval environments total edges: … [2814, 5566,
    11070]`, is in V7d's file too, joined to a test header there.

## Memory

**Method.** V7d's census, unchanged except for two count lines (not bytes):
the tables' lengths and capacities, and the rare records by field. It is
generated into a throwaway scratch copy and not shipped (`make-census.sh`,
`gen-census.py`, `census.rs`; applied patch `census.diff`; binary
`census-release-tsparse`, `d58be588…`). As in V7d, that throwaway binary was
built by `make-census.sh`, calling Cargo directly, not through the wrapper.
The run used
`TSPARSE_V7C_CENSUS=solved`, through `profile-run.sh` (600000 ms, 14000 MiB,
sampling 0), alone (`.cc/temp/perf-investigation/v7e-census-solved/`). Load
average was 2.8 to 3.3, with 5.6 to 6.5 GB of swap in use
(`census-machine.txt`).

**Requested bytes at the end of solving** (against V7d's census, run on
V7d candidate 1; `census-compare.txt`):

| Rows | V7d | V7e |
| --- | --- | --- |
| `graph.messages` | 489,633,204 | 77,594,626 (1,124,668 places) |
| `graph.boundary_sites` | 181,509,702 | 52,428,796 (944,053 places) |
| **location maps** | **671,142,906** | **130,023,422** |
| `graph.steps.parts` | 268,435,439 | 134,217,711 (3,134,164 steps; capacity 4,194,304 × 32 B) |
| `graph.steps.ids` | 306,184,193 | 33,554,417 (8,388,608 slots × 4 B) |
| step files (`files`, `file_ids`) | 690,503 | 690,483 |
| step keys (`keys`, `key_ids`) | 4,682,063 | 4,682,063 |
| **steps** | **579,992,198** | **173,144,674** |
| node texts (texts, kinds, kind ids) | 4,880,504 | 4,878,428 |
| census sum, all tables | 6,652,582,589 | 5,704,613,505 |

- **Savings:** the location maps save 541,119,484 B and steps 406,847,524 B.
  The census sum falls by 947,969,084 B (0.95 GB). The V7c census had
  estimated 0.55 GB and 0.4 GB.
- **The node text rows are not comparable text by text.** V7d's census ran
  on its candidate 1, which kept kind texts apart (2,916 B). In V7e's
  table, kinds share the one text table with every other text, messages
  included. The texts row grew by 168 B and the group fell by 2,076 B. The
  receipts do not say which texts account for either change.
- **The step file rows** are `a5ab87a`'s code, which V7d's candidate 4
  restored. V7d's census ran on its candidate 1, whose table was 20 B larger.
- **The kind rows** are V7d candidate 4's list and map, measured here for the
  first time.
- **Every other row** (236) is byte-for-byte equal to V7d's.

**Footprint and live bytes by phase** (bytes):

| Phase | V7d footprint | V7e footprint | V7d live | V7e live |
| --- | --- | --- | --- | --- |
| project loaded | 2,028,380,160 | 1,787,375,616 | 1,778,131,014 | 1,536,027,202 |
| fact collection done | 3,824,250,880 | 3,682,217,984 | 4,448,120,464 | 4,186,815,024 |
| solving done | 7,539,404,800 | 6,839,623,680 | 8,090,502,566 | 7,142,533,522 |
| search done | 7,540,076,544 | 6,840,279,040 | 8,090,708,657 | 7,142,739,613 |
| request's data freed | 1,712,181,248 | 1,733,140,480 | 1,438,121,500 | 1,438,121,500 |

**Footprint growth over the loaded project:**

| | V7d | V7e |
| --- | --- | --- |
| end of fact collection | 1,795,870,720 | 1,894,842,368 |
| end of solving | 5,511,024,640 | 5,052,248,064 |
| end of solving, over the freed base | 5,827,223,552 | 5,106,483,200 |

**Against the ceiling: growth is not under 4,832 MB.** At the end of
solving it is 5,052 MB over the loaded project, 220,409,856 B above
4.5 GiB (4,831,838,208 B), and 274,644,992 B above over the freed base.

**The loaded-project baseline moved between the two runs.** At "project
loaded", footprint and live bytes are both about 242 MB lower than in V7d's
run. Load code did not change, and live bytes after freeing are equal to the
byte. So growth measured over the load phase shifts with that baseline.
- At fact collection's end, footprint growth reads 99 MB higher than V7d's,
  while live bytes over the freed base fell by 261 MB (3,009,998,964 to
  2,748,693,524).
- The cause of the moving baseline was not measured.

**Footprint at the end of solving fell by 699,781,120 B,** 248 MB less than
the requested-byte saving. In V7d the footprint saving exceeded it. Neither
difference is attributed. This run had 0.6 to 1.0 GB more swap in use than
V7d's.

**Rare records by field (counted, not bytes):**
- **Totals:** 3,166,286 records in a table of capacity 4,194,304 (285 MB at
  68 B), for 7,234,962 nodes.
- **By kind:** 1,191,484 hold only an unknown, 1,974,799 only metadata, and
  3 both.
- **Field use:** 1,166,789 have an owner; none has a key class on this
  request.
- **Estimate for the next step, not measured:** an unknown-only table of 8-B
  records would leave 1,974,802 records under a capacity of 2,097,152. The
  rare table would fall to about 143 MB, plus about 17 MB for the new table:
  some 126 MB of requested bytes.

**Plain `module-const` runs** (each alone; 600000 ms, 14000 MiB, sampling 0):

| Binary | Instructions | User (s) | Sys (s) | Peak footprint |
| --- | --- | --- | --- | --- |
| V7d final candidate (`v7d-c4-module-const`) | 334,124,528,459 | 57.73 | 12.03 | 7,484,805,120 |
| V7e candidate 1, first build (`v7e-c1-module-const`) | 318,127,184,609 | 53.00 | 8.97 | 6,773,907,456 |
| V7e candidate 1, second build, of record (`v7e-c1b-module-const`) | 322,112,111,634 | 85.82 | 15.95 | 6,803,435,520 |

- **Machine during each V7e run:**
  - first build: load average 3.2 to 3.5, with 6.4 to 6.9 GB of swap in use
    (`plain-machine-c1.txt`); max RSS 6,239,715,328;
  - second build: load average 17.1 falling to 8.1 from other work on the
    machine, with 3.8 to 6.9 GB of swap in use (`plain-machine-c1b.txt`); max
    RSS 6,214,025,216. Its user and sys times reflect that load.
- **Peak footprint** is 681 to 711 MB below V7d's final run.
- **Instructions are not claimed to fall.** V7d recorded one binary counting
  331 to 354 G under different load, a wider spread than this difference.
- No claim rests on wall time, and none is made about the 30 s limit.

## Owner ruling 1 (2026-11-27, `ruling:ae7ba752-2fab-4791-93f8-f6b8e05eaa4f`)

Both findings of the second review were about process and wording; no
answer or measurement was in question.

1. **Test order (criterion 5).** Two of the eight new tests were written
   after the code they cover, and that cannot be changed afterwards. The
   recorded demonstrations meet the criterion's purpose, that each new test
   detects the defect it names:
   - the repeated-message test fails on `HEAD`'s code (599 allocations for
     400 offers);
   - the place-key test fails under each of the three mutations of the key.

   The account of which tests came first stays as written below. From here
   on, criterion 5 reads "each new test is shown to fail without the
   behavior it pins", and the order is not a finding.
2. **The comparison scripts.** The sentence now says what the scripts do,
   and the verdict cites the recorded counts ("What the comparison scripts
   do with a difference", above).
3. **The wrapper.** "Each alone, with `profile-run.sh`" was meant for the
   corpus requests only: the census run and the plain `module-const` runs.
   Builds, comparison scripts and token runs do not need it. The wrapped
   build and token runs done under the stricter reading stand.
4. **No source changes.** The source stays `c1.diff`: `git diff -- src`
   still hashes to `1a783c98…`. The check is format only, and it passed
   after the documents changed (`vrun-1bc2ad79…`).

## Checks (after the last source edit)

- **Six new unit tests were written first.** They ran red on `todo!()`
  bodies, except the size pins, which held once the types existed:
  - `nodes.rs`:
    - `a_place_is_20_bytes`;
    - `a_place_is_found_only_at_a_stored_file_and_differs_in_each_part`
      (file, start line or column, end line or column, start and end
      swapped, a case-folded file name);
    - `a_message_text_shares_the_one_table`: one handle per text, whether
      it is stored as a kind or as a message.
  - `graph.rs`:
    - `a_step_is_32_bytes_and_its_index_slot_4`;
    - `compact_step_parts_keep_every_field_apart` (each field alone, an
      absent index or key against 0 and the last 32-bit value, and the
      largest coordinates);
    - `the_step_index_returns_the_same_handle_across_growth` (5,000 steps:
      the same handle on every lookup across each growth, at most half full,
      no allocation on lookup).
- **Two graph tests were written after the code they cover,** not first.
  The message and boundary operations had already been rewritten against
  places when these tests were added, and the tests use only operations
  V7d already had:
  - `places_differing_in_one_part_keep_their_own_boundary_and_message`;
  - `a_message_offered_at_many_places_is_stored_once`, the graph-level test
    of a repeated message stored once.

  So neither has a red step on unfinished code. Their sensitivity was shown
  afterwards, in two ways:
  - **Against `HEAD`'s code** (a scratch copy with both tests added;
    `red-check.log`):
    - `a_message_offered_at_many_places_is_stored_once` failed: 599
      allocations for 400 offers of stored texts, against 0 now;
    - `places_differing_in_one_part_keep_their_own_boundary_and_message`
      passed, since it pins behavior that does not change.
  - **Against mutants of the new key** (a scratch copy of `c1.diff` whose
    `Place` equality and hash ignore one part, chosen by an environment
    variable; `mutation.diff`, `mutation-check.log`):
    - the place-key test fails when the file, the start or the end is
      ignored;
    - it passes unmutated.
- **Registered checks:**
  - format: `vrun-1584507f…`;
  - lint: `vrun-05f56c62…`;
  - `test` on `src/lib.rs` and the 40 other `tests/value_flow_*.rs` roots:
    `vrun-60090874…`;
  - `tests/value_flow_cli.rs` alone: `vrun-041398f5…`;
  - the runtime oracle `tools/value-flow-oracle.test.mjs`, 30 of 30 run:
    `vrun-964e2a24…`.

  The full receipts of these runs and of the failed first run are saved as
  JSON in `receipts/` (`cctl validate status --json`; summary in
  `receipts/summary.txt`). The first run's lint and both Rust test runs exited
  101; the second run's five checks exited 0.
- **The script that ran them masked failures.** `c1-checks-masking.sh` piped
  each `cctl` run through `tail` or `grep` and ended with a success line.
  After the first run's three failures it still printed `CHECKS-DONE`.
  - The verdicts above come from the receipts, not from that script's log.
  - `c1-checks.sh` now writes each run's whole output to its own file. It
    has not been rerun: the source is unchanged since the passing receipts.
- **No existing test changed.** Both test modules gained lines only, at
  their ends; no hunk removes a line in either.

## For a later step (not done here)

- **Settle the loaded-project baseline before claiming the ceiling is met.**
  Its 242 MB movement between two runs is larger than the 220 MB still
  over. Over V7d's baseline, this run's end-of-solving footprint would read
  4,811 MB, 21 MB under. Either find what is still live at the load marker,
  or report growth over both the load and freed baselines from more than
  one run.
- **Unknown-only rare records:** about 126 MB (estimate above). It changes
  one existing test's assertion.
- **Steps' second file table:** `Steps::files` and `file_ids` (0.69 MB) sit
  beside the nodes' text table. A `Place` in `StepParts`, still 32 B, would
  drop that second file interner, at the cost of rewriting the existing
  assertion `graph.steps.files.len() == 3`.
- **V7c's step 2,** adjacency and edges, estimated at 0.75 GB.

## Scope

- **No behavior, output or agent surface changes:** `git diff --stat HEAD --
  plugins SHARED_AGENTS_BLOCK.md COMMANDS.md docs/cli-reference.md tests
  fixtures` prints nothing.
- **Unchanged:** edges, adjacency, storage, name maps, the watch tables,
  value sets, the rare-data record, the steps' file and key tables, fact
  order and parallelism.
