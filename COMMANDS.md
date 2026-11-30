# `tsparse` CLI Commands Reference

`tsparse` parses TypeScript 7 and TSX into a compiler-style JSON AST, and navigates, queries, and edits declarations across files and `tsconfig.json` projects. It builds and runs on macOS and Linux only.

> For full flag rules, failure codes, and exit tables per operation, run `tsparse --OP --help` or see [docs/cli-reference.md](docs/cli-reference.md).

---

## Quick Index

| Category | Flag / Command | What it does |
| --- | --- | --- |
| **Parse & Validate** | *(no operation flag)* | Parse a TypeScript/TSX file or stdin into a TypeScript 7 JSON AST. |
| | `--check` | Validate syntax only and print a one-line verdict instead of the AST. |
| **Navigate** | `--outline` | List a file's declarations in source order, indented by containment. |
| | `--show` | Print one declaration's exact source with original line numbers. |
| **Project Queries** | `--type` | Inspect the type (and optional structural graph) of a declaration or token. |
| | `--references` | Group declarations and occurrences of a symbol or member across a project. |
| | `--constructs` | List the object literals that construct a type, and the properties each lacks. |
| | `--value-flow` | Trace runtime sources or sinks through bindings, array-length conversion effects, compound/update write-back, primitive property reads, ordinary calls and construction, instance prototype lookup, object methods and own accessors, public and authored private class auto-accessor backing storage, lexical private fields/methods/accessors and brand tests, receivers and lexical arrow `this`, plain-object fields and array elements; deferred effects are located unknowns. |
| **Edit Code** | `--replace-body` | Preview replacing the body of a function, method, constructor, accessor, or arrow. |
| | `--insert-after` | Preview inserting statements after a selected declaration's statement. |
| | `--edit-batch EDITS` | Preview multiple edits from a JSON batch file against the original files. |
| | `--apply PLAN` | Write a saved edit plan's exact bytes after verifying file contents and identity. |
| **Service & Health** | `--references-status` | Report the state of the project's background service without loading or refreshing. |
| | `--references-stop` | Stop the project's background service and release its cached snapshot. |
| | `--references-serve` | Run the project's service in the foreground until idle. |
| | `--doctor` | Check build capabilities, environment variables, runtime directory, and service state. |
| **Meta** | `-h, --help` | Print the operation index, or `tsparse --OP --help` for one operation (`--json` for JSON). |
| | `-V, --version` | Print the version and build stamp (`tsparse 0.1.0 (build ...)`). |

---

## 1. Parse & Validate

### Parse (`tsparse [FILE|-]`)
Parses one TypeScript file or stdin (`-` or omitted) into a TypeScript 7 compiler-style JSON AST. `.tsx` and `.jsx` filenames enable JSX automatically; pass `--tsx` to enable JSX for stdin or other filenames.

```sh
tsparse [--tsx] [--check] [--pretty] [-o OUTPUT] [FILE|-]
```

- **`--check`**: Validate syntax only; prints `ok: FILE parses as TypeScript 7 (jsx: off|on)` on stdout instead of the AST.
- **`--tsx`**: Enable JSX parsing when the filename does not end in `.tsx` or `.jsx`.
- **`--pretty`**: Pretty-print the JSON AST.
- **`-o, --output OUTPUT`**: Write the AST to `OUTPUT` instead of stdout.

**Examples:**
```sh
tsparse --pretty src/example.ts
tsparse --check src/example.ts
printf 'const x: number = 1;' | tsparse --check
```

---

## 2. Navigate Declarations

Navigation commands work on a single file (no project loaded) or with `--project TSCONFIG` (queries the project's searched files via the background project service, or in-process with `--direct`).

### `--outline`
Lists one file's declarations in source order (`LINE:COLUMN kind signature`), indented by containment. Imports are grouped one line per import declaration.

```sh
tsparse --outline FILE [--project TSCONFIG [--direct]] [--depth N|all] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--depth N|all`**: Nesting levels to display (default `2`; `all` shows every level). Hidden child counts are noted inline.
- **`--limit N|all`**: Cap displayed entries (default `200`; removed when writing to `-o` without `--limit`).

**Examples:**
```sh
tsparse --outline src/host.ts
tsparse --outline src/host.ts --depth all --limit all
tsparse --outline --project tsconfig.json src/host.ts --json -o outline.json
```

### `--show`
Prints a single declaration's exact source with original 1-based line numbers. Overloads, merged declarations, and shadowed locals remain distinct; ambiguous matches exit `1` and list each candidate's `FILE:LINE:COLUMN` and qualified selector.

```sh
tsparse --show (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--project TSCONFIG [--direct]] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--name NAME`**: Select by exact declared name or dotted containment path (e.g., `RunHost.run`). With `--project`, `FILE` is optional and searches all project files when omitted.
- **`--at [FILE:]LINE:COLUMN`**: Select the declaration whose name or anchor is at the 1-based line and UTF-16 column.
- **`--limit N|all`**: Cap displayed declaration lines (default `400`) and ambiguity candidates (default `50`).

**Examples:**
```sh
tsparse --show --name createRunHost src/host.ts
tsparse --show --project tsconfig.json --name RunHost.run
tsparse --show --at src/host.ts:42:10
```

---

## 3. Semantic Project Queries

Project queries require an explicit `--project TSCONFIG` (no ancestor directory search). They automatically start and reuse a per-project background service that rebuilds when inputs change; pass `--direct` to run in the CLI process instead. Project loading reads only regular files: a source, `tsconfig.json`, or `package.json` that is a pipe, device, or socket is refused with `PATH: not a regular file` (exit `2`), never read.

Demanded JSX dependencies, including contextual JSX, use `jsx_typing_required`. Partial search gaps name excluded locations, not proven matches; other unsupported dependencies keep their distinct reasons. Resource and internal failures still end the whole query.

### `--type`
Inspects the type of a selected declaration (`--name`) or token (`--at`) in a project. `--type --at` at a use site follows the compiler's control-flow narrowing; declaration selection (`--name` or a declaration anchor) asks the declaration's type. Member receivers and construction dependencies use the same narrowing behavior. Unsupported or invalid/recovery dependencies remain explicit; resource and internal failures remain whole-query failures. `--value-flow` provides the bounded runtime relationship query described below.

```sh
tsparse --type --project TSCONFIG (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--direct] [--expand [--depth 0..32]] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--expand`**: Include a bounded structural graph of the type.
- **`--depth 0..32`**: Number of type edges to expand when `--expand` is set (default `3`).
- **`--limit N|all`**: Cap ambiguity candidates (default `50`).

**Examples:**
```sh
tsparse --type --project tsconfig.json --at src/host.ts:42:10
tsparse --type --project tsconfig.json --name createRunHost --expand --depth 2 --json
```

### `--references`
Finds and groups all declarations and occurrences of a symbol across a project, following import/export aliases and keeping shadowed bindings in separate groups.

```sh
tsparse --references --project TSCONFIG (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--direct] [--calls] [--no-tests] [--file FILE] [--limit N|all] [--json] [--pretty] [-o OUTPUT]
```

- **`--name NAME`**: A bare name (e.g., `run`) searches lexical declarations, imports, and export aliases and notes any unsearched members; a dotted name (e.g., `RunHost.observe`) searches a member by resolved receiver type. Optional `FILE` operand narrows candidate declarations to `FILE`.
- **`--at [FILE:]LINE:COLUMN`**: Select the identifier at the given position.
- **`--calls`**: Keep only direct call, `new`, and tagged-template occurrences.
- **`--no-tests`**: Omit occurrences in test files while keeping the selected declarations.
- **`--file FILE`**: Filter occurrences to `FILE` without narrowing candidate declarations.
- **`--limit N|all`**: Cap displayed occurrences across groups (default `200`).
- **`--pretty`**: Alone or with `--json`, emits the indented JSON result document.

**Examples:**
```sh
tsparse --references --project tsconfig.json --name run
tsparse --references --project tsconfig.json --name RunHost.observe --calls --no-tests
tsparse --references --project tsconfig.json --at src/app.ts:12:8 --pretty
```

### `--constructs`
Lists the object literals whose contextual type constructs the selected interface, class, or type alias (per union alternative, generic instantiations included), and the properties each does not certainly provide, optional ones included. Presence is the compiler's model of the literal: `absent`, or `unknown` through optional or conditional spreads, index signatures, or `any`. By default it examines the literals with a member naming one of the target's keys, or with no named member (`{}`, only spreads, only computed names); the header reads `N of M literals examined`, and a line counts the rest.

```sh
tsparse --constructs --project TSCONFIG (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--direct] [--missing KEY] [--all-literals] [--no-tests] [--file FILE] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--name NAME`**: The declaration to construct, by `--show`'s selectors; optional `FILE` narrows the candidates.
- **`--missing KEY`**: Keep only the sites whose constructed type declares the string key `KEY` (compared exactly; `''` is a key) and that do not certainly provide it. A key the target does not declare as a string key fails with `UnknownProperty` (exit `1`).
- **`--all-literals`**: Examine every literal, also those whose named members name only keys the target does not declare (for example a type assertion such as `{other: 1} as Options`, a union member those keys choose, a union context with a member accepting any key such as `View | {}`, or an excess-property error). Several times slower on a large project; narrow it with `--file` or `--no-tests`. A target with an index signature, an empty alternative, or the global `Object` as an alternative always examines every literal.
- **`--no-tests`**: Skip the literals in test paths.
- **`--file FILE`**: Keep only the sites in `FILE`.
- **`--limit N|all`**: Cap displayed sites (default `200`), lacking properties per construction (default `20`), and gaps (default `50`).

**Examples:**
```sh
tsparse --constructs --project tsconfig.json --name RunView
tsparse --constructs --project tsconfig.json --name RunView --missing lane --no-tests
tsparse --constructs --project tsconfig.json --at src/views.ts:12:18 --file src/fixtures.ts --json
tsparse --constructs --project tsconfig.json --name Options --all-literals --json -o sites.json
```

---

## 4. Edit Declarations

Editing is two-phase: preview commands (`--replace-body`, `--insert-after`, `--edit-batch`) validate syntax, comment directives (`@ts-ignore`/`@ts-expect-error`), and JSDoc attachment, print a unified diff, and never modify source files. Passing `--plan PLAN` saves the prepared edit batch to a new file, which `--apply PLAN` then writes atomically.

### `--replace-body`
Previews replacing the complete body (`{ ... }` block, or expression for an arrow function) of a selected function, method, constructor, accessor, or function-initialized variable/property.

```sh
tsparse --replace-body (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) --from FRAGMENT [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--from FRAGMENT`**: File containing the replacement body (`-` for stdin).
- **`--plan PLAN`**: Save the prepared edit plan to a new file `PLAN` for `--apply`.
- **`--limit N|all`**: Cap ambiguity candidates (default `50`) and diff lines per file (default `400`).

**Examples:**
```sh
tsparse --replace-body --name start src/host.ts --from body.ts
tsparse --replace-body --project tsconfig.json --name RunHost.start --from body.ts --plan start.plan.json
```

### `--insert-after`
Previews inserting complete statements after the statement designated by the selected declaration (in its file, block, namespace, or case clause).

```sh
tsparse --insert-after (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) --from FRAGMENT [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--from FRAGMENT`**: File containing the statements to insert (`-` for stdin).
- **`--plan PLAN`**: Save the prepared edit plan to a new file `PLAN` for `--apply`.

**Examples:**
```sh
tsparse --insert-after --at src/host.ts:3:7 --from helpers.ts
tsparse --insert-after --project tsconfig.json --name projectRunHalts --from helpers.ts --plan insert.plan.json
```

### `--edit-batch`
Previews multiple `replace_body` and `insert_after` edits from a JSON file, selecting and preparing all edits together against the original files.

```sh
tsparse --edit-batch EDITS [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`EDITS` format**: `{"edits": [{"operation": "replace_body"|"insert_after", "name"|"at": "...", "file": "...", "fragment"|"from": "..."}]}`.

**Example:**
```sh
tsparse --edit-batch edits.json --project tsconfig.json --plan batch.plan.json
```

### `--apply`
Writes a saved plan's exact bytes to disk after verifying that every target file still matches its original bytes and identity. Rolls back all modified files if a later replacement fails.

```sh
tsparse --apply PLAN [--json [--pretty]] [-o OUTPUT]
```

**Example:**
```sh
tsparse --apply batch.plan.json
```

---

## 5. Service Administration & Diagnostics

`--references-status`, `--references-stop`, and `--references-serve` manage the background project service that answers all `--project` queries (`--references`, `--type`, `--constructs`, `--outline`, `--show`, and project edits).

### `--references-status`
Reports whether the project's service is running, its PID, snapshot generation, build stamp, remaining idle time, and active memory/timeout limits. Does not load the project, check freshness, or reset the idle timer.

```sh
tsparse --references-status --project TSCONFIG [--json] [--pretty] [-o OUTPUT]
```

### `--references-stop`
Stops the project's background service and frees its cached snapshot (`stopped: pid N` or `no service: TSCONFIG`). Stop the service after changing `TSPARSE_MAX_MEMORY_MB` or `TSPARSE_QUERY_TIMEOUT_MS` so the next query starts with the new limits.

```sh
tsparse --references-stop --project TSCONFIG
```

### `--references-serve`
Runs the project's service in the foreground (for process supervisors) until its idle timeout expires.

```sh
tsparse --references-serve --project TSCONFIG
```

### `--doctor`
Runs read-only health checks on what project queries depend on (loads nothing, starts nothing). Without `--project`, checks build capabilities, `TSPARSE_*` environment variables, and the runtime directory (`0700` permissions and socket path length). With `--project`, also checks `tsconfig.json` readability, service status, and whether a running service's inherited limits differ from the current environment.

```sh
tsparse --doctor [--project TSCONFIG] [--json [--pretty]]
```

---

## Shared Flags, Environment Variables & Exit Codes

### Shared Output & Meta Flags

| Flag | Description |
| --- | --- |
| `--json` | Emit one structured JSON result or error document on stdout or `-o` (stderr remains empty). |
| `--pretty` | Indent JSON output. Valid alone on `parse`, `--references`, and `--references-status`; requires `--json` elsewhere. |
| `-o, --output FILE` | Write output to `FILE` instead of stdout. Removes default display `--limit` caps when `--limit` is omitted. |
| `--limit N\|all` | Override default display caps (`200` occurrences/outline entries, `400` show/diff lines, `50` candidates). |
| `-h, --help` | Print general help, or combine with an operation flag (`tsparse --references --help`) for operation help. |
| `-V, --version` | Print `tsparse` version and build stamp. |

### Environment Variables

| Variable | Default | Description |
| --- | --- | --- |
| `TSPARSE_MAX_MEMORY_MB` | `6144` | Positive integer MiB memory ceiling for read-only queries. |
| `TSPARSE_QUERY_TIMEOUT_MS` | `60000` | Positive integer millisecond deadline for read-only queries. |
| `TSPARSE_SERVICE_IDLE_SECS` | `600` | Positive integer idle timeout in seconds before a background service exits. |
| `TSPARSE_SERVICE_DIR` | `/tmp/tsparse-<UID>` | Private runtime directory (must be owned by current user with mode `0700`). |

### Exit Codes

| Code | Meaning |
| --- | --- |
| `0` | **Success:** Complete answer, valid syntax (`--check`), edit preview generated, or plan applied. |
| `1` | **No complete answer:** Syntax/analysis error, ambiguous or missing selection, partial result, rejected edit, stale plan, or doctor finding. |
| `2` | **Usage / I/O / transport error:** Invalid CLI flags, unreadable file, position outside file, file outside project, service unreachable, or failed write/rollback. |

## Runtime value relationships

A path through a project function's locals returns to the call it entered by. Shared storage and dispatch through a parameter or field can combine callers. Witnesses show possible flows and do not prove execution.

```sh
tsparse --value-flow --project tsconfig.json --name value --sources
tsparse --value-flow --project tsconfig.json --at src/app.ts:8:19 --sinks
tsparse --value-flow --project tsconfig.json --at src/app.ts:7:20 --sources
tsparse --value-flow --project tsconfig.json --name identity --returns --sources --json -o flow.json
```

Exactly one direction is required. Ordinary parameters use `--at`; type-only
selections are refused. `--returns` addresses the selected function
declaration's own returns; variables, parameters and setters are refused, and
deferred callables are located unknowns. For a function expression or arrow,
trace a call's value with `--at` on its closing parenthesis. Declaration-file bindings are external.
Every answer states `closed_project`. Implicit undefined is excluded, and
computations create new origins. Object literals have one field per
allocation and exact key, shared by every alias: literal members, shorthand,
`=` and logical assignments write it, and dot, literal-key or value-resolved element reads read it.
For element access, an identifier/property-access key with one string/number
literal origin uses its exact name; another origin widens to dynamic. Other
key expressions are dynamic without constant evaluation. Dynamic reads include
public fields/elements, getter results and built-in uncertainty; writes feed
unknown-key storage/array elements and retain setter and special-store effects.
Exact reads and declaration projections include relevant unknown stores.
Unknown-key fields have `role: "unknown_key"`, an actual `owner` and no `key`;
witnesses use `unknown_key_store` / `unknown_key_load`. Computed public object/class data, methods, getters/setters, fields and auto-accessors use these same key rules. Definitions retain their own storage and initialization semantics; they do not become assignments. Dynamic data uses unknown-key storage, while descriptor callables and generated backing stay separate. Brackets project solved readable storage (including later alias writes), and the interior selects the key expression. Selection creates no calls or construction; method/getter returns and setter/field refusal rules remain unchanged. Computed __proto__ definitions are ordinary keys; the noncomputed object prototype-initializer form remains deferred. Descriptor collisions and definitions that may target language-created nonconfigurable properties (class/function prototype, array length and legacy function properties) retain explicit uncertainty. Well-known symbol reads require the configured library global Symbol binding. Singleton symbol keys use distinct named storage; symbol fields and witness steps add key_kind symbol and display bracketed canonical names. Implicit instanceof looks up Symbol.hasInstance by RHS value and calls authored hooks with RHS as this and LHS as argument zero. Its result stays computed; hook transfers and effects remain. Reads retain inherited alternatives beside own definitions; stores still stop at own definitions. Only the implicit Function.prototype hasInstance branch transfers and escapes nothing. Explicit built-in reads/calls, external RHS, opaque bases and escaped receiver state retain external uncertainty. Primitive RHS and noncallable hooks retain conservative uncertainty. Implicit conversions for untagged substitutions, non-mutating numeric/bitwise/shift/relational operators, unary plus/minus/tilde, admitted property keys and the in left operand call toPrimitive (one computed hint), valueOf and toString (zero arguments) with the candidate receiver. All three are called conservatively. Loose equality converts only when the opposite may be a non-null/undefined primitive or unknown, including late values. Primitive origins invoke nothing; RegExp literals use ordinary object conversion hooks. Operator results stay computed and hook returns do not refine key identity. Known void results cannot enable loose equality. Logical assignments share one key conversion and hint between their separate load and store. Tagged substitutions and strict/boolean/logical controls add no conversions. Built-in and external effects remain. Compound arithmetic (including exponentiation), bitwise and shift assignments and prefix/postfix updates read admitted references, invoke shared conversions and store computed values. Compound/prefix results are the stored value; postfix returns a distinct computed old numeric origin, with role `write_back` marking the stored new origin at the same site. Hook returns and operands do not replace computed results. Binding/field reads may retain original and stored candidates. One evaluated key shares its conversion/hint across load/store. Primitive reads admit known string, number, boolean, bigint and well-known symbol wrappers plus their union for computed origins. Exact built-in members are external; absent exact names contribute nothing. String length and valid UTF-16 indices are computed at the read, never input origins. Dynamic reads retain external uncertainty and possible string own values. Nullish receivers including void aliases and primitive writes keep explicit boundaries. RegExp literals retain literal identity with ordinary named/numeric/symbol fields and writable own lastIndex initialized to a stable computed origin. Prototype reads/calls stay external under shadows; getter-only prototype writes and nonconfigurable lastIndex definitions retain explicit boundaries. Class own overrides, actual receivers, private stamping and conversion hooks share object operations. Delete remains monotone without predicting success. No matcher, method summary or intrinsic RegExp constructor. Automatic iteration and disposal remain staged. Other symbol/private identities and decorators remain deferred (array destructuring is modeled, V4e-2).
Select a read's name (`--at`, the value it yields), a `=` target's name or
`]` (the value it is assigned), or the binding a read initializes. A
literal's data member or shorthand (`--at`, or `--name` where the catalog
lists it; it lists no shorthand) selects its own field: every value stored under the key through
any alias, and its reads. A computed name's `[` or `]` (`--at` only; the
catalog lists none) selects its member the same way; inside the brackets
selects the key expression. Deferred class forms and noncomputed object prototype initializers stay
deferred. A field sink names its `key` and
`owner` allocation. `Object.prototype` key reads are `external_code`
unknowns; other absent keys add no origin. Each array literal owns one
`elements` slot, which every numeric key (`0`, `"0"`, `1.5`) addresses:
indices merge, so `arr[0]` reports every value stored at any index of that
array. Other keys (`"01"`, `"1.0"`, `extra`) are its named fields.
`Array.prototype` and `Object.prototype` key reads are `external_code`
unknowns, so calling one is an external call, except that `push`, `map`,
`filter`, `find`, `forEach`, `some`, `every`, `flatMap`, `slice`, `flat()`,
`includes`, `indexOf` and `join` on an array the project created (a literal,
a rest array or an `array_method_result` array one of them returned) carry
values as their ECMA-262 definitions do (V4h-1): `push` adds its arguments
to the elements, a callback receives each element, a `computed` index and
the array (`thisArg` as `this`), and `map`, `flatMap`, `filter`, `slice` and
`flat()` return a new array per call site.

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
the unknown at the call. Other built-in calls keep their external boundary.

`arr.length` is `computed`,
and a `length` write stays deferred. An array-literal spread, `for … of` and
an array pattern iterate an array into its elements, index-insensitive (every
element of a pattern receives every element), with a rest element a new
`rest` array of them. Unmodeled iterables yield the iteration's located unknown. An object pattern element (in a declaration, a parameter or an assignment) reads its key on the matched value, getters invoked, and its default applies only where that read may be `undefined`; object rest is a new `rest` object holding the other own properties, and an object spread (a JSX spread attribute included) copies its operand's own properties as own data, getters invoked, so an own `"__proto__"` key stays a field. An elements sink names its `owner` and has no `key`. A call's
spread argument (`f(head, ...xs)`) passes the elements of each array literal,
rest array, `template_strings` array or `template_raw` array `xs` holds,
never the array, through a `spread` step: arguments
before the first spread keep exact positions, while the spread's elements
and later arguments may reach every parameter from the count of ordinary
arguments before them on, and their `argument` steps carry no `index`.
Spreading any other value is a located effect at the spread; an external
call's result (`arr.slice()`) or an unexamined global carries its
uncertainty at that call or identifier instead. A tagged template
(`` tag`a${x}` ``) is an ordinary call: the tag receives its site's
`template_strings` array as argument 1 and each substitution unchanged,
never converted to a string, as arguments 2 onward, and the call's value is
the tag's return (`--at` on the closing backtick). Each template site has
one `template_strings` and one `template_raw` array at its backticks, shared
by its executions; the strings array's `raw` field holds the raw array, and
both hold the literal pieces as `computed` values, except an invalid
escape's cooked piece. Untagged substitutions use conversion hooks; primitive-only
substitutions add no conversion calls. Tagged templates in optional chains stay
deferred. `complete` exits 0; located
unknowns make an answer `partial` (exit 1), including possible effects of
unused unsupported operations. A property write through an external or
non-object receiver, such as `a.__proto__[0] = f` (which writes
`Array.prototype`), is such an effect whatever it stores. One deferred site
with an unclosed affected domain makes every answer partial and lists every
deferred site and call; absence then means unknown. Ordinary synchronous
external calls, reads and escapes use located relations over results, owned
storage, callbacks/captures, shared bindings and public prototype consumers.
An independent local literal can remain complete. Immutable bindings retain
their value identity while their held objects may escape. Deferred V4 forms,
eval and unresolved captures retain the global fallback; with is a whole-input
binding refusal. Facts remains eager; this refinement proves no performance gain. JSON/text, `-o`, service and `--direct` use the shared delivery
contract.

Ordinary object methods create function origins in their literal's exact
keyed field. Selecting a method declaration addresses that field and its other
stores; `--returns` addresses only that method's return slot. Calls and tags
through property references pass the actual object, function or modeled array into the
non-arrow function's `this` destination with a `receiver` witness at the call.
Arrows capture the enclosing non-arrow slot, including returned/nested arrows.
Parentheses and erased wrappers preserve call references; comma, assignment,
logical and conditional callee values do not. Free/global/boxed and top-level
`this` remain located unknowns; unused unknown receiver bindings alone are not
effects. An async call's value is the function's `async_result`, which `await`
(PromiseResolve) and an async `return` (thenable resolution) resolve to its
returns unless a `then` or `constructor` that may be project or external code
makes the site a deferral; generator calls remain deferrals at the call.

Own object-literal getters and setters at exact keys use ordinary call transfer.
Reads return getter values; writes pass the assigned value to the setter and
keep it as the assignment result. `getter`, `setter`, `receiver` and `argument`
witnesses explain those transfers. Definitions never expose descriptor functions
as property data. Getter-only writes create no data property; setter-only reads
have implicit undefined. Use `--at` on the access name or closing `]`, or select
an admitted getter with `--returns`. Setter returns are refused. Accessor names
select the owning property's readable value: getter-return sources and existing
read destinations. Both names of a pair share the same field; setter input stays
at its parameter/assignment. A setter-only read has no origin. Selection creates
no call or receiver and preserves uncertainty. Computed brackets select the field,
interiors the key expression; computed names have no catalog entry. See [accessor rules](docs/value-flow.md#own-object-accessors)
for parameter admission, exported entry and staged descriptor cases.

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
expression shares fixed/rest/default/spread argument entry and passes its
instance as `this`. Each new site owns one `instance` origin and a `constructed`
sink for admitted constructor values; arrows/methods stay nonconstructible after
prototype stores. Results retain the instance plus only object-valued explicit
returns, including functions, arrays and regexp objects. Ordinary `--returns`
still includes primitives. Select at `new` or the terminal `)`.

Internal links follow automatic, replacement and late prototype candidates,
without copying prototype identity into instance values. Primitive prototypes
use Object.prototype fallback; unknown/unmodeled candidates stay explicit.
Inherited methods/getters/setters keep the original receiver; data writes target
its own fields. Candidate branches accumulate without shadow pruning, so an
automatic data branch can coexist with replacement accessors. Receiver/return
slots still merge calls to the same constructor. Object-literal `super`,
bound/native construction and `new.target` remain deferred.

A slot that more than 256 distinct values reach (counted by where each is
created), such as a generic helper's parameter or a callback registry, keeps
256 and reports one `too_many_values` unknown at its own location. A value that arrives later is not followed past
it; an answer through the slot is `partial` and names it, and calls, reads,
stores and awaits that meet its values name it too. Select a value nearer the
point of interest, or read the helper.

This query scans the whole searched universe on each request. It has no
measured cost claim or `--limit`; do not issue it in loops. The dynamic oracle
checks the repository's authored fixtures (V2, V3a, V3b, V3e, V3g, V3h, V3i, V3j, V3k, V3m, V3n, V3o, V3p, V3q). The
iteration other than of arrays and JSON values, V4–V5 runtime breadth/escape
precision, V7 graph budgets and V8 display caps/remaining
refresh proof remain open. See [the bounded contract](docs/value-flow.md).


Undecorated base classes share constructor argument/receiver entry and
per-new-site instance results. Exact instance callable members use prototype
storage; static ones use class storage. Class values reject ordinary calls/tags.
Select a class name for its object, or its constructor with `--at` at the catalog
anchor/constructor token. Class/constructor `--returns` traces existing new results
without creating execution. Method/accessor roots use the ordinary field/return
rules. Ordinary public-key fields, identifier parameter properties and static
blocks initialize the actual instance/class receiver, including lexical arrows.
TypeScript options decide own definitions versus assignments; definitions bypass
setters. Field declaration roots project existing owning storage, including later
stores, without constructing instances or including unrelated final return objects.
Parameter uses remain lexical; field `--returns` is refused even for arrows.
Decorators and ECMAScript private/symbol
keys remain deferred.
See [base-class behavior](docs/value-flow.md#base-classes-and-callable-members-v3o).

Class inheritance (V3q) resolves `extends` by runtime values, with distinct class
and prototype chains. Implicit derived constructors forward arguments and explicit
`super(...)` shares construction entry. Base replacements can receive derived
fields; unrelated final return objects do not. Exact class `super` reads, stores,
methods and accessors use the lexical base and actual receiver, including static
contexts and arrows. Field roots include actual subclass owners; selection invokes
nothing. External bases retain external entry/escape; null heritage/prototype
chains and invalid heritage remain explicit unsupported boundaries.
See [inheritance and super](docs/value-flow.md#class-inheritance-and-super-v3q).

Public auto-accessors use distinct backing storage per declaration and initialized
receiver. Declaration roots project existing values without execution; field
`--returns` remains refused. Transformed static accessors follow TypeScript 7.0.2
class receivers; ESNext native syntax and hoisting modes can use dynamic `this`.
Missing backing/brand cases stay located unknowns after initialization propagation;
late reads/writes replay when backing arrives. Normalized descriptor collisions
and data definitions replacing an existing accessor are located unsupported
effects, seen by the lookups that run after them (V4p-1); whole duplicate-member loader failures remain unchanged. See
[bounded support](docs/value-flow.md#public-auto-accessor-storage-v3r).

Authored private members use declaring-class identity and actual initialization receivers. Private keys carry `key_kind: "private"` and `key_class` beside their exact name and storage owner. Public dynamic keys cannot address them. See [private-member behavior](docs/value-flow.md#authored-private-members-v3ab).

Object-literal method/accessor `super` properties use the lexical Object.prototype
terminus and actual invocation receiver, including arrows and moved methods.
Own fields are excluded from base lookup; built-ins and prototype mutation retain
external uncertainty. See [value-flow](docs/value-flow.md).

Array length writes on actual array receivers invoke shared conversion hooks on the RHS.
Exact and dynamic keys, super data stores, late receivers and replacement field
initialization follow the ordinary property owners. Plain object length fields do
not convert. Length reads stay computed; RHS assignment identity and existing
element origins remain intact. Two numeric conversions are represented as possible
hook calls, without repetition/order simulation, numeric evaluation or removal.
Incompatible field-definition descriptors retain their explicit failure boundary.
