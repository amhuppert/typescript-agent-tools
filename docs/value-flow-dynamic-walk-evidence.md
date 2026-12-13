# Value-flow solver: a dynamic lookup walks an owner's keys once per operation and owner (2026-11-23)

**Review rule.** Under the charter decision "Pragmatic correctness"
(approved 2026-11-23), a counterexample that depends on code almost never
seen in real projects is advice, not a blocking finding. Examples are
rewriting an object's prototype, deleting a member and reading it back, a
computed key that names a special property, or an accessor defined on a
shared prototype after its receivers are in use. A wrong answer on ordinary
code remains blocking.

A solver complexity correction with unchanged answers. It continues
[the owner-sharing run](value-flow-owner-sharing-evidence.md), under the
charter decision "Capability F Part V: sequencing past the C-V0 gate".
Pre-change bytes: `HEAD` `8a99139`. Its sources equal the owner-sharing
run's candidate 3 (`git diff 7151e57 8608e6a -- src` hashes to `c7b0d41b…`,
as `c3.diff` does). So its debug bytes are `c9be76a6…`
(`.cc/temp/owner-sharing/c3-tsparse`), and its release bytes are `cb2651df…`
(`.cc/temp/perf-investigation/owner-accepted-release-tsparse`). Uncommitted.
Nothing here is a gate measurement, and no claim is made about the 30 s or
2 GiB limits.

This is candidate 6, which answers review rounds 1 to 4 (listed at the
end).

- Candidate 1 kept a walk per (operation, owner).
- Candidate 2 stopped a plain visit from examining every walked child.
- Candidate 3 fixed round 1's findings on cost and evidence.
- Candidate 4 creates a visit's new children in key order, counts the
  children a visit examines rather than those it selects, and fixes
  round 2's test and receipt findings.
- Candidate 5 makes that count structural: the walk's collections can be
  read only through accessors that count every entry they yield.
- Candidate 6 changes only test code. It makes the late tests late, asserts
  that they are, and pins the key-order sort.

The first-candidate evidence is candidate 1's, as dated in its sections:
the release build, the corpus diagnostic, and both counter runs on the
corpus. The token differential last ran on candidate 3. Candidates 4 and 5
differ from it only in the order new children are created, in how test
counts are taken and in test code. The strict comparison, the roots, the
CLI root and the oracle last ran on candidate 5. Candidate 6's source
differs from candidate 5's only in test code, so under owner ruling 1 its
checks are format, lint and the library root, which holds every changed
test.

## The measurement this answers

The counter build was `.cc/temp/dynamic-walk/walk-counters.patch` on
`HEAD`, in a temporary worktree that was removed afterwards. Its release
binary was `fc8b5708…`. It ran `module-const` once through `profile-run.sh`
with 780,000 ms, 14,000 MiB and sampling 0. It stopped in
`SemanticDeadline` at 781 s, after 2.31 T instructions retired, with a
13.2 GB peak. The record is in
`.cc/temp/perf-investigation/dynamic-walk-counters-module-const/`. Counters
printed about every 15 s. The window below runs from the first print after
minute 8 (485.9 s) to the last (745.3 s).

| Counter, in the window | Count |
| --- | --- |
| child accesses started by dynamic lookups | 141,003,489 |
| of those, the first for their (operation, owner, key) | 135,508 |
| of all started, past `Watches::first` | 10,776,692 |
| past `first`, with a receiver-dependent branch run | 10,531,921 |
| — R8a's transfer of the receiver | 9,141,183 |
| — a walk of the owner's prototypes | 2,746,234 |
| — a store into the receiver, or a `__proto__` getter or setter | 131,600 |
| — an accessor, or an arbitrary-key descriptor | 0 |
| past `first`, whose owner part ran | 1,749,404 |
| past `first`, adding an edge or a call while their owner part did not run | 0 |
| keys with a descriptor | 0 |
| dynamic runs on an allocation; of those, repeating an (operation, receiver, owner) that ran before | 1,719,613; 1,712,733 |
| keys iterated by those runs | 148,957,998 |
| prototype lookups the children pushed; processed; past `first`; adding an edge or a call; whose owner part ran | 21.3 M; 24.0 M; 357,138; 12,777; 14,040 |

These figures support the stated cause:

- Of 141 M child accesses, 0.1% were the first for their (operation, owner,
  key).
- No key had a descriptor, and no child called an accessor.
- Of the 9.0 M accesses past `first` whose owner part did not run, none
  added an edge or a call.
- For the 1.75 M whose owner part ran, the counter does not separate what
  the owner part added from what the receiver part added.
- The largest receiver-dependent branch, R8a's transfer of the receiver, is
  the operation's own edge by construction. Steps are interned by name and
  place, and a child keeps its operation's location, so the child's
  transfer has the same endpoints, step and filter.
- The prototype lookups the children pushed grew the graph in 12,777 of
  24.0 M processed. 14,040 ran an owner part. No counter separates growth
  without an owner part there.

The counters add one fact. 99.6% of the dynamic runs in the window repeat
an (operation, receiver, owner) that ran before. Each such run re-walks
about 87 keys, of which 92% are rejected by `first`. These are replays of
the operation's every-name watch, and 13.3 M lookups were pushed by public
changes in the window. So the walk must survive a replay and redo only
what the replay changed.

## What changed

**The walk is owner work.** `Watches` owns one `Walk` per dynamic
(operation, owner) (`solve/watches.rs`), beside the owner parts. It holds:
- every walked child;
- a set of their indices;
- the children whose access has a receiver part, in key order;
- the count of the owner's names it has seen;
- what replays changed since its last visit.

`Solver::dynamic_access` takes the walk out, visits, and puts it back.

- **A fresh walk** runs every key's child, in key order, as before.
- **A later visit** runs only the children with a receiver part, and the
  children of the names a replay marked as changed, merged in key order.
- **A plain visit** (nothing changed, no new name) examines only the
  children with a receiver part.

**The kind of visit matters only on an escaped owner.** A child's R8a owner
parts run only for an inherited visit, and only where the owner escaped
(`graph.escaped`), so there the first own and the first inherited visit
each run every child once. On any other owner both kinds read the same,
and an own visit followed by inherited ones walks the keys once. An escape,
a relink, a change without a name and a change of the arbitrary-key
descriptor mark `Changed::Every`. That clears the kinds walked, so each
kind runs every child again after it.

**A new name.** `Graph` keeps each owner's public names in the order it
gained them (`Graph::public_names_since`), beside the sorted set. A visit
compares the count with the walk's in constant time, and takes only the new
names from the end of that list. It sorts them by key, then creates their
children and adds them to the walk at that visit, in the order walking
every key for every receiver created them. So operation numbering, and the
order in which watchers replay, stay as before.

The fingerprint test pins the sort with `late_owner_stores(6, 12)`. There
the owner is awaited through two distinct async functions and then gains
`b0` … `b11` in one wave, not in key order. One visit of the walk finds
them (the test-only count of visits that found a new name is 1 in the
marking test, which uses the same program). Without the sort, that program
fails the fingerprint test (`red-c6-order.txt`).

Earlier candidates awaited the owner through one async function twice.
Every call of one async function shares its result, so the owner arrived
in the same round as `x`. With that device the same count is 0
(`red-c6-late.txt`), and the fingerprint test passed with and without the
sort.
A new child runs at once if it has a receiver part. Otherwise it runs at
the replay that the name's own named public change causes: every name an
owner gains queues one (`Graph::storage` for a field or accessor slot,
`Graph::record_own_definition` for a definition), and the operation's
every-name watch is replayed by it. Keeping the order costs one key per
public name in `Graph::public_order`.

**A replay marks what it changed, once per walk.** `Watches::replay`
forgets each replayed lookup as before. Then it marks the walk of each
replayed operation on the owner once (`Watches::forget_and_mark`), however
many receivers the operation has. Watchers are ordered by operation, so
this takes one comparison per lookup. A named change marks
`Changed::Names`: the name and the redefined public names. A forgotten
runtime key drops the walk. The next visit finds a changed name's child
through `exact_property`, which hashes the changed key: that is work due,
not work done. It classifies the child again and moves it into or out of
the receiver children by binary search over their keys. A walk taken out
while something is forgotten is not put back (`Watches::put_walk`).

**A receiver costs what depends on it.** A child has a receiver part when:

- the owner has a descriptor under its key: getter, setter or backing calls
  with the receiver;
- it is a load, and the owner has an arbitrary-key descriptor;
- it is a store under a key that is not skipped on every receiver. A
  store skips a data field or element on a key without a descriptor,
  except under `length` on an array receiver.

Two kinds of key are decided at each visit, as before, and visited with
each receiver:

- `__proto__`, when the key may spell it;
- a store's keys of the receiver's kind.

**Kept per receiver, and why it is safe not to repeat the rest.** The
operation's own parts are unchanged, and each still runs once per
(operation, receiver, owner):

- `first`;
- the every-name watch;
- the prototype walk;
- the arbitrary-key descriptor calls;
- R8a's transfer.

A data key's child needs no further receiver:

- **Owner parts.** They are gated per (child, owner) and owner state, as
  before.
- **The child's own watch.** The operation's watch replays the walk at any
  change of the owner, and that replay marks the changed names.
- **R8a's transfer of the receiver.** It is the operation's own edge.
- **The child's walk of the owner's prototypes.** It runs for the receiver
  that visits the child, and it reaches the same candidates for every
  receiver. Their owner parts are receiver-independent. Each other receiver
  reaches those candidates through the operation's own prototype walk.

**No key text is cloned or hashed to find finished work.** A plain visit
iterates only the receiver children. Key text is cloned or hashed only for
work that is due:

- a fresh walk's keys;
- a new name, once;
- a changed name, once per walk and replay, and only if the walk's mark
  does not already hold it;
- a changed child's descriptor;
- the per-visit `__proto__` and receiver-kind keys.

**Where the graph may differ.** The comparisons below find no difference,
and the fingerprint test below finds the same graph, in the same order, on
15 programs. Two rare shapes may still make a different graph, but not a
different answer:

- **An arbitrary-key descriptor on a prototype**, reached by an inherited
  key it lacks: only the first receiver's child calls that descriptor's
  getter, while every receiver's operation calls it with the same values.
- **A prototype cycle through a receiver:** R8a's load edge for one
  receiver may carry the operation's witness step instead of the child's.

A change on an owner that is processed between two receivers' visits
reaches the later receiver at the replay instead of at its visit. This can
change when an edge is made, not whether it is made. Review round 1 named a
third shape: an every-key mark consumed by an own visit of an escaped
owner, after which inherited visits did not rerun data children. Clearing
the kinds walked on `Changed::Every` removes it.

Not changed:

- what a dynamic lookup yields;
- the replay schedule;
- `Limits`;
- summary slots.

The test switch `Watches::every_owner_part` also walks every key on every
visit.

## Scaling shapes

These are in `solve.rs` beside the existing `assert_linear` tests. No
behavior changes, so no failing behavior test came first.

**Counters.** All test-only:
- `Counts::key_visits`: the keys a dynamic lookup visited on an owner;
- `Counts::walk_examined`: every name and walked child a visit looks at to
  choose them. The new and changed names are counted where the visit
  iterates them. The walk's own collections are private to `Walk`, and are
  read only through `Walk::children`, `Walk::receivers`, `Walk::add` and
  `Walk::set_receiver`, which count every entry they yield, add or probe.
  So any pass over the walked children is counted, however a visit
  chooses its children and whether or not it then runs them;
- `Counts::child_accesses`: the child accesses the visits started;
- `Counts::walk_marks` and `Counts::walk_mark_names`: the walks replays
  marked, and the names those marks examined.

**The shapes.** They use *n* receivers `{ __proto__: s_j }`. Their
prototypes are *m* owners `s_j` in turn, each with *f* data fields holding
an object, and optionally a getter `g` returning its receiver. In the
four-owner shapes `x` also holds each owner itself, so each owner is
visited both as its own receiver and as the receivers' prototype. That is
the reading taken of the brief's "each of the *n* receivers is itself one
of *m* distinct owners". `x` receives the values through one `await`, so
after the owners' definitions, and reads or stores `x[key]`.

`assert_walk_linear` checks three series, each at three sizes 64, 128 and
256: *n* = *f* together; *n* growing at *f* = 64; and *f* growing at
*n* = 64. Key visits and examined children must be linear. Child accesses
must be linear for reads, and none at every size for stores.

**Red, `vrun-6b5cc60f` (library root).** The tree was `HEAD` with only the
first counters and the first tests (`.cc/temp/dynamic-walk/red-solve.rs`,
`red-watches.rs`; output `red-output-2.txt`). All five shapes failed: key
visits grew faster than linearly as *n* and *f* doubled together. The two
late-definition tests passed there, as guards should. A first red run,
`vrun-e8cd1819` (`red-output.txt`), also failed both late tests. Their
expected sources had left out `w`, which the dynamic store puts into each
receiver's own unknown-key storage, where the dynamic read finds it. The
expectation was corrected; the solver was right.

**Red for the later fixes.** Each of these runs used `cargo test --lib` on
the candidate's sources with one defect put back.

- **Candidate 1's full pass on every visit** (candidate 2's sources with
  the visit choice forced to it; `red-c1-examined.txt`). All five shapes
  failed: examined children grew as 8,450 / 33,282 / 132,098 for the
  shared read.
- **Round 1's two cost defects** (candidate 3's sources, with a walk marked
  once per replayed lookup and own and inherited visits always told apart;
  `red-c3-review.txt`).
  - `definitions_queued_on_a_shared_owner_mark_its_walk_once_per_replay`
    failed: 12,288 / 49,152 / 196,608 names examined, against 192 / 384 /
    768.
  - `a_direct_and_an_inherited_visit_of_an_owner_walk_its_data_keys_once`
    failed: holding the four owners as receivers too cost 520 more child
    accesses at 64 fields and 1,032 at 128, against 0 at both.
- **A plain visit that scans every walked child** (candidate 5's sources
  with only the selection loop changed: it collects the receivers, scans
  `walk.children()` and keeps the receiver and changed ones, then sorts;
  the counting code is untouched; `red-c5-scan.diff`, `red-c5-scan.txt`).
  All five shapes failed on examined children while key visits stayed
  linear: 8,580 / 33,540 / 132,612 for the one-owner read, and 8,835 /
  34,051 / 133,635 for the getter shape.
  - Round 2 had found that candidate 3's counter counted only the selected
    children.
  - Round 3 found that candidate 4's counter still added a formula
    (`receivers + changed`), so a scan written differently would have gone
    uncounted.
  - Candidate 4's recorded red (`red-c4-scan.txt`) had changed the counting
    with the loop, so it did not show the shipped counter catching it.

| Test | Access | Before (red): key visits at *n* = *f* = 64, 128, 256 | After: key visits; examined children; child accesses |
| --- | --- | --- | --- |
| `receivers_of_one_shared_owner_read_its_data_keys_once_per_operation` | `x[key]`, *m* = 1 | 8,450 / 33,282 / 132,098 | 260 / 516 / 1,028; 390 / 774 / 1,542; 260 / 516 / 1,028 |
| `receivers_of_distinct_owners_read_each_owners_data_keys_once_per_operation` | `x[key]`, *m* = 4, owners also as receivers | 8,450 / 33,282 / 132,098 (without the owners as receivers) | 650 / 1,290 / 2,570; 975 / 1,935 / 3,855; 650 / 1,290 / 2,570 |
| `receivers_of_one_shared_owner_store_dynamically_without_visiting_its_data_keys` | `x[key] = w`, *m* = 1 | 4,290 / 16,770 / 66,306 | 195 / 387 / 771; 260 / 516 / 1,028; none |
| `receivers_of_distinct_owners_store_dynamically_without_visiting_their_data_keys` | `x[key] = w`, *m* = 4, owners also as receivers | 4,290 / 16,770 / 66,306 (without the owners as receivers) | 650 / 1,290 / 2,570; 975 / 1,935 / 3,855; none |
| `a_getter_beside_shared_data_keys_is_called_once_per_receiver_without_visiting_them` | `x[key]`, getter | 8,578 / 33,538 / 132,610 | 388 / 772 / 1,540; 519 / 1,031 / 2,055; 388 / 772 / 1,540 |

The "after" column gives key visits; examined names and children; child
accesses. It is candidate 5's, from `cargo test --lib -- value_flow::solve
--nocapture --test-threads=1` (`.cc/temp/dynamic-walk/existing-after-c5.txt`).
Every figure equals candidate 4's, and its key visits and child accesses
equal candidate 3's. The other two series of
each shape are printed there too, and they are linear.

**Stated answers.**
- **Reads** at *n* = *f* = 4: one result per field value, by line, and one
  `external_code` unknown (the built-in member). With *m* = 2 and the
  owners as receivers, there are 8 field values.
- **Stores:** each receiver's own unknown-key storage holds `w`. With one
  owner reached only through the receivers, the owner's does not. In the
  four-owner store, checked on the measured input with eight receivers,
  each owner is also a receiver, and its own unknown-key storage holds `w`
  too.
- **Getter:** one getter call per receiver (`implicit` holds 64 and 128). A
  further receiver costs the same at 64 and at 128 fields: 256 key visits,
  320 examined names and children and 256 child accesses per 64 receivers. Each
  receiver costs four key visits: its own name `then`, which the `await`'s
  resolution lookup reserved, and `g`, each visited twice, because creating
  the owners' unknown-key storage replays every watcher once (the replay
  schedule). The answer names each receiver by line, beside the field
  values.

**Owners as receivers.**
`a_direct_and_an_inherited_visit_of_an_owner_walk_its_data_keys_once`: with
64 receivers of four owners, holding the owners as receivers too adds no
child access: 650 against 650 at 64 fields, and 1,162 against 1,162 at 128.
Each owner also reads its own fields.

**Marking.**
`definitions_queued_on_a_shared_owner_mark_its_walk_once_per_replay`: `t`
receives the owner through two distinct async functions and stores *f* new
data fields on it in one wave. The marks examine 192 / 384 / 768 names at
*n* = *f* = 64, 128, 256. One visit of the walk finds the new names at each
size, and the test asserts at least one. Every late field's value reaches
the read.

**Late definitions.** Both tests use one owner with four receivers. The
owner gains a member under `[H]`, whose key arrives through three distinct
async functions. Each test asserts that at least one visit of a walk found
a name the owner gained after its first walk. The count is 2 in each, and
0 with the earlier device of one async function awaited three times
(`red-c6-late.txt`), under which both tests had passed with the member
present at the first walk.

- `a_data_field_defined_on_a_shared_owner_after_its_receivers_reaches_their_dynamic_accesses`:
  `d` holds the late field's value beside the others, and the store still
  creates on every receiver, not on the owner.
- `an_accessor_defined_on_a_shared_owner_after_its_receivers_is_called_for_each`:
  `d` holds each receiver, through the late getter. `seen` holds each
  receiver, through the late setter. There are eight accessor calls.

The run owner limited the required late tests to a data field, and allowed
the accessor test if the same device made it late at no extra cost. It
does: the same helper and assertion serve both.

**Unit test.**
`a_replay_marks_what_it_changed_on_a_walk_and_a_forgotten_key_drops_it`
(`watches.rs`) pins the marks:
- a named change marks its name and the redefined public names, but no
  private name;
- another owner's change marks nothing;
- a change without a name, a change of the arbitrary-key descriptor, an
  escape and a relink mark every key;
- a forgotten runtime key drops the walk;
- a walk taken out while something is forgotten is not put back.

**Same graph.**
`skipping_repeated_owner_parts_creates_the_same_graph_in_the_same_order`
has 15 programs, five of them added by this run:
- the shared owners with a getter, read and stored;
- the two late definitions;
- an escaped shared owner with a prototype of its own, whose keys' children
  walk that prototype for one receiver;
- late stores of twelve fields, found by one visit out of key order.

Each program is solved with sharing, and again with every owner part run
and every key walked on every visit. The two must give the same whole-graph
fingerprint and, since candidate 4, the same sequence of operations by
key, and they do. One intermediate version of candidate 3 created a new
name's child only at its replay. On the escaped-prototype program that gave
the same nodes and edges in a different order: the later child had a
higher operation number, and watchers replay in operation order. The order
list of public names restores it.

A 15th program, `late_owner_stores(6, 12)`, pins the key-order sort (see
"A new name"). Two earlier attempts at such a program did not make a visit
find new names, and were dropped.

**Existing shapes.** Every existing `assert_linear` shape passes. A full
line diff of the printed counted work against the owner-sharing run's
record (`.cc/temp/owner-sharing/existing-after-c3.txt`, the pre-change
bytes) finds three existing shapes changed. Nothing else changed.

| Shape | Counted work | Pre-change at 64 / 128 / 256 | Candidates 3 and 4 |
| --- | --- | --- | --- |
| `many_receivers_of_one_prototype_run_its_dynamic_read_once_per_field` | watch replays (printed) | 4,741 / 17,669 / 68,101 | 646 / 1,286 / 2,566 |
| `an_alias_of_many_escaped_routes_handlers_links_each_handler_once_in_linear_work` | worklist steps | 16,004 / 56,516 / 211,268 | 3,971 / 7,875 / 15,683 |
| `a_value_shared_by_many_escaped_routes_through_many_aliases_is_linear_work` | worklist steps | 15,033 / 54,585 / 207,417 | 3,000 / 5,944 / 11,832 |

Why each changed:

- **The watch replays** fell because a later receiver no longer registers a
  watch per data key's child, so a change replays fewer watchers. These
  were the replays the owner-sharing run recorded as growing superlinearly
  under "Found, not changed".
- **The worklist steps of the two alias shapes** fell by exactly their
  dynamic key visits. The walk takes one step per visited key, and before
  the change each replay of their dynamic read walked every key again.
  Their key visits went from 12,480 / 49,536 / 197,376 (aliases of routes)
  and 12,416 / 49,408 / 197,120 (shared value) to 447 / 895 / 1,791 and
  383 / 767 / 1,535. Those figures are from a temporary print in both trees
  (`.cc/temp/dynamic-walk/alias-key-visits-pre.txt`, `-c3.txt`). At 64, the
  fall in steps equals the fall in key visits: 12,033 for both shapes.

Their tests printed the steps without asserting them, because the steps
were quadratic. They now assert them linear
(`assert_linear_escape_work(..., true)`).

## Comparison with the pre-change bytes

Candidate 5 is debug `0e106bf5…` (`.cc/temp/dynamic-walk/c5-tsparse`), with
source diff `eb92d17b…` (`c5.diff`). The earlier candidates were:
- candidate 1, debug `26c991d5…`, diff `35a7682c…`;
- candidate 2, debug `7670e8d9…`, diff `ff20691a…`;
- candidate 3, debug `7dfd15cc…`, diff `8569b539…`;
- candidate 4, debug `ddc9b258…`, diff `81a46b39…`.

- **Strict, 3,144 requests, candidate 5.** `strict-compare.mjs` ran the
  candidate against V4d's records, as in the owner-sharing run
  (`.cc/scripts-dynamic-walk/`; `strict-c5.json`, `.jsonl`). The pre-change
  side was not run: owner-sharing's report for these bytes
  (`.cc/temp/owner-sharing/strict-c3.json`, `c9be76a6…`) lists every
  difference from the same records. `same-as-c3.mjs`
  (`strict-c5-vs-pre.json`) finds the two reports equal: 3,108
  byte-identical requests, 0 layer-1 differences, the same 36 requests with
  the same messages per unknown, 0 path differences and 0 `Internal`.
  Compared directly, all 3,144 kept whole outputs equal the pre-change
  bytes' outputs (`.cc/temp/owner-sharing/strict-c3.jsonl`), byte for
  byte. Candidates 1 to 4 gave the same (`strict-c1-vs-c3.json`,
  `strict-c2-vs-c3.json`, `strict-c3-vs-pre.json`, `strict-c4-vs-pre.json`).
- **Token differential, 9,962 requests, candidate 3.** These are V4d's
  sample (9,218) and V4e-1's (744). The pre-change side was not run: the
  owner-sharing run's records of the same bytes,
  `.cc/temp/owner-sharing/token-c3-*-sample.jsonl` (`c9be76a6…`), are its
  whole outputs. The candidate's records are
  `.cc/temp/dynamic-walk/token-c3-*-sample.jsonl`, and the layers are in
  `token-layers-c3-vs-pre-*.json`. All 9,962 are byte-identical. Candidate
  1's run (`token-c1-*`, `token-layers-c1-vs-c3-*`) found the same.
  - Each token run took longer than the brief's limit of about fifteen
    minutes per job: 1,436 s on candidate 1 and 1,548 s on candidate 3.
  - It was not run again on candidates 4 and 5. They change only the order
    in which a visit creates new children, how test counts are taken, and
    test code.

No outcome, result, unknown, message or witness path changes, and no request
fails with `Internal`.

## Corpus diagnostic (candidate 1)

`module-const` ran on candidate 1's release binary (`05b923be…`) through
`profile-run.sh` with 900,000 ms, 14,000 MiB and sampling 0. The first
attempt (`dynamic-walk-c1-module-const`) was killed about three minutes in,
when the working session ended. It produced no result. The second
(`.cc/temp/perf-investigation/dynamic-walk-c1-module-const-2/`) ended in
`SemanticDeadline` at 901 s, after 3.39 T instructions retired, with a
12.5 GB peak footprint. It did not finish, so the other five roots were not
run, and V4e carries no new status line. For comparison, the pre-change
bytes ended at 3,601 s after 15.3 T instructions, and V4d's bytes answered
after 426 G. No corpus diagnostic ran on candidates 2 or 3.

### Where the time now goes (candidate 1, 127 s to 282 s)

The counter build `.cc/temp/dynamic-walk/where-counters.patch` (candidate 1
with times and counts per worklist branch and per walk visit kind; release
`where-counters-release-tsparse`) ran `module-const` with a 720 s deadline.
It too was killed when the working session ended, at about 282 s. The
window is therefore its prints from 126.6 s to 281.9 s
(`.cc/temp/perf-investigation/dynamic-walk-where-module-const/`). That is
earlier than minute 8, and earlier than the minutes 10 to 12 that the
brief's profile covered. The timers add their own cost.

| In the window | Share of wall time | Count |
| --- | --- | --- |
| exact lookups popped | 39.6% | 66.3 M |
| dynamic lookups popped, their walks included | 33.5% | 14.8 M |
| — the walk, child accesses included | 21.7% | 5.38 M runs |
| public changes | 13.0% | 1.39 M |
| — `Watches::replay` itself | 8.9% | 22.0 M lookups pushed |
| arrivals (`graph.pending`) | 8.8% | 4.38 M |

What this window shows:

- **The walk's key work fell.** Each dynamic run visits 1.7 keys (9.04 M
  key visits, 8.44 M child accesses), against about 87 on the pre-change
  bytes after minute 8.
- **Visit kinds.** Of the 5.38 M runs:
  - 4.01 M were plain visits;
  - 1.30 M followed a named change;
  - 63.8 k followed a change of every key;
  - 3,655 were fresh;
  - 36 were the first of their kind;
  - 80.4 k found new names.
- **Processing popped lookups took 73.1% of wall time.** The timer
  classifies a lookup by its operation, not by what queued it. So it does
  not tell how much of that time replays caused.
- **What the counts tie to replays.** 5.38 M of the 5.38 M dynamic runs
  repeat an (operation, receiver, owner) that ran before. Public changes
  pushed 22.0 M of the 81.1 M lookups popped in the window.
- **Candidate 1's full pass is in the walk's 21.7%.** On each plain visit
  it passed over every walked child, about 87 per run. That is the per-key
  work candidate 2 removes.

These figures do not establish what dominates after minute 8 on
candidate 3.

## Receipts

Candidate 6. Its source diff hashes to `e656b94e…` (`git diff -- src`,
`.cc/temp/dynamic-walk/c6.diff`), before and after the checks. It differs
from candidate 5 only in test code:
- the late fixtures;
- their assertions;
- a test-only counter;
- one fingerprint program.

Under owner ruling 1, its checks are those the edits touch:

| Check | Receipt |
| --- | --- |
| format | `vrun-ea5276da` |
| lint, determinism guard included, with these documents | `vrun-f2afd090`; after the receipts were written, `vrun-fe4e5d77` |
| library root `src/lib.rs`, which holds every changed test | `vrun-4177571b` |

Candidate 5's checks ran on `eb92d17b…`:
- format, `vrun-746c4b19`;
- lint, `vrun-1bcf8b51`, and with its documents `vrun-8902aaff`;
- the roots in three jobs, `vrun-9d555d3a`, `vrun-8d7ff78c` and
  `vrun-7ddefcac`;
- the CLI root, `vrun-d372d7c3`;
- the library root, `vrun-f1c3c8de`;
- the oracle, `vrun-e05cab26`, 30 of 30 executed;
- the strict comparison, above.

Candidate 4's checks ran on `81a46b39…`:
- format, `vrun-a2815cb8`;
- lint, `vrun-366dd31f`, and with its documents `vrun-96127e0a`;
- the roots in three jobs, `vrun-068cb5f8`, `vrun-2a7ce914` and
  `vrun-7ee5d741`;
- the CLI root, `vrun-652ca57c`;
- the library root, `vrun-c82984ba`;
- the oracle, `vrun-2c840090`;
- the strict comparison.

Candidate 3's checks ran on `8569b539…`:
- format, `vrun-2d18db08`;
- lint, `vrun-f586c846`, and with its documents `vrun-aeeb94a8`;
- the roots, `vrun-25f6402f`, in one job of 23 min 8 s, over the brief's
  limit (candidate 4 splits them);
- the CLI root, `vrun-407e1aa0`;
- the library root, `vrun-e7dfd47f`;
- the strict comparison and token differential, above.

Its oracle run, `vrun-6656a561`, was cancelled when the working session
ended, without a verdict. No other oracle run exists for candidate 3.

Candidate 2's checks ran on `ff20691a…`:
- format, `vrun-bad926ff`;
- lint, `vrun-dd04713a`, and with its documents `vrun-17f691d3`;
- the roots, `vrun-3c82dbcc`;
- the CLI root, `vrun-b0a7ea13`;
- the library root, `vrun-c5efb381`;
- the oracle, `vrun-cce15dfa`;
- the strict comparison.

Candidate 1's checks ran on `35a7682c…`:
- format, `vrun-4e0064b1`;
- lint, `vrun-b335992e`. The first lint run, `vrun-c703eb0b`, failed on
  iteration sites that did not justify their order; they now do in place;
- the roots, `vrun-e38148e8`;
- the CLI root, `vrun-7495f7e5`;
- the library root, `vrun-bcde19ed`;
- the oracle, `vrun-63ddf9b8`;
- the strict comparison and token differential;
- the release build, `05b923be…` (`.cc/temp/dynamic-walk/c1-release-tsparse`);
- the corpus diagnostic and its counter run.

The binder and parser are unchanged, so the whole suite was not run.

## Review round 1

1. **Adding one name scanned every unchanged key.** Candidate 2 found new
   names by scanning the numbered name map, merged every old child into a
   new vector, and rebuilt the receiver positions. New names are now the
   end of `Graph::public_order`, found in constant time, and the walk's
   children are no longer rebuilt.
2. **A replay marked one walk once per receiver.** It now marks each walk
   once (`Watches::forget_and_mark`; the marking test).
3. **An own visit followed by inherited ones walked a data-only owner
   twice.** The kind of visit now matters only on an escaped owner, and a
   change of every key clears the kinds (the owners-as-receivers test; the
   four-owner shapes now hold the owners as receivers).
4. **The store shapes skipped their child-access assertion.** They now
   assert none at every size.
5. **The baseline counter cannot show that no receiver part added
   anything.** The claim is now what the counter measured: none, for the
   accesses whose owner part did not run.
6. **The corpus evidence attributed more time to replays than the timer
   distinguishes.** "Where the time now goes" now separates what the timer
   measured from what the counts tie to replays, and dates its window.
7. **Existing shapes.** All three changed shapes are reported with figures
   and reasons, and the two alias shapes assert their steps.

Advice taken:
- what happens to a newly public name, here and in the code comments;
- the third graph shape, removed rather than listed;
- the corpus figures dated to candidate 1, here and in the plan;
- the prototype-lookup growth no longer called owner reads.

## Review round 2

1. **The examined counter counted selected children.** It now counts every
   name and child a visit looks at, whether or not it runs them. Put back,
   candidate 1's pass fails all five shapes (`red-c4-scan.txt`).
2. **The four-owner store checked its answer on a different input.** It
   now checks the measured input: each owner held as a receiver holds `w`
   in its own unknown-key storage.
3. **Candidate 3's oracle was cancelled, and the receipts held
   placeholders.** Candidate 4's oracle ran to a verdict, and the receipts
   are filled.
4. **The evidence overstated keeping child operation numbers.** A visit now
   sorts its new names by key before creating their children, and the
   fingerprint test compares the sequence of operations. The evidence says
   that no test program makes one visit find two new names.
5. **The 39-root job ran 23 minutes.** Candidate 4 runs the roots in three
   jobs. The token differential's runs also exceeded the limit, as the
   comparison says.
6. **The round was submitted unfinished.** This one is not.

Also fixed: two tests of one name and size, solved at once, could share a
temporary project directory; the directory name now carries a counter.

## Review round 3

1. **The examined counter could miss a full scan on every receiver.** It
   added a formula for the plain visit. The walk's collections are now
   private to `Walk` and counted as they are read. The recorded red changes
   only the selection loop, to the round's scan, and fails all five shapes
   (`red-c5-scan.diff`, `red-c5-scan.txt`).

Advice: pinning the key-order sort with the marking program was tried. That
program does not make a visit find new names (see "A new name").

## Review round 4

Owner ruling 1 bounded this round to two findings.

1. **The late-definition tests defined the member before the receivers'
   walks.** Their key had been awaited through one async function three
   times, so it arrived with `x`. It now arrives through three distinct
   async functions. Both tests assert at least one visit that found a name
   gained after the owner's first walk: 2 in each, and 0 with the old
   device (`red-c6-late.txt`). The accessor test is kept, since the same
   device makes it late at no extra cost.
2. **The marking evidence gave an event order its trace did not record.**
   The marking program now awaits the owner through two distinct async
   functions, and its test asserts a visit that finds the new names (1 at
   each size). "Marking", "Late definitions" and "A new name", and the
   comments on `late_owner_stores`, `late_owner_member` and the marking
   test, now say only what that count shows. "(equal)" is gone from the
   scaling table's heading.

Advice taken: the fingerprint test pins the key-order sort with
`late_owner_stores(6, 12)`, which fails without the sort
(`red-c6-order.txt`). Advice recorded under the V7 entry of
`docs/flow-plan.md`: the owner-sharing run's late-change test uses the old
device.

## Surfaces

No flag, help text, exit code, output, message or editing contract changes,
and no answer changes. So `SKILL.md`, `SHARED_AGENTS_BLOCK.md`, `COMMANDS.md`
and `docs/cli-reference.md` are untouched. Out of scope and unchanged:
- a summary slot for dynamic reads;
- the container of value sets;
- node layout;
- fact collection;
- cycle collapsing;
- the accumulator shape of V4e-1;
- the replay schedule, including the late replay of queued prototype
  definitions;
- `Limits` and the budget rule;
- V4e-2 and later;
- selection roots.
