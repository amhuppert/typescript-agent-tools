# Value flow V4b-4: decorators, eval, dynamic import and module forms (2026-11-13)

V4b-4 is the last facts-side candidate of
[V4b](flow-plan.md#v4b-located-deferrals-and-removal-of-the-envelope): rows
11 and 17 to 19 of the [uncertainty design](value-flow-uncertainty-design.md),
the module forms V4b-2 left on the catch-all, the JSX factories V4b-3 left as
effects (ruling `451c350d`), and, by owner answers `283b7741` and
`e1888e02`, enums, instantiated namespaces, import attributes and the
accessor shapes the catch-all inventory found. It is uncommitted and has had
three review rounds. The envelope's state, search join, calls and escape
effects stay in the code and no producer reaches them; its unit tests are
unchanged.

## What moved

| Family | Treatment | Row |
| --- | --- | --- |
| Decorated classes and members | The class is admitted (`facts::admitted_class`), so its body, `super`, parameter properties and private elements are modeled. One deferral at the first decorator (class, member, accessor or parameter, earliest in source): every decorator's value, the class, its prototype, the construction receiver (each instance) and each decorated member's initial value escape there; the class origin and binding receive it, so a construction through the binding may be of a replacement (row 24); a declaration's binding has a search-only edge to it, as row 21's `new.target` edges have, because the decorators receive the class before the binding holds it. With `experimentalDecorators` and `emitDecoratorMetadata`, the annotations `getOldTypeMetadata` serializes for a decorated declaration (`shouldAddTypeMetadata`, `shouldAddParamTypesMetadata`, `shouldAddReturnTypeMetadata`; the class's when the class or a constructor parameter is decorated) have each type reference's head read into the deferral, a superset of what `typeserializer.go` emits as values. A decorated accessor's pair adds its annotations too (`getAccessorTypeNode`, `getParametersOfDecoratedDeclaration`): the accessor of the same placement whose name `GetPropertyNameForPropertyNameNode` spells the same, resolved after the walk through `Source::effective_property_name_syntax` (`Facts::pair_accessors`), so `value` and `"value"` pair and a dynamic name pairs with nothing | 17 |
| Direct `eval` | Decided by spelling (`syntax::spells_direct_eval`); the call stays an ordinary call of what `eval` reads. A deferral at the call into which its arguments escape and which is its value. Each binder scope from the call's scope outward has environment hubs, made once (`Graph::hub` keyed by a scope node, linked by `Graph::link_hubs`): its value bindings feed its read hub, its write hub feeds its assignable bindings (not `const`, imports, enums, namespaces or an expression's own name), a parent's read hub feeds the child's and a child's write hub the parent's. The scopes and names are the binder's (`binding::environments`). The this-container's `this`, all-arguments and `new.target` slots and the home object join one hub pair per container, made once, which each eval links to with two edges (design section 6) | 19 |
| Module namespace objects | `binding::module_namespaces`, at link time: an alias to the module object resolves as `try_alias`'s `Namespace` kind (`module_object`), and each runtime export of `GetExportedNames` (own table, star exports without `default`, type-only routes dropped) resolves as a named import (`resolve_export`), with its declaration site. Facts make one `namespace` origin per module whose field `k` reads export `k` as a live binding, and the module-object bindings hold it: `import * as`, `export * as`, `import = require` (V4d's precise row, small enough to implement). The demanded modules reach a fixpoint (`Facts::prepare_namespaces`): an export holding another module's namespace object demands that module, so a namespace reached through another (`re.inner.f(…)`) is built. A binding no occurrence names (an anonymous `export default e` no import reads) is made from its declaration (`Facts::export_binding`) | 11, V4d |
| `export default e`, `export = e` | The binder anchors a non-entity expression at its keyword (`default_keyword`), and `default_exports` gives that binding the value, so importers receive it; an identifier is an alias already; a qualified name that is no namespace member escapes at the export | V4d |
| Literal `import()` in the universe | Awaited directly (`await import("./m")`), the host's fresh promise is resolved by PromiseResolve under `unmodified_builtins`: the `await` is the module's namespace. Used otherwise, for a module exporting `then` (P20), or for a module with `export =` (whose namespace is module interop, outside `source_semantics`), it is a deferral at the import where the namespace escapes; an awaited one of these keeps `await`'s own deferral | 11 |
| Non-literal `import()` | One summary namespace (`Report::Internal`) whose field `k` is fed from field `k` of every module namespace without a `then` export or `export =`, one edge per export; `--sources` names the module namespaces through search-only origins (`Graph::report_sources`). The resolution is the summary and the call's own `external_code` unknown; a promise not directly awaited lets the summary escape there. A module exporting `then` escapes at that export, one with `export =` at its exported value | 18 |
| JSX factory `eval`, `import`, `return` | `jsx::Head::Unmodelled(Construct)`: a direct eval in the element's scope, a non-literal import whose operands are the element's (the summary escapes at the element), or a deferral whose unknown the enclosing function returns | 18, 19 |
| Non-instantiated namespace | Erased (`facts::erasure`, porting `shouldEmitModuleDeclaration`), decided by `binding::module_instance_state` | — |
| Class index signature | Erased (`facts::erasure`, `typeeraser.go`'s `KindIndexSignature`), static and `readonly` ones too | — |
| Enums, instantiated namespaces | Interim until V4d, beyond section 5 (answer `283b7741`): a deferral at each declaration, exchanged with its binding (so a merged function or class escapes there); enum initializers escape, computed member names included; a namespace's exported members (a dotted `A.B`'s inner namespace included) exchange with it; `const` enums alike, inlining not modeled; `ConstEnumOnly` namespaces are treated as instantiated; ambient ones are erased | — |
| Import attributes | The deferral rule at the clause; its values are string literals and it binds nothing | — |
| Accessors with an explicit `this` parameter, setters with a pattern parameter | Admitted (answer `e1888e02`): `callable_shape` judges arity without the `this` parameter `typeeraser.go` erases, and accepts a destructuring setter parameter, which row 4's interim deferral binds | — |
| Accessors TypeScript rejects | Row 31's deferral at the member (answer `e1888e02`): a getter with parameters (TS1054), a setter without exactly one (TS1049) or with an optional (TS1051) or rest (TS1053) one is `callable_shape`'s `RejectedAccessor`; its function is modeled, and `Operation::Deferred` makes one unknown exchanged with the (owner, key) field (`Graph::collision`, row 28's), into which the function escapes | 31 |

Why these module treatments: the namespace object is cheaper than the
deferral (one origin and one edge per export of each demanded module) and
makes namespace imports, `export * as`, `import = require` and awaited
literal imports precise; the deferral remains for a promise whose resolution
needs V4c's async model, and for interop. A read through a non-literal
import's resolution is also a read of its external value, which the existing
row exchanges with an unknown at the read; a method call through it hands
the summary to the possibly external callee as `this`, so every export
escapes there. Both are sound and stated in the tests.

## Changed answers

Every expectation that changed, with its row and direction. No answer that
stays `complete` loses an origin or destination. The only `partial` →
`complete` changes are the admission corrections of answer `e1888e02`, which
is the row that states them.

| Test | Change | Row, direction |
| --- | --- | --- |
| `value_flow_located_boundaries.rs`: the four `import(spec)` envelope tests | the unrelated reads report no unknown | 18, narrower (answer `283b7741`) |
| `value_flow_located_deferrals.rs::a_literal_import_outside_the_universe_is_an_external_call` (its in-universe half) | an unknown at the import instead of the envelope; unrelated reads `complete` | 11, narrower |
| `…::an_eval_import_or_return_factory_keeps_the_project_wide_effect` → `…_takes_its_constructs_local_treatment` | each element's own construct | 18, 19, narrower |
| `value_flow_scoped_boundaries.rs::…direct_eval_keeps_global_activation` → `deferred_forms_unresolved_captures_and_direct_eval_are_local` | `unrelated` `--sources` `complete`; `--sinks` only the eval, which may call `local` | 19, narrower (section 9's inversion) |
| `value_flow_accessor_selection.rs::unadmitted_declaration_anchors_stay_located_unknowns` | a decorated getter selects its prototype field: the literal and the domain | 17, moved, origin gained |
| same test: `set item({a}: any)` leaves the unadmitted list; its name selects the field, `complete` and empty in both directions | admission correction: ECMAScript accepts a destructuring setter parameter (row 4 binds it) | answer `e1888e02`, `partial` → `complete` |
| `value_flow_accessors.rs::staged_forms_collisions_and_exact_name_failures_remain_located_unknowns`: `set item(this: any, value: any)` | the setter-only read is implicit undefined, `complete`, no origin | answer `e1888e02` admission correction (`typeeraser.go` erases the `this` parameter), `partial` → `complete` |
| same test: `set item({value}: any)` | the same | answer `e1888e02` admission correction (a destructuring setter parameter), `partial` → `complete` |
| same test: the rejected shapes (a getter with a parameter, setters with none, two, an optional or a rest parameter) | still `partial` with an unknown at the member, now row 31's member deferral instead of the catch-all | 31, moved |
| `value_flow_auto_accessors.rs::unsupported_auto_accessor_forms_keep_located_unknowns` | `box`'s unknown moves to `new Box()`; the initial value reaches the domain | 17, 24, moved |
| `value_flow_class_initializers.rs::unsupported_members_and_initializer_effects_…` | the decorated case's unknown moves to `new C()` | 17, 24, moved |
| `value_flow_classes.rs::staged_class_forms_and_invalid_definitions_…` | decorated constructions keep their instance, external at `new C()` | 17, 24, moved, origin gained |
| `value_flow_computed_selection.rs::unsupported_computed_members_…` | decorated computed members select their fields, with the domain | 17, moved |
| `value_flow_function_objects.rs::deferred_operations_do_not_gain_false_complete_…` | a decorated class's `prototype` is an origin, beside the domain | 17, origin gained |
| `value_flow_selection.rs::unsupported_member_forms_…` | a decorated private auto-accessor selects its field, with the domain | 17, moved |
| `cli_registry.rs::value_flow_help_…` | the help sentence for decorators | 17 |

The differential comparison (`.cc/temp/v4b4/comparison.test.mjs`,
V4b-3's comparator rebound to the V4b-4 baseline) runs every authored
value-flow fixture request (818), the remaining fixture families (612) and
V4a-1's generated escape shapes (1,714) on the baseline and the changed debug
binary: all 3,144 pairs are byte-identical in exit status, stdout and stderr
(`classify.py`: 0 differing, none unattributed). No value-flow fixture uses
a V4b-4 family, so the changes above are the whole answer change.

## Catch-all inventory

Any catch-all site is an effect, and an effect makes search join every
runtime slot to every effect, so one answered query per project lists every
site. `.cc/scripts-v4b4/catch_all_inventory.py` and `catch_all_retry.py`
query every project under `fixtures/`, `.cc/temp/c-v0m`,
`.cc/temp/v4a1/extra` and the review's probes (`.cc/temp/v4b4-review/probes`).
Three syntax sweeps cover what fixtures lack (`.cc/temp/v4b4/sweeps`):
`first` (imports and type-only exports, labels, `switch`, sparse arrays,
`satisfies`, assertions, logical assignment, `bigint`, regexp, templates,
async generators with `for await`, `yield*`, `await using`, `new.target`,
`#x in o`, static blocks, `accessor`, abstract members, `declare global`,
`export default function`, enums, namespaces, index signatures),
`typescript` (class modifiers, `declare` and definite fields, overloads,
`this` parameters, instantiation expressions, type arguments on calls,
`new` and tags, `export import`, string export names, JSX namespaced names
and spread children) and `accessors` (every accessor shape, valid and
rejected, on classes, statics, private names, computed names and object
literals).

Kinds the inventory found, in order, and their treatment:
- import attributes (`fixtures/references/imports-exports`): the deferral
  rule;
- enum and instantiated namespace declarations: the interim deferral;
- class index signatures (review): erased;
- accessors with an explicit `this` parameter, pattern-parameter setters
  (sweep): admitted;
- accessors TypeScript rejects (sweep): the member deferral;
- computed enum member names (review probe `s1`): part of the enum's row.

Final run, on the final debug binary
(`e96883a10225b0463418d07494a2da8f03a16c2c8e8480c549003d2bc919f6d3`):

| Input | Projects | Answered | Catch-all sites |
| --- | --- | --- | --- |
| `fixtures/`, `.cc/temp/c-v0m`, `.cc/temp/v4a1/extra`, review probes (first pass, one root per declaration) | 652 | 564 | 0 |
| the 88 without a selectable root, retried at up to 60 identifier positions | 88 | 37 | 0 |
| sweeps `first`, `typescript`, `accessors` | 3 | 3 (`complete`) | 0 |
| corpus, six roots at 14,000 MiB | 1 | 6 | 0 |

The 51 projects that answer no query
(`.cc/scripts-v4b4/catch_all_unanswered.py`,
`.cc/temp/v4b4/catch-all-unanswered.txt`) are:
- 39 type-level programs: every tried position is `not_found`, and none has
  a non-ambient `const`, `let`, `var`, `function`, `class`, `enum` or
  `namespace` declaration;
- 2 with only declaration files or JSON;
- 10 that fail to load by design: the five `slot-failure-*` programs of
  `.cc/temp/c-v0m` (`Binding`, `Io`, `ResourceLimit`, `Syntax`,
  `Unsupported`), `UnresolvedImport` in three `fixtures/types` programs,
  `Binding` in `native-class-targets/namespace-first` and `Io` in
  `flow-cli`.

No envelope starts anywhere, and no unknown carries the catch-all's message
("runtime form and its possible writes/callback effects are deferred beyond
V1"). **Disposition (answer `e1888e02`):** every kind the inventory found,
valid or invalid, now has a treatment above, and none still reaches the
catch-all. The catch-all stays as code, unreached by every inventoried
program, until the next candidate removes it with the envelope. The
inventory covers these inputs only; it is not a proof over all syntax.

## Tests and shapes

`tests/value_flow_located_deferrals.rs`: 89 cases, 23 new or changed, each
in both directions beside a read that stays `complete`: P26 (an
`addInitializer` callback's `this`, instance fields, the class's sinks), P33
(metadata, with and without the option; a decorated accessor's pair by
property name, including `value` with `"value"` and a dynamic name that does
not pair), P21 (an enclosing binding and a held object's field written,
`this` through a method call, an unnamed extra argument, `new.target` of a
derived class, `super`, a sibling scope and another module untouched), the
summary namespace (distinct names, a module exporting `then`, a promise used
as a value, an anonymous default no import reads), V4b-2's smallest
literal-import program, namespace imports with `export * as` and `import =
require`, a namespace reached through another (`export * as`, a re-exported
namespace import, an awaited literal import, the outer namespace passed to
external code), a dynamic import of an `export =` module (literal and
through the summary), `export default` and `export =`, the JSX factories, a
non-instantiated namespace, class index signatures, enums and namespaces
(merged with a function, merged declarations in one module and across
scripts, nested exported and non-exported, dotted, `const`, ambient, a
computed member name), import attributes, accessors with a `this` parameter
and pattern-parameter setters (a getter's return reaching a read, a stored
value reaching the setter's parameter, a pattern setter's value reaching its
pattern's deferral), each rejected accessor shape, and every V4b family in
one project (ac-3; the accessor shapes, `export =`, import attributes, a
field initializer on an external receiver and index signatures included).
With the pre-change tree swapped in (`.cc/temp/v4b4/pre-src`, restored,
checked by `diff` and touched so cargo rebuilds), all 23 fail
(`vrun-3e2d845f`).

`solve.rs` shapes, linear at 64/128/256 in escape links, inclusions, edges,
worklist steps and replays, with their answer at 64:
`decorated_classes_beside_unrelated_reads_…` (L5), the reads `complete`;
`non_literal_imports_of_distinct_names_are_linear_work` (L9), a read reports
its one module and two external unknowns; `eval_environments_…` (L12), a
block's binding reaches only its own block's eval;
`eval_implicit_bindings_are_linear_work` (L12's implicit bindings: one
function with `size` evals called with `size` distinct objects, quadratic in
escape links before the container hubs: 9,117 / 34,589 / 134,685);
`construct_factories_beside_unrelated_reads_…` (L13 with the `eval`,
`import` and `return` factories). The design's stated exception,
`non_literal_imports_of_one_shared_name_cost_their_answer_term`, asserts
*A* = *M* · *m* and that each count stays O(*A* + *n*) (its ratio to *A* +
*n* does not grow); each read reports all *M* exports.

## Found by the corpus diagnostic

The first corpus run failed every root with `Internal` ("a bound lexical
symbol has no declaration site"): `src/cli/commands/ask/handler.ts` ends with
`export default mutation(handler);`, which no import reads, so its binder
symbol has no indexed site, and the summary namespace asked for every
export's binding. The export table now carries each target's link-time
declaration site; a binding with no indexed site is made there and
registered at that anchor, where `default_exports` gives it the exported
value (`Facts::export_binding`). A symbol with neither stays an `Internal`
failure. Test: `a_summary_namespace_holds_an_anonymous_default_no_import_names`.

## Corpus diagnostic

The six frozen C-V0 roots, one after another, on the final release binary
`be9276a670d004a9366770732eda7dd7127f22e91b270da812ed14a4cd704b15`
(`.cc/temp/perf-investigation/profile-run.sh`, 600,000 ms, sampling 0;
`.cc/temp/v4b4/corpus-runs.sh`). Answer copies were summarized and deleted;
the error kinds come from each run's `run.log`.

At the brief's 9400 MiB, every root stops at the memory limit
(`SemanticMemoryLimit`, exit 1, 386 bytes of stdout, no results):

| Root | Wall (s) | Peak footprint (bytes) |
| --- | --- | --- |
| observe-target | 79.3 | 9,888,112,640 |
| gateway-returns | 76.1 | 9,862,660,096 |
| predicate-mode | 76.2 | 9,864,392,704 |
| factory-deps | 75.6 | 9,863,032,832 |
| class-returns | 76.5 | 9,859,719,168 |
| module-const | 75.2 | 9,859,014,656 |

This is the first corpus run with escape linking active (V4b-3's roots
started the envelope, which needs no escape links). To see the answers, a
supplementary run at 14,000 MiB (`corpus-runs-14000.sh`, otherwise the same):

| Root | Wall (s) | Peak footprint (bytes) | Outcome | Results | Unknowns |
| --- | --- | --- | --- | --- | --- |
| observe-target | 132.7 | 10,215,510,016 | complete | 3 | 0 |
| gateway-returns | 96.1 | 10,197,520,384 | complete | 10 | 0 |
| predicate-mode | 91.9 | 10,185,474,048 | partial | 0 | 1 |
| factory-deps | 92.0 | 10,191,290,368 | complete | 7 | 0 |
| class-returns | 93.2 | 10,223,333,376 | partial | 34 | 220 |
| module-const | 92.7 | 10,187,251,712 | partial | 33 | 220 |

Three roots are `complete`. The unknowns by reason and message:
- predicate-mode: 1 `external_code` "call may enter external or deferred
  runtime code; …".
- class-returns and module-const, each: 217 `external_code` (119 "call may
  enter external or deferred runtime code; …", 76 "property lookup may reach
  external code: an escaped or external object, or a Proxy, …", 22 "property
  read of an external value may enter external code; …") and 3
  `unsupported_semantic_form` ("destructuring is deferred: its initializer
  escapes here and the names it binds receive this unknown", row 4's interim
  deferral).

No root starts the envelope, and none reports a "deferred beyond V1"
unknown; V4b-3 reported 737,614 unknowns on each root.

Results against V4b-3 (its table: 3, 10, 0, 7, 33, 32): four roots return the
same count, and class-returns (33 → 34) and module-const (32 → 33) each gain
one destination and lose none. `.cc/temp/v4b4/corpus-results-diff.sh` runs
both requests on the baseline release binary
(`5294c7c7d1bc3e3492396fef05b9c2a4b131483b3d8b02620954379cfd782d74`, V4b-3's
bytes, 9400 MiB) and the final release binary (14,000 MiB), and compares
results without paths (`corpus-results-diff-final.txt`). In both requests the
gained result is the field `defaultGitClient` of the namespace object of
`src/lib/git/client.ts` (owner kind `namespace`). Both roots ask for the
sinks reaching `export const defaultGitClient` (`client.ts:58`): module-const
selects it, class-returns selects the returns of `class ExecFileGitClient`
(`client.ts:41`), whose instance it holds. `src/lib/workflows/merge/actors.ts:847` and `:865`
read it through `const { defaultGitClient } = await import("@/lib/git/client")`:
an awaited literal import of a project module is that module's namespace
(row 11), whose field reads the export as a live binding. This is a new
destination, wider and sound. Under V4b-3 the import started the envelope,
which reported every effect instead. The destructuring that receives the
namespace is row 4's interim deferral; the three `unsupported_semantic_form`
unknowns are that row's message. The diff was rerun on the final binaries,
with the same result as in the first round; the answer copies were deleted.

No stderr lines beyond the time statistics. This is a diagnostic only: it makes no claim
about the 30 s and 2 GiB limits.

## Receipts

Binaries and inputs:
- baseline: debug `de39ffadff778c82a5aa865c5a2795f371b3b68d34c9c6e714a17535b46babc4`,
  release `5294c7c7d1bc3e3492396fef05b9c2a4b131483b3d8b02620954379cfd782d74`,
  built from the pre-change bytes (`.cc/temp/v4b4/pre-src`); their manifest
  `baseline-inputs.sha256` (411 inputs) has SHA-256
  `b6a8ccb7a63d078f0e2d7b2801e44b221bdb5147727fd776c4e76535f0f8b13b`.
- final: debug `e96883a10225b0463418d07494a2da8f03a16c2c8e8480c549003d2bc919f6d3`,
  release `be9276a670d004a9366770732eda7dd7127f22e91b270da812ed14a4cd704b15`
  (`storage-benchmark-build`, `vrun-3d2b398a`); their manifest
  `final-inputs.sha256` (413 inputs: `.cargo/config.toml`, `build.rs`,
  `Cargo.lock`, `Cargo.toml` and every file under `src`) has SHA-256
  `9ca40625e92c118e05614909b33e8b8b1e2f7b4ab08571913331e5fd110c0044`. It
  still matches the tree. The two added inputs are
  `binding/module_namespaces.rs` and `binding/environments.rs`.

Green runs on the final bytes (the `src` snapshot `.cc/temp/v4b4/post-src`,
taken after them and before the red run, is identical to the final `src`):
- format: `vrun-9fabacc8`, later `vrun-1a3017d4`;
- lint (the hash-iteration guard): `vrun-d5ff0f4d`, later `vrun-d8536c49`;
- every `tests/value_flow_*.rs` root except `value_flow_cli.rs`, 36 files:
  `vrun-842e24f1`;
- `value_flow_cli.rs`: `vrun-d036ef9a`;
- `src/lib.rs` unit tests, the scaling shapes included: `vrun-ddd1cf42`;
- `cli_registry.rs`: `vrun-772edc1d`;
- harness, two files: `vrun-06e36240`.

Red run: the 23 new or changed cases of
`tests/value_flow_located_deferrals.rs` fail on the pre-change source
(`vrun-3e2d845f`).

Comparison: `comparison-run5.txt` (3 tests pass), raw records
`differential-1794574405152.jsonl` (3,144 pairs, SHA-256
`53402f3e4786bcacc6854532d11335fdfe20dee4d38e588294b2fdfc6c316fb0`), and `classification-5.txt`.
