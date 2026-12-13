# Value-flow node layout: compact nodes, rare data in a side table (V7d)

Increment V7d of `docs/flow-plan.md`'s V7 section, recorded 2026-11-26. It is
the first layout step toward the 4.5 GiB request-growth ceiling (charter,
"Value-flow memory limit"), step 1 of the V7c census's "What it suggests"
(`docs/value-flow-memory-evidence.md`). No answer changes.

Pre-change binary: `.cc/temp/perf-investigation/v7b-accepted-release-tsparse`
(`80ff1f99…`, commit `a5ab87a`). Four candidates, each a diff of `src`
against `HEAD`, in `.cc/temp/v7d/`:

| Candidate | Source | Release binary | What it changed |
| --- | --- | --- | --- |
| 1 | `c1.diff` (`8301901d…`) | `c1-release-tsparse` (`ed29eac9…`) | the layout |
| 2 | `c2.diff` (`39eef613…`) | `c2-release-tsparse` (`5f6d88af…`) | restored four existing test assertions' text that candidate 1's rewrite had reworded |
| 3 | `c3.diff` (`0c8526e1…`) | `c3-release-tsparse` (`648d71f8…`) | the five blocking findings of the first review (below) |
| 4 (final) | `c4.diff` (`e2495571…`) | `c4-release-tsparse` (`ac93a5ee…`) | the second review's findings and owner ruling 1 (below) |

**Which receipts are whose:**
- The token sample and the census are candidate 1's (first candidate only).
- The strict comparison ran on every candidate, and every per-candidate
  check ran after each one's last source edit.
- Counted work ran on candidates 1, 3 and 4.
- The plain `module-const` run is recorded for candidates 1, 3 and 4.

Candidate 2's binary differs from candidate 1's only in build stamps
(`c1-c2-binary-diff.txt`):
- 16 bytes are the image UUID;
- the rest is `build.rs`'s per-build identity (`TSPARSE_SERVICE_BUILD`, a
  timestamp and pid), as text and as immediates in the version text's code.

Every build of this tree differs in those bytes.

## The layout (candidate 4)

One owner, `src/project/semantic/value_flow/nodes.rs` (`Nodes`), holds the
node array and its side tables. `Graph` keeps its accessors (`node`, `site`,
`location`, `kind`, `compare_sites`, `node_unknown`, `reason`, and the new
`report`, `set_report` and `is_unknown`) and delegates to it.

**A node is 28 bytes and owns no heap block** (`Node`). The size is pinned by
`a_node_is_28_bytes`, whose comment gives the reason. It holds:
- a place, 20 B: a file text handle, and start and end as line and column
  pairs, each coordinate in 32 bits;
- a 16-bit kind index;
- the report, 1 B, held in a `Reported` view;
- one byte (`Bits`) packing the role (two bits) and whether the node has a
  rare-data record (the high bit);
- the record's index, a full `u32`, 4 B.
  - A node has at most one record, so record indexes run as far as node
    ids do, to `u32::MAX` (`narrow`).
  - The record flag, not an index value, says "no record", so every index is
    usable.
  - A record past `u32::MAX` fails through `narrow`, as a node id past it
    does in an edge or a value set.

**The rare-data table** (`Rare`, 68 B a record) holds what few nodes carry:
- the public metadata: role, name, key and key kind as text handles, the key
  class as a place, and the owner as a text handle and a place;
- an unknown's (or marker's) reason, as the `Reason` enum, and the message it
  was made with, as a text handle.

A node has a record only when it has metadata or is an unknown. An unknown's
location is its node's, and its path stays empty until search. Both were
true of every `Unknown` the graph made, so neither is stored.

**Each node text is stored once** (`Texts`, private to `nodes.rs`). One table
holds every node text: kinds, files, metadata and unknown messages. Each
distinct text is one shared block, which the table and its index both reach,
and texts are equal only byte for byte. A kind is a 16-bit index into a short
list of handles into that same table (`kinds`, `kind_ids`), so a text that is
both a kind and a name, such as `variable`, is stored once
(`a_text_in_several_fields_is_stored_once`).

**Text and kind limits (owner ruling 1, 2026-11-26,
`answer:dbe88ea4-3360-41e8-894e-55e1d4441c09`).** The ruling accepts the
32-bit limits: keep one 32-bit text table and the 16-bit kind index. Past
them, a request fails with the failure of the graph's existing 32-bit
limits on edges, steps and keys, and never answers from a truncated table.

The text table holds at most 2^32−1 distinct texts, and the kind index
65,536 distinct kinds. A request past either fails through a panic, which
the semantic worker reports as `Internal`. Neither is reachable in practice,
each for its own reason:
- **Texts:** 2^32 distinct texts need tens of gigabytes of text alone, and
  the request memory limit stops a request long before.
- **Kinds:** memory does not bound kinds, since 65,537 short kinds would fit
  easily. Kinds are a closed vocabulary that production code chooses, and no
  input text becomes a kind. Every kind is one of these:
  - a string literal in the value-flow source: `site`'s first argument, a
    `Site` built in place, or `set_kind`;
  - such a literal passed through `Facts::origin` or `Facts::allocation`;
  - a copy of an existing node's kind.

  So the set is fixed when tsparse is built: a few dozen kinds.

The baseline, whose nodes owned their strings, had neither limit. The ruling
reads criterion 7 as "no change for any request that runs within the request
limits". Two tests start each counter near its limit (a test-only offset)
and show the overflow fails rather than wrapping:
- `the_text_table_keeps_its_last_handle_and_fails_past_it`;
- `the_kind_index_keeps_its_last_kind_and_fails_past_it`.

**Steps are as before.** They keep their own file table, unchanged from
`a5ab87a`, because step storage is outside this increment. As before, a
file's name is stored once for nodes and once for steps.

**Positions are kept, not converted.** Producers build a node's `Location`
through the project's position owner (`semantic::location_parts`, which
calls `SourceText::position`). The node stores those one-based line and
column numbers less one, and `location()` adds the one back
(`nodes.rs:88`). Nothing converts between bytes and lines.

The range is the program input limit's. A program input holds at most
`u32::MAX` bytes (`check_length`, `program/capture.rs:141`). So its lines and
UTF-16 columns run from 1 to `u32::MAX + 1`, and the exclusive end of a
one-line file of that length is column `u32::MAX + 1`. Stored less one, every
such coordinate fits 32 bits. A coordinate outside the range fails, a panic
the semantic worker reports as `Internal`: zero, or past `u32::MAX + 1`, and
no input has either.

A byte span instead would have needed one of two things:
- every one of the 266 producers in `facts.rs` alone to pass spans;
- or the graph to convert line and column back to bytes and then bytes back
  to line and column for output.

It would also have broken the graph unit tests that use made-up locations.
It would save another 8 B a node, about 67 MB at the census's 8.39 M node
slots.

**What callers see:**
- Every production read or write of a node goes through an accessor.
  - Report: `facts.rs:2221`, `:7492`; `solve.rs:2141`, `:4321`;
    `search.rs:381`.
  - Role: `graph.rs`, through `Nodes::role` and `set_role`.
- `Node` and its fields are private to `nodes.rs`. `Nodes` has no index
  operator outside tests.
  - One existing test prints `graph.nodes[node].report` (`solve.rs:5596`).
    For it, `Nodes` is indexable in test builds, and the index returns the
    report's own view (`Reported`), not the node.
  - So that test reads the report, not the layout. It would compile
    unchanged if the report moved out of the node.
- `Graph::node_unknown` builds the owned public `Unknown` on demand, for
  search and tests. The solver's and search's non-test reads use `reason()`
  and `is_unknown()`, which build nothing.
- `offer_message_at` takes the record place the unknown was made at, so a
  repeated offer borrows that record's location rather than building one.
  - `producers_run_again_copy_no_location_or_key_to_describe_an_existing_step`
    failed until this change, when candidate 1's first version built a
    `Location` per offer.
  - A debug assertion checks that the place is the unknown's own.

## Review findings fixed in candidate 3

Each code defect has a reproduction test that ran red on candidate 2's code
and passes now.

1. **A valid end-of-file column became `Internal`.** Coordinates were stored
   as their own value in 32 bits, so column `u32::MAX + 1` (the end of a
   one-line file of `u32::MAX` bytes, which capture accepts) panicked.
   - Now stored less one (above).
   - Test `every_coordinate_of_a_largest_file_is_kept`: coordinates 1, 2,
     `u32::MAX - 1`, `u32::MAX` and `u32::MAX + 1`, as line, as column and
     as an end. Red: "value-flow position outgrew 32 bits".
   - Test `a_coordinate_no_file_has_fails`: `u32::MAX + 2` as line, column
     and end, and 0 as line and column, each failing with its own message.
   - Not run: a 4 GiB fixture through a whole request. The boundary is
     tested at the owner that stores the coordinate.
2. **A valid rare-data index aliased "no data".** The handle was the index,
   with `u32::MAX` meaning no record, so record `u32::MAX` would have read as
   absent.
   - Candidate 3 made the handle `Option<RareId>`, the index plus one.
     Its test `a_rare_record_past_the_last_handle_fails` was red, because
     the old mapping accepted `u32::MAX`.
   - Candidate 4 replaced this with a full index and a presence flag
     (second review, finding 1), and renamed the tests to match.
3. **Production callers wrote and read `report` by field.** They now use
   `Graph::report` and `set_report` (above). This changes no behavior, so it
   has no reproduction test. The compiler enforces it: the fields are
   private, and in candidate 4 the node itself is.
4. **The same text could be stored twice,** once as a kind and once as a
   name. Kinds now index handles into the one table.
   - Test `a_text_in_several_fields_is_stored_once`: red with 2 texts.
5. **Step file storage had been rewritten,** which is out of scope.
   - Restored to `a5ab87a`'s code: `Steps`, `StepParts.file`, `Steps::file`
     and the public step's file.

The BOM assertion in `a_node_keeps_the_owners_position_at_each_boundary`
could not fail before. It now pushes a node at the first character after the
mark and asserts line 1, column 1; with the mark counted as text, it would be
column 2.

## Second review's findings, fixed in candidate 4

1. **The last valid node id could lose its record.** Candidate 3's handle
   was the index plus one, so the record of node id `u32::MAX` overflowed.
   - Now a full `u32` index with a presence flag (above).
   - Test `the_last_node_ids_record_has_a_handle`: indexes 0, 1,
     `u32::MAX - 1` and `u32::MAX` round-trip. It was red on candidate 3:
     "value-flow graph outgrew 32-bit ids".
   - `a_rare_record_past_the_last_node_id_fails` covers `u32::MAX + 1`.
   - `role_and_record_flag_share_a_byte` covers every role with and without
     a record, and a role change keeping the record.
2. **The shared text table could overflow while node ids fit.** Resolved by
   owner ruling 1 (above), with its two limit tests. These pin behavior the
   code already had, so they have no red step.
3. **The test-only view exposed the node.** `Nodes` indexed in tests now
   returns `Reported`, not `Node`. The duplicate `cfg(test)` declaration of
   the report field is gone.

## What was taken from tsz, and what was not

tsz (`~/gitlab/tsz`, read only, not built or run).

**Taken:**
- **The thin node:** rare data out of line and no heap allocation per node
  (`crates/tsz-parser/src/parser/node.rs:1-26`, `:35-55`), with a `u16` kind,
  32-bit positions and a 32-bit data reference.
- **32-bit id newtypes** (`crates/tsz-common/src/id/mod.rs:46`,
  `define_id!`).
  - `Text` is a `NonZeroU32` handle, in the manner of tsz's zero-sentinel
    atom convention (`id/mod.rs:28-30`), so `Option<Text>` takes 4 B.

**Not taken:**
- **tsz's `u32::MAX` "no data" sentinel** in `data_index` (`node.rs:59`,
  `Node::NO_DATA`). Candidate 1 copied it, and review found that it aliases
  a valid index (first review, finding 2). The record index here is a full
  `u32`, and a flag says whether the node has a record.
- **Per-kind typed pools,** each indexed by `data_index` according to `kind`
  (`node.rs:9-13`, `node_pools::for_each_node_pool`). Every value-flow
  node's rare data has one shape, so one table suffices.
- **The `u16` flags field.** Report and role are a byte each here.
- **Character-index positions without a file,** because a tsz node lives in
  its file's arena. A value-flow graph spans files, so a node needs a file
  handle. Its positions stay line and column, for the reasons above.
- **tsz's sharded interners** (judged not worth taking in the
  `tsz-survey-2026-11` memory note). One request-local table is enough.

## Answers

- **Strict set:** all 3,144 requests byte-identical to the pre-change binary,
  with 0 `Internal` before and after, on every candidate
  (`compare-pre-c1.json` to `-c4.json`;
  `.cc/scripts-v4p1/compare-pre.mjs`).
- **Token sample (candidate 1):** all 9,962 requests (v4d parts 1 and 2,
  v4e1) byte-identical to the pre-change binary and equal to the V7b
  records, with 0 `Internal` (`token-run.log`, `token-run.sh`).
- **Fixture:** `fixtures/value-flow/auto-accessors-replacement-define` was
  restored from `d7e7067^` for each comparison and removed afterwards.
- **`module-const`:** the census run and every plain run give the recorded
  answer `.cc/temp/v7b/corpus-answers/accepted-module-const.json`
  (`partial`, 36 results, 228 unknowns).
- **Counted work:** `cargo test --lib value_flow -- --nocapture
  --include-ignored`, compared with `.cc/temp/v7b/count-lines.py`
  (`counts-c1.txt`, `counts-c3.txt`, `counts-c4.txt`). The 373 count lines
  equal V7c's
  `counts-c1.txt` on `a5ab87a`'s solver, every scaling shape's series
  included.
  - Lines that another test's output interleaved into (`value set steps`;
    in candidate 4 also `eval environments total edges`) match once that
    output is removed; their counts are equal.
  - Candidates 3 and 4 also print the panic messages their limit tests
    provoke ("32-bit coordinate"). The script counts any line with a digit;
    they are not counts.
  - Against V7b's `round4/counts-r6.txt` there is one more line,
    `value limit one-value alive values interned`. Only r6's interim test
    printed it; the V7b commit's test, unchanged here, asserts it without
    printing.

## Memory

**Method (candidate 1).** V7c's census, rebuilt as a throwaway scratch copy,
not shipped (`make-census.sh`, `gen-census.py`, `census.rs`; the applied
patch is `census.diff`; binary `census-release-tsparse`, `3de63f62…`). V7c's
`census.diff` lacks its census module and carries the withdrawn freeing
change, so the module was rewritten:
- a counting global allocator;
- `phys_footprint` by phase;
- each table's size as the fall in live bytes when it is taken out, with
  the solver kept alive through the search as in V7c's run A.

`Nodes::census` measures the array, the rare-data table and the text tables.
Run: `TSPARSE_V7C_CENSUS=solved`, through `profile-run.sh` (600000 ms, 14000
MiB, sampling 0), alone (`.cc/temp/perf-investigation/v7d-census-solved/`).
Load average 2.7 to 2.9; 5.9 GB of 7.2 GB swap in use.

**Requested bytes at the end of solving** (V7c run A against candidate 1):

| Rows | V7c | V7d candidate 1 |
| --- | --- | --- |
| node array | 738,197,504 (8,388,608 × 88 B) | 234,881,024 (8,388,608 × 28 B) |
| metadata boxes | 549,051,212 | (replaced) |
| unknown boxes | 344,335,929 | (replaced) |
| rare-data table (capacity 4,194,304 × 68 B) | | 285,212,643 |
| node text (V7c: `node_text` table and last references) | 508,954 | 4,877,588 texts, 2,916 kinds |
| **node group** | **1,632,093,599** | **524,974,128** |
| step file rows (`steps.files`, `steps.file_ids`) | 690,483 | 690,503 |
| census sum, all tables | 7,759,702,040 | 6,652,582,589 |

- **Two savings, in requested bytes:**
  - the node group saves 1,107,119,471 B (1.11 GB). The census estimate was
    about 1.1 GB;
  - the whole census saves 1,107,119,451 B, 20 B less, because candidate 1's
    step file table grew by 20 B.
- **The other 239 rows are byte-for-byte equal to V7c's.**
- **The rare-data row is its capacity.** A capacity of 4,194,304 means more
  than 2,097,152 records were written. How many, and which fields each
  uses, was not counted.

**What candidates 3 and 4 change in these rows (not measured; the census was
not re-run):**
- the step file rows return to `a5ab87a`'s code;
- the 2,916-byte kind table is replaced by a list and a map of handles into
  the shared table, which also stores the kind texts;
- the node array and the rare-data table keep their sizes, 28 B and 68 B;
  candidate 4's record index is a 4-B `u32`, with its flag in the role
  byte.

**Footprint by phase** (bytes; V7c run A against candidate 1):

| Phase | V7c | V7d candidate 1 |
| --- | --- | --- |
| project loaded | 2,059,939,840 | 2,028,380,160 |
| fact collection done | 4,249,186,304 | 3,824,250,880 |
| solving done | 8,832,614,400 | 7,539,404,800 |
| search done | 8,833,679,360 | 7,540,076,544 |
| request's data freed | 1,745,051,648 | 1,712,181,248 |

**Footprint growth over the loaded project:**
- At the end of facts: 2,189,246,464 before, 1,795,870,720 after, 393 MB
  less. Live heap there fell by 708 MB (5,155,806,985 to 4,448,120,464).
- At the end of solving: 6,772,674,560 before, 5,511,024,640 after, 1,262 MB
  less.
- Over the freed base: 7,087,562,752 before, 5,827,223,552 after, 1,260 MB
  less.

**The footprint saving at the end of solving, 1.26 GB, is about 150 MB larger
than the requested-byte saving.** The difference between the census sum and
the footprint growth (unattributed in V7c) rose from 672 MB to 825 MB. Where
the extra footprint saving comes from was not measured. One possible source
is that the old layout made millions of small allocations (a box per
metadata and per unknown, and a `String` per field). Their allocator
rounding and per-block overhead is footprint that requested bytes do not
count.

**Against the ceiling (measured in candidate 1's census build):**
- Growth over the loaded project at the end of solving is 5.51 GB, against
  4.83 GB (4.5 GiB).
- About 0.68 GB remains, for later V7 layout steps.
- The census build's own allocator and rows run in this figure too.

**Plain `module-const` runs** (each alone; 600000 ms, 14000 MiB, sampling 0):

| Binary | Instructions | User (s) | Sys (s) | Peak footprint | Max RSS |
| --- | --- | --- | --- | --- | --- |
| pre-change, quiet machine (`post-v7b-module-const`) | 331,089,202,483 | 56.92 | 10.75 | 8,669,855,744 | |
| candidate 1 (`v7d-c1-module-const`) | 323,499,999,741 | 55.18 | 8.77 | 7,533,707,264 | 7,224,741,888 |
| candidate 3 (`v7d-c3-module-const`) | 325,720,372,045 | 56.10 | 9.65 | 7,468,027,904 | 6,601,584,640 |
| candidate 4, final (`v7d-c4-module-const`) | 334,124,528,459 | 57.73 | 12.03 | 7,484,805,120 | 6,566,776,832 |

- **Machine during each run:**
  - candidate 4: load average 3.7 to 4.6, 5.6 to 7.3 GB of swap in use
    (`plain-machine-c4.txt`);
  - candidate 3: 3.1 to 3.4, and 5.5 to 6.9 GB (`plain-machine-c3.txt`);
  - candidate 1: 2.4 to 2.5, and 6.5 to 7.0 GB (`plain-machine.txt`).
- **Peak footprint:** the final candidate's is 1.19 GB below the pre-change
  run.
- **Instructions are not claimed to fall.** The final run counted 0.9% more
  than the quiet pre-change run, and candidates 1 and 3 counted 2.3% and
  1.6% fewer. The pre-change binary itself counted 331.1 to 353.8 G across
  three runs on this machine under different load (`post-v7b-module-const`,
  `v7c-before-module-const`, `-2`). The count moves with machine state, by
  more than these differences.
- No claim rests on wall time, and none is made about the 30 s limit.

**Suggested before the next layout step (not done here):**
- **Count rare records by field.** The table (285 MB by capacity) is larger
  than the node array. A record is 68 B, but an unknown uses 8 of them and a
  name-only or role-only record 4. A separate unknown table, or moving key
  class and owner (44 B) to a rarer table, may recover part of the remaining
  0.68 GB. Measure first.
- **Measure the layout's instruction cost on a request that does not swap.**
  - Review measured 1.4% to 1.8% more instructions than the pre-change
    binary on a 10-file synthetic project, repeatably, and did not attribute
    them.
  - One candidate cause: every metadata text is hashed on each push through
    the standard `HashMap`. `kind_ids` already uses `crate::hash::FastMap`,
    but the text table's keys are text, which `src/hash.rs` keeps on the
    standard hasher.
  - Measure before changing anything.
- **Re-key the message map by the node's place** (census step 3). That would
  let `offer_message_at` drop its place argument, which today must equal the
  unknown's own and is checked only by a debug assertion.

## Checks (after each candidate's last source edit)

- **Unit tests for the new owner** (`nodes.rs`, 15 tests in candidate 4):
  - written first, they ran red on `todo!()` bodies, except the size pin,
    which held once the struct existed;
  - candidate 3's four reproduction tests ran red on candidate 2's code;
  - candidate 4's `the_last_node_ids_record_has_a_handle` ran red on
    candidate 3's. Its two limit tests pin existing behavior (owner ruling
    1), so they have no red step;
  - what they cover:
    - interning of exact text, and a text in several fields stored once;
    - the owner's positions after CR, LF, CRLF, U+2028 and U+2029, after a
      leading BOM (an assertion that fails if the mark is counted), after a
      two-unit character, and at a file's last position, with and without a
      final break;
    - every coordinate from 1 to `u32::MAX + 1` kept, and 0 and
      `u32::MAX + 2` failing;
    - the record of the last node id round-tripping, and one more failing;
    - role and record flag sharing a byte;
    - the text table keeping its last handle and failing past it, and the
      kind index likewise, each counter started near its limit;
    - every combination of present, empty and absent metadata coming back as
      supplied;
    - kind and role changes;
    - unknowns' reasons and messages;
    - location and site orders equal to the public records' orders, with
      handles interned against text order.
- **Registered checks, candidates 1, 2, 3 and 4:**
  - `test` on `src/lib.rs` and the 40 other `tests/value_flow_*.rs` roots:
    `vrun-6ce611a8…`, `vrun-fa93264c…`, `vrun-d100b314…`,
    `vrun-79f7eb73…`;
  - `tests/value_flow_cli.rs` alone: `vrun-76d91c3e…`, `vrun-2f5f5336…`,
    `vrun-52cf2972…`, `vrun-55e97173…`;
  - the runtime oracle `tools/value-flow-oracle.test.mjs`, 30 of 30 run:
    `vrun-c99b2b20…`, `vrun-a0cd7833…`, `vrun-38e600e0…`,
    `vrun-379f35bd…`;
  - format: `vrun-e3e661e9…`, `vrun-4955e325…`, `vrun-bafa5bc0…`,
    `vrun-c9313101…`;
  - lint: `vrun-b13ce7c9…`, `vrun-0c89d844…`, `vrun-1a0f745f…`,
    `vrun-459d3f2a…`.
  - Candidates 3 and 4 ran in sequence from `c3-checks.sh` and
    `c4-checks.sh`, logged in `c3-checks.log` and `c4-checks.log`.
- **No existing test changed.** `git diff --stat a5ab87a -- tests` prints
  nothing, and no diff hunk falls in the test modules of `facts.rs`,
  `graph.rs`, `search.rs` or `solve.rs`.

## Scope

- **No behavior, output or agent surface changes:** `git diff --stat HEAD --
  plugins SHARED_AGENTS_BLOCK.md COMMANDS.md docs/cli-reference.md tests
  fixtures` prints nothing.
- **Unchanged:** edges, adjacency, the location-keyed message maps, steps,
  storage, name maps, ids outside the node, fact order and parallelism.
