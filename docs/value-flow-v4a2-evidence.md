# Value flow V4a2: located boundaries and the stated assumptions (2026-11-11)

V4a2 of [the plan](flow-plan.md#v4a-located-boundaries-and-the-assumption-no-envelope-change)
is the first increment that changes answers. It removes the relations that
joined every external boundary to shared bindings, retained values,
iterations, membership tests and property reads, puts Part V's located
treatment in their place in the mode without effects, and makes every result
state three coverage assumptions. The effect envelope stays until V4b. It is
uncommitted. Owner answer `00a6ced4-d941-4bb8-9de7-aee482438144` decided how R4
applies to test fixtures (section "R4 and script fixtures"); owner answer
`df5fe07c-20e2-416a-a0fb-88c73f7142f4` added the "R4 consequence" class of the
comparison and moved four red cases to V4b (section "Owner decisions").

## What moved

Section and row numbers refer to the
[uncertainty design](value-flow-uncertainty-design.md).

- **Deleted** (`solve.rs`, `graph.rs`, `facts.rs`): `Solver::boundary_consumers`
  and `boundary_properties`; `Graph::external_exposures`, `exposed` and the
  exposure recording in `transfer`; `membership_tests`; `shared_bindings`;
  `captures` and capture exposure in `external_entry` and in hub entry; the
  retained-value back edge in `Graph::include`, with the retention hubs and
  `Graph::retains` that served only it. An external call's value is an entry
  only (R5).
- **R4**: each script-global binding has one boundary at its declaration
  (`Facts::script_globals`), exchanged for a mutable binding and an exit only
  for a `const`.
- **R16 (row 32)**: each read of a binding with no examined definition has its
  own boundary at the read (`Facts::read`); a write escapes at its own site. A
  selection of such a binding is a view over the binding and every read's
  unknown, so its answer keeps the external values. In the effect envelope the
  read's edge is omitted, as the exchange it replaces was.
- **R8a** (`Solver::access`, `dynamic_access`): a lookup that visits an escaped
  or unknown origin other than the receiver sends the receiver, and a store's
  value, to one `external_code` unknown at the operation; a load's value takes
  an unknown of the candidate's reason there. This replaces the inherited case
  of `unknown_read`. The escape change event is `Watches::escaped`: a newly
  escaped origin (`Graph::escapes`) replays every lookup that visited it.
- **Row 36**: the key operand's primitives and its conversion hooks' returns
  (`Graph::key_value_slot`) escape at a get, set or `in` whose lookup visits an
  unknown or escaped origin, receiver included, and at a definition on an
  unknown receiver. A store whose actual receiver may hold an unknown is
  such a definition too, whichever origin its lookup started from: OrdinarySet
  defines the property on the receiver, whose Proxy `defineProperty` trap
  receives the key. So a computed `super[key] = v` in an escaped method sends
  `key` out at the store, although its lookup starts at the home object's
  known prototype (`Solver::key_escape`, from `Solver::unknown_store`, beside
  the store's own unknown). `in` now runs a HasProperty traversal of its right operand
  (`Graph::memberships`) that reads nothing. A `delete` on an unknown receiver
  already sent its key to its effect; it now also sends the hook returns.
- **Row 37**: `Storage::Keys`, each allocation's keys slot, receives the key
  values of computed or dynamic definitions on it, and escapes with it. A
  store adds its evaluated key where OrdinarySet creates or writes the data
  property: on the actual receiver, whichever origin its lookup started from
  (`Solver::own_key`, from `store_data` and the unknown-key store), so a
  computed `super[key] = v` adds `key` to the receiver's keys, not to the
  home object's prototype. A store that reaches an inherited setter creates
  nothing and adds no key.
- **Row 38**: `Graph::possible_key` classifies a value as possibly `__proto__`
  or possibly `Symbol.iterator`. Computed origins carry the class of their
  producing operator (`KeyClass`), tagged template pieces their exact cooked
  and raw text, and a built-in conversion hook contributes any string. Readers:
  dynamic reads and stores (`__proto__` branch) and keys slots (iterator).
- **Rows 14 and 35**: the standard `__proto__` getter reads the receiver's
  prototype links (`Solver::proto_getter`); without links it is the built-in
  member read's unknown. A dynamic read takes the same branch when its key may
  be `__proto__`, and a dynamic store reaches the setter only then.
- **Rows 6 and 8**: each spread argument's operand runs an implicit
  `Symbol.iterator` lookup on arrays, counting unknown-key stores only for an
  escaped origin or one whose keys slot may hold the symbol, without a terminus.
  Anything it finds makes the spread a located deferral (`defer_iteration`).
  The standard yields stay the array's own elements, and a numeric read follows
  the operand's prototype chain.
- **P37**: OrdinarySet stops at an own definition, and skips the `__proto__`
  setter, only when the definition is guaranteed present
  (`Graph::guaranteed`): an object literal's own member, a class method or
  accessor (auto-accessor redirectors included) or a MakeConstructor property,
  with no `delete` whose possible keys include its key (`Graph::delete_key`, dot
  names spelled through Source) and an owner that never escaped.
- **Assumptions**: `coverage.assumptions` is `["closed_project",
  "unmodified_builtins", "source_semantics"]`, and the text header ends
  `closed project, unmodified built-ins, source semantics`, through the
  library, the direct CLI and the service.

Two choices go beyond the plan's text and are stated here:
- R8a's receiver and stored value always go to an `external_code` unknown. A
  first version used the candidate's reason, and an object escaping into an
  `unsupported_semantic_form` unknown started the effect envelope (R15).
- The iteration deferral for an in-universe candidate has reason
  `unsupported_semantic_form`, as the unknown table states. An array escaping
  into it therefore still starts the envelope through R15 until V4b.

## Marker uses

The retained-value edge in `Graph::include` and the inherited case of
`unknown_read` no longer exist. Two uses of a marker's located origin remain:

- `Solver::unknown_store` sends a value stored through a marker to the
  marker's hub (V4b, row 13, which moves unknown stores);
- `Graph::project_property`, an instance projection over a construction
  receiver holding markers, uses `inward` and `outward`. It was not rewritten:
  the receiver slot can hold markers of hubs other than its class's, such as a
  base class's after `super()` or an escaped replacement receiver's, whose exits
  the class's own outbound hub does not reach, and a receiver-slot edge for
  sources adds a hop that can change witness ties. No rewrite was found that
  keeps every answer. V4b rewrites it first, in the candidate that moves
  unknown stores and re-keys markers, or replaces it by a projection that
  reads markers by reason.

Two `Graph::inward` uses also remain: heritage from an unknown base and a
private read on an unknown receiver. They take the inbound hub only to keep
witness paths. The re-keying reads them from the operand slot under
`Filter::Reason`, so they need no increment of their own.

Markers therefore stay keyed by (hub, reason). The recorded shared-alias shape
stays recorded, not asserted.

## R4 and script fixtures

R4 gives every script-global binding an unknown, also in scripts with no
external code. Most fixtures were scripts by accident: with every other item in
place, 63 tests of the 35 non-CLI roots failed without R4 and 273 with it. The
owner ruled that section 9's list is incomplete on this point. Tests whose
subject is not script semantics became modules by a last line `export {};`,
which moves no location, and their expectation text is unchanged:

- `tests/support/mod.rs` gained `modules`, `module_project` and
  `module_fixture`, and `support::service::Service` gained `modules`. Every
  `support::project`, `Fixture::new` and `Service::new` call in
  `tests/value_flow_*.rs` uses them, except in
  `tests/value_flow_scoped_boundaries.rs` and
  `tests/value_flow_located_boundaries.rs`, and except
  `unexamined_global_reads_and_stores_expose_possible_accessor_effects`
  (basics) and the global-tag cases of
  `untagged_templates_external_tags_deferred_substitutions_and_escapes_stay_located`
  (tagged templates), which stay scripts. Tests that depend on top-level
  `this` also stay scripts: `staged_this_is_located_and_unused_free_this_is_not_an_effect`
  (`tests/value_flow_receivers.rs`). Its answers change by R4: `result`
  reports the call `plain()` as external (`app.ts:2`), and `captured` adds
  `holder.arrow()` (`app.ts:6`) beside the unsupported `this` at line 4.
- With the conversion and R4, the set of failing tests and their panic sites
  equalled the run with scripts and R4 disabled, apart from the script tests
  named below (`.cc/temp/v4a2/vf-run2-noglobals.txt`, `vf-run4.txt`).
- Oracle fixtures made modules the same way:
  `allocations`, the ten `auto-accessors-*` fixtures, `calls`,
  `computed-members`, `conversions`, `dynamic-keys`, `instanceof`,
  `private-members`, `symbols` and `updates` (`main.ts` each). The removal
  test's three appended-line positions in `tools/value-flow-oracle.test.mjs`
  moved from line 13 to 14 with it.

Script tests changed as section 9 states: the script cases of
`tests/value_flow_scoped_boundaries.rs` (`external_reads_and_script_shared_bindings_keep_their_own_sites`,
`global_declaration_environments_include_function_and_class_names`), basics'
unexamined global (line 3 to line 2), the global-tag template cases (the tag
call's site to `keep`'s declaration) and the R4 red test.
`tools/value-flow-scoped-boundaries.test.mjs`'s script test checks only the
runtime premise; its static side is the scoped-boundaries test above.

## Changed answers in the test roots

Each change and its section 9 family:

| File | Tests | Family, direction |
| --- | --- | --- |
| `value_flow_scoped_boundaries.rs` | `shared_prototype_mutation…` (renamed `a_shared_prototype_mutation_by_external_code_is_an_assumption_control`), `shared_prototype_consumers…` (only `+container` reaches external code, at the conversion), `shared_array_iteration_and_membership…` | R6–R8, assumption: complete |
| | `later_external_calls_can_enter_previously_escaped_callbacks` | R5, moved and narrower: `retain(callback)` only |
| | `ordinary_results_nested_storage_callbacks_and_captures_keep_located_paths` | R9 and R5: `captured` and `answer` sinks complete |
| | `an_external_property_read_keeps_its_own_unknown_and_the_original_read` | R5: `read` sinks complete (no back edge) |
| | `inherited_unknowns_keep_the_lookup_reason_for_exact_and_dynamic_reads` (now a module) | R8a, moved: the reason's unknown at the read |
| | `external_reads_and_script…`, `global_declaration_environments…` | R4, moved to declarations |
| `value_flow_unknown_stores.rs` | `prototype_writes…`, `external_and_deferred_receivers…` (external cases), `a_mixed_receiver…`, `modeled_stores_and_external_nested_reads…`, the counterexample (now a string receiver for the partial channel) | assumption (R13, P4); deferred receivers stay effects |
| | `a_callback_stored_through_an_unknown_or_deferred_receiver_stays_uncertain` | R8, narrower: the store's boundary no longer joined |
| `value_flow_basics.rs` | `deferred_forms_include_unused_effects…` | narrower: external read, store, call and conversion leave `value` complete; envelope forms stay partial |
| | `unexamined_global_reads…` | R4, moved to line 2 |
| | `declaration_file_bindings…` | unchanged (selection view) |
| `value_flow_accessor_selection.rs` | `empty_and_one_sided_read_roots…`, the setter-only channel case | narrower: complete |
| `value_flow_arrays.rs`, `value_flow_heap.rs`, `value_flow_dynamic_keys.rs` | ArraySetLength read; reads joined to a store into an external value only through boundaries | R8, narrower. A value stored into an external receiver keeps its own unknown at the store (`property write to an unknown value`); only the joins through other boundaries are gone |
| `value_flow_class_initializers.rs`, `value_flow_instanceof.rs`, `value_flow_auto_accessors.rs` | field or static-field definitions beside inherited setters (`every_uninitialized…`, `a_possibly_present_own_hook_field…`, native parameter `__proto__`) | P37, wider; instanceof is not in section 9's list for this family |
| | `__proto__` reads of instances (`special_keys…`, `exact_public_keys…`) | row 35: the class prototype, complete under define semantics |
| `value_flow_computed_members.rs`, `value_flow_computed_selection.rs`, `value_flow_object_super.rs`, `value_flow_rest_parameters.rs`, `value_flow_construction.rs` | reads reached only through R8's joins | R8, narrower; construction is not in section 9's list |
| `value_flow_conversions.rs`, `value_flow_dynamic_keys.rs`, `value_flow_instanceof.rs` | dynamic stores whose keys cannot be `__proto__` | row 38, narrower: no setter effect |
| `value_flow_spread_arguments.rs` | the export's entry beside `zero(...list)` | R9, narrower |
| `value_flow_located_boundaries.rs` | V4a1's `identity` sinks and two review cases | R5 and R8, narrower |
| `value_flow_cli.rs`, basics, selection, computed selection | assumption lists and header | the three assumptions |

`deferred_forms_and_unresolved_capture_domains_retain_global_activation`,
`a_late_global_effect_promotes_earlier_external_read_and_call_sites` and
`indexed_admission_histories_preserve_ordered_answers_and_replay`, which
section 9 replaces by locality tests, still pass unchanged: they exercise the
effect envelope, which V4a2 keeps. They are left for V4b.

Oracle fixtures: `scoped-boundary-stop` and `scoped-implicit-entry` are
assumption controls. The oracle credits an observation to an assumption a slot
names (`assumption`, summary `byAssumption`), and `savedObserved` is excused by
`retain(...)`. `delete`'s five rows become complete (R8), and the
`class-init-define` and `class-init-native` `fromQuietSetter` rows gain the
setter's payload (P37).

## Comparison with the baseline

The baseline binaries are the unmodified bytes, bound by
`.cc/temp/v4a2/baseline-inputs.sha256` (1,102 inputs; file SHA-256
`00564194…873d`): debug `7ca64284…5117` and release `c6dd53f8…374d`, which
are V4a1's final binaries (the value-flow sources equal V4a1's `post/`). The
pre-change module is in `.cc/temp/v4a2/pre/`.

`.cc/temp/v4a2/comparison.test.mjs` is V4a1's comparator rebound to these
binaries, recording instead of asserting, over the same 3,064 requests: the
818 determinism requests, the 532-request extension and the 1,714 generated
requests. The authored fixtures run from `.cc/temp/v4a2/fixtures-original/`,
whose 19 converted `main.ts` files have the appended line removed, so every
request runs on the original script program. Final debug binary
`24cead67…5fc0`; raw log `differential-1794431899339.jsonl`, SHA-256
`b673fbba…364f`. The log is byte-identical to the runs before the two
super-store fixes, so no comparison request exercises a computed super store, a
keyed store that reaches an inherited setter, or a computed store whose lookup
starts at a known origin but whose receiver holds an unknown.

`families2.py` classifies mechanically. A request is byte-identical, equal
after removing `coverage.assumptions`, or "R4 only" by the ruling's
normalization (drop R4's unknowns, allow complete → partial). Every other
request is tagged by each unknown it loses or gains, by message kind (13 listed
kinds; any other kind is flagged), by each message that changes at a shared
site, by gained or lost results, and by changed witnesses. A request is marked
a script program if any of its source files has no `import` or `export`. For
such a request, `families2.py` also runs a module copy (each script file gets a
last line `export {};`) in a temporary directory, for its tags. The "R4
consequence" class below is decided only by `r4class.py`'s in-place,
byte-identical rule. Every lost store-site unknown in a `--sinks`
answer is flagged and checked separately (`store-check.py`, below).

| Class | Requests |
| --- | --- |
| byte-identical | 282 |
| equal after normalizing `coverage.assumptions` | 1,751 |
| R4 only (the ruling's normalization) | 62 |
| R4 consequence (owner rule below) | 299 |
| script program that differs also as a module | 24 |
| module program, classified by tags | 646 |

The 299 "R4 consequence" requests follow owner answer `df5fe07c`. A request on an
original script program is in this class when the changed binary's answer on
the program's module copy is byte-identical to the baseline binary's answer on
the original program, after the assumptions normalization. The module copy is
the same text with a last line `export {};`, and it runs in place, so the
`project` path and every location are the same. The witness-path rule is not
used. `.cc/temp/v4a2/r4class.py` runs each copy in place, restores every file
and checks it by SHA-256. Of the 323 script-program requests that the "R4 only"
normalization leaves, 299 are in the class and 24 are not.

Within the class:
- 297 requests only gain unknowns. Each goes from complete to partial, keeps
  every result and its witness, and keeps every baseline unknown with its
  message and witness.
- 2 requests also gain a destination and lose nothing:
  `slot-identity-local`, `--at main.ts:3:15 --sinks` and `--at main.ts:3:23
  --sinks`. The script-global `box` (R4 unknown at `main.ts:3:7`) may be
  written by another script, so each key's read may yield the other key's value
  (`unknown_key_load`).
- 0 requests lose an origin or a destination that the baseline reported, so
  none is listed and none is a real difference.

The added unknowns are R4's own and its consequences. Another script may replace
a top-level binding, so a call of a top-level function is an external call
(`call may enter external or deferred runtime code`). `new` of a top-level class
is an external construction that starts the envelope:
`field initialization on an unexamined receiver`, and in 64 requests of the
auto-accessor fixtures `auto-accessor receiver has no initialized backing`, the
only message kind outside the classifier's list. Every other requirement of the
earlier R4 ruling still holds: a request that is neither "R4 only" nor "R4
consequence" is classified by its own family, below, or fixed.

The 670 requests of the last two rows, grouped by the families of their tags
(the 24 script-program requests are the rows with R4):

| Tags, family and direction | Requests | Example |
| --- | --- | --- |
| R16 lost (another use's unknown no longer reaches a read) and R5/R8/R9 losses | 186 | `review-routes`, `--name v --sources` |
| R16 lost with a changed witness only | 60 | `review-routes`, `--name route --sources` |
| R5, R8, R9 losses: call, external-read, built-in member, uncalled-export, external-delete and store-site unknowns no longer joined (the `delete` fixture's envelope disappears with them) | 126 | `review-f5`, `--name m --sinks` |
| changed witness only: same results and unknowns, another shortest witness after the removed edges | 46 | `review-ac1`, `--name leafy --sources` |
| R16 lost only | 119 | `review-traversed`, `--name o10 --sinks` |
| R8a: an external-read or call unknown's site now reports the lookup message (same reason and site) | 71 | `scoped-builtin-read-class`, `--name gone --sources` |
| R8a with R16 and/or R5/R8/R9 | 30 | `scoped-call-proto`, `--name alias --sources` |
| R4 with R8a and R5/R8/R9 (script) | 12 | `conversions`, `--name primitiveGot --sources` |
| R4 with row 38, narrower: a dynamic store whose keys cannot spell `__proto__` reaches no setter (script) | 8 | `slot-unresolved-5`, `--name result --sources` |
| R4 with R8a and an external construction's initialization effect (script) | 4 | `dynamic-keys`, `--name singleton --sources` |
| P37, wider: a field definition does not stop the inherited setter; results gained | 4 | `class-init-define`, `--name fromQuietSetter --sources` |
| R8a with a message tie: two unknowns share an export's site and reason, and the other message is reported | 3 | `scoped-export-target-private`, `--name alias --sinks` |
| Row 36, wider: a key escapes at a lookup through an escaped origin (complete → partial) | 1 | `review-shared-aliases`, `--name key --sinks` |

No request of the comparison loses a result. Results are gained only by the
four `class-init-define` requests (P37) and by the two `slot-identity-local
--sinks` requests in the R4 consequence class.

Store sites. 136 `--sinks` requests lose a `property write to an unknown value`
unknown, at 33 distinct stores. For 32 of them, `--sinks` of the store's own
right-hand operand still reports that store's unknown: the request lost it only
because the selected value reached the store through a removed join (R5, R8,
R9). At the remaining store, `receiver[key] = payload` in
`indexed-effect-admission/scoped`, the receiver now holds only its own
literal, which escapes at `target(receiver)` and `outside(receiver)`. Both
calls are still reported in `payload --sinks`. On the baseline the receiver
held an unknown only through the removed joins (R5, R9). A value stored into a
receiver that holds an external unknown keeps its unknown at the store, as on
the baseline (`Solver::unknown_store`).

Two fixes came from earlier runs of this comparison. A read of an undefined
binding briefly kept its own unknown edge in the effect envelope. It is now
omitted there, as the exchange it replaces was, while the read's boundary
still exists and joins the envelope. A store into an external value briefly
lost its store-site unknown; the review restored it.

## Owner decisions

Owner answer `df5fe07c-20e2-416a-a0fb-88c73f7142f4`:

1. The comparison's "R4 consequence" class and its rule, applied in
   "Comparison with the baseline". With the 62 "R4 only" requests and the
   fixture conversions, the class counts as attributed.
2. Four Red-list cases move to V4b. No envelope-mode placeholder is added.
   They are obligations of V4b's red file,
   `tests/value_flow_located_deferrals.rs`:

| Case | Probe | Waits for |
| --- | --- | --- |
| A prototype link set from `{ __proto__: ext }`: a lookup through it sends the receiver, and a store's value, out at the operation (R8a) | design R8a text; P5's shape on a literal prototype | row 15, literal `__proto__` |
| A `{ __proto__: proxy }` known literal: `in`, get and set keys reach the prototype's traps | P28 | row 15, literal `__proto__` |
| `delete` on a possibly unknown receiver: its string and symbol keys escape at the `delete` | P17 (`deleteProperty` trap) | row 12, `delete` (here an envelope effect that already receives the key) |
| An argument spread of an array whose prototype is an array with an element or a getter at index 0 yields that element | P30 | row 14, the `__proto__` setter (or row 15) |

The Red list's criterion covers the remaining V4a cases, all in
`tests/value_flow_located_boundaries.rs`.

## Tests and shapes

`tests/value_flow_located_boundaries.rs`, at `Project::value_flow`, has 30
cases: V4a1's nine and 21 new ones. The red receipt below runs them on the
pre-change module: 23 fail and 7 pass. The 7 are V4a1's six unchanged cases and
L2, which pins an answer the change keeps.

- R4, R5, R6–R8, R9 and R16, both directions: a script global's declaration
  unknown (and none in a module); per-read unknowns and the write's escape;
  a retained callback at `retain(…)` only and a call's value as entry only;
  spread, `in` and read of never-escaped objects complete beside an external
  call; captures through the escaped body only.
- R8a (P5): the receiver leaves at `second.area`, whose value reports the read
  and the prototype's escape; an unescaped class stays complete.
- Row 36 (P17): a symbol at a get and a string at `in` escape at the operation
  when the lookup visits an escaped prototype, and not otherwise
  (`a_key_escapes_where_its_lookup_may_reach_external_code`). P17's symbol at
  `in` escapes there while the receiver does not
  (`a_symbol_key_escapes_at_in_but_the_receiver_does_not`, R7). A literal
  element key `external["probe"]` escapes at the read of an external receiver
  (`a_literal_computed_key_is_one_of_its_owners_keys`).
- Row 37 (P29): computed and dynamic keys escape with their owners, and the
  store on the escaped owner hands its key to a possible trap. A literal
  computed key `{ ["secret"]: 0 }` is one of its owner's keys and reaches the
  callback of the call its owner escapes into; a never-escaped owner's literal
  key stays complete. `super[key] = 0` in a method of `box` adds `key` to
  `box`'s keys, so `box`'s escape reaches the callback, for an exact and for a
  dynamic (numeric) key; with another object passed in its place, `box`'s
  escape does not reach `key` (`a_super_store_records_its_key_on_the_actual_receiver`).
- Row 36 at a super store: `invoke(home.put, …)` lets external code call the
  method with a Proxy as `this`, so `super[key] = 0` sends `key` out at the
  store, for an exact and for a dynamic (numeric) key. Called only as
  `home.put()`, the exact key stays complete
  (`a_super_store_on_an_external_receiver_hands_its_key_to_a_trap`). With the
  dynamic key that control does not hold: the unknown-key store's value may be
  read at `home.put`, because an unknown-key read does not filter by possible
  key. That makes `home.put()` a call boundary whose unknown reaches `this`,
  both before and after this fix.
- Rows 6 and 8 (P18, P30 without an inherited element, P34): an own iterator
  makes the spread a deferral; an escaped array's spread is a deferral; a
  counter-filled array spreads its elements, complete; an object key whose
  `Symbol.toPrimitive`, defined after the store, returns `Symbol.iterator`
  makes the spread a deferral.
- Rows 14, 35 and 38 (P25, P32, P34, P38): `first.__proto__.k = v` reaches
  `other.k`, `inst.__proto__` is the class prototype and `Der.__proto__` the
  base class, a plain object's is external; dynamic keys from a literal and
  from a tagged template piece take the getter branch, other keys do not; an
  object key whose `Symbol.toPrimitive`, defined after the read, returns
  `"__proto__"` reads the instance's prototype, and a string key that cannot
  spell it does not.
- P37: a deleted own `__proto__` lets the store reach the setter, and a deleted
  method lets it reach the inherited setter; without the `delete` both stop.
- L2 and L3 at one size: a field read of an object escaping at three calls
  reports each call; each of three retained callbacks' parameters reports
  only its own `xI(…)` call, not the two later external calls.

Four cases of the Red list are not here. Each depends on a form that stays an
envelope effect until V4b, so a test added now could not fail for its own
reason. They are obligations of V4b's red file (see "Owner decisions").

V4a1's `identity` case keeps `--sources` and becomes complete for `--sinks`
(R5), and two V4a1 review cases lose the R8 join.

`solve.rs` scaling tests: L1 (`external_calls_beside_unrelated_reads_are_linear_work`,
the `c250_p250` shape), L2, L3, L4 (a script), L7 and L8 assert linear escape
links, value inclusions, total edges, worklist steps and watch replays at
64/128/256. The four L10/L11 shapes now assert the same totals; V4a1 printed
their total edges and steps, which grew quadratically. The alias shape keeps
not asserting worklist steps. The generated inputs of the watch, finishing and
heritage tests are modules (their R4 unknowns are not what they count). The
three watch scaling tests and the repeated-solve fingerprint test pass.

## Generated scoped project

`.cc/temp/v4a2/synthetic/cN/src/main.ts` is the `c250_p250` program (byte
identical at 250) at N calls `ext(i);` and N reads `export const vI = o.a;`.
Query: `--at src/main.ts:N+4:14 --sources` (the read `v0`), release binaries,
`TSPARSE_QUERY_TIMEOUT_MS=3600000`, `TSPARSE_MAX_MEMORY_MB=9400`, one run each
on a desktop in use (`timesynth.sh`, `synthetic-before.txt`,
`synthetic-after.txt`; on the final release `c74e2d25…d556`,
`synthetic-final.txt`: the same answers in 0.10, 0.10, 0.13 and 0.19 s, peak
footprint 23–42 MB). Nodes and edges are the solved graph's, counted by the
library test harness on the same program with a temporary ignored test
(`counts-test.rs`, removed again; `counts-before.txt`, `counts-after.txt`).

| Calls and reads | Before: answer | Before: wall, peak footprint | Before: nodes / edges | After: answer | After: wall, peak footprint | After: nodes / edges |
| --- | --- | --- | --- | --- | --- | --- |
| 250 | partial, the literal and 500 unknowns | 10.9 s, 420 MB | 3,772 / 881,270 | complete, the literal | 0.16 s, 24 MB | 2,260 / 2,005 |
| 500 | partial, 1,000 unknowns | 91.1 s, 1.31 GB | not counted (the harness ran out of memory) | complete, the literal | 0.20 s, 26 MB | 4,510 / 4,005 |
| 1,000 | partial, 2,000 unknowns | 767.1 s, 5.38 GB | not counted | complete, the literal | 0.16 s, 28 MB | 9,010 / 8,005 |
| 2,000 | `SemanticMemoryLimit` after 660.1 s at 9.86 GB | — | not counted | complete, the literal | 0.23 s, 41 MB | 18,010 / 16,005 |

After the change, edges are 8N + 5, value inclusions 8N + 8 and worklist steps
16N + 18, recounted on the final code with identical totals (`counts-final.txt`). The wall times are dominated by process start and project loading.

## Corpus diagnostic

The six frozen roots of `fixtures/value-flow/command-center-c-v0/requests.json`
ran one after another on the final release binary `c74e2d25…d556` through
`.cc/temp/perf-investigation/profile-run.sh` (600000 ms, 9400 MiB, no
sampling), on a desktop in use (`.cc/temp/v4a2/corpus-runs.sh`, log
`corpus-diagnostic.txt`, run directories `.cc/temp/perf-investigation/v4a2-*`).
These are diagnostics; they make no claim about the 30 s or 2 GiB limits.
Every root exits 1 (`partial`), and stderr holds only the time statistics.
Each answer is byte-identical to the runs on the binaries before the two
super-store fixes (`0027e4e7…00f5`, `ee0c56fd…e966`; same stdout SHA-256 on all
six roots).

| Root | Wall | Peak footprint | Results | `external_code` | `unsupported_semantic_form` |
| --- | --- | --- | --- | --- | --- |
| `observe-target` | 53.8 s (earlier runs of the same answer: 63.6 s, 51.2 s, 65.6 s) | 8,379,576,320 B | 0 | 752,348 | 387,789 |
| `gateway-returns` | 55.4 s | 8,421,224,448 B | 8 | 752,348 | 387,789 |
| `predicate-mode` | 59.5 s | 8,441,540,608 B | 0 | 752,348 | 387,789 |
| `factory-deps` | 58.9 s | 8,452,096,000 B | 7 | 752,348 | 387,789 |
| `class-returns` | 56.3 s | 8,460,996,608 B | 25 | 752,348 | 387,789 |
| `module-const` | 57.6 s | 8,526,278,656 B | 24 | 752,348 | 387,789 |

Against V4a1's table: result counts and `unsupported_semantic_form` are
unchanged, and `external_code` rises by 124 on every root (752,224 before). The
effect envelope is still active on the corpus, so every root reports every
effect and every boundary, and the same sites change on each. The
`observe-target` answer, compared with `observe-target-full/stdout.json` by
results and by unknowns' reason and location (`compare-observe.py`,
`corpus-delta.py`; the rerun, whose answer is byte-identical to the first run's,
for the messages, `corpus-delta-final.txt`):

- results: equal (none);
- 204 `Object.prototype.__proto__ setter` effects removed: dynamic stores whose
  keys cannot spell `__proto__` (row 38, narrower);
- 328 `property lookup may reach external code` unknowns added: R8a and row 36
  unknowns at operations whose lookup visits an unknown or escaped candidate,
  literal element keys such as `external["probe"]` included. They are
  boundaries, which the envelope makes effects, so every root reports them
  (R8a and row 36, moved and wider in the envelope until V4b);
- 28 sites keep their reason and location but report another unknown's message
  there (one per reason and site): 10 setter → call, 15 call → lookup, 2
  setter → lookup, 1 store → lookup.

Wall times carry desktop noise of about 15 s (`observe-target` took 63.6 s,
51.2 s, 65.6 s and 53.8 s in four runs of byte-identical answers); V4a1 recorded
48.6–52.3 s. Peak footprints are 8.38–8.53 GB against V4a1's 8.49–8.64 GB, within 3%.
The answer copies, about 487 MB each, were deleted after summary.

## Receipts

- **Red.** `tests/value_flow_located_boundaries.rs` against the pre-change
  module, swapped in from `.cc/temp/v4a2/pre/` and V4a1's `post/value_flow.rs`,
  each file checked against the baseline manifest. The final code was then
  restored from `.cc/temp/v4a2/post3/` and checked by `diff`. Receipt
  `vrun-aa7ab0d6`: of 30 cases, 23 fail (the 20 new red cases and the three
  changed V4a1 cases), and 7 pass: V4a1's six unchanged cases and the L2 answer
  pin (`.cc/temp/v4a2/red-receipt-4.txt`).
- **The two super-store cases.** On the pre-change code both fail at their
  controls: the old model joined every boundary, so even a receiver that never
  escapes reached `key`. On the V4a2 code before each fix they fail at the
  escape assertion, the reviews' counterexamples:
  - `a_super_store_records_its_key_on_the_actual_receiver`: `vrun-0fb6417a`;
  - `a_super_store_on_an_external_receiver_hands_its_key_to_a_trap`, with the
    new block in `unknown_store` disabled and then restored: `vrun-f88ac4ff`
    (`.cc/temp/v4a2/prefix-receipt.txt`).
- **Earlier red receipts:** `vrun-50ac2f65` (14 cases), `vrun-d0ce1780` (28
  cases), `vrun-0826f0f3` (29 cases).
- **Registered checks on the final code, all passed with zero skips:**
  - library root `src/lib.rs` (the solver scaling shapes, the three watch
    scaling tests and the repeated-solve fingerprint test): `vrun-4352778e`;
  - the 35 non-CLI `tests/value_flow_*.rs` roots, each path passed
    separately: `vrun-9abc40bb`;
  - `tests/value_flow_cli.rs`, run alone: `vrun-a693679f`;
  - `tests/cli_registry.rs`: `vrun-c1921683`;
  - harness `tools/value-flow-oracle.test.mjs` and
    `tools/value-flow-scoped-boundaries.test.mjs`: `vrun-8ffa0c94`;
  - format: `vrun-53298560`; lint, including the unordered-hash-iteration
    guard: `vrun-d38933ce`;
  - release build: `vrun-75720476`, binary `c74e2d25…d556`.
