# Value flow V4b-1: solver-side located deferrals and one marker per reason (2026-11-11)

V4b-1 is the first candidate of [V4b](flow-plan.md#v4b-located-deferrals-and-removal-of-the-envelope).
It moves every producer of `Graph::effect` that lives in the solver to its row
of the [uncertainty design](value-flow-uncertainty-design.md) (section 5), keys
unknown markers one per reason, and removes the hub machinery only those
producers needed. The effect envelope and every facts-side producer are
unchanged. It is uncommitted. Owner answer `285f98bf` settled the three
answer changes section 9 does not list (section "Owner rulings").

## What moved

| Row | Before | Now (owner) |
| --- | --- | --- |
| 9 | an effect at each read or `delete` whose base may be nullish (`finish_references`) | no unknown; Get/Set on a `null` or `undefined` receiver transfers nothing (`Solver::access`) |
| 10 | an effect at each uninitialized key, receiver or super base (`finish_keys`) | no unknown; an empty key still widens the operation to a dynamic one |
| 12 | an `external_code` effect at a `delete` whose receiver may hold an unknown, fed by the receiver and the key | an unknown at the `delete` fed only by the key's ToPropertyKey values (`finish_references`); a dot name hands no project value to the trap and has none. Invalid `delete` forms (identifier, `super`, private name) are deferrals whose value is their unknown (`Facts`) |
| 13 | an effect per store and reason for an unmodeled receiver; through a marker, a store hub held by the receiver's hub | one unknown per store and receiver reason, fed by the stored value only (`Solver::unknown_store`); no edge into the receiver, no store hub |
| 14 | an `external_code` effect at the setter | the stored object values enter the receiver's prototype links (`Solver::proto_setter`); lookups that visited the receiver run again (`Watches::relinked`); the getter still yields the built-in prototype a setter-linked receiver had (`builtin_prototypes`). A stored `null` (or an unknown, which may be `null`) leaves the chain possibly empty (`empty_chains`, `Solver::prototype_value`): a store there creates the receiver's own field, and `o.__proto__ = v` on an empty chain defines an own `__proto__` field |
| 15 | an effect at `{ __proto__: e }` | the literal's prototype links receive `e`'s object values (`Facts::properties`, `Graph::prototype_initializers`); `null` leaves its chain possibly empty, and any other primitive, an unknown or an implicit `undefined` keeps Object.prototype and its setter (`builtin_prototypes`, set at arrival or in `finish_keys`). A store at either chain end creates on the receiver (`Solver::access`). A stored `null` also enters the value slot's null view, one transfer under `Filter::Nulls` created when the slot is first watched, which feeds each owner's null-prototype slot, which the standard getter reads (`Solver::watch_prototype`, `prototype_value`, `null_prototypes`, `read_null_prototypes`), so a getter run with that receiver, directly, dynamically or through `super`, yields the `null` literal. The null-prototype slot is the owner's own storage (`Storage::NullPrototype`, `Graph::null_prototype`), so escape reachability includes it: external code can read an escaped object's prototype, and its `null` reaches every escape site of its owner, whether it arrived before or after the escape. Each value slot's kinds (`null`, another primitive) are found once; each owner registration, each kind change and each getter read costs constant work, and the number of `null` origins adds one value per origin to the one view, never an edge per origin and owner. A search composes edge filters by `Graph::intersect`, which keeps exactly what both filters accept in either order (`nulls_intersect_every_filter_exactly_in_both_orders`): `Nulls` with `Primitives` is `Nulls`, so a `null` the getter yields and a later key transfer passes keeps its exits. A direct read on a chain that is definitely empty also reports the `null`, a sound superset (Node gives `undefined` there, since no getter is reachable) | An object-literal home's links feed its `super` lookup base (`Graph::super_home`) |
| 24 | `new` and `super(…)` to an external constructor promoted their boundary | the call's domain: arguments and receiver escape, the result takes the unknown, and a `super(…)` also sends the class being constructed (`newTarget`) out: the class and every class whose `super(…)` reaches it escape there, and so does the callee slot of each of their constructions (`Solver::external_super`, `new_target_escape`), so the class's own `--sinks` reports the site. An implicit constructor's `super(…)` is located at the class declaration: the constructions forwarded per argument list share that one unknown (`implicit_supers`; inside an active envelope the call keeps its location, R2) |
| 28 | an effect per collision, nonconfigurable redefinition or data replacing an accessor (`Graph::definition_part`, `define_key`, `install_definition`, `define_auto_key`, `Facts::properties`) | one unknown at the definition exchanged with the colliding `(owner, key)` data field, or the unknown-key field for a dynamic key (`Graph::collision`); reads of the key consult that field beside accessors (`Graph::collided`), and a store onto the key writes it beside calling a colliding setter (`Solver::store_collided`). Static collisions now keep every candidate installed, as the row states; a nonconfigurable redefinition still installs nothing. An instance member's unknown reaches each instance's field through initialization. Collided declarations stay unadmitted for selection |
| 29 | an effect per initialization on an unexamined receiver | one unknown per initializer and receiver reason, fed by the value and the key values (`Solver::initialize_value`) |
| 30 | effects for missing private members, an undefined private receiver, missing accessor halves, private method writes, missing auto-accessor backing and rejected special writes | one deferral per operation and message: a load's value takes it, a stored value escapes into it (`Solver::private_failure`, `finish_descriptors`) |
| 31 | an effect at invalid or `null` heritage | an unknown at the class that its prototype links receive, fed by the heritage value (`Solver::heritage_boundary`) |
| R15 | an object reaching an unsupported unknown admitted an "object escapes" effect | it escapes by the ordinary rule (`Solver::escape_direct`, `held_at`) |

Inside an active envelope, `Solver::object_escape` (with `global_escapes` and
`allocation_sites`) and the promotion of every external call stay: they are the
envelope's own representation of escape and calls (R1, R2), not producers that
start it.

Remaining producers of `Graph::effect`: every facts-side deferral, the solver's
iteration of a value other than an array (`Solver::iterate`, row 8, interim)
and runtime keys without an exact spelling (`Solver::resolve_key`, row 27).
The plan assigns rows 8 and 27 to the facts-side candidates.

## Markers and hubs

- **One marker per reason** (`Graph::marker`). Every inbound hub holds the same
  marker of a reason, so a slot holds at most one per reason however many hubs
  feed it. `Graph::inward`, `outward`, `marker_hub` and `marker_owner` are
  deleted; no relation reads a marker's hub:
  - `Solver::unknown_store` sends the value to the store's unknown (row 13);
  - `Graph::project_property` reads markers by reason: `--sources` transfers
    the receiver slot under `Filter::Reason`, `--sinks` links the projection to
    the located unknowns whose markers reached the receiver through inbound
    hubs (`Graph::marker_sites`, a query-time traversal);
  - heritage from an unknown base and a private read on an unknown receiver
    read the operand slot under `Filter::Reason`, and an accessor call selects
    a marker receiver by reason (`Graph::origin_filter`);
  - search no longer jumps from a marker to its hub; it reaches hubs over
    edges, and `backward_filter` turns `Filter::Origin(marker)` into the
    marker's reason at any inbound hub.
- **Deleted:** the second hub family (`Family`; one hub pair per escaped
  origin), the store hubs (`store_hubs`, `store_arrivals`, `store_order`,
  `store_effects`) and the per-hub reason bits (`out_reasons`,
  `reason_changes`).
- **Remaining:** the held marks (`HELD_ALLOCATION`, `HELD_FUNCTION`). Inside an
  active envelope, an allocation held at an exit admits the envelope's escape
  effect there; a held function registers its exit as a boundary, which keeps
  later boundaries at that location canonical. They go with the envelope in
  V4b's last candidate.
- The shared-alias shape
  (`a_value_shared_by_many_escaped_routes_through_many_aliases_is_linear_work`)
  now asserts linear escape links, value inclusions, total edges and watch
  replays; worklist steps are printed only, the dynamic read's term as in the
  alias-of-routes shape.

## Changed answers in the test roots

| File | Tests | Family, direction |
| --- | --- | --- |
| `value_flow_delete.rs` | the seven tests section 9 names | rows 9 and 12, narrower: no nullish unknown; a dot-name `delete` on an external receiver has none; a key operand escapes at the `delete` |
| `value_flow_unknown_stores.rs` | `external_and_deferred_receivers…`, `a_callback_stored…`, `primitive_and_regexp…`, `repeated_arrivals…`, the counterexample | row 13: other objects' reads complete (assumption); the stored value's sinks stay partial at the store, no longer into the receiver; the message names the escape |
| `value_flow_heap.rs` | `proto_writes…` (renamed `proto_writes_and_proto_literals_store_prototype_links`), `primitive_reads…`, `every_object_prototype_key…` (`__proto__` row) | rows 13–15, precise: links, complete reads; the getter yields the stored prototype (result gained) beside the built-in |
| `value_flow_scoped_boundaries.rs` | `a_late_global_effect…` (replaced by `a_late_prototype_store_stays_local_to_the_escaped_receiver`), `indexed_admission_histories…` | row 14: replaced by locality tests, `independent` complete in both programs |
| `value_flow_basics.rs` | `deferred_forms_include_unused_effects…` | row 24, narrower: `new Factory()` leaves `value` complete |
| `value_flow_inheritance.rs` | `null_heritage_is_an_explicit_semantic_boundary` | rows 24 and 31: the implicit `super(…)` to the heritage deferral is an external construction, located at the class declaration |
| `value_flow_accessors.rs`, `value_flow_receivers.rs`, `value_flow_dynamic_keys.rs` | `null` heritage, uninitialized receivers and keys, invalid prototype heritage | rows 10 and 31, narrower; an invalid prototype is reported where the lookup visits it (R8a) |
| `value_flow_classes.rs`, `value_flow_class_initializers.rs`, `value_flow_computed_members.rs`, `value_flow_auto_accessors.rs`, `value_flow_private.rs`, `value_flow_regexp.rs`, `value_flow_function_objects.rs`, `value_flow_object_super.rs`, `value_flow_conversions.rs`, `value_flow_arrays.rs`, `value_flow_primitives.rs` | collisions, nonconfigurable definitions, special writes, private failures, `__proto__` stores, nullish primitives | rows 9, 13, 14, 28–31, narrower where the unknown is not on the flow (tests now select the colliding field, the stored value's sinks or the failing read's value); rows 14 and 28 gain results (the setter's links; every colliding candidate) |
| `value_flow_located_boundaries.rs` | three envelope cases, the P37 `__proto__` case | rows 13 and R15: escape at the store, no effect from an object reaching `this`; the setter's links make the inherited read complete |
| `value_flow_array_length.rs` | `replacement_field_definition…` | row 28, narrower; section 9 lists the file as unchanged (owner ruling) |
| `value_flow_located_deferrals.rs` (new) | `a_prototype_link_from_an_external_value…` | row 15, wider: `ext` may be `null`, so `o.other = stored` also creates `o`'s own field, storage of the escaped `o`, which reaches `o.anything` too |

Oracle fixtures (`tools/value-flow-oracle.test.mjs`, 31 passed): `dynamic-keys`
(`singleton`, `exact`, `element` now complete: the envelope, started by an
external construction and a special write, is gone), `auto-accessors-replacement-define`
(the collision's witness now ends at the read) and
`auto-accessors-normalized-collisions` (every candidate installed: `got*` gain
`first` and `written*` gain `second`; the correction suite's
`byOrigin`/`byUnknown` become 14/0). Before the union the oracle showed
`written0` complete without its observed value, the soundness reason for it.

## Comparison with the baseline

Baseline binaries are the unmodified bytes (409 inputs bound by
`.cc/temp/v4b1/baseline-inputs.sha256`, SHA-256 `534517b5…4ab9`): debug
`e274c10f…e178`, release `9cd3ce94…63a5`. `.cc/temp/v4b1/comparison.test.mjs`
is V4a2's comparator rebound to them and to the current fixtures, over the same
3,064 requests (818 + 532 + 1,714). Final changed debug binary
`9cde3383…2ffe`, raw log `differential-1794470741917.jsonl` (SHA-256
`b338b6ce…8b7f`, byte-identical to the third, fourth and fifth candidates'
logs: the owned null-prototype slot, the shared null view and the filter
intersection change no compared request). Against the first candidate's changed answers
(`d2f58e59…0b9c`, `differential-1794440682042.jsonl`) only the two
`conversions` requests below differ: no other request stores onto a collided
key, uses an empty or primitive prototype, reads a `null` prototype through
the getter, selects a class whose construction reaches an external base, or
constructs an implicit-constructor class through an external base outside the
envelope, the cases the reviews fixed.
`families2.py` tags each differing request by the unknowns it loses, gains or
re-words, by results and witnesses. A lost unknown of another kind is
attributed to the moved families whose effects started that program's
envelope on the baseline when the program has no envelope afterwards; where
the envelope stays active and the program has a row-13 store, to row 13 (the
stored value no longer enters the receiver's unknown).

| Class | Requests |
| --- | --- |
| byte-identical | 2,188 |
| differing, every tag attributed | 876 |
| unattributed, or a result lost | 0 |

Tags over the 876 requests (a request has several):

| Tag | Requests | Family, direction |
| --- | --- | --- |
| the store's message reworded at the same site | 405 | row 13 |
| an unknown lost because the envelope a moved family started is gone | 295 (row 24), 264 (row 29), 184 (row 13), 29 (R15), 8 (row 14), 4 (row 28), 4 (row 30) | narrower |
| an unknown (a built-in read, an uncalled export's entry, top-level `this`) lost in a program that keeps its facts-side envelope, because the stored value no longer flows into the receiver's unknown | 24 | row 13, narrower (`envelope-builtin-read-*`, `envelope-export-target-*`, `envelope-this-*`) |
| the moved family's own unknown lost | 270 (row 29), 234 (row 24), 187 (R15), 93 (row 13), 40 (row 10), 17 (row 28), 5 (row 14), 4 (row 30) | narrower |
| message tie at a shared site and reason | 86 (store → object escape), 16 (row 29 reworded), 6 (call → external read), 4 (escape → built-in read), 3 (setter → R8a), 3 (call → R8a) | another unknown's message at the same site |
| results gained | 21 | row 28, wider (2); marker re-keying, wider, with row 24 in `slot-identity-local` (19): see "Owner rulings" |
| R8a / row 36 unknown added | 11 | rows 13, 24 and R15: the object now escapes by the ordinary rule outside the envelope, so V4a2's lookup rule applies |
| store unknown added | 3 | row 13, moved: the value escapes at the store |
| an implicit `super(…)`'s unknown moved from `new Derived()` to `class Derived extends Base {}` (`conversions`, `getterGot` and `stringGot --sources`) | 2 | row 24, moved: the class declaration is the implicit constructor's site |

## Owner rulings

Owner answer `285f98bf-b44e-4f7f-8320-e2b605963979` took the recommended option
on three questions and added a general ruling: section 5's rows and Part V are
the contract, section 9 is an incomplete migration list, and a difference is
attributed when a row of section 5, a removed relation of section 3 or the
marker re-keying explains it. Each change below is recorded under its row.

- **Row 28, wider.** Static collisions keep every colliding candidate
  installed; dropping them was sound only while the envelope covered the
  site. Smallest program (`auto-accessors-normalized-collisions`):
  `class C { accessor [+1] = p; set [1](v: any) { seen = v; } }`,
  `box[1] = q; const got = box[1]; const written = seen;`. Node gives
  `got === p` and `written === q`; without the union `written` was `complete`
  with no origin. Changed expectations:
  - oracle fixture `auto-accessors-normalized-collisions`: `got0`–`got3` gain
    `{tag: "first"}` beside `{tag: "second"}` and stay partial; `written0`–
    `written3` gain `{tag: "second"}` and are complete; the correction suite's
    `byOrigin`/`byUnknown` become 14/0 (`tools/value-flow-oracle.test.mjs`);
  - `value_flow_auto_accessors.rs::normalized_auto_accessor_descriptor_collisions_are_located_unsupported`:
    `seen` holds the stored value for the authored-setter variants;
  - comparison: `auto-accessors-normalized-collisions --name got0 --sources`
    and `--name written3 --sources` gain those origins.
  Collided declarations stay unadmitted for selection
  (`value_flow_accessor_selection.rs` unchanged).
- **Row 28, narrower:** `value_flow_array_length.rs::replacement_field_definition_converts_before_retained_descriptor_failure`.
  Checked against the baseline binary for all three field forms and the
  queries `got`, `read` (sources), `got`, `operand`, `payload` (sinks): no
  origin or destination is lost or gained. The answers lose only unknowns the
  envelope reported: the nonconfigurable definition's effect and the call
  boundaries it admitted. For the exact keys `got` no longer reports the
  definition's unknown, which is exchanged with `arr.length` only; for the
  dynamic key `operand` escapes into it and `got` still reports it. `got
  --sinks` and `read --sources` become `complete`: the rejected definition is
  exchanged only with the field that the computed length read never reads, as
  row 28 states. `got --sources` adds the external read `this.payload`
  (`operand` escapes at the conversion hook's call, outside the envelope).
- **Marker re-keying, wider.** A private read on an unknown receiver reads the
  receiver slot under `Filter::Reason`, as a public read of an unknown
  receiver does, so `--sinks` of that receiver gains the read's
  destinations. Smallest program: `class Priv { #x = {q: 1}; read(o: Priv) {
  return o.#x; } }`, `held.read(held); ext(held);` — `--sinks` of `o` gains
  `return` and `alias`. Changed expectations (comparison): `--sinks` at the
  private read's receiver of `scoped-builtin-read-private` (4:34),
  `scoped-call-private` (3:34), `scoped-export-target-private` (1:34),
  `scoped-external-store-private` (3:34), `scoped-this-private` (2:34),
  `scoped-two-calls-private` (4:34) and `scoped-unknown-receiver-private`
  (3:34) gain `return` and `alias`. In `slot-identity-local` (a script,
  where `new Box()` is now an external construction, row 24), 12 `--sinks`
  requests on `instance`, `Box` and its members gain the private readers'
  `return`, `read` and `getter` the same way; `Box.read --sinks` gains
  `getter` through `Box.prototype`'s unknown-key field, which exists once the
  prototype escapes at the construction (row 24). No Rust test changed for it.
## Tests and shapes

`tests/value_flow_located_deferrals.rs`, at `Project::value_flow`: 22 cases,
each beside an unrelated read that stays `complete` in both directions. Each
moved family is asserted in both directions on its own values, with exact
origins, destinations and unknown sites:

| Family | `--sources` | `--sinks` |
| --- | --- | --- |
| 9 | the nullish read's value: none, `complete` | the base: `complete` |
| 9, inside `try` | `caught` and `v`: exactly the `try` and `catch` deferrals and the envelope's call `lookup()` (facts-side row 7 keeps the envelope, R2); never the nullish read | — |
| 10 | the dynamic read: the field and its own built-in read; the empty receiver's read: none | the object: `complete` |
| 12 | the `delete` result: the computed boolean, `complete` | the symbol and string keys: the `delete` only; a project object's key: `complete` |
| 13 | another read of the primitive: its own unknown only | the stored values: the store only, not the call that supplied the receiver |
| 14, 15 | reads through the links: the stored prototype's field, `complete` | each stored prototype: exactly the getter read of its owner's links |
| 14, 15, empty or primitive chains | `{ __proto__: null }`, `o.__proto__ = null`: the own field written by a store, `complete`; `{ __proto__: 0 }` keeps the setter, whose prototype a read finds | the stored values: exactly the receiver's field and the read |
| 14, 15, a `null` prototype of an escaped owner | — | `nil` of `{ __proto__: nil }` passed to `consume(box)`: exactly `consume(box)`; a `null` that reaches the literal's prototype only through a call's return: its owner's escape; one stored by `early.__proto__ = late` before `consume(early)` and one stored after `consume(escaped)`: the escape and the store's own lookup unknown (the receiver's prototype may be external there); a `null` prototype of an object that never escapes: `complete` |
| 14, 15, 36, a `null` prototype used as a key | the getter's value: the `null` literal, `complete` | `nil` and the getter's value used as `ext[key]`, and a `null` used directly as `ext[direct as any]`: exactly that lookup's unknown |
| 14, 15, `null` through the getter | a borrowed method's `super.__proto__` on a `{ __proto__: nil }` receiver, and `set.__proto__` after `set.__proto__ = nil`: the `null` literal (the latter also the built-in prototype it had) | `nil`: the method's return, both reads, and the own `__proto__` field a later store may define on the empty chain |
| 24 | the result: the construction's unknown; a derived method's parameter: the `super(…)`; three constructions of an implicit-constructor class, with and without arguments: only the class declaration | arguments: the `new`, or the class declaration for an implicit constructor; a class and its subclass (implicit, explicit `super`, class expression): the explicit `super(…)` or the class declaration |
| 28 | the colliding read: every candidate plus the unknowns; another field: `complete` | a store onto the collided key (literal, computed with a setter, `static` class member): the field, the setter's parameter and the read, plus the unknowns |
| 29 | the instance's field: the construction and the external read | the initial value: the initializer |
| 30 | the failing read's value: its deferral | the written value: its deferral |
| 31 | a read through the class: the lookup's unknowns (R8a) | the heritage value: the class's deferral |
| R15 | the spread's yields: the element and the deferral | the array and its element: the deferral |

The four cases V4a2 moved here are included: `{ __proto__: ext }` (R8a; the
store's value now also reaches `o`'s other escape site, since `ext` may be
`null`), P28's `{ __proto__: proxy }`, P17's `delete` key and P30's inherited
element or getter under argument spread. On the pre-change module all 20 fail,
each at its family's assertion (`vrun-852e9d8e`, `red-receipt-4.txt`; the
first 18 also in `vrun-0315b5c6`, the first 15 in `vrun-594810e8`). The three cases added after review
(`a_store_onto_a_colliding_key…`, `an_empty_or_primitive_prototype…`,
`a_class_constructed_through_an_external_base…`) are the first review's
programs; `the_standard_getter_yields_a_null_prototype` and
`constructions_through_an_implicit_constructor_share…` are the second
review's, `a_null_prototype_escapes_with_its_owner` is the fourth review's,
and `a_null_prototype_read_through_the_getter_escapes_as_a_key` the fifth's:
on the fourth candidate's code, `Graph::intersect` matched `Primitives` before
`Nulls`, so the search dropped the key exit and `nil --sinks` was `complete`
(`vrun-adfa9be4`), while propagation still made the key escape; the graph
unit test failed on the same code at `Nulls and Primitives`.
It is red on the third candidate's binary (`round3-changed-tsparse`, the
fourth review's input): `nil --sinks` was `complete` with no unknown, and the
relayed `slow --sinks` was `complete` with only the call's parameter and
return (`red-null-escape.txt`); the `early` and `after` stores already reported
their owner's escape through the stored field and guard the store order.

`solve.rs` shapes:
- `moved_families_beside_unrelated_reads_are_linear_work_and_leave_reads_complete`:
  L1 with every family this candidate moves (nullish read, uninitialized key,
  external `delete`, primitive store, `__proto__` store and literal,
  external construction, a derived class of an external base, `null`
  heritage, a collision, a private read without the brand, and a store
  through an escaped callback's parameter, the marker receiver whose store
  hubs were removed) beside `size` reads `o.a`. It asserts no effect, linear
  escape links, inclusions, edges, steps and replays at 64/128/256, and `v0`
  is the literal, `complete`. The first version found private failures
  quadratic (one unknown per operation and receiver, each in every call's
  value); they are now one per operation.
- `null_prototype_stores_and_reads_are_linear_work`: `size` receivers given a
  `null` prototype by one setter store, `size` getter reads of one object
  whose prototype is `null`, `size` dynamic reads whose key may be
  `__proto__`, and the fourth review's program, `size` distinct `null`
  origins stored into one receiver's prototype (`setPrototype(null)` at each
  index). It asserts linear prototype bookkeeping (registrations and every
  inner traversal, counted in `Solver::prototype_work`, which the worklist
  does not count), total edges, inclusions, worklist steps, the transfer and
  filter work (`EscapeCounts::transfer_examined`: each edge and each value a
  filtered transfer examines) and the propagation edges examined
  (`Solver::edges_examined`). The second candidate backfilled every earlier
  owner at each registration and scanned each receiver's getter reads with
  `Vec::contains`; with that backfill reinstated, the bookkeeping reads
  2,340/8,772/33,924 and the assertion fails (`prototype-work-experiment.txt`).
  The third candidate added one filtered edge per `null` origin and owner;
  with those edges reinstated, the transfer work reads 19,993/60,409/202,681
  and the assertion fails (`null-origins-experiment.txt`).
  The review's program of `n` reads `table[k]` with an unknown key takes 12.8 s
  at 80,000 and 30.1 s at 160,000 reads (round 2: 13.0 s and 31.4 s);
- `constructions_of_one_class_with_an_external_base_are_linear_work`: `size`
  constructions, each with its own argument, of one implicit-constructor
  class whose base is external. On the previous candidate each argument list
  had its own `super(…)` unknown, which entered the class's shared receiver
  and was linked to every construction's callee: `--name unrelated --sources`
  took 3.9 s at 1,000 and 17.3 s at 2,000 constructions and failed at 4,000
  (release, `round2-release-tsparse`); the final release answers in 0.20 s,
  0.40 s and 0.94 s;
- the shared-alias shape, asserted (section "Markers and hubs");
- `finishing_pending_writes…` counts located unknowns, not effects, and a
  `delete` replaces the nullish read.

Left for later candidates: L1 with the facts-side families, L5, L9, L12, L13.

## Corpus diagnostic

The six frozen roots of `fixtures/value-flow/command-center-c-v0/requests.json`
ran one after another on the final release binary `aa0cadfc…caf7` through
`.cc/temp/perf-investigation/profile-run.sh` (600000 ms, 9400 MiB, no
sampling), then `observe-target` on the baseline release `9cd3ce94…63a5` for
the per-message comparison, on a desktop in use (`.cc/temp/v4b1/corpus-runs.sh`,
log `corpus-diagnostic.txt`). Every root's pathless answer digest equals the
earlier candidates' (`corpus-diagnostic-1.txt` to `corpus-diagnostic-5.txt`):
inside the corpus's active envelope, the review rounds' changes keep every
answer, the owned null-prototype slot and the filter intersection included.
These are diagnostics;
they make no claim about the 30 s or 2 GiB limits. Every root exits 1
(`partial`), and stderr holds only the time statistics. The answer copies,
about 440 MB each, were deleted after summary.

| Root | Wall | Peak footprint | Results | `external_code` | `unsupported_semantic_form` |
| --- | --- | --- | --- | --- | --- |
| `observe-target` | 54.8 s (baseline 53.9 s) | 7,956,463,616 B | 0 | 751,856 | 265,134 |
| `gateway-returns` | 52.4 s | 7,877,779,456 B | 8 | 751,856 | 265,134 |
| `predicate-mode` | 51.7 s | 7,986,159,616 B | 0 | 751,856 | 265,134 |
| `factory-deps` | 51.4 s | 8,009,609,216 B | 7 | 751,856 | 265,134 |
| `class-returns` | 52.0 s | 7,982,444,544 B | 25 | 751,856 | 265,134 |
| `module-const` | 52.4 s | 8,003,063,808 B | 24 | 751,856 | 265,134 |

Against V4a2's table (752,348 and 387,789 on every root): result counts are
unchanged; `unsupported_semantic_form` falls by 122,655 and `external_code` by
492. Facts-side effects keep the envelope active on the corpus, so every root
still reports every effect and every boundary the envelope admits. The
`observe-target` counts by message, baseline → final:

| Message | Before | After | Family |
| --- | --- | --- | --- |
| property read may have a nullish base and throw | 120,142 | 0 | row 9 |
| uninitialized property key, receiver or super lookup base | 2,288 | 0 | row 10 |
| delete may invoke external Proxy deleteProperty behavior | 329 | 0 | row 12 (key-escape unknowns are not effects; no root reaches one) |
| delete property reference may have a nullish base and throw | 52 | 0 | row 9 |
| property write to an unknown value …, `unsupported_semantic_form` | 191 | 0 | row 13: local, not admitted |
| property write to an unknown value … (old / new message), `external_code` | 134 | 133 | row 13: the boundary stays, reworded; one site now reports an object escape (tie) |
| `Object.prototype.__proto__` setter | 21 | 0 | row 14 |
| field initialization on an unexamined receiver | 3 | 0 | row 29 |
| iteration of a value other than an array literal or rest array | 1 | 0 | row 9 (below) |
| an object escapes here, `unsupported_semantic_form` | 0 | 19 | rows 13 and R15: an object stored into an unsupported receiver escapes at the store's unknown, which the envelope reports (17 at the former store sites) |
| an object escapes here, `external_code` | 124 | 125 | row 29 tie (one initializer site) |
| call may enter external or deferred runtime code | 503,646 | 503,656 | ties: 9 `in` sites and one setter site keep a call boundary at the same location (below) |
| property lookup may reach external code | 346 | 197 | 16 added, row 14; 167 removed (158 sites, 9 ties), row 9 (below) |

**Row 9 and the lookup sites.** On the baseline a Get on a `null` origin
yielded an unsupported unknown ("property read of a value without modeled own
storage"). A later keyed read whose receiver is that read's value, such as
`execution.contextStates[contextId]`, had an unknown receiver, so row 36 made
the key escape at the operation into its lookup unknown, a boundary the
envelope admits; an argument spread of such a value had a non-array operand
and an iteration effect (`...recorded.prepared` after `if (recorded === null)
return`). Under row 9 a Get on `null` transfers nothing, so both disappear. By
shape, the 167 removed lookup sites are 106 keyed reads whose receiver is a
read (two of them in optional chains), 49 keyed reads of a binding or parameter fed by one, 9 `in` tests (whose
location also holds a call boundary, which the answer now shows) and 3 keyed
stores. Causal check: a release binary built from the second candidate's bytes
(whose `observe-target` answer equals the final one) with only the row-9 test
in `Solver::access` disabled (`experiment-no-row9-skip`,
`d9378239…95b5`, reverted and checked by `cmp`) restores all 167 removed lookup sites
and the iteration effect on `observe-target`, and adds none. Reproduction:
`.cc/temp/v4b1-review-probes/corp3` (`exec!.states[k]` and
`take(...exec!.list)` on `let exec = null`): partial on the baseline with both,
`complete` on the final binary, as row 9 states.

**Row 14 and the added lookup sites.** The 16 added sites follow dynamic stores
whose key may spell `__proto__` (for example `reordered[editableIndex] =
target`, ``object[`k${index}`] = …``): the standard setter now stores the
values into the receiver's prototype links, and later lookups through the
receiver visit those unknown candidates (R8a).

The total reported unknowns fall from 1,140,137 to 1,016,990. Peak footprints
are 7.88–8.01 GB against V4a2's 8.38–8.53 GB (baseline `observe-target` this
round: 8.33 GB); wall times carry the desktop noise V4a2 recorded (about
15 s): the baseline's own `observe-target` took 57.2 s, 126.5 s and 53.9 s in
the last three rounds on the same bytes and answer.

## Receipts

- **Red.** `tests/value_flow_located_deferrals.rs` against the pre-change
  module (the five value-flow files swapped in from `.cc/temp/v4b1/pre-src/`,
  restored from `post/` and checked by `cmp`): 20 of 20 fail
  (`vrun-852e9d8e`, `red-receipt-4.txt`); earlier subsets in `vrun-0315b5c6`
  (18) and `vrun-594810e8` (15). The 21st case, the fourth review's, is red on
  the third candidate's binary and on the baseline (`red-null-escape.txt`);
  the 22nd, the fifth review's, on the fourth candidate's code
  (`vrun-adfa9be4`).
- **Registered checks on the final code** all ran after the last source edit
  (the reordered `intersect` arms); only documentation changed after them.
  - `tests/value_flow_located_deferrals.rs`, 22 passed: `vrun-c800576e`;
  - the 36 non-CLI `tests/value_flow_*.rs` roots: `vrun-f1e6eb42`;
  - `tests/value_flow_cli.rs`, alone: `vrun-3315a946`;
  - library root `src/lib.rs` (solver shapes, the three watch scaling tests,
    the repeated-solve fingerprint test, search and graph units):
    `vrun-f8b2ca7a`;
  - harness `tools/value-flow-oracle.test.mjs` and
    `tools/value-flow-scoped-boundaries.test.mjs`, 31 passed:
    `vrun-ab58d13e`;
  - lint, including the unordered-hash-iteration guard: `vrun-bbe2c315`;
    format: `vrun-3a026a3c`;
  - `tests/cli_registry.rs`: `vrun-b0d6af30`;
  - release build: `vrun-2cf65ae3`, binary `aa0cadfc…caf7`, also in
    `target/release/tsparse` (the build stamp holds a timestamp, so no
    rebuild reproduces a hash). The row-9 experiment binary exists only as
    `.cc/temp/v4b1/experiment-no-row9-skip`.
- `--value-flow` help text (`src/cli/registry.rs`, regenerated into
  `docs/cli-reference.md`): the sentences V4b-1 made false now state the
  moved rows — nullish bases throw and add no unknown (row 9, also for writes
  and `void` aliases, probed), writes to unmodeled receivers escape at the
  store (row 13), prototype initializers and `__proto__` stores set links and
  a `null` prototype escapes with its owner (rows 14, 15), collisions keep
  every candidate (row 28), and the envelope sentence names only the
  producers that still start it. No flag, message or exit changed;
  `tests/cli_registry.rs` passes (`vrun-b0d6af30`).
- Shape counts at 64/128/256 (`--nocapture`, `shapes-final.txt`, rerun on the
  final code with the same counts): moved
  families — escape links 3,840/7,680/15,360, inclusions
  10,582/21,142/42,262, edges 11,467/22,923/45,835 (the third candidate's
  11,211/22,411/44,811 plus the null views and owned null slots), steps
  22,702/45,358/90,670, replays 832/1,664/3,328; null prototypes —
  bookkeeping 324/644/1,284, edges 3,096/6,168/12,312, inclusions
  2,776/5,528/11,032, steps 5,553/11,057/22,065, transfer work
  9,520/18,992/37,936, propagation edges examined 2,127/4,239/8,463; constructions
  through an external base — links 918/1,814/3,606, inclusions
  1,311/2,591/5,151, edges 1,831/3,623/7,207, steps 2,242/4,418/8,770; shared
  aliases — links 650/1,290/2,570, inclusions 1,122/2,210/4,386, edges
  1,182/2,334/4,638, replays 832/1,664/3,328 (steps 15,291/55,099/208,443,
  printed only).
- Not addressed here (review advice): constructions with distinct arguments of
  one implicit-constructor class grow about threefold per doubling at 8,000
  to 16,000 sites, as on the baseline (one forwarded `super(…)` per argument
  list, re-dispatched per arriving instance); for a later candidate.
- Not addressed here (review advice): a direct read `lit.__proto__` on a chain
  that is definitely empty (`{ __proto__: nil }`, or after `set.__proto__ =
  nil`) still reports the `null` literal, where Node gives `undefined` because
  no getter is reachable; a sound superset, as row 14's entry records. Only a
  borrowed receiver read through `super` really yields `null`.
