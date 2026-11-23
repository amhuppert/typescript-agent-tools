# Value flow V4d: modules, namespaces, enums and JSON (2026-11-15)

[V4d](flow-plan.md#v4d-modules-namespaces-enums-and-json) moves rows 11, 25
and 40 of [the uncertainty design](value-flow-uncertainty-design.md)
(section 5) and the namespace and enum rows of [Part V](flow-design.md) from
their interim deferrals to their rows. Rejection of an `import()` waits for
V4f, and `for … of` over a JSON value keeps row 8's interim deferral until
V4e. The work is uncommitted. Review rounds one to ten found five,
five, three, three, three, four, three, three, three and two blocking
problems, fixed in code rounds two to eleven
([Review rounds](#review-rounds)); round four came with owner ruling 1,
which made the binder the one owner of what a value name denotes and
asked for a generated matrix ([Generated matrix](#generated-matrix)).
Owner ruling 2 (from code round six on) keeps the upstream inventory, the
sweep-program comparison and the corpus diagnostic at their last results,
code round five's final bytes, and repeats the rest once per candidate
([Receipts](#receipts)).

## What moved

| File | Change |
| --- | --- |
| `binding/module_namespaces.rs`, `link.rs`, `json.rs` | `ExportTarget::Json { file, value }`: an export naming a JSON module's value, or one of its properties' values, names its file and the value, whose holding object and key `JsonFacts::property_key` gives; `exports_name` is gone |
| `binding/reference_modules.rs` | `dynamic_import_file`: the file a literal `import()`'s request resolves to |
| `binding/link.rs`, `resolution.rs`, `collect.rs` | `Resolution::Field(FieldTarget { owner, name, flags })`: a member of one enum, or a property among a class's exports, which is no reference target; it travels through every alias, import and export, and the index reports it as before (`ENUM_MEMBER`, `"property"`). `target_flags` with `probe_entry` port `getSymbol`'s rule that an alias counts only if its target's flags (`getSymbolFlags`) have a requested meaning, for every target kind: a field's own flags, a property for a JSON value or library member, all flags for an unresolved target. `Resolver::export_container` ports `GetReferencedExportContainer`: a name found among a namespace declaration's exports is read from the namespace's object unless it is this scope's `ExportValue` local of a function, class, enum or namespace; a lexical enum member is read from its enum's. Each lexical reference records it (`ref_containers`) |
| `binding/link.rs`, `retained.rs`, `mod.rs` | `ValueDenotation::{Field { owner, name, qualified }, Alias { file, span, name }, Json { file, value }, Undecided}`, one per lexical reference that reads no declaration's binding and per alias declaration's name (`Linker::value_denotations`, `Linker::denotation`), read through `Bindings::value_denotation`. Code round six: `ExportLookup::via` (the alias an export table's entry, `export *` route or `export =` value went through), each lexical reference's selected alias (`ref_aliases`), and `Linker::value_alias`, which follows imports, export specifiers and re-exports to the first `import x = A.b`, `export default A.b` or `export = A.b` alias: a read through it reads that alias's variable, or its namespace field when a namespace exports it (`alias_denotation`), never the chain's final target. `qualified` marks a field the emit writes as `N.x` |
| `binding/module_namespaces.rs` (code round six) | `ExportTarget::Denoted(ValueDenotation)` replaces `ExportTarget::Json`: a namespace's export takes the same denotation as a reference to it, so `ns.x` of an `export import x = E.A` reads that alias |
| `src/ast.rs` | `external_module`, the port of `isAnExternalModuleIndicatorNode`: an `import =` with an `export` modifier is a module indicator, as any exported statement is |
| `semantic/source/constants.rs`, `evaluation/constants.rs` | `ConstantExpression::syntactically_string` and `numeric_unary`, the one owner of `evaluator.go`'s `IsSyntacticallyString` and unary rules, which the checker's evaluator now asks; `Source::syntactic_constant` (number, string or undecided, entities unresolved) for value flow |
| `value_flow/graph.rs` | `Allocation::Json` (`json_module`) and `Allocation::Enum`; `Resolve::Import`; `module_namespaces` (lookup only); `resolution_slots` (each `async_result`'s slot, replacing the solver's function map); a JSON value's possible keys are any string |
| `value_flow/facts.rs` | literal `import()` as an `async_result` with a `Resolve::Import` site; `json_module` per JSON file and its imports (`json_import`); enum and namespace declarations as `DeclaredObject`s finished into one object per binding (`finish_declarations`), members and exports as stores and loads on the declaration's container, reverse mappings decided once the file is walked (`reverse_mappings`); a JSON property, imported by name or re-exported, as an ordinary property read of the value (`json_read`, `json_export`); every runtime name read through `name_value!`, which asks only the binder (`ValueDenotation`): a field load of the owner's binding under the field's exact name (`Name::Fixed`), a JSON read (`json_value_read`), a located deferral for `Undecided`, else the bindings or an external read; an exported `import x = A.b` stores the emit's `A.b` (`entity_value!`) into its namespace field; `json_terminus`. The enclosing-enum walk, the `import =` alias filter, the import table and `json_import` are gone. Code round six: `alias_slot`, one variable per `import x = A.b` (and qualified `export default A.b`, `export = A.b`), defined by the emit's read of `A.b` and read by every `ValueDenotation::Alias`, which an exported alias's namespace field stores; `read_denoted`, `owner_object` and `field_load`, the one way a denotation is read, by names and by module namespaces; a call of a name the emit qualifies passes its owner's object as the receiver; the qualified `export default A.b` deferral is gone |
| `semantic/value_flow.rs` (code round six) | a selected alias's name with no binding roots at what its denotation names: the alias's variable or the JSON module's value (it gave an empty `complete` answer, also on the baseline) |
| `value_flow/solve.rs` | `json_access`, watched, with the ordinary prototype rows (a `__proto__` store's setter and the getter on the actual receiver, the linked prototypes' lookup); enum numeric and dynamic reads add the reverse mapping (`computed`); a module namespace's resolution lookup reads only its export; a JSON value is never a `then` or iterator candidate; iteration of a JSON value yields it and its unknown-key field |
| `tools/value-flow-oracle.mjs` | a fixture's `data` (JSON modules copied beside the sources of both copies), JSON specifiers kept by the entry's resolve hook, JSON files in the universe count |

**The rows.**
- **Row 11.** A literal `import()` of a module in the universe is one
  `async_result` at the call, its value wherever it goes. Its resolution is
  thenable resolution of the module's namespace, a JSON module's value, or
  for an `export =` module its namespace (whose `default` is the value) and
  the value itself, as the binder types the import with its synthetic
  default. A namespace exporting `then` is a deferral at the call (P20).
  Module namespace objects reject writes (ECMA-262 module namespace exotic
  objects), so the `then` lookup reads only a `then` export, even of an
  escaped namespace. Outside the universe, or a specifier with no program
  file (an ambient `declare module`), the call is `external_code`; a literal
  specifier that resolves to nothing fails the load, as before.
- **Row 25.** One `json_module` origin per JSON file, at its value. Default
  and namespace imports, `import = require`, re-exports and an `import()`'s
  resolution are that value, and a re-exported property is a read of it.
  Its prototype follows the ordinary rows: a `__proto__` store (or a
  dynamic one that may be) runs the standard setter as well as reaching the
  unknown-key field, the lookup visits the linked prototypes, and a
  resolution's `then` lookup finds theirs. Every read, under any key, yields the value,
  its field under an exact key and its unknown-key field; a key of
  `Array.prototype`, the wrapper prototypes or `Object.prototype` (or any
  dynamic key) also reaches the built-in. Every store reaches the
  unknown-key field, so escaped JSON yields each escape site's unknown,
  also through a spread argument (P39). A JSON value is never callable, so
  it runs no code as a `then` or an iterator.
- **Enums and namespaces** (`runtimesyntax.go`). Each runtime declaration
  runs on `N || (N = {})`: the binding's value, which is one object at the
  first declaration (`namespace`, `Allocation::Enum` if any declaration is
  an enum) unless a function or class declaration initializes the binding.
  Every export's binding is stored into its field on the container and
  loaded back from it. The emit rewrites an exported variable, a nested
  namespace or enum and an exported `import =` alias to `N.x`, and
  `import a = N.f` reads `N.f` (`var a = N.f`), so both see a store from
  outside. A function's or class's own references stay its local binding in
  the emit, so for them the read-back is a superset. An enum member stores its value (an auto value is
  `computed`). What a name denotes is the binder's answer
  (`ValueDenotation`): an enum member inside its enum or a nested one, an
  exported variable or alias inside any declaration of its namespace, and
  any alias, import or export of an enum member or class static read the
  owner's field; a JSON value reads the value. Numeric keys of an enum object read the reverse mapping,
  `computed`. A const enum is its object, whose reads give the inlined
  values. A private member name (row 31) is a deferral at the name.
- **Row 40.** Answers are those of the binder's resolution, so the three
  formats give the same answers; interop helpers and the CommonJS form of
  `import()` are not modeled.

**Choices and limits.**
- `reverse_mappings` decides only how to store the reverse mapping, not
  what TypeScript emits. The checker's `GetEnumMemberValue`
  (`evaluation/enums.rs`) owns that decision, and value flow does not run
  the checker. It asks `Source::syntactic_constant`, which classifies by the
  evaluator's own rules (`ConstantExpression::syntactically_string`,
  `numeric_unary`) without resolving entities. A numeric literal, a unary
  `+`, `-` or `~` of one, and an auto value after a number (or first) are
  certainly numbers, and their reverse mappings are the enum's numeric
  keys. A syntactic string has none. Every other member keeps the emit's store under its value as a
  runtime key. A constant TypeScript folds (`A = 1 << 2`) therefore becomes
  a runtime store, which is wider but sound, and so does `B = A` of a string
  member (a spurious field, sound).
- A declaration merged into a namespace from an ambient declaration
  (`declare namespace H { let hook: unknown; }` beside `namespace H`)
  answers, when its own name is selected, as its unexamined binding:
  `partial`, with an external unknown at the name. Reads of `hook` give
  `H`'s field, which stores into `H.hook` fill. Sound; listed under ruling
  3 point 5; V5's selection rows remove it.
- Selection follows the root table (owner ruling 5, code round ten). A
  member declaration's name (an enum member under an identifier, string
  or numeric name, `--name E.A` or `--at` the name; a namespace's exported
  declaration or exported `import =` alias) selects that key's field on
  its enum or namespace object (`Facts::declared_members`, through
  `property_root`), as an object-literal member's does. A binding's name
  (an import, an `import =` alias no namespace exports, a named JSON
  import, a namespace's own name) answers as a read of it
  (`Facts::read_denoted`), with a deferral it draws in both directions. A
  property-access name, an element access's `]` and a call's `)` answer
  their expression, as `Source::select`'s row decides before any
  denotation is read. A selected name with nothing to read is refused
  (`UnsupportedTarget`), never answered `complete` with nothing.
- An `export =` module's dynamic import reports two origins (the namespace
  and the value). Interop's fresh wrapper is outside `source_semantics`
  (P46).
- Where the binder cannot identify an import's value with no `import =`
  alias on its chain (`ValueDenotation::Undecided`: a library interface's
  member, such as `import { length } from "./s.json"` of a string; a
  property of another value; a member an `export =` enum or namespace
  lacks), and for a value nested more than one key deep in a JSON module's
  value (`json_value_read`, which no program here reaches), the read is an
  `unsupported_semantic_form` deferral at the name (owner ruling 1, point
  3). TypeScript rejects every program that reaches one (TS2339, TS2614),
  so no Phase V increment removes them. An `import x = A.b` alias reads its
  emitted `A.b` instead, so `import x = E.B` of a missing member holds
  nothing, as Node's `undefined` does.
- An export's read-back makes an exported import alias's target binding
  (`Src.fixed` of `export import a = Src.fixed`) receive stores into the
  alias's field, a sound superset.
- A read on an escaped JSON value may read an external value (the
  `.map` of `data.items.map(cb)`), which is an escape site of its own; the
  P39 test lists all three sites.

## Tests

`tests/value_flow_async_modules.rs` gained 14 cases (34 in all). Each module
case runs under `module: esnext`, `commonjs`, and `commonjs` with
`esModuleInterop`, asserts equal answers and `source_semantics`, and keeps a
`complete` unrelated read. The cases: namespace imports, `export * as` and
`import = require`; `export default` expressions and functions; a held
literal `import()` (both directions); P20 with a `complete` literal import
beside it; an outside specifier and an ambient one; JSON default,
namespace, named, `require`, dynamic and re-exported (value and property)
imports with a store; P39 with `data.items.map(cb)`, a spread argument and
a re-exported property; a JSON value's `__proto__` store, its prototype's
field and its `then` under `import()`, the inherited setter on an object
whose prototype is a JSON value, and named and re-exported property reads
through a replaced prototype; exported `import =` aliases of an enum
member, a JSON value and an external package's functions, and same-named
aliases in two namespaces; aliases read inside another enum's
initializer (a literal and an object member, and an imported alias, which
stays external), and a merged namespace declaration that does not see
another's exported alias of an enum member; `export =` under every import
form; enums (auto, literal, string, runtime, merged, `const`, reverse
mappings, `import x = E.B`); namespaces (exports, a store from outside read
inside, merges with namespaces, a function, a class, dotted and nested
namespaces, `import x = N.y`, an alias of a namespace function a store
replaced, an exported `import =` alias read inside its namespace). Eight cases failed on the pre-change code,
each for its own interim deferral (`vrun-a05bd979`,
`.cc/temp/v4d/red-async.txt`); the namespace-import and `export default`
cases are V4b-4's rows and hold on the baseline.

Changed expectations, each from an interim deferral of these families to
its row:
- `tests/value_flow_located_deferrals.rs`: the interim literal-import and
  JSON cases the plan named (`a_literal_import_of_a_project_module_is_its_namespace`,
  `a_literal_import_outside_the_universe_is_an_external_call`,
  `an_import_of_a_json_module_binds_a_deferral_at_the_import`, now
  `…_reads_its_json_module_value`) and the `export =` import
  (`a_dynamic_import_of_an_export_equals_module_is_a_deferral`, now
  `…_resolves_to_its_namespace_and_value`); and five enum and namespace
  cases the plan missed (owner answer `283b7741`'s deferral):
  `an_enum_or_namespace_declaration_is_a_deferral_its_binding_holds`,
  `a_merged_or_nested_namespace_is_a_deferral_at_each_declaration`,
  `merged_namespace_declarations_in_several_scripts_…`,
  `an_enum_member_with_a_computed_name_belongs_to_its_enums_deferral` and
  `a_private_enum_member_name_belongs_to_its_enums_deferral`, renamed to
  their rows. The script case keeps the script-global unknown (R4);
- `tests/value_flow_basics.rs::a_json_module_in_the_universe_is_explicit_deferred_uncertainty`,
  now `…_is_its_json_module_value`, as listed;
- the plan missed the L1 shape in `solve.rs`
  (`every_deferred_family_beside_unrelated_reads_…`): `jr0` is now the
  `json_module` value, `complete`.

**Shapes** (`solve.rs`): `literal_imports_of_distinct_modules_are_linear_work`
(L9 with literal imports) and `a_chain_of_re_exporting_modules_is_linear_work`
(*M* modules each `export *` of the next). Each asserts linear counted work
at 64, 128 and 256, and its answer at 64 (the module's export, and the
leaf, `complete`). Both also hold on the pre-change code
(`.cc/temp/v4d/red-shapes.txt`): the awaited literal import and namespace
re-exports were already V4b-4's.

Code round ten (review round nine, owner ruling 5) replaces code round
nine's `a_selected_name_answers_every_value_its_reads_yield_and_every_unknown`
with `each_selection_row_roots_where_the_design_table_says` (45 test functions in
all): one program, fifteen selections, one per row of the root table, each
checked for its root kind (`field`, `variable` or `expression`), a
`complete` origin and a destination it reaches, at three formats: an enum
member by `--at` and by `--name`, a quoted enum member, a namespace's
exported variable and exported `import =` alias (`field`); an identifier
in an expression (`variable`); property-access names through an alias,
of a class static and of a nested enum, the `]` of `En["b-c"]` and of
`X["A"]`, the `)` of `KA.m()` and of `table.run()`, `new KA()` at its `)`
and at `new` (`expression`). It also checks the `)` of
`data.name.toUpperCase()` (partial with the external call, reaching
`up`) and `length` of a JSON string (the listed deferral both ways).
Round nine's prototype case is gone: ruling 5 withdrew that finding.

Code round eight (review round seven, owner ruling 3) adds
`a_selected_declaration_name_answers_as_a_read_of_it` (44 cases): a named
JSON import with no store, by its import name and through a re-export,
reaching `viaHolder` and `viaRenamed`; a quoted enum member (`"A" = 1`) in
both directions; a namespace's own name in both directions. Round seven's
final binary answers each `complete` with nothing
(`red-review-round7.txt`). `tests/value_flow_delete.rs` now asserts that
selecting a deleted access's name (no GetValue, nothing connects it) is
refused (`UnsupportedTarget`) instead of answered `complete` with nothing,
as ruling 3 requires. `modules` dumps each program it builds under
`V4D_DUMP_PROGRAMS` for the sweep.

Code round seven (review round six) adds, 43 cases in all:
`selecting_an_alias_or_enum_member_by_its_own_name_reads_its_denotation`
(`--name N.a`, `--name E.A`, `--name E.Num`, `--at` the alias `x` of
`export import x = E.Num` and a named JSON import's `item` after a store
into it, both directions),
`routes_to_one_snapshot_alias_through_two_star_exports_are_one_binding`
(a JSON value and an enum member, each after a store, both directions)
and `a_tag_the_emit_qualifies_passes_its_namespace_as_the_receiver`. Round
six's final binary answers every one of these programs `complete` without
the observed origin, or as a free-call deferral for the tag
(`red-review-round6.txt`, programs in `round7-programs/`).

Code round six (review round five) adds, 40 cases in all:
`an_import_x_alias_reads_its_emitted_variable_not_its_final_target`
(`import b = N.a` and `import m = N.n` after stores into `N.a`, `N.n`,
the JSON `import c = N.cfg` after a store into `N.cfg`, `import inner =
N.a` in another namespace, and a namespace import and an awaited literal
`import()` of a module's `export import x = E.A`, `complete` with what
Node observes, both directions);
`an_exported_qualified_name_is_the_emitted_read_its_importers_see`
(`export default N.a` and `export = N.a` after a store, through a default
import and `import = require`, both directions); and
`a_call_of_a_name_the_emit_qualifies_passes_its_namespace_as_the_receiver`
(the review's optional case: `handler()` inside `H` returns `H`'s object).
The round-five deferral case becomes
`an_import_of_a_value_the_binder_cannot_identify_is_a_located_deferral`:
`import { length } from "./s.json"` of a string is the deferral, and
`import missing = E.B` reads the emit's `E.B`, nothing. On round five's
final release binary (`round5/release-tsparse`) the same programs give
`viaChain`, `viaChainNum`, `viaDefault` and `viaRequire` `complete`
without the stored object, `replacement`'s sinks without `viaChain`,
`ns.x` and the dynamic import's `x` external, `got` a free-call deferral,
and a JSON import's name an empty `complete` answer
(`.cc/temp/v4d/red-review-round5.txt`, programs in `round6-programs/`).

Code round five (review round four, owner ruling 1) adds
`a_name_reads_what_the_binder_says_it_denotes_at_every_reference_site`
a member of an enclosing enum read from a nested enum
(an object and a constant), an `export import cfg = barrel.cfg` of a JSON
value read in the same and in another declaration of `N` (the outer
`cfg`), ES imports of exported enum-member aliases inside an enum
initializer, an import from a module whose only indicator is `export
import`, a namespace export variable and function read in another
declaration, a namespace merged with an enum (the outer `y`) and a local
alias of a JSON value, each `complete` with the value Node observes under
all three formats, and both directions for the outer `cfg` and the outer
enum's member; and
`an_exported_alias_of_a_value_the_binder_cannot_identify_is_a_located_deferral`;
and, after the corpus diagnostic found an `Internal` failure on the first
build, `a_member_of_an_unexamined_declarations_object_is_an_external_read_at_the_name`
(37 cases in all), which failed with that `Internal` (`vrun-43dc690c`).
Round three's `viaImported` now expects `Source.M`'s 7, since `e.ts` is a
module. `tests/parser_regressions.rs` adds `export import x = N.y` and
`export import x = require(…)` to the module indicators; the first failed
before the fix (`vrun-b7cc4173`). On the round-four binary
(`round4/tsparse`), the new case's programs give `nestedObj`, `sameDecl`,
`nestedNum`, `secondDecl`, `viaImported` and `viaImportedObj` `complete`
without the observed origin and `viaHidden` an external read, and the
review's three programs reproduce (`.cc/temp/v4d/red-review-round4.txt`;
programs in `.cc/temp/v4d/round5-programs/`, with the Node runs of the
first under all three formats).

Review round three's cases (code round four) reproduce on the round-three
binary (`round3/changed-tsparse`, `.cc/temp/v4d/red-review-round3.txt`):
`F.B`, `G.C`, `G.D` and `H.B` are `complete` with their own enum's computed
names only.

Review round two's cases (code round three) reproduce on the round-two
binary (`round2/changed-tsparse`, `.cc/temp/v4d/red-review-round2.txt`):
`N.a` and `N.cfg` are `complete` with nothing, `Right.value` follows
`E.A`, the chained and inherited JSON reads lack the payload, and the
external alias's call and result are `complete` with nothing.

Review round one's cases (code round two): the JSON prototype case is
new, and the namespace, JSON and P39 cases gained the reviewer's programs.
On the round-one binary (`round1/changed-tsparse`) the four unsound
answers reproduce: `out` (a re-exported property) lacks the stored object,
`outProto` the prototype's field, `outFn` and `ra` the replacements, each
`complete` (`.cc/temp/v4d/red-review-round1.txt`). The pre-change code
fails these cases with its interim deferrals.

## Oracle

Three fixtures, run by
`modules, JSON modules, enums and namespaces reach what execution observes`
in `tools/value-flow-oracle.test.mjs`:
- `modules-import`: a namespace import, a re-exported namespace and a held
  `import()` reach `f`; P20 is observed through the thenable's
  `resolve`;
- `json-modules`: stores into `d.json` come back through a default import,
  a namespace import's `default` and an `import()`'s `default`; P39 has
  `outside.js` push into the escaped `e.json`;
- `enums-namespaces`: namespace fields, the rewritten variable, merges, a
  dotted namespace, `import x = N.y` and a reverse mapping.

Code round two adds review round one's runtime cases: `outMade` (`import
makeAlias = R.make` after a store replaced `R.make`), `ra` (an exported
`import =` alias read inside its namespace after a store from outside) and
`outProto` (a `__proto__` store on `f.json`'s value, then a read of the
prototype's field). A property re-export of a JSON module does not run in
Node, whose JSON modules export only `default`, so the Rust tests cover it.

Code round three adds `outChain` (the inherited `__proto__` setter on an
object whose prototype is `g.json`'s value), `viaEnumAlias` (an exported
alias of an enum member read as its namespace field) and `right` (two
same-named aliases in two namespaces); the last two are numbers, which
only the static rows check.

Code round four adds `viaEnumObject` (an alias read inside another enum's
initializer, holding a tagged object) and `viaMergedAlias` (a merged
namespace declaration reading the source file's alias, a number).

Code round five adds `nestedOuter` (an outer enum's member read from a
nested enum), `viaImportedMember` (an enum-member alias imported from
`members.ts`, whose only module indicator is `export import`),
`viaMergedEnum` (a namespace merged with an enum reads the outer `y`) and
`viaOtherDecl` (an export read in another declaration) to
`enums-namespaces`, and `viaShadow` (an `export import shadow =
barrel.cfg` of a JSON value, read in another declaration as the outer
`shadow`) to `json-modules`.

Code round six adds `viaChain` (`import chainB = CN.a` after a store into
`CN.a`, an exported alias of an enum member) and `viaNamespaceImport`
(`mem.importedObj` of `members.ts`'s `export import`) to
`enums-namespaces`, and `viaJsonChain` (`import jc = JC.cfg` after a store
into `JC.cfg`, an exported alias of a JSON value) to `json-modules`.

Code round seven adds `viaRoutes` (an enum-member `export import`
re-exported by `routes-left.ts` and `routes-right.ts`, joined by
`routes-joined.ts`'s two `export *`, read after a store) to
`enums-namespaces`. All 33 observed tags are credited, 31 by origin and 2
by the declared deferral, and the 34 static rows hold; round six's final
binary fails `viaRoutes` and round five's the round-six slots
(`oracle-r7-red-round6.json`). In code round six: 32 tags, 30 by origin,
33 static rows. Round five's final binary fails
the three new slots at run time and in their static rows
(`oracle-r6-red-round5.json`). Before code round six: 29 tags, 27 by
origin, 30 static rows. The round-four binary fails
`nestedOuter`, `viaImportedMember` and `viaShadow`, at run time and in
their static rows (`oracle-r5-red-round4.json`). The round-three binary fails
`viaEnumObject` (`oracle-r4-round3.json`). The round-two binary fails
`outChain` and the static rows of `viaEnumAlias` and `right`
(`oracle-r3-round2.json`); the round-one binary missed `outMade`, `ra` and
`outProto` (`oracle-r2-changed-tsparse.json`); the baseline credits 4 of 22
(`oracle-r2-baseline-tsparse.json`).

## Generated matrix

Owner ruling 1, point 4. `.cc/scripts-v4d/matrix.mjs` generates one
program per combination of the variants the two TypeScript rules
distinguish (`getSymbol`'s alias selection by its target's flags, and the
emit's `GetReferencedExportContainer` qualification), executes the pinned
compiler's emit under Node, and asks the tool about each program's probe
in both directions:
- **What the name denotes** (10): an enum member that is a constant, a
  computed value or an object; a namespace's exported variable, function,
  class, enum or nested namespace; a JSON module's value (`barrel.cfg`)
  or property (`barrel.a`).
- **How the name reaches it** (6): directly (an enum member inside its
  enum, in a nested function or enum there, or in a namespace merged with
  the enum; a namespace export in any declaration, in a function inside,
  or in an enum inside the namespace); `import x = S.y` at the top level;
  `import x = S.y` in a namespace; `export import x = S.y` in a
  namespace; an ES import of a module-level `export import x = S.y`; an ES
  import of `import x = S.y; export { x }`.
- **Reference site** (7): an enum initializer; a function nested in one;
  an enum nested in one; a namespace body; the second declaration of a
  merged namespace; a function inside a namespace; the module's top level.
- **Outer binding** of the same spelling, or none; **the aliased enum or
  namespace** exported or not.

Invalid combinations are left out (a direct name of a JSON value, an
exported barrel, and an outer binding beside an ES import or a top-level
alias, which conflict, TS2440). That leaves 1,106 programs, each run at
ES-module, CommonJS and CommonJS with `esModuleInterop` output: 3,318
records. Every observed value maps to the marked origin that produced it
(a tagged object, a unique number, a declaration). The sources answer
must hold every observed origin unless it is partial; the probe must be
a sink of every observed origin that has a selectable binding (enum
member literals and the JSON module have none: 444 and 155 asks skipped)
unless that answer is partial.

| Binary | `complete`, sound | partial, sound | `complete` missing an observed origin | partial missing one | sinks without the probe |
| --- | --- | --- | --- | --- | --- |
| Round four (`697f4d6a…`) | 2,406 | 489 | 135 | 288 | — |
| Code round five, final (`42fdfdea…`; the same records on `1e4e2051…`) | 2,817 | 501 | 0 | 0 | 0 |

The round-four failures are exactly review round four's families: 36 an
outer enum's member read from a nested enum, 81 ES-imported enum-member
aliases in enum initializers, 18 a JSON-value `export import` shadowing
an outer binding. Its 288 partial misses are ES imports of aliases whose
file was a script to the binder (its only indicator `export import`) or
whose alias was another file's (read as external). The final binary's 501
partial answers:
- 408 read a name TypeScript cannot resolve (TS2304, TS2552), whose
  execution throws a `ReferenceError`: row 5's external read at the name,
  on the probe's line (360) or inside the enum initializer whose member
  the probe reads (48);
- 93 read a JSON property or value that escapes in another program of
  the same generated project, which shares `d.json`: an object enum
  member's reverse mapping uses it as a key, whose conversion may run
  external code. In 31 of them Node's JSON module had no named export, so
  execution threw.

No answer is a point-3 deferral: the matrix's aliases all name values the
binder identifies. 38 answers report an origin execution did not observe,
each where execution threw. Of the 558 records that changed from round
four, 135 went from a `complete` answer missing an origin to the right
one, 288 from a partial miss to `complete`, 6 from partial to `complete`,
111 kept a sound partial answer with other unknowns from the shared
`d.json`, and 18 went from a `complete` JSON value to row 5's external
read, where TypeScript reports TS2552 and execution throws
(`.cc/temp/v4d/matrix-classification.txt`, by
`.cc/scripts-v4d/matrix-classify.mjs`). The matrix first ran on a build
before `cargo fmt` and the `owner_binding` fix (`1e4e2051…`,
`matrix-round5/`); on the final debug binary (`matrix-final/`) its
records are byte-identical (`c71910f4…`), as no program imports from a
declaration file. The distinguishing cases are in the Rust tests and the
oracle fixtures above.

**Code round six** (review round five). The generator now:
- asks the reverse direction of every observed origin: a number literal
  is its own root, and a JSON value is asked from the barrel's name for it
  (its import or re-export), which selection now answers; an origin with
  no root is a failure, so no record can pass without its reverse asks;
- adds three reference forms: `alias-chain` (`import x = C.x0` of a
  namespace's `export import x0 = S.y`), `es-namespace-import` (`ns.x` of
  a module's `export import x = S.y`) and `es-default` (a default import of
  `export default S.y`);
- adds a store before the alias evaluates the field it reads (`S.y`, or
  `C.x0` for a chain), for every form with a module-level or chained
  alias, JSON barrels excepted (a module namespace rejects writes).

That makes 2,170 programs and 6,510 records. On the final debug binary
(`ffe79f3d…`, `matrix-round6/`, `matrix.jsonl` SHA-256 `33c4e620…`,
generator `ce4b0237…`):

| Binary | `complete`, sound | partial, sound | `complete` missing an observed origin | partial missing one | reverse asks: made, skipped, failed |
| --- | --- | --- | --- | --- | --- |
| Code round six, final | 5,925 | 585 | 0 | 0 | 6,036, 0, 0 |

The 585 partial answers are the same kinds as before: 408 names
TypeScript cannot resolve (TS2304, TS2552), whose execution throws, and
177 JSON values that escape through another program sharing `d.json`. The
records with a store hold the stored object and, flow-insensitively, the
field's earlier value too, which execution of the snapshot does not
observe (the 2,117 answers with an unobserved origin are these and the
earlier ones). The 3,318 records both runs share have the same verdicts
and the same observed-origin results (`matrix-round6-vs-round5.txt`; case
numbers differ). Round five's binary fails the new forms' stores (red
evidence above).

**Code round seven** (review round six). The generator also asks, for
each program, the alias's own name and, for an enum-member denotation,
the member's own name. The execution copy records what the emit's
snapshot holds right after the alias (its `A.b`) and the member right
after its enum (`S.y`). The name's sources must hold those origins unless
partial, and each such origin's sinks must reach the alias's variable or
field, or the member's field. A new form, `es-star-routes`, reads an
`export import x = S.y` through two re-exports joined by two `export *`,
with and without a store. Results: below (`matrix-round7/`). On round
five's final binary a sample of 156 records of the old forms fails 126 by
the name checks (`matrix-sample-round5/`), and round six's final binary
(`ffe79f3d…`) fails 252 of the 714 `es-star-routes` records (210 by
sinks, 42 by the name checks; `matrix-sample-round6/`).

That makes 2,408 programs and 7,224 records, 1,946 programs with an
alias name and 840 with an enum member name to ask. On the final debug
binary (`5d2076fb…`):

| Binary | `complete`, sound | partial, sound | missing an observed origin (any outcome) | name checks failed | reverse asks: made, skipped |
| --- | --- | --- | --- | --- | --- |
| Code round seven, final | 6,618 | 606 | 0 | 0 | 6,741, 0 |

The first full run (`matrix-round7/`) reported 108 name-check failures,
all `alias-ns` programs read at the top level: their namespace holds only
a non-exported `import x = S.y`, which TypeScript does not instantiate, so
the pinned emit erases the namespace and the alias, and the tool refuses
the alias's selection as a name with no runtime value. Only the execution
copy's recording line instantiated it. The generator now expects that
refusal there, and those 108 records were re-run (`matrix-round7-erased/`,
all passing; merged records `matrix-round7-merged.jsonl`, SHA-256
`27282da6…`; generator `c9618d2a…`). The 606 partial answers are the
earlier kinds: 408 names TypeScript cannot resolve, whose execution
throws, and 198 JSON values escaping through another program sharing
`d.json`.

**Code round eight** (owner ruling 3): each JSON case reads its own
`d{k}.json`, so one program's escape no longer makes the others partial;
the remaining JSON partial answers are each program's own escape (a JSON
object used as an enum member's value is its reverse mapping's key).
On the final debug binary (`286ca6cf…`, `matrix-round8/`, `matrix.jsonl`
`1510dfed…`, generator `c033924a…`): 2,408 programs, 7,224 records, 6,756
`complete` and 468 partial, none missing an observed origin, no name-check
failure, 6,741 reverse asks with none skipped. The partial answers are
the 408 names TypeScript cannot resolve, whose execution throws, and 60
JSON programs whose own JSON object becomes an enum's reverse-mapping key.

## Consistency sweep

Owner ruling 3, point 4. `.cc/scripts-v4d/sweep.mjs` needs no expected
values: for every declaration name (`--outline`) that the binder links to
at least one read (`--references`; for a name the references refuse, the
reads `Q.name` of its member selector, or its bare identifier where only
one declaration in the program spells it), it asks `--sources` and
`--sinks` at the declaration name, by `--at` and by its `--name` selector,
and at the first read in a value position, and requires:
- equal sources (outcome, results, unknowns; an unknown located at an
  occurrence of the name counts as the same one wherever the name is);
- declaration sinks that include every destination the read's sinks
  report;
- no `complete` answer with nothing where the read has results.

A `--name` several declarations share is ambiguous and not compared.

Code round ten (owner ruling 5, point 5, and review round nine's advice):
a member declaration (an enum member; a namespace child whose line spells
`export`) is compared with a direct read `Owner.member` where one exists,
and is skipped in a program that deletes a property or rewrites a
prototype (`delete`, `__proto__`, `setPrototypeOf`); a shorthand property
and a numeric key are no reads. Every `)` and `]` whose bracket follows a
name, `)`, `]` or `>` is also selected with `--at`, and the root must not
be a `variable` or `field` (it may be the expression, an `async_result`,
or nothing the selector selects). On the final binary (`81765e5b…`,
`sweep.mjs` `9ca99ca3…`):

| Programs | Declarations with a read | by `--name` | Members skipped | Closing tokens (roots) | Failing |
| --- | --- | --- | --- | --- | --- |
| The 26 dumped test programs (`sweep-tests-round10.json`, 5.5 min) | 272 | 228 (26 ambiguous) | 4 | 90 (44 expression, 9 `async_result`, 37 not selected) | 0 |
| The three V4d oracle fixtures and the review programs of rounds seven to nine (`round7-programs/` to `round10-programs/`; `sweep-fixtures-round10.json`, 3.6 min) | 182 | 159 (10 ambiguous) | 5 | 67 (39 expression, 3 `async_result`, 25 not selected) | 1, the listed ambient member `H.hook` |

On round nine's binary (`round9-tsparse`, `5dce88bd…`) the second run
fails 13 closing tokens that root at a `variable` (the fixture's
`makeAlias()`, and every `]` and `)` of the review programs) and four
member declarations besides `H.hook` (`sweep-red-round9.json`).

| Programs | Declarations with a read | of them by `--name` | Failing |
| --- | --- | --- | --- |
| The 24 programs `tests/value_flow_async_modules.rs` builds (dumped by `V4D_DUMP_PROGRAMS`, `.cc/temp/v4d/sweep-test-programs/`), the three V4d oracle fixtures and review round seven's three programs | 355 | 293 | 0 |
| The matrix's chunk projects at ES-module output, 38 of 61 (`matrix-round8/work/esm-*/analysis`, one report each in `sweep-matrix-round8/`, by `.cc/scripts-v4d/sweep-chunks.sh`) | 6,469 | 5,468 (66 ambiguous) | 0 |

Owner ruling 4 (peer message `06364479`) stopped the matrix sweep after
these 38 chunk projects (none deferred; 6,378 reads found by references,
91 by the name's text) and ruled the coverage sufficient: the matrix's
2,408 cases agree at all three module formats, so the remaining 23 ES-module
chunks and the 122 CommonJS chunks were not swept. The test-program and
fixture sweep above ran in full on the final binary. Both ran on the final
debug binary (`286ca6cf…`).

On round seven's final binary the same programs fail 7 (6 namespace
names, a quoted enum member; `sweep-red-round7.json`), and on round six's
38 (`sweep-red-round6-tests.json`). The sweep cannot see an answer the
declaration and its reads get equally wrong: round seven's empty sinks of
a named JSON import were empty at the read too, which the test and the
review's programs show.

## Comparisons

Baseline: V4c's final binaries. Every differing request is classified by
`.cc/scripts-v4d/classify.py`.

| Comparison | Binaries | Requests | Identical | Differing |
| --- | --- | --- | --- | --- |
| V4c's comparator (`.cc/temp/v4d/comparison.test.mjs`, rebound, the three V4d fixtures excluded) | debug | 3,144 | 3,144 | 0 |
| Sweep programs (`.cc/scripts-v4d/family_compare.py`): the 260 with `enum`, `namespace`, `import(` or `.json`, every binding; the rest, `anchor` | release | 19,780 | 19,511 | 225 interim row 11; 44 interim enum |
| Target-member family (`FAMILY_ONLY=1`) | debug | 1,060 | 1,060 | 0 |

The sweep's selection replaces V4c's private-name selection (V4c compared
every binding of those programs, identical); private-name programs are asked
about `anchor` here. Of the 269 differing requests:
- 187 become `complete`;
- 82 stay `partial` with the located unknowns of the constructs that hold
  the import or enum (a spread, a `throw`, a generator) or of a private
  enum member's name.

Under owner ruling 2, code round six re-ran only V4c's strict comparator,
on the final debug binary (`ffe79f3d…`): 3,144 of 3,144 identical,
records byte-identical (`differential-1794879971503.jsonl`, `a163ece4…`).
The sweep and target-member comparisons stand at code round five's final
bytes (release `3ae6aa93…`, debug `42fdfdea…`). Code rounds two to five
give byte-identical records for all three
comparisons (SHA-256 `a163ece4…`, `4fa01428…`, `b0c12a4d…`, the same as
round one's; earlier rounds' in `.cc/temp/v4d/round1-records/` to
`round4-records/`): none of their programs replaces a namespace export
from outside, uses an `import =` alias of an enum member or JSON value,
re-exports a JSON property, stores a JSON value's `__proto__`, reads an
enclosing enum's member from a nested enum or has a file whose only module
indicator is `export import`. Neither the binder's `getSymbol` port nor
the denotation it now records changes a request of them, and the upstream
inventory's counts are unchanged. No request of any comparison fails with
`Internal`.

## Upstream inventory

V4b-5's staged sweep (`.cc/scripts-v4b5/upstream_sweep2.mjs`, summary
`upstream_summary2.py`, records `.cc/temp/v4d/upstream/`) on the final
release binary (code round five, `9a52404e…`, and again on its final
`3ae6aa93…`; each earlier round's in `upstream-r1/` to `upstream-r4/`, the
same counts; under owner ruling 2 not re-run in code round six) covers
the 14,935 units:
- 11,657 load as one file, and all have their facts collected;
- 954 of the 1,616 fixtures with an unresolved sibling load and cover 1,371
  units;
- the load failures are unchanged: 2,270 `UnresolvedImport`, 792
  `Syntax`, 183 `Binding` and 33 `Unsupported`.

No request reaches "has no value-flow row", and none fails with another
`Internal` or crashes.

## Corpus diagnostic

Under owner ruling 2 this diagnostic was not re-run in code round six; its
last run, below, is on code round five's final bytes. The six frozen
C-V0 roots ran one at a time, the baseline and the final
release binary (code round five, `3ae6aa93…`) back to back per root
(`.cc/scripts-v4d/corpus-runs.sh`, `.cc/temp/perf-investigation/profile-run.sh`
at 600,000 ms, 14,000 MiB, sampling 0; log `.cc/temp/v4d/corpus-diagnostic.txt`,
reduced answers in `corpus-answers/`). Another session's server held the
one-minute load average at 3.8 to 7.0 before each run, so walls are about
25 s longer than in earlier rounds on both binaries.

| Root | Wall baseline / changed (s) | Peak baseline / changed (bytes) | Instructions, changed vs baseline | Outcome, results | Unknowns by reason |
| --- | --- | --- | --- | --- | --- |
| observe-target | 102.9 / 103.6 | 8,335,474,688 / 8,334,266,368 | +1.1% | complete, 3 | none |
| gateway-returns | 99.0 / 101.5 | 8,408,256,512 / 8,333,369,344 | +1.1% | complete, 10 | none |
| predicate-mode | 103.9 / 107.1 | 8,328,892,416 / 8,342,413,312 | +0.9% | partial, 0 | external_code 1 |
| factory-deps | 103.2 / 106.3 | 8,442,822,656 / 8,334,921,728 | +0.7% | complete, 7 | none |
| class-returns | 106.8 / 108.2 | 8,333,283,328 / 8,334,954,496 | +0.9% | partial, 34 | external_code 217, unsupported_semantic_form 3 |
| module-const | 110.5 / 115.5 | 8,344,346,624 / 8,338,210,816 | +1.0% | partial, 33 | external_code 217, unsupported_semantic_form 3 |

Code round five's first build failed observe-target with `Internal` ("a
bound lexical symbol has no declaration site", exit 2 after 22.5 s;
`corpus-diagnostic-r5-internal.txt`): `import { once } from "node:events"`
(the review-round-four table's last row). That run was stopped; the fixed
build gave the table above.

By message, both binaries give the same counts:
- predicate-mode has one "call may enter external or deferred runtime
  code";
- class-returns and module-const each have 119 of that message, 76
  "property lookup may reach external code", 22 "property read of an
  external value" and 3 "destructuring is deferred".

Every answer is byte-identical to the baseline's, witness paths included,
and no root fails with `Internal`. No baseline answer reported an interim
row 11, row 25, enum or namespace unknown, so no difference needs a family.
Row 11's precise answer holds for `defaultGitClient`, read through `await
import("@/lib/git/client")`: the namespace's `then` lookup ignores escape,
because a module namespace rejects writes, so the import does not become a
deferral. Instructions are within +0.7% to +1.1% of the baseline on every
root, and peaks within 110 MB.

Code rounds one to four gave the same byte-identical answers
(`corpus-diagnostic-round1.txt`, 73 to 79 s at a load of 2.5 to 3.9,
instructions within ±1.4%; `-round2.txt`, under a load of 3 to 9 from
other sessions, walls of 97 to 175 s on both binaries; `-round3.txt`, 69 to
75 s at a load of 2.4 to 4.0, instructions within ±0.8%; `-round4.txt`, 73
to 92 s at a load of 2.9 to 4.6, instructions within −1.2% to +3.3%). This is a
diagnostic, not a measurement against the 30 s and 2 GiB limits, and it
makes no claim about them.

## Review rounds

Review round one (fixed in code round two):

| Finding | Cause | Fix | Test, oracle |
| --- | --- | --- | --- |
| `import a = N.f` missed a store from outside replacing `N.f` | exported functions and classes were stored into their field, never loaded back, and the alias reads the target's binding | every export's binding is loaded back from its field | `outMade` in the namespace case; oracle `outMade` |
| An exported `import a = Src.fixed` read inside its namespace missed a store into `N.a` | the alias was classed with functions, but the emit rewrites its references to `N.a` | the same read-back | `ra` in the namespace case; oracle `ra` |
| A re-exported JSON property lost the value's stores and escapes | `ExportTarget::Json` named only the file, so the namespace field held only the origin | `ExportTarget::Json { file, property }`; a property is the value and its unknown-key field (`json_export`) | `viaReProperty`, `viaBarrel` in the JSON and P39 cases |
| A JSON value's `__proto__` store set no prototype | `json_access` returned before the prototype rows | the standard setter and getter, a watched lookup of the linked prototypes | `a_json_values_prototype_follows_the_ordinary_proto_rows`; oracle `outProto` |
| `IsSyntacticallyString` had two owners | value flow reimplemented the evaluator's rule | `ConstantExpression::syntactically_string` and `numeric_unary`, asked by the evaluator and by `Source::syntactic_constant` | the enum case (unchanged answers) |

The review's advice is taken: `docs/value-flow.md` states that a literal
specifier resolving to nothing fails the load.

Review round two (fixed in code round three):

| Finding | Cause | Fix | Test, oracle |
| --- | --- | --- | --- |
| `export import a = E.A` left `N.a` empty | the field took its value from the alias's binding, and an enum member has none | an exported alias's field holds the entity's value (`entity_value!`) | `outA` of the alias case; oracle `viaEnumAlias` |
| Same-named enum aliases in two namespaces read one declaration | the import table was keyed by spelling | `alias_of` found the alias in the nearest namespace body or source file (code round four replaced it with the binder's alias, below) | `left`, `right`; oracle `right` |
| A JSON value on a receiver's chain suppressed the inherited `__proto__` setter | `json_access` ran it only on the value itself | the setter and getter run on the actual receiver | `out` of the chain case; oracle `outChain` |
| JSON property re-exports and named imports bypassed prototype lookup | they connected only the value and its unknown-key field | an ordinary property read of the value (`json_read`) | `viaBarrel`, `viaName` |
| An exported alias of an unexamined target, an enum member or a JSON export stored nothing in its field | as the first row | as the first row: the head's read gives an unexamined target's unknown | `outCfg`, `secret`, `back` |

The advice is taken as a listed limit (above): a module-level exported
alias imported by another module reads there as an external value.

Review round three (fixed in code round four):

| Finding | Cause | Fix | Test, oracle |
| --- | --- | --- | --- |
| An alias of an enum member read in another declaration of a merged namespace took the source file's alias (and a syntax-only lookup bypassed `resolveNameHelper`) | `alias_of` walked syntax blocks | the binder names the alias a reference resolved through (`ref_aliases`, `Bindings::reference_alias`) | `out1`; oracle `viaMergedAlias` |
| An alias read in another enum's initializer read that enum's member of its spelling | the enclosing-enum branch ran before alias resolution | the binder's alias comes first; the enclosing enum serves only its own members | `out2`, `c`, `d`, `r`, `viaImported`; oracle `viaEnumObject` |
| The same, with `import Y = Other.Num` and an object member | as above | as above | as above |

The first finding expected `N.value` to be `E.B`'s 2. The pinned compiler
disagrees: `tsc` reports TS2304 for `x` in the second declaration when no
outer `x` exists, and with the outer `import x = E.A` it emits
`N.value = x`, which reads that `var x`, so execution gives 1. TypeScript's
`getSymbol` selects an alias only when its target's flags have the
lookup's meaning, and a namespace's exports are looked up with
`ModuleMember`, which excludes an enum member. The binder now ports that
rule (it had selected the export alias, whose target is no reference
either way, so its own answers did not show it), and `N.value` is 1. In
the program without the outer alias, the reference is now unresolved and
reads as an external value, as the emit's read of an undeclared `x` is.
The same rule applies inside the alias's own declaration: `export import
a = E.A; … const ra = a;` is TS2304, and the emit reads an undeclared `a`,
so round three's `ra` case, which expected the field, now expects the
external read (the review's finding was `N.a` from outside, which holds
the member's value).

Review round four, with owner ruling 1 (fixed in code round five):

| Finding | Cause | Fix | Test, oracle, matrix |
| --- | --- | --- | --- |
| A nested enum read its own `Inner.A` for an outer enum's member `A` | `facts.rs` walked syntax up to the nearest enum, though the binder resolved `Outer.A` | the binder's lexical enum lookup returns `Resolution::Field` with the enum it found the member in, recorded as the reference's denotation (`GetReferencedExportContainer`); the walk is gone | `nestedObj`, `nestedNum`; oracle `nestedOuter`; 36 matrix records |
| `export import cfg = barrel.cfg` (a JSON value) shadowed an outer `cfg`, also in another declaration and for a JSON property | the `getSymbol` port covered enum-member targets only | `target_flags` gives every target kind its flags: a JSON value or library member is a property, which `ModuleMember` excludes; an unresolved target has all flags | `sameDecl`, `secondDecl`; oracle `viaShadow`; 18 matrix records |
| An ES-imported enum-member alias inside an enum initializer read only `computed` names | the reference's alias was an import specifier, which `facts.rs`'s filter rejected, so it fell into the enclosing-enum branch | the member's identity travels in `Resolution::Field` through every alias, import and export; facts read the owner's field; the filter and branch are gone | `viaImported`, `viaImportedObj`; oracle `viaImportedMember`; 81 matrix records |
| (found by the matrix) An import of a module whose only indicator is `export import x = N.y` failed to resolve | `ast::external_module` checked `import =` before the `export` modifier | the modifier counts for every statement, as in `isAnExternalModuleIndicatorNode` | `tests/parser_regressions.rs`; `viaHidden`; oracle `viaImportedMember`; 288 partial matrix records |
| (found by the corpus diagnostic, in code round five's first build) `import { once } from "node:events"` failed the request with `Internal` ("a bound lexical symbol has no declaration site") | the binder now names the static's owner, the class an `export =` declaration file declares, and `facts.rs` asked for that owner's binding, which no examined file declares | `owner_binding`: an owner with neither an examined declaration nor a module export's slot has an external object, so the read is an external read at the name, as a read of the class itself is | `a_member_of_an_unexamined_declarations_object_is_an_external_read_at_the_name` (failed with that `Internal`, `vrun-43dc690c`); observe-target |

The ruling's points: (1) `facts.rs` derives no container or target from
syntax; each value name gets a binding, a field of one enum's, class's or
namespace's object (across all its merged declarations, the owner being
the canonical symbol), or a JSON value, whatever import or export created
the alias. (2) `getSymbol` (`probe_entry`, `target_flags`) and
`GetReferencedExportContainer` (`export_container`, the lexical enum
lookup) are ported in `src/project/binding` with every target kind. (3)
Where the binder cannot decide, the read is a located deferral at the
name (`ValueDenotation::Undecided`, listed under Choices and limits and in
the status entry). (4) The matrix above. (5) All three findings go through
the owner; the JSON, literal `import()` and module-format work stays. (6)
Against round four, answers changed only to the row's answer or to row
5's external read for names TypeScript cannot resolve, and the three
comparisons' answers against the baseline are unchanged; no `Internal`.
(7) No `complete` answer misses an observed origin in the matrix, the
oracle or the tests.

Review round ten, with owner ruling 6 (fixed in code round eleven;
`ruling:bc2abbc3`, charter version 6, which bounds this review):

| Finding | Cause | Fix | Test, red |
| --- | --- | --- | --- |
| `--sinks` at a name or read whose owner is external answered `complete` with nothing: the read `once` and `kept: once` of `import { once } from "node:events"` (a static of an `export =` class), the import name, a `declare enum` member by `--at` and `--name` | code round eight made an identifier read a name row, answered from where its read draws, and an external owner's read draws nothing the sinks root could reach; an ambient name read its denotation | an identifier read is again an expression row (owner ruling 6, point 1): the binding it resolves to, else its own value, so `once` reaches `viaPackage` and `viaHolder`, partial with row 5's external field read at the name (as `K.s` of a declaration file's class answers on the baseline); an ambient name keeps the external fallback in both directions; the import name reaches its uses' reads and the unknown its read reports at the name | `a_name_whose_owner_is_external_reports_its_unknown_in_both_directions`; sinks in `a_member_of_an_unexamined_declarations_object_is_an_external_read_at_the_name`; `red-review-round10.txt` |
| Sinks of `import { item } from "./d.json"` omitted `new picked()`, which a constructor a rewritten prototype supplies reaches | sinks projected the JSON value's own storage | a binding with no slot of its own roots its sinks at its uses' read nodes (`Facts::match_selected_read`) and at the namespace field of each export whose denotation is its own (owner ruling 6, point 2) | `a_named_json_import_reaches_where_its_reads_go` (with a barrel's `export { cfg }`); `red-review-round10.txt` |

The optional advice: the sweep fails a selection whose `--sources`
reports an unknown at the name while `--sinks` is `complete` with
nothing; the test count is 47 test functions (code round ten had 45, not
46).

The token differential of ruling 6, point 3
(`.cc/scripts-v4d/token-differential.mjs`): the programs the 37 earlier
`tests/value_flow_*.rs` files build (2,275, dumped by
`TSPARSE_DUMP_FIXTURES` through `tests/support`'s fixture builder) and
54 `fixtures/value-flow` projects; of each program with sources under
16 KiB, every twelfth identifier, `]` and `)` token, `--at` in both
directions: 4,609 tokens of 2,329 programs (493 in programs with a V4d
family), 9,218 requests. The baseline side (`baseline-tsparse`,
`cb3c6a39…`) ran once, 11.8 min, and its records are kept
(`token-baseline.jsonl`, sample `token-sample.json`). A larger sample
(every second, then every sixth token) was stopped under owner ruling 4
when it would not finish in fifteen minutes. Results:

| Binary | Identical | Differ, V4d family | Differ, elsewhere | Direction check |
| --- | --- | --- | --- | --- |
| First candidate of code round eleven (`round11a-tsparse`) | 9,121 | 87 | 10: deleted accesses (`delete box.item`), refused since code round eight, `complete` with nothing on the baseline | 20, each the baseline's identical answer |
| Final (`6df742c7…`, 2.0 min) | 9,135 | 83, the same tokens as on the candidate after the deleted-access fix | 0 | 20, each the baseline's identical answer |

The 83 family differences, classified by the baseline's answer
(`.cc/scripts-v4d/token-classify.mjs`, `token-classes.txt`):

| Baseline answer | Requests | What changed |
| --- | --- | --- |
| partial with an interim `unsupported_semantic_form` deferral of an enum, namespace, JSON module, literal `import()` or `import =` alias | 58 | the row's answer. 54 become `complete`. Four stay partial: a namespace in a script (`namespace G` with no module indicator) is a script-global binding, `external_code` at its name and at its reads (R4); an enum with a private-name member (`enum E { #q = 2, B }`) keeps row 31's deferral at `#q`; the `then` export of `modules-import/thenable.ts` keeps its deferral at the same place with P20's message. Some lose a destination the baseline reached only through the interim unknown: a function merged with a namespace and read only as `f.fx` has no destination of its own |
| partial with only `external_code` unknowns | 6 | unknowns that an interim row caused elsewhere in the program: `N.use({…})`'s `)` (the interim namespace made the call external) and the read `x` of `import x = Color.Red` inside a namespace become `complete` with their origins; `tag` of a JSON property whose module the interim row let escape (the baseline's unknowns at the fixture's lines 20 and 21) becomes `complete`; `import Symbol = Other.Symbol` of an unresolved global moves its unknown to `Other`, the emit's read of the alias, and its sinks gain `result` |
| `complete` with nothing (an empty expression root) | 18 | corrections of a `complete` answer, not the removal of a reported deferral: a JSON default import's name (`data`, the barrel's `cfg`) now gives the `json_module` and where its reads go; an import of an `import =` alias routed through `export *` (`routed`) gives its origins and destination; an enum member's name (`B` of `enums.ts`, `C` of the fixture's line 69) gives its field; the `)` of a literal `import()` gives its `async_result` |
| `complete` with a result | 1 | the `)` of `const pending = import("./a")`: the same destination, rooted at the `async_result` instead of the expression |

None of the 83 fails with `Internal`. The deleted accesses are
again the baseline's answers: only a name selection is refused, and
`tests/value_flow_delete.rs` is back to its baseline bytes. The 20
direction-check tokens are expressions whose value goes nowhere (an
intrinsic `Symbol` read used as a key; a call statement of an external
function), listed under V4g in the plan.

Review round nine, with owner ruling 5 (fixed in code round ten):

| Finding | Cause | Fix | Test, sweep |
| --- | --- | --- | --- |
| The `]` of `X["A"]` (with `import X = E`) answered the enum object, not `1`; likewise `En["b-c"]`'s `]`, `KA.m()`'s and `table.run()`'s `)`, `data.name.toUpperCase()`'s `)` and the fixture's `makeAlias()` | `at()` decided "name" by comparing the selected span with the smallest node at the offset, which at a closing token is the expression itself; the denotation keyed at the expression's start (the alias) was read | the selector's row decides (`Selected::name`): a declaration, alias or unclassified name token, or a selected expression whose node is an identifier, is a name; every other expression answers as itself | `each_selection_row_roots_where_the_design_table_says`; the sweep's closing-token asks |
| Sinks of `enum E { A = zero() }`'s `A` omitted the construction reached by `child.A` through `child → E → { A: C }` after `delete E.A` and a prototype rewrite | round nine's sinks view copied only loads whose receiver held `E` | withdrawn by owner ruling 5: a value a read finds only through a deleted member or a rewritten prototype is not the declaration's. The member's name now selects its field (`Facts::declared_members`); round nine's view is gone | the same test (member rows, root kind `field`) |
| (round nine's inherited-value finding, which the round-nine fix answered) | as above | withdrawn by owner ruling 5 | round nine's prototype case removed |

Ruling 5's text, in short: a member declaration's name selects its field
slot, with no synthetic read, no copying view and no prototype lookup; a
binding's name selects the binding (`read_denoted` for one without a slot
of its own); expression positions keep their rows, decided from the
token's syntax first; a listed deferral is the unknown in both
directions; the sweep compares a member with a direct `Owner.member` read
only in programs that neither delete nor rewrite prototypes. Red: on
round nine's binary (`round9-tsparse`, `5dce88bd…`) every closing-token
program answers the leading name, and member declarations root at a
`variable` (`red-review-round9.txt`, programs in `round10-programs/`).

Review round eight (fixed in code round nine):

| Finding | Cause | Fix | Test, sweep, matrix |
| --- | --- | --- | --- |
| Selecting an enum member whose value an assigned prototype supplies (`delete E.A; E.__proto__ = { A: C }`) for sinks omitted the construction `new picked()` | sinks started from the field's own storage, which holds `0`, while the read yields `C` through the prototype; the constructor filter dropped `0`'s path | sinks start from everything the selected read yields and follow every load of the key from the owner's objects (withdrawn by owner ruling 5 in round nine; code round ten removed this fix) | `a_selected_name_answers_every_value_its_reads_yield_and_every_unknown` (replaced in code round ten) |
| Selecting `length` of `import { length } from "./s.json"` (a listed deferral) for sinks answered `complete` with nothing | selection copied the deferral's values and edges but made no path to the unknown itself | an unknown the read draws from is reached from the sinks root: the answer is partial with the listed deferral, as for sources | the same test |
| Selecting the member of `En.Num`, `KA.s` or `IE.Q` (an access through an `import =` alias of an enum or class) answered the alias's object and no destination | selection looked up a denotation at the selected span's start, the alias token of the access | only a selection that is exactly one name token reads what the name denotes (`Selected::name`); an access is its own value | the same test; the sweep's review programs |

The optional advice: the sweep now selects an element access's string key
at its `]` and skips assignment targets; and a declaration merged in from
an ambient namespace (`declare namespace H { let hook }`) is listed (below
and in the status entry): selecting its own name answers its unexamined
binding, partial with an external unknown, while its reads give `H`'s
field.

Review round seven, with owner ruling 3 (fixed in code round eight):

| Finding | Cause | Fix | Test, sweep |
| --- | --- | --- | --- |
| `import { item } from "./d.json"` selected for sinks, with no store, answered `complete` with nothing | selection rooted the sinks of a JSON property at the property's storage, which holds only stores; a read yields the JSON value itself (row 25) | selection answers from `read_denoted`'s draws: the JSON module's value and the field it loads | `a_selected_declaration_name_answers_as_a_read_of_it`; sweep |
| A quoted enum member (`"A" = 1`) selected by its token answered `complete` with nothing, both directions | member denotations covered identifier names only | denotations from the member declarations (`declaration_key`, the owner of member names) | the same test; sweep |
| `item` in `{ kept: item }`, the import name and a re-exported `renamed` answered sinks `complete` with nothing (the baseline answered the first) | as the first row | as the first row | the same test; sweep |

Ruling 3's other points: selection's mapping by denotation kind and its
fallback to an unconnected slot are gone (a name with neither binding,
denotation nor connected slot is refused); a token the selector leaves
unclassified but the binder links to symbols (a namespace's own name)
answers as a read of them, so the listed namespace-name deferral is gone;
the consistency sweep (below, [Consistency sweep](#consistency-sweep)).

Review round six (fixed in code round seven):

| Finding | Cause | Fix | Test, oracle, matrix |
| --- | --- | --- | --- |
| Selecting `x` of `export import x = E.A` (a namespace field), and a named JSON import's `item`, answered from the name token's empty slot or the bare JSON origin: `complete` without `1`, without the stored payload, and sinks without `out` | selection read only the alias-variable and JSON-root denotations | selection reads every denotation as reads do: the facts prepare the selected name's read before solving (`Facts::select_denoted`), sources root there, and sinks at the field's storage on every object the owner holds (`Graph::instance_field`, `property_root`); a denotation selection cannot root is the located unknown, never the token's slot | `selecting_an_alias_or_enum_member_by_its_own_name_reads_its_denotation`; matrix alias-name checks |
| Two re-exports of one snapshot alias joined by two `export *` lost the snapshot (JSON), or were ambiguous (an enum member) | `star_export` compared the immediate re-export aliases and cleared `via`, and counted two routes to one field as two failed routes | `resolution::snapshot_alias`, the one owner `Linker::value_alias` and the star merge (`merged_via`) share: routes to one snapshot keep it; routes to one field (`FieldTarget`) are one export | `routes_to_one_snapshot_alias_through_two_star_exports_are_one_binding`; oracle `viaRoutes`; form `es-star-routes` |
| A tagged template of a name the emit qualifies (`tag\`\`` inside `H`) had no receiver: a free-call deferral, and `H`'s sinks were `complete` without `got` | only the call form asked for the qualified receiver | `Facts::qualified_receiver`, one rule for calls and tags | `a_tag_the_emit_qualifies_passes_its_namespace_as_the_receiver` |
| Selecting `N.a` (an exported alias of an enum member), `E.A` or `E.Num` by its own name answered `complete` with nothing (also on the baseline) | the same as the first row, and an enum member's name had no denotation | the binder records each enum member's name with its enum (`enum_member_names`) as a qualified field | the first row's test; matrix member-name checks |

The review's optional case (a qualified tag) is the third row.

Review round five (fixed in code round six):

| Finding | Cause | Fix | Test, oracle, matrix |
| --- | --- | --- | --- |
| A namespace import (and a literal `import()`) of a module's `export import x = E.A` read an external unknown, and `payload`'s sinks missed `out` | module-namespace construction kept only symbol and JSON targets, dropping a field | `ExportTarget::Denoted`: a namespace export takes the reference's denotation (`Linker::denotation`) | `viaNamespace`, `viaDynamic`; oracle `viaNamespaceImport`; form `es-namespace-import` |
| The matrix skipped the reverse direction for number and JSON origins (599 asks) | `holder` had no root for them | a number literal is its own root; a JSON value is asked from the barrel's name for it, which selection now answers; an origin with no root to ask is a failure | the matrix (no ask skipped) |
| `import b = N.a` (and `m = N.n`, the JSON `c = N.cfg`, `inner = N.a` in a namespace) missed a store into `N.a`, and the store's sinks missed `viaChain` | the denotation followed every alias to its final target, skipping the emit's read of `N.a` | an `import =` alias is the emit's snapshot: the binder stops at the first such alias on a chain (`value_alias`), whose variable holds the emit's read of `A.b` (`alias_slot`) | `viaChain`, `viaChainNum`, `viaChainJson`, `viaInner`; oracle `viaChain`, `viaJsonChain`; forms `alias-chain`, store |
| (found while fixing, the same cause) `export default N.a` and `export = N.a` after a store into `N.a` missed it at their importers | the same: an export assignment's entity alias resolved to its final target, and the facts deferred the qualified export | the same snapshot variable for `export default A.b` and `export = A.b`; `import = require` of an `export =` module carries its alias | `viaDefault`, `viaRequire`; form `es-default` |
| (advice) `handler()` inside `H` was a free-call deferral | the receiver of a name the emit qualifies was not passed | `ValueDenotation::Field { qualified }`: such a call passes the owner's object | `got` |

## Receipts

- Baseline: V4c's final bytes; the tree matched
  `.cc/temp/v4c/final-inputs.sha256` (413 inputs) before the first edit.
  Binaries: debug `cb3c6a3978631b4f597e8c999abb960cd9e81f883f05ea96d9df7b284d7a6f92`,
  release `7ab35e66de36950fb78b4643b6df07b81643dfee6add1697892e3596a97a9862`,
  copied to `.cc/temp/v4d/baseline-*tsparse`, with a copy of the tree in
  `.cc/temp/v4d/baseline-tree/`.
- Code round one: debug `46eb394f…`, release `086a7f0e…`
  (`.cc/temp/v4d/round1/`); before `cargo fmt`, `prefmt-*tsparse`, with
  byte-identical records.
- Code round two: debug `8baffdba…`, release `bea2d38e…`
  (`.cc/temp/v4d/round2/`).
- Code round three: debug `79945240…`, release `14c55294…`
  (`.cc/temp/v4d/round3/`).
- Code round four: debug `697f4d6a…` (`round4/tsparse`), release
  `5d424cf4…` (`round4/release-tsparse`); its records in
  `round4-records/`, its matrix in `matrix-round4/`.
- Matrix: generator `.cc/scripts-v4d/matrix.mjs` (`97c45559…`); round
  four's records `matrix-round4/` (`e8095b31…`); code round five's
  `matrix-round5/` (debug `1e4e2051…`, `round5-tsparse`) and
  `matrix-final/` (the final debug binary), both `c71910f4…`.
- Code round five's first build: debug `e9424e95…`, release `9a52404e…`
  (`storage-benchmark-build` `vrun-c5fa910b`), which failed observe-target
  with `Internal`; its comparison records (identical to round four's) in
  `round5a-records/`, its upstream in `upstream-r5a/`.
- Final (code round five): debug
  `42fdfdeaf296e3c0850ce63fbbcc928681aee1b83504a3bd02fa44377558d09d`
  (`cargo build`), release
  `3ae6aa93cc1927b33975749fc23cd1ca658d88e4b99e75c12c9c0305368e93d1`
  (`storage-benchmark-build` `vrun-d873ecd2`). Records on it:
  `differential-1794868738296.jsonl` (`a163ece4…`), `family-compare.jsonl`
  (`4fa01428…`), `family2-compare.jsonl` (`b0c12a4d…`); upstream
  `.cc/temp/v4d/upstream/`; matrix `matrix-final/`; corpus
  `corpus-diagnostic.txt`.
- Red: `vrun-a05bd979` (the V4d cases on the pre-change code),
  `.cc/temp/v4d/red-review-round1.txt` to `red-review-round4.txt` (each
  review round's programs on the binary it reviewed), the matrix on the
  round-four binary, `vrun-b7cc4173` (the module indicator),
  `oracle-r2-changed-tsparse.json`, `oracle-r3-round2.json`,
  `oracle-r4-round3.json`, `oracle-r5-red-round4.json`,
  `.cc/temp/v4d/red-shapes.txt`, `.cc/temp/v4d/oracle-baseline.json`.
- Code round eleven (owner rulings 2, 4, 5 and 6): final debug
  `6df742c708c6290f8de85dcabb404c600390d07634a93fcef52c5147d9babb90`
  (`changed-tsparse`); round ten's kept as `round10-final-tsparse`
  (`81765e5b…`), the first candidates as `round11a-tsparse` and
  `round11b-tsparse`. Binder and parser code unchanged (the changes are
  in `value_flow.rs`, `value_flow/facts.rs` and the tests, with
  `tests/support`'s opt-in fixture dump), so no whole suite. After the
  last source edit: format `vrun-5ebbe86b`, lint `vrun-5825ab25`; the 38
  `tests/value_flow_*.rs` roots in four batches (`vrun-b4197781`,
  `vrun-64270767`, `vrun-c5fd01f0`, `vrun-fbf7f7f9`); the library root
  with `tests/cli_registry.rs` `vrun-5aff2787`; harness (34)
  `vrun-3afee048`; V4c's strict comparator (`comparison-run16.txt`,
  `differential-1794976571495.jsonl`, 3,144 requests, `a163ece4…`,
  byte-identical); the oracle (`oracle-r11.json`: 33 tags, 31 by origin,
  2 by the declared deferral, 34 static rows). The matrix at CommonJS
  with `esModuleInterop` in five site batches (1.8, 0.8, 0.8, 0.8 and 1.8
  min; `matrix-round11a/` to `matrix-round11e/`): 2,408 programs, 2,252
  `complete` and 156 partial, none missing an observed origin, no
  name-check or sink failure, every record equal to round ten's. (The
  first candidate's matrix batch found 36 JSON cases whose barrel's
  import name answered sinks `complete` with nothing: a re-export was not
  among the read nodes; fixed, and a test added, before this run.) The
  sweep (`sweep.mjs` `bc907ad5…`, with the direction check), on the same
  bytes: the 26 test programs, 272 declarations with a read, 228 by
  `--name`, 90 closing tokens, 0 failing (`sweep-tests-round11.json`);
  the fixtures and the review programs of rounds seven to ten
  (`round7-programs/` to `round11-programs/`), 197 declarations, 173 by
  `--name`, 80 closing tokens, 2 failing, both the listed ambient member
  `H.hook` (`sweep-fixtures-round11.json`). The token differential:
  above (`token-differential.mjs` `5361d56f…`, `token-final.jsonl`, `token-compare-final.json`). Red:
  `red-review-round10.txt` (programs in `round11-programs/`), the barrel
  re-export on `round11b-tsparse`. Leftover `--references-serve`
  processes of the sweep were stopped.
- Code round ten (owner rulings 2, 4 and 5): final debug
  `81765e5b0d43d765eabf42730a820d66e36592a72074f4307a51bdcdcccef77f`
  (`changed-tsparse`, also `target/debug/tsparse`); round nine's kept as
  `round9-tsparse` (`5dce88bd…`). Binder and parser code unchanged, so
  under ruling 3 point 6 no whole suite. After the last source edit (the
  help text, then `cargo test --test cli_registry -- --ignored
  write_reference`): format `vrun-2748f1f5`, lint `vrun-695bb7b8`; the
  38 `tests/value_flow_*.rs` roots in four batches (`vrun-948d2d54`,
  `vrun-13ca5110`, `vrun-28b35918`, `vrun-74c8f1b4`); the library root
  with `tests/cli_registry.rs` `vrun-43d52d76`; the oracle and
  scoped-boundary harness tests (34) `vrun-4b34437b`; V4c's strict
  comparator (`comparison-run14.txt`, `differential-1794937550504.jsonl`,
  3,144 requests, `a163ece4…`, byte-identical); the oracle
  (`oracle-r10.json`: 33 tags, 31 by origin, 2 by the declared deferral,
  34 static rows). The matrix at CommonJS with `esModuleInterop` in four
  site batches, each under fifteen minutes (12.8, 6.9, 14.6 and 12.4 min;
  `matrix-round10/`, `matrix-round10b/` to `matrix-round10d/`, generator
  `a0c2b773…`): 2,408 programs, 2,252 `complete` and 156 partial, none
  missing an observed origin, no name-check or sink failure; every record
  equals round nine's (`.cc/scripts-v4d/matrix-diff.mjs`, which ignores
  the case index in file names; one record differs only because its
  marker `n101` spells round nine's case index). The sweep: above. Red:
  `red-review-round9.txt` (programs in `round10-programs/`),
  `sweep-red-round9.json`. An earlier candidate of this round
  (`685ce22f…`, before the help-text edit) passed the same test batches,
  harness and comparator.
- Code round nine (owner rulings 2 to 4): final debug
  `5dce88bdc666a689…` (`changed-tsparse`); round eight's kept as
  `round8-tsparse` (`286ca6cf…`). Binder code unchanged this round, so,
  under ruling 3 point 6, no whole suite: lint `vrun-e09924f3` (run first;
  an earlier lint, `vrun-a1927d8b`, caught a unit test calling `populate`
  with its old arguments) and format `vrun-074d7959`; the library root
  `vrun-aa664051`; the 38 `tests/value_flow_*.rs` roots in four batches
  (`vrun-e05f2bfb`, `vrun-57e7f432`, `vrun-07146167`, `vrun-51c7cd61`);
  the oracle and scoped-boundary harness tests (34) `vrun-d27f250b`; V4c's
  strict comparator (`comparison-run12.txt`,
  `differential-1794928117242.jsonl`, `a163ece4…`). Under ruling 4 (no job
  over about fifteen minutes), the matrix ran at CommonJS with
  `esModuleInterop` only, in three site batches (`matrix-round9/`,
  `matrix-round9b/`, `matrix-round9c/`, generator `a0c2b773…`): all 2,408
  programs, 2,252 `complete` and 156 partial, none missing an observed
  origin, no name-check failure, 2,272 reverse asks. The sweep
  (`sweep-tests-round9.json`, `sweep.mjs` `f9c50c52…`) over the 26 test
  programs, the three V4d oracle fixtures and the review programs of
  rounds seven and eight: 401 declarations with a read, 338 also by
  `--name`, one failing, the listed ambient member. Red:
  `round9-programs/` on `round8-tsparse` (the review's answers).
- Code round eight (owner rulings 2 and 3): final debug
  `286ca6cf8622e7b13825…` (`changed-tsparse`); round seven's kept as
  `round7-tsparse` (`5d2076fb…`). After the last source edit: lint
  `vrun-80c2fdde` and format `vrun-d0f4f622`; every test executable
  `vrun-a22201b7` (three platform skips; a first run, `vrun-a6db8208`,
  stopped at `tests/value_flow_delete.rs`, whose two deleted-access
  selections ruling 3 turns into refusals; the test now asserts them, and
  sources were unchanged); the oracle and scoped-boundary harness tests
  (34) `vrun-1bbbd27f`; V4c's strict comparator (`comparison-run11.txt`,
  `differential-1794903178563.jsonl`, `a163ece4…`); the matrix
  (`matrix-round8/`); the consistency sweep (`sweep-tests-final.json`,
  `sweep-matrix-round8.json`, generator `sweep.mjs` `5c5e9d62…`). Red:
  `red-review-round7.txt` (programs in `round8-programs/`),
  `sweep-red-round7.json`, `sweep-red-round6-tests.json`.
- Code round seven (owner ruling 2): final debug
  `5d2076fb7658a79bce13c42aba437da0d98ae19d506266add21c9a84ab64db52`; no
  release build; round six's final debug kept as `round6-tsparse`
  (`ffe79f3d…`). Once after the last source edit: lint `vrun-7cc99187`
  and format `vrun-e139163d` (run first), every test executable
  (`vrun-fced6677`, three platform skips), the oracle and scoped-boundary
  harness tests (34) `vrun-9f03e5bf`, V4c's strict comparator
  (`comparison-run10.txt`, `differential-1794888301722.jsonl`,
  `a163ece4…`) and the matrix (above). Red: `red-review-round6.txt`,
  `oracle-r7-red-round6.json`, `matrix-sample-round5/`,
  `matrix-sample-round6/`. Still at code round five's final bytes: the
  sweep and target-member comparisons, the upstream inventory and the
  corpus diagnostic.
- Code round six (owner ruling 2): final debug
  `ffe79f3de17bd0290547cb6eab1788b3ede728970f8a2e952e8eb3be6228a589`; no
  release build. Round five's final release (`3ae6aa93…`) is kept as
  `round5/release-tsparse` for red evidence. Once after the last source
  edit: every test executable (`vrun-9230a1eb`, three platform skips),
  format `vrun-06287ef7`, lint `vrun-3a6784b0`, the oracle and
  scoped-boundary harness tests (34) `vrun-38f4d1ca`, V4c's strict
  comparator (`comparison-run9.txt`) and the matrix (`matrix-round6/`).
  Red: `red-review-round5.txt`, `oracle-r6-red-round5.json`. Earlier
  candidates of this round passed the focused files
  (`vrun-e9727bea`, `vrun-4729a4f2`, `vrun-c3b7846e`). Still at code round
  five's final bytes: the sweep and target-member comparisons, the
  upstream inventory and the corpus diagnostic.
- Green on code round five's final bytes: every test executable
  (`cctl validate run test --scope full`, `vrun-99b7e31e`; three tests
  skip on this platform, which refuses non-UTF-8 file names); format
  `vrun-dbcd6ad2`; lint, the determinism guard included, `vrun-56f40c3a`;
  the oracle and scoped-boundary harness tests (34, none skipped)
  `vrun-3a7a24dc`. The first build passed the same set (`vrun-ee031dbe`,
  `vrun-67f29d72`, `vrun-c01d1152`, `vrun-7e4a862d`).
- Green on code round four's bytes: every test executable
  after the binder change (`cctl validate run test`, 354 executables,
  `vrun-3fffbdd6`), whose one failure, the `ra` expectation, is the
  TS2304 correction above; then the 37 `tests/value_flow_*.rs` roots other
  than `value_flow_cli.rs` `vrun-4d58b4ae`; `value_flow_cli.rs` alone
  `vrun-9405df3f`; `src/lib.rs` (the shapes, producer-bytes and determinism
  tests) `vrun-26b5c0c1`; `cli_registry.rs` `vrun-e84296e2`;
  `tools/value-flow-oracle.test.mjs` and
  `tools/value-flow-scoped-boundaries.test.mjs` (34 tests, none skipped;
  the oracle's absence test counts one more skipped child test)
  `vrun-d8a7708c`; format `vrun-94e2fea3`; lint, the determinism guard
  included, `vrun-ccf50d7a`.
- Help text: `cli/registry.rs`, regenerated into `docs/cli-reference.md`
  (`COMMANDS.md` unchanged); code round five adds that a name reads what
  TypeScript resolves it to and that an alias of a value the binder cannot
  identify is a deferral at the name, there and in `SKILL.md` and
  `SHARED_AGENTS_BLOCK.md`. Codex package regenerated with `skill-sync
  plugin --from plugins/tsparse --to plugins/codex/tsparse --override`, not
  edited by hand; plugin version 0.1.26.
