# Value-flow solver: a public change replays no lookup (V4p-1, 2026-11-23; candidate 7 of 2026-11-24)

Increment V4p-1 of [the plan](flow-plan.md#v4p-property-access-under-the-adopted-assumptions),
under the charter's adopted simplifying assumptions 1 to 6. Pre-change bytes:
`HEAD` `05227b4` (documents only beyond `96335f3`), release
`.cc/temp/perf-investigation/walk-accepted-release-tsparse`. Uncommitted.
Review rule as in the [key-walk evidence](value-flow-dynamic-walk-evidence.md):
a counterexample that depends on code almost never seen in real projects is
advice. No claim is made about the 30 s or 2 GiB limits.

## The rule and what changed

A public change of an object (a name, a definition, data or a descriptor it
gains) runs no lookup again. `Solver::propagate`'s public-change branch now
only copies the changed own name into the copies of its owner
(`copy_owners`, V4e). What ordinary code needed from a replay arrives as
follows (rows of the ledger below):

- **Later names under a dynamic key (L2).** Each owner that a dynamic load
  visits has one field union (`Graph::own_fields`): a node that the field of
  every public own property of the owner flows into, those it has and each
  it gains later (`Graph::join_union`), but no slot a read only reserved. A dynamic load reads it once per
  (operation, owner), in its owner part. A dynamic store needs no data name:
  it creates on the receiver. Copies (spread, JSX spread, rest) keep V4e's
  mechanism: a public change copies the changed name, once per (copy,
  owner, change), which runs no lookup.
- **The key walk.** A dynamic lookup's walk of an owner now holds only the
  children that need the receiver or are not plain data: keys with a
  descriptor (getter, setter, backing) and keys the owner's kind does not
  hold as data or elements (a function's `name`, an array's `length`, a
  store's special writes). It is chosen once per (operation, owner) from the
  owner's names and kept until an escape, a relink or a runtime key forgets
  it. Data keys have no child. A name that needs a child and that the
  owner gains after the walk chose its children (a RegExp's getter-only
  `flags`, reserved by a later read) gets it in the finishing pass,
  `Solver::complete_walks`: once, for each receiver whose lookup visited
  the owner, so each walk ends with the names its owner has at the end, as
  when public changes ran it again. Each child is new; no lookup runs
  again (candidate 3).
- **Late key bits (L10).** A protocol or resolution lookup that ran before
  a key could spell its name (`then`, `constructor`, `Symbol.iterator`)
  waits on its owner's keys (`Solver::keys_arrived`): when the bit arrives,
  from a dynamic store or from external code after an escape, the lookup's
  value reads the owner's unknown-key field, and a decided `async_result`
  becomes a deferral (candidate 3).
- **Syntactic members (L3).** The facts install every class and
  object-literal member with a literal key before solving, accessors with
  their function already in the accessor's slot, so no lookup can run before
  them. Instance fields are initialized at construction before the receiver
  edge (`Solver::dispatch`), and static fields at the class's own arrival.
- **A class's `name` and `length` (L6).** A read that finds them not yet
  defined reads the computed value and the field (`Property::replaceable`),
  so a definition made later, such as a field on a base constructor's
  replacement, arrives along the field's edge.
- **Private names (L8).** A private lookup that finds no definition on its
  receiver waits for one (`Solver::private_waiting`); a private definition
  is no public change and goes to its own queue
  (`Graph::next_private_definition`), which completes each waiting lookup
  once (`Watches::wake`).

Removed as dead: `Watches::replay`, the per-name watcher tables and `Reads`
(an escape or relink runs every lookup that visited the owner, one set per
owner), the walk's marks (`Changed`), its name count, receiver index and
visit kinds, `Graph::redefined`, `Graph::public_order` and
`public_names_since`, `Graph::key_may_be` and the change `Graph::delete_key`
queued. Kept for V4p-2: the watcher sets that escape and relink use, owner
parts, `replay_property` for runtime keys, and the relink path.

Replays not caused by a public change are unchanged: an escape, a relink
(`__proto__` store) and a runtime key resolved or widened late.

## The ledger

Every piece of owner state that a lookup reads, what changes it after the
lookup ran, and how the later state reaches the lookup now. "Lookup" covers
`Solver::access` (exact and dynamic, the iteration protocol's and the
resolution probes' reads, conversion hooks' reads), `dynamic_access`,
`private_access`, `json_access`, and the copy path (`copy`, `copy_key`,
`copy_unknown_descriptor`), which reads an owner without a lookup.

| Row | Owner state the lookup reads | What changes it later | Now |
| --- | --- | --- | --- |
| L1 | values of the owner's fields, unknown-key field and elements | stores, definitions, copies, external writes after an escape | along the edges the lookup made when it ran; never needed a replay |
| L2 | the owner's own properties, which a dynamic lookup and a copy enumerate (`Graph::own_property`: a definition, own data, a descriptor or a collision; the own data an allocation creates with its object, RegExpAlloc's `lastIndex` and a template object's `raw`, is recorded as own data by `Graph::initial_data`); and the names a dynamic walk takes its children from (every public name, a reserved one included, as before V4p-1) | stores, instance and replacement-receiver initializations, computed-key data members, copies' definitions; for a walk, also a slot a later read reserves | a dynamic load reads the owner's field union (`Graph::own_fields`), which a field joins once it is an own property (`Graph::join_union`); a copy copies each later own property at its public change (V4e's `copy_owners`); neither takes a slot a read only reserved (need 3, below). A name that needs a child of the walk and arrives after the walk chose its children (a special write on the owner's kind, such as a RegExp's getter-only `flags` that a later read reserves) gets one in the finishing pass, once, for each receiver that visited (`Solver::complete_walks`, candidate 3). That pass examines only the owner's descriptor keys and a fixed list of special spellings (`facts::special_names`), never its plain data names, so it costs the same however many data names arrive (candidate 4). An own `__proto__` field joins no union: a dynamic load reads it only where its key may spell `__proto__` (row 14, candidate 4) |
| L3 | descriptors under a public key: getter, setter, auto-accessor backing | none for a literal key: the facts install every class and object-literal accessor with a literal key, its function in its slot, before solving; an accessor under a computed key is installed when its key is resolved, while solving | literal key: present before any lookup; backing: the existing wait list (`pending_backing`); computed key: **removed** under the charter's removal rule, not assumption 2, which such syntax does not violate (the corpus's `src` has no accessor under a computed key; keeping it needs the removed replay); its answer can be `complete` with no result |
| L4 | the arbitrary-key descriptor (`descriptors[None]`) | an accessor under a computed key that widens while solving | present ones are called; later: **removed** with L3 |
| L5 | own data (`has_own_data`): a store's own-data cutoff, the admission of a deferred special write, data beside an accessor (`field_data`) | a store, a data definition | **dropped** (the brief's "own-data cutoff that changes after a store"; data beside an accessor is assumption 2) |
| L6 | own definitions (`defined`): a class's `name` and `length` (`DefinedOrComputed`, `DefinedOrDeferred`) | a definition of the name while solving: a static or instance field on a base constructor's replacement, a computed-key static member | loads: read the computed value and the field (`Property::replaceable`), so a later definition's value arrives along the field's edge; stores: **dropped** with L5 |
| L7 | guaranteed presence (`definite`, `deleted`, escape) for a store's prototype cutoff and the `__proto__` setter | a computed-key member whose key resolves exactly while solving (`Solver::access` calls `Graph::definite` for `Operation::Define`): a data member of an object literal, a method of a class (on its prototype) or a static method (on the class); `delete`; an escape | the computed-key definition: a store that visited the owner before keeps its traversal of the owner's prototypes, setter calls included (a superset). What it misses is the own-data branch the definition would have given it there: with own data the store creates on its receiver (`Solver::store_data`); without, it does so only where its chain ends at a built-in prototype, and not where the chain ends at an inherited accessor, as an `extends` chain to a base class's setter can. That is row L5's own-data cutoff, dropped with it. `delete`: **dropped** (assumption 4). Escape: unchanged replay |
| L8 | private definitions and descriptors on the receiver | an initialization on a receiver that reached the lookup first (a base constructor's replacement); the receiver's escape | a waiting list (`Solver::private_waiting`, `Graph::next_private_definition`): the lookup waits once and completes once. The lookup is also watched on its receiver, so the receiver's escape runs it again, as before (L12) |
| L9 | collisions (`collided`) | a runtime collision: data replacing an accessor on a replacement receiver | **dropped** (assumption 2) |
| L10 | possible-key bits of the owner's keys slot (`then`, `constructor`, `Symbol.iterator`), read by protocol and resolution lookups and `nonstandard_promise` | a computed or dynamic key value that arrives later, including bits external code delivers after the owner escaped and its escape replay ran | a waiting list per owner (`Solver::keys_arrived`, candidate 3), completed where the public change a new key used to queue ran those lookups again: after lookups and arrivals have drained, so an escape's own deferral and its reason come first (candidate 4; candidate 3 completed on arrival, and an escaped promise's deferrals changed reason, review round 3): a protocol or resolution lookup that ran before a key could spell its name now reads the owner's unknown-key field, the one thing such a key adds to it, and a decided `async_result` whose `then` or `constructor` a key now spells becomes a deferral, as `nonstandard_promise` would have found. Candidate 2 dropped these under assumptions 3 and 5; an escaped `import()` promise lost its `unsupported_semantic_form` deferral (review round 2) |
| L11 | prototype links and their values | a link's value arriving; a `__proto__` store (relink) | arrivals at the links slot push the new candidate (unchanged); relink: unchanged replay |
| L12 | escape | the owner's escape | unchanged replay |
| L13 | the operation's key | a runtime key resolved or widened late | unchanged (`replay_property`) |
| L14 | allocation kind, unknown reason, JSON and enum kinds, module namespaces, `any_key_literals` | nothing | fixed |
| L15 | the actual receiver's own descriptor, for a store reached through a prototype | the receiver gaining an accessor later | **dropped** (assumption 2) |
| L16 | an `async_result`'s definitions and links after its resolution was decided | a definition or link after `decide` | links: unchanged; definitions: **dropped** (assumption 5) |
| L17 | conversion hooks (`Symbol.toPrimitive`, `valueOf`, `toString`) found by exact loads | a hook stored or defined later | data hooks: along edges (L1); a hook installed as an accessor later: **dropped** (assumptions 2 and 6) |
| L18 | the iteration protocol's `Symbol.iterator` read | an iterator stored later | data: along edges (L1); through a computed key: L10 |
| L19, **a read reserves no name** (owner ruling 1; a correction) | the names a copy copies (`Solver::copy_key`) | a read of an absent name creates its field slot, which before V4p-1 made the name a public change that copies followed | a copy copies own properties only (`Graph::own_property`); a slot a read only reserved is no name. On `module-const` (candidate 1's counter run) 1,752,266 of 17,999,290 copied names were such slots. Shown program, where the pre-change answer was partial without need: `const options: { title?: string } = {}; const peek = options.title; const view = { ...options, get title() { return "local"; } }; const got = view.title;` gives `got` partial, `"local"` and an `unsupported_semantic_form` collision at the spread, before; complete, `"local"`, now |

## Mechanism for later names: why a field union

Two candidates were allowed. A per-owner list of dynamic operations,
notified of each new name, keeps a child per (operation, owner, name): its
cost is per name and per operation, and each child is an exact operation in
`graph.properties` with lookups of its own. The field union costs one
node per dynamically read owner, one edge per field of such an owner and one
edge per (operation, owner), and a load no longer creates a child for a data
key at all. Both are per (operation, owner) and per name, not per receiver
and change. The union was chosen because it also removes the per-key walk
for loads, which the spike's sizes put among the largest remaining costs
(10.8 M owner parts, 88,600 walks). tsz's memoized ancestor order
(`crates/tsz-solver/src/classes/inheritance.rs:17`, survey
`tsz-survey-2026-11`) summarizes prototype chains; it is not needed for
names, and static chains are V4p-2's.

What the union gives up: a dynamic load's witness path now reads
`field_store` into the owner's field, then the load's `unknown_key_load`
step, without the `field_load` step naming the key; and the walk no longer
adds each data child's own built-in read at the load's site, so such a
site's `external_code` unknown carries the dynamic read's message only.

## A slot a read reserves is not a stored name (need 3)

**Measured.** A throwaway counter patch on candidate 1's sources before this
fix (`.cc/temp/v4p1/need3-counters.py`, on source diff `74c461f9…`;
release `d718a9eb…`) ran `module-const` once through `profile-run.sh`
(900,000 ms, 14,000 MiB, sampling 0;
`.cc/temp/perf-investigation/v4p1-need3-counters-module-const/`). It
answered `partial`:

| Counted to the end of solving | Count |
| --- | --- |
| names a copy copied (`copy_key`) | 17,999,290 |
| — of those, a slot only a read had reserved | 1,752,266 (9.7%) |
| public changes | 2,529,306 |
| — of those, naming a slot only a read had reserved | 185,983 (7.4%) |
| field unions; edges into them | 11,552; 168,251 |

Each reserved name a copy copies becomes a definition on the copy's
target, which later copies of that target copy again. **Judged material**,
so copies and dynamic loads now follow own properties only
(`Graph::own_property`: a definition, own data, a descriptor or a
collision), and creating a slot is no longer a public change. A copy skips a
reserved name (`Solver::copy_key`), and a field joins its owner's union only
once it is an own property (`Graph::join_union`, candidate 2; candidate 1
joined every field, and the 168,251 edges above counted reserved ones too).
A reserved slot holds no value of its own; what an escaped owner's external
writes put into it, the owner's unknown-key field carries too, and both the
copy and the dynamic load read that field. Own data an allocation creates
with its object, which no store or definition records, is recorded by
`Graph::initial_data` (RegExpAlloc's `lastIndex`, a template object's
`raw`); candidate 1 missed it, and a spread of a RegExp literal lost its
`lastIndex` (review round 1).

## Tests

Test first. The counters are test-only (`watches::Counts`): `lookups_run`
(lookups past `Watches::first`); `public_change_lookups` (lookups queued
while a public change is processed, measured as the growth of the lookup
queue across that branch); `early_accessors` (accessor calls registered
before any arrival at the accessor's slot was processed, by slot kind, key
and owner); `early_field_reads` (exact data loads run while the field held
no value, by owner and key); `late_copied` (names a copy first copied at a
public change of their owner, by key and owner); `first_visit_names` (per
dynamic (operation, owner), the owner's own properties at the first visit,
computed once); and `walk_names_examined` (names a walk examined to choose
its children). Candidate 1's order counters were looser: they counted every
public change a copy received and any growth of an owner's names, and an
`early_accessor_calls` of zero did not show that a lookup ran first (review
round 1); candidate 2 replaces them with these.

**Red on the pre-change code** (`HEAD` with only the counters and the new
tests, `cargo test --lib`):
- `receivers_of_one_class_gaining_late_fields_run_their_lookups_once`
  (*n* instances of one class read through `x.f0`, `x[key]` and `{ ...x }`,
  then *m* late fields on the shared prototype and *m* on the first
  instance, through three distinct async functions; three series as in
  `assert_walk_linear`): lookups run 27,439 / 103,983 / 404,527 at
  *n* = *m* = 64, 128, 256, of which 26,651 / 102,427 / 401,435 were queued
  by public changes. A first version that shared one async chain between
  the two late owners failed the same way (52,910 / 204,078 / 801,326).
- `a_copy_copies_stored_and_defined_names_but_not_a_slot_a_read_reserved`
  (need 3): the spread's own names were `d, q, r, then, y`, against `d, y`
  (`then` is the slot `await`'s probe reserves).
- The two behavior tests below passed on the pre-change code, as they
  should; their order assertions are described with them.

**After** (candidate 1): the scaling test runs 465 / 913 / 1,809 lookups
together, 465 / 721 / 1,233 as receivers grow and 465 / 657 / 1,041 as
fields grow, and no public change queues one. Every late field reaches the
dynamic read, `x.f0` gets the prototype's `f0`, and `s.h0` the instance's
`h0`.

**Behavior, final answers through `Project::load` and the search.**
- `syntactic_members_are_found_by_reads_and_stores_run_before_their_values_arrive`:
  an object literal and a class (static members, at the top level), and
  three instances through the class's prototype (in a function declared
  before the class), each with a getter returning its receiver, a setter
  recording it, a method and a data member. The getters return each
  receiver, the setters record each one, and methods and data members are
  found; so do a getter read and a setter store directly on two further
  object literals, and data members whose values arrive through calls.
  Order, per accessor and per member: the class's static getter and setter
  and the two literals' getter and setter were each called before the
  arrival at their slot was processed (four entries of `early_accessors`,
  asserted by kind, key, owner kind and owner line), and `d` of the class
  and of a literal were read before their values arrived (exactly those two
  owner and key pairs, among fields that hold a value at the end). The
  facts install every accessor, its function already in its slot, before
  solving, so a lookup can run before the accessor's arrival but never
  before the accessor. Two derived classes share the class's static
  accessors through their constructor chain, beside the three instances
  that share its prototype; both groups are checked by their answers
  (each receiver is returned by the getter and recorded by the setter).
  In the program's own order a receiver reaches a shared owner only after
  the arrival at its accessor's slot, because the chain's link is
  processed later. So the test solves the program again under a test-only
  schedule that delays every arrival at an accessor slot until nothing else
  is pending (`Solver::delayed`), and asserts that the getter and the setter
  were each called, before their slot's arrival, for exactly the class and
  its two derived classes (static accessors) and exactly the three
  instances (prototype accessors); the answers are the same under it.
- `a_field_stored_after_a_dynamic_read_a_spread_and_a_rest_ran_reaches_all_three`:
  an object and three instances of a class, read under a dynamic key,
  spread and destructured with a rest, before a field arrives late on the
  object, on each instance and on their shared prototype. The dynamic reads
  get the late values (the prototype's included), and the spread and the
  rest get the own ones. Order, per field, owner and operation: `o[key]`
  first visited `o` before `late` was an own property of it, and `x[key]`
  first visited the prototype before its `late` and each instance before its
  `own`; and each copy, identified by its line, first copied exactly
  `late` of `o` (the spread and the rest of `o`) and `own` of each of the
  three instances (the spread and the rest of `x`) at a public change after
  it ran: eight (copy, name, owner) entries, so neither copy can have seen
  the field when it first ran (the rest's excluded `a` and the literal's
  own `a` are not among them).

**Red without each mechanism** (candidate 1 with the union's edge, the
private wake-up and the `name`/`length` double read switched off; patch
reverted, source hash checked): the late-field test and the scaling test
fail on their answers; of the existing tests, the walk shapes' answers,
`a_data_field_defined_on_a_shared_owner_after_its_receivers_reaches_their_dynamic_accesses`,
six of `value_flow_dynamic_keys` (among them
`second_origin_widens_and_later_public_fields_stay_live` and
`later_definitions_replace_language_created_properties_on_actual_receivers`)
and two of `value_flow_regexp` (among them
`constructor_replacements_private_stamps_and_actual_this`) fail. The
syntactic-member test passes either way: its mechanism is the facts'
order, which predates this change. Under the spike's bare switch (no
replay and none of these mechanisms) 6 library tests and 12 root tests had
failed (`.cc/temp/v4p1/spike-tests/`).

**Other new unit tests** (`watches.rs`): an escape or a relink forgets
exactly the lookups that visited the owner; a woken private lookup runs
once more; a walk is kept until an escape, a relink or a forgotten runtime
key drops it.

**Review round 1, each red without its fix** (candidate 2 with the fix
switched off by a throwaway patch, reverted and the source hash checked):
- `a_spread_copies_the_initial_last_index_of_a_regexp_literal`
  (`value_flow_regexp`) and `a_spread_copies_a_template_objects_own_raw`
  (`value_flow_tagged_templates`): `{ .../x/g }.lastIndex` keeps the
  computed initial value, and a spread of a template object keeps `raw`,
  as on the pre-change bytes (`Graph::initial_data`).
- `an_escape_runs_again_the_private_lookups_that_visited_its_owner`: a
  private read on an initialized instance is among the lookups its escape
  runs again (the private lookup's watch on its receiver).
- `a_dynamic_read_takes_own_properties_but_not_a_slot_a_read_reserved`:
  with `o.optional` read before or after `o[key]`, the union holds `a` and
  `b`, not `optional`.

**Review round 2, each red without its mechanism** (candidate 3 with
`keys_arrived` and `complete_walks` switched off by a throwaway patch,
reverted and the source hash checked):
- `a_promise_that_escapes_after_its_await_was_decided_stays_a_deferral`
  (`value_flow_async_modules`): `import()`'s promise reaches external code
  only after `await p` was decided; `mod` keeps `external_code` and
  `unsupported_semantic_form` at the `await`, as on the pre-change bytes.
- `an_unknown_key_store_counts_only_when_its_keys_may_spell_then` has its
  `HEAD` expectation again and goes red with the mechanism off.
- `a_dynamic_store_meets_a_special_write_a_later_read_names`
  (`value_flow_regexp`): a dynamic store into a RegExp that a later read of
  `flags` reaches keeps its `unsupported_semantic_form` deferral.

**Review round 3** (candidate 4):
- `an_escaped_promise_defers_under_the_escape_reason_first`
  (`value_flow_async_modules`): the reviewer's `createStorage` program, all
  four requests on `existing` and `result`, with the pre-change answers.
- `a_dynamic_read_whose_key_cannot_spell_proto_skips_an_own_proto_field`
  (`value_flow_dynamic_keys`): `{ __proto__, left, right }[key]` with key
  `"left"` or `"right"` does not reach the `__proto__` field's value.
- The scaling shape now also asserts the names walks examine, the
  finishing pass's included: 112 / 176 / 304 together, 112 at every size as
  late fields double.

**Existing shapes.** Every existing `assert_linear` shape passes. The
printed counts, compared with the key-walk record
(`.cc/temp/dynamic-walk/existing-after-c6.txt` against
`.cc/temp/v4p1/existing-after-c1.txt`):
- *watch replays* (`Counts::replayed`, now escapes and relinks only) fell,
  for example 897 / 1,793 / 3,585 to 65 / 129 / 257 for the alias of
  routes; shapes without an escape no longer print it (zero);
- *worklist steps* fell in every shape that printed them, by 5% to 45%
  (shared value through aliases 3,000 / 5,944 / 11,832 to 1,655 / 3,255 /
  6,455), because no replay is popped and no data key is walked;
- *owner parts* and *link calls* of the shared-owner shapes fell (shared
  exact read 586 / 1,162 / 2,314 to 196 / 388 / 772 owner parts);
- the walk shapes now visit no data key: key visits and child accesses are
  none at every size without an accessor, and one per receiver beside the
  getter (64 / 128 / 256), where they were 260 / 516 / 1,028 and more;
- *value inclusions* rose by the field unions where a dynamic read exists
  (alias of routes 1,452 / 2,860 / 5,676 to 1,517 / 2,989 / 5,933), and
  *total edges* rose by their edges (null prototypes 3,096 to 3,161 at 64)
  or fell with the children no longer made (every deferred family 43,973
  to 43,911).
All stay linear.

**Names a walk examines** (candidate 2, review round 1). Candidate 1 removed
`walk_examined` with the walk's marks and kept no check of the names a walk
looks at. `walk_names_examined` counts them, and `assert_walk_linear` now
asserts them linear in every series: 130 / 258 / 514 for the one-owner read
as receivers and fields double together, 130 / 194 / 322 as either doubles
alone, 325 at the smallest four-owner shape, 131 / 259 / 515 beside the
getter. A walk examines an owner's names once per (operation, owner), and
the test-only record of the names a dynamic lookup first saw is computed
once per pair, not at each visit (`.cc/temp/v4p1/existing-after-c2.txt`).

**Deleted or re-expected, with the row and assumption.**
- Deleted, machinery removed: `definitions_queued_on_a_shared_owner_mark_its_walk_once_per_replay`
  (walk marks), and in `watches.rs`
  `a_change_replays_and_forgets_exactly_the_lookups_that_can_observe_it` and
  `a_replay_marks_what_it_changed_on_a_walk_and_a_forgotten_key_drops_it`.
- Deleted, L3 (removed under the charter's rule): `an_accessor_defined_on_a_shared_owner_after_its_receivers_is_called_for_each`,
  `a_change_on_a_shared_prototype_after_its_receivers_reaches_every_read`
  (getters and setters under a computed key resolved late).
- Converted: `an_unknown_key_change_runs_no_lookup_again_in_linear_work` and
  `a_new_field_runs_no_lookup_again_in_linear_work` (were the replay
  counts; now lookups run linear and none queued by a public change); the
  walk shapes (no data key visited); the late data-field test (its order
  count).
- Re-expected sub-cases, L3 or L4 (removed under the charter's rule): in
  `value_flow_computed_members`, `computed_fields_methods_and_descriptors_transfer_on_actual_receivers`
  (`static accessor [key]`), `dynamic_descriptors_do_not_become_data_and_late_definitions_wake_reads`
  (getter and auto-accessor under `('item')` and `keyOf()`),
  `dynamic_static_definitions_retain_payload_and_nonconfigurable_key_uncertainty`
  (`static accessor [key]`), `computed_auto_widening_and_late_receiver_preserve_initialization_and_writes`;
  `keys_dispatch_without_refining_dynamic_identity_or_losing_operand_effects`
  (`get [operand]`); `mixed_late_keys_receivers_and_unknown_stores_retain_symbol_payloads`
  (`get [key]`).
- Re-expected, L9 (assumption 2): `a_replacement_receiver_data_definition_after_a_read_is_not_seen_by_it`
  (renamed from `…cannot_silently_keep_an_auto_descriptor`).
- Re-expected, L5: `super_created_own_data_accepts_distinct_continuation_stores`.
- `an_unknown_key_store_counts_only_when_its_keys_may_spell_then`, which
  candidate 2 had re-expected under L10, has its pre-change expectation
  again (candidate 3 supplies L10).
- Fixtures: `auto-accessors-replacement-define` deleted (L9);
  `computed-members`' `dynamicAuto` slot and its class deleted (L3);
  `regexp`'s two continuation stores and their reads deleted (L5); the
  oracle test's counts follow (`tools/value-flow-oracle.test.mjs`).

## Comparison with the pre-change bytes

Pre-change: `walk-accepted-release-tsparse` (`95d1e22d…`); candidate 1
release `2397988d…` (source diff `761d5252…`, `.cc/temp/v4p1/c1.diff`);
candidate 2 debug `cae42ae8…` (source diff `8a508ab5…`,
`.cc/temp/v4p1/c2.diff`). Each ran on the same inputs, with the three
fixtures above restored to `HEAD` for the runs.

- **Candidate 4**, release `840d0dc4…` (source diff `9462300c…`,
  `.cc/temp/v4p1/c4.diff`): strict (`compare-pre-c4.json`,
  `strict-c4.json`) gives the same counts and the same differing requests
  as candidates 1 and 3, request by request; the 36 strict message
  differences equal the pre-change bytes'; no `Internal`. The token
  differential was not run on it (owner ruling 1, point 4; commands under
  Receipts).
- **Candidate 3**, release `61511865…` (source diff `40555366…`,
  `.cc/temp/v4p1/c3.diff`): strict (`compare-pre-c3.json`,
  `strict-c3.json`) and token differential (`token-layers-c3-vs-prerelease-v4d.json`,
  V4d sample in two parts of 34 s, V4e-1 sample in 11 s) give the same
  counts as candidate 1 below, and the same requests differ, in outcome,
  results or unknowns and in paths, request by request; the 36 strict
  message differences equal the pre-change bytes'. No `Internal`.
- **Strict, candidate 2** (`compare-pre-c2.json`, `strict-c2.json`): the
  same as candidate 1 below: 3,138 byte-identical, the same 5 requests
  differing in outcome, results or unknowns, the same 1 path-only request,
  no `Internal`; against V4d's records the same 5, and the 36 message
  differences equal the pre-change bytes', request by request. The token
  differential, the release build and the corpus diagnostic ran on
  candidate 1 only (the brief's first-candidate rule).

- **Strict, 3,144 requests, run on both** (`.cc/scripts-v4p1/compare-pre.mjs`;
  `.cc/temp/v4p1/compare-pre-c1.json`, `.jsonl`): 3,138 byte-identical, 5
  differing in outcome, results or unknowns, 1 in witness paths only, no
  message difference, no `Internal` on either side. Against V4d's records
  (`strict-compare.mjs`, `strict-c1.json`) the same 5 differ, and the 36
  message differences are those the pre-change bytes have, request by
  request.
- **Token differential, 9,962 requests, run on both**
  (`.cc/scripts-v4p1/token-differential.mjs` with index ranges, the V4d
  sample in two parts of 52 s and 61 s, the V4e-1 sample in 19 s; the
  pre-change side in 60 s and 70 s, byte-identical to the key-walk run's
  records): the V4e-1 sample is byte-identical; on the V4d sample 9,152 are
  byte-identical, 36 differ in outcome, results or unknowns, 30 in paths
  only, none in messages, no `Internal`
  (`token-layers-c1-vs-prerelease-v4d.json`).

**Every differing request, by ledger row.** No differing program is free of
a dropped behavior.

| Row | Requests | Programs | One program shown | Before → after |
| --- | --- | --- | --- | --- |
| L3, an accessor under a computed key known only while solving (removed under the charter's rule) | 20 tokens | 11: 10 generated, `computed-members` | `token-programs/0e24d47ddf2a9a00`: `const key = ('item'); const box = { set [key](v: any) { this.value = v; } }; box.item = payload;` | the setter's `v` and `payload`'s sinks lose the setter call |
| L4, an arbitrary-key accessor from a widened computed key (removed with L3) | 1 token | 1 | `token-programs/81f32506146a8eeb`: `const key = true; class Box { static accessor [key] = payload; }` | `payload`'s sinks lose `Box.item` |
| L5, the own-data cutoff of a store that ran before own data existed (the brief's dropped list; assumption 2 read in both directions) | 4 strict, 15 tokens | 13: 12 generated, `regexp` | `regexp`: `movedRe.source = continuation;` after `movedRe.put(payload)`, whose `super.source` store gives `movedRe` own `source` | `movedSource` and its kin lose `continuation` |
| L9, a data definition that replaces an accessor, made later (assumption 2 in its reverse direction, which the brief's list drops) | 1 strict | `auto-accessors-replacement-define` | `class Box { static accessor item = p; } … class Derived extends Base { item = q; }`, `Base` returning `Box` | `got`: partial, `p`, `q`, the collision's unknown → complete, `p` |

| L19, a read reserves no name (a correction, owner ruling 1) | none in the strict and token sets | the reviewer's program | `const options: { title?: string } = {}; const peek = options.title; const view = { ...options, get title() { return "local"; } };` | `got = view.title`: partial, `"local"` and a collision unknown at the spread → complete, `"local"` |

Under owner ruling 1, point 2, a difference is acceptable when an adopted
assumption or a recorded removal covers it, or when it is a correction (the
candidate gives JavaScript's answer and the pre-change answer was wrong or
partial without need). L3 and L4 are a recorded removal, L5 and L9 are under
assumption 2 as the brief's dropped list reads it, and L19 is a correction.

**Witness paths.** All 31 path-only requests, and every path change inside
the 41 others, have one cause: a dynamic load's step `field_load` at the
load becomes `unknown_key_load` at the same place, the field union's edge.
**Messages:** none changed.

## Corpus diagnostic

Candidate 1's release binary ran `module-const` once through
`profile-run.sh` (900,000 ms, 14,000 MiB, sampling 0), with no build or
test beside it
(`.cc/temp/perf-investigation/v4p1-c1-module-const/`).

| Run | Ends | Wall | User; sys | Instructions | Peak footprint |
| --- | --- | --- | --- | --- | --- |
| V4d bytes (recorded) | answers | 211 s | | 426 G | 8.3 GB |
| key-walk bytes, replays on (recorded) | `SemanticDeadline` | 901 s | | 3.39 T | 12.5 GB |
| spike, no replay (recorded) | answers | 380 s | 293 s; | 1.01 T | 14.32 GB |
| need-3 counter build (before need 3's fix) | answers | 262 s | 172 s; 58 s | 905 G | 12.04 GB |
| **candidate 1** | **answers `partial`** | 236 s | 185.6 s; 42.5 s | **774 G** | **11.57 GB** |

Sys time stayed under 60 s, so the run was not repeated. Wall time on this
17 GB machine proves nothing above about 10 GB of footprint.

**The answer** (`reduced.json`, by `.cc/scripts-v4p1/reduce.py`, which
reproduces the spike's `reduced.json` from its output) is identical to the
spike's, messages included: 36 results, 220 unknowns. Against V4d's
recorded answer (`.cc/temp/v4d/corpus-answers/changed-module-const.json`):
- 3 results more, the destructured variables V4e-1 adds
  (`sessions/service.ts:396:5`, `workflows/merge/actors.ts:847:11`,
  `:865:13`), and V4d's 3 `unsupported_semantic_form` destructuring
  deferrals at those sites gone;
- 3 `external_code` locations more: the `.git(…)` calls on those
  variables (`gitClient.git` at `service.ts:476:12`,
  `defaultGitClient.git` at `actors.ts:851:15` and `:882:36`), each a call
  entry and an R8a lookup entry;
- 1 location fewer, the call `deps.stopConversationActor(…)` at
  `service.ts:972:13`;
- entries lost or changed at locations both answers keep, where the
  reduced answers give start positions only and the full answer gives the
  candidate's spans:
  - at `git/worktree-fast-remove.ts:159:11` and `:170:11`
    (`await deps.gitClient.git(…)`), V4d has three `external_code` entries
    and this answer two: the call (to `:65`/`:72`) and the R8a lookup on
    `deps.gitClient.git` (to `:29`) remain, and V4d's "property read of an
    external value" entry is gone;
  - at `command-center-project.ts:23:30` V4d's external-value read becomes
    an R8a lookup on `deps.gitClient.git` (to `:48`);
  - at the `deps.gitClient.git(…)` sites of `git/diff.ts` (`53:24`,
    `172:32`, `501:15` and others) V4d has two external-value reads and this
    answer one, on the inner `deps.gitClient` (`53:24` to `:38`), beside a
    new R8a lookup on the outer `deps.gitClient.git` (to `:42`).

All of these are at uses of `deps` and its `gitClient` field. What they
show, read with their spans: where V4d read `deps.gitClient.git` as a read
of an external value, this answer reads it as a lookup on an escaped
modeled object, so `deps.gitClient` now holds a modeled git client; and
where the inner read `deps.gitClient` disappears, `deps` there no longer
holds an external value. V4e-1 models the destructurings at
`service.ts:392` and `actors.ts:847` and `:865`, which V4d deferred, and
those bind the git clients and `deps` these sites use; that is consistent
with every entry above, including the lost call on
`deps.stopConversationActor` at `service.ts:972:13`. **It is not
established.** The spike's answer equals this one, but the spike also had
public-change replays switched off, so the equality does not separate
V4p-1's part from V4e-1's or from the owner-sharing, marker and key-walk
runs' between V4d and the pre-change bytes. Separating them needs the
pre-change bytes' own answer on this root, which they never produced
(3.39 T instructions, `SemanticDeadline` at 900 s).

**Candidate 4**, release `840d0dc4…`, ran `module-const` once the same way
(`.cc/temp/perf-investigation/v4p1-c4-module-const/`), with no build or
test beside it: `partial` in 146 s wall, **711 G instructions**, 133.2 s
user and 17.6 s sys, **11.57 GB** peak; its reduced answer equals
candidate 1's and the spike's.

**The reviewer's corpus request** (`src/cli/framework/application.ts:107:15
--sources --direct`, 900,000 ms, 14,000 MiB;
`.cc/temp/v4p1/application-107-15/`): the pre-change bytes do not answer it
on this machine (`SemanticMemoryLimit` after 3.10 T instructions, 733 s,
14.68 GB). Candidate 3 answered `partial`, 16 results, with
`unsupported_semantic_form` at `application.ts:55:3`,
`application.test.ts:34:9` and `node-host.test.ts:59:30` beside
`external_code` there; candidate 4 answers `partial`, the same 16 results,
with only `external_code` at those three sites, which is what the round-3
fix of the key-bit order predicts. Its remaining `unsupported_semantic_form`
is at `host-source.ts:12:3`. Without the pre-change bytes' answer this run
does not show that candidate 4 equals them here. **On a sub-project** that
does (review round 4 advice): a configuration extending the corpus's
`tsconfig.json` with `include: []`, `files` the one file
`src/cli/framework/application.ts` and `typeRoots` the corpus's
`node_modules/@types` (`.cc/temp/v4p1/application-subproject/`) gives a
593-file universe; the same request answers `partial`, 2 results and 3
unknowns, in 5.9 s on the pre-change bytes and 5.2 s on candidate 4, and
the two outputs are byte-identical.

**Candidate 3**, release `61511865…`, ran `module-const` once the same way
after review round 2 (`.cc/temp/perf-investigation/v4p1-c3-module-const/`),
with no build or test beside it: it answers `partial` in 197 s wall,
**775 G instructions**, 145.6 s user and 34.2 s sys, **11.58 GB** peak, and
its reduced answer equals candidate 1's, so every comparison above holds
for it. Candidate 3's changes beside candidate 1's (the union and copies
following own properties, `initial_data`, private escape watches, the
key-bit waiting list and the walk completion) cost no measurable
instructions on this root (774 G for candidate 1). Candidate 2 was not
measured.

## Receipts

**Candidate 4**, source diff `9462300c…` (`git diff -- src`), before and
after every check below; all ran after its last source edit (owner ruling
1, point 4).

| Check | Receipt |
| --- | --- |
| format | `vrun-bea11fe8` |
| lint | `vrun-cb18c30a` |
| the 39 `tests/value_flow_*.rs` roots, in three jobs of 13 | `vrun-dce6b65d`, `vrun-e5f87b43`, `vrun-359bf135` |
| the CLI root and the registry contract test | `vrun-2843cce0` |
| the library root | `vrun-10386b9a` |
| the runtime oracle | `vrun-d29ac95e`, 30 of 30 executed |
| release build | `vrun-66c0692d`, `840d0dc4…` (`.cc/temp/v4p1/c4-release-tsparse`) |
| strict comparison, `module-const`, the reviewer's corpus request | above |

**The token differential, for the owner to run on the accepted bytes**
(not run on candidate 4). With the three fixtures restored to `HEAD` for
the run (`git checkout HEAD -- fixtures/value-flow/computed-members
fixtures/value-flow/regexp fixtures/value-flow/auto-accessors-replacement-define`,
then the candidate's edits put back), from the worktree root, with `B` the
accepted release binary:

```sh
node .cc/scripts-v4p1/token-differential.mjs run $B .cc/temp/v4d/token-sample.json OUT-v4d-part1.jsonl 0 2305
node .cc/scripts-v4p1/token-differential.mjs run $B .cc/temp/v4d/token-sample.json OUT-v4d-part2.jsonl 2305 4609
node .cc/scripts-v4p1/token-differential.mjs run $B .cc/temp/v4e1/token-sample-new.json OUT-v4e1.jsonl
cat OUT-v4d-part1.jsonl OUT-v4d-part2.jsonl > OUT-v4d.jsonl
node .cc/scripts-v4p1/token-layers.mjs .cc/temp/v4d/token-sample.json .cc/temp/v4p1/token-pre-v4d-sample.jsonl OUT-v4d.jsonl LAYERS-v4d.json
node .cc/scripts-v4p1/token-layers.mjs .cc/temp/v4e1/token-sample-new.json .cc/temp/dynamic-walk/token-c3-v4e1-sample.jsonl OUT-v4e1.jsonl LAYERS-v4e1.json
```

The pre-change side is `.cc/temp/v4p1/token-pre-v4d-sample.jsonl` (the
pre-change release binary, run in this increment; byte-identical to
`.cc/temp/dynamic-walk/token-c3-v4d-sample.jsonl`) and
`.cc/temp/dynamic-walk/token-c3-v4e1-sample.jsonl`. Candidate 1's run is
`.cc/temp/v4p1/token-c1-v4d-sample.jsonl`, `token-c1-v4e1-sample.jsonl`,
`token-layers-c1-vs-prerelease-v4d.json` and
`token-layers-c1-vs-pre-v4e1.json`; candidate 3's is the same with `c3`.

**Candidate 3**, source diff `40555366…` (`git diff -- src`), before and
after every check below; all ran after its last source edit. An earlier
lint run on candidate 3's changes, `vrun-4c7cbc9b`, failed on two
unjustified iterations over a hash map and a vector, since justified.

| Check | Receipt |
| --- | --- |
| format | `vrun-3f2625d0` |
| lint | `vrun-25d48cd3` |
| the 39 `tests/value_flow_*.rs` roots, in three jobs of 13 | `vrun-50f4bbd3` (125 s), `vrun-97c8ce5d`, `vrun-afe24fd2` |
| the CLI root | `vrun-8228a3cf` |
| the library root | `vrun-d8716cab` |
| the runtime oracle | `vrun-fcc10c18`, 30 of 30 executed |
| release build | `vrun-1389b722`, `61511865…` (`.cc/temp/v4p1/c3-release-tsparse`) |
| strict comparison, token differential, corpus diagnostic | above |

**Candidate 2**, source diff `8a508ab5…` (`git diff -- src`), before and
after every check below; all ran after its last source edit.

| Check | Receipt |
| --- | --- |
| format | `vrun-58400b1c` |
| lint | `vrun-86aca30d` (an earlier run on these changes, `vrun-90174188`, failed on two unjustified iterations in test-only code, since fixed) |
| the 39 `tests/value_flow_*.rs` roots, in three jobs of 13 | `vrun-96f76f79` (124 s), `vrun-7fff88c4`, `vrun-e11a5fc5` |
| the CLI root | `vrun-a5d1e12f` |
| the library root, which holds the changed unit tests | `vrun-d0722f5f` |
| the runtime oracle | `vrun-22fc2ed2`, 30 of 30 executed |
| strict comparison | above |

**Candidate 1**, source diff `761d5252…`:

| Check | Receipt |
| --- | --- |
| format | `vrun-75f83c7a` |
| lint | `vrun-95adb1b9`; with these documents `vrun-0b26b026` |
| the 39 roots, in three jobs of 13 | `vrun-bf990e2a` (74 s), `vrun-53cac648`, `vrun-1efe35d9` |
| the CLI root | `vrun-588fd5d6` |
| the library root | `vrun-5ddadfe4` |
| the semantic oracle | `vrun-b311d2ba` |
| the runtime oracle, after the fixture changes | `vrun-67e62209`, 30 of 30 executed (`vrun-45615907` failed before them on the three fixtures) |
| release build | `vrun-476b3aa2`, `2397988d…` (`.cc/temp/v4p1/c1-release-tsparse`) |
| strict comparison, token differential, corpus diagnostic | above |

The changed root tests are among the 39 roots. No Rust test reads the
three changed fixtures.

## Surfaces

The skill (`plugins/tsparse/skills/tsparse/SKILL.md`), `docs/value-flow.md`
and `SHARED_AGENTS_BLOCK.md` describe value-flow coverage, so each now lists
the adopted assumptions that results do not state, with assumption 2 in
both directions and the removal of accessors under computed keys (review
round 1: candidate 1's skill had reversed assumption 2). No flag, help text, exit
code, output field or editing contract changes, so `COMMANDS.md` and
`docs/cli-reference.md` are unchanged. Out of scope and unchanged: static
prototype chains, the watcher sets that escape uses, `delete`'s other
effects, promise and conversion probes, value-set and node representation,
fact collection, V4e-2 and later.

## Review round 1

Each blocking finding and what candidate 2 does:

1. **A spread lost an initialized own field** (`{ .../x/g }.lastIndex`; a
   template object's `raw`): `Graph::initial_data` records the own data an
   allocation creates with its object; two red-first tests.
2. **An escape no longer ran an initialized private lookup again**: the
   private lookup is watched on its receiver again; a red-first test.
3. **Dynamic reads took read-only reservations**: the union takes own
   properties only (`Graph::join_union`); a red-first test with the
   reservation before and after the dynamic read.
4. **L7 omitted a writer**: the row names the computed-key data member that
   makes a definition guaranteed while solving, and what an earlier store's
   traversal keeps.
5. **The order counters could pass in the opposite order**: each order is
   now asserted for the specific accessor, field, owner and operation
   (Tests).
6. **The walk shapes lost their check of names examined**:
   `walk_names_examined`, asserted linear; the test-only first-visit record
   is computed once per pair.
7. **Two lost unknowns were called message changes, and `service.ts:972`
   was unexplained**: the corpus section lists them as lost entries and
   gives their cause, V4e-1's destructuring.
8. **The skill reversed assumption 2**: corrected, both directions stated.

Advice taken: the L10 row's effect is in the ledger and the comparison
table, and the escaped-promise case is left for the owner to confirm (plan);
computed-key accessors are recorded as a removal under the charter's rule,
not under assumption 2 (ledger, design note, plan, the surfaces); the copy
order count measures only names first copied late, and the early-read
record is keyed by owner.

## Review round 2

1. **An escaped `import()` promise lost its deferral at `await`**:
   `Solver::keys_arrived` completes the lookups that ran before a key bit
   arrived, without running them again (L10); a red-first test, and the
   round-1 re-expectation of the `then` test is undone.
2. **A later `.flags` read no longer reached an earlier dynamic store**:
   `Solver::complete_walks` gives each walk, in the finishing pass, the
   children of names its owner gained after it chose them (L2); a red-first
   test.
3. **L7 omitted class computed methods**: the row names every computed-key
   member that makes a definition guaranteed while solving, and an earlier
   store's missing own-data branch is L5's dropped cutoff.
4. **The copy order count could not tell spread from rest**: each entry
   names its copy; eight entries are asserted. Accessor order through a
   shared prototype or constructor chain is shown by answers only, and the
   evidence says why no order can be asserted there.
5. **The corpus attribution was unsupported**: the corpus section gives the
   spans and the measured facts and no longer claims a cause.
6. **The design note and L7 disagreed about assumption 1**: L7 now rests
   on L5's own-data cutoff; the code relies on assumptions 2, 4, 5 and 6.

Advice taken: candidate 3 was measured on `module-const`; the value-set
cost the reviewer reported is a lead in `docs/capability-f-handoff.md`.

## Review round 3

**Owner ruling 1 (2026-11-24)**, recorded verbatim:

> **1. Keep the rule.** Copies (spread, JSX spread, rest) follow stored or defined names only. A slot that a read reserved is not a name.
>
> On the reviewer's program the candidate's answer is the correct one: `view.title` is the getter's `"local"`, and nothing was ever stored under `options.title`. The pre-change answer was partial only because a read had reserved a slot. Record it as its own ledger row, "a read reserves no name", with its count and this program.
>
> **2. How to read acceptance criterion 4 from here on.** The criterion as I wrote it allowed a difference from the pre-change binary only under an adopted assumption. That was too narrow: it also forbade corrections. A difference is acceptable when it is one of:
>
> - covered by an adopted assumption or by a removal recorded under the charter's rule "Removing existing functionality";
> - a correction: the candidate gives the answer JavaScript's semantics give, and the pre-change answer was wrong or partial without need. Each such row is listed with a count and one shown program.
>
> A difference in which the candidate loses a real flow, or an unknown that ordinary code needs, is a defect. The escaped-promise program of round 3 was one; keep its test.
>
> **3. The review is bounded from round 4** (charter, "Capability F Part V: review bound"; three rounds have failed). Reviewers judge the fixes to the round-3 findings and any regression from the pre-increment baseline (`96335f3`) on ordinary code, read with point 2. Any other counterexample or evidence remark is advice: list it in the plan's V4p entry as an obligation for V4p-2 and do not act on it in this run.
>
> **4. Checks on candidate 4.** Run the cheap set once after the last source edit, as you listed: format, lint, the value-flow roots, the CLI root, the library root, the runtime oracle, the strict 3,144-request comparison, the release build, `module-const` once, and the reviewer's corpus request. Do not rerun the token differential: I run it once on the accepted bytes. Leave its exact commands and the record paths of the candidate-1 run in the receipts so that I can.

Dispositions:

1. **An own `__proto__` field reached dynamic reads whose key cannot spell
   it**: it joins no union (L2).
2. **A reserved name a copy no longer copies changed an ordinary answer**:
   kept, under the ruling above, as ledger row L19 "a read reserves no
   name", a correction.
3. **The finishing pass rescanned old names**: it examines only descriptor
   keys and special spellings, counted in `walk_names_examined` and in the
   key-visit and child-access counts, which the scaling shape asserts.
4. **No order was asserted through a shared prototype**: a test-only
   schedule delays accessor arrivals, and the order is asserted for every
   receiver, derived classes and instances included.
5. **Agent surfaces still promised the removed replay**: the shared block,
   the skill and the guide no longer say that data stores replay dependent
   stores, and the CLI reference (regenerated from the registry), the
   skill, the guide and `COMMANDS.md` say a later descriptor replacement is
   not seen by a lookup that already ran.
6. **Key bits completed before an escape's own deferral**: completion is
   queued after lookups and arrivals drain (L10); the reviewer's program is
   a test.

## Review round 4

**Owner ruling 2 (2026-11-24)**, recorded verbatim:

> Two attempts are granted to close the two round-4 findings. Both concern round-3 fixes, so they are inside the bounded review, and both are small. Record this ruling verbatim in the evidence under "Review round 4".
>
> **1. The finishing pass examines a name once per walk.** An owner's accessor keys come from syntax (assumption 2), and the special names are a fixed list, so neither set grows with the data names that arrive later. Make a pass's work proportional to what is new for that walk: a walk that has examined an accessor key or a special name does not examine it again. Extend the scaling test with the reviewer's shape: one dynamic read of an owner with *g* literal getters, and *m* data fields that arrive one per finishing pass. Assert names examined linear in *g* + *m* at three sizes; it must fail on candidate 4. If this needs more than a small local change, stop, leave the code as it is, and list it under "Obligations for V4p-2" with the reviewer's program; V4p-2 replaces the walks.
>
> **2. The delayed-schedule test asserts answers.** Under the delayed schedule, assert the exact sources and unknowns of `g2` and `gi`, the same expectations the normal schedule asserts, not a count.
>
> **3. Advice to take, because it is cheap:**
> - add the reviewer's sub-project comparison for `application.ts:107:15` to the evidence (593-file universe, both binaries, byte-identical) if you can reproduce it in two runs of a few seconds;
> - correct the three comments that still describe public-change replays;
> - list the deferral-reason order difference (the reviewer's `v3 --sinks` program) under "Obligations for V4p-2".
>
> **4. Checks, once, after the last source edit:** format, lint, the library root, the value-flow roots your edits can affect, and the strict 3,144-request comparison. No release build, no corpus run and no token differential: I run those on the accepted bytes.
>
> **5. Review.** Still bounded. Reviewers judge these two fixes and whether they regress anything from candidate 4. A new counterexample, a remark on evidence wording, or a scaling shape outside the finishing pass is advice: it goes to "Obligations for V4p-2" and does not block.

Dispositions (candidate 5):

1. **The finishing pass examines a name once per walk.** Candidate 5 (the
   first attempt) kept the special spellings an owner did not have yet and
   polled them at every pass; the round-5 review found that a later
   `o.flags = true` also made the pass rebuild every existing child's key.
   Candidate 6 (the second attempt) makes it event-driven: an owner records,
   in order, each special spelling and each public descriptor key it gains
   (`Graph::walk_name`, `Graph::walk_names_since`), a walk keeps how many
   of those it has examined (`watches::Walk::events`), and a pass examines
   only the ones gained since, once each, finding an existing child by
   binary search over the walk's key-ordered children. A plain data name,
   an existing getter and an absent special spelling are never examined.
   `a_walk_examines_each_name_it_may_need_once_and_data_names_never` is the
   reviewer's round-5 variant: 64 getters, then 128 fields one per pass with
   `flags` among them; the passes examine exactly 1 name (candidate 5:
   2,881). Below, candidate 5's figures for the first test.
   `the_finishing_pass_examines_a_name_once_per_walk` is the reviewer's
   shape (*g* = *m* = 64, 128, 256; one field and one pass at a time): it
   failed on candidate 4 with 5,504 / 19,200 / 71,168 names examined and
   passed on candidate 5 with 1,472 / 2,944 / 5,888 in the passes. On
   candidate 6 it counts every name a walk examined, the walk's own
   included: 64 / 128 / 256, the getters, and none in the passes. The
   late-shared-fields shape's names examined are 68 / 132 / 260 together
   and 68 as fields grow (candidate 4: 112 / 176 / 304).
2. **The delayed-schedule test asserts answers.** Under the delayed
   schedule it asserts the exact sources and unknowns of `gc`, `g1`, `g2`
   and `seenC` (the three classes, no unknown) and of `gi` and `seenI` (the
   three instances, no unknown), as the normal schedule does.
3. **Advice taken.** The sub-project comparison is in the corpus section.
   The comments of `Solver::private_access`, `Solver::copy_key` and the
   resolution probes no longer describe public-change replays. The
   deferral-reason order difference is an obligation for V4p-2 in the
   plan's V4p entry.

**Receipts (candidate 5)**, source diff `05cfa382…` (`git diff -- src`,
`.cc/temp/v4p1/c5.diff`), before and after every check; all ran after its
last source edit (owner ruling 2, point 4):

| Check | Receipt |
| --- | --- |
| format | `vrun-4e02ee11` |
| lint | `vrun-01f0422e` |
| the library root | `vrun-2507162c` |
| the 39 `tests/value_flow_*.rs` roots, in three jobs of 13 | `vrun-6f3d17ca` (160 s), `vrun-ed21c63a`, `vrun-1ca5bd60` |
| strict comparison, debug `a33ea387…` (`.cc/temp/v4p1/c5-tsparse`) | `compare-pre-c5.json`: 3,138 byte-identical, the same 5 requests differing and the same path-only request as candidate 4, no `Internal`; `strict-c5.json`: the 36 message differences equal the pre-change bytes', request by request |

No release build, corpus run or token differential ran on candidate 5
(owner ruling 2, point 4); candidate 4's figures and the token commands
above stand for the owner's run on the accepted bytes.

**Receipts (candidate 6, the second attempt)**, source diff `29d4a7c8…`
(`git diff -- src`, `.cc/temp/v4p1/c6.diff`), before and after every check;
all ran after its last source edit (owner ruling 2, point 4):

| Check | Receipt |
| --- | --- |
| format | `vrun-521ecf07` |
| lint | `vrun-2ffcd236` |
| the library root | `vrun-613daa01` |
| the 39 `tests/value_flow_*.rs` roots, in three jobs of 13 | `vrun-b7de5f76` (163 s), `vrun-57fe5d59`, `vrun-0345ad05` |
| strict comparison, debug `f3479bff…` (`.cc/temp/v4p1/c6-tsparse`) | `compare-pre-c6.json`: 3,138 byte-identical, the same 5 requests differing and the same path-only request as candidate 4, no `Internal`; `strict-c6.json`: the 36 message differences equal the pre-change bytes', request by request |

No release build, corpus run or token differential ran on candidate 6
(owner ruling 2, point 4).

## Review round 6

**Owner ruling 3 (2026-11-24)**, recorded verbatim:

> It replaces point 1 of owner ruling 2 and closes the review of the finishing pass. Record it verbatim in the evidence under "Review round 6".
>
> **1. What the finishing pass must satisfy.** Its work for a walk must not grow with the number of data names the owner gains later. The scaling tests assert that (names examined stay at the initial walk's getters as late fields grow), and candidate 6 meets it. My wording in ruling 2, that a name is never examined again, was stricter than that purpose. A bounded number of repeat examinations per walk is acceptable. The round-6 program, a class walk that examines `name` and `length` once more after its own reads reserve them, is two examinations per class walk and is not a defect.
>
> **2. One optional edit.** If restoring candidate 4's check for an existing child before `walk_child` is a change of a few lines with no other effect, make it, with the round-6 program as a test that counts the examinations. If it is more than that, leave the code and list the program under "Obligations for V4p-2".
>
> **3. Comments.** Correct the two test comments that still describe public-change replays (`solve.rs` near lines 6204 and 6244).
>
> **4. Checks, once, after the last source edit:** format, lint and the library root; the value-flow roots and the strict 3,144-request comparison only if point 2 changed solver code. No release build, corpus run or token differential.
>
> **5. Review.** Reviewers confirm that the new candidate differs from candidate 6 only by the edits of points 2 and 3, and that those edits regress nothing. Judge the finishing pass by point 1, not by ruling 2's wording. Any further remark on its constant factors, on counters, on comments or on evidence wording is advice: it goes to "Obligations for V4p-2", where the walks are replaced, and does not block.

Dispositions (candidate 7):

1. **Point 2, made.** `Solver::complete_walks` looks for an existing child
   under a gained name by binary search over the walk's key-ordered
   children before it examines the name, as candidate 4 did; an existing
   child is skipped unexamined. Only the names it then examines count, in
   `walk_names_examined` and in a new test-only count of the finishing
   pass's own, `finishing_names_examined`. The child is inserted at the
   position the search found. No other solver code changed.
   `a_class_walk_does_not_examine_again_the_names_its_reads_reserved` is
   the round-6 program; it asserts the class's reads recorded `name` and
   `length` after the walk's cursor, and that the finishing passes examine
   0 names. With candidate 6's order (a throwaway patch, reverted and the
   source hash checked) it counts 2.
2. **Point 3.** The doc comment of the `shared_prototype` test input and
   the comment beside the shared-owner shape's printed watch replays no
   longer describe public-change replays.

**Receipts (candidate 7)**, source diff `2881f933…` (`git diff -- src`,
`.cc/temp/v4p1/c7.diff`), before and after every check; all ran after its
last source edit (owner ruling 3, point 4; point 2 changed solver code, so
the roots and the strict comparison ran too):

| Check | Receipt |
| --- | --- |
| format | `vrun-df442b14` |
| lint | `vrun-bff81a79` |
| the library root | `vrun-b9a4adb9` |
| the 39 `tests/value_flow_*.rs` roots, in three jobs of 13 | `vrun-a3fbbb29` (132 s), `vrun-d6616e3c`, `vrun-8e3d525c` |
| strict comparison, debug `2b2bfd99…` (`.cc/temp/v4p1/c7-tsparse`) | `compare-pre-c7.json`: 3,138 byte-identical, the same 5 requests differing and the same path-only request as candidate 6, no `Internal`; `strict-c7.json`: the 36 message differences equal the pre-change bytes', request by request |

No release build, corpus run or token differential ran on candidate 7.

