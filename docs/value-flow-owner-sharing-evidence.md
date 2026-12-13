# Value-flow solver: the owner part of a property access runs once per owner (2026-11-23)

A solver complexity correction with unchanged answers, of the same kind as
[the three watch defects](value-flow-solver-complexity-evidence.md). It sits
under the charter decision "Capability F Part V: sequencing past the C-V0
gate". Pre-change bytes: `HEAD` `7151e57`, the accepted marker run (debug
`6f2822d8…`, `.cc/temp/dynamic-replay/baseline-tsparse`). Uncommitted. Nothing
here is a gate measurement, and no claim is made about the 30 s or 2 GiB
limits.

This is candidate 3. It answers review rounds 1 and 2, whose findings are
listed at the end. The first-candidate evidence (release build, counter run,
corpus diagnostic) is candidate 1's, as dated in its sections. Every other
check, the strict comparison and the token differential among them, ran on
candidate 3.

## The measurement this answers

The previous run (`.cc/temp/dynamic-replay/confirming-measurement.md`) applied
counters to the pre-change bytes and ran `module-const` for 180 s. At 125.7 s:

- dynamic lookups on an allocation ran 228,705 times, 1.17 times per distinct
  (operation, receiver, owner), and iterated 68.5 keys per run;
- they started 13.83 M exact accesses: 1.09 per distinct (operation,
  receiver, owner, key), but 10.4 per distinct (operation, owner, key);
- 61.5 M of the 62.8 M `Graph::link` calls inside those accesses found an
  existing edge.

The multiplier was the receiver. Each receiver that reached a shared owner
repeated reads on that owner, and their edges already existed.

## What changed

`Solver::access` (`solve.rs`) now splits an access into an owner part and a
receiver part. `Watches::owner_part` (`solve/watches.rs`) decides whether
the owner part runs. It keys the owner part by (operation, owner) and the
owner state the part reads (`OwnerRead`). It runs the part when that state
differs from its last run, or when the pair was forgotten. Any replay of a
lookup on the owner forgets the pair: a public change, an escape, a relink,
or a runtime key's `forget` (`Watches::forget_lookup`). So a replay caused by
a change on the owner runs the owner part again. Only the repetition for a
new receiver is removed.

`OwnerRead` names the owner part's kinds. Each lookup has up to four
independent parts, keyed separately (`OwnerRead::part`):
- its reads of the owner;
- its key escape;
- R8a's edges;
- a JSON value's identity edge.

One part's state never replaces another's.

- **`Exact`.** The exact member block's reads of the owner:
  - the unknown-key field read;
  - the field read, also beside a colliding definition (row 28);
  - elements, computed and enum reverse-mapping reads;
  - the built-in member (`Solver::builtin`);
  - a deferred write's pending record.

  The state it keys on is everything those pieces read: the member, whether
  the read consults unknown-key stores, whether a descriptor is present,
  whether a data definition or collision sits beside that descriptor, and
  own data.
- **`Dynamic`.** A dynamic load's own reads of the owner: its unknown-key
  field, elements, enum reverse mappings and the built-in member. They read
  only the allocation kind.
- **`Json`.** A JSON value's field or unknown-key field and built-in member
  (`Solver::json_access`, row 25). They are the same for the value's own read
  and for every receiver whose chain reaches it, so one operation runs them
  once, whichever visit comes first. They read nothing that changes.
- **`JsonInherited`.** The one edge from a JSON value to the read, for
  receivers whose chain reaches it. The value's own read selects the value
  from its receiver slot instead. That differs per receiver kind and runs
  once, because the value is its own only receiver. Candidate 2 gated the
  shared reads only on the inherited path, so a direct and an inherited
  visit of one operation both ran them (review round 2).
- **`Primitive`.** A primitive candidate's own (`length`, index) and
  built-in reads (`facts::primitive_read`). They read only the candidate's
  kind. Whether the branch is ever reached with a candidate other than the
  receiver was not established; gating it makes the question moot.
- **`KeyEscape`.** On an escaped or unknown owner, the key handed to a trap
  (row 36, `key_escape`). It names only the operation.
- **`Inherited`.** R8a's load edge from the owner's unknown, or its store
  edge into the external unknown, where the owner is an inherited candidate.
  They name the operation and the owner's reason. Candidate 1 kept this and
  the key escape under one state holding the inherited flag, so a lookup that
  reached one owner as inherited, direct, then inherited again repeated both
  (review finding 3).

Generated backing reached through a descriptor names the backing receiver,
which is the actual receiver unless the collector fixed it, as for a
transformed static auto-accessor, whose backing is the class
(`facts.rs`, `Operation::Auto { fixed }`). `Watches::backing` links an
initialized backing once per (operation, backing receiver, declaration).
An initialized backing slot never changes, so it is never forgotten.
Uninitialized backing still records its pending read for each call, which
adds no edge.

The receiver part still runs once per (operation, receiver, owner),
behind `Watches::first`. It covers:
- getter and setter calls with the receiver as `this`;
- generated backing of the actual receiver;
- stores into the receiver (`store_data`, `store_collided`), JSON stores
  included;
- the `__proto__` getter and setter;
- the prototype-chain walk;
- the unknown-descriptor calls;
- the `async_result` resolution check;
- R8a's transfer of the receiver itself.

Three parts are kept per receiver for safety:
- **Watch registration.** It stays per receiver, because a replay must
  rerun each receiver's receiver part, for example a getter added later.
- **The module-namespace probe read.** It returns before the member block
  and is rare.
- **The reads on a non-allocation, non-primitive candidate.** These are its
  unknown-receiver and unmodeled-receiver branches.

**Why skipping is safe.** A skipped owner part would only find existing edges
and records. Its effects are a function of the operation, the owner and the
keyed state. Every one of them is idempotent: `Graph::link` refuses a
duplicate, and the terminus, computed, storage and `lookup_unknown` caches
return what they made. Owner state only grows, so equal keyed state means
nothing the part reads has changed. The solver therefore creates the same
nodes, edges and values in the same order.
`skipping_repeated_owner_parts_creates_the_same_graph_in_the_same_order`
asserts this. It solves ten inputs once with skipping and once with every
owner part and backing link run (the test switch `Watches::every_owner_part`).
The inputs include:
- escaped shared prototypes;
- a JSON value shared as a prototype and also read directly;
- fixed static auto-accessors;
- one computed access that reaches an escaped object as inherited, direct,
  then inherited again;
- string receivers;
- a getter defined after its receivers' reads.

It compares the whole graph fingerprint and requires that some owner part was
skipped in each input.

`a_direct_and_an_inherited_read_of_a_json_value_share_its_reads` runs the
review's program: one `read(x)` of `x.toString`, and one dynamic read
`x[key]`, each called with the imported JSON value and with
`{ __proto__: data }`. With skipping, 17 owner parts run and 90 link calls
are made, against 23 and 105 with every part run. The graph is the same,
and each read yields the value and the built-in member.

On candidate 2's code the test fails. The run was in a temporary worktree of
`c2.diff` plus only this test (`.cc/temp/owner-sharing/c2-json-test.diff`,
output `c2-json-test.txt`). It made 11 of 11 owner parts and 105 of 105 link
calls. No owner part in the program is consulted twice without a forget, so
nothing is skipped and `parts < every_parts` fails.

`an_owner_part_runs_once_until_a_lookup_of_its_pair_is_forgotten`
(`watches.rs`) pins the gate for all four parts. Each part runs once. It runs again after a
change of its state, and after each forgetting: a change of the name or
without one, an escape, a relink, a forgotten runtime key, or a test's
`unsee`. It does not run again after a change of another name or another
owner. The three parts are independent. A backing link is made once.

The producer test runs every owner part
(`producers_run_again_copy_no_location_or_key_to_describe_an_existing_step`
sets `every_owner_part`), so its second run of `dynamic_access` and
`auto_access` still does the work it measures.

`Watches::first`, the dynamic key iteration and the replay schedule are
unchanged. No summary slot was introduced.

The doc comment on `MESSAGE_PRECEDENCE` (`graph.rs`) now states what was
measured: 72 of 752 observations differ from the pre-change message. It no
longer claims that the order is the best.

## Scaling shapes

These shapes are in `solve.rs` beside the existing `assert_linear` tests.
There is no behavior change, so no failing behavior test came first.

Five shapes generate *n* instances of one class whose prototype has a getter
`g` and *f* methods. An async function receives every instance through one
`await` and makes the access. A resolution is decided only after public
changes are processed. So the instances reach the prototype after its
definitions, and the shapes measure the owner part, not the replay schedule
(see "Found, not changed" below).

Two more come from review round 1:
- **Fixed static accessors:** *n* derived classes of one base with *f*
  initialized static auto-accessors, at target ES2021. The collector fixes
  the backing to the base. One `x[key]` read reaches it through each
  derived class.
- **JSON prototype:** *n* objects `{ __proto__: data }` sharing one JSON
  value with *f* fields, with one `x.a0` and one `x[key]` read.

Each shape asserts that counted owner-part runs and `Graph::link` calls grow
linearly as *n* = *f* doubles from 64 to 256. The counters are the test-only
`Counts::owner_parts` (backing links included) and `EscapeCounts::link_calls`.
Each also asserts that, at *f* = 64, the most runs of one owner part on the
shared owner stay the same for *n* = 64, 128 and 256. The shared owner is
the class prototype, the base class or the JSON value. Answers are asserted
at *n* = *f* = 4.

**Red, `vrun-5946b86d` (library root).** The tree is candidate 3 with every
owner part and backing link forced to run and counted
(`.cc/temp/owner-sharing/red3-solve.rs`, `red3-watches.rs`; output
`red3-output.txt`). Ten tests failed and 305 passed:
- all seven shapes;
- the direct-and-inherited JSON test;
- the fingerprint test and the `watches.rs` unit test, which pin the gate.

The late-change test passes there too, as a guard should. Candidate 1's red
run, `vrun-3d1089f0`, failed its five shapes the same way, and candidate 2's,
`vrun-e934faff`, its seven.

| Test | Access | Before (red): owner parts; link calls at 64, 128, 256; most runs on the shared owner | After |
| --- | --- | --- | --- |
| `many_receivers_of_one_prototype_run_its_dynamic_read_once_per_field` | `x[key]` | 9,353 / 35,081 / 135,689; 19,692 / 72,108 / 275,244; 128 / 256 / 512 | 785 / 1,553 / 3,089; 2,556 / 5,052 / 10,044; 3 |
| `many_receivers_of_one_prototype_run_its_exact_read_once` | `x.m0` | 712 / 1,416 / 2,824; 2,088 / 4,136 / 8,232; 128 / 256 / 512 | 586 / 1,162 / 2,314; 1,836 / 3,628 / 7,212; 3 |
| `many_receivers_of_one_prototype_store_dynamically_each_into_its_own_storage` | `x[key] = w` | 471 / 919 / 1,815; 1,872 / 3,664 / 7,248; 64 / 128 / 256 | 408 / 792 / 1,560; 1,872 / 3,664 / 7,248; 6 |
| `many_receivers_of_one_prototype_store_exactly_each_into_its_own_storage` | `x.m0 = w; x.m1 = w` | 928 / 1,824 / 3,616; 1,886 / 3,678 / 7,262; 64 / 128 / 256 | 802 / 1,570 / 3,106; 1,886 / 3,678 / 7,262; 6 |
| `a_getter_on_a_shared_prototype_is_called_once_per_receiver` | `x.g` | 712 / 1,416 / 2,824; 2,280 / 4,520 / 9,000; 128 / 256 / 512 | 586 / 1,162 / 2,314; 2,154 / 4,266 / 8,490; 3 |
| `derived_classes_reading_fixed_static_accessors_link_each_backing_once` | `x[key]` | 9,545 / 35,465 / 136,457; 11,497 / 39,337 / 144,169 | 1,166 / 2,318 / 4,622; 2,803 / 5,555 / 11,059 |
| `objects_sharing_a_json_prototype_read_it_once_per_operation` | `x.a0`, `x[key]`, `x` also the value itself | 1,542 / 3,078 / 6,150; 3,038 / 6,046 / 12,062; 387 / 771 / 1,539 | 528 / 1,040 / 2,064; 1,514 / 2,986 / 5,930 |

The "before" rows are the red output. The "after" rows are candidate 3's
`cargo test --lib -- value_flow::solve --nocapture --test-threads=1`
(`.cc/temp/owner-sharing/existing-after-c3.txt`). The two newest shapes do
not print their most runs at a fixed *f*; they assert them.

The dynamic read and the fixed static accessors were superlinear before. For
the exact read, the stores, the getter and the JSON prototype, the red
failure is the runs of one owner part growing with *n*.

**Stores.** For stores, the owner part holds no edge, so their link calls are
equal before and after. The receiver part stays per receiver. Each store
shape checks the graph's storage directly: every one of the four instances'
own storage under the key holds the stored object (`m0` for the exact store,
the unknown-key field for the dynamic one), and the prototype's does not.
Inheritance cannot satisfy that. Two receivers' own reads then find their
method and the stored object.

**Stated answers.**
- **Getter:** one getter call per receiver (`implicit` holds 64, 128 and
  256), and `d`'s sources are the four instances.
- **Dynamic read** at *n* = *f* = 4: the class (`constructor`), four
  methods, four instances (from the getter) and one `external_code` unknown
  (the built-in member).
- **Fixed static accessors:** all four accessors' values, from the base's
  backing, and the built-in member.
- **JSON prototype:** `x.a0` yields the JSON value; `x[key]` yields the value
  and the built-in member.

**Late change.**
`a_change_on_a_shared_prototype_after_its_receivers_reaches_every_read`
gives the prototype a getter `[H]` returning `this`. `H`'s value, `"h"`,
arrives after three more `await`s, so after each receiver's lookup of the one
operation `x.h` on the prototype ran and found nothing. The definition
replays them. The test asserts:
- `d`'s sources are exactly the four instances, by line;
- there are four getter calls;
- the read's owner part on the prototype ran at least twice.

A receiver whose lookup was not replayed would be missing from `d`. Candidate
1's version read a data field through five separate operations, which
inheritance alone would satisfy (review finding 5).

**Existing shapes.** Every existing `assert_linear` shape passes. Their
printed counted work is identical at `HEAD` and on candidates 1, 2 and 3:
200 lines, from `cargo test --lib -- value_flow::solve --nocapture --test-threads=1`
in a temporary worktree at `HEAD` and in this tree
(`.cc/temp/owner-sharing/existing-before.txt`, `existing-after.txt`,
`existing-after-c2.txt`, `existing-after-c3.txt`). That
includes the four counts of transfers examined. None of them repeats an
owner part with the same owner state.

## Comparison with the pre-change bytes

Candidate 3 is debug `c9be76a6…` (`.cc/temp/owner-sharing/c3-tsparse`,
diff `c3.diff`). Candidates 1 (`5bf95aa4…`) and 2 (`d23325d9…`) had the same
results in both comparisons (`strict-c1-vs-c4.json`, `strict-c2-vs-c4.json`,
`token-layers-c1-vs-c4-*.json`, `token-layers-c2-vs-c4-*.json`).

- **Strict, 3,144 requests.** The marker run's comparator ran against V4d's
  records, unchanged except that it keeps whole outputs
  (`.cc/scripts-owner-sharing/strict-compare.mjs`, `strict-c3.json`/`.jsonl`).
  No pre-change run was needed: the marker run's report for these bytes
  (`.cc/temp/markers/strict-c4.json`, `6f2822d8…`) lists every difference
  from the same records. `same-as-c4.mjs` (`strict-c3-vs-c4.json`) finds the
  two reports equal: 3,108 byte-identical, 0 layer-1 differences, the same
  36 requests with the same messages per unknown, 0 path differences and 0
  `Internal`. So the candidate equals the pre-change bytes in all three
  layers on every request.
- **Token differential, 9,962 requests.** These are V4d's sample (9,218)
  and V4e-1's (744). The pre-change side was not run: the marker run's
  records of the same bytes, `.cc/temp/markers/token-c4-*-sample.jsonl`
  (`6f2822d8…`), are its whole outputs. The candidate's records are
  `.cc/temp/owner-sharing/token-c3-*-sample.jsonl`; layers are in
  `token-layers-c3-vs-c4-*.json`. All 9,962 are byte-identical.

No outcome, result, unknown, message or witness path changes, and no request
fails with `Internal`. Edge creation order is unchanged, as the fingerprint
test shows.

## Counter run on `module-const` (candidate 1)

The counter build was `diag-counters.patch` applied to candidate 1, plus two
counters for owner parts run and skipped. It was a temporary worktree,
removed afterwards; its release binary was `a7599374…`. The run used
`profile-run.sh` at 180,000 ms, 14,000 MiB and sampling 0. It stopped in
`SemanticDeadline` at 181 s after 814 G instructions, with an 11.9 GB peak
(prints in `.cc/temp/owner-sharing/counter-run-stderr.txt`).

Counters print every 2²⁵ worklist ticks. The previous run's last print was
at tick 100,663,296. At that tick:

| Counter | Before (125.7 s) | After (113.0 s) |
| --- | --- | --- |
| dynamic runs on an allocation; distinct (op, receiver, owner) | 228,705; 195,259 | same |
| keys iterated | 15.68 M | same |
| exact accesses started; distinct (op, owner, key); distinct (op, receiver, owner, key) | 13.83 M; 1.334 M; 12.66 M | same |
| started accesses that passed `first`; of those, adding no edge | 13.20 M; 11.97 M | same |
| `Graph::link` calls, all; duplicates | 89.4 M; 74.7 M | 36.7 M; 21.9 M |
| link calls inside the exact accesses; duplicates; edges added | 62.8 M; 61.5 M; 1.26 M | 17.8 M; 16.6 M; 1.26 M |
| link calls in the dynamic lookups' own work; duplicates | 0.645 M; 0.539 M | 0.350 M; 0.244 M |
| owner parts run; skipped | — | 6.93 M; 26.5 M |

Every lookup counter is identical at the same tick, as unchanged answers
require. The link calls inside exact accesses fell by 72%. Reaching the tick
took 10% less time. The run went on to tick 134,217,728 at 141.6 s, where
the previous run never printed. There, dynamic runs rose to 357,038 for
196,174 distinct ones, and keys iterated to 29.7 M.

What remains per started exact access is the receiver part: `first`, the
watch registration, and 1.29 link calls (93% duplicates). The key iteration
itself is 15.7 M of the 100.7 M ticks. These are the cost reported for a
later decision; this run does not change what a dynamic lookup iterates or
when it is replayed.

## Corpus diagnostic (candidate 1)

`module-const` ran on candidate 1's release binary (`0e634720…`) through
`profile-run.sh` (600,000 ms, 14,000 MiB, sampling 0;
`.cc/scripts-owner-sharing/corpus.sh`, which keeps whole outputs). It ended
in `SemanticDeadline` at 601 s, after 2.72 T instructions retired, with a
12.41 GB peak footprint. The earlier figures on this root were:
- the marker run's first candidate: 600 s, 2.68 T instructions, 11.5 GB;
- V4d's accepted bytes: 211 s, 426 G instructions.

It did not finish, so the other five roots were not run. The record is in
`.cc/temp/owner-sharing/corpus-module-const.log`, with the run's output in
`corpus-module-const-run/` and
`.cc/temp/perf-investigation/owner-sharing-c1-answers/`.

## Found, not changed

Public changes are processed only after the lookup and pending queues
drain. So each queued definition of a prototype replays every lookup that
already watches every name on it: dynamic lookups, and stores through the
prototype (`Reads::Any`, `Reads::NameAndReceiver`). This happens even when
the prototype's state was complete when those lookups first ran. The first
version of the shapes had *n* receivers reach the prototype in the same wave
as its *f* definitions. The record is a scratch test in a temporary worktree
of candidate 1, with sizes *n* = *f* = 64, 128, 256
(`.cc/temp/owner-sharing/finding-run.txt`):

| Access, first wave | Watch replays | Link calls, owner parts skipped | Link calls, every owner part run |
| --- | --- | --- | --- |
| `x.m0 = v; x.m1 = v` | 25,669 / 100,485 / 397,573 | 26,780 / 102,684 / 401,948 | the same |
| `x[key] = v` | 25,409 / 99,969 / 396,545 | 26,711 / 102,551 / 401,687 | the same |
| `x[key]` | 33,857 / 133,249 / 528,641 | 2,744 / 5,432 / 10,808 | 77,651 / 302,739 / 1,195,283 |

For stores, link calls grow as *n*·*f* from receiver-part replays, equally
before and after this change. For the dynamic read, this change makes link
calls linear, but its replays still grow as *n*·*f*. Each replay also
iterates the prototype's keys again. That is the replay schedule, which this
brief keeps.

The shapes therefore deliver the receivers after the definitions. Even
there, the dynamic read's replays grow superlinearly (4,741 / 17,669 /
68,101), because creating the prototype's unknown-key storage replays every
name watcher once. Its link calls stay linear. This is left to a later
decision.

## Receipts

Candidate 3. Every check below ran after its last source edit: the source
diff hashes to `c7b0d41b…` (`git diff -- src`, `.cc/temp/owner-sharing/c3.diff`).

| Check | Receipt |
| --- | --- |
| format | `vrun-927d858f` |
| lint, determinism guard included, with these documents | `vrun-0e70c0da`; after the round-3 evidence correction, `vrun-06818fe6` |
| the 39 `tests/value_flow_*.rs` roots but the CLI's | `vrun-163d8a79` |
| `tests/value_flow_cli.rs` | `vrun-ab1715d2` |
| library root `src/lib.rs` (the touched test files are in it) | `vrun-e6199cfa` |
| runtime oracle `tools/value-flow-oracle.test.mjs` | `vrun-8c223076`, 30 of 30 executed |
| strict comparison and token differential | above |

Candidate 2's checks were:
- format, `vrun-60b15b59`;
- lint, `vrun-ff3932a5` and `vrun-20518de0`;
- the roots, `vrun-21dfe2ae`;
- the CLI root, `vrun-361238a6`;
- the library root, `vrun-a5946d44`;
- the oracle, `vrun-08a19a5e`.

Candidate 1's first-candidate evidence ran on its sources (`8041de13…`,
`c1.diff`):
- the release build, `0e634720…` (`.cc/temp/owner-sharing/c1-release-tsparse`);
- the counter run;
- the corpus diagnostic.

Candidate 1's own checks were:
- format, `vrun-a8195bb8`;
- lint, `vrun-3c8532f4`;
- the roots, `vrun-3622edae`;
- the CLI root, `vrun-edd4ff65`;
- the library root, `vrun-976a1918`;
- the oracle, `vrun-7164d47b`.

Its format receipt predates its last write to `solve.rs`, a rustfmt-clean
rewrite of a test's print. Candidate 2's format receipt follows every edit.

The binder and parser are unchanged, so the whole suite was not run.

## Review round 1

1. **Fixed static auto-accessors** repeated the backing edge per receiver.
   `Watches::backing` now links it once (the fixed static accessor shape).
2. **A shared JSON prototype** bypassed the gate. It is now `OwnerRead::Json`
   (the JSON prototype shape and fingerprint input).
3. **Inherited, direct, inherited** alternation repeated the key escape and
   R8a's edges. These are now separate parts, `KeyEscape` and `Inherited`,
   each with constant state (the unit test and fingerprint input).
4. **The store shapes** now check each instance's own storage and the
   prototype's.
5. **The late-change test** now uses a late getter on one shared operation.
6. **JSON-value reads** are gated (item 2). The primitive-read branch is gated
   too (`OwnerRead::Primitive`).

Advice taken:
- the unit test in `watches.rs`, which fails if a replay stops forgetting
  the owner part;
- a format receipt taken after the last source edit.

## Review round 2

1. **A direct and an inherited JSON read** of one operation both ran the
   value's field, unknown-key and built-in reads. These are now one part,
   `OwnerRead::Json`, consulted on both paths. The inherited identity edge
   has its own part, `JsonInherited`. The JSON prototype fixture now also
   reads the value directly, and
   `a_direct_and_an_inherited_read_of_a_json_value_share_its_reads` runs the
   review's program.

Advice taken: the V7 plan entry names its subject.

## Review round 3

The previous text gave the new JSON test's counts on candidate 2's code as
17 of 17 and 105 of 105. No record held those figures: they came from an
unkept run of a different variant. The test has now been run on candidate
2's code and its output kept: 11 of 11 owner parts and 105 of 105 link
calls, and it fails (see "What changed"). No source changed in this round. The owner part runs again
when a replay forgets it. The backing link is never forgotten, and the entry
says why.

## Surfaces

No flag, help text, exit code, output, message or editing contract changes,
and no answer changes. So `SKILL.md`, `SHARED_AGENTS_BLOCK.md`, `COMMANDS.md`
and `docs/cli-reference.md` are untouched. Out of scope and unchanged: a
summary slot for dynamic reads, the container of value sets, node layout,
fact collection, cycle collapsing, the accumulator shape, `Limits` and the
budget rule, V4e-2 and later, and selection roots.
