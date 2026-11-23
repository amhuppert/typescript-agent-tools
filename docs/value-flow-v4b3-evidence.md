# Value flow V4b-3: JSX as its factory call (2026-11-12)

V4b-3 is the JSX candidate of
[V4b](flow-plan.md#v4b-located-deferrals-and-removal-of-the-envelope): design
section 5 row 1 of the [uncertainty design](value-flow-uncertainty-design.md)
and the Part V JSX row of [flow-design.md](flow-design.md). Every JSX element,
fragment, attribute and intrinsic tag name stops being a project-wide effect;
each element is the call TypeScript's JSX transform emits for its file. It is
uncommitted. Decorators, direct `eval`, `import()` of a module in the universe,
non-literal `import()` and the envelope are unchanged.

## Ported owners

| Decision | Owner | TypeScript 7.0.2 function |
| --- | --- | --- |
| Whether a file's JSX is lowered | `program::jsx::JsxEmit::transform_enabled` | `CompilerOptions.GetJSXTransformEnabled` |
| Classic or automatic, per file, and the base | `program::jsx::implicit_import_base` | `ast.GetJSXImplicitImportBase` |
| The runtime module | `program::jsx::runtime_import` | `ast.GetJSXRuntimeImport` |
| The runtime the program loads | `program::jsx::implicit_runtime_import` (the loader's former `jsx_runtime` routes here) | the file loader's synthetic import (`fileloader.go`) |
| The classic factory | `program::jsx::factory_entity` | checker `getJsxFactoryEntity`, `getJsxNamespace`, `getLocalJsxNamespace` |
| What an entity's head means in the emit | `program::jsx::Entity::head_kind` | `createReactNamespace` (the head printed as written: an identifier, `this`, `super.…`, a bare `super` callee, `new.target…`, `import.meta…`, `null`/`true`/`false`; a bare `eval`, `import` or `return` callee, unmodelled; any other reserved word, bounded by its operands) |
| A fragment's tag | `program::jsx::fragment_factory_entity` | checker `getJsxFragmentFactoryEntity` |
| Entity names in options and pragmas | `program::jsx::parse_isolated_entity_name` | `parser.ParseIsolatedEntityName` |
| `@jsx`, `@jsxFrag`, `@jsxImportSource`, `@jsxRuntime` | `pragmas::jsx_pragmas` | `extractPragmas`'s multi-line scan (a bare `@` skipped, a named `@` consuming its line, arguments ending only at space, tab, CR or LF, names lowercased by Go's simple mapping, `pragmas::go_lowercase`) |
| Intrinsic tag names, for the call and for binding | `program::jsx::intrinsic_name` (the collector's copy now calls it) | `scanner.IsIntrinsicJsxName` |
| An attribute that is the prototype setter | `program::jsx::Part::Prototype`, via `syntax::is_proto_setter_name` (shared with `is_proto_setter`) | `transformJsxAttributeToObjectLiteralElement`, `getAttributeName`, `IsProtoSetter` |
| The call of each element | `program::jsx::element_call` | `jsx.go`: `visitJsxElement`, `visitJsxSelfClosingElement`, `visitJsxFragment`, `visitJsxOpeningLikeElementJSX`, `visitJsxOpeningLikeElementOrFragmentJSX`, `visitJsxOpeningFragmentJSX`, `visitJsxOpeningLikeElementCreateElement`, `visitJsxOpeningFragmentCreateElement`, `shouldUseCreateElement`, `hasKeyAfterPropsSpread`, `getTagName`, `transformJsxAttributesToProps`, `transformJsxSpreadAttributesToProps`, `hasProto`, `getAttributeName`, `transformJsxAttributeInitializer`, `convertJsxChildrenToChildrenPropAssignment`, `transformJsxChildToExpression`, `getJsxFactoryCalleePrimitive`; `scanner.IsIntrinsicJsxName`, `ast.GetSemanticJsxChildren`, the emptiness of `fixupWhitespaceAndDecodeEntities` |
| Which JSX syntax the element row consumes | `program::jsx::consumed`, `program::jsx::operands` (transform off) | — |

The names the emit reads are resolved once at link time by
`binding::jsx_names` through the resolver the source forms use: the classic
factory's and fragment factory's head identifiers at each element's lexical
scope (`Resolver::synthesized_value`, a value lookup as a reference's), and
`jsx`, `jsxs`, `jsxDEV`, `Fragment` and the base's `createElement` as named
imports (`Resolver::synthesized_import`, as `try_alias`'s `Import` kind). Only
an identifier head is looked up; the runtime module is the synthetic request's
`RequestTarget`, matched exhaustively (a script or unresolved request is
external). The
collector records each opening element's and fragment's scope
(`jsx_scopes`). The base that the `createElement` fallback imports is not a
program request in TypeScript, so the loader resolves it without adding a file
and settles it like `program_only` (`jsx::Base`); a resolution stopped at this
tool's limit stays that failure until an element needs it.

Facts lower each element to one `Call` (`Facts::file`, the JSX row): the
classic factory is read by its head then member loads (a method call on
`React`/`R`), the runtime by its import; the tag, a props object (one
`object_literal` origin per element at its attributes, else at the opening
element or fragment; `null` with classic placement and no attributes), the
key, the children, and `jsxDEV`'s static-children boolean, source-location
object and `this`. A head that is `this` reads the element's `this`;
`super.h` reads `h` from the home's base with that receiver, and a bare
`super` callee makes the element `super(…)`, registered as the base
construction once its call is collected (one `super_value!` macro with the
`super` row, given the call's value slot); `new.target` and `import.meta`
read as their meta-properties do (rows 21 and 22, macros shared with that
row); `null`, `true` or `false` is the literal; an `arguments` head is the
enclosing function's arguments object, as the identifier is (row 20, one
`arguments_value!` macro with the identifier path, from the binder's implicit
`arguments` resolution). A bare `eval`, bare `import` or `return` callee emits
a direct eval (decided by spelling, `syntax::spells_direct_eval`, which the
source call row shares), a dynamic `import(…)` whatever the tag, or a
`return` of the last argument. Value flow does not yet treat these locally,
so by owner ruling `451c350d` such an element keeps the project-wide
`unsupported_semantic_form` effect every JSX element had before this
candidate (the catch-all's message, at the element); its sub-expressions keep
their own rows. ac-1's "no JSX element creates a project-wide effect" excludes
these three factories, and V4b's last candidate moves them with rows 18 and
19. Every other reserved-word head, and a bare `super`, `import` or
`return` passed as a tag, is a deferral at the element into which its operands
escape (row 31): in strict code its emit is either not JavaScript or one of
`delete`, `do`, `else`, `if`, `new`, `throw`, `typeof`, `void` or `while`
applied to the arguments' comma expression, whose effect those operands
bound (`new` constructs an operand that escapes there, `throw` reaches a
`catch` binding that is its own unknown, the rest yield primitives or
nothing). A `__proto__` attribute sets the props object's
prototype links (row 15). An intrinsic tag is a `computed` string with its exact key
(row 38). A spread attribute takes row 6's interim object spread (one
`object_spread!` macro with object literals); an object-literal spread is
flattened into the props object. A name with no examined declaration is an
external read at the element, so its call is external there. With the
transform off the element is an external construct: its operands escape at
the element, whose value is the unknown there.

The `this` row and the development argument share `this_value!`. `jsx_dev`
left `config::Options` (the owner reads `jsx_emit`). One behavior change in
loading: an empty `jsxImportSource` no longer counts as set, as in
`GetJSXImplicitImportBase`.

## Emit evidence

The pinned `tsc` emit for every state is in `.cc/temp/v4b3/emit/`:
`h(Panel, { data: rows })`, `h("div", { id: "x", "data-x": 1, "a:b": "c",
flag: true })`, `h(Frag, null, rows)`, `R.createElement(R.Fragment, null, 1)`,
`_jsx(Panel, {}, "k")`, `_jsxs(Panel, { children: [rows, rows] })`,
`_createElement(Panel, { ...rows, key: "k", data: rows }, "text ", rows, " ",
...rows)` (also for `{...{ x: 1, ...rows }} key="k"`), `_jsxDEV(Panel, { data:
rows }, void 0, false, { fileName, lineNumber, columnNumber }, this)`, and JSX
kept as written under `preserve` (`.jsx`) and `react-native`. The `@jsx`
pragma wins over options, an invalid `@jsx` or `jsxFactory` falls back
(`React.createElement` for an invalid option), and a program whose only JSX
is fragments still uses the configured factory. TypeScript then elides an
import used only by such a fragment's factory (`import { Frag }` without `h`),
so that emit throws; value flow reads the factory lexically as the source
names it. Factory heads are printed as written: `jsxFactory: "this.h"` emits
`this.h(Panel, { data: rows })`, `@jsx super.h` emits `super.h(…)`, and
`jsxFragmentFactory: "null"` emits `h(null, null, kid)`. `<div
__proto__={proto} />` emits `h("div", { __proto__: proto })`. In
`.cc/temp/v4b3/emit/prag/`, `/** @ @jsx h */` selects `h`, `/** x@y @jsx h */`
leaves `jsxFactory`, and an `@jsxImportSource` argument followed by U+2028
keeps that character (`"preact\u2028/jsx-runtime"`), which corrected the
existing `pragmas` unit test's `"preact"`. In `.cc/temp/v4b3/emit/heads2/`,
`/** @jsxİmportSource rt */` imports `rt/jsx-runtime` (Go lowercases U+0130
to `i`), `@jsx super` emits `return super("div", { data: payload })`,
`jsxFactory: "new.target.h"` emits `new.target.h(Panel, { data: rows })`, and
`jsxFragmentFactory: "import.meta"` emits `h(import.meta, null, kid)`. In
`.cc/temp/v4b3/emit/heads3/`, `jsxFragmentFactory: "arguments"` emits
`h(arguments, null)`, `jsxFactory: "eval"` emits `eval(Code, null)`,
`"import"` emits `await import(P, { data: 1 })` and `"return"` emits
`return(Panel, { data: 1 });`.

## Oracle

`tools/value-flow-oracle.mjs` now accepts `.tsx` sources and runtime files in
one package under `node_modules`, and hashes nested fixture files. Seven new
fixtures run the pinned emit under Node: `jsx-classic-factory`,
`jsx-classic-namespace` (with `@jsx` and `@jsxImportSource` pragma files),
`jsx-automatic` (key, `jsxs`, fragment, the `createElement` fallback, and a
`@jsxRuntime classic` + `@jsx h` file), `jsx-import-source-option` (TS5089,
emitted anyway), `jsx-dev`, `jsx-external`, and `jsx-factory-heads`
(`jsxFactory: "this.h"`, an `@jsx super.h` file, a `__proto__` attribute and a
`/** @ @jsx h */` file, and, after the second review, `@jsx super`,
`@jsx new.target.h`, `@jsxFrag import.meta` and `@jsxİmportSource projrt`
files). 43 slots, 39 observed tags: 38 by origin, 1 by the declared unknown at
the external element; the new test
in `tools/value-flow-oracle.test.mjs` asserts these counts. Pragma files hold
no tagged origin or observation, because the recorder import the oracle
inserts as line 1 would move the pragma out of the leading comments.

## Changed answers

Design section 9 lists no JSX test, and no existing test or fixture held JSX:
every `tests/value_flow_*.rs` root passes unchanged.

Baseline binaries are the unmodified bytes (409 inputs bound by
`.cc/temp/v4b3/baseline-inputs.sha256`, SHA-256 `66db913e…4c0f`): debug
`fff1301f…478d`, release `202e29ae…d680`. `.cc/temp/v4b3/comparison.test.mjs`
is V4b-2's comparator rebound to them (families 30 → 37 for the new
fixtures); changed debug `a158c8c7…`, raw log
`differential-1794550795433.jsonl` (the earlier rounds' logs classify
identically). Of 3,144 requests, the 3,064 that V4b-2
compared are byte-identical (so the shared `super`, `this`, `new.target` and
`import.meta` macros change no answer). The 80 others are the new `jsx-*`
families: `.cc/temp/v4b3/classify.py` tags 79 `partial` → `complete` (42 gain the results
of an entered project factory or runtime, P35, P36, P40) and 1 that stays
`partial` with its unknown moved to the external element. None loses a result
or goes `complete` → `partial`.

`.cc/scripts-v4b3/extra_compare.py` runs 52 probe requests for what the
fixtures cannot execute (transform off under unset, `preserve` and
`react-native`; a `node_modules` runtime with a callback attribute and a
nested element; every JSX syntax form; a spread attribute at ES2015, ES2021
and ESNext), each with the unrelated read in both directions
(`extra-differential.jsonl`). All 52 differ from the baseline, by row 1: 35
`partial` → `complete`, and 17 stay `partial` with only the element's own
unknown (transform off, external runtime) or row 6's deferral at a spread
attribute. None loses a result or goes `complete` → `partial`.

Every change is in a program with JSX and has row 1's direction: narrower
(the envelope's unknowns are gone, a project factory's parameters gain the
element's arguments) or moved (the element's own unknown). No answer stays
`complete` while losing an origin or destination.

## Tests and shape

`tests/value_flow_located_deferrals.rs`: 68 cases, 17 new, each for its states
in both directions beside the unrelated read: a project `jsxFactory` with
fragments through `jsxFragmentFactory`, flattened spreads and an intrinsic
tag (P35); `reactNamespace` with distinct `R.Fragment` and `React.Fragment`
and an `@jsx` file (P40); `react-jsx` with a project import source, key,
`jsxs`, fragment and the `createElement` fallback (P36, P40); `@jsxRuntime
classic` with `@jsx h` under `react-jsx`; `@jsxImportSource` and the
`jsxImportSource` option under `react`; `react-jsxdev`; a `node_modules`
runtime; the transform off (unset, `preserve`, `react-native`); and a spread
attribute with the same answer at ES2015, ES2021 and ESNext, listing
`source_semantics`. The first review added four: a `__proto__` attribute
setting the props object's prototype; `@ @jsx h` selecting `h` beside `x@y
@jsx h` leaving `jsxFactory`; factory heads `this.h` (the method receives the
props and its `this` is the instance), `super.h`, a `null` fragment factory and
`new.h` (a deferral at the element); and the receivers the emit passes (`this`
in `R.createElement` is `R`, `jsxDEV`'s `self` in a method is the instance).
The second review added two: `@jsxİmportSource` selecting the automatic
runtime over a configured `h`; and a bare `super` factory (as an `@jsx` pragma
in a constructor's `return`, and as `jsxFactory` in a statement) calling the
base constructor, with the construction keeping its instance, `new.target.h`
reaching the constructed class's static `h`, and an `import.meta` fragment
factory whose project factory still receives the child (its tag is the host
value). The third review added two: an `arguments` fragment factory, whose
function's arguments escape at the fragment (the sink's parameter and its
`--sinks` report exactly that deferral, the `h` call of what it holds is
external); and, as the fourth review's ruling replaced, a case asserting that
an `eval`, `import` or `return` factory keeps the project-wide effect at its
element (an unrelated read is `partial` with that unknown, in both
directions). With the pre-change tree swapped in (`.cc/temp/v4b3/pre-src`,
restored and checked by `diff`), the 16 JSX cases that change behavior fail
at their own JSX assertion (`vrun-632c9af1`, taken with the round-3 failure
case, which also failed there); the effect case asserts behavior the
pre-change code already had, so it passes there by design. An exported runtime
function no element calls is still entered by external code, so "receives
nothing" is asserted as no origin and no unknown from the app.

Unit tests: `program::jsx` (entity parsing; every option and pragma state) and
`pragmas` (`@jsx`, `@jsxFrag`, a bare `@`, a named `@token`, a tab separator,
U+2028 inside an argument, U+0130 in a name).

`solve.rs` shape
`jsx_elements_beside_unrelated_reads_are_linear_work_and_leave_reads_complete`
(L13 with L5's JSX): `size` elements under a project classic factory
(`@jsxRuntime classic`, `@jsx h`) and `size` under an external automatic
runtime, each with two attributes and two children, beside `size` reads. The
facts make no effect and solving never enters the envelope. At 64/128/256:
escape links 2,180/4,356/8,708, inclusions 4,829/9,629/19,229, edges
4,819/9,619/19,219, steps 8,884/17,716/35,380, replays 256/512/1,024. Its
answer at 64: `v0` is the literal, `complete`; the factory's `props` holds the
64 props objects and the 64 `null`s of the `<span />` children, `complete`.

## Corpus diagnostic

The six frozen roots ran one after another on release `5294c7c7…2d74`, the
final bytes (built by `storage-benchmark-build`, `vrun-f5c2dfff`), through
`.cc/temp/perf-investigation/profile-run.sh` (600000 ms, 9400 MiB, no
sampling), on a desktop in use (`.cc/temp/v4b3/corpus-runs.sh`, log
`corpus-diagnostic.txt`). These are diagnostics; they make no claim about the
30 s or 2 GiB limits. Every root exits 1 (`partial`), stderr holds only the
time statistics, and the answer copies were deleted after summary.

| Root | Wall | Peak footprint | Results (V4b-2) | `external_code` | `unsupported_semantic_form` |
| --- | --- | --- | --- | --- | --- |
| `observe-target` | 84.8 s | 7,813,185,536 B | 3 (3) | 713,180 | 24,434 |
| `gateway-returns` | 78.8 s | 7,810,416,640 B | 10 (10) | 713,180 | 24,434 |
| `predicate-mode` | 88.2 s | 7,795,384,320 B | 0 (0) | 713,180 | 24,434 |
| `factory-deps` | 80.4 s | 7,777,619,968 B | 7 (7) | 713,180 | 24,434 |
| `class-returns` | 86.6 s | 7,778,828,288 B | 33 (33) | 713,180 | 24,434 |
| `module-const` | 81.1 s | 7,798,964,224 B | 32 (32) | 713,180 | 24,434 |

Decorators, `import()` and the module forms keep the envelope active on the
corpus, so every root still reports every effect and boundary, and the
result counts equal V4b-2's. Total unknowns fall from 860,033 to 737,614. Each
root's pathless digest equals every earlier round's (`corpus-diagnostic-round0.txt`
on release `2d5618b4…58f5`, `corpus-diagnostic-round1.txt` on `98d44b64…818e`,
`corpus-diagnostic-round2.txt` on `7c4058fa…74ef`, `corpus-diagnostic-round3.txt`
on `3f975e0f…3a91`): no review's fixes change a
corpus answer, so the trace below, taken on `98d44b64…818e`, holds for the
final bytes. The wall times lie within the spread earlier rounds recorded for
the same answers on this desktop (72–110 s when lightly loaded; up to 510 s in
round 2 under heavy load).

`.cc/temp/v4b3/corpus-trace.sh` reran `observe-target` on the baseline and
changed release binaries and classified each unknown by the source text at its
location (`summarize-sites.py`: a JSX element or fragment, text starting with
`<`; an opening or closing tag name; other `.tsx` text; other files;
`corpus-trace.txt`), and listed every "an object escapes here" site of each
(`escape-sites-baseline.tsv`, `escape-sites-changed.tsv`, gained sites in
`escape-sites-gained.tsv`). The baseline reproduces V4b-2's 860,033 unknowns, so every
difference is this candidate's. `observe-target` by message, V4b-2 → V4b-3:

| Message | Before | After | Row 1 |
| --- | --- | --- | --- |
| runtime form … deferred (catch-all) | 125,293 | 281 | the 36,896 JSX element and fragment sites, 88,115 other `.tsx` sites (attributes, expression containers, text) and 1 opening-tag site are no longer effects; the 281 left (253 in `.tsx` files) are the namespace imports (30) and `export =` or `export default` expressions (251) V4b-2 counted |
| runtime identifier has no examined lexical value | 21,090 | 7,456 | the 7,197 opening and 6,437 closing tag names (13,634): intrinsic tags are strings, and closing tags are not evaluated |
| binding has no examined runtime definition | 179,699 | 179,197 | the 502 closing-tag names that read an unexamined binding are not evaluated; the 653 opening-tag reads of components remain |
| the JSX factory or runtime the element calls has no examined value | 0 | 16,085 | one at each element whose runtime (`react/jsx-runtime`, declared outside the project) the corpus reaches: an external read of `jsx`/`jsxs`, which makes the element's call external there (the call's own boundary is the same unknown, so the call count does not change) |
| an object escapes here (unsupported) | 22,912 | 23,556 | +644 sites, none lost; every gained site is a JSX spread attribute (`{...defaultProps}`, `{...props}`, `{...(open === undefined ? {} : { open })}`): row 6's interim deferral at the attribute, into which an operand that may hold a project object escapes, reported with the envelope's object-escape message at that site (the tie V4b-2 recorded for its deferral sites). Of the corpus's 886 spread attributes, these 644 are the ones `observe-target` reaches with an object operand; props objects, children arrays and callbacks passed to elements add no such site |
| call may enter external or deferred runtime code | 503,739 | 503,739 | unchanged |

Every other message has the same count.

## Found outside this candidate

A non-instantiated `namespace` in a `.ts` file (`export namespace JSX { export
type … }`) reaches the catch-all and starts the envelope, on the baseline and
here alike; the plan's status entry lists it with the remaining producers.

## Receipts

- Red: `vrun-f701da9a` on the final test file: 16 of the 17 JSX cases fail on
  the pre-change module, each at its own JSX assertion; the 17th, the
  project-wide effect of an `eval`, `import` or `return` factory, asserts what
  the pre-change code already did and passes there. Earlier rounds'
  `vrun-632c9af1` (17), `vrun-6cc9e8cd` (15), `vrun-f01eaf66` (13) and
  `vrun-5c77a90a` (9); first red before any production edit `vrun-bffe8b30`
  and `vrun-aad7e1ba`.
- Final code (the bytes of `.cc/temp/v4b3/post-src`, checked by `diff` after
  the red swap): the 36 non-CLI `tests/value_flow_*.rs` roots, the 68 cases of
  `tests/value_flow_located_deferrals.rs` included, `vrun-83b92ed2`;
  `tests/value_flow_cli.rs` alone `vrun-5a470504`; `src/lib.rs` (owner and
  pragma units, the shapes, the watch scaling tests) `vrun-64d209c2`; harness
  `tools/value-flow-oracle.test.mjs` and
  `tools/value-flow-scoped-boundaries.test.mjs`, 32 passed, `vrun-ba205b2e`;
  lint with the hash-iteration guard `vrun-84b138b4`; format `vrun-cabba98e`.
  `tests/cli_registry.rs` passed on the first round's help text
  (`vrun-d5ed73f6`), which later rounds do not change.
- Comparison: changed debug `a158c8c7…`, raw log
  `differential-1794550795433.jsonl`, classified as the previous rounds'.
- The corpus's release binary (`5294c7c7…2d74`, `storage-benchmark-build`
  `vrun-f5c2dfff`) is built from the final bytes.
- Help text (`src/cli/registry.rs`, regenerated into `docs/cli-reference.md`),
  `docs/value-flow.md`, `plugins/tsparse/skills/tsparse/SKILL.md` (plugin
  0.1.22, Codex package regenerated with `skill-sync`) and
  `SHARED_AGENTS_BLOCK.md` state the JSX row.
