# Value flow V4b-2: facts-side located deferrals (2026-11-12)

V4b-2 is the second candidate of [V4b](flow-plan.md#v4b-located-deferrals-and-removal-of-the-envelope).
It moves the facts-side producers of `Graph::effect` other than JSX,
decorators, direct `eval` and `import()` of a module in the examined universe
to their row of the [uncertainty design](value-flow-uncertainty-design.md)
(section 5), with the two solver-side leftovers V4b-1 listed. It is
uncommitted. Owner answer `048f5856` settled literal `import()` and JSX tag
names (section "Owner rulings").

## Identifier census (row 5)

An instrumented release build (census lines at the catch-all and at both
"runtime identifier has no examined lexical value" sites, reverted and checked
by `cmp`) ran the facts of the frozen corpus once (`.cc/temp/v4b2/census-raw.txt`).

The catch-all has 235,204 sites, 225,199 distinct locations. 21,927 of them
are bare identifiers:

| Position (parent kind) | Sites | Row |
| --- | --- | --- |
| `BindingElement` in an object binding pattern | 16,584 | 4 |
| `BindingElement` in an array binding pattern | 3,603 | 4 |
| JSX attribute name, JSX text, single-attribute `JsxAttributes` | 1,740 | 1 (JSX candidate) |

The separate unresolved-identifier effect has 21,168 sites. 13,634 of them are
JSX tag names (`div`, `span`; parents `JsxOpeningElement`, `JsxClosingElement`,
`JsxSelfClosingElement`). Owner ruling 2 assigns them to row 1, so they are
left out of row 5's totals. The other 7,534 are expression identifiers:

| Position | Sites | Treatment |
| --- | --- | --- |
| `undefined` | 7,049 | external read with its own unknown (row 5, row 32's rule; `undefined` is a property of the global object, an external value under section 4) |
| `globalThis` | 124 | the same |
| `meta` of `import.meta` | 69 | a meta-property's name carries nothing; the meta-property is row 22 |
| unresolved and JSON-imported names (`join` 263, `resolve` 13, …) | 292 | an external read, or for a JSON module's value the import's deferral (row 25) |

By parent kind the 7,534 are: `BinaryExpression` 4,827, `CallExpression`
822, `ConditionalExpression` 687, `PropertyAssignment` 496, `ArrowFunction`
206, `ReturnStatement` 178, `PropertyAccessExpression` 77, `MetaProperty` 69,
`ArrayLiteralExpression` 60, `NewExpression` 47, `AsExpression` 43,
`JsxExpression` 19, `CaseClause` 2 and `VariableDeclaration` 1 (an
initializer). Every one is a read, apart from the `MetaProperty` names and the
assignment targets among the `BinaryExpression` positions, which row 5 treats
by row 32's rule: a write escapes the stored value at its own site, the name's
external unknown, which its read shares.

No form outside rows 4, 5, 22, 25 and 1 occurs. `arguments` does not occur in
the corpus; it takes row 20.

## What moved

| Row | Now (owner) |
| --- | --- |
| 2 (interim) | `await`: the operand escapes into one unknown at the `await`, which is its value |
| 3 (interim) | async functions, arrows and methods are modeled functions, not constructors; a call's value is one deferral at the function, which its returns reach (`Function::result`) |
| 4 (interim) | declaration, parameter, `catch` and assignment patterns: the initializer (a parameter's argument and default) escapes into one unknown at the outermost pattern; each bound name, assignment target (a member target is a store of it) and the names of a `for … of` or `for … in` head receive it; defaults and computed keys escape into it. A rest pattern's input is its rest array, which holds every argument from its position on. A destructuring `for … of` or `for … in` head is a pattern of its own, into which the head's value (the iteration's unknown or the computed key) escapes. Pattern names are defined bindings, so their reads and writes add no row-32 unknown |
| 6 (interim) | array-literal and object spreads: the operand escapes; the array's elements or the object's unknown-key field receive the unknown; the literal keeps its identity |
| 7 (interim) | a thrown value escapes at its `throw`; `try` transfers nothing; a `catch` binding is its own unknown at the clause |
| 8 | `for … of` is a deferral at the statement (interim); the iteration of a value other than an array is a deferral at the iteration into which the operand escapes (`Solver::iterate`, interim); a `for … in` key is `computed` (the row's own treatment) |
| 11 | a literal `import()` resolving outside the universe, or to no program file, is an `external_code` unknown at the call into which its arguments escape (ruling 1) |
| 16 | generators: arguments bind normally; each call's value is a deferral at the call; `yield` operands escape at the `yield`, whose value is its own unknown; each returned value escapes at its own `return` only, and the explicit returns stay the selectable return slot, whose `--sinks` a `--returns` selection links to every return-site deferral (`Function::return_exits`); a generator's own `prototype` is a deferral at the function; generators are not constructors |
| 20 | `arguments`: the function's all-arguments target receives every argument of dispatch and external entry and escapes into the unknown at the site, which is its value |
| 21 | `new.target`: one slot per function once any is read; construction stores the constructed function, `super(…)` forwards the incoming value, a call stores nothing, arrows read their this-container's slot; an escaped or uncalled exported constructor stores itself and the entry's unknown. The solver stores each function once, from its own origin node; each slot through which it is constructed, escapes or is exported (every export holder, fields of exported containers included) gets a search-only edge (`Graph::report_edges`, crossed by `--sinks` only for an origin its root holds), one per (slot, function) pair, so `--sinks` of the class or function reaches every `new.target` read of its constructions without a per-origin transfer on a shared slot. Every `--sinks` view or projection that stands for a slot (a computed or exact field projected beside unknown-key storage, an instance-field projection, a getter-return view, a binding without an examined definition) copies that slot's relations through one owner, `Graph::copy_outgoing`, which carries the search-only edges with the ordinary ones. Outside a function it is a deferral |
| 22 | `import.meta` is an `external_code` unknown at the site |
| 23 (interim) | `using`: the binding holds the initializer's identity, and the resource escapes at the declaration |
| 25 (interim) | a JSON module adds nothing; a read of an imported JSON value takes one deferral at its import declaration |
| 26 | a side-effect import adds nothing |
| 27 | a name without an exact spelling makes its operation dynamic, with one unknown at the name that a load's value receives or a stored value escapes into, from the facts or, for a runtime key, from `Solver::resolve_key` |
| 31 | invalid forms are deferrals at their site, their evaluated operands escaping and their values and written targets receiving the unknown: a rejected rest parameter (its argument escapes, its binding receives the unknown), a rejected parameter property (its argument escapes; a rest one, which TypeScript still emits as `this.rest = rest` after TS1317, also writes the unknown into its field, through the same emission as an admitted parameter property: under native define semantics an empty own field is defined first, so an inherited getter-only accessor does not reject the write), a private name without a declaration (including `#constructor`; an access's receiver and a `#x in o` operand escape), `super` outside a method or derived constructor, `super.#x` (a stored value escapes), a TS1358 tagged template (tag and substitutions escape), a shorthand initializer outside a pattern, an assignment to a non-reference, and the deferred binary and unary operators |
| 5 | an expression identifier with no examined binding is an external read with its own unknown at the site; a write to one (`=`, compound and logical assignment) escapes the stored value into that unknown, by row 32's rule, so a stored function is entered with unknown inputs |

The owner of each decision: located deferrals are one `Graph::unknown` per
site, keyed by syntax node (`deferral!`, `escape!`, `pattern!`,
`assign_targets!` in `Facts::file`); whether an occurrence names a JSON value
is `binding::is_json_value` (beside `value_reason`, which spells it); which
file a literal `import()` resolves to is `BindingFiles::dynamic_import_file`
(the loader's retained `ModuleResolution`); whether a function is a constructor
stays `Facts::function_object` (ECMA-262 InstantiateOrdinaryFunctionObject; the
async and generator instantiations make none).

Unchanged, for later candidates: JSX elements and tag names (row 1),
decorators and decorated-class members (row 17), non-literal `import()` (row
18), direct `eval` (row 19), the module forms the catch-all still meets
(namespace imports, 30 corpus sites, and `export =` or `export default`
expressions, 251), and the envelope with its calls and escape effects. The
plan's status entry assigns the module forms and the in-universe literal
`import()` to V4b's last candidate, since the envelope cannot be deleted while
they produce effects.

**Row 11's interim cell is unsound for a module in the universe** (ruling 1).
Smallest program: `a.ts`: `export function f(x: unknown) { return x; }
f({ direct: 1 });` and `main.ts`: `const m = await import("./a");
m.f({ through: 1 });`. Under the plain deferral `m` is the import's unknown,
so `m.f(…)` is an external call at which `{ through: 1 }` escapes, and `f`'s
parameter answers `complete` with `{ direct: 1 }` alone. The in-universe
literal `import()` therefore stays an envelope effect here.

## Changed answers in the test roots

| File | Tests | Row, direction |
| --- | --- | --- |
| `value_flow_located_deferrals.rs` | `a_nullish_read_inside_try…` | 7, narrower: `caught` is the clause's unknown only; `v` is `complete` |
| `value_flow_located_boundaries.rs` | four envelope tests | fixture only: the envelope trigger `[...[]]` or a generator becomes `import(spec)` (non-literal, still an effect); baseline and changed binaries give the same answers for the new fixtures |
| `value_flow_basics.rs` | `deferred_forms_include_unused_effects…` | 8, 3, 23, narrower: `value` complete except its own return into the async deferral (sinks) |
| | `deferred_member_roots…` | 3: the async method's field holds its function, `complete` (result gained); its call stays partial |
| | `returns_address_the_selected_callable…` | R1 and 3: `Box.open`, `Box` and `later --returns` are `complete` (`later` gains its returned `{}`); `later --returns --sinks` reports the async deferral |
| `value_flow_accessors.rs` | `staged_forms_collisions…` (`super()`) | 31 with R2, moved: the getter returns the call `super()`, external at that call |
| `value_flow_arrays.rs` | `deferred_forms_and_unrepresentable_keys…`, the pattern loop | 4, moved to `[x]`; `x --sinks` narrower (`complete`) |
| `value_flow_auto_accessors.rs`, `value_flow_class_initializers.rs`, `value_flow_classes.rs` | unresolved keys, `outside()`, `throw`, `#constructor`, rejected parameter properties, unrepresentable names, async/generator members | 5, 7, 31, 27, 3, 16, narrower: the instance or class is `complete`; the form's unknown is reported by its own operand or value |
| `value_flow_class_initializers.rs` | `an_empty_instance_field_projection…` (renamed `…_is_complete_without_a_reached_unknown`) | section 9, narrower |
| `value_flow_classes.rs` | `deferred_runtime_keys…`, `unresolved_runtime_keys…`, `class_builtin_termini…`, the partial service fixture | 2, 16, 5, narrower (the service fixture now flows through `outside`) |
| `value_flow_computed_members.rs`, `value_flow_heap.rs`, `value_flow_receivers.rs` | unrepresentable names | 27, narrower: a definition's unknown reaches the stored value's sinks, a load's the read |
| `value_flow_computed_selection.rs`, `value_flow_selection.rs`, `value_flow_receivers.rs` | async and generator members | 3, 16: the name selects the field holding the function (result gained) |
| `value_flow_construction.rs` | `unknown_constructors…` | 3, 16: `new` of an async function or generator throws, `complete` and empty |
| `value_flow_conversions.rs` | `destructuring_and_other_protocols…` | 4, 8, narrower: `result` complete; the operand's sinks report the deferral |
| `value_flow_function_objects.rs` | `deferred_operations…` | 3: an async function's `prototype` read is `complete` and empty |
| `value_flow_object_super.rs` | invalid `super` forms | 31, narrower: `box.item` complete; the passed value escapes at the form |
| `value_flow_private.rs` | `invalid_private_forms…` | 31: `#constructor`'s initializer escapes at the member; the instance is complete |
| `value_flow_rest_parameters.rs` | rejected and pattern rests, async rests | 4 (moved to `[first]`), 31 (`last` complete), 3 (an async rest parameter holds its array, result gained) |
| `value_flow_scoped_boundaries.rs` | `deferred_forms_and_unresolved_capture_domains_retain_global_activation` (renamed `…_are_local_and_direct_eval_keeps_global_activation`) | section 9, inverted to locality for rows 3, 4, 5; direct `eval` keeps the envelope |
| `value_flow_spread_arguments.rs` | the three tests section 9 names and the service test | 8 and 6, narrower; each form now has its own array, because one that escapes at an array spread or `for … of` makes the call spreads of the same array deferrals too (V4a's protocol rule); message reworded (no writes or callback effects) |
| `value_flow_tagged_templates.rs` | TS1358 | 31: `quiet` complete; the substitution's sinks report the deferral |
| `value_flow_updates.rs` | pattern and invalid optional targets | 4 and 31, narrower |
| `value_flow_located_deferrals.rs` | generator `--returns` (new case) | 16: `last --returns` was a located unknown on the baseline (a deferred callable); its return slot now holds the returned values, `--sources` `complete` with them, and its `--sinks` report the escape at the `return` |
| `tests/cli_registry.rs` | help contract | the help now states that async functions and generators are modeled |
| oracle `updates` (`getterPayload`, `setterPayload`), `array-length` (`gotIdle`) | outcome `partial` → `complete`, origins unchanged | 7: their `throw` no longer starts the envelope |

## Comparison with the baseline

Baseline binaries are the unmodified bytes, V4b-1's finals (409 inputs bound by
`.cc/temp/v4b2/baseline-inputs.sha256`, SHA-256 `19d61d7d…1e900`): debug
`9cde3383…2ffe`, release `aa0cadfc…caf7`. `.cc/temp/v4b2/comparison.test.mjs`
is V4b-1's comparator rebound to them, over the same 3,064 requests; changed
debug `309328dc…17e4`, raw log `differential-1794492255315.jsonl` (the
classification equals that of the first candidate's log
`differential-1794479389052.jsonl`: no review's fixes change a compared
request). The fixture requests exercise rows 2, 3, 5, 6, 7 and 16.

For rows 4, 8, 11, 20 to 23, 25 to 27 and 31, `.cc/scripts-v4b2/extra_compare.py`
runs 47 probe requests (programs from the locality cases, each with the
unrelated read, both directions; `extra-differential.jsonl`) on both debug
binaries (rerun on the final binary: every answer equals the second
review's). No request loses a result or goes `complete` → `partial`. Every
probe was `partial` on the baseline. The 17 that turn `complete` are the
unrelated read in both directions (12), and outcomes their row states: a
`for … in` key and object (`fromKey`, `keyed`, row 8), `new.target` of a
construction (`fromNew`, `Made --sinks` with its three destinations, row 21)
and a `using` binding (`fromUsing`, row 23); every request that selects a
value flowing into a moved form stays `partial`, with that form's unknown.
`.cc/scripts-v4b2/classify.py` tags every differing request by the rows of the
unknowns it loses, gains or rewords; an unknown of another kind that a request
loses is attributed to the moved rows whose effects started that program's
envelope, when no kept effect remains in the program.

| Class | Requests |
| --- | --- |
| byte-identical | 2,058 |
| differing, every tag attributed | 1,006 (686 `partial` → `complete`, 320 stay `partial`) |
| unattributed, a result lost, or `complete` → `partial` | 0 |

| Tag | Requests | Row |
| --- | --- | --- |
| the moved form's own unknown lost | 700 (16), 205 (3), 30 (6), 16 (7), 16 (5), 12 (2) | narrower |
| an unknown lost because the envelope a moved form started is gone | 642 (16), 224 (3), 30 (6), 24 (2), 18 (5), 16 (7) | narrower |
| unknowns added in programs whose envelope is gone: row-13 stores 62, R8a / row 36 57, external reads 18, R4 12, the async deferral 8, uncalled-export entries 5 | 162 | the value now escapes by the ordinary rule at its own site, as in V4b-1 |
| message ties at a site | 29 (escape → store), 21 (call → R8a), 4 (call → external read), 3 (async effect → async deferral), 1 | another unknown's message at the same site |
| results gained | 10 | row 3: `slot-identity`'s `deferred` (its returned object and its function origin, 3); row 16 with owner ruling `285f98bf`: the seven `envelope-*-private` `--sinks` at the private read's receiver gain `return` and `alias`, as their `scoped-*` twins did in V4b-1, since the generator that started their envelope is local |

## Tests and shapes

`tests/value_flow_located_deferrals.rs`: 51 cases. The 30 that V4b-2 adds or
changes each test their family in both directions beside an unrelated read
that stays `complete`; on the pre-change module (the six value-flow files
swapped in from `.cc/temp/v4b2/pre-src/`, restored and checked by `cmp`) all 30
fail, each in its own body, never in the shared unrelated-read helper
(`vrun-4914bd33`, `red-receipt-5.txt`). The third and fourth reviews added
two, one per projection: `--sinks` of a constructor's field selected at a
computed name's `[` in an exported object, and `--sinks` of an exact field
`Ctor` projected beside unknown-key storage, each reach the constructor's
`new.target`. In the second, `k` holds two spellings (`let k = "x"; k =
"y";`), so `box[k] = {}` is a dynamic store into `box`'s unknown-key storage
and selecting `Ctor` builds the projection; with a single spelling the store
resolves to the exact field `x`, and the selection would borrow the field
without projecting. With `copy_outgoing` dropping the search-only edges (the
second review's behavior), both fail at their own destination assertion,
each with no destination at all (`vrun-20662ad6`); with the fix both pass
(`vrun-304f43ea`). The second review added three: every
exported alias (and an exported container's field) of a constructor reaches
its `new.target`; a rejected rest parameter property under
`useDefineForClassFields` true and false; each generator return escaping at
its own `return` only. The seven the first review added (a
rest pattern's later arguments, a generator's return slot, a `for … in`
pattern head, an invalid private access's receiver and `in` operand, a write
to a name without a binding, `new.target` as a `--sinks` destination, a
rejected rest parameter property's field) also fail on the first candidate's
code (`vrun-4487777e`).

`solve.rs` shapes (64/128/256, `shapes-1.txt`):
- `facts_families_beside_unrelated_reads_are_linear_work_and_leave_reads_complete`:
  L1 with every family moved here (await, async call, three pattern kinds,
  array and object spread, `for … of`, `for … in`, a non-array spread,
  `throw`/`catch`, `using`, `undefined`, a generator call and `yield`,
  `arguments`, `new.target`, `import.meta`, an unrepresentable name, a
  rejected rest). The facts make no effect and solving never enters the
  envelope; escape links 7,808/15,616/31,232, inclusions 18,121/36,233/72,457,
  edges 18,179/36,355/72,707, steps 35,155/70,291/140,563, replays
  1,536/3,072/6,144 (`shapes-3.txt`); `v0` is the literal, `complete`.
- `many_returns_of_one_generator_are_linear_work`: one generator with `size`
  returns of distinct objects; links 384/768/1,536, inclusions
  920/1,816/3,608, edges 910/1,806/3,598, steps 1,830/3,622/7,206; `v0`
  `complete`. With the first review's aggregation reinstated (the return slot
  feeding every return-site exit) the escape links read 8,448/33,280/132,096
  and the assertion fails (`generator-returns-experiment.txt`).
- `shared_constructions_beside_a_new_target_read_are_linear_work`: `size`
  classes constructed through one `new K()` site and escaping through one
  external call, beside a `new.target` read; links 1,990/3,974/7,942,
  inclusions 2,927/5,807/11,567, edges 3,818/7,594/15,146, steps
  5,407/10,719/21,343, and propagation edges examined 3,032/6,040/12,056
  (asserted linear too); `v0` `complete`. With the first review's per-origin
  transfer from each callee or escape slot reinstated, edges examined read
  7,064/22,296/77,336 and the assertion fails (`new-target-experiment.txt`).
  In release, the review's program (`k` classes through `make(K)` and
  `reg(K)`) takes 0.54/1.15/2.39 s at 4,000/8,000/16,000 classes without and
  0.57/1.20/2.42 s with one `new.target` read (`nt-timing.txt`; the first
  review's code added 0.35/1.29/5.07 s).
- `generator_and_async_calls_beside_unrelated_reads_are_linear_work`: L5 for
  the deferred calls moved here; links 768/1,536/3,072, inclusions
  2,698/5,386/10,762, edges 2,501/4,997/9,989, steps 4,436/8,852/17,684,
  replays 256/512/1,024; its stated answer at 64: `v0` is the literal,
  `complete`.

Left for V4b's later candidates: L5 with JSX elements and decorated classes,
L9, L12, L13.

## Corpus diagnostic

The six frozen roots ran one after another on release `3ff7bdc9…be66a` (built
by `storage-benchmark-build`, `vrun-fba68b17`) through
`.cc/temp/perf-investigation/profile-run.sh` (600000 ms, 9400 MiB, no
sampling), on a desktop in use (`.cc/temp/v4b2/corpus-runs.sh`, log
`corpus-diagnostic.txt`). These are diagnostics; they make no claim about the
30 s or 2 GiB limits. Every root exits 1 (`partial`), stderr holds only the
time statistics, and the answer copies were deleted after summary.

| Root | Wall | Peak footprint | Results (V4b-1) | `external_code` | `unsupported_semantic_form` |
| --- | --- | --- | --- | --- | --- |
| `observe-target` | 75.8 s | 7,767,617,536 B | 3 (0) | 711,231 | 148,802 |
| `gateway-returns` | 71.1 s | 7,688,019,968 B | 10 (8) | 711,231 | 148,802 |
| `predicate-mode` | 70.5 s | 8,650,231,808 B | 0 (0) | 711,231 | 148,802 |
| `factory-deps` | 73.6 s | 7,766,523,904 B | 7 (7) | 711,231 | 148,802 |
| `class-returns` | 75.3 s | 7,722,397,696 B | 33 (25) | 711,231 | 148,802 |
| `module-const` | 73.2 s | 7,772,508,160 B | 32 (24) | 711,231 | 148,802 |

Every root's pathless answer digest equals the first candidate's
(`df43b911…356f`; 70.8–77.0 s, 7.70–7.79 GB) and the first review's
(`cb55c46b…363b`; 72.7–79.9 s) and the second's (`2c121951…a270`;
69.0–91.0 s): inside the corpus's active envelope no review's fixes change an
answer. A first attempt of this round failed five roots on a full disk (`No
space left on device` writing the answer); after removing this worktree's
regenerable `target/debug/incremental`, the rerun above completed. The
`predicate-mode` peak is 8.65 GB this time against 7.75–7.78 GB in the earlier
rounds on the same answer. The wall times vary by about 15 s across
these rounds on the same answers, the desktop noise V4a2 and V4b-1 recorded.

JSX, decorators and in-universe `import()` keep the envelope active on the
corpus, so every root still reports every effect and boundary. Total unknowns
fall from 1,016,990 to 860,033. Re-running the four roots whose results changed
on both release binaries (`corpus-delta.txt`) shows no result lost; the gains
are row 3: `this` destinations of async methods and functions (`git(…)`,
`handshakeGET`, `identityGET`) and the bindings fed through them, and for
`observe-target` the objects and `null` that `cleanupTarget` and
`observeLinkedWorkflow({ … })` pass inside async functions, whose parameters
are now bound. Wall times rise by about 20 s against V4b-1's 51–55 s on the
same desktop: async bodies are now dispatched, and every new deferral is an
exit at which the envelope admits an escape effect.

`observe-target` by message, V4b-1 → V4b-2:

| Message | Before | After | Row |
| --- | --- | --- | --- |
| runtime form … deferred (catch-all) | 225,199 | 125,293 | 83,466 sites removed (2, 4, 6, 7, 8, 16 and async or generator methods); 16,440 now hold the envelope's object-escape effect at the same site; JSX, decorated members and V4d module forms remain |
| binding has no examined runtime definition | 226,572 | 179,699 | 4: 46,572 pattern names are defined bindings; 301 sites tie with a call |
| async and generator runtime transfers | 25,191 | 0 | 3, 16: 20,792 removed, 4,399 object escapes at the function |
| destructuring / binding patterns / assignment patterns | 7,987 / 3,096 / 19 | 0 | 4 (224 object escapes) |
| array spread iterates its operand | 2,914 | 0 | 6 (1,416 object escapes) |
| runtime identifier has no examined lexical value | 21,168 | 21,090 | 5 and 22: 69 `meta` names and 9 other names removed; the 13,634 JSX tag names and the 7,456 external reads, boundaries the envelope admits, remain |
| an object escapes here (unsupported / external) | 19 / 125 | 22,912 / 192 | the envelope's own effect at the new deferral exits (R1) |
| property lookup may reach external code | 197 | 6,148 | row 36 at keyed operations whose receiver now holds a pattern, `await`, `catch` or `for … of` unknown: 5,716 new sites, and 229 `in` sites and 8 store sites whose tie now shows R8a |
| property write to an unknown value | 133 | 232 | 13 applied to receivers holding the new unknowns |
| call may enter external or deferred runtime code | 503,656 | 503,739 | +316 sites, −233: 301 sites whose row-32 read won the tie (4: the name is now defined), 13 new calls in async and generator methods now modeled (3, 16), 2 other ties; 229 `in` sites now report R8a and 4 sites a store |
| dynamic import runtime behavior is deferred | 659 | 597 | 11: 62 literal imports outside the universe are external calls ("dynamic import of a module outside …") |
| import.meta is a host object | 0 | 69 | 22 |
| side-effect-only / JSON module | 44 / 6 | 0 | 26, 25 |
| iteration of a value other than an array | 3 | 0 | 8: the three are spreads of unknown values into `push` (`candidates.push(...messageContent)`, `out.push(...cascadeDiagnostics)`), now deferrals at the spread that this root does not reach |
| binding write has no examined runtime definition | 2 | 0 | 4: both are writes to names bound by `let { execution: nextExecution, outcome } = reservedSchedule` (`context-scheduler.ts` lines 1558 and 1559), now defined bindings (traced on both release binaries, `corpus-trace.sh`) |

## Owner rulings

Owner answer `048f5856-8330-4660-b065-ac9d54a663f7`:
1. Literal `import()` splits by resolution: outside the universe or
   unresolved, row 11's final `external_code` unknown at the call; into the
   universe, an envelope effect, assigned to V4b's last candidate (the summary
   namespace of row 18), which gives it the module's namespace value or the
   deferral with the module's exports escaping at the import through one hub
   per module.
2. JSX tag names stay with JSX: the JSX candidate owns the whole of row 1.

## Receipts

- Red: `vrun-4914bd33` (30 of 30 new or changed cases fail on the pre-change
  module); first red run before any edit `vrun-473b841c`; the first review's
  seven cases on the first candidate `vrun-4487777e`; the two projection
  cases without the fix `vrun-20662ad6`.
- Final code, every run after the last red-receipt restore:
  `tests/value_flow_located_deferrals.rs`, 51 passed, and the other 35
  non-CLI `tests/value_flow_*.rs` roots `vrun-9c1e0249`;
  `tests/value_flow_cli.rs` alone `vrun-449940f9`; `src/lib.rs` (the shapes,
  the watch scaling tests, graph and search units) `vrun-29aa5f27`; harness
  `tools/value-flow-oracle.test.mjs` and
  `tools/value-flow-scoped-boundaries.test.mjs`, 31 passed, `vrun-fc2f76fa`;
  lint with the hash-iteration guard `vrun-c4589faa`; format `vrun-02d58816`;
  `tests/cli_registry.rs` `vrun-d2722655`.
- The fourth review changed only `tests/value_flow_located_deferrals.rs`; the
  production sources are the third review's bytes, so the comparison
  (`differential-1794492255315.jsonl`), the probe requests and the corpus
  diagnostic on release `3ff7bdc9…be66a` stand for the final code.
- Help text (`src/cli/registry.rs`, regenerated into `docs/cli-reference.md`),
  `docs/value-flow.md`, `plugins/tsparse/skills/tsparse/SKILL.md` (plugin
  0.1.21) and `SHARED_AGENTS_BLOCK.md` state the moved rows.
