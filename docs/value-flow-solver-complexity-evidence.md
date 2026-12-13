# Value-flow solver complexity: three watch defects (2026-11-10)

Step 1 of the charter decision "Capability F Part V: sequencing past the C-V0
gate (approved 2026-11-10)". Three accidental-complexity defects in
`src/project/semantic/value_flow/solve.rs` are corrected with unchanged
answers. The 30 s and 2 GiB limits are judged at V7; nothing here is a gate
measurement or a claim about them.

## What changed

- **One owner for lookup watches.** `solve/watches.rs` (`Watches`) now holds
  the watch tables, their indexes, the looked-up set and the decision "which
  lookups does this public change replay". The solver calls it at four
  sites: `first` (was `looked_up.insert` in `access`), `watch` (was the
  `dynamic_lookups` insert in `access` and its duplicate in `dynamic_access`,
  and the `exact_lookups` inserts in `access` and `private_access`), `replay`
  (the `public_changes` branch of `propagate`) and `forget`
  (`replay_property`). No caller updates two structures.
- **Defect 1, exact-lookup scan.** Exact watchers are kept per owner and then
  per name. A change without a name iterates only its owner's names. It used
  to iterate every `(owner, name)` entry of every owner.
- **Defect 3, retain scan.** `forget` uses a per-operation index of looked-up
  `(receiver, origin)` pairs. The index covers runtime-key operations, the only
  callers of `replay_property`. `first` and `replay` keep it exact. A debug
  assertion and a full `retain` fallback cover any other caller. Under the
  current callers the index is empty whenever `forget` runs, and the old
  `retain` removed nothing either. Before its key is ready, an operation
  records no lookup. A resolved operation records its lookups under its exact
  child. A widened operation never changes again. `finish_keys` forgets only
  operations with an empty key, receiver or lookup base. The index therefore
  duplicates the looked-up pairs of widened operations for a forget that
  finds nothing. It is kept so that `forget` stays exact if a caller changes.
  Its memory should be weighed before V7; it is not attributed in the
  footprint numbers below.
- **Defect 2, untargeted replay.** At each access on an allocation, the solver
  records what that lookup reads: `Reads::Any` (no key), `Reads::Name(k)`, or
  `Reads::NameAndReceiver(k)` (an exact-key store whose receiver is not the
  allocation). A change without a name still replays every watcher. A change
  of name `k` replays `Any` and `NameAndReceiver` watchers, every watcher of
  `k`, and the public-name watchers of each name in the owner's *redefined*
  set. Only `Name` watchers of other public names are skipped.
- **Graph change log.** In `graph.rs`, the four producers of own-property
  state changes now push their public change through private
  `Graph::redefine`: `store_field`, `record_own_definition`,
  `install_definition` and `define_auto_key`. `redefine` also records the
  name in `redefined`. `Graph::storage` (slot creation) still pushes directly
  and records nothing. `public_changes` is now private. The only consumer is
  `Graph::next_public_change`, which pops a change together with its owner's
  `redefined` names, so the pop and the take cannot separate. `define_key`'s
  `data_definitions` insert moved into `install_definition`, next to its
  `redefine` (`authored` data definitions only; intrinsics never inserted).
  Nothing between the old and new positions reads `data_definitions`, so the
  change is behavior-preserving. Every own-state mutation now sits next to the
  `redefine` that reports it.

## Dependency argument for defect 2

The pre-change replay for `(owner, Some(k'))` was `dynamic_lookups[owner] ∪
exact_lookups[(owner, k')]`. `access` registered every non-private lookup on an
allocation in `dynamic_lookups` and every exact-key one also in
`exact_lookups`; no path returns between the two registrations. The new replay
differs only by omitting a `Name(k)` watcher `(p, r)` with public `k ≠ k'`
whose name is not in `redefined`. Such a lookup is `access(p, r, owner)` for a
resolved exact property on an allocation. It is a load, or a store whose
receiver is the allocation. Every state it reads is in one of these groups:

- **Fixed before its first run.** These are the operation, allocation kind,
  `nullish_origins`, `optional_evaluations`, `primitive_read`'s inputs,
  `regexp_member` and `prototype_of(owner)`. `prototype_of` is fixed early:
  facts create the links of derived classes and their prototypes, and
  `dispatch` creates an instance's links before `include(instance, instance)`.
  The member-operation, private, unknown-origin and runtime-key-not-ready
  branches never register such a watcher.
- **Owner state for `k`, or the owner's arbitrary-key descriptor.** These are
  `defined`, `has_own_data` and `data_definitions`, `descriptor(owner, k)`,
  `unknown_descriptor(owner)` and `member`. For a receiver equal to the owner,
  `store_data`'s receiver reads are in this group too. Each one changes only
  in `store_field`, `record_own_definition`, `install_definition` (for
  `define_key` and `define_intrinsic`) or `define_auto_key`, and each of
  those calls `redefine(owner, k or None)` right after the mutation.
- **Watched by another owner.** Values of the owner's prototype links are
  watched by `Solver::prototypes`. Uninitialized backing is watched by
  `pending_backing`, which replays as soon as it is initialized.
- **Idempotent writes.** These are the dedup sets `implicit`,
  `special_writes`, `pending_writes`, `conversion_requests` and `looked_up`,
  the `terminus`, `computed` and `deferred` caches, `storage` slots,
  `Graph::transfer`'s parallel-edge check, and `include`'s value set.

Public changes are processed only when the lookup and pending queues are empty.
So when a skipped watcher's name and the arbitrary-key descriptor are not in
`redefined`, neither changed since the watcher's last replay. Every candidate
of its links has also already been pushed and run. Running it again would add
no node, edge, value, effect or queue work. Its prototype-candidate pushes fail
`first` at once.

`redefined` also keeps the schedule. Without it, a watcher whose own name
changed would stop running in an earlier change's replay. That happens when the
change is still queued behind another change of the same owner. The watcher
would run only at its own change. The solver has order-sensitive decisions,
such as empty-envelope checks and singleton key resolution, so such a delay
could change answers. With `redefined`, every run that would have done work
happens at its old position in the same replay batch.

Within a batch, a run can change owner state only for its own name, through
`store_data` on a receiver equal to the owner. Name-`k` watchers run only when
`k` is the changed name or is in `redefined`, so all of them are already in
the batch. Arbitrary-key children of `dynamic_access` add a store only when
`own_data` is already set, or reach only elements and conversions.

`NameAndReceiver` is kept on every change. `store_data` reads the actual
receiver's descriptor and definition of `k`. Super stores and arbitrary-key
children reach a receiver that has no own lookup `(p, r, r)` to replay on
`(r, k)`. For them, replay on every change of the allocation is the only
refresh.

## Scaling tests

The tests in `solve.rs` generate noLib inputs at sizes 64, 128 and 256. The
generated programs have no external calls or unsupported forms, and the tests
assert that solving creates no effect and no boundary. Each test reads the
test-only `Watches::counts` and fails if any doubling multiplies the count by
more than 2.25. All three were written first and failed on the pre-change
solver, with the counter added at the old scan sites. Registered red/green
receipts, both on the library root `src/lib.rs` through `cctl validate run
test`:

- **Red, `vrun-d5442847`.** The tree is the verified pre-change `solve.rs` and
  `graph.rs`, plus only the test-only counters at the old scan sites, the
  `solve_with` split and the three tests. That tree is
  `.cc/temp/solver-complexity/red-solve.rs`; its only removed line is
  `Ok(())`. It failed exactly the three scaling tests, each on its growth
  assertion with the counts below; 241 passed, 1 ignored. Output:
  `red-vrun-d5442847-output.txt`.
- **Green, `vrun-d6d71091`.** The current implementation passed with zero
  skipped. The test bodies differ from the red tree only in the path to the
  counters.

Before writing these, the red/green loop was run with
`cargo test --lib value_flow::solve` outside the registered runner. Those
runs gave the same counts.

| Test | Shape | Count | Before | After |
| --- | --- | --- | --- | --- |
| `an_unknown_key_change_finds_its_owners_exact_watchers_in_linear_work` | n objects, each with an exact read and a dynamic read | name tables visited | 4096 / 16384 / 65536 | 320 / 640 / 1280 |
| `a_new_field_replays_only_watchers_that_can_observe_it_in_linear_work` | one object, n stores and n reads | lookups replayed | 16512 / 65792 / 262656 | 510 / 1022 / 2046 |
| `resolving_a_runtime_key_forgets_its_lookups_in_linear_work` | n element reads with function-returned keys | looked-up entries examined (+1 per forget) | 2016 / 8128 / 32640 | 64 / 128 / 256 |

`watches.rs` adds two unit tests. They pin the replay set for no-name, public,
private, redefined-name and redefined-descriptor changes, the looked-up state
each replay leaves, and the forget index.

## Receipts

- **Baseline.** The pre-change bytes are untracked. They are bound by
  `.cc/temp/solver-complexity/baseline-inputs.sha256`: 408 inputs, file
  SHA-256 `ece709b6…bf5b`. The debug binary built from them is
  `baseline-tsparse`, SHA-256 `d880375f…08a4`. A release build from the same
  bytes was already current, with SHA-256 `317ced09…91e`, the same as
  `.cc/temp/c-v0p/tsparse` (`vrun-daf6b0f5`). Reconstructed pre-change
  `solve.rs` and `graph.rs` match the manifest and are in `pre/`.
- **Comparison.** `value-flow-solver-comparison.test.mjs` is the C-V0o
  comparator rebound to this baseline, with an added test. That test covers
  the 30 `fixtures/value-flow` families the C-V0m set omits, every source
  row, in both directions. Among them are accessors, all auto-accessor
  variants, class initializers, object-super, construction and function
  objects. Against final debug binary `45abd218…6797`, all 1,350 requests
  were identical in complete stdout, stderr, exit status and signal: 818 in
  the original set and 532 in the extension, of which 49 exit 1. Raw log:
  `differential-1794350059658.jsonl`, SHA-256 `61d83895…2530`. Summaries:
  `differential-summary-1794350059658.json` and
  `differential-extension-1794350059658.json`. The first round's 818-request
  pass against `5f2a6e44…becc` is superseded.
- **Registered checks on the final code, all passed with zero skips.**
  - Library root `src/lib.rs`: `vrun-d6d71091`.
  - 33 non-CLI `tests/value_flow_*.rs` roots: `vrun-a3396a93`.
  - `tests/value_flow_cli.rs`, run alone: `vrun-64cd7c6e`.
  - Harness files `tools/value-flow-oracle.test.mjs` and
    `tools/value-flow-scoped-boundaries.test.mjs`, 31 of 31: `vrun-46c2f22c`.
  - Format: `vrun-4208ae9f`.
  - Lint: `vrun-4da8dc8e`.
  - Release build: `vrun-13b17547`, binary `7aad2001…11ef`.

  First-round receipts were run before the `next_public_change` pairing and
  the `data_definitions` move. They passed too and are superseded:
  `vrun-1170b5f3`, `vrun-915a5e35`, `vrun-e2760e90`, `vrun-989ac218`,
  `vrun-5b14c332`, `vrun-8f050f73` and `vrun-69f370bb`.

## Known issue, not fixed here: run-to-run output variation

Both the baseline and the changed binary give one of two outputs on identical
runs of `.cc/temp/solver-complexity/variation/`. The source is:

```ts
class A {}
let kw = "name";
kw = "length";
const v2 = {tag: "v2"};
(A as any)[kw] = v2;
```

The request is `--value-flow --direct --json --project tsconfig.json --name v2
--sinks`. Six runs of each binary gave the same two output hashes,
`0ebcd036…` and `1fc95f76…`. The reported `coverage.unknowns[].message`
values differ, around the deferred special writes of a widened key on a class.
Byte comparison in later increments can fail falsely on such inputs. None of
the compared fixtures or corpus roots showed it. For the owner.

## Corpus diagnostic

The runs used `.cc/temp/perf-investigation/profile-run.sh` with a 600000 ms
deadline, 9400 MiB of memory and no sampling, on the frozen corpus. The
desktop was under load. These are diagnostics, not measurements against the
limits. Solve time was not observed, because the shipped binary has no phase
probes.

| Root | Binary | Exit | Wall | Peak footprint | Answer |
| --- | --- | --- | --- | --- | --- |
| `observe-target` | c-v0p (earlier on 2026-11-10) | 1 | 427.4 s | 8,450,994,176 B | 486,597,565 B, `cd531851…59be4` |
| `observe-target` | changed, round 1 | 1 | 69.4 s | 8,520,183,808 B | byte-identical (`cmp`) |
| `class-returns` | c-v0p (this step) | 1 | 293.0 s | 8,409,640,960 B | 486,610,155 B, `2208081d…afa3` |
| `class-returns` | changed, round 1 | 1 | 98.1 s | 8,470,360,064 B | byte-identical (`cmp`) |
| `observe-target` | final `7aad2001` | 1 | 68.9 s | 8,537,333,760 B | byte-identical (`cmp`) |
| `class-returns` | final `7aad2001` | 1 | 72.8 s | 8,498,597,888 B | SHA-256 equal to the baseline answer |

The round-1 rows used release `5d36d0ef`, built before the
`next_public_change` pairing. The baseline `class-returns` copy had been
deleted before the final run, so that answer was compared by SHA-256 against
the recorded baseline hash. Stderr, excluding `/usr/bin/time` statistics, was
identical for both roots in both rounds. Peak footprint rose 61 to 89 MB
against the baselines, in noisy single runs; this is not attributed. The
answer copies were deleted after comparison. Run logs are under
`.cc/temp/perf-investigation/solver-complexity-*`. The footprint is unchanged
in scale. `Solver::boundary_consumers`, `Graph::include`'s boundary scan, the
global envelope, fact collection, representation and answer size remain out
of scope.
