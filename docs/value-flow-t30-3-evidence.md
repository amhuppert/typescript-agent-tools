# Value flow T30-3: cheaper edge adds and value-set inserts, order kept

Increment T30-3 of `docs/flow-plan.md`, the third of the order-preserving
increments toward value flow's 30 s gate that the user chose on
2026-12-03 (judged on a warm request through the service). T30-0 found two
costs beyond its list of levers
([T30-0, section 2](value-flow-t30-study.md#2-profile-of-module-const)):
`Edges::add`, 5.41 s in path on `module-const`, and `Graph::include` /
`ValueSet::insert`, 3.82 s. This increment breaks both down on the head,
proposed three order-preserving changes to the owner, and implements the
two the owner chose. The solver's events are unchanged: the same values
arrive at the same slots in the same order, and T30-1's solution digest is
equal to the head's on all six roots (section 4).

Head: `835d069` (T30-2's commit). Built and measured on 2026-12-12
under `.cc/temp/t30-3/`, on T30-0's Linux machine (i9-9980HK, Linux 6.8,
glibc 2.39, THP `always [madvise] never`). This document is written by
`.cc/temp/t30-3/compose.py` from the receipts there.

## 1. Where the time went (head)

**Profile** (`runs/lbr-module-const/`): `head-lines-tsparse`, head's source
with the shipped release profile plus line tables and no strip, sha256
`afb054a2c673bcaf3ca4b2e42408e045f251b487627b5b354096736e5c3320a7`; `perf record --call-graph lbr -F 499`, as
T30-0, with `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`, `--limit all`. The run
took 44.34 s wall (50.53 s user), at a 1-minute load of
1.51 before it, and its answer is the
recorded one (sha256 `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea`).

**How it is read** (`breakdown.py`, `runs/lbr-module-const/breakdown.txt`):
- The leaf is the sampled instruction, fixed up exactly as T30-0's
  `.cc/temp/t30/lbr-levers5.py` does ({'first entry': 26595, 'ambiguous cut': 132, 'deeper call site': 307, 'unattributed': 1066}); an
  unattributed sample counts in its phase and in no row.
- Phases as T30-0: facts from the first `Facts` sample to the last
  `malloc_trim` sample, solve from there to the last `Solver` sample. In
  this run they took 7.6 s and 29.1 s.
- A sample belongs to `Edges::add` (or to include/insert) when any frame
  is that function. It is put in one part by the sampled instruction's
  inline chain (`addr2line -f -i`) when the leaf is in this crate, and
  otherwise by the leaf (a kernel address, an allocator, `memmove`) and
  the innermost frame of this crate. Line ranges come from the source
  (`head-src/`), by anchor.
- Seconds are samples ÷ 499 (perf's target rate per CPU second), not
  scaled to a census median as T30-0 did, so they are this run's.

**`Edges::add`**: 2,630 of the solve period's 14,462
samples (18.19%, 5.27 s); 0.23 s more in facts.

| Part (solve) | Samples | Share | Seconds |
| --- | ---: | ---: | ---: |
| pair-index growth (Pairs::grow) | 901 | 34.3% | 1.81 s |
| pair-index probe and insert | 612 | 23.3% | 1.23 s |
| kernel, on entry to add (page faults) | 606 | 23.0% | 1.21 s |
| parallel-chain walk (filter compare included) | 335 | 12.7% | 0.67 s |
| entry and other lines | 87 | 3.3% | 0.17 s |
| adjacency link | 62 | 2.4% | 0.12 s |
| push and Vec growth | 26 | 1.0% | 0.05 s |
| other | 1 | 0.0% | 0.00 s |

**`Graph::include` / `ValueSet::insert`**: 2,336 samples
(16.15%, 4.68 s); 0.04 s more in facts. T30-0 measured
5.41 s and 3.82 s on its own head, scaled to its census medians.

| Part (solve) | Samples | Share | Seconds |
| --- | ---: | ---: | ---: |
| binary search (inline or sorted; insert and contains) | 853 | 36.5% | 1.71 s |
| B-tree search and insert | 568 | 24.3% | 1.14 s |
| first read of the slot's set (len, match) and other lines | 288 | 12.3% | 0.58 s |
| node probes (role, reason, marker) | 275 | 11.8% | 0.55 s |
| shift, vector insert and allocation | 134 | 5.7% | 0.27 s |
| its own lines | 120 | 5.1% | 0.24 s |
| admits, fill, marker_of | 69 | 3.0% | 0.14 s |
| other | 29 | 1.2% | 0.06 s |

The question to the owner (section 2) quoted a finer split of the same
samples; the groups above are what `breakdown.py` prints.

**Census** (`runs/census-module-const/stderr.txt`, `t30c:` lines):
`census-tsparse` (sha256 `c4b5ac1feb9c87b318bb56140e49f0e5d54bb4e956f96b4ebab2a907488efc44`) is head plus counters
(`census-patch.py`, `census-vs-head.diff`), with line tables. Its counting
slows solving to 128.174 s, so only its counts are used. Its
answer is the recorded one (sha256 `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea`). At the end of solving the
graph has 7,843,584 nodes and 18,553,812 edges, as head's digest
reports.

- **Edge adds, solving:** 21,361,649 calls (1,952,609 in facts):
  - 16,060,657 new pairs, 4,760,446 duplicates and 540,546 parallel edges added;
  - the pair index's probes: 16,060,657 misses averaging 3.32 slots,
    5,300,992 hits averaging 2.69; 350,016
    tag matches of another pair;
  - three growths while solving: to 8,388,608 slots re-placing 3,145,728 pairs in 0.172 s, to 16,777,216 slots re-placing 6,291,456 pairs in 0.427 s, to 33,554,432 slots re-placing 12,582,912 pairs in 1.078 s
    (1.68 s in the census build). Each re-placed pair read its
    first edge where it lay;
  - the edge vector's own growth took 0.008 s in all, since a
    reallocation of that size moves pages, so reserving edge capacity
    could save little;
  - the parallel-chain walk took about 54 M steps for
    duplicates (whose match is the chain's first edge in 4,165,934 of
    4,760,446, yet the walk goes on to the chain's end) and about
    29 M to append parallel edges.
- **Inserts, solving:** 141,110,273 include calls (77,525,942 from
  arrivals, 62,429,993 from `link`'s transfer of a new edge,
  1,154,338 other):
  - 137,510,283 inserts, of which 112,540,253 (81.8%)
    found the value already held (the question's 136 M and 82.5% left
    out the 1,154,338 inserts outside arrivals and `link`);
  - of the duplicates, 64,214,056 met a set of 33–256 values and 25,136,318
    a B-tree: a slot whose values and markers together passed
    `SORTED` = 256 entries had become a tree;
  - 29,098,322 arrivals met a set of at least 256 entries (markers
    counted). 3,660,175 of them reached the full check (3,599,990
    turned away) and 67,774 the marker scan. The other
    25,438,147 were either markers, which `admits` stores without
    `contains`, or values its `contains` found held, after which `insert`
    searched the same set again. The census did not count the two apart,
    so 25.4 M is an upper bound on the repeated searches,
    the ones P2 removes;
  - at the end, 28,471 slots hold more than 256 entries, markers
    included. Of them, 7,589 are full (the digest's count: a
    value was turned away and the slot took its `too_many_values` marker);
    the rest passed 256 entries with their markers (at most 256 values
    and at most one marker per reason) without turning a value away.
    Final set sizes in entries: 0:1117952 1:5210819 2:750163 3:313072 4:92847 5:42714 6:29139 7:22005 8:16921 9:16293 10:14449 11:8674 12:7528 13:7735 14:6337 15:6195 16:4425 17-32:49854 33-64:43513 65-128:34436 129-256:20042 257-512:28471.

## 2. The owner's answer

The question (`ask-proposals.json`) gave the breakdown above and three
proposals: P1, the pair index in one slot array with growth by creation
order (estimated 1.0–1.5 s); P2, full slots kept as sorted vectors and one
membership search per arrival at the limit (0.5–0.9 s); P3, a circular
parallel chain (0.1–0.2 s, not recommended). The answer
(`answer:beaeb763-da34-4910-8298-93a883c12871`), recorded before any product code changed
(`owner-answer.txt`), word for word:

> P1 and P2, as you recommend; not P3. Keep the conditions you stated: P1 leaves bytes per slot, load factor and growth points unchanged and nothing iterates the index; P2 keeps ascending iteration and the same events, with admits remaining the one owner of the cap. Prove identity by the six digests against the head (835d069), the recorded answers and the token samples, and measure cost as the brief says, including peak RSS for P2's vectors. Record this answer word for word in the evidence.

## 3. The change

Changed files (5): `docs/flow-plan.md`, `src/project/semantic/value_flow/edges.rs`, `src/project/semantic/value_flow/graph.rs`, `src/project/semantic/value_flow/value_set.rs`, `docs/value-flow-t30-3-evidence.md`.

### P1: the pair index (`edges.rs`, `Pairs`)

- **One slot array.** A slot is its tag and its edge id together, 5 bytes
  (`type Slot = [u8; 5]`, the id little-endian), where head kept the tags
  and the ids in two vectors. A probe reads one place of the table, and a
  linear probe's next slots follow in the same cache line. Bytes per slot
  (5), the load limit (three quarters) and the growth points are
  unchanged, so `the_pair_index_takes_5_bytes_a_slot_and_is_at_most_three_quarters_full`
  holds as it was.
- **Growth by creation order.** `Pairs::grow` frees the old table, makes
  the doubled one, and walks the edges in creation order: an edge whose
  pair is not placed yet is its pair's first edge, since a pair's first
  edge precedes its others, and is placed; any other edge is skipped. It
  asserts that it placed as many pairs as the table held. Head walked the
  old table and read each stored pair's first edge where it lay.
- **Order.** The index answers one question, the first edge joining a
  pair, and nothing iterates it; where a slot lies decides no answer.
  `Edges::add`'s duplicate check, chain and lists are unchanged.

### P2: full slots and one search (`value_set.rs`, `graph.rs`)

- **`SORTED` is 512.** While solving, `Graph::admits` keeps a slot to the
  limit's 256 values plus a marker per reason, so a full slot stays one
  sorted vector instead of becoming a B-tree for its markers. The tree
  stays for larger sets, such as those a search builds after solving.
  Iteration is ascending in every representation, as before.
- **`admits` answers `Store`, `Held` or `Refuse`** (`graph::Admission`).
  `Held` is the case where the slot is at the limit and its `contains`
  finds the value. `include` stores only on `Store`; for `Held` it skips
  the `insert`, which would have searched the same set to return false.
  `admits` stays the one owner of the cap and of fullness; every other
  branch returns what it returned before (`true` is `Store`, `false` is
  `Refuse`).

### Tests

Existing tests are unchanged. New ones, each against a plain reference on
random input:
- `random_edges_match_a_reference_across_index_growth` (`edges.rs`):
  60,000 random adds among 300 nodes per seed, four seeds, so pairs repeat
  as duplicates, parallel edges and self-loops while the index grows from
  empty through many doublings. Every add's result, each pair's first edge
  (periodically and at the end, for all 90,000 pairs), the pair count,
  every node's lists in both directions and every edge's fields against a
  model. Each seed's index stores its ids above a base (`Pairs::base`, a
  field and two lines that exist only in test builds): 0, `0xff00`,
  `0x00ff_ff00` and `0xfffe_0000`, so the stored ids run below 16 bits,
  across 16 and 24 bits, and with the top byte set, without making
  millions of edges. The test asserts each seed's highest stored id passed
  the next byte boundary above its base (round 2, after review: with 60,000
  edges and no base, every id fitted in 16 bits).
- `random_inserts_match_a_btreeset` (`value_set.rs`): random inserts,
  mostly duplicates, against a `BTreeSet` after every insert, through the
  inline, sorted (to 512) and tree representations.
- `a_full_slot_stays_a_sorted_vector` (`value_set.rs`): a set of the
  limit's values plus every marker is a sorted vector.
- `random_arrivals_at_one_slot_follow_the_cap` (`graph.rs`): random
  arrivals at one slot through `include` (origins, unknowns arriving as
  their reasons' markers, markers), pools just under, at and over the
  limit, against a model of the cap. The values stored and their order in
  the worklist, the values turned away, the slot's set and its fullness.

**Seeded bugs** (`mutate.py`, `mutations.out`, on the final source; each
file restored and its sha256 checked after the run). Round 2 added the
stored id's upper bytes, and the full-slot test's own failures (review:
the round-1 mutations never ran it); each new test fails on at least one
(`random_edges_match_a_reference_across_index_growth`: `grow-reversed`, `slot-id-big-endian`, `slot-top-byte-zero`, `slot-third-byte-zero`; `random_inserts_match_a_btreeset`: `tree-drops-value`; `a_full_slot_stays_a_sorted_vector`: `sorted-at-256`, `tree-past-258`; `random_arrivals_at_one_slot_follow_the_cap`: `held-inverted`, `held-below-limit`):

| Mutation | Bug | Test | Fails with |
| --- | --- | --- | --- |
| `grow-reversed` | `Pairs::grow` walks the edges newest first, so a pair is placed at its last edge | `random_edges_match_a_reference_across_index_growth` | `edges.rs:792:21`: seed 1 round 4988: a duplicate (left: Some(4965), right: None) |
| `slot-id-big-endian` | a slot's edge id is read in the wrong byte order | `random_edges_match_a_reference_across_index_growth` | `edges.rs:217:33`: index out of bounds: the len is 64 but the index is 67108864 |
| `slot-top-byte-zero` | a slot's edge id loses its top byte (`slot[4]` read as 0) | `random_edges_match_a_reference_across_index_growth` | `edges.rs:183:14`: a stored id below the test base |
| `slot-third-byte-zero` | a slot's edge id loses its third byte (`slot[3]` read as 0) | `random_edges_match_a_reference_across_index_growth` | `edges.rs:183:14`: a stored id below the test base |
| `sorted-at-256` | `SORTED` back at 256, so a slot with 256 values and a marker becomes a tree | `a_full_slot_stays_a_sorted_vector` | `value_set.rs:437:9`: assertion failed: most <= SORTED |
| `tree-past-258` | a sorted vector becomes a tree at 258 entries, inside the band of 256 values plus markers | `a_full_slot_stays_a_sorted_vector` | `value_set.rs:439:9`: `left == right` failed (left: "tree", right: "sorted") |
| `sorted-holds-513` | a sorted vector keeps 513 values instead of becoming a tree past 512 | `representation_boundaries_keep_every_answer` | `value_set.rs:363:17`: 513 values (left: "sorted", right: "tree") |
| `tree-drops-value` | a sorted vector that becomes a B-tree drops the value that made it grow | `random_inserts_match_a_btreeset` | `value_set.rs:278:13`: `left == right` failed (left: 512, right: 513) |
| `held-inverted` | `admits` answers `Held` for a value the slot does not hold | `random_arrivals_at_one_slot_follow_the_cap` | `graph.rs:4140:13`: pool 255: values stored, in order (left: [73, 185, 203, 223, 213, 85, 104, 220, 75, 36, 188, 257, 62, 88, 122, 4, 1…) |
| `held-below-limit` | `admits` answers `Held` where markers keep the slot below the limit | `random_arrivals_at_one_slot_follow_the_cap` | `graph.rs:4140:13`: pool 255: values stored, in order (left: [73, 185, 203, 223, 213, 85, 104, 220, 75, 36, 188, 257, 62, 88, 122, 4, 1…) |

The solver's scaling tests pass unchanged, in the complete suite (section 7).

## 4. Identity

**Binaries** (`build.sh`, `binaries.sha256`; release builds of
2026-12-12, each in its own target directory):

| Binary | sha256 | Source |
| --- | --- | --- |
| `head-tsparse` | `da1512adf4cdafa51c70e6f1b1f8dd7850cd75059747e92c7e34632c24a5700f` | `835d069` (`git archive` into `head-src/`) |
| `head-digest-tsparse` | `be1fd3f2de1a02b431147736fc3a90901e8e637f0a2368101bd429474ddf1665` | the same, `--features solution-digest` |
| `after-tsparse` | `cdfab9745c70d1622ae7df186d0a5e47c7e503a9f23df228fe7ec188ffddc48c` | the final source |
| `after-digest-tsparse` | `9e46a42fbb18c193c3af117c2faff6365bb9f1ab7a0425ef4fd2202e4981cd67` | the same, `--features solution-digest` |
| `head-lines-tsparse` | `afb054a2c673bcaf3ca4b2e42408e045f251b487627b5b354096736e5c3320a7` | head with line tables (section 1) |
| `census-tsparse` | `c4b5ac1feb9c87b318bb56140e49f0e5d54bb4e956f96b4ebab2a907488efc44` | head plus counters (section 1) |
| `after-lines-tsparse` | `816930c03ccf1a2221140cd93dd730e6c2e442a15672bf1ce1ae8aee6d97aa94` | the final source with line tables (section 6) |
| `variant-lines-tsparse` | `fb585cd8cda57fdd2313cbabc9afb97bc2c2f08c1b77b947f8c2b29fe8bca25e` | the variant of section 6, with line tables |
| `after-r2-tsparse` | `142d7e1ca0bd9fa134cc2a91ce09db119b14d0a87505c3566494de00b5693b2c` | the final source after round 2: `after-tsparse`'s code, but the build identity |
| `after-digest-r2-tsparse` | `a326c4e614e41129f9a059e13a01bf20ec4dcf759994f94c18d20e2e488078bb` | the same, `--features solution-digest`: `after-digest-tsparse`'s code, but the build identity |

**Source snapshots** (`snapshot.sh`): each holds the tracked diff and the
sha256 of 788 files under `src/` and `tests/`, plus `Cargo.toml` and
`build.rs`.
- `final-source-r1/` (tracked diff `15e2d32a75a1140395ada153be84c93af27c0706ec854fca5e38e29cd21b7e05`): the source measured in
  sections 4 to 6. The release binaries were built before a lint fix in
  test code (`extend` to `extend_from_slice` in
  `random_arrivals_at_one_slot_follow_the_cap`), which a release build
  does not compile; the snapshot was taken after it.
- `final-source/` (tracked diff `2a1953e8e7d0512e0367eb1f80317559940c014a17474664e4bb95fd2e7e8b89`), **the final source**: round 2,
  after review, changed `src/project/semantic/value_flow/edges.rs` in test code only (the
  test id base and the randomized test's bases). Its release builds,
  `after-r2-tsparse` and `after-digest-r2-tsparse` (`build-r2.out`), have
  the measured binaries' code (`compare-code.py`, `compare-code.out`):
  the disassembly of `.text`, with addresses, RIP-relative displacements
  and branch targets normalized and every immediate kept, is
  2,457,500 lines long in both release builds and 2,479,483 in both
  digest builds, and the only differing lines in each pair
  are 19 labels that differ in LLVM's `.llvm.<hash>` suffix and 2
  instructions that load the build identity, which `build.rs` makes from
  the build's timestamp and process id, so no two builds share it. So
  every identity and cost figure stands for the final source.

`compose.py` checked the worktree against `final-source/` when it wrote
this document. Checks in `source-checks.log`:
- `2026-12-12 08:58:48 after mutations: source and tests match final-source/`
- `2026-12-12 08:58:51 chain start: source and tests match final-source/`
- `2026-12-12 09:24:20 resume: source and tests match final-source/`
- `2026-12-12 09:57:14 chain end: source and tests match final-source/`
- `2026-12-12 09:59:40 after the panic-message probe: source and tests match final-source/`
- `2026-12-12 10:03:08 after-lines build: source and tests match final-source/`
- `2026-12-12 10:05:57 pair profiles: source and tests match final-source/`
- `2026-12-12 10:08:03 pair profiles: source and tests match final-source/`
- `2026-12-12 10:18:16 after the second answer: source and tests match final-source/`
- `2026-12-12 10:22:03 after the final mutations: source and tests match final-source/`
- `2026-12-12 10:22:05 before the final checks: source and tests match final-source/`
- `2026-12-12 10:36:26 after the final checks: source and tests match final-source/`
- `2026-12-12 10:38:29 after composing: source and tests match final-source/`
- `2026-12-12 10:56:11 round 2: after the mutations: source and tests match final-source/`
- `2026-12-12 11:05:06 round 2: before the checks: source and tests match final-source/`
- `2026-12-12 11:22:22 round 2: after the mutations: source and tests match final-source/`

### Solution digest (`digests.sh`, `compare-digests.py`)

Each root ran once on each digest build, `--direct`, with
`TSPARSE_VALUE_FLOW_DIGEST=1`, through the owner's `profile-run.sh`
(`digests.out`; runs `runs/d-*`). **Every root's two lines, after solving
and at the request end, are equal on head and on the final source, and its
saved answers are byte-identical** (`digests-compare.out`). They also equal
T30-2's own digests and answers:

| Root | All (after solve) | At the request end | Saved answer sha256 |
| --- | --- | --- | --- |
| `observe-target` | `e77368a02f009acf` | the same | `f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea` |
| `gateway-returns` | `aeb0a879fd73191e` | the same | `a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4` |
| `predicate-mode` | `177775a81263dbbb` | the same | `2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751` |
| `factory-deps` | `2f0da80b2fd01b74` | the same | `b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da` |
| `class-returns` | `99ec90d9435df8e8` | `6ea9714440162356` | `18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41` |
| `module-const` | `aa6a3dedb413c669` | the same | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |

Each graph has 7,843,584 nodes, 18,553,812 edges,
26,824,175 entries, 7,589 full slots and
3,353,358 steps; `class-returns` ends with 18,553,813 edges
and 26,824,177 entries, since its root setup adds a view.

The digest runs' user instructions (`digest-instructions.out`) fall by
11.07–11.18 G per root on the final source.

### Recorded answers (`recorded-answers.py`)

Each saved digest-run answer, reduced as `post-accept-corpus.sh` reduces
it, equals `.cc/temp/v7b/corpus-answers/accepted-ROOT.json` on head and on
the final source, all six roots (`recorded-answers.out`):
- `observe-target`: complete, 3 results, 0 unknowns
- `gateway-returns`: complete, 10 results, 0 unknowns
- `predicate-mode`: partial, 0 results, 1 unknowns
- `factory-deps`: complete, 7 results, 0 unknowns
- `class-returns`: partial, 37 results, 228 unknowns
- `module-const`: partial, 36 results, 228 unknowns

### Token samples (`token.sh`, `token-libnorm.py`)

The owner's three parts, both directions, `--limit all`: V4d's 4,609
tokens in two index ranges and V4e-1's 372, 9,962 records per
binary. The fixture V4p-1 deleted was restored from `d7e7067^` for the run
and removed after (`post-accept-all.sh`'s method).
- `v4d-part1`: 4,610 records each; 14 records differ raw; `Internal` 0 / 0.
- `v4d-part2`: 4,608 records each; 17 records differ raw; `Internal` 0 / 0.
- `v4e1`: 744 records each; raw byte-identical; `Internal` 0 / 0.

The raw differences are the bundled library's file name, which names the
checkout each binary was built in (`head-src/` for head), the effect
T30-1's digest maps with `Lib`. With each binary's library directory replaced by one token, all
three parts are byte-identical (`token-libnorm.out`):
- `v4d-part1`: sha256 `6ffa9caedce7ec80` on both sides, 0 records differ.
- `v4d-part2`: sha256 `60f66bf2cc888e7d` on both sides, 0 records differ.
- `v4e1`: sha256 `742cf0936241fd87` on both sides, 0 records differ.

The final source's raw files are also byte-identical to the owner's
records of the accepted head, made earlier that day in this worktree's
checkout (`perf-investigation/post-t30-1-token/`, read only;
`token-vs-accepted.sh`, `token-vs-accepted.out`), which T30-2 matched
too:
- `v4d-part1`: sha256 `5f30961c50ee0a57983296a45ee83b5584acf94f0562f19b9867c8124a21dc3d`.
- `v4d-part2`: sha256 `edfe1d5c14f9285044f2dbe4abe2479df45743bc5a8783f598367ab12da36e55`.
- `v4e1`: sha256 `742cf0936241fd87cbb5b0b38c01106e449208b2b6a62c0414d46451a5fb4d0f`.

## 5. Cost

**Machine state.** The machine was quiet through the direct pairs: the
1-minute load before each run was 0.76–1.15, and
the effective clock 4.10–4.27 GHz. Each run waited
at a gate (package below 60 °C, load below 2.5, at most 60 s) and logged
both. The change is judged by instructions; cycles and wall where a pair's
clocks match.

### Direct, interleaved pairs (`pairs.sh`, `pair-tables.py`)

Head against the final source, both with
`GLIBC_TUNABLES=glibc.malloc.hugetlb=1`: one pair per root, alternating
which goes first, and a second `module-const` pair in the other order.
Every run went through `profile-run.sh` (600,000 ms, 14,000 MiB,
`--limit all`) with `perf stat -p` for cycles. Peak is the maximum
resident set (GNU `time`), in MiB.
The session running the chain stopped after the first `module-const`
pair; the next run, `module-const` p7 head, had just started and left no
receipt (`runs/interrupted/`). It was discarded, and p7 ran in full after
(`resume.sh`, `pairs-resume.out`).

| Run | Before: load, °C, waited | Wall s | User s | Instr G user / all | Cycles G user | Clock GHz | Peak MiB | AnonHugePages MiB | Answer sha256 (saved bytes) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` p1 head | 1.00, 61, 25 s | 41.91 | 49.45 | 304.76 / 325.33 | 210.3 | 4.25 | 6,232 | 1,526 | `f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea` |
| `observe-target` p1 after | 0.91, 59, 25 s | 39.15 | 47.39 | 293.89 / 310.67 | 198.9 | 4.20 | 6,210 | 1,610 | `f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea` |
| `gateway-returns` p2 after | 0.99, 61, 20 s | 37.67 | 47.32 | 293.74 / 307.49 | 201.1 | 4.25 | 6,176 | 1,814 | `a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4` |
| `gateway-returns` p2 head | 1.02, 63, 20 s | 39.00 | 48.17 | 304.76 / 317.22 | 201.9 | 4.19 | 6,238 | 2,010 | `a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4` |
| `predicate-mode` p3 head | 0.80, 59, 20 s | 38.38 | 48.02 | 304.86 / 316.08 | 203.3 | 4.24 | 6,293 | 2,106 | `2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751` |
| `predicate-mode` p3 after | 0.78, 61, 25 s | 37.59 | 47.59 | 293.72 / 304.49 | 199.0 | 4.18 | 6,210 | 2,058 | `2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751` |
| `factory-deps` p4 after | 0.76, 62, 25 s | 37.85 | 47.88 | 293.76 / 304.28 | 196.2 | 4.10 | 6,208 | 1,822 | `b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da` |
| `factory-deps` p4 head | 1.07, 59, 15 s | 39.48 | 49.26 | 304.80 / 314.79 | 202.8 | 4.12 | 6,221 | 1,950 | `b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da` |
| `class-returns` p5 head | 1.15, 62, 15 s | 39.00 | 48.74 | 305.11 / 315.45 | 204.1 | 4.19 | 6,260 | 2,118 | `18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41` |
| `class-returns` p5 after | 0.85, 62, 20 s | 37.91 | 47.59 | 293.96 / 304.60 | 199.9 | 4.20 | 6,224 | 2,068 | `18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41` |
| `module-const` p6 after | 0.79, 62, 20 s | 37.79 | 47.79 | 293.94 / 304.64 | 198.4 | 4.15 | 6,245 | 1,900 | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |
| `module-const` p6 head | 0.76, 63, 20 s | 38.59 | 48.24 | 305.15 / 315.15 | 204.3 | 4.24 | 6,256 | 2,116 | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |
| `module-const` p7 head | 0.79, 55, 5 s | 38.97 | 48.67 | 305.02 / 315.29 | 207.9 | 4.27 | 6,219 | 2,090 | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |
| `module-const` p7 after | 0.83, 62, 30 s | 38.14 | 47.83 | 293.94 / 304.83 | 199.4 | 4.17 | 6,271 | 1,906 | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |

| Pair | Order | User instr after − head G (ratio) | User cycles ratio | Wall ratio | User s ratio | Peak after − head MiB | Clock head / after GHz |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` p1 | head → after | -10.87 (0.9643) | 0.946 | 0.934 | 0.958 | -22 | 4.25 / 4.20 |
| `gateway-returns` p2 | after → head | -11.02 (0.9638) | 0.996 | 0.966 | 0.982 | -62 | 4.19 / 4.25 |
| `predicate-mode` p3 | head → after | -11.14 (0.9635) | 0.978 | 0.979 | 0.991 | -83 | 4.24 / 4.18 |
| `factory-deps` p4 | after → head | -11.04 (0.9638) | 0.967 | 0.959 | 0.972 | -13 | 4.12 / 4.10 |
| `class-returns` p5 | head → after | -11.15 (0.9635) | 0.980 | 0.972 | 0.976 | -36 | 4.19 / 4.20 |
| `module-const` p6 | after → head | -11.21 (0.9633) | 0.971 | 0.979 | 0.991 | -11 | 4.24 / 4.15 |
| `module-const` p7 | head → after | -11.08 (0.9637) | 0.959 | 0.979 | 0.983 | +52 | 4.27 / 4.17 |

Result:
- **Instructions fall on every root**: user instructions from
  304.76–305.15 G to 293.72–293.96 G, by 10.87–11.21 G per pair
  (ratio 0.9633–0.9643). On `module-const` they fall
  by 11.21 G and 11.08 G, one pair in each order.
- **Cycles and wall**, with each pair's clocks within 2.4%:
  user cycles 0.946–0.996 of head's, wall 0.934–0.979, which is
  0.79–2.76 s less per request (median 1.09 s); on `module-const`,
  38.59 → 37.79 s and 38.97 → 38.14 s.
- **Peak RSS** changes by -83 to +52 MiB per pair
  (head 6,219–6,293 MiB, final 6,176–6,271 MiB), far inside the
  300 MB stop line (the owner asked for peak RSS with P2's vectors: the 28,471 slots past 256 entries (7,589 of them full) now hold sorted vectors of up to 512 values instead of B-trees, and peak RSS rose by at most 52 MiB). P1's growth also frees the old table before making the new one, where head held both while re-placing.
- **Answers**: within each pair the saved answers are byte-identical,
  7 of 7, each its root's recorded answer.

### Warm service, interleaved (`service-pairs.sh`, `service-tables.py`)

T30-1's procedure, as T30-2 ran it: head's and the final source's services
side by side, each in its own service directory, started by a client as
Command Center leaves a process (both clients give their services
`glibc.malloc.hugetlb=1`); each root twice per service without `--direct`,
the services alternating which goes first; per request the service's
counters (`perf stat -p`), and RSS and `AnonHugePages` 5–30 s after the
answer. Gates as above; the load before the requests was
0.54–1.36.

| Service | Load (cold `--type`) | Warm `--type`, median of 20 | Peak (VmHWM) |
| --- | --- | --- | --- |
| head | 5.85 s | 128.1 ms | 6,804,596 kB (6,645 MiB) |
| final source | 5.92 s | 130.8 ms | 6,780,772 kB (6,621 MiB) |

| Request | Gate (waited, °C, load) | Wall s | User s | Instr G user / kernel | Cycles G user | Clock GHz | Settled RSS MiB 5–30 s | AnonHugePages MiB at 30 s | Answer |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` r1 head | 5 s, 56, 1.36 | 32.25 | 36.26 | 226.6 / 7.15 | 160.5 | 4.42 | 2,109–2,109 | 152 | same as recorded |
| `observe-target` r1 after | 5 s, 56, 0.87 | 30.40 | 34.65 | 215.6 / 5.44 | 153.0 | 4.41 | 2,119–2,119 | 208 | same as recorded |
| `gateway-returns` r1 after | 5 s, 55, 0.60 | 30.34 | 34.65 | 215.7 / 5.25 | 154.7 | 4.46 | 2,114–2,115 | 264 | same as recorded |
| `gateway-returns` r1 head | 5 s, 55, 0.58 | 31.38 | 35.53 | 226.7 / 6.08 | 158.2 | 4.45 | 2,143–2,149 | 158 | same as recorded |
| `predicate-mode` r1 head | 5 s, 59, 0.64 | 32.12 | 36.24 | 226.8 / 5.75 | 161.4 | 4.45 | 2,198–2,204 | 160 | same as recorded |
| `predicate-mode` r1 after | 5 s, 56, 0.62 | 30.85 | 35.18 | 215.8 / 5.22 | 155.9 | 4.43 | 2,164–2,164 | 258 | same as recorded |
| `factory-deps` r1 after | 5 s, 55, 0.58 | 31.41 | 35.73 | 215.7 / 5.22 | 153.7 | 4.30 | 2,201–2,201 | 258 | same as recorded |
| `factory-deps` r1 head | 5 s, 55, 0.59 | 31.45 | 35.83 | 226.7 / 4.76 | 157.6 | 4.40 | 2,210–2,215 | 278 | same as recorded |
| `class-returns` r1 head | 5 s, 55, 0.73 | 32.49 | 36.65 | 226.9 / 5.72 | 157.5 | 4.30 | 2,209–2,209 | 264 | same as recorded |
| `class-returns` r1 after | 5 s, 55, 0.72 | 30.74 | 35.14 | 216.0 / 5.13 | 155.0 | 4.41 | 2,200–2,204 | 270 | same as recorded |
| `module-const` r1 after | 5 s, 58, 0.65 | 30.79 | 35.12 | 216.0 / 5.16 | 156.2 | 4.45 | 2,206–2,206 | 260 | same as recorded |
| `module-const` r1 head | 5 s, 56, 0.67 | 31.27 | 35.60 | 226.9 / 4.77 | 158.4 | 4.45 | 2,207–2,207 | 264 | same as recorded |
| `observe-target` r2 after | 5 s, 56, 0.63 | 31.22 | 35.54 | 215.8 / 5.19 | 157.1 | 4.42 | 2,213–2,214 | 264 | same as recorded |
| `observe-target` r2 head | 10 s, 55, 0.55 | 31.58 | 35.71 | 226.7 / 5.92 | 158.0 | 4.43 | 2,213–2,221 | 272 | same as recorded |
| `gateway-returns` r2 head | 5 s, 56, 0.77 | 31.65 | 36.07 | 226.7 / 4.77 | 159.3 | 4.42 | 2,199–2,205 | 272 | same as recorded |
| `gateway-returns` r2 after | 5 s, 56, 0.61 | 30.62 | 34.96 | 215.8 / 5.13 | 155.2 | 4.44 | 2,214–2,214 | 260 | same as recorded |
| `predicate-mode` r2 after | 5 s, 63, 0.54 | 30.50 | 34.78 | 215.8 / 5.19 | 155.3 | 4.46 | 2,215–2,215 | 260 | same as recorded |
| `predicate-mode` r2 head | 5 s, 57, 0.77 | 32.02 | 36.06 | 226.7 / 6.06 | 159.7 | 4.43 | 2,205–2,207 | 266 | same as recorded |
| `factory-deps` r2 head | 5 s, 56, 0.91 | 31.26 | 35.53 | 226.7 / 4.74 | 158.3 | 4.46 | 2,198–2,198 | 264 | same as recorded |
| `factory-deps` r2 after | 5 s, 57, 0.83 | 30.54 | 34.81 | 215.8 / 5.16 | 155.1 | 4.46 | 2,213–2,213 | 260 | same as recorded |
| `class-returns` r2 after | 5 s, 59, 0.68 | 31.34 | 35.67 | 216.0 / 5.17 | 157.5 | 4.42 | 2,213–2,213 | 260 | same as recorded |
| `class-returns` r2 head | 5 s, 57, 0.73 | 31.93 | 36.19 | 226.9 / 4.95 | 161.0 | 4.45 | 2,215–2,215 | 264 | same as recorded |
| `module-const` r2 head | 5 s, 55, 0.88 | 31.96 | 36.45 | 226.9 / 4.80 | 161.9 | 4.44 | 2,207–2,213 | 270 | same as recorded |
| `module-const` r2 after | 5 s, 56, 0.69 | 31.45 | 35.75 | 216.0 / 5.23 | 154.0 | 4.31 | 2,215–2,215 | 260 | same as recorded |

| Pair | User instr after − head G (ratio) | User cycles ratio | Wall ratio | Clock head / after GHz |
| --- | --- | --- | --- | --- |
| `observe-target` r1 | -11.06 (0.9512) | 0.953 | 0.943 | 4.42 / 4.41 |
| `observe-target` r2 | -10.99 (0.9515) | 0.994 | 0.989 | 4.43 / 4.42 |
| `gateway-returns` r1 | -10.96 (0.9516) | 0.978 | 0.967 | 4.45 / 4.46 |
| `gateway-returns` r2 | -10.98 (0.9516) | 0.974 | 0.967 | 4.42 / 4.44 |
| `predicate-mode` r1 | -10.94 (0.9517) | 0.966 | 0.960 | 4.45 / 4.43 |
| `predicate-mode` r2 | -10.94 (0.9517) | 0.972 | 0.953 | 4.43 / 4.46 |
| `factory-deps` r1 | -10.99 (0.9515) | 0.976 | 0.999 | 4.40 / 4.30 |
| `factory-deps` r2 | -10.94 (0.9518) | 0.980 | 0.977 | 4.46 / 4.46 |
| `class-returns` r1 | -10.92 (0.9519) | 0.984 | 0.946 | 4.30 / 4.41 |
| `class-returns` r2 | -10.88 (0.9521) | 0.978 | 0.982 | 4.45 / 4.42 |
| `module-const` r1 | -10.94 (0.9518) | 0.986 | 0.985 | 4.45 / 4.45 |
| `module-const` r2 | -10.97 (0.9516) | 0.951 | 0.984 | 4.44 / 4.31 |

Result:
- **User instructions** per warm request fall from 226.6–226.9 G to
  215.6–216.0 G, by 10.88–11.06 G in every pair; on
  `module-const` by 10.94 G and 10.97 G.
- **Cycles and wall:** user cycles 0.951–0.994 of head's and wall
  0.943–0.999, with the two sides' clocks within
  3.0% in every pair.
- **Wall (indicative):** head 31.26–32.49 s (mean 31.78), final
  source 30.34–31.45 s (mean 30.85).
- **Memory:** settled RSS 5–30 s after each answer is 2,109–2,221 MiB on
  head and 2,114–2,215 MiB on the final source; the services' peaks are
  6,645 and 6,621 MiB.
- **Answers:** all 24 as recorded, and within each pair
  byte-identical (12 of 12); every request's
  service showed THP_enabled: 1.

## 6. Where the saving came from, and the probe finding

**Profiles of the change** (`pair-profile.sh`, `variant-profile.sh`;
`pair-profile.log`, `variant-profile.log`). Each ran as section 1's
profile, with line tables (`after-lines-tsparse`, and
`variant-lines-tsparse` below), after a gate (package below 60 °C, load
below 2.5), back to back and in alternating order: head and the final
source twice (`runs/lbr-pair-*`, `runs/lbr-pair2-*`), then the final
source and a variant twice (`runs/lbr-var1-*`, `runs/lbr-var2-*`). Every
answer is the recorded one. Seconds in the solve period, per run, in run
order:

| Part (solve) | Head | Final source | Variant |
| --- | --- | --- | --- |
| `Edges::add`: pair-index growth (Pairs::grow) | 1.29, 1.00 | 0.56, 0.57, 0.57, 0.55 | 0.51, 0.48 |
| `Edges::add`: pair-index probe and insert | 1.25, 1.25 | 1.55, 1.47, 1.49, 1.35 | 1.26, 1.32 |
| `Edges::add`: kernel, on entry to add (page faults) | 0.07, 0.07 | 0.10, 0.09, 0.10, 0.09 | 0.06, 0.07 |
| `Edges::add`: parallel-chain walk (filter compare included) | 0.51, 0.45 | 0.47, 0.48, 0.45, 0.46 | 0.48, 0.49 |
| `Edges::add`: entry and other lines | 0.14, 0.14 | 0.12, 0.09, 0.11, 0.11 | 0.12, 0.11 |
| `Edges::add`: adjacency link | 0.10, 0.09 | 0.09, 0.11, 0.10, 0.09 | 0.08, 0.10 |
| `Edges::add`: push and Vec growth | 0.02, 0.03 | 0.03, 0.04, 0.03, 0.02 | 0.03, 0.02 |
| include: binary search (inline or sorted; insert and contains) | 1.65, 1.67 | 2.13, 2.26, 2.05, 2.11 | 2.16, 2.24 |
| include: B-tree search and insert | 1.06, 1.09 | 0.00, 0.00, 0.00, 0.00 | 0.00, 0.00 |
| include: first read of the slot's set (len, match) and other lines | 0.65, 0.61 | 0.43, 0.44, 0.49, 0.47 | 0.54, 0.42 |
| include: node probes (role, reason, marker) | 0.40, 0.43 | 0.48, 0.44, 0.41, 0.40 | 0.42, 0.46 |
| include: shift, vector insert and allocation | 0.20, 0.23 | 0.23, 0.26, 0.26, 0.24 | 0.24, 0.27 |
| include: its own lines | 0.24, 0.23 | 0.21, 0.19, 0.21, 0.20 | 0.19, 0.17 |
| include: admits, fill, marker_of | 0.13, 0.14 | 0.12, 0.12, 0.14, 0.15 | 0.13, 0.11 |
| **`Edges::add`, all** | 3.38, 3.04 | 2.92, 2.86, 2.86, 2.69 | 2.54, 2.59 |
| **include / insert, all** | 4.37, 4.44 | 3.68, 3.81, 3.63, 3.64 | 3.71, 3.72 |
| **solve period** | 23.68, 23.44 | 21.72, 22.32, 21.68, 21.62 | 21.83, 21.74 |
| wall of the profiled run | 38.58, 38.16 | 36.36, 37.20, 36.45, 36.71 | 36.76, 36.54 |

Each section's remainder (its `other` group, and include samples whose
innermost line falls in an `Edges::add` group: at most 0.09 s in
any run) is counted in the totals but not listed.

The variant (`variant-edges-vs-final.diff`, `variant-edges-vs-head.diff`;
a scratch copy, since removed) is the final source with head's pair
index, tags and edge ids in two arrays, and P1's growth by creation order.

**What they show:**
- **Growth** falls from 1.29, 1.00 s on head to
  0.56, 0.57, 0.57, 0.55 s: P1's growth by creation order.
- **The B-tree work** of slots past 256 entries (1.06, 1.09 s on head) is gone; the binary
  searches that take its place cost about 0.4–0.6 s more, so include /
  insert falls from 4.37, 4.44 s to 3.68, 3.81, 3.63, 3.64 s: P2.
- **The probe finding.** The index's probe and insert part rose from
  1.25, 1.25 s on head to 1.55, 1.47, 1.49, 1.35 s on the final
  source, and the variant's is 1.26, 1.32 s. The single
  5-byte slot array made probes slower, contrary to what the proposal
  expected. A probe that misses, as 16 M of the 21 M probes while solving
  do (section 1), read only head's dense one-byte tag array (32 MB at the
  last size); in one array of 5-byte slots it reads the 168 MB table. So
  P1's saving comes from its growth alone, partly offset by its layout.
- **The variant's gain is within noise.** Its `Edges::add` is about
  0.1–0.2 s below the final source's, but its whole solve period
  (21.83, 21.74 s) is not below the final
  source's in the same alternation (21.68, 21.62 s).
  The owner kept the final source as measured (below) and named the
  two-array layout as a follow-up.
- **Kernel time.** The study profile's 1.21 s of page faults on entry to
  `Edges::add` (section 1) did not recur in these runs, head's included
  (0.07, 0.07 s), so it reflects the state of the
  machine in that run rather than the code.
- A first profile of the final source ran two minutes after a build, at
  another clock than the study profile (solve period 21.80 s against
  28.98 s), so its seconds were not comparable; it is kept in
  `runs/superseded/` and not used.

**The owner's second answer** (`answer:66bbb6b0-f9ea-430d-8550-485ebbdffc0e`; question
`ask-p1-layout.json`), received after the identity and cost runs, with no
product code changed after it, word for word:

> Keep as measured. State the probe finding plainly in the evidence with its profiles, and name the two-array layout with creation-order growth as a follow-up in the plan entry (not an obligation). Run the final checks in the foreground (format, lint, complete suite, oracle) and write the evidence from receipts.


## 7. Verdict

- **Identity** on the final source: the solution digests equal head's on
  all six roots, after solving and at the request end (and T30-2's); the
  saved answers are byte-identical to head's and reduce to the recorded
  answers; the token samples are byte-identical to head's once the
  bundled library's build directory is tokenized, and raw byte-identical
  to the owner's records of the accepted head.
- **Instructions** fall on every root: by 10.87–11.21 G
  direct and 10.88–11.06 G warm per request, and on
  `module-const` by 11.21 G and 11.08 G direct.
- **Time**, at matched clocks: 0.79–2.76 s less per direct request
  (median 1.09 s), 0.93 s less on the mean warm request,
  and user cycles 0.946–0.996 of head's. The proposals estimated
  1.5–2.4 s together; the median direct saving is below that (section 6 shows where it came from).
- **Memory:** peak RSS -83 to +52 MiB per direct
  pair, and the services' peaks 6,645 and
  6,621 MiB.

## 8. Checks

**On the final source (round 2)**, in the foreground, after
`final-source/` was verified (`val-format-r2.out`, `val-lint-r2.out`,
`val-test-r2.out`):
- format `vrun-8b1f8dbf-973f-4108-8388-4da5731acbab` and lint `vrun-5b9f5adb-697d-40bc-a10c-c34051fc025f`: passed;
- the touched test targets, `cctl validate run test` (changed scope),
  `vrun-95cdea50-9d42-44c6-966f-4fd53438e4c9`: since `edges.rs` changed after the last passing run,
  the wrapper ran every target (`rust tests: every target (src/project/semantic/value_flow/edges.rs changed since the last passing run)`), so this is the
  complete Rust suite on the final source: `rust tests: passed, 3 skipped on this platform`, the same three
  skips as below.

**On round 1's source**, whose release code is the final source's (all
but the build identity, section 4): the owner ruled after review that the
complete suite and the oracle need not be repeated for test-only changes
when their last runs were on the same product source; these are those
runs, one at a time, in the foreground:
- format `vrun-1fa36226-86af-4355-98f9-6f2ad8c632a9` and lint `vrun-f933fb08-cc65-49f9-8da1-859a016368dc`: passed;
- the complete Rust suite, `cctl validate run test --scope full`,
  `vrun-57169af1-3106-43f4-9d7d-5e98d101bcf8`: passed (`val-test.out`), every value-flow target and
  the solver's scaling tests included:

  ```
  rust tests: passed, 3 skipped on this platform:
  SKIP folded_case_extensions_follow_the_file_system_case_policy: the file system is case-sensitive, so `.TSX` is unsupported input
  SKIP declaration_files_are_named_by_their_exact_spelling: case-sensitive file system
  SKIP input_extensions_follow_the_file_system_case_policy: case-sensitive file system
  ```
- the oracle harness file, `cctl validate run harness-test --
  tools/value-flow-oracle.test.mjs`, `vrun-cb1e7401-240c-4a18-9e08-37b034e11be8`:
  `harness tests: 37 total, 37 executed, 37 passed, 0 skipped on Node v24.16.0` (`val-harness-test.out`).

Earlier runs (`validations-earlier.out`): in round 1, format `vrun-532de031-04d8-4b5f-a3e6-65a40611b4c1`
passed before a lint fix, lint `vrun-e00d0ef8-2253-4aea-be92-3097c4d554fc` failed on two `extend`
calls in the new cap test, and lint `vrun-d37326be-205e-4eb7-99d9-465f93c67252` passed after the fix; in
round 2, format `vrun-c3020405-2c6c-40bd-93e7-e087fe880dbc` passed and lint `vrun-99542294-f157-44cd-b631-df3278cdf1f8` failed
on an `into_iter` in the pair-index test's new assertion, before its fix
(`final-source-r2-prelint/`).

Nothing is committed, both measurement services are stopped, nothing is
left running, and `.cc/temp/t30-3/target` is deleted.

## 9. Receipts

Under `.cc/temp/t30-3/`. `check-evidence.py` checks that every hash, path
and run id this document cites exists in them (`check-evidence.out`).
- **Composition:** `compose.py` writes this document and the plan entry.
- **Study:** `build.sh`, `profile.sh`, `study-runs.sh`, `breakdown.py`,
  `census.rs`, `census-patch.py`, `make-census.sh`, `census-vs-head.diff`,
  `runs/lbr-module-const/` (`perf.data`, `script-off.txt`,
  `script-ip.txt`, `breakdown.txt`), `runs/census-module-const/`,
  `ask-proposals.json`, `owner-answer.txt`.
- **Change:** `final-source/`, `final-source-r1/`, `snapshot.sh`,
  `source-checks.log`, `mutate.py`, `mutations.out` (round 2, ten
  mutations); earlier: `mutations-r1.out` (round 1's five),
  `mutations-pre-lint.out` and `mutations-before-messages.out` (the same
  five, before the lint fix and before `mutate.py` kept a panic's message
  line), `mutations-r2-prelint.out` (the ten, before round 2's lint
  fix); `build-r2.out`, `compare-code.py`, `compare-code.out`;
  `final-source-r2-prelint/` and `build-r2-prelint.out` (round 2 before
  its lint fix).
- **Identity:** `binaries.sha256`, `build-all.out`, `chain.sh`,
  `chain.log`, `digests.sh`, `digests.out`, `compare-digests.py`,
  `digests-compare.out`, `digest-instructions.out`, `recorded-answers.py`,
  `recorded-answers.out`, `token.sh`, `token.out`, `token-libnorm.py`,
  `token-libnorm.out`, `token-vs-accepted.sh`, `token-vs-accepted.out`,
  `token-head/`, `token-after/`.
- **Cost:** `pairs.sh`, `pairs.log`, `pair-tables.py`, `pair-tables.out`,
  `resume.sh`, `service-pairs.sh`, `service.log`, `service-tables.py`,
  `service-tables.out`, `runs/p-*`, `runs/svc-*`, `runs/d-*`.
- **Profiles of the change:** `pair-profile.sh`, `pair-profile.log`,
  `variant-profile.sh`, `variant-profile.log`, `build-after-lines.out`,
  `build-variant-lines.out`, `variant-edges-vs-final.diff`,
  `variant-edges-vs-head.diff`, `runs/lbr-pair*`, `runs/lbr-var*`,
  `runs/superseded/`, `ask-p1-layout.json`, `owner-answer-2.txt`.
- **Checks:** `val-format-r2.out`, `val-lint-r2.out`, `val-test-r2.out`,
  `val-format.out`, `val-lint.out`, `val-test.out`,
  `val-harness-test.out`, `validations-earlier.out`, `validations.out`.
