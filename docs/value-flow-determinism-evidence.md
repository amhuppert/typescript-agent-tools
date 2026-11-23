# Value-flow determinism: answers independent of hash order (2026-11-10)

A Part V increment after the
[solver complexity correction](value-flow-solver-complexity-evidence.md). The
design requires a deterministic solution and byte-identical direct and service
answers (`docs/flow-design.md` Part V, "Algorithm, resources and failure
semantics" and "Interface"). Nothing here is a gate measurement or a claim about
the 30 s or 2 GiB limits.

## Cause

The input is in `.cc/temp/solver-complexity/variation/`, and
`tests/value_flow_determinism.rs` repeats it:

```ts
class A {}
let kw = "name";
kw = "length";
const v2 = {tag: "v2"};
(A as any)[kw] = v2;
```

The request is `--value-flow --json --name v2 --sinks`. The widened key makes
three exact children of the store: property 2 (`length`), 3 (`name`) and 4
(`prototype`). All three are deferred special writes on class `A`.
`Solver::access` records them in `pending_writes`, which was a `HashSet`.
`Solver::finish_descriptors` iterated it and created one effect per entry, so the
effect node IDs followed hash order. A temporary probe printed the order on six
runs. Three runs created `length` as node 39 and `prototype` as node 40. The
other three created `prototype` as node 39 and `length` as node 40. `name` was
node 41 every time. All three effects have the same location and reason.
`Graph::compare_sites` breaks the tie by node ID, so the search reaches the
lowest ID first. `search.rs` sorts unknowns stably by location and reason and
keeps the first of each pair. The kept message was therefore either the
function name/length message or the prototype message. Before the fix, 81 of
300 runs of the baseline binary in separate processes gave the minority answer.
In one process, 22 of 64 and 16 of 64 requests did (red receipts below). Each
`HashSet` instance draws new keys.

## Fix

Only the order of work changed. The search and the messages did not.

- `Solver::pending_writes` and `pending_private` are `BTreeSet<(usize, Id)>`.
  `pending_backing` is a `BTreeMap`. `finish_descriptors` creates effects in
  ascending property order, then by receiver.
- `Graph::references` is a `BTreeMap<Id, _>`. It is only iterated, in
  `finish_references`, and counted. Its effects are created in ascending
  reference-node order.
- `Solver::heritage` holds a `BTreeSet<Id>` per base slot. Derived classes are
  inherited in ascending class-origin order, however the set was filled.
- `Facts::collect` sorts unbound slots by location and then by slot. Two
  symbols may share a first declaration site. Before, such a tie kept hash
  order, and the boundaries at their uses were created in that order.

The varying input now always gives the answer that keeps the message
`writes to function name/length or legacy caller/arguments have special
descriptor semantics; their effects are deferred`. Property 2 (`length`) is the
lowest pending write, so its effect gets the lowest node ID. This order is
defined because property indices are assigned in creation order:
`exact_property` makes the children in the order of the `BTreeSet<Key>` of
candidate keys, which is `length` < `name` < `prototype`. This is the
answer that was more frequent before: SHA-256 `6c4af746…` for the saved
project. With the fix, 100 of 100 runs of the changed debug binary gave it.

## Audit

The audit covered every iteration in non-test code of `value_flow.rs`,
`facts.rs`, `graph.rs`, `solve.rs`, `solve/watches.rs` and `search.rs`. The
list is type-resolved, not taken from a text search. Clippy ran on the
pre-change library with `iter_over_hash_type` and with `disallowed_methods`.
The `disallowed_methods` list holds the iterating methods of `HashMap` and
`HashSet` and every explicit `IntoIterator::into_iter` and `Extend::extend`
call. It found 47 sites (`.cc/temp/determinism/audit-raw.tsv`). Each was
inspected, along with every `extend` argument. The same list is now the guard
(below). Line numbers are post-change.

| Site | Iterates | Effect of its order | Disposition |
| --- | --- | --- | --- |
| `solve.rs:1346` `finish_descriptors` | `pending_writes` | one effect per entry; node IDs pick the reported message | **defined**: `BTreeSet` (the cause) |
| `solve.rs:1396` `finish_descriptors` | `pending_private` | one effect and edge per entry | **defined**: `BTreeSet` |
| `solve.rs:1412` `finish_descriptors` | `pending_backing` | one effect and edge per entry | **defined**: `BTreeMap` |
| `solve.rs:328` `finish_references` | `graph.references` | one effect per nullish reference | **defined**: `BTreeMap` |
| `solve.rs:250` `Solver::new` | `graph.classes` | fills `heritage`, which `propagate` (`:451`) inherits from | **defined**: `heritage` values are `BTreeSet`; the loop only inserts (allowed in place). Each base slot is the expression slot of one class's own `extends` clause, so every set holds one class and its order could not vary even before. |
| `facts.rs:779` `Facts::collect` | `bindings.values()` | sorted by location; a tie keeps hash order, and boundaries are created in this order | **defined**: tie broken by slot (allowed in place) |
| `facts.rs:858` `capture_domains` | `bindings` | inserts into `BTreeSet` `shared_bindings`; a resource failure fails the request | cannot reach (allowed in place) |
| `facts.rs:2552` this-binding capture | `functions` (callable → function) | inserts into `BTreeSet`s `captures[function]` and `immutable_bindings` | cannot reach (allowed in place) |
| `facts.rs:840` `capture_domains` | `bindings.values()` | collected into a lookup-only `HashMap` with unique keys | cannot reach (allowed in place) |
| `facts.rs:878` `capture_domains` | `uses` | collected and `sort_unstable`d by `(location, slot)`; entries are distinct | cannot reach (allowed in place) |
| `facts.rs:951` member operations | `classes.values()` | `any` | cannot reach (allowed in place) |
| `facts.rs:1116` definitions | `classes.values()` | collected into a `HashSet` | cannot reach (allowed in place) |
| `facts.rs:1150` definitions | `definitions` | pure `filter_map` into a `HashSet` | cannot reach (allowed in place) |
| `facts.rs:1310` `default_exports` | `bindings` | sorted by slot; entries that tie share the slot that `or_insert` stores | cannot reach (allowed in place) |
| `watches.rs:105` `forget` | `looked_up.retain` | removal by a pure predicate | cannot reach (allowed in place) |
| `watches.rs:117` `forget` | `runtime[property].drain()` | removals from `looked_up` | cannot reach (allowed in place) |
| `watches.rs:184`, `:197`, `:213` `replay` | `names`, `redefined` | unions into the ordered `lookups` (`BTreeSet`) | cannot reach (allowed in place) |
| 27 other rows of the list | `Option`, `Vec`, `BTreeSet`, `BTreeMap` | — | not hash iterations |

`search.rs` iterates no hash container. `Graph::next_public_change` returns a
`HashSet`. Its only reader is `Watches::replay` (`:213` above). Other hash
containers in the module are only inserted into, looked up or counted. The
audit does not cover code outside the module that value-flow calls, such as
the lexical index and `declaration_name_sites`. The repeated-run tests are the
evidence for those paths.

## Guard

`value_flow.rs` declares
`#![deny(clippy::iter_over_hash_type, clippy::disallowed_methods)]`, which
covers the module and its submodules.

- `iter_over_hash_type` rejects a `for` loop over a `HashMap` or `HashSet`.
- `clippy.toml` gives `disallowed_methods` three groups of methods:
  - The iterating methods of the hash containers: `iter`, `iter_mut`,
    `keys`, `values`, `values_mut`, `drain`, `retain`, `into_keys`,
    `into_values` and `extract_if` of `HashMap`; `iter`, `drain`, `retain`,
    `extract_if`, `difference`, `union`, `intersection` and
    `symmetric_difference` of `HashSet`.
  - Every explicit call that turns a source into an iterator or consumes one:
    `IntoIterator::into_iter`, `Extend::extend` and `FromIterator::from_iter`.
  - Every std adaptor or consumer whose argument is an `IntoIterator`:
    `Iterator::chain`, `zip`, `flatten`, `flat_map`, `eq`, `ne`, `cmp`,
    `partial_cmp`, `lt`, `le`, `gt` and `ge`; the free function
    `std::iter::zip`; and `Vec::splice`.

  The second and third groups are trait methods, or take a generic argument,
  so Clippy cannot match them by receiver or argument type. They therefore
  flag every use, on any source. That is the same tradeoff as for `into_iter`
  and `extend`: a use on an ordered source is either rewritten or justified
  in place.
- `Cargo.toml` sets `[lints.clippy] disallowed_methods = "allow"` for the
  package. A configuration file cannot scope the list, but the lint level is
  scoped: the module's inner `deny` overrides the package default. No other
  module or test target needs an attribute. Before the in-place attributes
  were added, the lint reported only value-flow files.

Each audited use is justified in place with
`#[allow(<lint>, reason = "...")]` on the smallest enclosing statement or item.
There are 5 `iter_over_hash_type` allows and 15 `disallowed_methods` allows in
non-test code. The `facts.rs`, `solve.rs` and `watches.rs` test modules have
one `disallowed_methods` allow each, because test assertions build no answer.
Every allow is needed. Turning each one into `#[expect]` left only the
`graph.rs` test-module allow unfulfilled, and that allow was removed.

Calls on an `Option`, a `Vec` or a `BTreeMap` were rewritten to inherent
methods rather than allowed: `Option::iter`, slice `iter`,
`extend_from_slice`, `Vec::drain(..)`, and `push` or `insert` loops. That
covers explicit `into_iter` and `extend` calls and, in `graph.rs`, the
`chain` and `flat_map` calls in `targets`, `external_targets`, `public_keys`
and `descriptors_for`. Two wide allows were narrowed. `finish_references`
iterates deletions by index, like the neighbouring call and conversion loops,
and needs no allow. The candidate list in `value_flow.rs` is built with
`drain(..)` and a `push` loop over binding sites, so its 40-line closure has
no allow. The 1,350-request comparison below covers all these rewrites.

The registered `lint` check runs Clippy with `-D warnings`. Two registered
runs added probe statements to `finish_descriptors` on the guarded code. Each
failed with one error per probe form, at the probe lines:

| Run | Probe | Rejected by |
| --- | --- | --- |
| `vrun-775a7fdd` | `graph.classes.iter().map(...).collect()` into a work vector | `HashMap::iter` |
| `vrun-775a7fdd` | `graph.classes.keys().for_each(...)` | `HashMap::keys` |
| `vrun-775a7fdd` | `probe_work.extend(&self.ready_keys)` | `Extend::extend` |
| `vrun-775a7fdd` | `probe_work.extend(self.ready_keys.iter())` | `Extend::extend` and `HashSet::iter` |
| `vrun-775a7fdd` | `self.ready_keys.clone().into_iter().collect()` | `IntoIterator::into_iter` |
| `vrun-775a7fdd` | `for _ in &self.ready_keys {}` | `iter_over_hash_type` |
| `vrun-ef8e8cb1` | `std::iter::empty().chain(&graph.classes).collect()` | `Iterator::chain` |
| `vrun-ef8e8cb1` | `graph.properties.iter().zip(&self.ready_keys)` | `Iterator::zip` |
| `vrun-ef8e8cb1` | `std::iter::once(&self.ready_keys).flatten()` | `Iterator::flatten` |
| `vrun-ef8e8cb1` | `std::iter::once(()).flat_map(\|_\| &self.ready_keys)` | `Iterator::flat_map` |
| `vrun-ef8e8cb1` | `Vec::<usize>::from_iter(self.ready_keys.clone())` | `FromIterator::from_iter` |
| `vrun-ef8e8cb1` | `std::iter::zip(&self.ready_keys, 0..1)` | `std::iter::zip` |
| `vrun-ef8e8cb1` | `std::iter::empty::<&usize>().eq(&self.ready_keys)` | `Iterator::eq` |
| `vrun-ef8e8cb1` | `probe_splice.splice(.., self.ready_keys.clone())` | `Vec::splice` |

`vrun-775a7fdd` predates the adaptor entries. Outputs:
`.cc/temp/determinism/lint-probe-775a7fdd-output.txt` and
`lint-probe-ef8e8cb1-output.txt`. The probes were reverted each time, and
lint passed on the final code in `vrun-1b65e101`. In the first round, a single
`for`-loop probe was run with the lint script directly, not through the
registered check.

**What the lint still cannot see.** These forms remain genuine tooling
limits. A direct Clippy run (not registered) confirmed that the first two
pass:

- A `for` loop inside a generic function, over its `I: IntoIterator`
  parameter, called with a hash container. `iter_over_hash_type` sees only
  the generic type, and a `for` loop's own `into_iter` call is compiler
  desugaring, which `disallowed_methods` skips. The module has one such
  parameter, `Watches::new`. Its body calls `into_iter` explicitly, which is
  flagged and justified, and its only caller passes the ordered keys of a
  `BTreeMap`.
- Formatting or serializing a hash container (`{:?}`, `Serialize`). This
  iterates inside `fmt` or `serde`, not through a method call. Non-test
  value-flow code formats or serializes no hash container; the only `json!`
  is the test-only `storage_counts`, which emits lengths.
- An iterator over a hash container created outside the module and returned
  to it, for example as `impl Iterator`. The iteration happens in the other
  module, where the lint is allowed. Value-flow does use such outside APIs,
  like the lexical index and `declaration_name_sites`. Those were not
  audited.
- std or third-party functions with an `IntoIterator` parameter that are not
  in the list. The list covers the iterator adaptors and consumers that take
  one, and the conversion and extension traits. It does not cover every std
  API with such a parameter, for example `Command::args`, which value-flow
  does not use.

**Fallback and its bounds.**
`repeated_solves_create_the_same_graph_in_the_same_order` (below) collects
and solves one fixed input 16 times and compares the solved graphs. It detects
order variation only on paths that this input exercises. The four
`finish_descriptors` and `finish_references` sites are among them, as the
mutation results show. A new unordered path that the input never reaches
passes it. The final-answer test in `tests/value_flow_determinism.rs` is
likewise bounded to its one input. Neither test is a general replacement for
the lint. For the four limits above, review is the remaining guard.

## Tests

- `tests/value_flow_determinism.rs`, final-answer level. One test loads the
  project once and makes 64 library requests. It asserts one distinct
  serialized answer and the kept `unsupported_semantic_form` message at line 5.
  The other runs the CLI request 64 times through one service process and 64
  times directly; `Service::both` asserts that each pair is byte-identical. All
  answers must be equal. With minority probability `p ≥ 0.2`, all 64 agree with
  probability below 1e-6. The measured `p` was 0.27 across processes and
  0.25–0.34 in one process.
- `repeated_solves_create_the_same_graph_in_the_same_order` in `solve.rs`. It
  collects and solves one input 16 times, with new hash keys each time, and
  compares fingerprints. A fingerprint lists every node in creation order (site,
  report, unknown), every edge in creation order (endpoints, step, filter),
  every value set, and the effects and boundaries in admission order. The input
  has three entries for each ordered container. For each of the five changed
  sites, the site was reverted alone to its hash container, and the test was
  run (`.cc/temp/determinism/site-mutations.txt`):

  | Reverted site | Result |
  | --- | --- |
  | `pending_writes` → `HashSet` | fails: run 1 differs at fingerprint line 371 |
  | `pending_private` → `HashSet` | fails: run 1 differs at line 383 |
  | `pending_backing` → `HashMap` | fails: run 1 differs at line 386 |
  | `Graph::references` → `HashMap` | fails: run 1 differs at line 389 |
  | `heritage` → `Vec` in hash order | passes: every set holds one class (see Audit) |

  No input was found that ties two unbound slots at one location, so the
  `facts.rs:779` tie-break has no test.
- Scaling tests in `solve.rs`, sizes 64, 128 and 256, with growth at most 2.25
  per doubling (`assert_linear`). These inputs make effects. Test-only
  `FinishCounts` count the finishing work:

  | Test | Count | 64 / 128 / 256 |
  | --- | --- | --- |
  | `finishing_pending_writes_private_reads_backing_and_references_is_linear_work` | `finish_descriptors` passes | 3 / 3 / 3 (asserted constant for this shape) |
  | same | entries examined over all passes | 4224 / 8448 / 16896 |
  | same | references and deletions examined | 896 / 1792 / 3584 |
  | same | solver ticks (reported, not asserted) | 17863 / 35719 / 71431 |
  | `derived_classes_of_one_base_inherit_in_linear_work` | solver ticks | 2131 / 4243 / 8467 |
  | `chained_private_stores_finish_in_linear_work` (ignored: the finding below) | `finish_descriptors` passes | 65 / 129 / 257 |
  | same | entries examined over all passes | 8320 / 33024 / 131584 (fails `assert_linear`) |

  The first input makes every effect kind the finishing passes create: the
  special-descriptor and prototype writes, both private-receiver effects,
  missing auto-accessor backing, and nullish reads.

**Finding, not fixed: `finish_descriptors` is quadratic on a chain.** Each pass
examines all pending writes, all properties, all pending private reads and all
pending backing accesses. Passes repeat until one adds no effect. The cost is
therefore passes × (pending entries + properties). The review supplied an input
where the number of passes grows with the input. It has n classes
`class Pi { #x: any; static f() { let u: any; u.#x = P(i+1).f; } }`, and only
`P0.f()` is called. Pass k creates the "private receiver is implicit undefined"
effect for the store in `P(k-1).f`. The stored function `Pk.f` escapes into that
effect, and only the `propagate` after the pass enters it. Its own store
therefore qualifies only in pass k+1. The global envelope enters every call
site at once, but not uncalled functions, so it does not bound the passes.
The ignored test above measures n+1 passes. Entries examined grow by 4.0 per
doubling: 8,320, 33,024 and 131,584 at 64, 128 and 256 classes. Every link is
entered: the test asserts one implicit-undefined effect per class. Run it with
`cargo test --lib chained_private_stores -- --ignored`. The registered check
does not run ignored tests. The same chain is possible through
`pending_private` and `pending_backing`, whose effects also take a value.

The review measured the changed release binary as a diagnostic. The time beyond
a control that calls every `f` directly grew superlinearly, and the baseline
binary took the same time and gave the same answer. The defect predates this
increment. Its first-round evidence was wrong to say that passes are bounded
today. A fix needs an incremental finishing pass: each pass examines only the
entries whose inputs changed since the last one. Inputs include entry into a
function, initialization of a receiver, new pending entries, and descriptor and
own-data changes. The order of effects within a pass must stay the same. That
is a dependency argument over `entry_entered`, `has_own_data`, `descriptor`,
`member` and `defined`, not a small change in the code this increment touches,
so it is recorded here. When it is fixed, the ignored test is the regression
test.

## Receipts

- **Baseline.** The pre-change bytes are bound by
  `.cc/temp/determinism/baseline-inputs.sha256`: 409 inputs, file SHA-256
  `e82e4de4…e3e1`. The debug build `baseline-tsparse` has SHA-256
  `45abd218…6797`. Its release counterpart has SHA-256 `7aad2001…11ef`. Both
  equal the previous increment's final binaries. The pre-change module sources
  are in `.cc/temp/determinism/pre/` and the first-round sources in `post/`.
- **Red.** `vrun-fa1456eb` ran the final reproduction test file with the
  baseline module sources restored; `src` matched the manifest. Both tests
  failed. The library test reported 2 distinct answers in 64 runs, with counts
  48 and 16. The service test failed on a served/direct pair that differed.
  Output: `.cc/temp/determinism/red-fa1456eb-output.txt`. An earlier red run,
  `vrun-67ee8da0` (22 and 42), used an earlier version of the second assertion.
- **Comparison.** `.cc/temp/determinism/value-flow-determinism-comparison.test.mjs`
  is the solver-complexity comparator rebound to `baseline-tsparse` and to a
  frozen copy of the changed debug binary, `changed-tsparse`. Against the final
  binary `8ef8619a…e0c6`, all 1,350 requests were identical in stdout, stderr,
  exit status and signal: 818 in the original set and 532 in the extension, of
  which 49 exit 1. Raw log: `differential-1794377163339.jsonl`, SHA-256
  `61d83895…2530`. That is the same hash as the previous increment's log, so
  every byte is the same. The earlier runs against `e0ddc256…47c4` and
  `e20ce0b7…6fc` (`differential-1794370778034.jsonl` and
  `differential-1794374991422.jsonl`, same hash) are superseded.
- **Registered checks on the final code, all passed with zero skips.**
  - Library root `src/lib.rs`: `vrun-1e3f493c`. Its one ignored test is the
    chain finding.
  - 34 non-CLI `tests/value_flow_*.rs` roots, `value_flow_determinism.rs`
    included: `vrun-ae71cdc6`.
  - `tests/value_flow_cli.rs`, run alone: `vrun-70cfd3fb`.
  - Harness files `tools/value-flow-oracle.test.mjs` and
    `tools/value-flow-scoped-boundaries.test.mjs`, 31 of 31: `vrun-deebba63`.
  - Format: `vrun-fe083dd2`.
  - Lint: `vrun-1b65e101`. The guard probe failures are `vrun-775a7fdd` and
    `vrun-ef8e8cb1`.
  - Release build: `vrun-6dd963be`, binary `df5b084d…eab0`.

  Earlier receipts are superseded. First round: `vrun-e613da7b`,
  `vrun-bf9ded1b`, `vrun-ae9ad0ac`, `vrun-0c5179fa`, `vrun-94d018f4`,
  `vrun-7ace56c2` and `vrun-8f1a0992`. Second round, before the adaptor
  entries: `vrun-21e2fd3b`, `vrun-a510cb23`, `vrun-9568a8a1`,
  `vrun-61fd8c06`, `vrun-a5ba0d81`, `vrun-50d684ca` and `vrun-8a15dc71`.

## Corpus diagnostic

The runs used `.cc/temp/perf-investigation/profile-run.sh` with a 600000 ms
deadline, 9400 MiB of memory and no sampling, on the frozen corpus, one after
another. The desktop was in normal use. These are diagnostics, not measurements
against the limits. The evidence document of the previous increment gives the
`class-returns` hash only as `2208081d…afa3`. The pre-change release binary was
therefore run again, in each round, to recover the full hash.

| Root | Binary | Exit | Wall | Peak footprint | Answer |
| --- | --- | --- | --- | --- | --- |
| `observe-target` | previous final `7aad2001` (earlier) | 1 | 68.9 s | 8,537,333,760 B | 486,597,565 B, `cd531851…59be4` |
| `class-returns` | previous final `7aad2001` (earlier) | 1 | 72.8 s | 8,498,597,888 B | 486,610,155 B, `2208081d…afa3` |
| `class-returns` | pre-change `7aad2001`, round 3 | 1 | 50.9 s | 8,541,569,024 B | SHA-256 `2208081d43d32202d43b6e89e3efe997312608641a2de46241de1e92f770afa3` |
| `observe-target` | final `df5b084d` | 1 | 48.9 s | 8,558,702,592 B | byte-identical to `observe-target-full/stdout.json` (`cmp`) |
| `class-returns` | final `df5b084d` | 1 | 49.0 s | 8,476,979,200 B | same full SHA-256 as the pre-change run |

Earlier rounds gave the same answers:

| Round | Binary | `observe-target` | `class-returns` | pre-change `class-returns` |
| --- | --- | --- | --- | --- |
| 1 | `7446a6cf` | 50.5 s, 8,544,358,400 B | 48.3 s, 8,574,062,592 B | 52.1 s, 8,555,724,800 B |
| 2 | `46b1aced` | 50.1 s, 8,588,234,752 B | 48.8 s, 8,562,413,568 B | 51.7 s, 8,468,897,792 B |

Stderr held only the `/usr/bin/time` statistics in every run. Neither root
slowed. In each round, `class-returns` was faster on the changed binary than
on the pre-change binary in the same session. The earlier runs, about 70 s,
were made under heavier load. Peak footprint varies by about ±100 MB between
single runs of the same binary: 8.47 to 8.56 GB for pre-change
`class-returns`. The changed binaries lie within 8.48 to 8.59 GB, so no change
in scale is seen and none is attributed. The answer copies were deleted after
comparison. Logs are in `.cc/temp/determinism/`:
`corpus-diagnostic-round1.txt`, `corpus-diagnostic-2.txt` and
`corpus-diagnostic-3.txt`. Run directories are
`.cc/temp/perf-investigation/determinism-*`.
