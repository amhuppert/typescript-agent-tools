# Value flow T30-2: integer keys and `Place`-built nodes on the solver's hot paths

Increment T30-2 of `docs/flow-plan.md`, the second of the order-preserving
increments toward value flow's 30 s gate that the user chose on
2026-12-03 (judged on a warm request through the service). It takes
T30-0's lever "integer keys and `Place`-built nodes"
([T30-0, section 2](value-flow-t30-study.md#2-profile-of-module-const):
6.26 s in path on `module-const`, rules L1–L2) into the product. The solver
stops cloning and SipHashing key text on its storage and step lookups, and
stops formatting and re-interning file texts to build nodes and steps.
No answer changes, and T30-1's solution digest proves the solution
identical on all six roots (section 3).

Head: `a589cc9` (the commit after T30-1's `54ec28b`, tree `6c61a3a`; it
changes only the generated Codex package). Built and measured on
2026-12-12 under `.cc/temp/t30-2/`, on T30-0's Linux machine (i9-9980HK,
Linux 6.8, glibc 2.39, THP `always [madvise] never`).

## 1. Where the time went

T30-0's LBR profile of `module-const` (`.cc/temp/t30/runs/perf-lbr-module-const/`),
regrouped for this increment by `.cc/temp/t30-2/l2-breakdown.py` (the
request thread's solve-period samples with a `Solver` frame; the outermost
matching frame and its caller; no leaf fix-ups, so the counts are
approximate):

| Outermost frame ← caller | Samples |
| --- | ---: |
| `Graph::step_id` ← `Solver::copy_key` | 853 |
| `Graph::storage` ← `Graph::read_field` | 709 |
| `Graph::step_id` ← `Graph::read_field` | 562 |
| `Graph::step_id` ← `Graph::escape_edge` | 335 |
| `Graph::storage` ← `Solver::copy_key` | 310 |
| `Graph::step_id` ← `Solver::unknown_read` | 296 |
| `Graph::storage` ← `Graph::escape_storage` | 257 |
| `Graph::step_id` ← `Graph::transfer` | 218 |
| `Graph::storage` ← `Solver::propagate` | 205 |
| `Graph::step_id` ← `Solver::enter_unknown` | 146 |
| `Graph::storage` ← `Graph::install_definition` | 144 |
| `Nodes::find_place_of` ← `Graph::boundary_site` | 136 |

By innermost frame: `StepIndex::find` 1,448, `Graph::storage` 1,406,
SipHash `write` 893, `Graph::step_id` 545, `Nodes::find_place_of` 391,
`Texts::intern` 251, `Key::cmp` 146, `hash_one::<&str>` 142,
`hash_one::<&(usize, Storage)>` 73, `Key::clone` 56.

What each lookup did on head:
- **`Graph::storage`** cloned its `Storage` key (a `Key`, so a `String`
  allocation and copy) to probe a `HashMap<(Id, Storage), Id>` under
  SipHash, which hashed and compared the key's text. A new slot then built
  its node from `owned_site`: two `Location`s, each a copy of the owner's
  file name, re-interned by SipHash into the place the owner already had.
- **`Graph::step_id`** turned a step's key into its index by SipHashing
  the key in `Steps::key_ids`; a record's key (`StepKey::Property`,
  `StepKey::Initialization`) was read from the record and hashed each
  time. Its place went through text: a node's own place was turned back
  into its file name, and that name, like a record's, was SipHashed in
  `Nodes::find_place_of` to find the place again.
- **`Graph::boundary_at`** looked a record's file name up the same way.

## 2. The change

### Owners

- **Keys: one interner** (`graph::Keys`, `KeyId`). V7e made the step key
  table (`Steps::keys`: a `Vec<Key>` and a `HashMap<Key, u32>`). T30-2
  extends that table in place, so no parallel scheme exists. It is now
  `Keys`, still the field `Steps::keys`, and the storage table and the
  record ids share it.
  - `KeyId` is a `NonZeroU32`: the key's index in first-interning order,
    plus one, so `Option<KeyId>` takes 4 bytes. It carries no order:
    tables that iterate keys in key order keep `Key`.
  - **Exact.** Keys are equal only under `Key`'s derived equality: every
    byte of a name, and a private name's class location. Distinct keys
    never share a handle, even when they present the same label: a symbol
    and the string of its label, a private name and the string of its
    spelling, or private names of two classes. `get` gives back the exact
    key for output, messages and the digest (`Graph::public_step`, a new
    slot's site).
  - **Hashing.** The index maps text, so it keeps the standard hasher, as
    `src/hash.rs` requires for text keys. It is hashed once per key a
    caller names by text (`StepKey::Key`), and never for a key named by a
    record or a handle.
  - `find` interns nothing, so a lookup that must not store
    (`existing_storage`, `join_union`) returns none for a key that names
    no storage.
- **Record ids** (`graph::RecordIds`): per property and initialization
  record, its key's `KeyId`; per property, call, iteration, initialization
  and resolution record, its `Place`. Each is made at the record's first
  use (`Graph::key_id`, `Graph::place_at`, `Graph::record_place`) and read
  by index after. Records are appended and never changed (no code assigns
  a record's `key` or `location`), so an entry stays its record's.
- **Places: `Nodes`** stays the one owner of text and places (V7e). It
  gains `intern_location` (a record's place) and `push_owned` (below).

### Tables, and whether their order matters

| Table | Before | After | Iterated? | Order |
| --- | --- | --- | --- | --- |
| `Graph::storage` | `HashMap<(Id, Storage), Id>`, `Storage` holding `Key`s, SipHash | `FastMap<(Id, Storage), Id>`, `Storage` holding `KeyId`s (`Copy`), FxHash | No: `get`, `insert` and `len` only (`storage_counts`) | Not observable. Each owner's slots keep creation order in `owned` (`Graph::storage_of`), unchanged |
| `Steps::keys` (`Keys`) | step keys only, `u32` indexes | every key steps, storage and records name; `KeyId` | No: indexed by handle, and the index only looked up | Handles count in first-interning order (unit test). They now count storage and record keys too, so a key's number differs from head's. No output reads a number: `public_step` reads the key, the digest hashes public steps, and `StepParts` equality is by number, which is exact either way |
| `StepIndex` slots | FxHash of `StepParts` | the same | No | Step handles count in `parts` order, which is first-interning order, unchanged. Slot positions move with the key numbers, and no output reads them |
| `RecordIds` (new) | — | dense `Vec<Option<_>>` by record index | No: indexed only | — |
| `Nodes::texts` | — | the same table | No (handles; `compare_places` orders by text when handles differ) | `push_owned` interns a slot's new texts in `push`'s order, and `place_at` interns a record's file where `step_id` did. A boundary lookup by record place interns nothing, as `boundary_site` did |
| `Watches::owner_parts` (owner parts) | `FastMap<OwnerPartKey, u16>` of integers; states interned as `u16` | unchanged | `forget_operation` retains by predicate | Already keyed by integer ids before T30-2. Its state index (`HashMap<OwnerRead, u16>`) is probed only when a record's state changes, and `OwnerRead` holds static message text, so it keeps the standard hasher |

### Solver paths

- **Storage.** `Graph::storage` probes with an integer key: no clone, and
  no text hashed or compared. `Graph::field` and `Graph::read_field` take
  a key as the caller names it (`StepKey`: a held `&Key`, a record's key,
  or a `KeyId`). `Solver::access` passes the operation's own key as
  `StepKey::Property(property)`, wherever its exact lookup reads a field,
  and `Solver::copy_key` passes the copy read's. So those field probes and
  their steps hash no key text.
- **Text lookups that remain on the same paths.** The integer-keyed probes
  above are the storage table, the step key and the step place. Text is
  still hashed or compared here:
  - `Solver::copy_key` finds its copy read in `copy_reads`, a
    `HashMap<(usize, Key), usize>` probed with `key.clone()` (a `String`
    copy and a SipHash per copied key, `solve.rs` about line 4247);
  - `Solver::access` clones the operation's key once per exact lookup for
    its descriptor, own-data and collision probes, and `copy_key` makes the
    same probes. These are B-tree tables keyed by `Key`, which clone the
    key to build their probe and compare its text (`Graph::descriptor`,
    `has_own_data`, `collided`, `own_property`);
  - an ordinary store (`Solver::store_data`, `solve.rs` about lines
    3936–3940) passes its borrowed `&Key` both to `Graph::store_field` and
    to `field_step`. The key's text is SipHashed in `Keys` twice, once for
    the storage slot and once for the step. Head hashed it twice too
    (storage map and step keys), and cloned it for the storage probe;
  - every other caller that holds a `&Key` SipHashes it once per call in
    `Keys`, where head cloned it and SipHashed it in the storage map.

  Making these integer-keyed needs `KeyId`s in the B-tree tables, whose
  iteration order is key order, and in `copy_reads`. That is left for a
  later increment. T30-0's step 4 covers the probes that open each access,
  and `copy_reads` is in no lever yet.
- **Steps.** `step_id` takes the key's handle from `Graph::key_id` and the
  place from `Graph::place_at`:
  - a node's place is its stored `Place` (`Nodes::node_place`);
  - a record's is `RecordIds`';
  - a place given as text (`StepAt::Text`) is interned by its file, as
    before.
- **Nodes.** A new storage slot is built from its owner's `Place` and kind
  handle (`Nodes::push_owned`), not from `owned_site`'s formatted
  `Location`s. Its record is the one `push(owned_site(..))` makes:
  - the same metadata: role, key label, key kind, the owner as its kind
    and place, the key class;
  - the same place;
  - the same kind.

  The owner's kind and file texts are the handles `push` would re-intern,
  and the slot's own new texts are interned in `push`'s order.
- **Boundaries.** `boundary_at` finds a record's boundary by the record's
  place, with no text hashed after the first lookup.

Unchanged: `Key` and every table keyed by it (the B-tree tables of
definitions, descriptors and names, whose iteration order is key order),
`Property` and the other records, `StepParts`' layout (32 B, pinned), and
all public types.

### Review round 1: a key that was never interned (finding `25e077ff`)

**The defect.** Round 1's `Graph::existing_storage` looked the key's
handle up (`Keys::find`) before `data_storage` could classify the key, and
returned none when the key had never been interned. But one storage slot
exists apart from any key's spelling: an array's shared
`Storage::Elements`, which every numeric key of an array names. Head
classified the key itself (`data_storage(owner, &key)`) and found that
slot.

The review's program reaches it with nothing else naming the key. A
legacy-define (`useDefineForClassFields: false`) uninitialized declaration
`"2"?: number;` in a class whose base constructor returns `[,,42]`. The
declaration only projects storage (`Operation::Project`), so it interns
no key, and its projection (`Graph::project_property`) asks
`existing_storage` for the array receiver's `"2"`. With the release
binaries, `--sources` at the declaration gives the following (probe in a
scratch project, ES2021):
- head: the literal `42` (`app.ts:2:31`), via `elements_store`;
- round 1: no results.

`--sinks` gives head the array literal's elements (`app.ts:2:28`), and
round 1 nothing. An unrelated property that interned `"2"` would have
brought the answer back.

**The fix: one owner of the classification.** `Graph::elements_key(owner,
&Key)` decides whether a key addresses the elements of the array `owner`,
reading the key itself, never its handle:
- `data_storage` calls it on the key it is given;
- `existing_storage` calls it before it needs a handle, so an element key
  maps to `Storage::Elements` interned or not;
- only a key that names a field needs `Keys::find`, and a field exists
  only for an interned key.

**The guard order (review round 2).** Round 2 passed the key to
`elements_key` as an argument, fetched by handle from `Keys` (`self.steps.keys.get(key)`) before
the array guard ran. So every `data_storage` call, including the ordinary
non-array reads and copies of `read_field` and `copy_key`, did a key-table
index that round 1 did only for an array. The final source (round 3)
passes the key as a closure (`elements_key(owner, || key)`), which runs
only after the guard finds an array owner. So:
- `data_storage` does round 1's work, in round 1's order: the allocation
  probe, then for an array alone the key fetch and classification;
- `existing_storage` does round 1's probes in another order: the
  allocation probe and, for an array, the classification, then the handle
  lookup, skipped for an element key.

The fix stays correct, because the classification still reads the key
itself, never its handle.

**Every `Keys::find` call site**, checked for the same pattern (a lookup
that fails where head's text-keyed lookup classified the key):

| Site | Head's lookup | Now | Verdict |
| --- | --- | --- | --- |
| `Graph::existing_storage` | `data_storage(owner, &key)`, which classifies | `elements_key` first, then `find` for a field | the defect; fixed |
| `Graph::join_union` | `storage.get(&(owner, Storage::Field(key.clone())))`, no classification | `find`, then `Storage::Field(id)` | Head looks up a field slot only. A field slot is made only through `Graph::storage` with `Storage::Field(id)`, and every `id` comes from `Keys::intern`. A key `find` misses has no field slot, so head's lookup missed too |
| `Graph::union_keys` (tests only) | the same field-only lookup | the same | as `join_union` |

`Keys::find` has no other caller outside its unit test.

**Regression test.**
`uninitialized_numeric_declaration_projects_array_replacement_elements`
(`tests/value_flow_computed_members.rs`) is the review's program with
`noLib`. It asserts the final answer at the declaration in both
directions:
- `--sources`: complete, no unknowns, a `field` root, and exactly one
  result, the `literal` at 2:31 with an `elements_store` step;
- `--sinks`: complete, no unknowns, and exactly one result, the
  `elements` of the `array_literal` at 2:28.

It fails on round 1's source (`regression-before-fix.out`: no results,
`left: 0, right: 1`). It passes on round 2's source
(`regression-after-fix.out`, run alone), on head (`regression-head.out`:
the test file copied into `head-src/` for the run, and head's own restored
after), and on the final source in the complete suite `vrun-a435f5c3-68f9-4db6-8306-4ebeaf33fe13`.

### Interner test

`keys_round_trip_exactly_apart_in_first_seen_order` (`graph.rs`) interns
eleven keys interleaved with repeats:
- V7e's seven step-test keys (`x`, `y`, the string `Symbol.iterator`, the
  symbol `iterator`, the string `#x`, and `#x` in two classes);
- `X`, the empty string, and U+00E9 against `e` + U+0301.

It checks that:
- each key's handle is its first-seen position, and repeats take none;
- `get` returns the exact key;
- `find` agrees with `intern` and interns nothing;
- handles are equal exactly when keys are, including the pairs whose
  labels are equal.

**Shown to fail without each property** (`mutate-keys.py`,
`mutations.out`; the source was restored and compared after each run):

| Mutation | Fails at |
| --- | --- |
| `exact`: store each key as the text of its label | `Symbol("iterator") round-trips`: `Text("Symbol.iterator")` |
| `distinct`: keys with equal labels share a handle | the symbol `iterator` gets the string's handle (2, expected 3) |
| `order`: handles count down from `u32::MAX` (round trip and distinctness kept) | `Text("x") is numbered in first-seen order`: 4294967294, expected 0 |

## 3. Identity

**Three rounds.** The final source is round 3, and every hash, snapshot,
digest run and check below is round 3's unless it is named as earlier.
- **Round 1** is the source first reviewed.
- **Round 2** added the fix for review finding `25e077ff` and its
  regression test.
- **Round 3** restored round 1's guard order in `data_storage`
  (section 2, "The guard order").

Cost (section 4) was measured on round 1. Round 3 does round 1's work on
every hot path, and its digest runs show its instructions at round 1's
(below).

**Binaries** (`build-all.sh`; `binaries.sha256`). These are release builds
of 2026-12-12, each in its own target directory:

| Binary | sha256 | Source |
| --- | --- | --- |
| `head-tsparse` | `07f078d85118dede6bcd11e9ae504030bf991302391eb5ba4abee655e0ceaf92` | `a589cc9` (`git archive` into `head-src/`) |
| `head-digest-tsparse` | `2848f9f5c273ac329acb8e98ea9640510558cb7ee1b8fb0da22e195aaa386947` | the same, `--features solution-digest` |
| `after-tsparse` | `32a921b0b1737c295d1b36cd16ed0315c12dd5023c97848ad8d8481f9200b442` | **round 3, the final source** (`final-source/`) |
| `after-digest-tsparse` | `ad490868575eb7bedb12e0ac6ef1957ba632996a50e0463ca9b82cac5a323575` | the same, `--features solution-digest` |
| `after-r2-tsparse` | `4ed45b7286d55b703fcf80693e4e8b39ae456f3ae8f2f9cda5517703be390f67` | earlier: round 2 (`final-source-r2/`) |
| `after-digest-r2-tsparse` | `f91eaac0466054ca0df454a81b6fab754d2b6075d018e7c5287c2f20317c99bb` | earlier: round 2, `--features solution-digest` |
| `after-r1-tsparse` | `b467bed082d1788f409eacf9e7e6ecaab6c9bcd8dd85f5f66e5382aac5a9c0ed` | earlier: round 1 (`final-source-r1/`), the binary of section 4 |
| `after-digest-r1-tsparse` | `1f4d0bee7dae3ee1e7048b489c77c6ac7a7d7f36da2d44218dde931e62062545` | earlier: round 1, `--features solution-digest` |

**Source snapshots.** Each snapshot holds the tracked diff and the sha256
of every file under `src/` and `tests/`, plus `Cargo.toml` and `build.rs`
(788 files):
- `final-source/`, **round 3**: tracked diff sha256 `7ad042cd977af09a35699874514e8e0b1325a49c666a278363ccea39d45fb94c`;
- `final-source-r2/`, earlier: `b22d951cbf06ab9f2969cb4effaa8d74738e1d53a3abe79a829e729c7c49a92c`;
- `final-source-r1/`, earlier: `694bca5504f596de48e303de4ec3337d313a166b3443ee6fcadac7077ecd9e6e`.

`compose.py` verified the worktree's source and test files against
`final-source/` when it wrote this document. Round 3's checks in
`source-checks.log`:
- `2026-12-12 07:19:40 round 3 start: source and tests match final-source/ (round 3)`
- `2026-12-12 07:42:04 round 3 end: source and tests match final-source/ (round 3)`
- `2026-12-12 07:42:13 before the round-3 complete suite: source and tests match final-source/ (round 3)`
- `2026-12-12 07:57:19 before the round-3 suite (second attempt): source and tests match final-source/ (round 3)`
- `2026-12-12 08:04:37 before the round-3 oracle harness run: source and tests match final-source/ (round 3)`

Earlier rounds' checks are in the same log and in `chain.log`, with round
1's end check in `round1-end-check-and-suite.out`.

### Solution digest (`digests.sh`, `compare-digests.py`)

Each root ran once on each digest build, `--direct`, with
`TSPARSE_VALUE_FLOW_DIGEST=1`, through `profile-run.sh` (round 3:
`digests-r3.out`; runs in `runs/d-*`). Each digest line was compared in
full up to the elapsed seconds that end it, and the two runs' saved answers
(`stdout.json`) byte for byte (`compare-digests.py`).

**Every root's two lines, after solving and at the request end, are equal
on head and on round 3, and its saved answers are byte-identical**
(`digests-compare-r3.out`). The earlier rounds gave the same result
(`digests-compare-r1.out` on `runs/round1/`, `digests-compare-r2.out` on
`runs/round2/`).

The digests equal T30-1's own (its section 4). Each hash is a digest
component in full (64 bits); each answer hash is the sha256 of the saved
bytes:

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
3,353,358 steps. As in T30-1, `class-returns` ends with
18,553,813 edges and 26,824,177 entries, since its root
setup adds a view.

**Instructions of the digest runs** (`perf stat` user instructions;
`digest-instructions-r3.out`):

| Comparison | Difference per root |
| --- | --- |
| Round 3 against round 1's candidate | -0.034 to +0.058 G |
| Head's own run-to-run variation (rounds 2 and 3 against round 1) | -0.109 to +0.117 G |
| Earlier: round 2 against round 1's candidate | -0.000 to +0.187 G |
| Round 3 against head | -18.91 to -18.78 G |

On `module-const`, round 3 differs from round 1's candidate by
-0.034 G. That is within head's own
variation, as on every root, while round 2's key fetch before the array
guard read up to +0.187 G.

### Recorded answers (`recorded-answers.py`, `post-accept-corpus.sh`)

**Round 3, by direct reduction.** `recorded-answers.py` reduces each
saved digest-run answer as `post-accept-corpus.sh` reduces it, and
compares it with `.cc/temp/v7b/corpus-answers/accepted-ROOT.json`. All six
roots give their recorded answers on round 3 and on head
(`recorded-answers-r3.out`).

**Earlier: round 1's corpus run.** `after-r1-tsparse` ran against the
recorded answers, `--direct`, with `GLIBC_TUNABLES` unset
(`corpus-after.out`, whose first line names `b467bed082d1788f409eacf9e7e6ecaab6c9bcd8dd85f5f66e5382aac5a9c0ed`;
receipts `corpus-after-*`). All six gave their recorded answers. The
machine was loaded by other sessions, so wall times are not comparable:

| Root | Answer | Instructions G (user) | Peak MB |
| --- | --- | --- | --- |
| `observe-target` | complete, 3 results, 0 unknowns; same as recorded | 321.00 (304.80) | 6,512 |
| `gateway-returns` | complete, 10 results, 0 unknowns; same as recorded | 321.20 (304.85) | 6,506 |
| `predicate-mode` | partial, 0 results, 1 unknowns; same as recorded | 321.46 (304.84) | 6,509 |
| `factory-deps` | complete, 7 results, 0 unknowns; same as recorded | 321.46 (304.81) | 6,517 |
| `class-returns` | partial, 37 results, 228 unknowns; same as recorded | 321.79 (305.02) | 6,516 |
| `module-const` | partial, 36 results, 228 unknowns; same as recorded | 321.78 (305.00) | 6,536 |

T30-1 measured the same six on its final source, which is head's in
everything value flow runs: 339.51–340.11 G (323.42–323.63 G user) and
6,533–6,736 MB. All six stay within the 350 G and 7.9 GB limits.

### Token samples (`token.sh`, `token-libnorm.py`)

These are the owner's three parts:
- V4d's 4,609 tokens in two index ranges;
- V4e-1's 372 tokens;
- both directions and `--limit all`, 9,962 requests per binary.

The V4d sample's two tokens in the deleted fixture
`auto-accessors-replacement-define` read a copy restored from `d7e7067^`
for the run, removed afterwards (`post-accept-all.sh`'s method). Round 3
ran them on head and on the final candidate (`token.out`, `token-head/`,
`token-after/`); rounds 1 and 2 did the same, with the same results (`-r1`
and `-r2` names).

- **Against the accepted head's records: raw byte-identical.** Earlier
  that day, the owner ran `post-accept-all.sh` on the accepted T30-1 tree
  (`6c61a3a`, head's source), built in this worktree
  (`perf-investigation/post-t30-1-token/`, read only). Round 3's three
  files are byte-identical to it (`token-vs-accepted.out`, and
  `compose.py` compares them again):
  - `v4d-part1`: 4,610 records, sha256 `5f30961c50ee0a57983296a45ee83b5584acf94f0562f19b9867c8124a21dc3d`;
  - `v4d-part2`: 4,608 records, sha256 `edfe1d5c14f9285044f2dbe4abe2479df45743bc5a8783f598367ab12da36e55`;
  - `v4e1`: 744 records, sha256 `742cf0936241fd87cbb5b0b38c01106e449208b2b6a62c0414d46451a5fb4d0f`.

  Both sides count 0 `Internal`.
- **Against `head-tsparse`** (built in `.cc/temp/t30-2/head-src/`):
  - raw differing records: v4d-part1 14, v4d-part2 17, v4e1 0;
  - every difference is only the file name of a result in the bundled
    `lib.es2015.symbol.d.ts`. A bundled library's display name is relative
    to the configuration's directory and names the checkout the binary was
    built in. That is the effect T30-1's digest maps with `Lib` (T30-1,
    section 2).

  With each binary's own library directory replaced by one token, all
  three parts are byte-identical (`token-libnorm.out`), so no record
  differs in anything else, order included.

## 4. Cost

Measured on round 1. The receipts' `after` is `after-r1-tsparse`, which was
named `after-tsparse` while it ran (section 3).

**Machine state.** Other sessions on this machine, chiefly another
project's test suite, kept the 1-minute load at 1 to 27 and the package at
up to 100 °C through the runs, so most runs ran throttled. Following
T30-1's method (owner's ruling `3bdcb2ae`):
- the change is judged by instructions, which contention does not move,
  and by cycles where a pair's clocks match;
- wall and cycle ratios elsewhere are indicative;
- the absolute timings belong to the owner's quiet-machine checkpoint.

Each run first waited at a gate on the package temperature (below 60 °C)
and the 1-minute load (below 2.5), for at most 60 s, and logged both and
its effective clock. A first start with a 600 s gate was stopped before
its first run, because under that load each run would have waited out the
whole 600 s (`pairs.log`). Two session halts interrupted the chain, and
each interrupted run was discarded and rerun (`pairs.log`,
`service.log`).

### Direct, interleaved pairs (`pairs.sh`, `pair-tables.py`)

Head against the candidate, both with
`GLIBC_TUNABLES=glibc.malloc.hugetlb=1`, as the brief asks for comparable
direct runs. There is one pair per root, alternating which goes first,
and a second `module-const` pair in the other order. Every run went
through the owner's `profile-run.sh` (600,000 ms, 14,000 MiB,
`--limit all`), with `perf stat -p` for cycles, dTLB misses and page
faults, and `smaps_rollup` sampled every 2 s. Peak is the process's
maximum resident set (GNU `time`), in MiB.

| Run | Before: load, °C, waited | Wall s | User s | Instr G user / all | Cycles G user | Clock GHz | Peak MiB | AnonHugePages MiB | Answer sha256 (saved bytes) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` p1 head | 14.95, 86, 60 s | 77.37 | 95.61 | 323.54 / 344.63 | 256.8 | 2.69 | 6,357 | 1,924 | `f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea` |
| `observe-target` p1 after | 7.49, 98, 60 s | 53.35 | 70.85 | 304.87 / 317.01 | 226.0 | 3.19 | 6,217 | 2,172 | `f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea` |
| `gateway-returns` p2 after | 2.58, 59, 60 s | 38.67 | 48.19 | 304.89 / 315.04 | 207.3 | 4.30 | 6,235 | 2,266 | `a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4` |
| `gateway-returns` p2 head | 1.33, 68, 30 s | 42.55 | 52.67 | 323.31 / 334.08 | 216.1 | 4.10 | 6,373 | 2,062 | `a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4` |
| `predicate-mode` p3 head | 1.06, 60, 35 s | 42.89 | 52.79 | 323.42 / 333.84 | 216.4 | 4.10 | 6,419 | 2,152 | `2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751` |
| `predicate-mode` p3 after | 1.29, 66, 60 s | 39.95 | 49.86 | 304.82 / 315.16 | 207.7 | 4.17 | 6,219 | 1,950 | `2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751` |
| `factory-deps` p4 after | 4.00, 97, 60 s | 58.83 | 75.62 | 304.84 / 315.36 | 234.1 | 3.10 | 6,234 | 2,130 | `b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da` |
| `factory-deps` p4 head | 5.90, 98, 60 s | 79.34 | 99.54 | 323.47 / 334.38 | 267.9 | 2.69 | 6,360 | 2,134 | `b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da` |
| `class-returns` p5 head | 8.99, 93, 60 s | 86.43 | 105.19 | 323.75 / 334.55 | 280.2 | 2.66 | 6,390 | 2,170 | `18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41` |
| `class-returns` p5 after | 10.55, 91, 60 s | 91.36 | 113.07 | 305.10 / 316.24 | 289.5 | 2.56 | 6,245 | 2,152 | `18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41` |
| `module-const` p6 after | 12.90, 90, 60 s | 93.14 | 115.81 | 305.06 / 316.09 | 289.4 | 2.50 | 6,243 | 2,224 | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |
| `module-const` p6 head | 12.44, 89, 60 s | 99.17 | 125.22 | 323.61 / 334.77 | 299.6 | 2.39 | 6,343 | 2,118 | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |
| `module-const` p7 head | 9.98, 95, 60 s | 76.73 | 98.06 | 323.55 / 334.30 | 259.1 | 2.64 | 6,389 | 2,470 | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |
| `module-const` p7 after | 4.95, 64, 60 s | 39.37 | 48.82 | 304.92 / 314.92 | 205.7 | 4.21 | 6,194 | 2,202 | `6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea` |

| Pair | Order | User instr after − head G (ratio) | User cycles ratio | Wall ratio | User s ratio | Peak after − head MiB | Clock head / after GHz |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` p1 | head → after | -18.67 (0.9423) | 0.880 | 0.690 | 0.741 | -140 | 2.69 / 3.19 |
| `gateway-returns` p2 | after → head | -18.42 (0.9430) | 0.959 | 0.909 | 0.915 | -138 | 4.10 / 4.30 |
| `predicate-mode` p3 | head → after | -18.60 (0.9425) | 0.960 | 0.931 | 0.944 | -200 | 4.10 / 4.17 |
| `factory-deps` p4 | after → head | -18.63 (0.9424) | 0.874 | 0.741 | 0.760 | -126 | 2.69 / 3.10 |
| `class-returns` p5 | head → after | -18.65 (0.9424) | 1.033 | 1.057 | 1.075 | -145 | 2.66 / 2.56 |
| `module-const` p6 | after → head | -18.55 (0.9427) | 0.966 | 0.939 | 0.925 | -100 | 2.39 / 2.50 |
| `module-const` p7 | head → after | -18.64 (0.9424) | 0.794 | 0.513 | 0.498 | -195 | 2.64 / 4.21 |

Result:
- **Instructions fall on every root.** User instructions fall from
  323.31–323.75 G to 304.82–305.10 G, by 18.42–18.67 G in every pair
  (ratio 0.942–0.943). On `module-const` they fall by 18.55 and 18.64 G
  in its two pairs, one in each order. All instructions, kernel included,
  fall from 333.84–344.63 G to 314.92–317.01 G.
- **Peak RSS falls** from 6,343–6,419 MiB to 6,194–6,245 MiB, by 100–200
  MiB per pair; on `module-const`, by 100 and 195 MiB. The storage table
  no longer holds a copy of each key, and its entries are integers. The
  stop line (a rise of more than 300 MB) is far off.
- **Cycles where the clocks match.** In the two pairs run at low load
  with clocks within 2 to 5% (`gateway-returns`, 4.10 / 4.30 GHz, and
  `predicate-mode`, 4.10 / 4.17 GHz):
  - user cycles fall to 0.959 and 0.960 of head's (216.1 to 207.3 G, and
    216.4 to 207.7 G);
  - wall time falls from 42.55 to 38.67 s and from 42.89 to 39.95 s (0.909
    and 0.931). The 0.909 is partly the 5% higher clock.

  That is about half the instruction ratio. Most of the removed work was
  hashing and copying, while the step index's probes, which stay
  memory-bound, remain.
- **The other pairs** ran at 2.4 to 3.2 GHz under load 4 to 15:
  - their cycle ratios run from 0.794 to 1.033 and their wall ratios from
    0.513 to 1.057, following the clocks;
  - `class-returns`, at 2.66 / 2.56 GHz and load 9 / 10.5, is the one pair
    whose candidate took more cycles (1.033);
  - none of them is a timing result.
- **Answers.** Within each pair the saved answers (`stdout.json`) are
  byte-identical, 7 of 7 (`pair-tables.py`, compared in full), and each is
  its root's recorded answer (T30-1's table).
- **Huge pages.** Every run had `THP_enabled: 1` in every sample, with
  1,924–2,470 MiB on 2 MB pages.

### Warm service, interleaved (`service-pairs.sh`, `service-resume.sh`, `service-tables.py`)

T30-1's procedure, unchanged:
- head's and the candidate's services ran side by side, each in its own
  private service directory with an idle time of 14,400 s;
- each was started by a client as Command Center starts processes (THP
  disabled, `GLIBC_TUNABLES` unset). Both builds carry T30-1, so both
  clients gave their services `glibc.malloc.hugetlb=1`, and both services
  ran with `THP_enabled: 1`;
- each root ran twice per service without `--direct`, the two services
  alternating which goes first;
- per request, the service's counters (`perf stat -p`), and RSS and
  `AnonHugePages` 5–30 s after the answer.

Two session halts stopped the client script, while the services stayed
up and warm:
- the first came during `module-const` r1 on the candidate, whose answer
  was never logged;
- the second came after `class-returns` r2.

`service-resume.sh` took the running services' pids, skipped every
request `service.log` had logged, and ran the rest in the same order.
After the last request, it read each service's peak and stopped both.

| Service | Load (cold `--type`) | Settled after load | Warm `--type`, median of 20 | Peak (VmHWM) |
| --- | --- | --- | --- | --- |
| head | 6.30 s | 2,034 MiB | 132.6 ms | 6,979,124 kB (6,815 MiB) |
| candidate (round 1) | 6.44 s | 2,033 MiB | 122.5 ms | 6,795,680 kB (6,636 MiB) |

| Request | Gate (waited, °C, load) | Wall s | User s | Instr G user / kernel | Cycles G user | Clock GHz | Settled RSS MiB 5–30 s | AnonHugePages MiB at 30 s | Answer |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` r1 head | 5 s, 61, 0.99 | 35.51 | 39.70 | 245.2 / 5.94 | 172.1 | 4.34 | 2,097–2,097 | 258 | same as recorded |
| `observe-target` r1 after | 15 s, 59, 1.05 | 32.61 | 36.88 | 226.5 / 5.52 | 161.2 | 4.37 | 2,116–2,122 | 42 | same as recorded |
| `gateway-returns` r1 after | 40 s, 60, 2.07 | 32.56 | 36.98 | 226.7 / 4.78 | 159.0 | 4.30 | 2,165–2,169 | 48 | same as recorded |
| `gateway-returns` r1 head | 60 s, 100, 1.99 | 39.20 | 43.84 | 245.4 / 5.14 | 173.8 | 3.96 | 2,148–2,148 | 266 | same as recorded |
| `predicate-mode` r1 head | 60 s, 59, 1.54 | 42.18 | 47.85 | 245.4 / 5.14 | 184.6 | 3.86 | 2,138–2,148 | 276 | same as recorded |
| `predicate-mode` r1 after | 60 s, 72, 2.05 | 39.72 | 44.58 | 226.7 / 4.82 | 172.5 | 3.87 | 2,143–2,143 | 262 | same as recorded |
| `factory-deps` r1 after | 60 s, 100, 2.99 | 37.05 | 42.09 | 226.8 / 4.74 | 168.1 | 3.99 | 2,165–2,171 | 268 | same as recorded |
| `factory-deps` r1 head | 60 s, 64, 1.71 | 37.69 | 42.19 | 245.4 / 4.93 | 176.9 | 4.19 | 2,152–2,152 | 266 | same as recorded |
| `class-returns` r1 head | 55 s, 59, 1.21 | 41.71 | 46.15 | 245.5 / 5.03 | 183.4 | 3.98 | 2,151–2,151 | 266 | same as recorded |
| `class-returns` r1 after | 60 s, 100, 5.63 | 62.12 | 69.47 | 226.9 / 8.27 | 194.8 | 2.80 | 2,173–2,173 | 262 | same as recorded |
| `module-const` r1 after | 60 s, 83, 8.97 | 71.89 | 81.71 | 226.9 / 7.67 | 213.5 | 2.61 | 2,204–2,208 | 270 | same as recorded |
| `module-const` r1 head | 60 s, 84, 11.09 | 86.22 | 97.42 | 245.7 / 7.40 | 241.4 | 2.48 | 2,172–2,172 | 266 | same as recorded |
| `observe-target` r2 after | 60 s, 84, 12.28 | 76.73 | 87.53 | 226.7 / 7.16 | 217.3 | 2.48 | 2,203–2,203 | 262 | same as recorded |
| `observe-target` r2 head | 60 s, 84, 12.31 | 87.09 | 97.98 | 245.4 / 6.72 | 242.4 | 2.47 | 2,176–2,176 | 266 | same as recorded |
| `gateway-returns` r2 head | 60 s, 95, 9.58 | 60.35 | 68.81 | 245.4 / 5.24 | 196.1 | 2.85 | 2,202–2,202 | 266 | same as recorded |
| `gateway-returns` r2 after | 60 s, 58, 2.88 | 32.45 | 36.93 | 226.7 / 4.71 | 159.9 | 4.33 | 2,203–2,205 | 264 | same as recorded |
| `predicate-mode` r2 after | 5 s, 57, 1.33 | 33.63 | 38.00 | 226.7 / 4.73 | 163.0 | 4.29 | 2,196–2,196 | 262 | same as recorded |
| `predicate-mode` r2 head | 60 s, 61, 2.75 | 44.21 | 49.58 | 245.4 / 5.02 | 185.7 | 3.75 | 2,218–2,218 | 266 | same as recorded |
| `factory-deps` r2 head | 60 s, 100, 5.36 | 60.40 | 69.09 | 245.4 / 5.18 | 191.6 | 2.77 | 2,222–2,224 | 268 | same as recorded |
| `factory-deps` r2 after | 60 s, 97, 7.25 | 55.14 | 64.13 | 226.7 / 4.99 | 184.6 | 2.88 | 2,192–2,196 | 268 | same as recorded |
| `class-returns` r2 after | 60 s, 85, 8.28 | 71.15 | 82.23 | 226.9 / 5.20 | 212.7 | 2.59 | 2,198–2,200 | 264 | same as recorded |
| `class-returns` r2 head | 60 s, 91, 12.42 | 86.06 | 96.49 | 245.5 / 5.47 | 245.2 | 2.54 | 2,247–2,255 | 276 | same as recorded |
| `module-const` r2 head | 60 s, 85, 11.39 | 80.67 | 92.34 | 245.5 / 5.42 | 233.9 | 2.53 | 2,249–2,251 | 270 | same as recorded |
| `module-const` r2 after | 60 s, 85, 7.34 | 54.71 | 63.12 | 226.9 / 4.97 | 183.6 | 2.91 | 2,207–2,211 | 268 | same as recorded |

| Pair | User instr after − head G (ratio) | User cycles ratio | Wall ratio | Clock head / after GHz |
| --- | --- | --- | --- | --- |
| `observe-target` r1 | -18.70 (0.9237) | 0.937 | 0.918 | 4.34 / 4.37 |
| `observe-target` r2 | -18.73 (0.9237) | 0.897 | 0.881 | 2.47 / 2.48 |
| `gateway-returns` r1 | -18.70 (0.9238) | 0.915 | 0.831 | 3.96 / 4.30 |
| `gateway-returns` r2 | -18.74 (0.9236) | 0.815 | 0.538 | 2.85 / 4.33 |
| `predicate-mode` r1 | -18.66 (0.9239) | 0.934 | 0.942 | 3.86 / 3.87 |
| `predicate-mode` r2 | -18.67 (0.9239) | 0.878 | 0.761 | 3.75 / 4.29 |
| `factory-deps` r1 | -18.59 (0.9242) | 0.950 | 0.983 | 4.19 / 3.99 |
| `factory-deps` r2 | -18.69 (0.9238) | 0.963 | 0.913 | 2.77 / 2.88 |
| `class-returns` r1 | -18.66 (0.9240) | 1.062 | 1.489 | 3.98 / 2.80 |
| `class-returns` r2 | -18.68 (0.9239) | 0.867 | 0.827 | 2.54 / 2.59 |
| `module-const` r1 | -18.80 (0.9235) | 0.884 | 0.834 | 2.48 / 2.61 |
| `module-const` r2 | -18.67 (0.9240) | 0.785 | 0.678 | 2.53 / 2.91 |

Result:
- **User instructions** per warm request fall from 245.2–245.7 G to
  226.5–226.9 G, by 18.59–18.80 G in every pair (ratio 0.924). On
  `module-const` they fall by 18.80 and 18.67 G. That is the same
  absolute saving as the direct runs, since the service skips the load.
- **Cycles and wall where the clocks match.** Two pairs ran at load
  near 1 with clocks within 1%:
  - `observe-target` r1, at 4.34 / 4.37 GHz: user cycles 0.937, wall
    35.51 → 32.61 s (0.918);
  - `predicate-mode` r1, at 3.86 / 3.87 GHz: user cycles 0.934, wall
    42.18 → 39.72 s (0.942).

  `factory-deps` r1 (4.19 / 3.99 GHz, the candidate at the lower clock)
  gives 0.950 and 0.983.
- **The other nine pairs** ran under load 2 to 12, at 2.5 to 4.3 GHz with
  the two sides' clocks apart. Their cycle ratios run from 0.785 to 1.062,
  and their wall ratios follow the clocks; none of them is a timing
  result. The one pair whose candidate took more cycles, `class-returns`
  r1 (1.062), ran its candidate at load 5.6 and 100 °C, at 2.80 GHz
  against head's 3.98.
- **Memory:**
  - settled RSS 5–30 s after each answer is 2,097–2,255 MiB on head and
    2,116–2,211 MiB on the candidate, both under the settled gate of
    5,071,266,816 bytes;
  - the services' peaks (VmHWM) are 6,979,124 and 6,795,680 kB, which is
    6,815 and 6,636 MiB: 179 MiB lower on the candidate.
- **Answers.** All 24 are as recorded. Within each of the 12 pairs, the
  saved answers are byte-identical (`service-tables.py`, compared in full).
- **Huge pages.** Both services hold 258–276 MiB on huge pages 30 s after
  each answer. The exceptions are the candidate's first two requests (42
  and 48 MiB), while its heap was still being assembled, as T30-1 saw on
  a first request.
- **Wall (indicative).**
  - All 24 requests: head 35.51–87.09 s (mean 58.44), candidate
    32.45–76.73 s (mean 49.98).
  - The three requests whose gate load was below 1.6, at 4.3–4.4 GHz:
    - head's `observe-target` r1, 35.51 s (gate load 0.99);
    - the candidate's `observe-target` r1, 32.61 s (1.05);
    - the candidate's `predicate-mode` r2, 33.63 s (1.33).

    The candidate's `gateway-returns` r2, 32.45 s at 4.33 GHz, started at
    load 2.88 and ended at 1.44 (`service.log`).
  - T30-1 measured head's warm requests at 34.79–35.54 s in a quiet spell.
    The quiet-machine checkpoint decides the absolute figure.

## 5. Verdict

- **Identity**, on the final source (round 3):
  - the solution digests are equal on all six roots, after solving and at
    the request end, and equal to T30-1's;
  - the saved answers are byte-identical to head's, and reduce to the
    recorded answers;
  - the token samples are byte-identical to the accepted head's records.
- **The review's defect**, a numeric key never interned losing an array's
  elements during declaration projection, is fixed at the owner of the
  classification (`Graph::elements_key`). The regression test fails on
  round 1 and passes on head and on the final source. Round 3 keeps round
  1's guard order, so non-array reads and copies skip the key fetch.
- **Instructions** (round 1's candidate, section 4; round 3 matches it
  within head's run-to-run variation) fall by about 18.6 G per request on
  every root:
  - 5.8% direct, from 323.3–323.8 G to 304.8–305.1 G (user);
  - 7.6% in the warm service, from 245.2–245.7 G to 226.5–226.9 G.

  On `module-const` they fall by 18.55–18.80 G across its four pairs.
- **Cycles** fall 4% direct and 6–7% warm where the clocks match. Wall
  time follows: −2.9 to −3.9 s direct at 4.1–4.3 GHz, and −2.5 to −2.9 s
  warm at 3.9–4.4 GHz.
  - T30-0 estimated 3–5 s for this lever, within a 6.26 s path. Much of
    the path remains: the memory-bound step index, and the text lookups
    section 2 lists (the `Key`-keyed B-tree probes, `copy_reads`, and keys
    interned from a held `&Key`).
  - The absolute figures belong to the owner's quiet-machine checkpoint.
- **Memory** falls: peak by 100–200 MiB per direct pair and 179 MiB in the
  service, and settled RSS is unchanged.

## 6. Checks

**On the final source (round 3)**, one at a time, after `final-source/`
was verified:
- format `vrun-e9ea099c-ff6b-480d-85ed-d3b0670bb077` and lint `vrun-11e4797f-bd4d-4251-b52d-f811789de87c`: passed;
- the complete Rust suite, `cctl validate run test --scope full`,
  `vrun-a435f5c3-68f9-4db6-8306-4ebeaf33fe13`: passed (`suite-final.out`). It includes every
  `tests/value_flow_*.rs` target, the library's value-flow tests and the
  regression test. Its report:

  ```
  rust tests: passed, 3 skipped on this platform:
  SKIP folded_case_extensions_follow_the_file_system_case_policy: the file system is case-sensitive, so `.TSX` is unsupported input
  SKIP declaration_files_are_named_by_their_exact_spelling: case-sensitive file system
  SKIP input_extensions_follow_the_file_system_case_policy: case-sensitive file system
  ```
- the oracle harness file, `cctl validate run harness-test --
  tools/value-flow-oracle.test.mjs`, `vrun-228d6599-a4fd-47cb-b8b6-3c635f0b6dc5`: `harness tests: 37 total, 37 executed, 37 passed, 0 skipped on Node v24.16.0`
  (`harness-final.out`).

**Earlier runs**, on earlier sources, not checks of the final source
(`validations.out`):

| Round | Check | Run | State |
| --- | --- | --- | --- |
| round 1 | format | `vrun-8f130599-e3ec-4e78-8949-02cf071fdece` | passed |
| round 1 | lint | `vrun-297ac94f-9651-4dc2-9379-f7367b2c6c8a` | passed |
| round 1 | harness-test | `vrun-b1d1f466-5f96-40e6-84cb-2c2fa734ee93` | passed |
| round 1 | test | `vrun-d4f9ea4b-439f-4554-81da-10f9a6738f34` | passed |
| round 2 | format | `vrun-d2e1cac2-9cda-4a6f-8a1a-7a5c380949ab` | passed |
| round 2 | lint | `vrun-45d0ee54-bf70-4504-8a41-aa872cf4338e` | passed |
| round 2 | test | `vrun-fd30ced7-2e8b-4eec-810d-2dc8fccc95fa` | cancelled (no exit code: the client stopped waiting, as its turn ended) |
| round 3, first attempt | test | `vrun-10047997-7a54-4e08-8fc4-dc53f0e13e72` | cancelled (no exit code: the client stopped waiting, as its turn ended) |

Nothing is committed, both measurement services are stopped, nothing is
left running, and `.cc/temp/t30-2/target` is deleted.

## 7. Receipts

Under `.cc/temp/t30-2/`. `check-evidence.py` checks that every hash, path
and run id this document cites exists in them (`check-evidence.out`).
- **Composition:** `compose.py` writes this document from
  `evidence-template.md` and the receipts, and writes the plan entry.
- **Scripts:**
  - `build-all.sh`, `chain.sh`, `chain-r2.sh`, `chain-r3.sh`, `digests.sh`
    and `compare-digests.py`;
  - `recorded-answers.py`, `token.sh`, `token-libnorm.py`;
  - `pairs.sh` and `pair-tables.py`;
  - `service-pairs.sh`, `service-resume.sh` and `service-tables.py`;
  - `l2-breakdown.py` and `mutate-keys.py`.
- **Round 3, the final source:**
  - `binaries.sha256`, `final-source/`, `source-checks.log`,
    `chain-r3.log` and `build-r3.out`;
  - `digests-r3.out`, `digests-compare-r3.out`, runs `runs/d-*`, and
    `digest-instructions-r3.out`;
  - `recorded-answers-r3.out`;
  - `token.out`, `token-libnorm.out`, `token-vs-accepted.out`,
    `token-head/` and `token-after/`;
  - `suite-final.out`, `harness-final.out` and `validations.out`.
- **Earlier rounds:**
  - round 2: `final-source-r2/`, `chain-r2.log`, `digests-r2.out`,
    `digests-compare-r2.out`, `runs/round2/`, `digest-instructions-r2.out`,
    `token-r2.out`, `token-head-r2/`, `token-after-r2/`,
    `token-libnorm-r2.out`, `token-vs-accepted-r2.out`,
    `regression-after-fix.out`, and `suite-r2.out` (the cancelled
    `vrun-fd30ced7`);
  - round 3's first suite attempt: `suite-r3-cancelled.out` (the cancelled
    `vrun-10047997`);
  - round 1: `final-source-r1/`, `chain.log`, `digests-r1.out`,
    `digests-compare-r1.out`, `runs/round1/`, `token-r1.out`,
    `token-head-r1/`, `token-after-r1/`, `token-libnorm-r1.out`,
    `token-vs-accepted-r1.out`, `corpus-after.out`,
    `corpus-after-costs.out`, `corpus-after-*`,
    `round1-end-check-and-suite.out`, `regression-before-fix.out`,
    `regression-head.out` and `mutations.out`;
  - round 1's cost: `pairs.log`, `pair-tables.out`, `service.log`,
    `service-tables.out`, and `runs/p-*` and `runs/svc-*`.
