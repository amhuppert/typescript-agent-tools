# Value-flow memory: where a request's memory is (V7c)

Increment V7c of `docs/flow-plan.md`'s V7 section, recorded 2026-11-26.
This run's deliverable is the memory census of a `module-const` request, by
phase and by structure, with a recommendation (Part 2).

Freeing a request's data after its answer (Part 1) was withdrawn from the
run by owner ruling 1. It is kept below as a record for a later attempt.

No source change ships.

## Owner ruling 1 (2026-11-26)

`ruling:6e361147-a5e2-4d81-a1ca-cae3b778db99`, recorded here as the ruling
requires:

> The halt is a defect in my brief: it required the freeing change and its
> tests (criteria 1 and 2) and also required dropping the change if one
> wall-time pair did not fall (criterion 3). On this machine, which was
> swapping during the pair (121 s and 134 s for a request that takes 58 s
> when it is quiet), that pair could not decide a difference of five
> seconds.

Part 1 is withdrawn, and criteria 1, 2 and 3 no longer apply. Part 2 is the
deliverable.

## Part 1: free after the answer (withdrawn; record for a later attempt)

Binaries:
- pre-change: `.cc/temp/perf-investigation/v7b-accepted-release-tsparse`
  (`80ff1f99…`, commit `a5ab87a`);
- candidate: `.cc/temp/v7c/c1-release-tsparse` (`04193694…`), with source
  `.cc/temp/v7c/c1.diff`.

`.cc/temp/v7c/final.diff` adds only rustfmt line breaks in test-only code.

### What the candidate did

`Release` in `src/project/mod.rs` gained a third place, `AfterAnswer`:
- A request's facts and its solver state each sat in an `AfterAnswer<T>`
  guard, whose drop handed them to a `tsparse-release` thread.
- A process-wide count of unfreed states, and `Release::settled`, which
  project loading and the semantic worker called before building anything.

Tests (in `c1.diff`) used a test-only observer, the last field of `Facts`,
that recorded the free and could hold it:
- two were shown red with the change undone: the answer handed back while
  the facts were held, and a session's second request collecting only after
  the first's facts were freed;
- the third, a forced `Internal`, passed before the change too.

### Measurements (candidate `c1`; machine under memory pressure)

All runs used `profile-run.sh` (600000 ms, 14000 MiB, sampling 0) through
`.cc/temp/v7c/run-mc.sh`, each alone. All answers equal
`.cc/temp/v7b/corpus-answers/accepted-module-const.json`.

Machine load:
- 16 GB of RAM, with 7.6 to 8.2 GB of 9.2 GB swap in use;
- load average 4 to 5;
- maximum RSS 6.0 GB against an 8.7 GB peak footprint;
- the pre-change binary takes 58.12 s on a quiet machine
  (`post-v7b-module-const`).

| `module-const` | Wall (s) | User (s) | Sys (s) | Instructions | Peak footprint |
| --- | --- | --- | --- | --- | --- |
| before, prescribed (`v7c-before-module-const`) | 121.22 | 101.69 | 29.18 | 353.84 G | 8,702,124,032 |
| after, prescribed (`v7c-c1-module-const`), started 51 min later | 134.17 | 119.91 | 30.32 | 333.35 G | 8,715,735,040 |
| after, second pair (`v7c-c1-module-const-2`) | 124.76 | 116.88 | 25.01 | 324.22 G | 8,710,098,944 |
| before, second pair, run directly after (`v7c-before-module-const-2`) | 143.82 | 126.15 | 32.29 | 348.21 G | 8,718,712,832 |

These runs measured no slowdown from freeing after the answer:
- **The prescribed pair** rose by 12.95 s, but its two runs started 51
  minutes apart on a swapping machine.
- **The back-to-back second pair** (outside the one-pair budget) fell by
  19.1 s.
- **The 1 Hz RSS timelines:** before the change, each ends with 7 to 8 s of
  falling RSS, the free. After it, each ends at its peak.

Service (`.cc/temp/v7c/service-settled.sh`, candidate `c1`):
- answers in 124.4 and 127.2 s, against 143.7 s before;
- settled footprint 2,145 MB from 15 s after the answer, against 2,153 MB
  before.

### Faults review found in the candidate

1. **The wait and the unfreed footprint fall inside the next request's
   limits.** The service starts the watchdog (`process_limits::run`,
   `src/service/mod.rs:1375`) before `session.execute`. So:
   - a warm session's input validation (`session.rs:139`), and outline,
     show, lexical references and edits, which never wait, allocate on top
     of the unfreed footprint;
   - a waiting semantic request or reload spends the wait (10 to 15 s here)
     of its own `TSPARSE_QUERY_TIMEOUT_MS`.
2. **The solver stayed live through the search.** Before the change, `solve`
   dropped it first.
3. **Partial state bypassed the owner.** The guards were installed only after
   `Facts::collect` and `solve` succeeded. A failure or unwind inside them
   freed inline before the failure was returned. The forced-`Internal` test
   fails inside `Facts::populate`, so it never reached a guard.
4. **The free could finish before the answer was handed over.** The guards
   fired as `value_flow::search` returned, before the worker's final control
   check and a warm session's input validation. The tests held only the
   observer, so they would pass if the graph or the solver were freed
   inline.

### Conditions a later attempt must meet

- **The wait falls outside the next request's limits.** Nothing waits, or
  allocates over unfreed data, inside a later request's watchdog or deadline.
  - For the service, the wait could come after it writes a response and
    before it accepts the next connection.
  - The library's `ProjectSession`, and `Project` called back to back, need
    the same guarantee from the operations callers already use, not from a
    call each caller must remember.
- **One guarded value holds facts and solver state.** It is installed before
  collection starts, so partial state on failure or unwind goes the same
  way.
- **That value is released where the answer is handed over**, and tests
  observe the whole of it.
- **The solver is freed before the search,** or the search's peak is
  measured with it held.
- **The wall-time gate is decided on a quiet machine,** or on a pair run back
  to back.

### Agent surfaces

Two surfaces quote per-request timing that the candidate would have changed
right after a large value-flow answer:
- `plugins/tsparse/skills/tsparse/SKILL.md:445`: a warm query takes
  120–160 ms;
- `SHARED_AGENTS_BLOCK.md:3`: about 150 ms per query.

Nothing ships, so both stay as accurate as before, and no surface changes.

### Answer checks of the candidate (candidate `c1`)

- **Strict set:** all 3,144 requests byte-identical against the pre-change
  binary (`.cc/temp/v7c/compare-pre-c1.json`), with 0 `Internal`.
- **Token sample:** all 9,962 requests byte-identical against the pre-change
  binary, and equal to the V7b records (`.cc/temp/v7c/token-run.log`), with
  0 `Internal`.
- **Fixture:** `fixtures/value-flow/auto-accessors-replacement-define` was
  restored from `d7e7067^` for both comparisons and removed afterwards.
- **Counted work** (`.cc/temp/v7c/counts-c1.txt`) is unchanged against
  `.cc/temp/v7b/round4/counts-r6.txt`.
- **The candidate tree passed** format, lint, and `test` on `src/lib.rs`, on
  every `tests/value_flow_*.rs` root (`value_flow_cli.rs` alone) and on the
  three service roots.

### Outside this change

`--references-stop` on the corpus service reported `transport.timeout:
Project service did not release process ownership` (exit 2) with both
binaries, although the service did exit. The stop path was not traced.

## Part 2: where the memory is

### Method

**The build.** One throwaway counter build (`.cc/temp/v7c/census.diff`,
binary `census-release-tsparse`), removed afterwards. It was built on
candidate `c1`'s source, whose change affected only when the data is freed.

**What it counts:**
- a counting global allocator tracks live requested bytes;
- each phase prints the process's `phys_footprint` (the watchdog's measure)
  and the live bytes;
- at a census point, every table of the graph, the facts, the solver, the
  watches and the request's `Source` is taken out with `mem::take`;
- the fall in live bytes is that table's size by capacity, including blocks
  owned through pointers.

**Shared parts:**
- the `node_text` table is taken first, so the nodes' last references hold
  the kind and file `Arc<str>`s;
- node metadata and unknown boxes are cleared in place before the nodes are
  dropped.

**Noise:** the census's own row names count against each row, −11 to −32
bytes on empty tables.

**Two corpus runs:**
- Run A (`TSPARSE_V7C_CENSUS=solved`, `v7c-census-solved`) takes the census
  after the search and then frees inline. The search added 206,091 live
  bytes to the solved state. It gave the recorded answer.
- Run B (`=facts`, `v7c-census-facts`) takes it at the end of fact
  collection and exits.

### By phase (measured)

| Phase | Footprint (A) | Live heap (A) | Footprint (B) |
| --- | --- | --- | --- |
| project loaded, value flow begins | 2,059,939,840 | 1,808,548,899 | 2,041,638,912 |
| fact collection done | 4,249,186,304 | 5,155,806,985 | 4,240,859,136 |
| solving done | 8,832,614,400 | 9,198,501,143 | |
| search done | 8,833,679,360 | 9,198,707,234 | |
| request's data freed (inline, by the census) | 1,745,051,648 | 1,439,013,405 | 1,696,808,960 |

- **Live heap at the load line exceeds the freed base,** by 369.5 MB in run A
  and by 313.4 MB in run B (load-line live heap 1,752,183,587, freed
  1,438,805,158). That is what the census measured.
  - Reading the code (`Release::Background` in `src/project/mod.rs`, which a
    session's load uses) suggests this is load-only state still being freed
    when value flow begins. That attribution is inferred, not measured.
  - So the base at the load line moves with how far that free had got.
- **Over the loaded project,** the request's footprint grows by 2,189 MB (run
  A) and 2,199 MB (run B) when fact collection ends. Both are above the 2 GiB
  (2,147 MB) limit.
- **When solving ends** it grows by 6,773 MB (run A).
- **Re-parsed syntax:** the request's `Source` holds 560 bytes at both census
  points.

### By structure (measured)

| Census | Census sum | Live heap fall | Footprint growth over the freed base | Unattributed (sum minus growth) |
| --- | --- | --- | --- | --- |
| end of fact collection (B) | 3,717,010,038 (82 non-empty tables) | 3,716,995,098 | 2,544,050,176 | 1,172,959,862 |
| end of solving (A: tables after the search, footprint after solving) | 7,759,702,040 (187 non-empty tables) | 7,759,681,369 | 7,087,562,752 | 672,139,288 |

The census sum matches the fall in live heap, to within its own row names.

The difference between the table sum and the footprint growth is
unattributed:
- The counters measured requested bytes and the system measured footprint,
  and neither identifies which pages were touched or kept.
- The difference may contain:
  - capacity never written;
  - pages the allocator keeps after a free;
  - allocator overhead;
  - memory outside the counted tables.
- It was not apportioned among them.
- The freed bases also differ: footprints 1,745 and 1,697 MB in runs A and
  B, while their live heaps differ by 0.21 MB.

Fifteen largest at the end of solving (72.5% of the sum), MB of requested
capacity:

| Table | End of solving | End of facts |
| --- | --- | --- |
| `graph.nodes` (array: 8,388,608 capacity × 88 B) | 738.2 | 738.2 |
| `graph.nodes` metadata boxes (`NodeMetadata`: four `Option<String>`, a `Location`, an owner) | 549.1 | 215.9 |
| `graph.edges` (32 B each; 16.8 M capacity) | 536.9 | 67.1 |
| `graph.messages` (`HashMap<Location, [Option<String>; 4]>`) | 489.6 | 72.4 |
| `graph.outgoing` (`Vec<Vec<usize>>`) | 449.7 | 247.7 |
| `graph.incoming` (`Vec<Vec<usize>>`) | 430.6 | 254.4 |
| `graph.nodes` unknown boxes (each a public `Unknown`: reason, file and message `String`s, a path) | 344.3 | 63.3 |
| `graph.properties` | 309.6 | 160.7 |
| `graph.steps.ids` (`FastMap<StepParts, StepId>`) | 306.2 | 153.1 |
| `graph.steps.parts` | 268.4 | 67.1 |
| `graph.values` (value sets) | 259.7 | 201.3 |
| `graph.storage` | 244.0 | 122.9 |
| `graph.public_names` (`FastMap<Id, BTreeSet<Key>>`) | 240.6 | 196.2 |
| `watches.owner_parts` | 239.1 | (no solver) |
| `graph.parallel` (the duplicate-edge index) | 218.1 | 54.5 |

At the end of facts the fifteen largest also include `facts.expressions`
(138.4), `graph.calls` (121.6), `graph.public_changes` (100.9),
`graph.definite` (97.7), `graph.definition_parts` (88.9) and `facts.members`
(84.1). Those fifteen sum to 2,922.0 MB (78.6%).

By group, MB of requested capacity (the sum of every table in it):

| Group | End of facts | End of solving |
| --- | --- | --- |
| nodes: array, metadata, unknowns, text | 1,018 | 1,632 |
| edges, `outgoing`, `incoming`, `parallel` | 624 | 1,635 |
| storage, names and definitions (`storage`, `public_names`, `public_changes`, `definitions`, `definite`, `definition_parts`, `data_definitions`, `owned`, `literal_keys`, `walk_names`) | 862 | 1,163 |
| location-keyed maps (`messages`, `boundary_sites`) | 99 | 671 |
| steps | 226 | 580 |
| properties, calls, functions, references (graph) | 355 | 580 |
| watches | | 401 |
| solver tables | | 284 |
| value sets | 201 | 260 |
| facts maps | 236 | 236 |
| other graph tables (queues and small sets) | 97 | 317 |
| request syntax (`Source`) | 0 | 0 |

Every row is in `v7c-census-*/stderr.txt` (`v7c: row`).

### What it suggests

Every figure in this section is an **estimate from counted bytes**: requested
capacity. None of these changes was implemented or measured. Physical
savings are not known, and no time estimate is made.

The steps are in order of estimated bytes saved. Each keeps answers
byte-identical only if output text is rebuilt exactly and iteration orders
are kept.

1. **Compact nodes, rare data in side tables: estimated 1.1 GB.**
   - The array is 88 B per node: a file `Arc<str>` (16 B), two line and
     column pairs (32 B), a kind `Arc<str>` (16 B) and two boxes.
   - tsz's node is a 16-byte header (`kind` u16, `flags` u16, `pos` and `end`
     u32, `data_index` u32), with rare data in per-kind pools and no heap
     allocation per node (`crates/tsz-parser/src/parser/node.rs:35`). Its ids
     are `u32` newtypes from one macro (`crates/tsz-common/src/id/mod.rs:46`).
   - A node here also needs a file id. At about 24 B, converted to line and
     column for output, that is an estimated 540 MB.
   - Metadata strings and unknown text become interned ids in a side table
     that the node indexes: estimated 350 MB and 250 MB.
   - Cost: moderate and local to `graph.rs`, whose node fields are private
     behind `site`, `location` and `node_unknown`.
2. **Adjacency and edges: estimated 0.75 GB.**
   - `outgoing` and `incoming` spend a 24-B `Vec` header per node in each
     direction (403 MB at 8.39 M capacity) before any id, and their ids are
     8-B `usize`.
   - One flat `u32` store per direction in insertion order, or edge-linked
     lists with tail links: estimated 550 MB.
   - Edges of 20 B instead of 32 B: estimated 200 MB.
   - Cost: high. The solver reads adjacency by index in many places, and the
     order must stay as it is. tsz has no corresponding structure.
3. **Location-keyed maps: estimated 0.55 GB.**
   - `messages` and `boundary_sites` key on a `Location` with an owned file
     `String`, and `messages` holds four `Option<String>` per location.
   - Key by file id and byte span, with message ids.
   - Cost: low to moderate.
4. **Steps: estimated 0.4 GB.**
   - `StepParts` holds an `Option<usize>` and two line and column pairs
     (about 64 B), and `steps.ids` stores a second copy as its key.
   - About 24-B parts and an index-only hash table.
   - Cost: low to moderate.
5. **Storage, names and definitions (1,163 MB): not analyzed.**
   - Sorted, deduplicated slices, as in
     `crates/tsz-solver/src/intern/core/constructors.rs:140`, are a possible
     model.
   - This is the property machinery, outside this increment's scope.
6. **Watches and solver tables (685 MB): not analyzed.**

### Conclusion

**Steps 1 to 4 are estimated at about 2.8 GB of the 7.76 GB requested.**

**At the end of fact collection:**
- The request is already 2,189 MB over the loaded project in footprint
  (measured).
- By counted bytes, steps 1 to 4 would remove an estimated 1.3 GB of the
  3.7 GB requested there.
- Requested bytes do not say how much footprint that removes. Fact
  collection alone might then fit under the limit.

**At the end of solving the conclusion holds either way:**
- About 5 GB of requested heap would remain (estimate).
- The 3.24 GB of tables that steps 1 to 4 do not touch would have to shrink
  by about seven eighths to reach 2 GiB, and they are not analyzed.

**So layout and table changes alone do not look able to reach 2 GiB.**
Reaching it means building fewer facts, only for code the selected flow can
reach (demand-driven collection; see C-V0i's file-level feasibility study).

Collapsing unfiltered cycles could complement that in solving. Value sets
hold only 260 MB, and nothing here estimates the edges a collapse would
remove, so it is not shown to be a route to 2 GiB.

## Receipts

**This run ships nothing outside the two documents:**
- `git diff --stat HEAD -- src tests fixtures plugins SHARED_AGENTS_BLOCK.md
  COMMANDS.md` prints nothing (`HEAD` is `26216d9`).
- `git diff --stat a5ab87a -- src tests fixtures` prints nothing: the source
  the measured baseline was built from is unchanged.
- **Owner ruling 1, point 5, names a different command:** `git diff --stat
  a5ab87a -- src tests fixtures plugins SHARED_AGENTS_BLOCK.md COMMANDS.md`.
  It prints two files, `plugins/codex/tsparse/plugin.json` and
  `plugins/codex/tsparse/skills/tsparse/SKILL.md`.
  - The run owner's commit `26216d9`, after V7b, regenerated them; this run
    did not change them.
  - The owner then corrected the ruling to the two commands above.
- The shipped tree's checks: `cctl validate run format` passed (owner ruling
  1, point 7).

**Behavior receipts, all measured on candidate `c1` (`04193694…`)** before
Part 1 was withdrawn. The release build, token differential, strict
comparison and `module-const` runs used `c1-release-tsparse`, built before
rustfmt rewrapped one test-only `if`.
- Runs: `.cc/temp/perf-investigation/v7c-{before,c1}-module-const{,-2}/`
  (`run.log`, `stderr.txt`, `rss-timeline.txt`, `reduced.json`).
- Service: `.cc/temp/v7c/svc-{before,c1,c1-long}/footprint.txt`.
- Tests: red runs `.cc/temp/v7c/v7c-red{1,2}.txt`, green run
  `v7c-green.txt`.
- Comparisons: `.cc/temp/v7c/compare-pre-c1.json`, `token-run.log`,
  `counts-c1.txt`.

**Census receipts, measured on the counter build over candidate `c1`'s
source:**
- `.cc/temp/perf-investigation/v7c-census-{facts,solved}/stderr.txt`;
- the generator, `.cc/temp/v7c/gen-census.py`.
