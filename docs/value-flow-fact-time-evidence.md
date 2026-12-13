# Value-flow fact collection: time measured, files parsed ahead (V7g)

Increment V7g of `docs/flow-plan.md`'s V7 section, recorded 2026-11-27: the
first time step toward the 30 s limit. Fact collection parses each file
again on worker threads, ahead of the thread that collects facts, which
takes the trees, or their failures, in today's order. No answer changes.

Pre-change binary: `.cc/temp/perf-investigation/v7f-accepted-release-tsparse`
(`05ca1381…`, commit `b051b26`; `HEAD` adds documents only). Records are in
`.cc/temp/v7g/`; run directories are under `.cc/temp/perf-investigation/`.

**Candidate 4** (`cand4.diff`, `34ffa30d…`, with `cand4-tests.diff` for
`tests/process_limits.rs`, `bf15d8c0…`) answers the third review. Its
answers, timing and receipts are below. Earlier records are kept only where
a section says so:
- candidate 3 (`cand3.diff`, `8bd032f4…`), which answered the second review;
- candidate 2 (`c2.diff`, `f350a4d5…`), which answered the first review,
  and its final test-only revision `c3.diff`;
- candidate 1 (`c1.diff`, `2c24621e…`; its record is `evidence-c1.md`).

| Build | Source | Binary |
| --- | --- | --- |
| pre-change timer | `HEAD` + `timer-pre.diff` and `v7g_timer.rs` (`timer-pre-vs-base.diff`) | `timer-pre-release-tsparse` (`f7cce392…`) |
| pre-change marker | `HEAD` + `marker-hooks.py` (`marker-pre-vs-base.diff`) | `marker-pre-release-tsparse` (`41a63b5a…`) |
| candidate 2 | `c2.diff` | `c2-release-tsparse` (`22300a9d…`) |
| candidate 2 marker | `c2.diff` + `marker-hooks.py` | `marker-c2-release-tsparse` (`976edca0…`) |
| candidate 2 timer | `c2.diff` + `timer-hooks-candidate.py` | `timer-c2-release-tsparse` (`4b67fb89…`) |
| candidate 2, one worker (diagnostic) | the timer build with `WORKERS = 1` (`one-worker-hooks.py`) | `onework-c2-release-tsparse` (`b7ba3915…`) |
| candidate 3 | `cand3.diff` | `cand3-release-tsparse` (`d983646f…`) |
| candidate 3 marker | `cand3.diff` + `marker-hooks.py` | `marker-cand3-release-tsparse` (`0a3676d1…`) |
| candidate 3 timer | `cand3.diff` + `timer-hooks-candidate.py` | `timer-cand3-release-tsparse` (`ea6fc831…`) |
| candidate 4 | `cand4.diff` | `cand4-release-tsparse` (`65adf86e…`) |
| candidate 4 marker | `cand4.diff` + `marker-hooks.py` | `marker-cand4-release-tsparse` (`4878ec85…`) |
| candidate 4 timer | `cand4.diff` + `timer-hooks-candidate.py` | `timer-cand4-release-tsparse` (`95cc9da6…`) |

The timer and marker builds are throwaway (not shipped):
- **The timer builds** (`src/v7g_timer.rs`) keep named sums of `Instant`
  intervals on the collecting thread, that thread's CPU time
  (`CLOCK_THREAD_CPUTIME_ID`), process CPU (`getrusage`), and one row per
  file. Every timer runs at most a few times per file. Candidate 1's timer
  build also timed each of about 1.7 M syntax lookups; candidate 2's does
  not.
- **A marker build** adds only two clock reads around fact collection and
  one stderr line after it (`v7g: facts wall`).

## Measurement before the change

Three runs of the pre-change timer build, `module-const`, each alone through
`profile-run.sh` (600000 ms, 14000 MiB): pre-1 unsampled; pre-2 and pre-s-1
sampled at 10 ms for the split (`timer-pre-runs.log`, `timer-pre-s-runs.log`).
All three gave the recorded answer. The load average was 1.9 to 3.2, with 5.5
to 6.6 GB of swap in use.

| Run | Request | Fact collection | Its thread's CPU | Solving | Instructions | Peak footprint |
| --- | --- | --- | --- | --- | --- | --- |
| pre-1 | 49.30 s | 15.857 s | 15.829 s | 22.224 s | 309.68 G | 6,057,590,784 |
| pre-2 (sampled) | 48.93 s | 15.872 s | 15.613 s | 22.235 s | 306.16 G | 5,878,476,800 |
| pre-s-1 (sampled) | 48.59 s | 15.061 s | 14.736 s | 21.989 s | 311.49 G | 6,076,317,696 |

Fact collection runs on one thread: its CPU time is within 0.33 s of its
wall time.

**Timed split** (5,319 files in the loop, JSON modules aside):

| Part | pre-1 | pre-2 | pre-s-1 |
| --- | --- | --- | --- |
| parsing files again (`parse_captured`) | 2.144 s | 2.084 s | 1.957 s |
| the capture's tables (`CapturedSyntax`: parents, attachments) | 1.660 s | 1.668 s | 1.548 s |
| `intrinsic_reads`, besides the parse it triggers | 0.240 s | 0.242 s | 0.231 s |
| `Facts::file` | 7.872 s | 7.899 s | 7.494 s |
| `properties` and `pair_accessors` | 3.063 s | 3.084 s | 2.904 s |
| releasing each file's syntax | 0.282 s | 0.277 s | 0.264 s |
| after the loop | 0.572 s | 0.592 s | 0.642 s |

So parsing again, with the tables a capture builds, is **3.51 to 3.80 s,
23 to 24%** of fact collection.

**Sampled split**, from the instrumented pre-change timer build: its two
runs sampled at 10 ms, pre-2 and pre-s-1 (`split-sample-3.py`,
`split-pre-3.txt`). Frames are demangled with `rustfilt`, and each is classified
by its own path, its generic arguments removed: `Vec<ast::NodeId>::extend`
is library code, not a tree read. Each sample counts once, by the outermost
classified frame below `Facts::populate`:
- **Graph frames** (`graph`, `edges`, `nodes`, `value_set`) are a mutation
  when the method takes `&mut self` in the pre-change source, and a read
  otherwise.
- **Frames of `facts.rs` and the standard library** are classified by the
  first classified frame beneath them. Their own samples are the `Facts`
  row or library code.
- **Releasing a file's tree** (`Source::release_syntax`) is its own row.
- **Inlining:** code inlined into its caller counts as the caller's. Graph
  reads are mostly inlined into `Facts`, so their row is a lower bound and
  the `Facts` row an upper one.
- **Checked:** no sample with a `Graph` frame on its stack falls outside the
  graph rows.

The first classifier (`split-sample-2.py`) matched generic arguments. It
put the 23 and 22 release samples, and 13 and 16 samples with `Graph::node`
on the stack, under tree reads.

| Part | pre-2 (15.06 s sampled) | pre-s-1 (13.51 s sampled) |
| --- | --- | --- |
| parsing again (`Source::syntax`: parser, lexer, tables) | 3.33 s, 22.1% | 3.25 s, 24.1% |
| graph mutation (`&mut self` methods: nodes, edges, storage, definitions, steps, text) | 3.58 s, 23.8% | 3.26 s, 24.1% |
| graph reads (`&self` methods) | 0.12 s, 0.8% | 0.04 s, 0.3% |
| graph modules' other code | 0.02 s, 0.1% | 0.00 s |
| walking, maps and unclassified code in `Facts`' own frames (inlined code included) | 2.02 s, 13.4% | 1.91 s, 14.1% |
| walking syntax: tree reads (`Ast`, `syntax`) and `Source` spelling | 1.50 s, 10.0% | 1.08 s, 8.0% |
| locations (line and UTF-16 column, `Location` strings) | 2.12 s, 14.1% | 1.96 s, 14.5% |
| hashing in `Facts`' own maps | 0.77 s, 5.1% | 0.53 s, 3.9% |
| allocating and freeing outside the rows above | 0.72 s, 4.8% | 0.71 s, 5.3% |
| library code (iterators, vectors, sorting) | 0.48 s, 3.2% | 0.49 s, 3.6% |
| releasing trees (`Source::release_syntax`) | 0.23 s, 1.5% | 0.22 s, 1.6% |
| project queries (binding, sources, references) | 0.17 s, 1.1% | 0.06 s, 0.4% |

- **Walking syntax outside calls into the graph** is at most the tree-read
  row plus the `Facts` row: 3.52 s (23.4%) and 2.99 s (22.1%). The `Facts`
  row also holds map and inlined code, so it is an upper bound. Library code
  called from the walk adds at most 0.5 s.
- **`Graph::define_key`** is counted once, in graph mutation.
- **The first split's 2.61 s row** (candidate 1's record) was walking, maps
  and unclassified code together. It is not a walking time.
- **The sampled parse** is lower than the timed 3.51 to 3.80 s. The timers
  are exact. `Ast::token_span` calls the parser's token code on an existing
  tree, and that is counted as a tree read.
- **Largest single frames** (pre-2): inside `Facts::file`, `location` is
  2.03 s, of which `SourceText::position` is 1.59 s; `Ast::token_span` is
  0.63 s. Inside `properties`, `Graph::define_key` is 1.50 s; it is already
  in the graph-mutation row.

**Spread over files** (`spread.py`, `spread-pre.txt`; the three runs agree):

- mean 2.71 to 2.87 ms, median 1.20 to 1.29 ms per file;
- the slowest 1% (53 files) take 16.0 to 16.5% of the loop;
- the slowest 10% (532 files) take 50.7 to 51.2%;
- the slowest half take 90.3 to 90.5%.

The twenty slowest files take 38 to 137 ms each. Most are large test files
(30,000 to 38,000 nodes, 23 to 33 ms of parsing each), but several are small:
- `workflow-graph/testing/cohort-engine-harness.ts` (2,142 nodes) takes 122
  to 137 ms, with 1.4 ms of parsing;
- `state-store/migrations/0055-graph-workflow-validator-conversations.test.ts`
  (463 nodes) takes 74 to 80 ms.

Their time does not follow their size.

**What the per-file work reads and writes:**

| Data | Access | Shared | Can cross threads |
| --- | --- | --- | --- |
| `Project`: sources' text and line tables, bindings, the occurrence index | read | by every file, immutable | yes: the semantic thread and load's capture workers already share it by reference |
| the file's tree (AST, parent table, attachments) | built once, then read | the file's alone, immutable once built | yes: `Tree` is `Send` (this change sends it) |
| the request's `Control` (depth, stop state) | read and written | the request's | no: `Rc` and `Cell`; a worker gets its own (`Detached`) |
| `Source` (syntax cache, spelling and JSDoc caches) | read and written | the request's | no: it holds the `Control` |
| `Facts` maps (symbols, bindings, expressions, members, pending lists) and `Graph` (nodes, edges, properties, steps, text) | read and written by every file | across files | the types could move, but they are one writer's state |

**The walk does not separate from graph mutation as it stands:**
- `Facts::file` interleaves syntax decisions with about 390 graph calls;
- cross-file maps such as `symbols` and `bindings` allocate a node on
  first use, so node ids depend on the order files are visited;
- the walk's only pure prefix, the erasure pass, is not separately visible
  in the profile.

Parsing again is the separable part. It reads only the file's text and the
request's limits and depth.

## What changed

- **One owner of request-time parsing threads, `src/analysis/ahead.rs`
  (`Ahead`).**
  - It works on a known sequence of items on threads it starts through
    `analysis::spawn_parsing_thread`, the existing owner of parsing threads.
    It adds no thread pool.
  - It alone decides how far ahead its workers work (`LOOKAHEAD` = 8 items
    past the consumer's) and how many there may be (`WORKERS` = 2).
  - The rule that leaves one processor to the consumer is
    `analysis::parsing_workers(maximum)`. Load's captures now use it too,
    with their own maximum.
  - The design is tsz's order-preserving per-file map with an ordered merge
    (memory `tsz-survey-2026-11`), bounded and shaped like load's
    `Captures`.
- **The consumer decides.** `Ahead::take(item)` hands over a result only for
  the next item in the sequence, waiting if a worker is on it. For an item no
  worker started, or whose work panicked, it gives nothing, and the consumer
  does the work itself.
- **Workers end before the request goes on.** `Ahead::run` catches the
  consumer's panic, closes, and joins every worker. A worker thread has then
  ended, thread-local destructors included, which the scope's own join does
  not wait for. Then it returns the value or resumes the panic.
- **A worker stops at once when the pass ends** (candidate 3).
  - It polls at every grammar entry while it parses, and at every node
    while it builds a capture's tables.
  - `CapturedSyntax::attach` used to run three passes over the whole tree
    before its first check: filling the parent table, collecting the walk,
    and sizing the attachment map. It now checks the request before them,
    and every 4,096 nodes of the walk.
  - The stop it meets is the one the loop after them would have met, so the
    request's own builds fail as before.
  - So an earlier file's failure is not held up by a later file's work
    running on: that work is what a deadline or memory threshold could cross
    while the request waits for its workers.
- **No pass over a file runs without a check** (candidate 4). Two more were
  found, in shared owners outside `ahead.rs`, and fixed where their
  decisions live: the parser's UTF-16 table and `Ast::walk`. See "Changes to
  shared owners (candidate 4)" below. What a worker still does without a
  check after the pass ends is under "What a worker may still do after the
  pass ends".
- **A worker's panic is told apart** (candidate 3). `Ahead::take` tells a
  worker's panic (`Taken::Panicked`) apart from an item no worker did
  (`Taken::Yours`). The request builds the file itself either way, and its
  answer is the request's.
  - Candidate 3 also failed a debug assertion when that build succeeded.
    That turned a recovered panic into `Internal` in debug builds, so
    candidate 4 removed it.
  - Tests record the case instead (`recovered_from_worker_panic`), and
    nothing else changes.
- **A worker's panic prints nothing.** The panic hook runs before
  `catch_unwind` returns. `quiet_worker_panics` wraps the process's hook
  once, so that it skips a panic inside a worker's work and reports every
  other panic as before. tsparse sets no other hook. The consumer redoes a
  panicked item, and that panic is reported on its own thread, where a
  request without workers would report it.
- **`Source::syntax` stays the one way a request builds a file's syntax.** A
  build goes through `Tree::build`: `parse_captured` with the analysis
  grammar budget, then the capture's tables (`CapturedSyntax::attach`).
  A worker keeps its whole outcome, `Built`:
  - the tree, or why there is none (`Unbuilt`): a failure of the input, or
    a stop;
  - and the depth it was built at.

  `Built::adopt` decides on the request's thread. The outcome is the
  request's only if it was built at the request's current depth and the
  request has not stopped; then:
  - a tree, or a failure of the input, is used as it is;
  - a depth stop is the request's own (`Control::meet`), and its failure is
    the one its own parse would give at that point;
  - a supersession stop, or anything built at another depth, the request
    builds again itself, and meets the same stop or failure there.

  A failure a worker met is therefore reported as it is, without parsing the
  file again.
- **Limits and stops on workers.** A worker's `Control` comes from
  `Control::detached` and `Detached::control`:
  - it has the request's limits and starts at the request's depth;
  - it stops when the request is superseded, at its next poll, as the
    request's own parse would;
  - it also stops when the pass ends, on success, failure or unwind.

  So if a warm service supersedes the request while the collector waits for
  a worker, the worker stops at its next poll; it does not finish parsing a
  stale file.
- **Deadline and memory limits** belong to the watchdog, which reports them
  and exits the process (`process_limits::run`), whatever threads run.
- **Fact collection** (`Facts::populate`) runs its unchanged per-file loop
  inside `Source::parse_ahead`:
  - the pass gets the files in the loop's order, without JSON modules, whose
    syntax is never captured; one `json` closure decides both lists;
  - a file's first capture in the loop is `intrinsic_reads`';
  - on the corpus root, 5,318 of 5,319 trees came from workers.
- **Unchanged:** the order of files and facts, node ids, the solver, the
  answer, and freeing a request's data.

## Changes to shared owners (candidate 4)

Two owners that every operation uses changed in candidate 4. They are not
part of `ahead.rs`; parsing ahead is the reason for each, but each applies
to every caller.

**The parser's UTF-16 table** (`src/parser/mod.rs`, `utf16_deltas`):
- **What changed:** the loop that records, after each non-ASCII character,
  how many more UTF-8 bytes than UTF-16 units the text has so far moved
  from `Parser::parse_result` into `utf16_deltas`. Under a request's control
  it now checks the request every 64 KiB of text. Without a control, as in
  loading and plain parsing, it does what it did. The table it returns is
  unchanged.
- **Why:** it runs after the last statement is parsed and scanned the whole
  text with no check. A worker stopped while building it could not stop
  until it finished.
- **Its test:** `parser::utf16_tests::the_utf16_table_checks_the_request_as_it_goes`.
  On 1 MiB of non-ASCII text it checks at least once per 64 KiB, by a
  test-only check counter in `Control`. It fails for a stopped request,
  succeeds without a control, and gives the expected last entry. It failed
  before the change, with 0 checks, and fails under the `utf16` mutant.

**`Ast::walk`, the one owner of tree traversal** (`src/ast.rs`):
- **What changed:** the walk kept a stack of node ids. When it yielded a
  node, it pushed all the node's children and reversed them. It now keeps,
  for each open node, an iterator over its remaining children, and yields
  the root, then each next child, opening it in turn. The order is
  unchanged: pre-order, each node before its children, children in field
  order, superseded nodes not visited.
- **Why:** a node with many children, such as the root of a wide, flat
  file, made one step as long as its child list. A capture checks between
  steps (`CapturedSyntax::attach`, every 4,096 nodes), so such a step held
  a stopped worker. A step no longer depends on a node's width. It still
  depends on depth: after the last child of a deep branch, one step pops
  each finished ancestor before it yields the next sibling, so it is
  bounded by the number of open ancestors in the AST. The grammar budget
  does not bound that: a left-associated chain of 10,000 additions
  (`tests/parsing.rs`) parses within the budget into a deeper tree.
- **Its tests:**
  - `ast::walk_tests::a_walk_steps_in_constant_work_however_wide_the_tree`:
    the first step of a walk of 100,000 statements requests under 4 KiB,
    against 2,400,000 bytes before the change, and fails under the `walk`
    mutant. A nested tree's walk equals a recursive pre-order visit.
  - Every operation walks trees, so every test that goes through parsing,
    navigation, references, types or value flow also exercises the walk.
    Which of them ran on candidate 4 is listed under "Receipts". The answer
    comparisons (strict set, token sample, `module-const` and counted
    solver work) are byte-identical.
- **Cost:** in candidate 4's one timer run, `Facts::file`, which walks
  every file, was 0.25 s above the pre-change spread. Fact collection as a
  whole was faster on every marker pair than candidate 3's. One run does not
  separate the walk from the other causes listed under "What the
  measurement suggests".

## Tests

The new library tests run with `cargo test --lib -- analysis::ahead::tests
parse_ahead_tests detached_tests captured_syntax_tests utf16_tests
walk_tests` (18 new tests, with the existing
`attachments_are_sized_for_the_final_tree`). The registered wrapper takes
only `src/lib.rs` or listed module files; the library root runs them all in
the checks below.

**Request level** (`src/project/semantic/source/parse_ahead_tests.rs`). The
project has 24 files, each passing the previous file's value on. Each test
runs one value-flow request through the semantic worker, with test-only
hooks:
- **An observer**, matched to the request by its project's directory. It
  sets the worker count and delays a worker before a given file. With
  workers, it makes the consumer wait for them rather than claim a file
  (`patient`, a schedule real workers may also give). It counts worker
  threads until their thread-local destructors have run, which take 100 ms
  in these tests.
- **A failure hook** makes chosen files unparsable wherever they are built.
- **A build hook** records each file the request builds itself during a pass.

Each test compares the answer's exact bytes, or the error, with the same
request on zero workers, which is today's path.

- `files_parsed_ahead_give_the_same_answer_whatever_the_workers_timing`: the
  first file sleeps 300 ms on its worker. On 1 and 3 workers, the bytes are
  equal, every tree is a worker's, and the worker threads have ended.
- `a_json_module_in_the_pass_leaves_later_files_to_the_workers`: a JSON
  module sorts between two files; every tree is still a worker's.
- `workers_parse_at_most_the_lookahead_past_the_request`: while the request
  waits on a slow first file, workers start at most `LOOKAHEAD` files past
  it, and they reach that bound.
- `a_parse_failure_names_its_own_file_however_the_workers_finish`: files 3
  and 5 are unparsable, and file 3's work starts only after a worker has
  finished file 5. The request fails with file 3's `Syntax` error, equal to
  the zero-worker request's. It does not parse file 3 again, and the worker
  threads have ended.
- `a_superseded_request_stops_its_workers_mid_parse`: file 3 holds
  constants, doubled from 50,000 until a worker takes at least 400 ms to
  build it, whatever the machine's speed. The request is superseded 20 ms
  into that build, while it waits for the file. The stopped build takes
  under a quarter of the unstopped one, the failure equals a superseded
  request's on zero workers, and the threads have ended.
- `an_earlier_failure_stops_a_worker_building_a_large_later_file` (candidate
  3): file 2 is unparsable, and its failure reaches the request once a
  worker has been building file 3, the large file above, for 10%, 40%, 70%
  or 90% of its build.
  - The request fails with file 2's failure, as on zero workers.
  - From the request's end to its worker threads' end, less the test's own
    100 ms thread end, takes under a tenth of the large file's build.
  - Dropping the results it did not take takes under a tenth too.
  - Measured with a 714 ms build (`--nocapture`): 2 to 36 ms to stop, and up
    to 28 ms to drop the large tree when it was already built. That time is
    the freeing of a partly or wholly built tree; a request without workers
    never starts the file.
- `the_depth_limit_holds_for_files_parsed_ahead`: one file nests 40
  parentheses, and a binary search finds the least depth limit under which
  the zero-worker request succeeds. Just under it, at it and over it, the
  request on 3 workers gives the same bytes or the same
  `SemanticDepthLimit` failure, without parsing any file again.
- `a_tree_built_at_another_depth_is_built_again`: the pass's next file is
  captured under an entered depth guard and is built again by the request;
  the following files are the workers'.

**Unit level:**
- in `src/analysis/ahead.rs`: results are taken in order however workers
  finish; only the next item is taken, with its own result; the lookahead
  bound; a panic in work leaves the item to the consumer and the panic hook
  skips it; workers stop when consuming ends, by return or panic. In that
  last test, work in progress sees the done flag, the threads have ended
  when `run` returns, and the test fails after 30 s instead of hanging;
- in `src/resources.rs`: a detached control starts at the request's depth
  under its limit, stops with the request's supersession and with its
  work's end, and `meet` stops the request;
- in `src/project/semantic/source.rs` (candidate 3):
  `a_stopped_request_leaves_the_tables_of_a_large_tree_at_once`. For a
  200,000-statement tree, building the tables for a stopped request takes
  under a fiftieth of building them. It failed before the change, at 98 ms
  of 1.10 s;
- in `src/parser/mod.rs` (candidate 4):
  `the_utf16_table_checks_the_request_as_it_goes`. Building the table for
  1 MiB of non-ASCII text checks the request at least once per 64 KiB, by a
  test-only check counter in `Control`. A stopped request fails, and a
  build without a control succeeds. It failed before the change, with 0
  checks;
- in `src/ast.rs` (candidate 4):
  `a_walk_steps_in_constant_work_however_wide_the_tree`. The first step of
  a walk of 100,000 statements requests under 4 KiB; before the change it
  requested 2,400,000 bytes. A nested tree's walk equals a recursive
  pre-order visit.

**Request level, candidate 4:**
`a_panic_only_a_worker_meets_leaves_the_answer_unchanged`. Building file 4
panics on a parse-ahead worker only (a test hook). The answer equals the
zero-worker request's, the request built file 4 itself, the recovery is
recorded, and the panic hook skipped the worker's panic. Under candidate
3's debug assertion it fails.

**Through the watchdog** (`tests/process_limits.rs`, which runs alone):
`a_deadline_while_files_are_parsed_ahead_fails_the_query_as_any_deadline_does`,
rewritten under owner ruling 3 (2026-11-27, `ruling:7211b302-41c5-4296-9ec9-fdfaed5affa4`)
to assert the outcome, not thread liveness:
- **The project:** 60 files of 1,500 constants, on which fact collection
  takes most of the request and workers parse ahead throughout it.
- **The deadlines:** a run with a name nothing declares times loading and
  selection, and a run without a deadline times the whole request. Three
  deadlines fall at 20%, 40% and 60% of the time between them, inside fact
  collection.
- **The assertions:** each run fails exactly as a deadline fails any query,
  with or without workers:
  - the failure kind `SemanticDeadline` and the reason `semantic_deadline`,
    which the document serializes apart;
  - that deadline's message and its remedy;
  - exit 1 and nothing on stderr.

  The kind check is in the shared `limited` helper, so every limit test in
  the root asserts its kind. That is the
  document `direct_timeout_fails_the_query_and_a_new_process_succeeds` pins
  for a request with no fact collection. The process also exits within
  1.5 s of the deadline.
- **Not asserted:** whether a parse-ahead worker is alive at the instant of
  the deadline exit, because the process's threads all end with it, that
  instant cannot be observed reliably from outside, and it does not change
  what the caller gets.
- **The note it prints:** the test still lists the process's threads every
  millisecond (`proc_pidinfo` on macOS, `/proc` on Linux). It prints the
  last snapshot as a note, which is no condition.
- **Two runs** (`deadline-test-run-3.txt`):
  - loading and selection took 0.81 to 0.82 s, the whole request 2.38 s,
    and workers were seen from 0.74 s to 1.91 s;
  - the six deadlines, at 1,126 to 1,756 ms, each gave the deadline
    document;
  - each process ended 34 to 45 ms after its deadline, and each note showed
    a worker alive in the last snapshot.
- **Shown to pin something:**
  - with the watchdog's deadline disabled (`mutants5/`: `Limits::failure`
    never reports a deadline), the query completes with exit 0, and the
    test fails;
  - with the CLI serializing the kind `SemanticDepthLimit` and keeping the
    reason, message, remedy and exit status (`mutants6/`), the test fails on
    the kind.

  The sources were restored and compared byte for byte.
- **Candidates 3 and 4** counted runs by a worker's liveness near the exit,
  and candidate 4 skipped on one processor. Ruling 3 removes both: the
  outcome is the same with or without workers, so the test runs on any
  machine.

**Shown to fail without the behavior they pin.** Twelve mutants
(`mutants2/mutate.py`, `mutants2/run.sh`, `mutants2/*.log`), each run
against the 13 library tests. The sources were restored afterwards and
compared byte for byte.

Round 2 (`run-2.log`) reran six mutants after three tests changed: the
order test now holds item 0 until the consumer waits for it, the panic test
has a 30 s guard, and the supersession test now sets the flag 20 ms into
the large file's parse. Round 1 (`run-1.log`, `round1/`) gives the other six.
Two round-1 mutants did not compile (`join`, `json`); they were reworded for
round 2.

| Mutant | What it breaks | Round | Failing tests |
| --- | --- | --- | --- |
| `order` | `take` hands over the lowest finished result, not the item's own | 2 | unit order and panic; request answer, failure, supersession, depth |
| `identity` | `take` gives the next result whatever item is asked for | 1 | next item only; request answer, JSON, failure, supersession, depth |
| `lookahead` | `>` for `>=` in the window check | 1 | both lookahead tests |
| `join` | worker threads left to the scope's join | 2 | unit order and stop; request answer, failure, supersession |
| `close` | the pass never closes, so idle workers wait for ever | 1 | unit stop (at its 30 s guard); the request failure, supersession and depth tests never return and were killed at 420 s |
| `quiet` | the panic hook reports worker panics | 2 | panic |
| `panic` | a worker's panic is resumed on the worker | 2 | panic (at its 30 s guard) |
| `depth` | a worker's control has the default limits | 1 | request depth; detached control |
| `superseded` | a worker's control ignores the request's supersession | 2 | request supersession mid-parse; detached control |
| `fits` | a tree built at another depth is used | 1 | a tree built at another depth |
| `retain` | a worker's failure is discarded and the file parsed again | 1 | parse failure |
| `json` | the pass's list keeps the JSON module it never captures | 2 | JSON module |
| `prelude` | the tables' three passes run before the first check, as before candidate 3 | 3 | a stopped request leaves a large tree's tables at once |
| `panicked` | `take` reports a worker's panic as an item no worker did | 3 | panic |
| `workers0` | `WORKERS` = 0: no worker starts | 3 | candidate 3's watchdog deadline test, which then asserted a worker; under ruling 3 the test asserts the outcome, which is the same without workers |
| `no-deadline` | the watchdog never reports a deadline | 5 | the watchdog deadline test (exit 0, no deadline document) |
| `wrong-kind` | the CLI serializes the kind `SemanticDepthLimit`, the reason kept | 6 | the watchdog deadline test (on the kind) |

| `done` | a worker's control ignores the pass's end | 4 | an earlier failure stops a worker on a large later file; detached control |
| `assertion` | candidate 3's debug assertion on a recovered worker panic | 4 | a panic only a worker meets |
| `walk` | the walk that lists a node's children when it yields it | 4 | a walk steps in constant work |
| `utf16` | the UTF-16 table without its checks | 4 | the UTF-16 table checks the request |
| `prelude` (again) | as in round 3 | 4 | a stopped request leaves a large tree's tables at once (only) |

**Rounds 3 and 4:**
- **Round 3** (`mutants3/`) ran candidate 3's three mutants against its
  library tests, and `workers0` also against the watchdog test.
- **Round 4** (`mutants4/run.sh`, `mutants4/run.log`) ran five mutants
  against candidate 4's 19 library tests: the 15 above, the two new unit
  tests, the worker-panic test and `attachments_are_sized_for_the_final_tree`.

**Coverage, stated exactly:**
- Each of candidate 4's 18 new library tests fails under at least one
  mutant, and so does the watchdog test.
- `an_earlier_failure_stops_a_worker_building_a_large_later_file` fails
  under `done` only. It is the test that pins the pass's end reaching a
  worker's control. It passes under `prelude`, whose restored passes fall
  under its bound of a tenth of the build; the `attach` unit test pins that
  case.
- Rounds 1 and 2 predate the tests added after them.

**Existing tests keep their expected values.** One test changed only in how
it reaches the code it measures: `attachments_are_sized_for_the_final_tree`
now calls `CapturedSyntax::attach`, the renamed `CapturedSyntax::new`.

## Answers

Candidate 4's release binary (`cand4-release-tsparse`, `cand4-answers.log`):
- **Strict set:** 3,144 of 3,144 requests byte-identical to the pre-change
  binary, 0 differing, 0 `Internal` before and after
  (`compare-pre-cand4.json`). It is repeated in the check sequence
  (`compare-pre-cand4-final.json`).
- **Token sample:** each part's records are identical to the pre-change
  binary's, and the hashes are V7f's:
  - v4d-1: 4,610 records, `86d1acf0…`;
  - v4d-2: 4,608 records, `75f11658…`;
  - v4e1: 744 records, `71a76d92…`.

  0 escaped `Internal` on each side of each part; the same pattern matches
  14,232, 11,993 and 1,596 `kind` fields. The candidate also equals V7b's
  records.
- **Earlier candidates:** candidate 2's and candidate 3's release binaries
  gave the same results (`c2-answers.log`, `cand3-answers.log`).
- **Fixture:** `fixtures/value-flow/auto-accessors-replacement-define` was
  restored from `d7e7067^` for each comparison and removed afterwards.
- **`module-const`:** every run in this record gives
  `.cc/temp/v7b/corpus-answers/accepted-module-const.json` (`partial`, 36
  results, 228 unknowns). The shipped binaries' runs, candidate 4's three
  plain runs and its marker and timer runs print the same bytes,
  `618e1f17…`, so two runs of one request give the same bytes.
- **Counted solver work on candidate 4** (`cargo test --lib value_flow --
  --nocapture --include-ignored --test-threads 1`, `counts-cand4.txt`,
  headers split off as V7f did, `counts-cand4-split.txt`). Compared with
  `.cc/temp/v7b/count-lines.py` against V7f's `counts-c3-split.txt`
  (`count-compare-cand4.txt`):
  - all 379 of V7f's lines other than its time footer are present and equal,
    every scaling series included;
  - the only other lines are the time footer and the script's exit line.

## Timing: three alternating pairs

**Owner ruling 1 (2026-11-27, `answer:1f71011c-b718-4bc4-9dde-6ef2dc95ab2b`):
marker builds measure the phase; plain builds measure the request.**
- **Fact collection's wall time** is judged on three alternating pairs of
  marker builds: the pre-change source and the candidate source, each with
  the same two timestamps and nothing else, one where fact collection
  starts and one where it ends, printed once. No timer wraps individual
  lookups or files in these builds.
- **The request's figures** (wall, user and sys time, instructions, peak
  footprint, machine load) come from the plain pairs of the shipped
  binaries, run in the same alternation.
- **"Fact collection's wall time falls on all three pairs"** is judged on
  the marker pairs.
- **The product gains no timing field or diagnostic**, and nothing is
  sampled.

So the phase times below come from marker builds, and the request times
from the shipped binaries.
- **Why:** a plain binary shows no fact-collection boundary to any tool
  allowed here. `lldb` cannot attach (Developer mode is off) and dtrace
  needs root. Nothing external marks the phase in the pre-change binary,
  and the candidate's parse-ahead threads mark only the pass's start and its
  last file started.
- **The marker builds:** `marker-hooks.py` adds, in `Facts::collect`, one
  `Instant` read before `populate` and one after it. One stderr line,
  `v7g: facts wall`, prints their difference.
- **The runs:** each pair ran four binaries in turn, each alone through
  `run-mc.sh` (`profile-run.sh`, 600000 ms, 14000 MiB, sampling 0):
  - the shipped pre-change binary (`v7f-accepted-release-tsparse`);
  - candidate 4's release binary;
  - and their marker builds.

  Pair 2 ran in reverse order (`rpairs-*.log`, `v7g-r*-machine.txt`). The
  source changed in candidate 4, so these pairs were rerun on it, plain
  and marker alike. Candidate 3's pairs (`qpairs-*.log`) are kept below.
- **The machine** is an i9-9880H: 8 cores, 16 hardware threads.

**Fact collection, marker builds** (the order within each pair as run):

| Pair | Pre-change | Candidate 4 | Fall | Load average, pre / cand |
| --- | --- | --- | --- | --- |
| r1 | 14.906 s | 12.516 s | 2.390 s, 16.0% | 4.54 to 4.70 / 4.70 to 4.22 |
| r2 (candidate first) | 14.862 s | 12.373 s | 2.489 s, 16.7% | 4.26 to 4.08 / 4.22 to 4.26 |
| r3 | 14.756 s | 12.365 s | 2.391 s, 16.2% | 4.55 to 4.21 / 4.21 to 4.33 |

Fact collection's wall time falls on all three pairs, from 14.76 to 14.91 s
down to 12.37 to 12.52 s.

**The request, shipped binaries:**

| Run | Request | User | Sys | Instructions | Peak footprint | Load average |
| --- | --- | --- | --- | --- | --- | --- |
| r1 pre | 47.58 s | 49.92 s | 8.77 s | 310,724,103,446 | 6,096,797,696 | 7.16 to 5.40 |
| r1 cand | 43.81 s | 52.21 s | 7.99 s | 311,489,325,676 | 5,888,233,472 | 5.40 to 4.54 |
| r2 cand | 43.02 s | 51.39 s | 7.81 s | 311,171,055,226 | 5,930,459,136 | 4.08 to 4.31 |
| r2 pre | 45.33 s | 49.39 s | 7.39 s | 306,393,665,824 | 5,880,291,328 | 4.31 to 4.97 |
| r3 pre | 45.29 s | 49.17 s | 7.47 s | 306,639,564,361 | 5,878,554,624 | 4.81 to 4.97 |
| r3 cand | 42.93 s | 51.28 s | 7.97 s | 312,039,847,184 | 5,869,273,088 | 4.97 to 4.55 |

Swap in use was 5.88 to 6.58 GB throughout. The load average was 4.1 to 7.2;
pair 1's pre-change run started at 7.2.

- **The request** is 3.77 s, 2.31 s and 2.36 s faster (pair 1's at the
  higher load). It is still 43 to 44 s against the 30 s limit.
- **Total CPU rises:** user plus sys by 1.51, 2.42 and 2.61 s (of 57 to
  60 s), and user alone by 2.29, 2.00 and 2.11 s. The workers parse what
  the collecting thread did.
- **Instructions** rise by 0.25%, 1.56% and 1.76%.
- **The marker runs' own request figures:**
  - **request:** 46.02 / 43.35 s, 45.20 / 43.04 s and 45.41 / 43.01 s (pre
    / cand);
  - **instructions:** 307.13 / 311.32 G, 306.30 / 311.11 G and 306.17 /
    310.99 G.

  They agree with the same binary's shipped run to within 1.6 s and 1.2%
  of instructions in each pair.

**Candidate 3's pairs** (`qpairs-*.log`, the same alternation, before the
walk and UTF-16 changes):
- **fact collection** (marker): 14.80–15.04 s fell to 12.66–12.88 s;
- **the request** (shipped): 1.62 to 4.09 s faster;
- **peak footprint** (shipped): −108, −74 and +21 MB.

**The candidate's timer run** (`v7g-r3-tcand`, after pair 3):

| Measure | Value |
| --- | --- |
| request | 43.16 s |
| fact collection | 12.693 s |
| its thread's CPU | 12.620 s |
| process CPU during fact collection | 17.545 s |
| solving | 19.849 s |
| user and sys | 51.75 s and 8.02 s |
| instructions | 311,911,885,078 |
| peak footprint | 5,894,967,296 |
| load average | 4.33 to 4.30 |

Its loop rows, against the six pre-change timer runs:
- **`Facts::file`:** 8.153 s, against 7.18 to 7.90 s. It is above the
  spread, in one run at a load average of 4.3, against candidate 3's 7.848 s
  at 4.7. Candidate 4's walk steps differently (one iterator per open
  node), and `Facts::file` walks every file. Yet fact collection as a whole
  is faster on every marker pair. One run does not separate the two.
- **`properties` and `pair_accessors`:** 3.064 s, against 2.79 to 3.08 s.
- **Releasing trees:** 0.342 s, against 0.26 to 0.28 s, above the spread.
- **The first capture of each file** (`intrinsic_reads`, which now includes
  taking the tree): 0.589 s, against 0.23 to 0.24 s besides parsing.

Candidate 3's timer run (`v7g-q3-tcand`) gave `Facts::file` 7.848 s,
`properties` 3.041 s and release 0.342 s.

Each candidate has one timer run against the spread of six. Candidate 2's
gave `Facts::file` 7.685 s, `properties` 3.041 s and release 0.344 s. Candidate 1's timer build timed every syntax lookup and showed the
collecting thread's own work 1.06 to 1.44 s slower; most of that was its own
timers.

**One worker** (candidate 2, `v7g-t2-onework`, a single diagnostic run):
fact collection took 11.905 s, against 12.074 s for two workers in the run
before it. One worker kept up, as two did. One run does not separate the
causes of the slowdown above.

**Earlier candidates:**
- **Candidate 2's three marker pairs** (`mpairs-*.log`): fact collection
  14.40–14.51 s against 12.20–12.32 s. The request was 2.04 to 2.49 s
  faster, and peak footprint −255, −66 and −21 MB.
- **Candidate 1's plain pairs** (`pairs-*.log`): the request was 2.83 to
  4.91 s faster. Its timer pairs showed fact collection 14.47–14.89 s
  against 12.62–12.64 s.

## Memory

Peak footprint, candidate 4 against the pre-change run of its pair:
- **shipped binaries:** −208.6 MB, +50.2 MB and −9.3 MB;
- **marker builds:** −1.1 MB, −7.0 MB and +24.4 MB.

The largest rise is 50.2 MB, under 150 MB. Candidate 3's shipped pairs showed
−108, −74 and +21 MB.

- **Against the ceiling:** 4,832 MB of growth over the freed base, with a
  margin of 415 MB at V7f. A rise of at most 50.2 MB in peak footprint would
  leave at least 364 MB of it.
- **What the lookahead holds:** at most eight files' trees beyond the one
  being collected, and only while facts are collected. The peak comes later,
  during solving, after the workers have ended.
- **Not measured:** this record has no census run, so growth over the freed
  base was not measured here.

## What the measurement suggests for the rest of fact collection

Fact collection is now 12.4 to 12.5 s of a 43 to 44 s request (candidate
4's marker runs), and solving is 19.8 to 20.5 s (timer runs). On the
evidence above:

1. **Each candidate's timer run, one against the six pre-change ones:**
   - releasing trees is 0.06 to 0.08 s slower, outside the pre-change
     spread, and taking each file's tree costs 0.2 to 0.35 s;
   - `Facts::file` was inside the spread for candidates 2 and 3, and 0.25 s
     above it for candidate 4, whose walk changed;
   - `properties` is inside the spread.

   None of four possible causes is measured:
   - candidate 4's walk, one iterator per open node, which `Facts::file`
     runs over every file. A pair of timer runs of candidates 3 and 4 would
     test it;
   - trees reach the collecting core cold, up to eight files after they
     were built;
   - their memory is allocated in a worker's allocator zone and freed on
     the collecting thread, which fits the release row;
   - shared-core effects: with 8 cores and 16 hardware threads, a worker
     may share the collecting thread's core, its cache and its turbo
     frequency.

   A lookahead of one or two files, dropping each tree on a worker, and
   pinning or one-worker runs repeated in pairs would separate them. Later
   time steps should plan for 8 cores, not 16.
2. **Locations:** 1.96 to 2.12 s (14%). Inside `Facts::file`,
   `SourceText::position` is 1.59 s and `Ast::token_span` 0.63 s. These
   are pure functions of a file's text and tree:
   - **a per-node table** built on the worker with the tree, read by
     `Facts::file`'s `loc` and `place` closures, would move most of about
     2 s off the collecting thread without changing node ids. It is not
     small: the table costs memory for the files in flight, and every
     location maker in `facts.rs` would have to use it;
   - **storing a file id and span** and converting only for output (memory
     `tsz-survey-2026-11`) is a layout change, out of scope here.
3. **Graph mutation:** 3.26 to 3.58 s (24%), `define_key`'s 1.50 s included.
   It is one writer's state, and its node ids depend on the order files are
   visited, so it cannot run per file without changing ids.
4. **Walking syntax:** at most 2.99 to 3.52 s (22 to 23%), of which 1.9 to
   2.0 s is the `Facts` row, which also holds maps and unclassified code. It interleaves with the graph calls, so it does
   not separate with a local change either.
5. **Small slow files:** some take 50 to 137 ms, with 460 to 2,142 nodes and
   under 1.5 ms of parsing. Their time follows something other than their
   size, so they are worth one profile each. The twenty slowest are listed
   in `spread-pre.txt`.

Parsing ahead (step 1 of the task) is implemented. Nothing else is: items 2
to 4 do not separate with a local change.

## What a worker may still do after the pass ends

When the request meets an earlier file's failure, it closes the pass and
waits for its workers. A request without workers never starts the later
files, so anything a worker still does then could let a watchdog deadline
or memory threshold replace the earlier failure.

**Where a worker checks the request:**
- at every grammar entry while it parses;
- every 64 KiB of text in the UTF-16 table (candidate 4);
- before each pass of a capture's tables, and every 4,096 nodes of their
  walk (candidate 3);
- at every node of the tables' main loop.

A walk step does not depend on a node's width; it is bounded by the number
of open ancestors in the AST (candidate 4).

**What it may still do without a check:**
1. lexing the one token it is on, bounded by that token's length;
2. one search of the file's text for `await` at the start of a parse
   (memchr);
3. allocating the tables, sized to the tree;
4. freeing what it built.

**Measured** (`an_earlier_failure_stops_a_worker_building_a_large_later_file`,
a 714 ms build of the later file):
- workers ended 2 to 36 ms after the failure, mostly freeing a partly
  built tree;
- dropping results the request did not take cost up to 28 ms.

A request without workers also frees its facts and syntax before it
returns a failure; that time was not measured on the corpus.

**Owner ruling 2 (2026-11-27, `answer:a23395a1-63dc-4b4c-8f04-493009fe45ff`):
accept a bounded step plus freeing.**
- **The bound:** after the request meets a failure in an earlier file, a
  worker on a later file stops at its next check, and the request returns
  once its workers have stopped. What a worker may still do is items 1 to 4
  above:
  - finish the token it is lexing;
  - the single `await` search at the start of a parse;
  - allocate one capture's tables;
  - free what it built.

  Criterion 3's "workers have stopped when a request returns" is met by
  that. The measured times are those above: workers ended 2 to 36 ms after
  the failure in the test with a 714 ms build of the later file.
- **Not done:** the request's control is not threaded into the lexer, and a
  request does not return before its workers have stopped.
- **The review is bounded from here** (charter, "Capability F Part V:
  review bound"). These are advice, not findings:
  - a further stretch of later-file work between checks, of the kind this
    ruling accepts;
  - a failure whose kind could differ only because a deadline falls inside
    that bounded step. A deadline is wall-clock, and the same race exists
    without workers.

## Receipts

**The deadline test under owner ruling 3, final** (`cand6-tests.diff`,
`0a47ca4c…`, which adds the failure-kind check to `cand5-tests.diff`): only
`tests/process_limits.rs` changed after candidate 4. The product source is
unchanged: `git diff -- src`, with the untracked source files, equals
`cand4.diff`. The checks the ruling asks for (`checks-out-cand6/`) all
passed:
- **format:** `vrun-ab93324b…`;
- **lint:** `vrun-9ac7e354…`;
- **`tests/process_limits.rs`:** `vrun-2ce58065…`, all 11 tests.

The first revision (`cand5-tests.diff`, `880ff205…`) passed the same three
checks (`checks-out-cand5/`: `vrun-702759d3…`, `vrun-60425177…`,
`vrun-e568ccc9…`).

Nothing else was rerun for this change. Candidate 4's receipts below stand
for the product source.

**Candidate 4 (`cand4.diff`, `34ffa30d…`, and `cand4-tests.diff`),** by
`cand4-checks.sh` after the last source edit (`cand4-checks.log`,
`checks-out-cand4/`). The log's first line is the hash of the source diff,
equal to `cand4.diff`. Every step exited 0:
- **format:** `vrun-5374e567…`;
- **lint:** `vrun-ac07f225…` (2 s: Clippy found nothing to rebuild after a
  direct `cargo clippy --all-targets -- -D warnings` on the same source,
  which was clean);
- **`test` on `src/lib.rs`:** `vrun-0c8676a3…`, the 18 new tests included;
- **`test` on the 40 `tests/value_flow_*.rs` roots other than the CLI's:**
  `vrun-4a837a02…`, 496 s;
- **`tests/value_flow_cli.rs` alone:** `vrun-289b25ac…`;
- **`tests/process_limits.rs`, the touched test file, which runs alone:**
  `vrun-bac92713…`;
- **the roots most exposed to the walk and parser changes** (`parsing`,
  `parser_regressions`, `parser_allocations`, `navigation`, `references`,
  `project_path_allocations`): `vrun-428ecfe0…`;
- **runtime oracle:** `vrun-31177eb6…`, 30 of 30 run and passed, 0 skipped;
- **strict comparison:** 3,144 of 3,144 identical, 0 `Internal`
  (`compare-pre-cand4-final.json`).

Afterwards the restored fixture was removed, and the scope check printed
only `tests/process_limits.rs`.

**Test roots after the last source edit:**
- **Run on candidate 4 (all passed), 49 roots:**
  - `src/lib.rs`, the library's own tests;
  - the 40 `tests/value_flow_*.rs` roots other than the CLI's, and
    `tests/value_flow_cli.rs`;
  - `tests/process_limits.rs`;
  - the six roots most exposed to the walk and parser changes:
    `tests/parsing.rs`, `tests/parser_regressions.rs`,
    `tests/parser_allocations.rs`, `tests/navigation.rs`,
    `tests/references.rs`, `tests/project_path_allocations.rs`.
- **Run on candidate 4, other suites:** the runtime oracle
  (`tools/value-flow-oracle.test.mjs`) and the strict comparison.
- **Not run on candidate 4:** the other 306 of the 354 integration roots in
  `tests/`, among them every `tests/type_*.rs`, `tests/reference_*.rs` but
  `references.rs`, `tests/navigation_cli.rs`, `tests/project_navigation.rs`,
  the editing, CLI, service and doctor roots, and the `semantic` and
  navigation checks (`cctl validate run semantic`).
- **The run owner's checks:** by owner ruling 2, the run owner runs the
  complete Rust suite and the navigation checks on the accepted bytes. If
  they fail, the walk change comes out in a follow-up.

**Candidate 4's binaries:**
- **release:** `benchmark-build`, `vrun-43094702…`, copied to
  `cand4-release-tsparse` (`cand4-release-build.log`);
- **marker and timer:** `make-scratch-release.sh` (`marker-cand4-build.log`,
  `timer-cand4-build.log`).

**Scripts:**
- **answers:** `cand4-answers.sh` (`cand4-answers.log`);
- **runs:** `pairs.sh` (`rpairs-*.log`), and `timer-runs.sh` for the
  sampled pre-change runs;
- **split:** `split-sample-3.py` (`split-pre-3.txt`);
- **mutants:** `mutants3/`, `mutants4/`.

**Earlier candidates' checks** all passed:
- candidate 3: `cand3-checks.log`;
- candidate 2: `c3-checks.log`, on its final test-only revision `c3.diff`;
- candidate 1: `c1-checks.log`, with its receipts in `evidence-c1.md`. In
  that record the ids for format and lint were swapped: format is
  `vrun-9bc8d3e1…` and lint `vrun-923ee672…`.

The new library tests also ran filtered in the TDD loop, with `cargo test`
directly, since the registered wrapper does not take their module files.

## The rulings

Owner ruling 1 (plain runs) is recorded under "Timing", owner ruling 2 (a
worker's work after an earlier failure) under "What a worker may still do
after the pass ends", and owner ruling 3 (the deadline test asserts the
outcome) under "Tests", "Through the watchdog".

## The ruling on plain runs

Both reviews asked for fact collection's wall time from each plain run,
which no allowed tool shows in an uninstrumented binary. The run owner
decided it in owner ruling 1, recorded under "Timing": marker builds measure
the phase, and plain builds the request (`ask-ac5.json` is the question).

## Scope

- **No output, flag, exit code or service behavior changes,** so no
  distribution surface changes: `git diff --stat HEAD -- plugins
  SHARED_AGENTS_BLOCK.md COMMANDS.md docs/cli-reference.md fixtures` prints
  nothing. `tests` gains one test in `tests/process_limits.rs`.
- **Not visible to agents:** a value-flow request runs up to two more
  threads while it collects facts, and uses about 2 s more CPU.
- **The process's panic hook** is wrapped once, the first time a request
  parses ahead. Panics outside a parse-ahead worker's work are reported as
  before.
- **Unchanged:** the solver, the order in which facts are collected, node
  ids, freeing a request's data after its answer, and every layout.
