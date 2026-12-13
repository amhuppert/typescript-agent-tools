# Value flow V4b-5: deletion of the effect envelope (2026-11-13)

V4b-5 is the last candidate of
[V4b](flow-plan.md#v4b-located-deferrals-and-removal-of-the-envelope). After
V4b-4 no inventoried producer of a project-wide effect remained, so the
envelope looked like dead code. This candidate deletes it. Syntax that
reaches the walker without a row now fails the request with `Internal`
(owner ruling 4), after three rounds of a generic deferral that each review
found unsound. The first review found one producer V4b-4's inventory had
missed:
a private identifier where TypeScript rejects it. It now has row 31's
treatment (owner ruling 1); its answers differ from the baseline, from the
project-wide unknown to located ones. The second review found that an element access keyed by
a private name still answered as a valid private access, fixed here; its
other finding, and the third review's, concerned the generic deferral,
which ruling 4 removed. The fourth review found a second missed producer: a
method or accessor in a destructuring target, now a deferral at the member
(ruling 5), a second family whose answers may differ. Ruling 5's upstream
corpus inventory found a third: JSDoc type syntax in TypeScript
annotations, now erased. The candidate is uncommitted and has had four
review rounds.

## What was deleted

Every reader and writer of the envelope's state was inventoried before
removal. All items on the V4b-4 status entry's deletion list are gone:

| File | Deleted |
| --- | --- |
| `graph.rs` | `effects`, `effect_membership`, `global_candidates`; `Graph::effect`, `promote_effect`, `admit_effect`, `enveloped`, `effects`; the `effects.is_empty()` guards in `boundary`, `exchange` and `link_storage`; the effect edges `project_property` added to every projection; the three storage counters; `Role::View`, which only `enveloped` read (`view` remains a plain internal node) |
| `search.rs` | the join of the first enveloped slot to every effect, in the witness search and in `unpaired_reasons` |
| `solve.rs` | `enveloped_calls`, `enveloped_conversions`, `global_escapes`, `allocation_sites`, `escaped_objects`; `object_escape`, `object_escape_reason`, `held_at`; both envelope branches of `propagate`; every `effects().is_empty()` branch (`reference_required`, `finish_references`, the external read in `access`, `enter_external`, `escape_direct`, `escape_held`, `external_entry`). The held marks become one set of the outbound hubs that a function reached through a holder (`HELD_ALLOCATION` only fed `allocation_sites`, which only the envelope read) |
| `facts.rs` | the catch-all's `Graph::effect`; the envelope guard on an undefined binding's read edge |

Where a branch ran when no effect existed, its behavior is kept: boundaries
are registered, exchanges and storage links are made, an object reaching an
unknown escapes by the ordinary rule (R15), an implicit constructor's
`super(…)` is located at its class, and a reference is required unless an
earlier guard may be nullish.

## No generic deferral (owner ruling 4)

Rounds one to three gave runtime syntax that no row classifies a generic
located deferral:
- round one deferred the node, its child expressions and the name it
  declared;
- round two, under ruling 1's general rule, deferred the nearest enclosing
  expression, statement or declaration and every binding declared inside it;
- round three, under the owner's clarification, added the targets the
  construct itself assigns, through `IsAssignmentTarget` and
  `assign_targets!`.

Each review found a target the fallback still missed: a nested declaration,
an existing binding as a `for … of` head, and then an enum or namespace
binding and an object-literal field definition (round three). Design
section 5's rule is sound only for a construct whose effect its operands,
its targets and the shared world bound, and a kind with no row has no known
targets. Owner ruling 4 therefore removes the generic deferral and amends
acceptance criterion 2:
- After V4b every runtime form has a row: a model, or a located deferral
  that the design lists. Syntax that reaches the walker without one breaks
  that invariant. As the design's Part V failure table prescribes for an
  internal invariant, the request fails with `Internal`: an `error` document,
  exit 2, as for any internal value-flow failure (`docs/cli-reference.md`,
  value-flow exit table). The message is "runtime syntax KIND at
  FILE:LINE:COLUMN has no value-flow row; every runtime form needs one".
  It is not an unsupported runtime form; those are the forms section 5
  lists.
- `no_row!` in `facts.rs` raises it from three places: the final wildcard
  arm, the `PrivatePlacement::ClassMember` arm and the test-only branch.
- The test-only control survives only as the test needs it: a registry keyed
  by project configuration (`FORCED_NO_ROW`), which `Facts::collect`
  consults under `cfg(test)`, so that concurrent tests of other projects are
  unaffected. `solve.rs::syntax_without_a_row_fails_the_request_with_internal`
  forces `ParenthesizedExpression` in one project. The same request answers
  before the kind is forced; once it is, `Project::value_flow` fails with
  `SemanticErrorKind::Internal` and the message "runtime syntax
  ParenthesizedExpression at main.ts:3:17 has no value-flow row; every
  runtime form needs one". On round three's code the forced kind took the
  generic deferral and answered, as that round's seam test asserted, so this
  test could not pass there.
- The seam tests of the generic deferral, the `unclassified` helper and
  `Facts::collect_unclassified` are removed.
- A source program that reaches the failure is a missing row: that form gets
  its own row and targets, never a generic rule.

**The `ClassMember` arm.** A private name takes this arm when it names a
class member whose own row did not admit it. By the argument below no source
reaches it, and none of the inventories, the upstream corpus included,
found one:
- a class field (`PropertyDeclaration`, auto-accessors included) always
  passes `field_shape`, so the private-name row admits its name;
- a class method or accessor reaches the walker only with a body, because
  `erasure` removes bodiless callables (`typeeraser.go`'s rule);
- every one with a body is in `functions`: `callable_shape` gives
  `Ordinary` or `RejectedAccessor` to any body-bearing method, getter or
  setter, `function_flags` is invalid only without a body, and
  `admitted_class` admits every class;
- the placement sweep put private names at class field, static, method,
  accessor, auto-accessor, `declare`, optional and definite member sites,
  each at top level and in a class, and found no catch-all site.

The classification stays non-exhaustive (110 of 359 `SyntaxKind`s named;
the rest are mostly tokens, type syntax, JSDoc and trivia, which erasure or
the token arm handles). The status entry leaves V5 to decide whether an
exhaustive match should turn a kind added to the generated schema into a
compile error instead of this failure.

## Misplaced private identifiers (row 31, owner ruling 1)

On the baseline, a `PrivateIdentifier` that no private row admitted reached
the catch-all and started the envelope. Examples are `{ #p: v }`,
`enum E { #q }`, `const { #r: t } = o`, and a bare `#x` in an expression.
Round one gave it a leaf unknown that no flow reached. `{ #p: v }` was even
modeled as a field `"#p"` that `bag["#p"]` read, with no unknown.

`syntax::private_placement` now decides the placement. It ports TypeScript's
checks:
- `checkGrammarPrivateIdentifierExpression`: as an expression, a private name
  is valid only as the left operand of `in`;
- `checkGrammarObjectLiteralExpression` and `checkSignatureDeclaration`: an
  object-literal member's name is rejected, and only a class member's name
  is valid;
- `checkEnumMember`: an enum member's name is rejected.

A property access's name keeps its own resolution rows. Only that
placement (`Access`) is a private-name reference: `property!`, which
spelled every private-identifier key as a private name, now asks
`private_placement` too, so an element access keyed by `#x` is no private
access (review round two). The other facts sites that branch on a
`PrivateIdentifier` ask questions whose answer the placement fixes already:
a class field's or class method's name is `ClassMember`, the left of `in` is
`InLeft`, `delete`'s name operand and a property access's name are
`Access`, and an object-literal property's name is `ObjectLiteralMember` or
`Pattern`. The intrinsic `Symbol` read skips any private key, which no
well-known symbol spells. The facts rows follow the ruling:

| Placement | Treatment | Test (`value_flow_located_deferrals.rs`, both directions, beside an unrelated `complete` read) |
| --- | --- | --- |
| expression (a bare `#x`) | its value is an unknown at the name | `a_private_name_in_an_expression_is_a_deferral_whose_value_is_its_unknown` |
| element access key (`o[#s]`, `o?.[#s]`, `o[#s] = v`, `o[#m]()`) | the access is deferred at the name, with the name's own unknown: the access's value is that unknown, the receiver escapes there, a stored value escapes there, and a call through it is external at the call (row 33). A valid `o.#s` read is unchanged | `an_element_access_keyed_by_a_private_name_is_deferred_at_the_name` |
| object-literal property | the deferral is at the name: the initializer escapes, the literal's arbitrary-key field holds the unknown, and no field is keyed by the name | `a_private_name_of_an_object_literal_member_defers_the_member` |
| object-literal method or accessor | the same, with the function escaping; the private definition that answered "private name has no lexical declaration" is no longer attempted, so a store under the key `"#g"` defines an ordinary field and runs no setter | `a_private_name_of_an_object_literal_method_defers_the_method`, `a_private_name_of_an_object_literal_accessor_defers_the_accessor` (a getter and a setter) |
| binding or assignment pattern property name | the pattern's deferral (row 4) covers it | `a_private_property_name_in_a_pattern_belongs_to_the_patterns_deferral` |
| enum member name | the enum's deferral (interim, until V4d) covers it; no member is keyed by the name | `a_private_enum_member_name_belongs_to_its_enums_deferral` |
| class member name of a member no row admits | the `Internal` failure (ruling 4); unreachable by the argument above, and no inventory reached it | `syntax_without_a_row_fails_the_request_with_internal` covers the failure |

Red: on the round-one binary (`round1-tsparse`), `{ #p: secret }` answered
`got` with `secret`'s literal, `complete`, and `secret --sinks` `complete`.
`{ #m() { … } }` answered `got` `complete` and empty
(`.cc/temp/v4b5/probes`). For the element access, reviewer-2's round-two
program (`probes/element`): the baseline is `partial` with the envelope
unknown at 3:54. The round-two binary (`round2-tsparse`) answered
`viaElement` `complete` with `{ p: 1 }`. The final binary answers `partial`
with no origin and the unknown at `#s` (3:54); `C.read(new C())` is also
external at 4:20, because the instance escaped at `#s`.

A fault found by the strict comparison, before review: the method row first
asked `private_placement` for every member name. The function reads only
the parents, so every object-literal method and accessor counted as a
misplaced private member and lost its definition. Three comparison requests
lost a result. The caller now checks that the name is a `PrivateIdentifier`,
and `private_placement`'s comment states that precondition.

## Methods and accessors in destructuring targets (owner ruling 5)

Reviewer-2's round-four finding: an object-literal method, getter or setter
in a literal that `syntax::assignment_target` reports as a target failed the
request with `Internal` ("runtime syntax MethodDeclaration … has no
value-flow row"). On the baseline it started the envelope. `object_member`
excludes a target literal's members, so the member never reached
`functions`, no later arm named it, and `assign_targets!` skips it. This was
the second producer the inventories missed.

TypeScript rejects such a member in
`checkObjectLiteralDestructuringPropertyAssignment` ("Property assignment
expected"). `facts::target_member` names it, and ruling 5's row is a
deferral at the member:
- its function is admitted like any other object-literal member's, so its
  parameters, body and returns have their rows;
- the function, and a computed name's value, escape into one
  `unsupported_semantic_form` unknown at the member;
- it binds no name and defines no field;
- the row of the enclosing target (the pattern's deferral, the assignment,
  the update or the loop head) is unchanged.

`value_flow_located_deferrals.rs::a_method_or_accessor_in_an_assignment_target_is_a_deferral_at_the_member`
runs 33 real programs: a method, a getter and a setter, each with a computed
key, in each target position the reviewer listed:
- plain, nested, array-nested, spread, parenthesized and defaulted
  destructuring;
- a `for … of` head and a `for … in` head;
- a compound and a logical assignment's left side;
- an update operand.

In each, `key --sinks` reports the unknown at the member. For the method and
getter, `payload --sinks` reaches it through the escaped function's return;
for the setter, `sunk` holds `payload`, written by the modeled body. Each
program has the unrelated read `complete` in both directions.

Red: the reviewer's smallest program (`probes/target-member`) is `partial`
with the envelope unknown on the baseline, and failed with exit 2,
`Internal`, on round four's binary (`round4-tsparse`). The final binary
answers `complete`.

## JSDoc type syntax in TypeScript annotations (upstream inventory)

The upstream corpus inventory (below) found three units that failed with the
"has no value-flow row" message, all on JSDoc type kinds in TypeScript
annotations:
- `parseInvalidNullableTypes.ts`: `JSDocNullableType`, for `a: string?`;
- `decoratorMetadata-jsdoc.ts`: `JSDocNullableType`, for `a?: string?`;
- `parseInvalidNonNullableTypes.ts`: `JSDocNonNullableType`, for
  `a: string!`.

TypeScript parses `?T`, `T?`, `T!`, `!T`, `*`, `T=` and `...T` in a type
position as these kinds. `IsTypeNodeKind` includes them, but
`IsPartOfTypeNode`, which the erasure owner ported, does not. They are type
syntax only, and `typeeraser.go` removes the annotation that holds them: its
`KindParameter` arm drops the whole `Type`. An existing rule therefore covers
them, and `facts::erasure` now routes the five JSDoc type kinds there.
`jsdoc_type_syntax_in_a_typescript_annotation_is_erased` passes a value
through a parameter annotated `string?`, `?string`, `string!` and `!string`
(`complete`, with its origin). It also covers a decorated field annotated
`string?` and `string!` under `emitDecoratorMetadata`. Red: `probes/jsdoc-type`
failed with `Internal` on round four's binary; on the baseline it started the
envelope.

## Catch-all inventory (owner ruling 1)

A traced build of the round-two code (`trace-tsparse`, the catch-all macro
printing `CATCH_ALL <kind> parent <kind> at <location>` to stderr; the trace
was then removed) shows every catch-all site, whether or not the answer
reaches it. Two inputs were checked:
- **Placement sweep** (`.cc/scripts-v4b5/catch_all_sweep.py`,
  `.cc/temp/v4b5/sweep`, report `catch-all-sweep.json`):
  - names: 11 leaf and name kinds (an identifier, a private name, a string,
    a number, a bigint, a computed name, and `default`, `await`, `yield`,
    `constructor`, `__proto__`) at 32 name sites, each at top level and in
    a class. The sites are object-literal properties, methods, accessors,
    shorthands and generators; class fields, statics, methods, accessors,
    auto-accessors, `declare`, optional and definite fields and a field
    after a static block; enum members; binding, assignment, `for … of` and
    parameter pattern properties; property access names, optional and
    plain; element keys; interface and type members; `this.` access;
    `#x in o`; JSX attribute and tag names; namespace names; labels; and
    export and import specifiers;
  - expressions: 67 forms at 36 expression sites, each at top level, in a
    class's async generator method and in a function. The forms are every
    literal, every meta-property and keyword expression, `super`, private
    names (bare, `in` and access), operators, JSX, imports, patterns and
    assignments. The sites are statements, operands, arguments, keys,
    initializers, defaults, heritage, `case`, JSX and the loop heads.
  - result: 7,940 programs, 7,363 of which answer (the rest fail to load,
    mostly on grammar), with no catch-all site.
- **Fixtures and probes** (`--roots` mode, then `catch_all_retry.py` at
  identifier positions): `fixtures/`, `.cc/temp/c-v0m`,
  `.cc/temp/v4a1/extra`, V4b-4's review probes and syntax sweeps, 656
  projects. 605 answer, and none has a site. The 51 that answer no query are
  V4b-4's 51: type-level programs, declaration-only inputs, and programs
  that fail to load by design.

The traced build is round two's code. Round three changes what an element
access keyed by a private name does, and what the catch-all writes, but
neither decides which nodes reach the catch-all. The traced build also
predates the one-line fix to the method row described above. That fix decides only whether an object-literal method's field is
defined, never which row a node takes, so it does not change which nodes
reach the catch-all.

Positive control: `trace-control-tsparse` sends a misplaced bare `#x` back
to the catch-all (`catch_all_control.py`). All 108 sweep programs with a
bare `#x` in an expression report a site on it, and none does on the real
build.

**The upstream TypeScript test corpus** (owner ruling 5). It covers the
`allUnits` of `tools/upstream-fixtures.mjs`, `tests/cases/conformance` and
`tests/cases/compiler`, from the TypeScript 7.0.2 checkout at commit
`1e4744d6…` (`.cache/typescript-7`, the commit `docs/validation.md` names),
read only. Each unit becomes a one-file project in a temporary directory
under `.cc/temp/v4b5`, with `noLib`, `ESNext`, `jsx: preserve` and
`allowJs`; the units' own `// @` options are not applied.

A selection refusal (`not_found`, `ambiguous`, `UnsupportedTarget`) returns
before the facts collect anything, so the inventory counts a unit only when
one of its requests collected facts: it answers, or it fails after
selection. Round five's sweep asked only up to three declared names, and
1,929 loaded units never reached facts (review round five). The staged
sweep (`.cc/scripts-v4b5/upstream_sweep2.mjs`, summary
`upstream_summary2.py`, records `.cc/temp/v4b5/upstream2/results.jsonl` and
`fixtures.jsonl`) asks each unit, until one request collects facts:
1. its one-file project, by its declared names (up to three), then by the
   anchors an `ambiguous` answer lists (up to three), then by `--at`
   identifier positions spread over the file (up to twelve; lines split at
   CR, LF, CRLF, U+2028 and U+2029);
2. if the unit loads but none of these collected facts: the same file
   beside `anchor.ts`, asked about the anchor. Facts collect every searched
   file, so the unit's file is collected too;
3. for a unit whose one-file project fails with `UnresolvedImport` (a
   sibling file of its fixture is missing): one project per fixture holding
   all its units, beside `anchor.ts`.

Results on the final release binary:

| Units | Load as one file | Facts collected | By stage | Load failures (one file) |
| --- | --- | --- | --- | --- |
| 14,935 | 11,657 | 11,657 (every loadable unit) | 9,733 by name, 301 by an ambiguity's anchor, 752 by position, 871 beside the anchor file | 3,278: 2,270 `UnresolvedImport`, 792 `Syntax`, 183 `Binding`, 33 `Unsupported` |

The 12 units that round five counted as `UnsupportedTarget` load failures
are loaded units whose names selected types: a refusal, now followed by the
later stages. Across all attempts there were 6,285 `not_found`, 943
`ambiguous` and 2,612 `UnsupportedTarget` refusals.

The fixture pass covers the 2,270 `UnresolvedImport` units in 1,616
fixtures. 954 fixture projects load and collect facts, covering 1,371 of
those units. A fixture project writes one file per name, so one more unit
in a loading fixture was not written and is not covered: unit 3157 of
`moduleResolutionWithExtensions.ts`, the second `/src/jquery_user_1.ts`
(review advice; recounted by `upstream_fixture_recount.mjs` with the pass's
own rule, and the sweep now records written and skipped units). 662 fixture
projects still fail to load: 618 `UnresolvedImport` (modules from outside
the fixture, such as packages and ambient paths), 35 `Binding` and 9
`Syntax`. So 13,028 of 14,935 units had their facts collected. The other
1,907 are 1,008 one-file load failures (`Syntax`, `Binding`,
`Unsupported`), 898 units of fixtures that still do not load, and the one
skipped duplicate.

No request of the staged sweep fails with "has no value-flow row", with any
other `Internal` failure, a panic or unparseable output. The sweep's first
run (`upstream2-first`) reported two `InvalidPosition` errors: the sweep's
own column computation on a file with CR line breaks, which it now splits as
the scanner does.

Round five's name-only sweep, first run on round four's binary
(`.cc/temp/v4b5/upstream/results.jsonl`), found three units that failed with
"has no value-flow row": `JSDocNullableType` (parent `Parameter`, and
`PropertyDeclaration` in `decoratorMetadata-jsdoc.ts`) twice and
`JSDocNonNullableType` (parent `Parameter`) once. They now take the erasure
rule above. On the final binary no unit fails with that message, and none
with any other `Internal` failure, a panic or unparseable output.

The inventories cover these inputs; they do not prove that no source reaches
the `Internal` failure. Over V4b-5 three forms did:
- misplaced private names (review round one; the placement sweep
  confirmed them);
- methods and accessors in destructuring targets (review round four);
- JSDoc type syntax in annotations (the upstream corpus).

Each now has its rule. A source that reaches the failure fails its request,
naming the kind and location, instead of answering. On the final binary no
request of any comparison, and no corpus root, fails with `Internal`
(below).

## Migrated tests

| Plan item | State |
| --- | --- |
| `graph.rs` `effect_admission_backfills_once_…`, `runtime_fields_and_elements_join_the_envelope_…` | deleted |
| `solve.rs` `a_store_has_one_unknown_per_receiver_reason_however_many_receivers_arrive` | kept with its envelope assertion removed (owner ruling 2): what remains pins row 13's one unknown per receiver reason, which only the graph shows, because search deduplicates unknowns by site and reason. Its text no longer mentions the envelope |
| the shapes' "no envelope" and "the facts make no effect" assertions, and the effect lists of the `solved`, `generated` and `files_work` helpers | deleted; `fingerprint` no longer prints effects |
| `deferred_forms_and_unresolved_capture_domains_retain_global_activation` | inverted by V4b-2 and V4b-4; it is now `deferred_forms_unresolved_captures_and_direct_eval_are_local`, which asserts locality at the answer |
| `a_late_global_effect…`, `indexed_admission_histories…` | replaced by V4b-1 (`a_late_prototype_store_stays_local_to_the_escaped_receiver`; `independent` `complete` in both programs) |
| the empty-root envelope tests of the five files the plan names | re-pointed by V4a2 (accessor selection), V4b-1 (heap) and V4b-2 (class initializers, spread arguments, tagged templates) |

Envelope-era names renamed: the fixture
`fixtures/value-flow/indexed-effect-admission/{scoped,global}` becomes
`indexed-replay/{without-proto-store,with-proto-store}`. Its test becomes
`indexed_histories_preserve_ordered_answers_and_replay_with_and_without_a_proto_store`;
`a_store_through_an_escaped_callbacks_parameter_admits_its_effect_at_the_store`
becomes `…_escapes_at_the_store_only`; the setter-only root test becomes
`empty_and_one_sided_read_roots_stay_complete_beside_unrelated_unknowns`; and
`no_family_moved_in_v4b_starts_the_envelope` becomes
`every_family_moved_in_v4b_leaves_unrelated_reads_complete`. The vacuous
assertion in `value_flow_tagged_templates.rs`, that any
`unsupported_semantic_form` unknown carries the deleted "deferred beyond V1"
message, is removed.

## The `source_semantics` matrix

`value_flow_located_deferrals.rs::lowered_constructs_answer_by_their_source_rows_at_every_target_and_helper_setting`
covers design rows 39 and 40. One project holds the cases:
- an object spread whose source has an own `"__proto__"` key (P42);
- object rest (P43);
- an awaited own `then` inside an async function (P42);
- a private element (P45);
- a `useDefineForClassFields` field over an inherited setter (P45);
- a JSX spread attribute (P41).

It runs at six settings: ES2015, ES2021 and ESNext, then ES2015 three more
times with a module's own `Object` (P41, P47), with `noEmitHelpers` and a
project `__rest` and `__assign` (P43), and with `importHelpers`.
`useDefineForClassFields` is `true` throughout. The shadowing declarations
are appended, so locations agree.

Each of the 13 queries lists `source_semantics`, gives the same answer at
all six settings, and matches the outcome, origins and unknowns its row
states. Origins are compared on every row, partial ones included:
- the spread is row 6's interim deferral at `...source`;
- `proto --sinks` reports the `__proto__` field of `source`: the own key
  stays a field, which then escapes at the spread. `viaProto` has no origin
  at all, which is also asserted explicitly, so `copy` does not inherit from
  `proto`;
- the rest and the `await` are rows 4 and 2 at their sites;
- the private read is its literal, `complete`;
- the defined field never reaches the inherited setter (`setterSaw`
  `complete` and empty);
- the JSX attribute is the existing three-target case.

No lowering is implemented. The matrix passed on the pre-deletion bytes too
(`vrun-dd81dc74`, before the stricter origin assertions): earlier candidates
had moved these families, so it pins their answers rather than being red.

## Shape

`solve.rs::every_deferred_family_beside_unrelated_reads_is_linear_work_and_leaves_reads_complete`
is L1 with every deferred family present. Each family has its own module:
- V4b-1's solver-side families and V4b-2's facts-side families (their
  generators);
- JSX under a project factory;
- decorated classes;
- direct `eval`;
- non-literal and literal `import()`, a namespace import, an import with
  attributes and an `export default`;
- enums, instantiated namespaces and rejected accessors;
- and, per site, an import of its own JSON module (`dataN.json`, under
  `resolveJsonModule`) with a read of it, which runs row 25 (review round
  one).

Beside them are three modules of unrelated reads. At 64, 128 and 256 the
counts are linear: escape links, inclusions, edges, worklist steps and
replays. At 64, each module's `v0` is its literal, `complete`, and `jr0`
reports only its import's row 25 deferral.

## Comparisons

**Previous candidate's requests.** `.cc/temp/v4b5/comparison.test.mjs` is
V4b-4's comparator rebound to this candidate's baseline and made strict:
every request must be byte-identical in exit status, signal, stdout and
stderr. Its family list follows the fixture rename. The requests:
- every authored value-flow fixture request (818);
- the remaining fixture families (612);
- V4a-1's generated escape shapes (1,714).

On the final (round five) debug binary all 3,144 are byte-identical
(`comparison-run7.txt`; `identical.py` 3,144 of 3,144; raw records
`differential-1794678612835.jsonl`, SHA-256 `e06f17ed…`, the same as rounds
two to four), and none fails with `Internal`. An intermediate round-two build failed this comparison: the fault
above lost three results (`comparison-run3.txt`). Rounds one and two were
identical too (`comparison-run1.txt`, `-run2.txt`, `-run4.txt`).

**The private-name family and the sweep.** `.cc/scripts-v4b5/family_compare.py`
compares the baseline and the final debug binary over two sets of programs:
- the inventory's 7,940 sweep programs;
- the 11 private-name programs of `.cc/temp/v4b5/family`: the test programs,
  the element-access forms, the getter and the setter, and reviewer-2's
  three.

Two selections are used (review round two corrected round one's description,
which claimed every binding for every program):
- **Programs with a private name** (743: every family program, and every
  sweep program whose snippet holds `#priv`) are asked `--sources` and
  `--sinks` of every binding they declare and of `anchor`. This covers each
  construct's own results. For example, `const v = [#priv]` asks about `v`,
  and the element-access program asks about `viaElement`, `viaChain`,
  `viaCall`, `stored` and `viaValid`. An expression statement such as
  `o[#priv];` binds nothing: its own result is covered by the family
  program instead.
- **The other 7,208 sweep programs** are asked `--sources` and `--sinks` of
  the unrelated `anchor` only. Under the envelope every answer of a program
  with a catch-all site was `partial`, so this selection checks that no
  other construct changed the locality of an unrelated read. It does not
  observe those constructs' own results; the 3,144 fixture requests and the
  test suites cover those.

A differing request counts as the family's only if its program contains a
private name and its stderr is unchanged. It is classed "envelope to located"
when the baseline reports the envelope's catch-all unknown and the final
answer does not.

| Requests | Byte-identical | Differing | Envelope to located | Other family differences | Unattributed | Differing programs |
| --- | --- | --- | --- | --- | --- | --- |
| 27,004 (12,588 in programs with a private name) | 24,528 | 2,476 | 2,468 | 8 | 0 | 241 |

Every differing request belongs to a program with a misplaced private
identifier; no request of the 7,208 programs without one differs. Of the
2,468 envelope-to-located requests, 2,074 become `complete`, because the
located unknown is not on their flow, and 394 stay `partial` with located
unknowns.
The 8 others are the object-literal method, getter and setter programs,
whose baseline already had a located row 31 unknown and no envelope:
- the unknown moves from the member's start (`get #g`, column 15) to its
  name (`#g`, column 19), with the member deferral's message. For the
  method, both are at column 15;
- `got` and `viaExtra` gain it, because the object now holds the unknown
  under any key (ruling 1);
- the stored and returned values keep the same results.

The raw records are `family-compare-3.jsonl` (27,004 lines, SHA-256
`38d38d4a…`; round three's binary), and the summary is
`family-compare-3.json`. On the final (round five) binary
(`.cc/scripts-v4b5/family_recheck.py`, `family-recheck-5.jsonl`,
`family-recheck-5.json`; round four's run is `family-recheck-4.*`), each of
the 27,004 requests was run again and is byte-identical to round three's
recorded answer, so the comparison with the baseline holds unchanged. None
fails with `Internal`. The run was
interrupted at its two-hour limit after 24,972 requests and resumed: the
script skips recorded requests and summarizes the whole file. Round two's
narrower run is `family-compare.jsonl`.

**The target-member family** (owner ruling 5, a second family whose
answers may differ). `family_compare.py` with `FAMILY_ONLY=1` compares the
baseline and the final debug binary over the 89 programs of
`.cc/temp/v4b5/family2`:
- eight member forms in each of the 11 target positions: the method,
  getter and setter with a computed key, and an async, a generator, a
  string-named, a private-named and an empty method;
- the reviewer's smallest program.

Each is asked `--sources` and `--sinks` of every binding it declares.

| Requests | Byte-identical | Differing | Envelope to located | Other | Exit 2 or `Internal` |
| --- | --- | --- | --- | --- | --- |
| 1,060 | 0 | 1,060 | 1,060 | 0 | 0 |

Every request of these programs had the envelope's unknown on the baseline,
so every one differs, from the project-wide unknown to a located answer.
Records: `family2-compare.jsonl`, summary `family2-compare.json`.

**The upstream units, baseline against final** (`upstream_compare.py`, over
round five's name-only sweep, `upstream_sweep.mjs`; both release binaries
swept the 14,935 units in the same directory, since answers name the
project's absolute path):

| Units | Identical (every attempt's exit status, stdout and stderr) | Differing |
| --- | --- | --- |
| 14,935 | 14,927 | 8 |

Every differing unit had the envelope's unknown on the baseline, and each
belongs to a family this candidate moved:
- five misplaced private names: `privateNameBadDeclaration.ts`,
  `privateNameEnum.ts`, `privateNameInInExpression.ts`,
  `privateNameInObjectLiteral-1.ts`, and `objectLiteralErrors.ts` (its
  `#z: 3` member);
- three JSDoc annotations: `decoratorMetadata-jsdoc.ts`,
  `parseInvalidNonNullableTypes.ts` and `parseInvalidNullableTypes.ts`.

No upstream unit holds a member in a destructuring target. Records:
`upstream-baseline-results.jsonl` and `upstream-final-results.jsonl`;
comparison `upstream-compare.txt`.

## Corpus diagnostic

The six frozen C-V0 roots ran one at a time
(`.cc/temp/perf-investigation/profile-run.sh` at 600,000 ms, 14,000 MiB,
sampling 0; answer copies summarized, hashed and deleted).

**Final binary** (round five, `corpus-runs-round5.sh`,
`corpus-diagnostic-round5.txt`): the six roots on the final release binary
only. The load average, logged after each run, was 3.4–4.4 (one minute):

| Root | Load after (1, 5, 15 min) | Wall (s) | Peak (bytes) | Answer, against the baseline |
| --- | --- | --- | --- | --- |
| observe-target | 4.38 8.97 11.13 | 102.3 | 10,206,912,512 | identical |
| gateway-returns | 3.44 7.34 10.25 | 94.9 | 10,190,401,536 | identical |
| predicate-mode | 3.45 6.35 9.56 | 94.9 | 10,175,844,352 | identical |
| factory-deps | 3.39 5.54 8.90 | 95.0 | 10,219,651,072 | identical |
| class-returns | 3.91 5.13 8.39 | 92.9 | 10,196,783,104 | identical |
| module-const | 3.81 4.81 7.92 | 94.3 | 10,201,481,216 | identical |

Round four's run of its binary (`corpus-diagnostic-round4.txt`) took
96–115 s, also identical.
No run fails with `Internal`, and no stderr line goes beyond the time
statistics. Round three's paired timing below compares a binary with the
baseline under the same load.

**Round three's binary, paired with the baseline** (round three,
`corpus-runs-round3.sh`, `corpus-diagnostic-round3.txt`). For each root the
baseline release binary and then the final one ran back to back, so both
saw the same machine load. The load average before each run is logged.
Other sessions kept the machine busy, so no run was on a quiet machine:

| Root | Load before (baseline / final) | Wall baseline (s) | Wall final (s) | Peak baseline (bytes) | Peak final (bytes) | Peak change (bytes) | Instructions retired, final vs baseline | Involuntary switches (baseline / final) | Answer |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| observe-target | 3.78 / 4.54 | 149.1 | 201.4 | 10,253,340,672 | 10,205,433,856 | −47,906,816 | +5.83% | 269,109 / 410,221 | identical |
| gateway-returns | 5.21 / 4.21 | 143.6 | 144.2 | 10,232,442,880 | 10,230,960,128 | −1,482,752 | +1.37% | 181,593 / 192,744 | identical |
| predicate-mode | 3.19 / 3.19 | 144.0 | 136.9 | 10,230,968,320 | 10,225,025,024 | −5,943,296 | −0.10% | 170,074 / 148,875 | identical |
| factory-deps | 3.96 / 4.04 | 129.3 | 135.3 | 10,219,438,080 | 10,205,515,776 | −13,922,304 | +1.30% | 119,818 / 147,115 | identical |
| class-returns | 4.78 / 3.94 | 126.1 | 118.1 | 10,226,364,416 | 10,229,329,920 | +2,965,504 | −0.90% | 113,455 / 103,748 | identical |
| module-const | 3.98 / 3.33 | 123.8 | 119.7 | 10,233,860,096 | 10,211,819,520 | −22,040,576 | −0.61% | 120,046 / 97,198 | identical |

"Identical" means the same stdout SHA-256 and exit status. Outcomes, result
counts and unknowns, the same in every run of every round:

| Root | Exit | Outcome | Results | Unknowns |
| --- | --- | --- | --- | --- |
| observe-target | 0 | complete | 3 | 0 |
| gateway-returns | 0 | complete | 10 | 0 |
| predicate-mode | 1 | partial | 0 | 1 `external_code`: "call may enter external or deferred runtime code; …" |
| factory-deps | 0 | complete | 7 | 0 |
| class-returns | 1 | partial | 34 | 220: 217 `external_code` (119 "call may enter external or deferred runtime code; …", 76 "property lookup may reach external code: …", 22 "property read of an external value may enter external code; …") and 3 `unsupported_semantic_form` (row 4: "destructuring is deferred: …") |
| module-const | 1 | partial | 33 | 220, as class-returns |

No stderr line beyond the time statistics.

**Wall time.** In the pairs the final binary is faster on three roots and
slower on three. Five differ by under 8 s; observe-target's final run took
52 s longer, with 1.5 times the involuntary context switches and 5.8% more
instructions. Retired instructions of the other five are within ±1.4%.
Earlier series:
- round one, on a quiet machine: the baseline took 91–95 s per root, and
  the round-one binary 92–95 s;
- round two, under a load average near 4: the round-two binary took
  116–138 s, its instructions within 1.2% of the quiet baseline's, and
  back-to-back pairs on two roots slowed both binaries alike
  (`corpus-diagnostic-round2.txt`, `corpus-ab.txt`, `corpus-ab-2.txt`).

The only quiet comparison is round one's, of the round-one binary (the
baseline 91–95 s). The final binary took 93–102 s at a load near 4. Neither
that nor round three's paired runs show a consistent cost, but neither can
rule out a cost smaller than the load's noise.

**Footprint saved: none measurable.** In round three's pairs, the final
binary's peak is lower than the baseline's on five roots, by 1.5 to 48 MB,
and 3 MB higher on one. Round one's quiet series differed by −19 to +28 MB.
The envelope's vectors stayed empty while no effect existed. Its remaining
live costs were one id per boundary in `global_candidates`, one `is_empty`
test per guarded operation and one `enveloped` test per searched node, all
small beside the roughly 10 GB the loaded corpus and escape linking take.
This is a diagnostic, not a measurement against the 30 s and 2 GiB limits,
and it makes no claim about them.

## Receipts

Binaries:
- baseline: debug `e96883a10225b0463418d07494a2da8f03a16c2c8e8480c549003d2bc919f6d3`,
  release `be9276a670d004a9366770732eda7dd7127f22e91b270da812ed14a4cd704b15`.
  These are V4b-4's final binaries. The pre-change input manifest
  (`.cc/temp/v4b5/baseline-inputs.sha256`, 413 inputs, SHA-256
  `9ca40625e92c118e05614909b33e8b8b1e2f7b4ab08571913331e5fd110c0044`) is
  byte-identical to V4b-4's `final-inputs.sha256`, and `target/` held those
  binaries. The pre-change `src` is at `.cc/temp/v4b5/pre-src`.
- round one: debug `469b0695…` (`round1-tsparse`) and release `d5d97e2d…`,
  manifest SHA-256 `869e1d81…`.
- round two: debug `9dcb7d00…` (`round2-tsparse`) and release `986f8d14…`,
  manifest SHA-256 `daa79ada…`.
- round three: debug `a8ec7cc5…` (`round3-tsparse`) and release
  `3f3fca64…` (`round3-release-tsparse`), manifest SHA-256 `a6f43f8b…`.
- round four: debug `75917e20…` (`round4-tsparse`) and release
  `d2e97189…` (`round4-release-tsparse`), manifest SHA-256 `d3811f1d…`.
- final (round five): debug
  `3c5bb1d24901a204018e0211e86a2c24c9ee14fd5253c03488c8d76dd6855a87`,
  release `5d4928fdf3cb7854de7c981e3a2942c20c8d5db4be8b8f4423ef450ac5c58a2d`
  (`storage-benchmark-build`, `vrun-efc2b579`). Their manifest
  `final-inputs-round5.sha256` (413 inputs) has SHA-256
  `91023455813da05c0f1875ddfa19ed099e3860c0f9d1bc3d6f56c58cd9c8502a`, and
  the tree still matches it. It differs from the baseline in
  `cli/registry.rs`, `syntax.rs`, and the `facts.rs`, `graph.rs`,
  `search.rs` and `solve.rs` of `value_flow`.
- traced builds (inventory only, not shipped, round two's code):
  `trace-tsparse` and `trace-control-tsparse`.

Red runs:
- the catch-all test on the pre-deletion bytes with the test control:
  `.cc/temp/v4b5/red-catch-all.txt`;
- reviewer-1's round-one `for … of` program, and the round-one binary's
  answers to the two object-literal private programs (above);
- round three's written-targets cases with the assignment loop disabled:
  `.cc/temp/v4b5/red-written-targets.txt` (the generic deferral they tested
  is gone);
- `cli_registry.rs` after its assertion named ruling 4's sentence and
  before the help text did: `vrun-05a8212f`;
- round five: reviewer-2's smallest target-member program
  (`probes/target-member`) and a JSDoc-annotated parameter
  (`probes/jsdoc-type`) fail with exit 2, `Internal`, on round four's binary,
  and answer `complete` on the final one; the upstream sweep of round four's
  binary (`.cc/temp/v4b5/upstream/results.jsonl`) found the three JSDoc
  units;
- reviewer-2's round-two element-access program on `round2-tsparse`
  (above);
- `cli_registry.rs` after its assertion changed and before the help text
  did: `vrun-7d29526a`;
- the strict comparison of an intermediate round-two build:
  `comparison-run3.txt`.

Green runs on the final bytes:
- format `vrun-1f053861`;
- lint, the hash-iteration guard included: `vrun-d2878c31`;
- `src/lib.rs`, every scaling shape and the `Internal` test included:
  `vrun-4ba20c41`;
- the 36 `tests/value_flow_*.rs` roots other than `value_flow_cli.rs`, the
  new target-member and JSDoc tests included: `vrun-09dcaf43`;
- `value_flow_cli.rs`, alone: `vrun-c796eeb5`;
- `cli_registry.rs`: `vrun-913e311b`;
- harness, `tools/value-flow-oracle.test.mjs` and
  `tools/value-flow-scoped-boundaries.test.mjs` (32 tests): `vrun-50c27436`.

Earlier rounds' green runs are in their reports: round one `vrun-cb85bc27`,
`vrun-c0b777ce`, `vrun-b25558ba`, `vrun-49e1dc6b`, `vrun-a9841192` and
`vrun-59ab1cd6`; round two `vrun-31909a4c`, `vrun-41a397e7`,
`vrun-2bf4f4e2`, `vrun-02960afb`, `vrun-8427588a`, `vrun-217256b9` and
`vrun-1e7dcc04`; round three `vrun-ea4a0f9e`, `vrun-903b177b`,
`vrun-a4ee5001`, `vrun-e7496418`, `vrun-dbe75cc6`, `vrun-a3aab962` and
`vrun-34854896`; round four `vrun-96481938`, `vrun-21690661`,
`vrun-67c58db3`, `vrun-180a9819`, `vrun-c6c2a2f3`, `vrun-5fffcf68` and
`vrun-87073c8c`.

## Documents

- `docs/value-flow.md`, the `--value-flow` help text (regenerated into
  `docs/cli-reference.md`), `COMMANDS.md`, `SHARED_AGENTS_BLOCK.md` and
  `plugins/tsparse/skills/tsparse/SKILL.md` no longer describe an envelope.
  The one remaining mention in `docs/value-flow.md` is the V4b-5 paragraph
  that records the deletion. That paragraph and the help text now state
  ruling 4's `Internal` failure for syntax without a row, the private-name
  rows (including an element access's key), ruling 5's target-member row and
  the JSDoc annotation erasure. `COMMANDS.md`,
  `SHARED_AGENTS_BLOCK.md` and the skill never described the generic
  deferral or these rows, so they needed no change in rounds two to five.
- `plugins/codex/tsparse` was regenerated with the pre-commit hook's command
  (`skill-sync plugin --from plugins/tsparse --to plugins/codex/tsparse
  --override`, owner ruling 3), not edited by hand, and not staged. Against
  a copy taken before, only the two envelope sentences of its `SKILL.md`
  changed. It was regenerated again in round four, with no difference.
  Neither `SKILL.md` mentions an effect envelope.
