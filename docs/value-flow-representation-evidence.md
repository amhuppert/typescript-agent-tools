# Value flow: compact edges and integer hashing (2026-11-14)

Representation work pulled forward from
[V7](flow-plan.md#v7-measurement-representation-and-budget), after V4b
([V4b-5 evidence](value-flow-v4b5-evidence.md)). After V4b, each corpus
request peaked near 10.2 GB, and `.cc/temp/perf-investigation/census-v4b4-notes.md`
showed that most of the cost came from representation, not from model work.
This increment changes the representation only. Every answer and every
counted-work figure is the same as on the baseline. The work is uncommitted.

Three reviews found that producers still allocated to describe a step that
already existed:
- **Round one.** Callers cloned locations for steps, for example
  `enter_external` for each argument edge. Round two made step places and
  keys borrowed.
- **Round two.** Producers that hold the graph mutably still copied a
  record's location, and helpers that took a `Location` by value used it only
  for steps (`Graph::read_field`, `read_unknown_key`, `proto_setter`,
  `null_prototypes` and others). Round three names the record instead, makes
  a `Location` only where a node or unknown is created, and adds a
  producer-level test.
- **Round three.** Producers still copied a key only to describe a step:
  `unknown_store`, the external-receiver branches of `access` and
  `private_access`, and on some branches `initialize_value` and
  `auto_access`. Round four names the record's key instead, copies a key only
  where lookup or definition logic uses it, and extends the test to vary the
  key.

All comparisons and the corpus diagnostic below were run again on round
four's bytes.

## The three changes

1. **Edges own no text** (`graph.rs`). An `Edge` holds 32-bit endpoints, an
   optional `StepId` (a `NonZeroU32` handle), the `next` link of change 2 and
   its `Filter`. `size_of::<Edge>()` went from 232 to 32 bytes.
   - **Producers.** A producer describes a step with `step`, `field_step` or
     `node_step`: a `Copy` `StepSpec` that only borrows.
     - Its name is a `StepName`, the enum that owns the 21 public step names.
     - Its place (`StepAt`) is borrowed file text and two positions, or a
       graph record whose location the graph already holds: a node, a
       property operation, a call, an iteration or an initialization.
       `Records::place` is the one owner of where a place is. The borrowed
       text comes from a `Location` the producer has, or from
       `semantic::location_parts`, which sits beside the `location` owner;
       `location` now builds from it.
     - Its key (`StepKey`) is a borrowed `Key`, or the exact key of a
       property operation or an initialization, which the graph holds. The
       keys `__proto__`, `raw`, `prototype` and `constructor` are shared
       statics.
   - **Graph producers take a place.** `read_field`, `read_unknown_key`,
     `define`, `define_key`, `define_intrinsic`, `install_definition` and
     `definition_part` take a `StepAt`. They make a `Location` from it
     (`Graph::located`) only for a collision's unknown or an array
     conversion. `boundary_at` looks up the boundary table with a record's
     own location and copies it only for a new boundary.
   - **Solver producers name their record.** These no longer copy their
     property, call, iteration or initialization record, or its location,
     when they make steps:
     - the reads: `access`, `dynamic_access`, `Solver::read_field`,
       `private_access`, `auto_access`;
     - the stores: `store_data`, `store_collided`, `unknown_store`;
     - `__proto__`: `proto_getter`, `proto_setter`, `null_prototypes`,
       `read_null_prototypes`;
     - `initialize` and `initialize_value` (now taking `Installed`);
     - calls and iteration: `dispatch`, `inherit`, `deferred_receiver`,
       `iterate`, `enter_external`;
     - `lookup_unknown` and `finish_references`.

     An unknown made on first use copies its location inside the closure
     that creates it. `computed_read` looks up the `computed` table by
     borrow. `initializer_unknowns` is keyed by location, with one slot per
     reason, so that `initializer_unknown` looks it up by borrow too.
   - **Solver producers name their key.** `unknown_store`, `access` and
     `private_access` on an external receiver, `initialize_value` (whose
     `Installed` holds no key), and `auto_access` describe their steps with
     the record's key. A producer copies a key only where lookup or
     definition logic uses it:
     - descriptors, definitions and field storage;
     - watches;
     - a new backing slot, found missing through `Graph::backing_slot`;
     - a private key's backing definition.
   - **Audits.** Every remaining construction of an owned `Location` in
     non-test value-flow code feeds one of these: a node, an unknown, a
     collision, a conversion request, the recorded reads, or a table keyed by
     location. Every remaining function parameter of type `Location` feeds
     one of them too. Every remaining copy of a key in the solver feeds a
     lookup, a definition, a watch or an exact operation on each path that
     reaches it. facts.rs runs once per syntax site and gives its steps
     shared keys or keys it owns for other uses.
   - **Interning.** `Graph::step_id` interns a step into a table of parts:
     the name, the index, an interned key, an interned file and both
     positions. It looks a step up by borrowed key and file text, so neither
     describing nor interning an existing step allocates.
   - **Identity.** Each part is injective in the public field it presents:
     different keys have different (label, kind, declaring class) triples. So
     two steps share a handle exactly when their public `Step`s are equal, and
     duplicate detection compares handles, not text.
   - **Search.** Search carries handles in its paths. `Graph::public_step`
     makes a public `value_flow::Step` only when a result or an unknown is
     reported. The search-only `report_edges` and `report_sources` hold
     handles too.
   - **Overflow.** A graph whose node, edge or step ids outgrow 32 bits fails
     through `narrow`. That is a panic, which the semantic worker reports as
     `Internal`; an id is never wrapped.
2. **The duplicate-edge index allocates nothing per pair.** `parallel` maps
   each ordered pair to its first edge (`(u32, u32) → u32`), and a new pair
   takes its entry in one probe. Later parallel edges chain through
   `Edge::next`, which uses the padding left by the 32-bit fields. The chain
   is walked in creation order, and the test counter `transfer_examined`
   still counts every parallel edge plus one, as the old `Vec` scan did.
3. **One cheap hasher for integer keys.** The crate already had a seedless
   FxHash and its `FastMap` alias (`src/hash.rs`); `FastSet` now sits beside
   it. Every value-flow container whose key is fixed-size and made only of
   ids, indexes and fieldless enums uses them: 31 fields in `graph.rs` (the
   step table included), 63 solver fields and the locals that fill them in
   `solve.rs`, the watch tables of `watches.rs`, and 29 containers in
   `facts.rs`, among them the syntax-id maps.
   Containers keyed by text, locations or variable-length data keep the
   standard hasher: `Key`, `Storage`, `Location`, file text, `&str`, and the
   `Vec` keys of `forwarded` and the selection's `identities`. No dependency
   was added: `Cargo.toml` and `Cargo.lock` are byte-identical to the
   baseline's.

Edge creation order and adjacency order are unchanged. Interning creates no
edge, and every node and unknown is still created at the same point.

**The determinism guard still applies.** Its `disallowed-methods` paths and
`iter_over_hash_type` match `HashMap<K, V, S>` for any hasher. A temporary
probe was added and then reverted (`.cc/temp/repr/guard-probe.txt`). In it, a
`for` loop over a `FastMap` and `FastSet::iter` both failed clippy. The three
existing justified uses are order-free: `retain`, `drain` into removals, and
`any` / collection into a set.

## Pinning tests

There is no behavior to change, so no failing behavior test was written. The
representation tests were written first.

In `graph.rs`:
- `an_edge_is_at_most_forty_bytes` asserts at most 40 bytes and exactly 32.
  It was red on the baseline bytes at 232 (`vrun-c937f623`).
- `an_edge_repeated_between_two_nodes_is_one_edge` checks that the same step
  and filter added again make no edge, while another filter or another pair
  does; it also checks the adjacency order.
- `steps_differing_in_one_public_field_are_different_edges` uses 22 step
  cases. Each differs from the first in one field: name, index, key, key
  kind, key class, file, start line or column, end line or column. Two keys
  share the label `Symbol.iterator` and three share `#x`, and two private
  keys differ only in their class. Two cases are made differently but are
  equal. The test checks that exactly the 20 distinct public steps become
  edges, in first-creation order.
- `two_steps_share_a_handle_exactly_when_their_public_steps_are_equal`
  checks every pair of cases. It also checks that interning again adds no
  table entry, no key and no file.
- `describing_and_interning_an_existing_step_allocates_nothing` counts the
  calling thread's allocations with the integration tests' own counter,
  `tests/support/allocations.rs`, which the library's tests include by path.
  Once each step exists, describing it, interning it, adding its duplicate
  edge and repeating an `exchange` allocate nothing. It covers every kind of
  place and key. A probe in `Steps::file` that copied the file text made it
  fail with 20 allocations; the probe was reverted.
- `an_id_beyond_32_bits_fails_instead_of_wrapping`: `narrow` accepts
  `u32::MAX` and panics one past it.

In `solve.rs`:
- `producers_run_again_copy_no_location_or_key_to_describe_an_existing_step`
  solves one program three times: with the file `m.ts` and the key
  `member`, under a path of more than 300 characters, and with a key of more
  than 300 characters. Each time it runs eighteen producers again on the
  solved graph, once to make their steps exist and once measured:
  - `Solver::read_field`, `Graph::read_field` (at a property and at a
    call) and `read_unknown_key`;
  - `store_data` and `store_collided`;
  - `proto_setter`, `proto_getter`, `read_null_prototypes` and
    `null_prototypes`;
  - `inherit`, `dynamic_access` and `auto_access`;
  - added in round four, on external values: `unknown_store`, `access`,
    `private_access`, `auto_access` before its backing exists, and
    `initialize_value`.

  The bytes each measured run requests must be the same in all three runs.
  A producer that copied a location or a key to describe a step would
  request the file name or the key again. `Watches::unsee` lets the test run
  a lookup again, and the counter gained `counted_bytes`.
  - Round three's `proto_setter` copy, put back, made 4 bytes under the
    short name against 309 under the long one.
  - Round three's `unknown_store` key copy, put back, makes 6 bytes under
    the short key against 301 under the long one.

  Both probes were reverted.

The first three tests, written against the old API, passed on the baseline
except for the size bound. They were then moved to the handle API, and
their expected steps are now written out field by field.

## Comparison with the baseline

**Baseline.** V4b-5's final bytes. The tree matched
`final-inputs-round5.sha256` (413 inputs) before the first edit. Debug
`3c5bb1d2…` and release `5d4928fd…` are V4b-5's final binaries, and
`cargo build` reproduced the debug one. Copies of the binaries, the manifest
and `src` are in `.cc/temp/repr/`.

Each comparison ran in all four rounds, and each one's record file has the
same hash in every round. Earlier rounds' records are in
`.cc/temp/repr/round1/` to `round3/`.

| Comparison | Binaries | Requests | Byte-identical | Records (round four) |
| --- | --- | --- | --- | --- |
| V4b-5's strict comparator (`comparison.test.mjs`, rebound): fixture requests, fixture families, generated escape shapes | debug | 3,144 | 3,144 | `differential-1794710086314.jsonl`, SHA-256 `e06f17ed…`, byte-identical to V4b-5's final record file |
| Private-name family and sweep (`family_compare.py`) | release | 27,004 | 27,004 | `family-compare.jsonl` `be4b9d3c…`, summary `family-compare.json` |
| Target-member family (`FAMILY_ONLY=1`) | debug | 1,060 | 1,060 | `family2-compare.jsonl` `04b977ab…` |

Every record compares exit status, stdout (witness paths included) and
stderr. None of the 27,004 family answers fails with `Internal`.

The private-name family runs on the release binaries, which are built from
the same two sets of bytes. On the debug binaries, at about 15 requests a
minute, it would take many hours. In round one, the 268 debug records made
before the switch were also identical
(`round1/family-compare-debug-partial.jsonl`).

**Counted work.** Every value-flow library test was run with
`--nocapture --include-ignored`: on a scratch copy of the baseline tree
(`.cc/temp/repr/baseline-tree`, its own target directory) and on the final
tree. Then the printed count lines were diffed. These are 222 lines: escape
links, value inclusions, total edges, worklist steps and watch replays per
size, every `assert_linear` series, `transfer_examined`, and the finishing
and pass counts. They include the `#[ignore]`d
`chained_private_stores_finish_in_linear_work`. All 222 lines are identical
on round four's bytes (`baseline-lib-counts-all.txt`,
`final-lib-counts-all-6.txt`), as they were in rounds one to three. The same
diff over the default selection was also identical after each of the three
changes in round one (`change{1,2,3}-lib-counts.txt`).

## Corpus diagnostic

Each run used `profile-run.sh` at 600,000 ms, 14,000 MiB and sampling 0, one
at a time. These are diagnostics on a desktop shared with other sessions,
not measurements against the 30 s and 2 GiB limits, and they make no claim
about them. Round four's runs had a load average of 2.9 to 6.0, except 16
when the first baseline run started. Round two's series ran at about twice
these wall times, under contention that the load average did not show
(`corpus-diagnostic-2.txt`, `corpus-perchange-2.txt`, `-3.txt`).

**Six roots on round four's bytes** (`corpus-runs-4.sh`,
`corpus-diagnostic-4.txt`). Each root ran on the baseline and then on the
final binary (`b36f5cae…`), back to back.

| Root | Answer (both binaries) | Wall, baseline → final (s) | Peak footprint, baseline → final (bytes) | Instructions retired, baseline → final |
| --- | --- | --- | --- | --- |
| observe-target | `complete`, 3 results, `9e39d6e0…` | 106.5 → 70.2 | 10,223,882,240 → 8,143,536,128 | 576.4 G → 401.8 G |
| gateway-returns | `complete`, 10, `e2e3dba4…` | 97.7 → 68.0 | 10,212,130,816 → 8,080,965,632 | 564.7 G → 397.7 G |
| predicate-mode | `partial`, 0, `d5242edc…` | 97.6 → 68.1 | 10,199,797,760 → 8,278,110,208 | 563.8 G → 397.0 G |
| factory-deps | `complete`, 7, `73de4e26…` | 99.1 → 69.9 | 10,200,403,968 → 8,154,107,904 | 566.4 G → 401.4 G |
| class-returns | `partial`, 34, `f682edfe…` | 97.1 → 67.7 | 10,196,221,952 → 8,179,687,424 | 561.8 G → 394.9 G |
| module-const | `partial`, 33, `2d4928a3…` | 97.8 → 67.5 | 10,223,165,440 → 8,232,771,584 | 563.2 G → 395.2 G |

- **Answers.** Each final answer has the same SHA-256, byte count and exit
  status as the baseline's (exit 1 for the three `partial` roots on both).
- **Figures.** Wall time falls by 29 to 34%, peaks by 1.92 to 2.13 GB, and
  retired instructions by 29 to 30%.
- **Earlier rounds.** The final binaries of rounds one to three gave the
  same six answers (`corpus-diagnostic.txt`, `-2.txt`, `-3.txt`).

**Per change, on factory-deps** (`corpus-perchange-5.sh`,
`corpus-perchange-5.txt`). Seven binaries ran back to back at a load
average of 3.3 to 4.0.

| Binary | Wall (s) | Peak footprint (bytes) | Instructions retired |
| --- | --- | --- | --- |
| baseline `5d4928fd…` | 103.3 | 10,205,249,536 | 574.2 G |
| change 1, edges own no text, with round one's producers (`6caa41b7…`) | 89.8 | 9,019,109,376 | 559.8 G |
| change 2, pair index (`001599ec…`) | 84.2 | 8,303,403,008 | 552.5 G |
| change 3, hasher: round one's final (`4f94233c…`) | 70.8 | 8,304,963,584 | 415.0 G |
| round two's final: borrowed step producers (`08f2a7e9…`) | 69.2 | 8,357,249,024 | 408.2 G |
| round three's final: record places (`576b9044…`) | 68.5 | 8,295,010,304 | 400.1 G |
| final: record keys (`b36f5cae…`) | 67.9 | 8,205,996,032 | 398.8 G |

- **Memory** came from changes 1 and 2: 1.19 GB and 0.72 GB of peak.
- **Time** came mostly from change 3: 13 s of wall time and 25% of retired
  instructions.
- **Producers.** The producer rounds retire 1.6%, 2.0% and 0.3% fewer
  instructions each. Their peaks vary within 0.16 GB and their wall times
  within 3 s.
- **Answers.** All seven runs answer `73de4e26…`.
- **Earlier series** (rounds one to three: `corpus-perchange.txt`, `-2.txt`,
  `-3.txt` and `-4.txt`): the same answers, and peaks within 0.12 GB of these.
  Instruction counts and wall times varied with contention: the baseline ran
  564 to 659 G instructions across the series.
- **Change-2 snapshot.** The change-2 binary was built from the snapshot
  `.cc/temp/repr/change2-src`, which returns at the first duplicate. The final
  code walks the whole chain, and the two give the same answers and counts.

## What remains for V7

These are observations, not attributions. V7 owns their measurement.

- **Peak is still about 8.2 GB.** Change 1 saved about 1.2 GB of peak,
  against the census estimate of 3 to 4.6 GB for edges. That estimate counted
  vector capacity and per-edge strings, and peak footprint is not that sum.
  V7 should attribute the peak by phase before it chooses storage.
- **Text hashing that remains:**
  - interning a step hashes its file text and, for a field step, its key
    (`Steps::file`, `Steps::key`), even when the step exists;
  - creating a node hashes its file and kind text (`node_text`);
  - `storage` is keyed by `(Id, Storage)` with key text.
- **Allocation that remains** (none of it describes a step):
  - Tables keyed by text or location copy their key for each lookup: the
    conversion requests (`Graph::convert`), `register_boundary`'s check,
    and `iterated` (its reason string).
  - `Graph::include` makes a location for the marker on every arrival at an
    inbound hub, though only the marker's first creation uses it.
  - Key copies for the lookup and definition logic that uses them, for
    example:
    - descriptor lookups in `store_data` and `access`;
    - `store_field`, `definitions` and `public_names`;
    - watches.
  - `access` copies an unknown receiver's reason string to match on it.
  - `Graph::link` clones the source's value set for each new edge, and
    `copy_outgoing` clones an adjacency list. Value sets are out of scope
    here.
- **Index work that remains:** adding a duplicate edge walks the pair's
  whole chain, where the baseline's scan stopped at its first match. Chains
  average about one edge on the census root, and the test counter needs the
  whole length.
- **Width:**
  - `outgoing` and `incoming` hold 8-byte edge ids;
  - an edge's `Filter` takes 16 of its 32 bytes, because `Origin` holds a
    `usize`. A 32-bit origin would make an edge 24 bytes;
  - the pair index still has one entry per joined pair, about 9.8 million on
    the census root.
- **Not touched:** node layout (88 bytes), `BTreeSet` value sets, cycle
  collapsing, fact collection (re-parsing, UTF-16 positions), the cost of
  freeing the graph, and the `Limits` budget rule.

## Surfaces

No behavior, output, flag, message, exit code or editing contract changed.
So no distribution surface changed: `SKILL.md`, `SHARED_AGENTS_BLOCK.md`,
`COMMANDS.md`, `docs/cli-reference.md` and the plugin manifests are
untouched. `StepName` holds exactly the 21 step names that the producers
spelled before.

## Receipts

- Binaries:
  - baseline: debug `3c5bb1d24901a204018e0211e86a2c24c9ee14fd5253c03488c8d76dd6855a87`,
    release `5d4928fdf3cb7854de7c981e3a2942c20c8d5db4be8b8f4423ef450ac5c58a2d`;
    manifest `baseline-inputs.sha256`, SHA-256
    `91023455813da05c0f1875ddfa19ed099e3860c0f9d1bc3d6f56c58cd9c8502a`;
  - after change 1 (round one): release `6caa41b7dd659c91d6d0f559158aef705910c2cb11f9ea04e7781161b1cbe396`;
  - after change 2 (round one): release `001599ec338626b95610a4f75e00f0a8735f532385ecdcd297bf612abcd84cb5`;
  - round one's final: debug `f4ea7990…` (`round1-tsparse`), release
    `4f94233ce92df1617e3dc2554520cbadbe998b4c2cdde08426257991d4e6dc52`
    (`round1-release-tsparse`); manifest `round1-inputs.sha256`;
  - round two's final: debug `698073cd…` (`round2-tsparse`), release
    `08f2a7e9706bde62d3add74115cdaa0653ad9f5536c715dc1f0c4de585f35e6b`
    (`round2-release-tsparse`); manifest `round2-inputs.sha256`;
  - round three's final: debug `97f9acb9…` (`round3-tsparse`), release
    `576b904495f3432cccee8aa9d23b22c5f5f031140eac796489e23d91bc7e9ad3`
    (`round3-release-tsparse`); manifest `round3-inputs.sha256`;
  - final (round four): debug
    `0a9dc6f6c205bc28c0de5d96ae8117fdd8863095bbbc65b59ca5146b89f364fe`,
    release `b36f5caed84f3c7920ab8d10f96b0465a489f0747fec0239fbbe70b08cd94edc`
    (`storage-benchmark-build` `vrun-752f81e8`); manifest
    `final-inputs.sha256` (413 inputs), SHA-256
    `1b9b9cf283161840d0037b9b9989fb1b11920cd1b37d23e5365c33775bc2ff75`.
    The tree still matches it. It differs from the baseline in:
    - `src/hash.rs`;
    - `src/lib.rs`, the test-only allocation counter;
    - `src/project/semantic/mod.rs` (`location_parts`);
    - `value_flow.rs`, and the `facts.rs`, `graph.rs`, `search.rs`,
      `solve.rs` and `solve/watches.rs` of `value_flow`.

    Outside the manifest, `tests/support/allocations.rs` gained
    `counted_bytes`.
- Red runs:
  - the size test on the baseline bytes, `vrun-c937f623`;
  - the allocation test with the `Steps::file` probe, and the producer test
    with the `proto_setter` and `unknown_store` probes, all described above.
- Green on the final bytes:
  - format `vrun-ea8f6f32`;
  - lint, the hash-iteration guard included, `vrun-d61a929d`;
  - `src/lib.rs` `vrun-609fdb12`;
  - the 36 `tests/value_flow_*.rs` roots other than `value_flow_cli.rs`,
    `vrun-ff8c2964`;
  - `value_flow_cli.rs` alone, `vrun-505ed844`;
  - the two integration roots that use the allocation counter,
    `parser_allocations.rs` and `reference_materialization.rs`,
    `vrun-55b9f925`;
  - harness, `tools/value-flow-oracle.test.mjs` and
    `tools/value-flow-scoped-boundaries.test.mjs` (32 executed, 0 skipped),
    `vrun-3e2d832a`.
