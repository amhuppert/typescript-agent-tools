---
name: tsparse
description: Navigate, query, and edit TypeScript and TSX code with the
  `tsparse` CLI. Use when working in a TypeScript project (.ts, .tsx, .mts,
  .cts, tsconfig.json, and ES module or single-`module.exports` JavaScript under
  allowJs) to list declarations in a file (`--outline`) or the describe/it/test
  tree of a test file (`--test-outline`), read a declaration's exact source or
  selected spans (`--show`) or several in order (`--show-batch`), find where an
  imported or used name is declared (`--definition`), find symbol or member
  references and call sites across a project (`--references`), inspect types
  (`--type`), list the object literals that construct a type and the properties
  each lacks (`--constructs`), compare call paths (`--call-paths`), trace
  runtime value sources or sinks (`--value-flow`), edit bodies, statements,
  imports, members and declarations or rename symbols (`--replace-body`,
  `--insert-after`, `--edit-batch`, `--apply`), or check TypeScript 7 syntax
  (`--check`).
---

# Working on TypeScript Projects with `tsparse`

Use `tsparse` instead of text search or whole-file reads whenever the question or edit targets TypeScript declarations, symbols, members, or types. A text search cannot distinguish a symbol from its spelling, follow import/export aliases, separate shadowed bindings, or resolve receiver types on member accesses; reading an entire file wastes context when you only need its declaration catalog or one function's implementation.

Assume `tsparse` is on `PATH`; it builds and runs on macOS and Linux only. For any flag scope or failure code not covered below, run `tsparse --OP --help` (for example, `tsparse --edit-batch --help` or `tsparse --apply --help`), which prints the operation's exact contract in a few milliseconds without reading files or starting a service.

## Choose the Operation

| Goal | Command | Why `tsparse` instead of text search / raw file reads |
| --- | --- | --- |
| Map what a file declares | `tsparse --outline src/host.ts` | Lists every declaration's `LINE:COLUMN`, kind, and one-line signature indented by containment without reading the full file. |
| Map a test file's suites, tests, and hooks | `tsparse --test-outline src/host.test.ts` | Lists every `describe`/`it`/`test` call and hook at every level as `LINE:COLUMN call name` (`it.each() "adds %i"`); `--outline` lists a test only as its callback (`function it("…") callback`), and by default only two levels deep. |
| Read one declaration's source | `tsparse --show --name RunHost.run src/host.ts` | Prints only that declaration with original line numbers; overloads and shadowed locals stay separate candidates instead of guessing. |
| Read several declarations across files | `tsparse --show-batch reads.json` | Keeps numbered excerpts and diagnostics together in order, even when a selection fails. |
| Find where a name is declared | `tsparse --definition --project tsconfig.json --at src/app.ts:1:10` | Follows import/export aliases and barrel re-exports from an import or a use to the original declarations, printing only their `FILE:LINE:COLUMN`s, at warm-query cost. |
| Find all uses of a symbol | `tsparse --references --project tsconfig.json --name start` | Follows import/export renames and barrel re-exports while keeping shadowed bindings in separate groups. |
| Find uses or callers of a member | `tsparse --references --project tsconfig.json --name RunHost.observe --calls --no-tests` | Matches members by resolved receiver type rather than property spelling, optionally restricted to call sites outside tests. |
| Inspect a declaration or token type | `tsparse --type --project tsconfig.json --at src/host.ts:42:10` | Reports the resolved type summary (and a bounded structural graph with `--expand [--depth 0..32]`). |
| Find every literal that builds a type, e.g. after adding a property | `tsparse --constructs --project tsconfig.json --name RunView --missing lane` | Lists each object literal TypeScript contextually types as the target (annotations, `satisfies`, returns, arguments, array elements, nested values; per union alternative; generic instantiations), with the properties it lacks, optional ones included, which the compiler never reports. By default it examines the literals naming one of the target's keys or none; `--all-literals` examines the rest, slowly. |
| Compare routes and find other callers | `tsparse --call-paths --project tsconfig.json checkWorkflow launchWorkflow --to compileBind2` | Each selector takes an exact name, dotted name or FILE:LINE:COLUMN. Compare argument text on shared paths and side calls. Check uncertain sites and module gaps on exit 1. Same cost as value flow. |
| Trace possible runtime identities | `tsparse --value-flow --project tsconfig.json --name value --sources` (or `--sinks`) | Follows lexical bindings, compound/update write-back, live imports, ordinary calls/returns, object methods and own accessors, receivers and lexical arrow `this`, class construction/inheritance and class/object super properties, exact callable members, plain-object fields, object patterns, rest and spread, and array and rest-parameter elements without guessing identity from types; deferred effects are located unknowns. |
| Replace a callable body | `tsparse --replace-body --name RunHost.run src/host.ts --from body.ts --plan run.plan.json` | Replaces only the body, preserves all surrounding bytes, and validates syntax, AST boundaries, `@ts-ignore`/`@ts-expect-error` reach, and JSDoc attachment before writing. |
| Insert statements after a statement or declaration | `tsparse --insert-after --name start src/host.ts --from stmts.ts --plan add.plan.json` | Inserts at the statement seam with matching indentation, line breaks, and automatic semicolon safety. |
| Apply a prepared edit plan | `tsparse --apply run.plan.json` | Verifies every target file's original bytes and inode identity before replacing, rolling back all files if any replacement fails. Replaced files keep only their permission mode. |
| Check if a file or snippet parses | `tsparse --check src/host.ts` | Validates TypeScript 7 syntax in milliseconds and prints a one-line verdict (`ok: ...`). Does not type-check, but rejects a namespace declared with `module` (`module X {}`, TS1540) as TypeScript 7 does. |
| Diagnose a project query or service failure | `tsparse --doctor --project tsconfig.json` | Checks build capabilities, `TSPARSE_*` variables, runtime directory permissions, config readability, the installed TypeScript compiler and the dialect it selects (`compatibility` line), and service state without loading the project. |
| Diagnose a repeated project load failure | `tsparse --doctor --project tsconfig.json --load` | Starts or reuses the service. A finding (exit `1`) gives the failing stage and coverage impact. For partial coverage, inspect the first dependency path, importer and specifier. |

**When to use other tools instead:**
- **Text search (`rg` / `grep`):** Searching comments, string literals, markdown/config files, JavaScript that a project refuses (CommonJS beyond one `module.exports = name`, `require`, JSDoc beyond a variable's `@type`; see Troubleshooting), files outside the `tsconfig.json` program, or finding an exact identifier spelling when you only know a substring.
- **Standard file-edit tools:** Editing interface/type/enum member lists, changing function parameters or return type annotations, modifying import specifiers in place, or making sub-statement expression edits.

Definitions and construction queries use the same selected compiler, `baseUrl`/`paths`, JavaScript admission and package redirects as references and types. An import hint names a command at an existing import; it does not propose a new module specifier.

## Select Declarations and Symbols (`--name` and `--at`)

Every selector is exact so a typo or overloaded name never silently targets the wrong code:

- **Exact names (`--name NAME`):** Case-sensitive, decoded identifier match with no fuzzy matching.
  - **Containment (`--name Parent.child`):** In `--show`, `--type`, `--constructs`, `--value-flow`, `--replace-body`, `--insert-after`, and `--references`, dotted names walk declaration containment (e.g., `createRunHost.startEligible` selects `startEligible` inside `createRunHost`).
  - For a read, try `tsparse --show --project tsconfig.json --name launch --kind function --top-level`. Either filter also works alone or with a file. Copy the exact kind from the outline. A variable initialized with an arrow is a `variable`. Top-level excludes all catalog children, even inside keyless callbacks. References and edits keep their existing selectors.
  - **Imports and exports:** An import or export specifier has a `--name` key only when it renames (`import { a as b }` has key `b`; `import { a }` has no key). Thus `--show --project tsconfig.json --name createThing` selects the original declaration of `createThing`, not every file that imports it, and `--show --name createThing src/app.ts` misses in a file that only imports it; that miss prints the `--definition` command to run ([below](#find-where-a-name-is-declared---definition)).
- **Lexical vs. semantic member references (`--references`):**
  - A **bare name** (`--references --project tsconfig.json --name run`) performs a fast lexical search across declarations, imports, and export aliases, and ends with a hint listing any matching class/interface/object members it did not search (`N catalog members named run were not searched; search SELECTOR with --at FILE:LINE:COLUMN`).
  - A **dotted name** (`--references --project tsconfig.json --name RunHost.observe`) or **`--at` on a member token** performs a semantic member search across resolved receiver types.
  - To find JSX uses of a component, run `tsparse --references --project tsconfig.json --name Panel --no-tests`. Omit `--calls` to keep JSX tags. Test dependencies still load. A missing optional provider behind a dependency's `export *` or `export type *` contributes no names and leaves other exports searchable.
- **Positions (`--at`):** Uses 1-based line and 1-based UTF-16 column.
  - Pass either `--at FILE:LINE:COLUMN` (the exact handle printed by `--show`, `--references`, `--definition`, and candidate lists—paste it directly with no `FILE` operand) or `--at LINE:COLUMN FILE` (the `LINE:COLUMN` printed under a file header in `--outline` or `--test-outline`). Giving a `FILE` operand alongside `--at FILE:LINE:COLUMN` is a usage error.
  - For references/type queries on constructor parameter properties (`constructor(public readonly id: string)`), the identifier `id` selects the lexical parameter; the first modifier (`public`) anchors the semantic class property. In value-flow, the declaration name selects existing field storage; parameter uses stay lexical.
  - **Statements:** Where no declaration is named or anchored, `--at` on a statement's first token (the `it` of `it("adds", () => {...});`, the `expect` of an `expect(...)` line, the `import` of an import) selects that whole statement for `--show` and insertion, reported as kind `statement`. `--outline` does not list statements and they have no `--name`; take the line from `--show`'s line numbers and the column of the statement's first character (its indentation plus one).
  - **Test files:** Start with `tsparse --test-outline FILE` instead of `--outline`. After a line shift, reuse the printed `--test-path` with `tsparse --show FILE`. Each listed `LINE:COLUMN` is a test statement's first token, so `tsparse --show --at LINE:COLUMN FILE` prints that whole test and `tsparse --insert-after --at LINE:COLUMN FILE --from new-test.ts --plan PLAN` adds a test after it. It recognizes `describe`/`it`/`test` with Vitest's modifiers and the four `before`/`after` hooks by syntax alone; an `await`-wrapped call, Playwright's `test.describe`/`test.step`, and `suite` are not listed. It reads only FILE and takes no `--project`. JavaScript test files work too; their statements can be shown, but JavaScript editing is refused. File-only navigation ignores project diagnostic policies, including TS1540.
- **Use-site types:** `--type --at` at a use site follows the compiler's control-flow narrowing; declaration selection (`--name` or a declaration anchor) asks the declaration's type. Member receivers and construction dependencies use the same narrowing behavior. Unsupported or invalid/recovery dependencies remain explicit; resource and internal failures remain whole-query failures. `--value-flow` provides the bounded runtime relationship query described below.
- **Unresolved imports during a refactor** can leave both lexical and member `--references` results `partial` (exit `1`). Keep the confirmed hits on stdout. Inspect the import path in each gap (`coverage.gaps` in JSON) and repair it before concluding there are no callers. `--no-tests` isolates an unrelated broken test. A production import through that test still counts. For a project-wide diagnosis, `--doctor --project tsconfig.json --load --json` reports the unresolved count and a representative path in the `project load` check. Retry after fixing the input. Each service request checks the captured inputs, including missing paths, before reusing a failure.
- **JSX dependencies and gaps:** Demanded JSX dependencies, including contextual JSX, use `jsx_typing_required`. Partial search gaps name excluded locations, not proven matches; other unsupported dependencies keep their distinct reasons. Resource and internal failures still end the whole query.
- **Type summaries:** `--type` and `--constructs` use TypeScript's reduced spelling, including nested types. A graph node can keep its intersection kind and edges while its label is `never`; use graph structure and construction alternatives for identity. Display can encounter a missing or malformed global dependency even when an alias name would fit. Such recovery fails the query; shortening the display does not erase an encountered failure. Encountered unsupported child details in `--type` remain partial with located issues, even if their text is elided. Children excluded before a visit are unchecked; expand elided children when their details matter. Unrelated diagnostics alone do not invalidate a result.
- **Construction sites (`--constructs`):** Select the interface, class, or type alias by `--name` or by `--at` on its declaration name (a type reference in an annotation is `UnsupportedTarget`). Each site line reads `FILE:LINE:COLUMN lacks "lane"?, "status" (unknown)`: keys are quoted, `?` marks an optional property, `(unknown)` a property a spread, index signature, or `any` may provide. Aliases of intersections (`type Props = Base<string> & Extra`) match the literals annotated with them, a type parameter's constraint (and a class's `this`) stands for it, and a literal passed through an inferred type parameter (`const p: Plain = id({...})`) has the inferred type, not the target. Presence is the compiler's type of the literal, not the runtime object. Bases, intersection parts, and `Partial<T>`-style mapped forms are separate types; query them by name. A literal spread into another literal (`{id, ...(c ? {lane} : {})}`) belongs to the outer site. `--missing KEY` keeps the sites lacking the string key `KEY` (exact; `''` is a key); a key the target does not declare as a string key fails with `UnknownProperty` and the nearest key.
  - **Examined literals:** By default only literals with a member naming one of the target's keys, or with no named member (`{}`, only spreads, only computed names), are examined; the header reads `N of M literals examined` and a line counts the rest. Literals whose named members name only other keys can still construct the target (for example a type assertion such as `{other: 1} as Options`, a union context beside the member those keys choose or with a member accepting any key such as `View | {}`, or an excess-property error such as `{...base, other: 1}`): `--all-literals` examines them too, at several times the cost (about 75 s on a ~4,000-file project, more than half the default 120 s deadline), so narrow it with `--file` or `--no-tests` or raise `TSPARSE_QUERY_TIMEOUT_MS`. A target with an index signature, an empty alternative (`interface Empty {}`), or the global `Object` as an alternative always examines every literal.
  - **Partial answers are normal on real projects:** literals whose context needs JSX attribute typing or another unsupported dependency are located gaps (exit `1`, `coverage partial (N gaps: …)`); every site listed is still exact, and each gap names the literal to inspect by hand.
- **Type positions and `import("…")` types (`--type`):**
  - `--at` on the final name of a type reference (`Box` in `Box<string>`) or of a one-name import type (`Box` in `import("./lib").Box<string>`) reports that whole type with its arguments. The names of a qualified import-type qualifier (`import("./lib").Outer.Inner.Leaf`) are not type anchors (`UnsupportedTarget`); query the declaration or value that uses the type instead.
  - `import("…")` and `typeof import("…")` types resolve as TypeScript 7 does, through aliases, `export =`, type arguments, and a `resolution-mode` attribute. One TypeScript rejects is a located failure (exit `1`), never an `any` answer: a missing module (`module is not resolved`, at the specifier), a missing qualifier name (`namespace has no exported member`, at that name), a module used as a type or value it is not, a circular alias, or a non-string argument fails at TypeScript's diagnostic position, and an alias that resolves to nothing fails at the import type. An import type of a JavaScript `module.exports = name` module follows its `export=` as it does `export =`; a type qualifier `name` does not export is then looked up among the module's own exports, which hold none (the JSDoc `@typedef` exports such a module could add are refused at loading), so it fails as a missing qualifier.
  - Member references find occurrences inside `typeof import("…")` qualifiers (`value.nested` in `typeof import("./lib").value.nested`); a candidate inside a failing import type is reported as a gap. Such a qualifier property name is not a selectable reference seed: select the member by its declaration or a dotted `--name`.
- **Candidate narrowing (`FILE`) vs. occurrence filtering (`--file FILE`):**
  - The positional `FILE` operand narrows which file's candidate declarations `--name` selects.
  - `--calls`, `--no-tests` and `--file FILE` filter reported references. The configured project still loads. Coverage starts in the files allowed by `--no-tests` and `--file` and follows dependencies, even through a test. Check any gaps before concluding that no callers remain.
  - In `--references`, `--file FILE` filters the reported occurrences to `FILE` without narrowing where the symbol is declared. Combine both when needed:
    ```sh
    tsparse --references --project tsconfig.json --name run src/app.ts --file src/api.ts
    ```
- A valid `--show --at` miss still exits 1. Look for the containing statement and enclosing or nearby declaration. Choose a printed retry or use `suggestions[].next.argv` in JSON. Ambiguous reads give `candidates[].next.argv`. These commands read the exact anchor with ordinary display defaults. Recheck the outline for invalid positions (exit 2).
- After lines move, paste the full `--test-path` from `--test-outline` into a file-only `--show`, for example `tsparse --show --test-path '["describe Widget.name","beforeEach"]' src/host.test.ts`. Each segment keeps the call plus the first argument as written, including quotes and escapes. Dynamic expressions stay as source. Hooks and calls without arguments use the call alone. Repeated paths stay ambiguous. For edits choose a current position.
- **Ambiguity (`exit 1`):** Overloads, merged interfaces/namespaces, and same-named locals in separate blocks are distinct syntax sites. When `--name` matches more than one in `--show`, `--type`, an edit, or a dotted `--references` name, `tsparse` exits `1` and lists every candidate's `FILE:LINE:COLUMN` and qualified selector. Re-run with the desired candidate's `--at FILE:LINE:COLUMN` or narrower `--name`.
- **Every symbol (`exit 0`):** When any symbol matches, a bare `--references` name and `--definition --name` select every symbol spelled NAME and print one group per symbol: same-named locals are separate groups, and an overload set or merged declaration is one group listing each declaration. Narrow with `FILE` or `--at` when you want one. With no match, a bare `--references` name exits `0` with no groups, while `--definition` exits `1` with `not_found`.

## Read parts of a large declaration

```sh
tsparse --show --name createRunHost src/host.ts --lines 1-3,8,20-25 --match deadline --context 2 --compact
```

Use either filter or both. Lines are absolute, one-based and inclusive.
Use a nonempty case-sensitive literal on one line. Context defaults to
zero and requires a match filter. Touching ranges merge within the selected
declaration. Keep the numbered gutter for individual locations or use
`--compact` for one `FILE:START-END` header per span. Both mark gaps.
With any excerpt option, JSON limits declaration metadata to kind, anchor and range. Read `spans` and `omitted`. Empty spans
mean the filters selected no lines (exit 0). Remove the filters to see
the whole declaration. These options apply to single reads only.

## Read Several Declarations (`--show-batch`)

Use one request when comparing declarations or tests. Pass a JSON file or use stdin.

```sh
tsparse --show-batch - --json <<'JSON'
{"selections":[
  {"file":"src/host.ts","name":"createRunHost","kind":"function","top_level":true},
  {"file":"src/host.test.ts","test_path":["describe Widget.name","beforeEach"]},
  {"file":"src/host.ts","name":"RunHost.run"},
  {"at":"src/host.test.ts:12:1"}
]}
JSON
```

Each entry uses `--show` rules. Use `file` with `name` or `at` (`LINE:COLUMN`), or paste `FILE:LINE:COLUMN` into `at` by itself. Paths start at the working directory. Each file is parsed once without loading a project. With `name`, optionally add a `kind` string and a `top_level` boolean. For tests, copy the `test_path` array from `--test-outline --json` with the file.

Keep the result on exits `1` and `2`. The highest individual exit wins. Text includes all excerpts and diagnostics together. In JSON, inspect `results` in request order for `found`, `not_found`, `ambiguous` or `error`. Retry just the failed entries using candidate anchors or import hints. A malformed request gives `input.batch` and no results. Fix the fields in `error.issues` first.

## Find Where a Name Is Declared (`--definition`)

`--definition` answers "where is this declared" from the file that uses the name: it follows import and export aliases (renames, barrel re-exports, `export *`) to the original declarations and prints one group per symbol, one `FILE:LINE:COLUMN` per declaration, and no uses.

- **From an import or a use:** `tsparse --definition --project tsconfig.json --at src/app.ts:1:10`, on an import specifier, a re-export, a call, or any identifier.
- **While imports are broken** use `--at` on a known import or use. A definition follows its own aliases. If one of several `--name` candidates depends on a missing module, narrow the selection with FILE or `--at`.
- **From a name a file imports:** `tsparse --definition --project tsconfig.json --name useProjectFilesQuery src/features/Dialog.tsx`. FILE narrows the candidates to that file's declarations, imports, and exports; without FILE, every one spelled NAME in the project. NAME is one identifier.
- **Members are refused:** on a property access (`page.title`), a member's name, a literal key, or a parameter property's modifier, it exits `1` and prints a complete `tsparse --references --project … --at FILE:LINE:COLUMN` command, repeating your `--project` spelling, whose group header names the member's declaration (`declared at FILE:LINE:COLUMN`); run it as printed.
- **Nothing selected exits `1`:** a keyword, whitespace, a module specifier, or a name with no candidate is `not_found`, never an empty result.
- **The `--show --name` hint:** when `--show --name NAME FILE` misses a name FILE imports or re-exports without renaming, it prints one line per such specifier: `` `NAME` is imported from "./lib" at FILE:LINE:COLUMN; find its declaration with: tsparse --definition --project TSCONFIG --at FILE:LINE:COLUMN `` (`re-exported from` for a re-export, `exported locally` without a source module). JSON includes `specifiers[].module` when present. With `--project` the command is complete, so run it as printed (in `--json`, `specifiers[].next.argv`); without `--project` it names the `TSCONFIG` placeholder, so substitute the project's `tsconfig.json`.

## Runtime Value Relationships (`--value-flow`)

Trace the origins of a binding or follow a function's return value to its consumers.

```sh
tsparse --value-flow --project tsconfig.json --name value --sources
tsparse --value-flow --project tsconfig.json --name createRunHost --returns --sinks
```

A path through a project function's local parameters, receiver and bindings returns to the call it entered by. For example, the sources of `a = wrap(x)` exclude `y` from a second call `wrap(y)` when `wrap` returns its argument. A field, element or captured binding can carry values between callers. Dispatch through a parameter or field also combines possible targets. A witness shows a possible flow. It does not prove that execution took that path.

Thrown values reach `catch` bindings across calls and through `await`. A catch binding always includes an `external_code` unknown because the runtime and external code can throw. Thrown values can leave examined code at an escaped function, an uncalled export, the file top level or an async function with a possibly unhandled rejection. For these exits, `--sinks` reports one reachable `external_code` site. When an object or callable leaves this way, its storage or callable entry has an `external_code` unknown at its origin. A generator body’s throws reach the iteration deferral at its call.

Reading an answer:
- `complete` (exit 0): the answer has no unknown, and its results are every
  origin (`--sources`) or destination (`--sinks`) under the three coverage
  assumptions below. The header counts all of them, but a display cap may
  print fewer: a cut line (or `display` with `--json`) says how many are
  withheld, so a short list is not a short answer.
- `partial` (exit 1) still delivers its results on stdout;
  `coverage.unknowns` lists the sites where the answer may miss values, each
  located and with its witness `path`, by `reason`:
  - `external_code`: values cross to or from code outside the project (an
    escape, an external call or read, an uncalled export's parameters, a
    `catch`).
  - `unsupported_semantic_form`: a construct the analysis does not model, at
    that construct.
  - `unrepresentable_identity`: a property name with no exact spelling, at
    that name.
  - `too_many_values`: a slot inside the project (a generic helper's
    parameter, a callback registry) that more than 256 distinct values reach;
    it is an analysis limit, not external code. Select a value nearer the
    point of interest, or read the helper.

  An unknown is not a gap of `--references`, `--type` or `--constructs`:
  those gaps say the search could not finish; an unknown is part of the
  finished answer, so a re-run never removes it.
- `closed_project`: an export the project calls is answered from those calls;
  external callers are assumed only for uncalled exports and for functions
  that escape to external code, each as a located unknown.
- Implicit `undefined` (uninitialized storage, an absent key) is
  never listed, so even `complete` sources are not every possible value.
- Results and unknowns are in location order, then kind; each `path` runs from
  the origin to the root (`--sources`) or from the root to the destination
  (`--sinks`).
- Display caps: 200 results, 50 unknowns and 16 steps per path shown (plus 50
  candidates of an ambiguous selection). A cut keeps the first items in that
  order and the first steps of a path; the header's counts, the outcome and the
  exit code are the whole answer's. Text marks a cut path with `… N more steps`
  and ends with one line per cut list, giving the command to see the rest
  (`--limit all`, or `-o FILE`, which without `--limit` writes everything);
  `--json` reports the cut under `display` with `next.argv`, and a cut path
  carries `omitted_steps`. The command names no transport, so it runs through
  the service like any request without `--direct`; to continue a `--direct`
  request (for example when the service directory is unusable), add
  `--direct` to it. Prefer `--json -o FILE` for a whole answer and read
  `results` before `coverage.unknowns`.
- Cost: about a minute and about 7 GB per request on a ~4,000-file project;
  run it occasionally, never in a loop, and one at a time on a 16 GiB machine.

Choose exactly one of `--sources` or `--sinks`. Select declarations with
`--name` (dotted containment and optional FILE narrowing), or tokens with
`--at [FILE:]LINE:COLUMN [FILE]`. Ordinary parameters require `--at` because
the declaration catalog omits them. Without `--returns`, a function root is
its function object. `--returns` addresses the selected function declaration's
own returns. Type-only targets are refused (exit 1), and so are `--returns` on a
variable or parameter, even one holding a function, and on a setter. It cannot
select a function expression or arrow; to see what one returns, run
`--sources --at` on a call's closing parenthesis, or on the binding that call
initializes.
Unsupported initializer expressions give a partial answer with a located
unknown; a decorated class is modeled with its body. Async functions and generators have their own return
slot; an async call's value is the function's `async_result`, whose resolution
slot is that return slot, and a generator call's a deferral at the call. Using `--returns` with another operation is usage exit 2.
Declaration files and `declare` bindings are external values.

Classes (V3o–V3r): undecorated class declarations/expressions
own distinct class/prototype origins. Explicit and implicit base constructors
share argument entry and per-new-site instances with ordinary construction;
class values cannot be ordinarily called or tagged. Exact instance callable
members live on the prototype and static ones on the class, with actual receivers
and lexical arrow `this`; methods/accessors remain nonconstructible. Own static
`name`/`length` definitions keep their data/accessor values; class `prototype`
stores are deferred. Class names select class objects. Select constructors with
`--at` at the catalog anchor or constructor token (no constructor catalog name).
Class/constructor `--returns` traces existing new results and destinations without
creating execution; uncalled exports retain uncertainty. Method/accessor roots
follow the ordinary field/return rules, including getter-readable roots and setter
return refusal.

Ordinary public-key instance/static fields, identifier parameter properties and
static blocks share constructor/class receivers, including lexical arrows (V3p).
Retained TypeScript options decide definitions versus assignments; definitions
bypass setters. Native parameter properties define an empty field then assign;
downlevel emit uses one value-bearing action. Erased fields do not execute;
implicit undefined creates no origin. Select field/parameter-property declaration
names or computed-name brackets for existing owning storage, including later
stores; instance roots follow actual initialization receivers and create no new
instance. A base replacement can receive derived fields; an unrelated final
return object does not. Parameter uses remain lexical. Field `--returns` is refused, even for
an arrow-valued field. Other symbol keys, decorators and generator calls remain located
deferrals; modeled portions can be partial.


Inheritance (V3q) resolves `extends` from runtime class/ordinary-function values,
including aliases and late candidates. Class-object and prototype chains stay
separate. Implicit derived constructors forward arguments; `super(...)` shares
fixed/default/rest/spread entry. Derived fields initialize the receiver supplied
by base construction, including base replacement objects. Exact class `super`
reads/calls start at the lexical home object's base while retaining actual `this`;
stores write that receiver or call the inherited setter. This includes static
initializers/blocks and lexical arrows; ordinary nested functions keep their own
context. Base field roots include subclass owners, and selection invokes nothing.
External bases retain `external_code` entries/escapes, including derived methods;
invalid heritage and null heritage/prototype chains retain an explicit unsupported
boundary.
Public auto-accessors (V3r) use distinct per-declaration backing storage on
actual initialized receivers. Exact undecorated instance/static keys participate
in initialization, later assignments, inherited and class `super` access; the
initializer bypasses inherited setters. TypeScript accessibility modifiers keep
the public runtime key. Downlevel transformed static redirectors use the declaring
class. ESNext can retain native accessors with dynamic receivers; with
`useDefineForClassFields: false`, initialized ordinary instance fields can force
transformation (named classes then use their class identity, anonymous ones keep
`this`). A receiver without that declaration's initialized backing storage stays
a located unsupported boundary. Declaration roots project existing values with
public keys and real owners, without constructing or invoking anything;
function-valued fields still refuse `--returns`. Backing names and synthesized
functions are never reported. Uninitialized storage has implicit undefined;
erased declarations remain erased. Same-class conflicts rejected by the loader keep their whole, located failure.
Admitted declarations whose spellings normalize to a conflicting public key are
located unsupported cases. A data definition on a replacement receiver that
already owns an accessor descriptor is also a located unsupported case; assignment
semantics still use that accessor. Backing reads/writes wait for actual initializer
arrivals; solver scheduling alone does not create a missing-brand unknown. Decorators, other symbol keys
and descriptor mutation remain deferred. This is the existing
flow-insensitive analysis, not execution-order or performance certification.

Decorators, other symbol keys and
general descriptor/prototype mutation remain deferred. No performance claim.


The query follows possible identity transfers, not computation dependencies:
`a === b` creates a computed origin. Implicit undefined is excluded, so even
complete sources do not enumerate every possible value. Every result states three
coverage assumptions, in `coverage.assumptions` and the text header:
- `closed_project` (`closed project`): exports called in the project are answered
  from those calls; uncalled exported functions, including those held in exported
  objects' fields or arrays' elements and accessor callables, have external
  parameter uncertainty and, for non-arrows, external `this`.
- `unmodified_builtins` (`unmodified built-ins`): built-in objects keep their
  standard properties and prototypes (no replaced `Array.prototype[Symbol.iterator]`,
  no `Object.prototype.then`), and external code does not install accessors on, or
  change the prototypes of, project objects that never reached it.
- `source_semantics` (`source semantics`): the build preserves the source's
  semantics; down-leveling, module-format conversion and emit helpers are not
  modeled.
A `complete` answer can be wrong only where one of these fails, or where the
program relies on code that the analysis sets aside as almost never seen.
Results do not list these simplifying assumptions: prototype chains are fixed
when an object is created; getters and setters come only from class or
object-literal syntax, and a data property is never later replaced by an
accessor, nor an accessor by a data property; a computed key never names
`__proto__`, `constructor`, `then` or a well-known symbol; `delete` removes
nothing the analysis may still read; only real promises are awaited or
returned from async functions; and converting an object to a string, number
or key runs no project code. The analysis also sets aside accessors declared
under a computed key (`get [key]()`): reads that ran before the key was
resolved do not find them, and such an answer can be `complete` with no
result. Check such code with the compiler or by reading it.

Examined ordinary functions own exact-key fields while keeping their callable
and receiver identity; numeric keys remain separate. Ordinary declarations and
expressions own a distinct `prototype` object with a `constructor` back-reference;
arrows and object methods/accessors gain a prototype property only by an explicit
store. Prototype fields stay separate from function fields, and replacement
retains old and new candidates. Prototype origins identify their owning function
at its whole site; fields identify their function or prototype owner. Function
`name`/`length` reads are computed. Function.prototype and Object.prototype keys
remain external even under shadows; `call`/`apply`/`bind` are external calls.
Writes to `name`/`length` and legacy `caller`/`arguments` remain located unsupported
effects. Symbol keys, general descriptors, decorated construction remain
deferred. Export/escape traversal keeps callable entry and owned-field uncertainty,
including prototype cycles. Use property-expression anchors; function/`--returns`
roots are unchanged and runtime stores add no catalog names.

Ordinary `new` of an examined non-async, non-generator function declaration or
expression shares call argument entry (fixed/rest/default/spread) and binds its
instance as `this`, including for a property callee. Each new site has one
`instance` origin and a `constructed` sink for admitted constructor values.
Arrows/methods stay nonconstructible after `prototype` stores. The result keeps
its instance plus only object-valued explicit returns (functions, arrays and
regexp objects included); ordinary `--returns` still includes primitives.
Select at `new` or its terminal `)`. Internal prototype links follow automatic,
replacement and late candidates without making them instance-value origins.
Primitive prototypes use Object.prototype fallback; unknown/unmodeled ones stay
explicit. Inherited methods/getters/setters keep the original receiver; data
writes create receiver-owned fields. Candidate branches accumulate without
shadow pruning: retained automatic data branches can coexist with replacement
accessors. Calls to the same constructor may mix receiver payloads. Decorated classes,
bound/native constructors and `new.target` stay deferred.


Ordinary object methods/getters/setters support `super` properties, including
lexical arrows. Lookup starts at Object.prototype, excluding the home's and
actual receiver's own fields. A moved method keeps its lexical home; calls and
stores use its invocation `this`. Known absent base keys are implicit undefined;
built-in members stay external. Computed keys, compound/update write-back and
receiver descriptors use the ordinary property rules. `super.__proto__` stores
set the actual receiver's prototype links, and a home's `__proto__` literal or
store changes its super lookup base. Escaped homes retain uncertainty; ordinary
function-valued properties acquire no method home.
Selection and `--returns` project existing values without invoking declarations.

Ordinary object-literal methods are function values in their literal's exact
keyed field. Select their name token, a computed name's `[` or `]`, or an
existing catalog name (`box.run`) to trace all stores into that field;
`--returns` selects only that method's return slot. Calls and tags through a
property reference pass the actual object, function or modeled array to the non-arrow
function's `this` destination, with a `receiver` witness at the call. Aliases
keep function identity, and multiple calls may merge receivers. Select a
`this` token for receiver sources or the receiver binding's sinks for its
`this` destinations. Arrows capture the nearest enclosing non-arrow slot,
including returned/nested arrows called through other objects. Parentheses
and erased wrappers preserve a call reference; comma, assignment, logical and
conditional callee values do not. Free/global/boxed and top-level `this` stay
located unknowns; supplying an unused unknown receiver alone is not an effect.
Async functions and generators are modeled functions (not constructors)
with their own `this`.

Own object-literal getters and setters at admitted public keys execute through ordinary
calls. Reads invoke getters with the actual receiver and return through a
`getter` witness; writes pass the assigned value to setters through `setter`
and `argument` witnesses. Definitions keep descriptor callables out of property
data, and setter returns never replace assignment values. Getter-only writes
create no field; setter-only reads have implicit undefined and no origin.
A getter has no parameters; a setter has one non-rest, non-optional parameter, an identifier or a destructuring pattern (its default and annotation use the existing rules; an object pattern reads the stored value's keys, and an array pattern iterates it), and an explicit `this` parameter is erased. An accessor TypeScript rejects (a getter with parameters, a setter without exactly one, or with an optional or rest one) is a deferral at its member that its field exchanges with. A getter/setter
pair is supported. Select an access's name or closing `]` for its result, or
an admitted getter declaration with `--returns` for its own return slot.
Setter `--returns` is refused. Accessor declaration names select the owning property's **readable value**:
`--sources` follows getter returns and `--sinks` their existing read destinations.
Both names of a pair project the owning property's readable storage. Setter input stays separate;
inspect its parameter or assignment. Setter-only roots are empty implicit
undefined, with existing uncertainty preserved. Selection creates no call or
receiver. Computed brackets select the field, interiors the key expression;
computed names have no catalog entry. Computed public definitions use the shared runtime-key rules, including ordinary computed `__proto__` keys.
Collisions remain staged (every candidate kept, one unknown at the colliding field); a descriptor replacement made after a lookup ran, such as a later data definition over an accessor, is not seen by that lookup (V4p-1); noncomputed object-literal prototype initializers set prototype links; existing duplicate-member load failures
remain whole failures. Built-in terminus uncertainty still applies, including
an own getter named `toString`. Exported accessor functions use existing
external entry; escaped objects retain located uncertainty at their escape sites.

Object-literal data properties have fields: one per allocation and exact key,
shared by every alias, so two literals never share one. Literal members, shorthand, `=`, `||=`,
`&&=` and `??=` write them; `o.key`, `o?.key` and `o["key"]` read them,
flow-insensitively, through every receiver the object reaches. To trace a
field's values, use `--at` on a property read's name (what the read yields),
on a `=` target's name or `]` (what that write assigns: `--sinks` there lists
the field and its reads), or on the binding a read initializes. To trace the
field itself, select its member declaration: `item` in `{item: v}` or the
shorthand `v` in `{v}` with `--at`, or `--name box.item` where the catalog
lists it. The catalog lists no shorthand, so a shorthand needs `--at`. The root is that literal's own field, so `--sources` lists every
value stored under the key through any alias, and `--sinks` its reads, not
other uses of `v`; duplicate keys in one literal share it, and same-key
members of other literals stay separate candidates. For a computed name,
`--at` its `[` or `]` selects the member like a direct name (`["item"]` is the
field `"item"`; the catalog lists no computed name), while a position inside
the brackets selects the key expression. Computed definitions use the runtime key rules below. Noncomputed prototype
initializers and pattern members remain deferred, and `--returns` on a data
member is refused even when it holds a function. A field sink has `kind:
"field"`, its exact `key` and `owner: {kind, location}`, located at the owning
allocation; `field_store`/`field_load` steps carry the `key`. A read of an
`Object.prototype` key (`toString`, `constructor`, `__proto__`, ...) is an
`external_code` unknown even beside an own field; another absent key adds no
origin. Computed keys (`o[k]`) and properties of strings and other
non-object values are located unknowns. A read of such a property, or of an external value's, is
uncertain at that read only. A write through an external value, such as
`req.user = user`, `a.__proto__.x = f` or `a.constructor.prototype[0] = 1`,
reports the stored value's escape at the assignment, in `--sinks` of that
value. It changes no other object's reads: a write to a built-in prototype is
outside coverage under `unmodified_builtins`, so `b[0]` on another array stays
complete. A write to a primitive or other unmodeled receiver escapes the stored value at the assignment and changes no read.

Array literals have one `elements` slot per allocation. Every numeric key
(one that round-trips through Number: `0`, `"0"`, `1.5`, `"-1"`) addresses
it, so indices merge: `arr[0]` reports every value stored at any index of
that array, by the literal or a later `arr[2] = v`, through every alias.
Other keys (`"01"`, `"1.0"`, `"-0"`, `extra`) are the array's named fields.
Holes add nothing; `[a] = xs` is a pattern and allocates nothing. A read of
an `Array.prototype` or `Object.prototype` key (`map`, `push`, `toString`)
is an `external_code` unknown, and calling one is an external call whose
effects make answers partial, except for the following summaries. `push`, `map`,
`filter`, `find`, `forEach`, `some`, `every`, `flatMap`, `slice`, `flat()`,
`includes`, `indexOf` and `join` called on an array the project created (an
array literal, a rest array, or an `array_method_result` array one of them
returned) carry values as their ECMA-262 definitions do. `push` adds its
arguments (spread elements included) to the elements; a callback receives
each element, a `computed` index and the array, and `thisArg` as `this`;
`map`, `flatMap`, `filter`, `slice` and `flat()` return a new
`array_method_result` array (one per call site), `find` an element, the
rest a `computed` value or nothing; nothing escapes there.

Since V4h-3, `sort`, `reverse`, `at`, `shift`, `pop`, `findLast`,
`findIndex`, `findLastIndex`, `unshift`, `splice`, `reduce` and `entries`
on such an array (an `entry_pair` included) are summarized too: `sort`'s
comparator receives two elements and `sort`/`reverse` return the array;
`at`, `shift`, `pop` and `findLast` return an element; `findIndex` and
`findLastIndex` a `computed` number; `unshift` and `splice` store their
items and `splice` returns a new `array_method_result` of the elements;
`reduce`'s one accumulator holds the initial value (else an element) and
every callback return, and is the call's value; `entries()` returns an
`array_iterator` yielding an `entry_pair` of a `computed` index and the
elements. Removal is not modeled: a `shift`ed, `pop`ped or spliced-out
element stays among the elements. `Array.from(items, mapFn?, thisArg?)`
with the library's `Array` returns a new `array_method_result` of what
iterating a project array, Map, Set or iterator yields (or of what `mapFn`
returns); any other `items` value (an external value, `{ length: n }`, a
string) keeps the external call. `toSorted`, `reduceRight`, `fill` and
statics such as `Array.isArray`, `Object.keys` and `Promise.all` stay
external.

Library-global `new Map(iterable?)` and `new Set(iterable?)` create one
`map` or `set` origin per site. `Map.set(k, v)` and `Set.add(v)` return the
receiver. `Map.get(k)` reads any stored value. `Map.keys()`, `values()` and
`entries()` create a `map_iterator` that yields keys, values or an
`entry_pair` array. Direct Map iteration yields pairs and direct Set
iteration yields elements. A loop, spread, array pattern or collection
constructor consumes those yields. Array positions mix, including the two
positions of an entry. On both collections `has` and `delete` return
computed booleans, `clear` has no project value, and `size` is computed.
The `map_keys`, `map_values` and `set_elements` destinations name their
owner. Field reads and object spread use ordinary property storage. Passing a collection to external code exchanges its contents with
the unknown at the call. Other built-in calls keep their external boundary. These include `forEach` on either collection and `Set.keys()`, `Set.values()` and `Set.entries()`.

A callback that is not a project
function is an external call at the method call. `arr.length` stays
computed. Admitted length
writes on actual arrays invoke shared conversion hooks on the RHS; ordinary
object length fields do not. Dynamic keys, super stores and late replacement
receivers use the same admission. An array-literal spread (`[...xs]`),
`for … of` and an array pattern iterate an array into its elements, below;
other symbol keys stay located unknowns. An elements sink has `kind: "elements"`
and `owner`, no `key`; its steps are `elements_store`/`elements_load`. Select
a binding or an element read: nothing selects the slot itself. An array's
sources are its literal, never its contents.

ArraySetLength performs ToUint32 then ToNumber. The analysis conservatively
calls authored Symbol.toPrimitive with one computed hint and valueOf/toString
with no arguments, using the operand as this and retaining external alternatives
and escape. It does not simulate repetition, order or early stopping. Primitive
operands invoke no hooks. Assignment results keep RHS identity; length reads
stay computed and existing element origins are never removed. DefineField data
on an array replacement can reach conversion before the retained nonconfigurable
property failure; accessor definitions have no value to convert. No numeric
evaluator, index precision or general descriptor support is claimed.

A trailing rest parameter (`function f(head, ...tail)`, in a function
declaration, expression or arrow) is one `rest` array per function, allocated
even when a call passes no extra argument. `tail` holds that array, never its
contents. Fixed arguments bind their parameters (an erased `this` parameter
takes none; defaults are unchanged), and every extra argument of every call is
one of its elements: calls share the array, so `tail[0]` reports the extras of
all calls at every index, each through an `argument` step whose `index` is its
position in the call. It is an ordinary array for keys, `length`, built-in
reads, aliases, returns and callbacks; its origin and elements sinks are
located at the parameter, with `owner.kind: "rest"`. Two functions never share
an array, whatever their parameters are named. An uncalled export's or
escaped function's extra arguments are unknown elements, while `tail` still
holds only its own array, also in async functions and generators. Rest
patterns (`...[a]`) and rest forms TypeScript rejects (not last, a trailing
comma, `?`, an initializer) stay located unknowns.

A spread argument of an ordinary call (`f(head, ...xs, tail)`, aliases,
returned and forwarded rest arrays, optional calls and every function the
callee may hold included) passes the elements of each array literal, rest
array, `template_strings` array or `template_raw` array its operand holds,
never the array, through a `spread` step at
`...xs` and then an `argument` step at the call. Arguments before the first
spread keep their exact position and `index`. The spread's elements and every
later argument may reach each parameter from the count of ordinary arguments
before them on, plus the rest elements, and their `argument` step has no
`index`: lengths are not tracked, so `tail` above may reach every parameter
after `head`, even when `xs` is empty. Elements stored later reach the call
too. Spreading any other value (a string, an object, an external value) may
run iterator code: a located effect at the spread, `external_code` for an
external value. The operand’s sinks and the yielded value’s sources report
that site, even when the callee takes no parameters or the result is unused.
An operand that may also be an array keeps its elements. External call results and unexamined globals keep their
original uncertainty and, when spread, also reach that iteration boundary.

An array-literal spread (`[...xs, y]`), `for … of` and an array pattern (in
a declaration, a parameter, an assignment, a `for … of` head, or nested in
another pattern) use the same iteration: an array literal, a rest array or
an `array_method_result` (`for (const x of xs.filter(f))`) yields its
elements. A Set yields elements, a Map yields pairs, a Map iterator yields keys, values or pairs, and an `array_iterator` (`xs.entries()`) index-element pairs. An unmodeled operand is the iteration's located
unknown, which the operand escapes into. Elements are index-insensitive:
every element of an array pattern receives every element of the array, so
`const [a, b] = [x, y]` gives `a` both values; select the element read you
care about and expect a tuple's positions to mix. A hole binds nothing, a
rest element is a new `rest` array of the yields, and a default applies
unless every iterated array literal always defines its position (a leading
element before any hole or spread) with a value written there directly; an
`undefined` element binds its default instead, and an array pattern behind
a default never iterates the `undefined` it replaces (a defaulted parameter
`([id] = [7])` called with `void 0` iterates only `[7]`). An object
pattern's key whose value is `undefined` binds its default instead too
(`const { k = d } = { k: void 0 }` gives `k` only `d`). Selecting a member
target of any destructuring assignment (`[a, o.p] = xs`, `({ k: o.p } = v)`)
answers what is assigned to it; the target is written, never read first. `for await`, the patterns of `for … in` and `catch`
heads, a JSX child spread and project iterators (`Symbol.iterator`) stay
located deferrals.

A tagged template (`` tag`a${x}b` ``) is an ordinary call of every function
its tag may hold, aliases included. The tag receives its site's strings array
as argument 1 (an `argument` step with `index` 1 at the tagged template) and
each substitution unchanged, never converted to a string, as arguments 2
onward; the call's value is what the tag returns, which `--at` on the closing
backtick selects. Each template site has one `template_strings` and one
distinct `template_raw` array, both located at the template's backticks (not
the tag), shared by every execution of that site and never by another site
with the same text. The strings array's own `raw` field holds the raw array
(`field_store` with `key: "raw"` at the template); both are ordinary arrays
for element reads, `length`, built-in reads, spreads and escapes. Their
elements are the site's literal pieces, each one `computed` origin at its
token (`` `a${ ``, `` }b` ``), merged across indices; a piece with an invalid
escape (`\unicode`) is a raw element only, because its cooked element is
`undefined`. Untagged substitutions use the V3w conversion calls. Tagged templates
in an optional chain (which TypeScript rejects) stay located unknowns.

Read `coverage.unknowns` before acting on absence. Complete answers exit 0;
partial answers exit 1 and absence is unknown. Deferred runtime operations
include possible writes and callbacks, even when their results are unused.
External code is located where values cross: an unknown is reported only when
the selected flow reaches it. An external call's value is an entry at the call,
and its arguments and receiver exits there; a value retained by external code is
reported at the call it was passed to, not at later external calls. An escaped
function is entered with unknown inputs at its escape sites and reaches its
captured bindings only through its body. An escaped object's fields, elements,
prototype link and keys are exchanged at its escape sites. Each read of a
binding with no examined definition (an ambient or library global) has its own
unknown; a write to one escapes at the write. Each script-global binding (a
top-level declaration in a file without `import`/`export`) has one unknown at
its declaration, because another script may read or replace it; a module's
bindings have none. So in a script a call of a top-level function may enter
external code (the binding may hold a replacement), `new` of a top-level class is an external construction at the `new`,
and objects held by top-level bindings have escaped: most answers in a project
of scripts are `partial`. Modules avoid this. A property lookup that passes an escaped or external
prototype reports the receiver, a stored value and the key at that read or
store; a key that may reach a Proxy trap (`in`, get or set on an escaped or
external object) escapes there. `obj.__proto__` reads the receiver's prototype
links. Spreading an array whose `Symbol.iterator` may be project or external
code (an own iterator, an escaped array) is a deferral at the spread. A store
stops at an own definition only if it is guaranteed present (an object
literal's own member or a class method or accessor, never deleted or escaped);
otherwise inherited setters also receive it. Unused results and zero arguments
do not imply purity.

**`too_many_values` unknowns.** A slot that more than 256 distinct values
reach (counted by where each is created, so one object passed 257 times is
one value, and a literal at 257 call sites is 257) keeps the first 256 and
gets one `too_many_values` unknown at its own location: the parameter of a very generic helper (a deep-equality check, a
logger), or a registry field that every callback is stored in. Values that
arrive later are not tracked there: an object's fields are exchanged with
that unknown and a callback is entered with it at its parameters, under this
reason, not as external code, except that a turned-away class, or a derived
class one of whose instances was turned away, makes its `super(…)` and the
lookups and calls on its instances report `external_code`. Any answer whose flow passes through the slot
is `partial` and names it. `--sinks` of a value the slot kept continues past
it; of one it turned away, stops there. `--sources` downstream lists what
the slot kept and nothing it turned away. A call, property read or store,
call spread, iteration or `await` that meets the slot's values names the
slot, not itself, and a key or receiver from it reaches no external code. The
location is the slot's: a parameter at its name, a field at its owning
literal or `new`, a return at its function. This is a deliberate modeling
limit, not a failure. To get past it, select a value nearer the point of
interest (the argument at one call, not the helper's parameter), or read
the helper's body with `--show`.
External construction hands out its arguments, receiver and derived class at the `new` or `super(…)`, or at the class declaration for an implicit constructor; `__proto__` stores and `{ __proto__: p }` set prototype links, and a `null` prototype escapes with its owner; nullish and uninitialized bases throw and add no unknown; descriptor collisions, private failures, rejected special writes and invalid heritage are deferrals at their own field, operation or class. Array patterns, array-literal spreads and `for … of` iterate their operand as a spread argument does: an array yields its elements, index-insensitive (every element of a pattern receives every element, so a tuple's positions mix), a rest element is a new `rest` array of them, a default applies unless every iterated array literal defines its position, and project Maps, Sets, modeled Map iterators and JSON values also yield modeled values. An unmodeled iterable escapes at the iteration and its target receives the unknown. The same deferral applies at a `for await` statement. A `using` or `await using` resource escapes at its declaration and the binding retains its initializer’s value. An object pattern element (in a declaration, a parameter or an assignment) reads its key on the matched value, getters invoked, and its default applies only where that read may be `undefined`; object rest is a new `rest` object holding the other own properties, and an object spread (a JSX spread attribute included) copies its operand's own properties as own data, getters invoked, so an own `"__proto__"` key stays a field. A `for … in`, `for await` or `catch` head's pattern keeps the interim deferral. `await` is PromiseResolve: a promise whose `constructor` can only be the built-in gives its resolution without reading `then`; any other value is resolved as an async `return` resolves it. An async `return` reads `then` (getters included), and a returned promise gives its resolution only when its `then` and `constructor` can only be the built-ins. A `then` or `constructor` that may be project or external code, also one external code may define on an escaped object, makes the `await` or `return` a deferral there: the value escapes and its resolution is that unknown. A `for … in` key is computed; a generator call's value is a deferral at the call; `arguments` escapes every argument at its site; `new.target` holds the constructed class or function; `import.meta`, `undefined`, `globalThis`, undeclared names (a write to one escapes the stored value there) and a literal `import()` of a module outside the project are external at their site; invalid forms are deferrals at their site. A JSX element or fragment is the call its file's JSX transform emits (`jsxFactory`, `reactNamespace` or `@jsx` for the classic factory; `jsxImportSource`, `@jsxImportSource` or `@jsxRuntime` for the automatic runtime): a project factory receives the tag, one props object per element, the key and the children, an intrinsic tag is a string, and a factory or runtime outside the project makes the element an external call whose operands escape and whose value is unknown at the element; with `jsx` unset, `preserve` or `react-native` the element is an external construct at its site. A decorated class's decorators are one deferral at its first decorator: decorator values, the class, its prototype, each instance and each decorated member's initial value escape there (with `experimentalDecorators` and `emitDecoratorMetadata`, so do the classes its metadata names), and the class binding receives that unknown, so `new` of the class may be an external construction. A direct `eval(…)` is a deferral at the call that may read and write every binding visible there (not `const` or imported ones for writes) and reads its function's `this`, `arguments`, `new.target` and home object; a sibling scope or another module is unaffected. `import * as ns`, `export * as` and `import x = require(…)` give the module's namespace object, whose fields are its exports, and `export default`/`export =` expressions reach their importers. A literal `import("./m")` of a project module is an `async_result` at the call that resolves, wherever the promise is used, to the module's namespace (a JSON module's value; for an `export =` module its namespace and its value); a module exporting `then` makes it a deferral at the import where every export escapes. A non-literal `import(spec)` resolves to a summary namespace whose field `k` holds every module's export `k` (`--sources` lists the module namespaces) plus an external unknown at the call; a read through it is also an external read there. A JSX factory written `eval`, `import` or `return` makes the element that construct. An enum (also `const`) or an instantiated namespace is one object for all its declarations, or the function or class it merges with, whose fields are its members and exports, each export's binding read back from its field (an exported variable's or `import =` alias's references inside are that field, and `import a = N.f` sees a replaced `N.f`); an enum's numeric keys hold its reverse mappings (`computed`); `import x = N.y` reads `N.y` as the emit's `var x = N.y` does (an enum member or external value included), and an exported one is its namespace's field. A name reads what TypeScript resolves it to: inside a namespace an exported alias of an enum member or a JSON value is invisible (its references read the outer name, as the emit does), an enclosing enum's member read from a nested enum is that enum's field, and an `import x = A.b` alias reads what its emit `var x = A.b` reads (the field `A.b`, including a value a store put there), also through any import, export or namespace import of it; a call or tag of a name the emit qualifies (`f()` inside `N`, emitted `N.f()`) passes `N` as `this`; selecting a member declaration's name (`--name E.A`, a quoted enum member, a namespace's exported declaration or `export import a = …`, `--name N.a`) answers its field on the enum or namespace object, as an object-literal member does: what is stored there and every load that reads it; selecting a binding's name (an import, an `import =` alias, a named JSON import, a namespace's own name) answers as a read of it in both directions, a deferral it reads included; a property-access name, an element access's `]` and a call's `)` answer that expression, never what its leading alias denotes; a name with nothing to read is refused rather than answered `complete` with nothing; an import of a value the binder cannot identify (a library member, a property of another value, a missing enum member) is an `unsupported_semantic_form` deferral at the name. A JSON module's value is one `json_module` origin, which its default and namespace imports and `import x = require(…)` give; every read of it yields that value and its unknown-key field, which every store into it reaches, so a JSON value that escapes yields the escape's unknown; a named import or re-export of a property is an ordinary read of it, and `__proto__` stores and prototype lookup are as on any object. Module answers are the same under every `module` format and `esModuleInterop` setting. No construct makes every answer partial any more.
`with` remains a binder refusal. Eager whole-universe collection remains; no performance gain or
completion of V5 is claimed.

Use this whole-universe operation for occasional exploration, not in loops.
It retains no graph between requests. On a ~4,000-file project one request
takes about a minute and about 7 GB of memory; its only budget is the default
limits (`TSPARSE_QUERY_TIMEOUT_MS=120000`, `TSPARSE_MAX_MEMORY_MB=8192`), and a
request over either fails with `exit 1` naming the variable to raise. Through
the service the client waits 300 s or, when longer, its own deadline plus
15 s, so an over-deadline request reports that failure, not
`transport.timeout`. A service keeps the limits it started with, so to raise
them stop it (`--references-stop`) and rerun with the variable set. Time
queued behind other requests on the same service counts against the wait.
On a 16 GiB machine run one value-flow request at a time.
`--direct`, service, JSON/text and `-o` share the usual delivery contract,
display caps included (`--limit N|all`, above): the unknown list grows with
the project, so write whole answers with `--json -o FILE`, then read `results`
before `coverage.unknowns`. Other symbol keys, object-literal
`super`, decorators, general descriptor mutation, iteration other than of
arrays and JSON values, rejection routing, the remaining boundary refinements
and matched call/return precision remain V3–V8
work. The repository's runtime oracle checks the origins its own
authored fixtures are observed to hold, as lower bounds; it proves neither
completeness nor precision for your project.
Describe it as Capability F's implemented V1–V3 slice with V4a's located
boundaries; the rest of F is open.

## Work with the Project Service and Cost Model

Project queries (`--references`, `--definition`, `--type`, `--constructs`, `--value-flow`, and `--outline`/`--show`/edits with `--project`) require an explicit `--project TSCONFIG`. `tsparse` never searches ancestor directories for `tsconfig.json`, and it rejects configs with project `references` rather than searching partially (pass the specific subproject's `tsconfig.json` instead).

Run `tsparse --doctor` to see the installed build’s memory, timeout and idle settings. Add `--project tsconfig.json` to compare a running service’s limits.

`--project` queries automatically start and reuse a per-project background service (keyed by the exact `--project` path spelling and build, expiring after 10 idle minutes). Before each request, the service verifies that no captured source, config, or package manifest changed, rebuilding the snapshot when any input changed.

Typical costs on a ~4,000-file TypeScript project:
- **Single-file `--outline`, `--test-outline`, `--show`, `--check`, or edit without `--project`:** 5–20 ms (no project loaded).
- **Warm project query (`--references` lexical, `--definition`, `--type`, `--outline`, `--show`):** 120–160 ms.
- **Cold start (first project query):** ~6 s (~1.6 GB service RSS).
- **First project query after any file edit:** ~4.5 s (snapshot rebuild).
- **Warm semantic member search (`--references --name Receiver.member`):** ~9–10 s.
- **Warm construction-site search (`--constructs`):** ~14–23 s; with `--all-literals` ~75 s.
- **Value flow (`--value-flow`):** about 60 s and ~7 GB per request, near the default 120 s and 8192 MiB limits. On Linux with glibc the service a query starts has its heap on transparent huge pages (`GLIBC_TUNABLES=glibc.malloc.hugetlb=1` in its environment, unless you set `GLIBC_TUNABLES` yourself), which about halves its TLB misses and on a quiet machine saved 3 to 4 s of about 44 s per request; a `--direct` request, or a `--references-serve` a supervisor starts, runs on small pages unless its caller sets `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`.
- **Memory between requests:** after a load or refresh, `--references`, `--constructs` or `--value-flow`, the service gives freed memory back in the background and settles at about 2.2 GB on such a project. The service sends the `--value-flow` reply before freeing its solver and graph. A following request waits for that cleanup, which can take several seconds on a large project. Queue time counts toward the client wait and falls outside the next query’s watchdog. The allocator trim can add about 0.2 s more.

These are project-specific measurements, not latency or memory guarantees. A
larger project with 7,896 inputs measured ordinary warm medians of 674–853 ms
and about 3,126 MiB physical footprint after fourteen refreshes. The causes
remain under investigation; account for project size and machine load when
planning queries.

Follow these sequencing rules to keep queries fast:
1. **Omit `--project` when one file suffices:** Use `tsparse --outline FILE` and `tsparse --show ... FILE` without `--project` when you already know the file path.
2. **Batch project reads before editing:** Complete your `--references`, `--definition`, `--type`, and project-wide `--show` queries before modifying files so every query reuses the warm snapshot instead of triggering a rebuild.
3. **Parallelize independent warm queries:** Once the service is running, issue independent read queries concurrently; if the service is cold, let the first query start it so concurrent callers do not wait on the startup lock. Value flow is the exception: run one `--value-flow` request at a time.
4. **Keep `--direct` for debugging only:** `--direct` (as in `--references --direct`) loads the entire project in the CLI process (~6 s and ~2 GiB RSS every run). Use it only to rule out the service when diagnosing an issue.

## Edit Declarations (`--replace-body`, `--insert-after`, `--edit-batch`, `--apply`)

`tsparse` edits operate in two steps: **prepare** (which validates syntax, AST boundaries, `@ts-ignore`/`@ts-expect-error` governance, and JSDoc attachment, prints a unified diff, and optionally saves a `--plan`) and **apply** (which atomically replaces the target files if their bytes and inode identities are unchanged).

### Supported Sites and Fragment Rules
- **`--replace-body`:** Replaces the complete body of a function, method, constructor, accessor, arrow function, or a variable/property initialized directly with a function or arrow.
  - The fragment (`--from FRAGMENT` or batch `"fragment"`) must be the complete new `{ ... }` block, or an expression for an arrow function.
  - An arrow function returning an object literal must wrap it in parentheses—`({ ok: true })`—because `{ ok: true }` parses as a block with a labeled statement.
  - Interfaces, type aliases, enums, classes, and overload signatures have no callable body (`UnsupportedSite`); to edit a class method, select the method (`--name MyClass.myMethod`), not the class.
- **TypeScript files only:** Every edit operation refuses a JavaScript target (`.js`, `.jsx`, `.mjs`, `.cjs`) with `FILE: JavaScript files cannot be edited; editing needs a .ts, .tsx, .mts, or .cts file` (`Unsupported`, exit `1`), even where the project loads it; `--apply` refuses a plan altered to name one the same way. Edit JavaScript with standard file-edit tools.
- **`--insert-after`:** Inserts one or more complete statements after the statement designated by the selected declaration (a variable binding designates its whole variable statement; an import/export specifier designates its whole import/export declaration). The target statement must live in a file, block, namespace body, or `case`/`default` clause.
  - To insert after another statement in a statement list, such as a sibling `it(...)` test or an `expect(...)` line, select it with `--at` on its first token (`--insert-after --at src/host.test.ts:10:3 --from new-test.ts`); `--test-outline` lists each test's position. A declaration named or anchored there wins: the first token of `x => {};` selects the arrow.
  - A selected callback (an outline entry such as `function it("…") callback`) designates itself and is refused (`UnsupportedSite`); selection never climbs to the call. When its innermost enclosing statement is in a statement list and `--at` on that statement's first token selects only that statement, the refusal ends with `; to insert after the enclosing statement, select it with --at LINE:COLUMN`: re-run with that position. Otherwise it names none, as for a callback in the unbraced body of an `if`, `else`, loop, or label, or `x => {};`.

### Two-Step Workflow

1. **Prepare and save a plan (`--plan PLAN`):**
   - For a single edit, write the replacement body or statements to a temporary file (or pass `--from -` for stdin when `--limit` is not used) and save a plan:
     ```sh
     tsparse --replace-body --project tsconfig.json --name RunHost.start \
       --from /tmp/new-body.ts --plan /tmp/start.plan.json
     ```
   - Use `add_import` or `remove_import` with `file` and one named import in `fragment` or `from`. Omit `name` and `at`. For example, `{"operation":"add_import","file":"app.ts","fragment":"import { run as start } from './lib';"}`. The module text, local alias and type markers must match exactly. An addition extends one matching named group or creates a new statement. An ambiguous group or duplicate local binding stops preparation. Removing the last named binding leaves the default binding if present, otherwise it removes that import statement. Check side effects in the diff.
   - Use `insert_member`, `replace_member` or `delete_member` on a unique owner selected by `name` or `at`. For insert and replace the fragment is one named property, such as `enabled: z.boolean()` on a `z.object({...})` binding or `enabled?: boolean` on an interface. For deletion the fragment is the exact key, for example `enabled`. A binding can hold the object directly or pass a single object literal to a call. Interfaces and object type aliases also work. Duplicate keys, dynamic keys, spreads and ambiguous owners stop preparation. Check punctuation and comments in the preview.
   - Use `replace_declaration` with `name` or `at` to replace the complete statement, including its signature, modifiers and body. Supply exactly one declaration with the same kind and name. Write any `export` again. A variable statement must have one simple binding.
   - With `--project`, put one `move_declaration` in its own batch, for example `{"operation":"move_declaration","file":"old.ts","name":"run","to":"new.ts"}`. Choose an existing TypeScript module or empty project file. Move a self-contained named top-level export. Declaration files, namespaces and mutable bindings cannot move. The preview appends the export there and leaves an import and re-export in the original file so its callers keep working. Review both diffs and module initialization order. Preparation refuses possible captures of local names and checks the import against a fresh binding of the proposal. Use the project typecheck for compatibility.
   - With `--project`, use one `rename_symbol` in its own batch, for example `{"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}`. Select the original lexical declaration. Give a non-keyword identifier valid in strict mode. TSParse renames exact lexical references across searched files, keeps distinct aliases and compares the proposed reference group against every expected site, including those aliases. Partial groups, shared bindings, parameter properties, captures and shorthand properties are refused. Both moves and renames check for conflicting re-exports even without an importer. Check dynamic access, namespace properties and external consumers separately. Plans check the identity of edited files at apply time. Prepare again after any other project changes.
   - For multiple edits across one or more files, use `--edit-batch EDITS` so all selections happen against the original files and are validated together:
     ```json
     {
       "edits": [
         {
           "operation": "replace_body",
           "name": "RunHost.start",
           "file": "src/host.ts",
           "fragment": "{\n  Metrics.recordStart();\n  return this.launch();\n}"
         },
         {
           "operation": "add_import",
           "file": "src/host.ts",
           "fragment": "import { Metrics } from \"./metrics\";"
         }
       ]
     }
     ```
     ```sh
     tsparse --edit-batch /tmp/edits.json --project tsconfig.json --plan /tmp/batch.plan.json
     ```
   - **New-file invariant:** `--plan PLAN` and `-o OUTPUT` on edit commands **must name paths that do not exist yet** (`usage.output` if the file already exists). Delete old plan files or pick a fresh path before re-running.

2. **Apply the plan (`--apply PLAN`):**
   ```sh
   tsparse --apply /tmp/batch.plan.json
   ```
   - Do not modify target files between `--plan` and `--apply`; if any file changed, `--apply` exits `1` (`effect: unchanged`) and you must prepare the plan again.
   - Each file is replaced by a new file that keeps only the original's permission mode: extended attributes, ACLs, owner, and group are not carried over. Files with another hard link or macOS flags (`chflags`) are refused.
   - `tsparse` does **not** type-check edited code. After applying edits, run the project's type checker (e.g., `tsc --noEmit`) or relevant tests to verify types and behavior.

## Read Outcomes, Display Caps, and Failures

### Exit Codes
- **`0` (Success):** Complete query result, valid syntax (`--check`), edit preview/plan saved, or plan applied (`applied` or `no_change`).
- **`1` (No complete answer):** Ambiguous or missing selection, partial search or semantic coverage (`gaps` or `issues` present, or value-flow `coverage.unknowns`), syntax/analysis error, rejected edit (`Boundary`, `Attachment`, `Conflict`, `UnsupportedSite`), stale plan (`unchanged`), or `--doctor` finding.
  - **Always read stdout/stderr on exit `1` before retrying:** an ambiguous selection lists the exact `--at FILE:LINE:COLUMN` candidates to pick from, a `--show --name` miss on an imported name and a `--definition` member position print the next command to run, and a partial reference or type query still delivers the occurrences/graph it resolved alongside the specific gaps.
- **`2` (Usage, I/O, or transport failure):** Begins with a machine-greppable `CODE: message` on stderr (or in `error.code` with `--json`), followed by per-field `issues`, `why:`, and `next:` remedies.

### Display Caps (`--limit` and `-o`)
To protect context windows, stdout responses are capped by default (both in text and `--json`):
- `--references`: `200` occurrences across groups
- `--constructs`: `200` sites, `20` lacking properties per construction, and `50` gaps (one `--limit N` sets all three)
- `--value-flow`: `200` results, `50` unknowns, and `16` steps per path shown (one `--limit N` sets all three); a cut never changes the outcome, counts, or exit code
- `--outline` shows `200` entries after depth filtering and previews `120` Unicode characters per literal in signatures and callback arguments. Use `--literal-limit N` or `--literal-limit all` independently of the entry budget. For exact source use `--show`.
- `--test-outline`: `200` entries
- `--show` and each `--show-batch` selection show up to `400` declaration lines. Only standalone `--show` requests accept line filters, which run before this cap. A cut in a batch gives a standalone `--show` command for that entry.
- Edit previews: `400` diff lines per changed file
- Ambiguity diagnostics: `50` candidates

When output is truncated, the last line of text (or the `display` object in `--json`) states how many items were withheld and gives the exact shell-safe command to view all items in the selected view. Writing to `-o FILE` removes default caps and respects explicit ones. The command names no transport: for a project query (one with `--project`) it runs through the project's service like any request without `--direct`, and to continue a `--direct` request (for example when the service directory is unusable), add `--direct` to the printed command. A single-file request without `--project` reads its file in the process again.

### Troubleshooting and Designed Constraints
- **File outside project (`OutsideProject`, exit `2`):** The queried file is in `node_modules`, a declaration library, or excluded by `tsconfig.json`'s `files`/`include`/`exclude`. Use single-file `--outline FILE` or `--show ... FILE` (without `--project`) to inspect files outside the project's searched set.
- When a **module is missing**, follow the path from the consuming file to the named specifier. Retry after restoring the file. The service checks previously missing paths on the next query. Project edits and other project queries still require checked imports to resolve.
- **Query memory or timeout limits (`exit 1`):** Read-only queries default to `TSPARSE_MAX_MEMORY_MB=8192` and `TSPARSE_QUERY_TIMEOUT_MS=120000`. A limit failure terminates that service process and its cache. If you change `TSPARSE_*` variables while a service is already running, run `tsparse --references-stop --project tsconfig.json` first so the next request starts a service with the new environment.
- **`module X {}` namespaces (TS1540, exit `1`):** TypeScript 7 parses them but reports TS1540 where it checks the file. Project loading (`--project`) fails with that message at the name in a project file, or a project `.d.ts` without `skipLibCheck`, unless `// @ts-nocheck` or a `@ts-ignore`/`@ts-expect-error` line covers it; dependency declaration files always load and their namespaces resolve. Rewrite a project file's declaration as `namespace X {}`. A project read with the TypeScript 5.6 dialect (below) loads them, as TypeScript 5.6 reports only a suggestion; `--check` reads no configuration and always applies TypeScript 7's rule.
- **TypeScript 5 projects (the TypeScript 5.6 dialect):** The nearest `node_modules/typescript/package.json` above the configuration selects the rules that read it: any 5.x release reads the configuration as TypeScript 5.6.3 does (only 5.6.3 is validated), and no package or any other version as TypeScript 7; TypeScript 7.0.2 still decides every answer, and `tsparse --doctor --project tsconfig.json` prints the selection on its `compatibility` line. Under the 5.6 dialect, an option 5.6.3 does not know (`stableTypeOrdering`, `libReplacement`) or an enabled setting that 5.5 removed (`charset`, `out`, `importsNotUsedAsValues`, …; inactive values such as `importsNotUsedAsValues: "remove"` remain allowed), a `lib` name 5.6.3 lacks (`es2024`, TS6046), and an `include` of `[""]` or `[null]`, which finds no inputs (TS18003), are `Config` errors (exit `1`): remove or correct the setting. A project file's `/// <reference lib>` that names a file rather than a library (`lib.es2015.promise.d.ts`, TS2727) fails loading too (exit `1`): name the library. These are refused as `Unsupported` (exit `1`), naming the option and whether TypeScript 5's default set it: `target` ES5 (the default without `target` unless `module` is `node16`/`nodenext`), `moduleResolution` `classic`/`node10` (the default for `module` `es2015`…`esnext` or `commonjs`), `module` `none`/`amd`/`umd`/`system`, `esModuleInterop`/`allowSyntheticDefaultImports` false, `alwaysStrict` false, `outFile`, `noResolve`, `paths` written as a non-empty array instead of an object, a `paths` pattern `__proto__`, a root-level `__proto__` object, and a `null` `moduleSuffixes` entry; set the option the message names (for `alwaysStrict`, set `strict` or `alwaysStrict`), or remove the entry. A standard library file the installed compiler's `lib` lacks or cannot read fails loading as `Io` (exit `2`) naming the file, as does an unreadable `typescript/package.json`, while one that names no version is `Unsupported` (exit `1`): reinstall or repair that package.
- **JavaScript files:** With `allowJs` (or `checkJs` and no `allowJs`), a project reads `.js`, `.jsx`, `.mjs`, and `.cjs` files (in `node_modules` within `maxNodeModuleJsDepth`, default 0) as plain ES modules or as one top-level `module.exports = name;`, with a variable's JSDoc `@type` as its declared type. Single-file `--check`, `--outline`, and `--show` read them too; only `--check` fails (exit `1`) on TypeScript-only syntax such as a type annotation. In a project, that syntax, and the binding errors `checkJs` and `// @ts-check`/`// @ts-nocheck` report, fail loading (exit `1`). Without `allowJs`, an import of JavaScript is an untyped module, TS7016 under `noImplicitAny` (exit `1`). JavaScript-only meaning is refused where it is written: loading fails with `FILE:LINE:COLUMN: unsupported JavaScript: CONSTRUCT` (`Unsupported`, exit `1`) for other CommonJS (`exports.x`, a second or non-name `module.exports`), `require`, an assignment that adds a member to a function, class, or object (`f.x = 1`), a `this.x =` in a class or object literal member, a JSDoc tag TypeScript turns into syntax other than a variable's `@type` (`@param {T}`, `@typedef`, `@type` on a function, …), a variable's `@type` whose type means something only in JavaScript (`?T`, `*`, `String`, `Object`), or a JSDoc `import("…")` type outside a variable's `@type`, in any project file whatever checks it. A TypeScript 5.x project also refuses `void 0` forms (`exports.a = void 0`) and what TypeScript 5.6 alone reads: `this.x =` in a function or at the top level, `E.prototype.x =`, a top-level `obj.x =`, and JSDoc tags where they stand (`@enum`, `@constructor`, `@readonly` on an object literal member). A project import of a dependency file with one fails at the import (`module "NAME": FILE:LINE:COLUMN: unsupported JavaScript: …`), while a dependency's own import of it is skipped. Exclude the file from the program if the project does not need it, or use text search for it. A default import of a JavaScript script without `import`/`export` syntax or `module.exports`, the types of a CommonJS module's own `module` and `exports`, a JavaScript class extending a generic class, and JSX element types are refused at the query (exit `1`; `javascript_semantics_required`, `jsx_typing_required`).
- **Duplicate package copies (`Unsupported`, exit `1`):** A package installed more than once with the same name, version, and installed peer versions (for example `node_modules/a/node_modules/dup` beside `node_modules/dup`) is one program input, as TypeScript makes it (TypeScript 7 unless `deduplicatePackages` is `false`; TypeScript 5 always): the copy the program meets first, depth first, is its input (both are read), and types and references through either copy reach it. A request that names the other copy's file fails with `FILE: a duplicate copy of package 'dup/index.d.ts@1.0.0', which the program reads from 'node_modules/dup/index.d.ts' instead (TypeScript's package deduplication); name that file`; query that file instead, or read the copy without `--project`.
- **Input that is not a regular file (`Io`, exit `2`):** Project loading (`--project`) refuses a source, `tsconfig.json`, or `package.json` that is a pipe, device, or socket with `PATH: not a regular file` and never reads it; the service reloads and reports the same once an input becomes one. Replace it with a regular file. Single-file parse and navigation without `--project` do not make this check.
- **Service transport errors (`transport.*`, exit `2`):** `tsparse` never falls back silently from a broken service to `--direct`. Run the `tsparse --doctor --project CONFIG` command printed at the end of the error, and follow its `next:` remedy (such as `chmod 700` on the runtime directory or setting a shorter `TSPARSE_SERVICE_DIR` if the Unix socket path exceeds ~100 bytes). If the doctor passes after a `transport.socket` error, repeat the query once with `--direct` to isolate the service. If startup cannot record its cause, follow the printed `tsparse --references-serve --project CONFIG` command to run the service in the foreground and see the failure; it runs until stopped or idle. A service answers one request at a time: a `transport.timeout` after a long request on the same service (such as value flow) may be time spent queued behind it; retry once it finishes.
- **Huge pages on Linux:** With glibc, every `tsparse` process allows transparent huge pages for itself (clearing a `PR_SET_THP_DISABLE` it inherited, as processes under some supervisors do). glibc reads its tunables only at program start, so the client that starts a project service gives it `GLIBC_TUNABLES=glibc.malloc.hugetlb=1` when your environment does not set `GLIBC_TUNABLES` (a value you set passes on unchanged). Answers are the same either way; only speed differs (see the cost model). `tsparse --doctor` ends its `build:` line with what `/proc` shows of its own process (`huge pages: THP allowed, heap not advised, 0 kB on huge pages; a service this starts is given glibc.malloc.hugetlb=1`), and with `--project` a `service huge pages` check shows the running service's; a THP-disable flag that cannot be cleared, or a state that cannot be read, is a finding.
- **Runtime directory in a sandbox (`transport.directory` or `transport.lock`, exit `2`):** The service's runtime directory is `TSPARSE_SERVICE_DIR` when set; otherwise `$TMPDIR/tsparse-UID` when `TMPDIR` is an absolute path short enough for socket paths; otherwise `/tmp/tsparse-UID`. Where `/tmp` is not writable, set `TMPDIR` (or `TSPARSE_SERVICE_DIR`) to a writable directory, as the error's `next:` line says; `tsparse --doctor` shows which rule chose the directory and why `TMPDIR` was ignored. A lock failure keeps its OS cause and gives the same directory-selection remedy, even when doctor passes its metadata checks; doctor does not test lock writability. Environments with different `TMPDIR` values (an unsandboxed shell and a sandboxed agent) run separate services for one project, and `--references-status`/`--references-stop` see only their own; set the same `TSPARSE_SERVICE_DIR` in both to share one.
- **Surface friction and enhancements:** Do not work around `tsparse` defects or gaps silently. In your final response, report any bugs, misleading messages/remedies, stale results after edits, silent truncation, or missing operations/enhancements that forced you to fall back to text search or raw file reads, along with the command run, its output, and what you expected.


Value-flow element access (`box[key]`, stores and calls, including class super):
an identifier/property-access key with one string/number literal origin uses its
exact spelling; another origin widens to dynamic. Other expressions are dynamic,
without constant evaluation. Dynamic reads include public fields/elements along
the lookup chain, getter results and built-in uncertainty. Dynamic writes feed
unknown-key storage and array elements invoke possible setters, and take the standard `__proto__` setter (which stores prototype links) when their key may spell it; rejected special stores are deferrals at the store.
Every exact read and declaration storage projection includes relevant unknown
stores, including implicit prototype reads for construction and class heritage. Unknown-key field destinations carry `role: "unknown_key"`, their actual
`owner`, and no `key`; witnesses use `unknown_key_store` / `unknown_key_load`.
They are distinct from `"*"`, `""` and every exact name. Descriptor callables,
internal prototype links and generated private backing are not public data.
Computed public object/class data, methods, getters/setters, fields and auto-accessors use these same key rules. Definitions retain their own storage and initialization semantics; they do not become assignments. Dynamic data uses unknown-key storage, while descriptor callables and generated backing stay separate. Brackets project solved readable storage (including later alias writes), and the interior selects the key expression. Selection creates no calls or construction; method/getter returns and setter/field refusal rules remain unchanged. Computed __proto__ definitions are ordinary keys; the noncomputed object prototype-initializer form sets the prototype links. Descriptor collisions keep every candidate and exchange one unknown with the colliding field, which stores onto the key also write; definitions that may target language-created nonconfigurable properties (class/function prototype, array length and legacy function properties) install nothing and keep that unknown at the field. Other symbol identities and decorators remain deferred (array destructuring is modeled, V4e-2).
Unrepresentable names keep located boundaries; whole failures remain failures.


Selecting the `Symbol` receiver itself still reports an external value;
the intrinsic property's exemption does not make its constructor an examined value.
Library provenance alone is insufficient: the resolved declaration must belong
to the global value scope, including a valid global augmentation.

Well-known symbol keys (V3u): a read such as `Symbol.iterator` produces one
primitive `symbol` origin only when the identifier resolves to the configured
library's global Symbol declaration. Shadows, user ambient declarations,
constructor aliases, `Symbol()` and `Symbol.for()` gain no intrinsic admission.
The closed ECMA-262 2026 inventory has 15 symbols; proposal-only `Symbol.metadata`
is outside it. Singleton symbol-valued entity keys share existing field,
descriptor, initialization and declaration-root operations; mixed candidates
widen to the existing unknown-key behavior. Symbol fields and witness steps
carry `key_kind: "symbol"` beside a canonical `key` such as `Symbol.iterator`;
text displays `[Symbol.iterator]`. String keys retain their JSON shape and
quoted text display. Identity includes the discriminator. Symbol keys on arrays
are named fields, never elements. Explicit built-in symbol-member calls remain
external, including Function.prototype[Symbol.hasInstance]. Automatic iteration,
async iteration and disposal protocols and
later V phases remain staged. See `docs/value-flow-v3u-evidence.md` for proof limits.

Implicit `instanceof` (V3v) looks up `[Symbol.hasInstance]` through each RHS
value's existing property chain and calls authored hooks with that value as
`this` and the LHS as argument zero. Fields, inherited hooks, getters,
unknown-key stores and late candidates participate. Read lookup retains inherited alternatives even beside an own definition, which may not yet have executed; stores still stop at an own definition. The operator has its own
`computed` origin; hook returns are discarded, while payload transfers and
effects remain. Only the implicit Function.prototype built-in branch transfers
and escapes nothing. Explicit built-in reads/calls stay external. External RHS,
opaque bases and escaped receiver state retain uncertainty and LHS escapes.
Primitive RHS and noncallable hook candidates retain the existing conservative
uncertainty boundary; this is not boolean evaluation or a runtime validity check.
Selection creates no calls. Disposal, iteration,
async iteration and later V phases remain staged.


Implicit conversions (V3w) share ordinary property lookup and receiver-correct
calls for `[Symbol.toPrimitive]`, `valueOf` and `toString`. All three are invoked
conservatively; only `toPrimitive` receives one `computed` hint argument.
Untagged substitutions, non-mutating arithmetic/bitwise/shift/relational
operators, unary `+`, `-`, `~`, admitted element/public-definition keys and the
`in` left operand participate. Loose `==`/`!=` converts an operand only when
its opposite may hold a non-null/undefined primitive or an unknown, including
late arrivals. Effect-free object/object
and object/null/implicit-undefined controls do not convert. Primitive origins
invoke nothing; RegExp literals use ordinary object conversion hooks. Tagged substitutions retain identity;
strict equality, logical operators, `!`, `typeof` and `void` add no conversions.
Operators keep their computed origin. A known `void` result retains that public
origin but cannot enable loose-equality conversion, including through aliases
and returns. A logical assignment shares one key conversion and hint identity
between its separate load and store. Hook returns do not refine key identity:
singleton string/number/symbol eligibility and dynamic widening stay unchanged.
Built-in termini, external calls/escapes, getters and key operand effects remain
visible. Computed object-pattern keys convert as other computed keys do (V4e); array
destructuring converts no key (V4e-2), and other protocols remain staged. Product analysis executes no
input. Full V3 and final resource/performance gates remain open.

Compound/update assignments (V3x) read admitted bindings or public properties,
convert through the shared hooks and store computed values through ordinary
assignment. All arithmetic (including exponentiation), bitwise and shift
compounds and prefix/postfix `++`/`--` are admitted through erased wrappers.
Compound and prefix results are the stored computed value. Postfix returns a
separate computed old numeric origin; its stored new origin has role
`write_back` at the same operator location. No numeric value is inferred.
Hook returns and raw operands do not become results or setter arguments.
Flow-insensitive binding/field reads may retain both original and stored
candidates. One evaluated key shares one conversion/hint across load/store;
separate evaluations remain distinct. Getter/setter, super, auto-accessor,
unknown-key and external-store behavior uses existing owners. Async
iteration, disposal and other staged protocols remain deferred.

Primitive property reads (V3y) admit known strings, numbers, booleans, bigints
and well-known symbols through their standard wrapper prototypes and
Object.prototype. Matching built-ins remain external reads/calls with ordinary
argument/callback escapes and unknown returns. Absent exact names contribute
no origin; dynamic keys retain external uncertainty. String length and in-range
canonical integer indices produce computed values at the read, never the input
string origin; indices count UTF-16 units. Computed receivers use the union of
primitive wrappers, including possible string own values, without inferring a
literal spelling or primitive type. Text and symbol keys stay distinct and
singleton/dynamic eligibility is unchanged. Known null/undefined (including void
aliases) and primitive writes retain explicit boundaries.
No wrapper heap, built-in summaries or numeric/string evaluator is implied.

## Authored private members (V3ab)

Authored `#private` fields, methods, getters/setters and auto-accessors in admitted undecorated classes retain lexical declaring-class identity, including nested outer names and distinct instance/static receivers. Private access consults only installed private elements on the actual receiver; it does not search public prototypes. Base private state can belong to derived instances, while a derived constructor has no base static brand. Replacement receivers and late initialization use the existing construction and replay paths. Invalid brands and private accessor operations missing a getter/setter retain located unsupported uncertainty; external receivers retain their uncertainty.

Private elements are not ECMAScript public property keys: public exact/dynamic access, unknown-key storage and public copying cannot address or enumerate them. This is language behavior, not a feature deferral. Conservative escape reachability still includes private state and callables. TypeScript `private`/`protected` modifiers remain erased public names. Private brand tests (`#name in receiver`) evaluate the operand and produce computed boolean origins without a private read or key conversion; they do not evaluate boolean constants.

Private field sites and field witnesses add `key_kind: "private"` and `key_class` (the declaring class's source location) beside the exact `key` and actual storage `owner`. Text prints the private name and declaring location. String and symbol output shapes are unchanged. Declaration selection projects existing readable storage without construction, initialization or an accessor call. Class-created private method functions and getter return slots remain readable before construction; this grants no receiver brand. Methods/getters support `--returns`; fields/auto-accessors and setters retain their existing rejection rules. The graph remains flow-insensitive: initialized receiver alternatives and earlier/later stores join, and uncalled bodies are collected. This is not temporal brand checking or runtime execution.

## Delete references (V3ac)

Value-flow `delete` produces a computed origin, evaluates bases/keys and key
conversion, and never reads the deleted property or invokes its getter/setter.
Inner reads and non-reference operands keep their effects. Erased wrappers and
optional references are admitted; optional branches join conservatively.
Storage candidates remain reachable after deletion. Invalid private/super or
binding deletes are located deferrals; a possibly external receiver's Proxy
trap receives the key, which escapes at the `delete`; a nullish base throws and
adds no unknown. Selection does not execute declarations. This does
not close full V3 or Capability F.

Optional delete chains guard only the receiver at each `?.`; a known nullish
`obj` short-circuits its continuation, and known nullish optional callees skip
dispatch. Parentheses end the chain; erased outer wrappers preserve the
deletion reference. A continuation whose base may be nullish throws at run
time and adds no unknown (V4b, row 9).


RegExp literals (V3ae) retain `literal` identity with ordinary object fields,
including exact numeric and well-known symbol keys. Own `lastIndex` starts as
one stable `computed` origin at the literal (`role: initial_value`, name
`lastIndex`); ordinary stores retain it alongside stored values without
conversion. Dynamic public operations share existing storage and private
isolation. RegExp/Object prototype reads and calls remain external even beside
an authored property. Getter-only prototype accessors such as `source` cannot
be replaced by direct assignment; class own definitions can shadow them.
A resolved `super` data store checks only the actual receiver’s own descriptor:
it can create an own field despite that receiver’s inherited RegExp accessor.
Successful data stores record candidate own-data existence. A store that ran
before that own data existed is not run again (V4p-1), so it can miss the own
field it would then have written. These candidates do not prune
alternative inherited setters; explicit definitions retain their shadowing rule. Reserving a field for a read
does not define it; getter-only rejection waits for descriptor propagation.
Own data does not exempt a write that the storage classifier still defers,
including function `name`/`length` on constructor replacement receivers.
Nonconfigurable `lastIndex` redefinition remains an explicit boundary. Delete
keeps monotone storage and a computed result, without inferring success (strict
delete of `lastIndex` throws). Construction replacements, private stamping,
conversion hooks and escape traversal use the same object owners. No matcher,
method summary or intrinsic `RegExp` constructor is admitted; Promise remains V4.
