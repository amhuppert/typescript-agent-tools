# Value flow: solver-core cost 1, per-arrival overhead and value sets (V7a, 2026-11-24)

The first solver-core increment of
[V7](flow-plan.md#v7-measurement-representation-and-budget). It cuts the
cost of generic propagation in `Solver::propagate`. Every answer is
byte-identical to the pre-change binary,
`.cc/temp/perf-investigation/v4p1-accepted-release-tsparse` (`22c03228…`,
built from `d7e7067`). Two changes are kept. The third, teardown, was
measured and then reverted (below). No claim is made about the 30 s or
2 GiB limits.

## Measurement before the change

One counter run on `module-const` (`--at src/lib/git/client.ts:58:14
--sinks`). It used a throwaway patch, `.cc/temp/v7a/counters.py`, with its
diff in `counters.diff` and release `a09a8f6e…`. It ran through
`profile-run.sh` at 600,000 ms, 14,000 MiB and sampling 0
(`.cc/temp/perf-investigation/v7a-counters-module-const/`), and took
150.9 s wall and 768.8 G instructions with the counters. Its reduced answer
equals `.cc/temp/v4p1/corpus-answers/accepted-module-const.json`.

| Measure | Value |
| --- | --- |
| solve | 109.0 s |
| arrivals (slot, origin) | 73,732,309 |
| arrivals at a slot with no entry in any of the 22 per-slot tables | 28,475,773 (38.6%) |
| outgoing edge ids cloned | 357,387,627, in 28,053,869 non-empty clones (the other 45.7 M clones were of empty lists and allocated nothing) |
| dropping the request's facts (the graph) | 11.13 s |
| dropping the solver | 0.90 s |
| search | 0.003 s |
| slots, values, edges at the end | 7,450,277; 73,732,309; 19,771,129 |

Value-set sizes:

| Size | Slots | Values | Share of values |
| --- | --- | --- | --- |
| 0 | 976,967 | 0 | 0% |
| 1 | 5,301,493 | 5,301,493 | 7.2% |
| 2 to 8 | 947,303 | 2,514,165 | 3.4% |
| 9 to 64 | 136,592 | 3,101,439 | 4.2% |
| 65 to 1,024 | 53,707 | 12,510,541 | 17.0% |
| over 1,024 | 34,215 | 50,304,671 | 68.2% |

The twenty largest slots are all in `src/lib/shared/deep-equal.ts`:
- **Sixteen hold 22,945 values.** They are the bindings at 14:31, 29:11 and
  38:9, and expressions at 15:17, 17:12, 18:5, 25:34, 29:18 (twice), 31:9,
  32:25, 33:26, 38:16 (twice), 40:29 and 45:24.
- **Four hold 22,174.** They are the bindings at 14:43, 30:11 and 39:9, and
  the expression at 15:20.

Four of those expressions have 743 outgoing edges each: 31:9, 32:25, 33:26
and 45:24.

What collapsing could share later, counted only:
- **Unfiltered cycles** (strongly connected components of `Filter::All`
  edges, more than one slot): 450,796 groups, the largest with 1,237,623
  slots. They span 2,841,337 slots holding 22,740,688 values, of which
  21,820,356 are beyond one copy per group. That is an upper bound: an
  unfiltered edge into a terminal (an unknown or an outbound hub) transfers
  nothing, so a group that contains one need not hold one set.
- **Single-source chains** (a slot outside those groups whose only incoming
  edge is one unfiltered edge from another slot): 1,801,091 slots holding
  7,877,990 values. Of these, 1,770,025 slots (7,846,924 values) hold exactly
  their source's set.

**The numbers support the brief's reading.** Per-arrival overhead is real.
More than a third of arrivals reach a slot with nothing registered. The
28 M arrivals at a slot with outgoing edges each allocated a copy of its
edge list, 357 M ids in all. The value sets are dominated by a few large
slots, so a set type must not grow quadratically. Teardown cost 11 s of the
151 s.

## The changes

Each change was measured on `module-const` before the next. All runs used
`profile-run.sh` at 600,000 ms, 14,000 MiB and sampling 0, with no build or
test beside them. The machine was shared with other sessions and its swap
was in use. Instructions are the comparison, and they carry kernel-side
noise of several percent: one set of bytes (`93ca918a…`, changes 1–3)
measured 617 G, 663 G and 592 G in three runs, with 50 s, 87 s and 23 s of
sys time.

| Binary | Instructions | User | Sys | Peak footprint | Answer |
| --- | --- | --- | --- | --- | --- |
| pre-change `22c03228…`, same day | 719.95 G | 173.2 s | 24.0 s | 11.62 GB | — |
| change 1 `21d24845…` | 640.05 G (−11.1%) | 154.2 s | 23.4 s | 11.66 GB | byte-identical |
| changes 1–2 `3132df34…` | 614.63 G (−4.0%) | 146.3 s | 17.5 s | 10.38 GB (−1.28 GB) | byte-identical |
| changes 1–3 `cae2f472…` (teardown, reverted) | 607.90 G (−1.1%) | 221.8 s | 31.8 s | 10.40 GB | byte-identical |
| final bytes `033d2b0c…`, once, alone | 618.41 G (−14.1% in all) | 112.7 s | 15.1 s | 10.37 GB (−1.25 GB) | byte-identical |
| review-round bytes `ef660382…`, under load | 654.26 G | 284.8 s | 55.3 s | 10.40 GB | byte-identical |
| review-round bytes `c7ee1049…`, under load | 669.59 G | 211.4 s | 54.5 s | 10.42 GB | byte-identical |

The run owner's earlier run of the pre-change binary measured 719.72 G
(`post-v4p1-module-const`).

The final bytes ran with 15 s of sys time, the least of any run here, at a
load average falling from 13 to 4. Swap stayed in use (6.6 GB at the start).
The two review-round runs above it ran under heavy load, with 55 s of sys
time each, and do not show the fixes' cost.

The final bytes are changes 1 and 2 plus the review fixes below. Those fixes
add one mark read per property arrival and per replay (the `super` base) and
one at the entry of `initialize`, and remove the built-in hook entries of
non-key conversions. A reviewer measured the round-1 review bytes
`c7ee1049…` at 0.4%, 0.8% and 3.1% more instructions than `3132df34…` on
three small programs, all in the solve. On `module-const` the final bytes
took 0.6% more than `3132df34…` (618.41 G against 614.63 G). That is within
the noise above, so the fixes are not shown to be free.

The final bytes' reduced answer equals the recorded accepted answer.

1. **An arrival costs what is registered on its slot**
   (`solve/registry.rs`). `Marks` holds one bit per per-slot table for each
   slot.
   - Every per-slot table is a `SlotTable`. Its only changing operations,
     `entry` and `insert`, take the marks and set the slot's bit, so a
     registration cannot forget it.
   - The arrival paths in `propagate`, `arrived` and `initialize` read a
     table only when `table.holds(&marks, slot)`. That method reads the
     table's own bit, so a consult cannot pair one table's bit with another
     table's list. Each table's bit is read when its work begins, as each
     table was read before, because earlier work in the same arrival may
     register on the slot.
   - `graph.super_lookups`, which a property arrival used to probe once per
     registered property, is copied at solver start into the solver's
     `super_bases` table. Fact collection writes the graph's map, and it
     stays populated; nothing writes it while solving. All three solver
     readers use the table through `Solver::super_base`, once per call and
     only when the slot is marked: the property arrival, the replay of a
     property whose key resolved late (`replay_property`), and the finishing
     pass (`finish_keys`).
   - `initialize` checks the initialization table's mark at its own entry,
     so every caller is covered: an arrival, a construction's dispatch,
     which runs it for the instances its receiver already holds, and solver
     start. Before, a construction of a class with nothing to initialize,
     reached through a call, read the table for its target.
   - A built-in conversion hook registers on its callee only when its
     conversion is a key conversion, which is the only kind with key values
     for the built-in to reach. A numeric or string conversion's built-in
     hook (`+({})`, a template) registers no BuiltinHooks entry. Its callee
     is still registered in Calls, whose arrival work dispatches the hook
     call. Before, it also registered an empty BuiltinHooks entry that an
     arrival probed for nothing. `only_a_key_conversion_registers_its_built_in_hook` counts the
     registrations: 0 for a numeric and a template conversion, more for a
     key conversion. It fails, with 4 instead of 0, when the empty entries
     are registered again.
   - No edge list or table list is cloned any more. The outgoing edges, and
     any list whose work may register more, are read by index up to their
     length when the arrival began. Lists only grow, so this is the copy the
     old code took. Lists whose work registers nothing are read in place.
   - `heritage` is a sorted `Vec` built once from the per-base `BTreeSet`s,
     in the same ascending order.

   Gain: −80 G instructions (−11.1%).
2. **Value sets** (`value_set.rs`). `ValueSet` replaces `BTreeSet<Id>` in
   `Graph::values`.
   - It iterates in ascending order, by reference and owned (for the
     snapshot copies callers take). Both iterators are opaque structs over
     private enums.
   - Its interface is insert, contains, len, is_empty, iteration, equality
     and a set-style `Debug`.
   - It keeps up to 3 values in place, up to 256 in one sorted vector and
     more in a boxed B-tree. All are stored as 32-bit ids through
     `graph::narrow`, the owner of the 32-bit id rule.
   - A set is 24 bytes, as before, but one value no longer allocates a
     B-tree node of about a hundred bytes.
   - An insert moves at most 256 values, and a B-tree is never rebuilt.
   - The determinism lint is exempted for one item only: the owned
     `into_iter`, which consumes the set's own array, vector or tree.
     Equality is written without the guarded iterator methods.

   Gain: −25 G instructions (−4.0%) and −1.28 GB peak.
3. **Teardown, measured and reverted.** For one candidate, the direct CLI
   path skipped freeing the request's facts. That took a session-level
   switch that `ProjectSession::for_one_request` set. That constructor is
   public library API, and its documentation promises correct repeated use.
   A library caller could execute value-flow requests through it, drop the
   session and keep running, with one graph never freed per request.
   - **Why reverted:** any mechanism the binary can reach is public API of
     the library, so skipping the free is not clearly safe. The brief's
     fallback applies.
   - **What it saved:** 6.7 G instructions on `cae2f472…`, inside the noise
     above. The 1 Hz RSS timelines show the cost directly: the pre-change
     binary and changes 1 and 2 spend their last 7 to 8 s with RSS falling
     before exit. With teardown skipped, the process exited from its
     plateau.
   - **What it costs now:** before the change, dropping the graph took
     11.13 s (counter run). After change 2 the freeing phase is still 7 to
     8 s at 1 Hz resolution. The final release `033d2b0c…`'s timeline
     (`v7a-c4-module-const/rss-timeline.txt`) falls the same way. Its last
     eight nonzero samples, 1 s apart, are 6,587,648, 6,822,520,
     7,144,256, 5,984,692, 5,292,744, 5,097,672, 4,323,004 and
     4,068,508 KiB: RSS falls through the last five seconds before exit. An earlier draft quoted a decline to
     3.3 GB; that came from review-round release `ef660382…`
     (`v7a-c3-module-const`, ending at 3,368,460 KiB).

## Tests

No behavior changes, so no behavior test was written first.

- **Value set, written first** (`value_set.rs`).
  - The tests cover the empty set, insert with duplicates, membership,
    length, ascending iteration in ascending, descending and interleaved
    insertion orders, and borrowed and owned iteration.
  - They cover each representation boundary just under, at and over it (2,
    3 and 4 values; 255, 256 and 257), where a duplicate insert changes
    neither the length nor the representation.
  - They also cover equality across insertion orders, ids at `u32::MAX`,
    and a failure past 32 bits.
  - Sets never shrink, so there is no shrinking direction to test.
  - Against the skeleton, the tests failed on their assertions: seven of
    eight were red, and the empty-set test passed on the empty skeleton.
- **Scaling, with a counted measure.**
  - A test-only per-thread count of insert steps counts each value an
    insert writes or shifts, each value copied into a new representation
    (`tree_of` counts every value a tree is built from), and one step per
    B-tree insert.
  - One test inserts 1,024, 2,048 and 4,096 descending values into one set
    (33,920; 34,944; 36,992 steps).
  - Another makes one graph slot receive 2,048, 4,096 and 8,192 origins in
    descending order through `solve` (36,992; 41,088; 49,280 steps).
  - `a_large_set_keeps_its_tree` asserts that a set past 256 values keeps
    the same B-tree across 1,024 more inserts, at one step each.
  - Two mutations were checked. With the sorted vector unbounded, both
    scaling tests failed. With the tree rebuilt on every insert, both
    scaling tests and the tree test failed.
- **No read of an empty table**
  (`no_arrival_reads_a_table_that_holds_nothing_for_its_slot`).
  - Each `SlotTable` counts, in tests only, the reads (`get`, `count`) of a
    slot it holds nothing for.
  - The test walks `fixtures/value-flow` at any depth, skipping only the
    corpus snapshot `command-center-c-v0`. It also solves two programs: a
    construction of a class with nothing to initialize, reached through a
    call, and numeric, template and key conversions. It asserts that no
    table has a miss.
  - The test counts what it solves and prints it: `projects solved: 58 (56
    fixture projects and 2 programs)`. The 56 include the two
    `indexed-replay` projects, whose configurations sit one level down.
    Round 4's version looked only at immediate children and solved 54.
  - Without the guard at the entry of `initialize`, the fixture projects
    report initialization misses (132 in `accessors`, for example; measured
    with round 4's 54-project walk).
- **One test per consulted table** (`arrivals_do_*_work`, 23 tests, one per
  `registry::Table`).
  - The test-only `Marks::skipped` makes an arrival skip one table's work,
    as an unmarked registration would. Each test solves the same program
    twice, with and without the table's work, and asserts that an
    observable differs.
  - **19 tables are observed through a binding's answer**, witness paths
    included: Heritage, HeritagePrototypes, Calls, Receivers, Conversions,
    Initializations, Keys, Properties, Prototypes, Iterations, CopySources,
    ResolutionOperands, KeyReaders, DeletionReceivers, DeletionKeys,
    ProtocolValues, Probes, PrototypeValues and SuperBases. The KeyReaders
    and PrototypeValues programs are token-sample projects
    `12a2adcf20093432` and `1ba11130c7339199`.
  - **4 tables are observed through the solved graph** (nodes, edges and
    value sets in order) of the two solves: DefaultReceivers, DefaultValues,
    BuiltinHooks and KeyHooks. **Owner ruling 2 (2026-11-24)** decided this:
    a test that shows the solved graph differs when the table's arrival work
    is skipped meets the tests' purpose, to fail when a registration path
    does not mark its slot. The comparison is between two live solves, so
    an unrelated graph change does not break it.

  On the first candidate, breaking the marking for three tables (Probes,
  KeyHooks, DeletionKeys) failed their tests and one dependent test
  (CopySources).

## Comparisons

All on the final release `033d2b0c…`:
- **Strict, 3,144 requests on both binaries**
  (`.cc/scripts-v4p1/compare-pre.mjs`, `.cc/temp/v7a/compare-pre-c4.json`):
  3,144 byte-identical, none `Internal` on either side.
  - Two of the requests run in
    `fixtures/value-flow/auto-accessors-replacement-define`, which V4p-1
    deleted.
  - It was restored into the working tree only for the runs (`git restore
    --source=d7e7067^ --worktree`) and removed afterwards.
- **Token differential, 9,962 requests**
  (`.cc/scripts-v4p1/token-differential.mjs run`, current fixtures plus the
  same restored directory, which two sample entries use).
  - The candidate's records `token-c4-{v4d,v4e1}.jsonl` are byte-identical
    to the pre-change binary's `token-pre-{v4d,v4e1}.jsonl`, run on the
    same inputs in this increment (`2a053087…`, 9,218 records; `71a76d92…`,
    744 records).
  - No record is `Internal`.
- **Counted work.** The value-flow library tests ran with
  `--include-ignored` at `HEAD` and on the final source, `c4.diff`
  (`46c69def…`), whose hash was checked again after the run
  (`.cc/temp/v7a/counts-{head-2,c4}.txt`).
  - The comparison takes every output line that holds a number, other
    than the test harness's own lines, as a multiset, because the tests'
    output interleaves.
  - At `HEAD` there are 346 such lines: 182 `sizes […]` lines, 96 per-size
    `at N:` lines, and 68 other counts (for example the getter test's 128
    key visits, 128 child accesses and 128 accessor calls). All 346 are
    identical on the candidate, including those of the ignored
    `chained_private_stores_finish_in_linear_work` (passes 2, 2, 2;
    examined 256, 512, 1,024).
  - The candidate prints 3 more: the two new scaling tests' counts and the
    32-bit failure message of a new value-set test.
- **The solved graph on `module-const`.** A report-only counter patch on the
  first candidate (`counters2.py`, release `counters2-release-tsparse`)
  printed the same slots, values, edges, size distribution, twenty largest
  slots, cycle counts and chain counts as the pre-change counter run, line
  for line.

## Receipts

The final source's `git diff -- src` plus the two new files is
`.cc/temp/v7a/c4.diff` (`46c69def…`), and the release binary built from it
is `033d2b0c…`. Every check below ran after the last source edit.

| Check | Result |
| --- | --- |
| format | `vrun-3083b91a` |
| lint | `vrun-a263a7aa` |
| library root | `vrun-21549f79` |
| `tests/value_flow_*.rs` roots, 39 files | `vrun-393fde39` |
| `tests/value_flow_cli.rs` alone | `vrun-178920e5` |
| the runtime oracle (`tools/value-flow-oracle.test.mjs`) | `vrun-67047c15`, 30 of 30 executed |
| strict comparison | 3,144 of 3,144 byte-identical |
| token differential | 9,962 of 9,962 byte-identical |
| counted work | 346 of 346 numeric output lines identical |
| release build and `module-const` | above |

## Review round 4 (owner ruling 3, 2026-11-24)

Round 4 found two inaccuracies in what the evidence and one test claimed,
none in an answer.
- The fixture walk of the table-miss test and of the four-table search
  covered 54 families and missed the two `indexed-replay` projects.
- Two measurements labelled as the final bytes came from review-round
  release `ef660382…`.

Owner ruling 3 granted two attempts to close them. The test now walks the
fixtures at any depth and counts what it solves. The four-table search was
run once on the two skipped projects. The two measurements now carry the
release they were measured on, and the final release's own RSS samples are
given.

The ruling also decided:
- No solver code changes in this round. The reviewer's advice to inline
  the mark check of `initialize` is listed in the plan's V7 entry for the
  next solver-core increment.
- Checks this round: format, lint and the library root, once, after the
  last edit. No release build, corpus run, strict comparison or token
  differential: the solver code is round 4's candidate (release
  `033d2b0c…`), whose results above stand, and the run owner runs those
  checks on the accepted bytes.
- Review is bounded under the charter's "Capability F Part V: review bound".

The candidate differs from round 4's only in the test
`no_arrival_reads_a_table_that_holds_nothing_for_its_slot` and in these
documents.
- Its source is `.cc/temp/v7a/c5.diff` (`8d9c040f…`).
- Rebuilt from round 4's `c4.diff`, round 4's files equal the candidate's
  except `solve.rs`, which differs only in that test and its doc comment.
- Checks after the last edit: format `vrun-bcf2bd6d`, lint
  `vrun-d7d8151c`, library root `vrun-475cf484`. Run on its own with
  `--nocapture` on the same source, the test printed `projects solved: 58
  (56 fixture projects and 2 programs)`.

No CLI operation, flag, output, exit code, service behavior or editing
contract changed, so no distribution surface changes.

## What the counts suggest for later increments

Two figures from the counter runs matter most:
- **68% of all values (50.3 M) sit in the 34,215 slots that hold more than
  1,024.** The largest are in `src/lib/shared/deep-equal.ts`: sixteen slots
  with 22,945 values and four with 22,174 (`size >1024: slots=34215
  values=50304671 share=0.6823`; `largest slot=2417134 len=22945
  kind=variable at=src/lib/shared/deep-equal.ts:14:31-14:32`).
- **Unfiltered cycles join up to 21.8 M values beyond one copy per group,
  and the largest group has 1.24 M slots** (`cycles comps=450796
  max_comp=1237623 slots=2841337 values=22740688
  values_beyond_one_copy_per_comp=21820356`).

The ten largest cycle groups, from `.cc/temp/v7a/counters2-output.txt`, give
each group's size and one member. "Values" is how many values that one
member holds:

| Slots | Values | One member |
| --- | --- | --- |
| 1,237,623 | 1 | variable, `src/lib/workflow-graph/definition-schemas.ts:513:14` |
| 3,883 | 2 | return, `scripts/workflow-audit/core.test.ts:1314:46` |
| 1,689 | 2 | expression, `src/cli/commands/spec/write.test.ts:40:13` |
| 1,644 | 1 | return, `src/lib/workflows/merge/machine.test.ts:68:1` |
| 1,497 | 1 | unknown, `src/lib/agent-backends/cursor/acceptance/parity-matrix.test.ts:100:5` |
| 1,197 | 2 | elements, `src/lib/agent-backends/claude/capture-test-support.ts:134:16` |
| 1,181 | 3 | elements, `src/cli/commands/conversation.test.ts:52:10` |
| 1,134 | 58 | variable, `src/cli/commands/ticket.test.ts:24:23` |
| 1,107 | 1 | variable, `scripts/module-boundaries.test.ts:40:11` |
| 1,031 | 2 | elements, `src/lib/agent-backends/claude/query-session.test.ts:264:18` |

The largest group's listed member holds one value. The record does not show
how the 21.8 M values divide among the groups; the next counter should
print each group's total values. Single-source chains add 7.8 M values that
equal their source's set. Nothing in this run acts on either figure.

A shape outside this change, from the third review: a variable assigned
*n* times (`let big: any = o0; big = o1; …`, *n* distinct object literals
and no other use).
- On review-round release `ef660382…` (the reviewer's measurement, round-3
  advice `d37b129f2b72d920`) it took 2.8 G, 9.0 G and 33.5 G instructions
  at *n* = 1,500, 3,000 and 6,000, with 103, 311 and 1,075 MiB peaks.
- The pre-change binary grows the same way (3.4 G, 11.2 G, 42.7 G), while
  the *n* declarations alone are linear.
- No scaling test names it. A counted test, and a look at what each
  assignment's slot holds, would suit a later V7 increment.

**Four tables whose arrival work no answer was found to need** (for V4p-2,
which removes the conversion and key hooks under assumption 6; not acted on
here). For DefaultReceivers, DefaultValues, BuiltinHooks and KeyHooks, no
answer, witness paths included, was found to depend on the table's arrival
work. The search skipped each table in turn and compared bindings' answers
in both directions. It covered:
- 54 fixture families under `fixtures/value-flow`: every immediate child
  with a `tsconfig.json`, all but `command-center-c-v0`. The sweep skipped
  `indexed-replay`, whose two projects keep their configurations one level
  down. After round 4 those two (`with-proto-store` and
  `without-proto-store`) were run once the same way, for all six tables the
  sweep covered: no answer differed
  (`.cc/temp/v7a/discover-indexed-replay.txt`). So the search covered all
  56 fixture projects;
- the token-sample projects (`.cc/temp/v4d/token-programs`, plus the V4e-1
  sample's directories): 2,346 directories attempted, of which 2,330 were
  solved. The other 16 failed at project load and never reached a solve:
  10 duplicate declarations, 3 syntax errors, 1 syntax nesting limit,
  1 unsupported `with` statement and 1 missing configuration file;
- about 40 programs written for it (`.cc/temp/v7a/programs*`).

Its comparison key is a binding's name, file, start line and direction, not
its column. Where several bindings share all four (for example the two
`key` parameters on line 3 of `183aa4f97fede7a1/app.ts`), only the last
stored answer was compared. The record shows that the search found no
dependent answer; it does not show that every binding was compared.

What each table showed:
- **The two default tables.** The finishing pass decides every default the
  arrivals did not, so their work changes only when the default edge is
  made. The search orders a node's neighbours by site, so that timing can
  reach a witness path only through a tie between neighbours with the same
  site, and none was found.
- **BuiltinHooks.** A built-in hook's call is external with the key as its
  receiver, so the key escapes and ends as any key anyway.
- **KeyHooks.** Every key tried also received an any-string from a hook
  lookup that reached a built-in, which covers the hook's returns.

This is a search result, not a proof.
