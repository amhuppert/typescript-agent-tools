# Type and member queries

Use one explicit TypeScript project for either query:

```sh
tsparse --type --project tsconfig.json src/runs/host.ts:createRunHost,42
tsparse --type --project tsconfig.json --name createRunHost --expand
tsparse --type --project tsconfig.json --at src/runs/host.ts:42:10 --expand --depth 3
tsparse --references --project tsconfig.json --name RunHost.observe --calls --no-tests
tsparse --references --project tsconfig.json --at src/runs/host.ts:42:10 --json
```

`--direct` loads a fresh project in the CLI process. Otherwise macOS and Linux
use the existing project service. Each request checks for changed inputs before
answering; semantic checker state is fresh per request. A warm service retains
the project snapshot, not a history-dependent checker session.

## Selection

Both take one or more [selectors](navigation.md#selectors), such as
`FILE:NAME`, `FILE:LINE` and `NAME`, or one of the flags `--at` and `--name`.
Several selections print a section each, all from one state of the project. The
line that counts them names as `cut` each type whose summary or expansion left
out details. A line asks about the innermost declaration around it.

Positions use one-based lines and UTF-16 columns. `--at LINE:COLUMN FILE` and
`--at FILE:LINE:COLUMN` are equivalent. `--name` uses exact declaration names;
a dotted selector follows declaration containment, and otherwise finds a [member
through a type](references.md#members-through-a-type). Such a member has the type that it
has there, at the position of its declaration: `Conversation.promptCount` is `number`
where `Conversation` is inferred from a schema, whose own `promptCount` is a `ZodNumber`.
An optional FILE narrows candidates. Ambiguous selectors return candidates rather than choosing one;
`--type` lists at most 50 of them unless `--limit N|all` or `-o` says
otherwise, counts every one, and ends a cut with the command that lists the
rest, as show does ([display limits](navigation.md#display-limits)).
Positions inside JSON modules are not selectable.

`--type --at` at a use site follows the compiler's control-flow narrowing; declaration selection (`--name` or a declaration anchor) asks the declaration's type. Member receivers and construction dependencies use the same narrowing behavior. Unsupported or invalid/recovery dependencies remain explicit; resource and internal failures remain whole-query failures. Interprocedural runtime value relationships are not implemented.

For references, a bare name keeps lexical selection across matching declarations
and aliases. Its `unsearchedMembers` suggestions identify matching catalog members
outside that question. A bare name that only members have selects
[by them](references.md#misses). Use a dotted member selector, by containment or
[through a type](references.md#members-through-a-type), or a member declaration/use
position to ask the semantic question. Receiver types and native symbol
relationships establish member identity; matching spelling alone is insufficient.
A parameter property's name selects the lexical parameter, while its first
property-producing modifier anchors the property. `--type` answers the same at
either.

### Import types

An anchor on the final name of a type reference (`Box` in `Box<string>`) or of a
one-name import type (`Box` in `import("./lib").Box<string>`) reports the whole
type with its arguments. The names of a longer qualifier
(`import("./lib").Outer.Inner.Leaf`) are not type anchors (`UnsupportedTarget`).

`import("…")` and `typeof import("…")` types resolve as TypeScript 7 does, through
aliases, `export =`, type arguments and a `resolution-mode` attribute. One that
TypeScript rejects is a located failure (exit 1), never an `any` answer. A missing
module, a missing qualifier name (`namespace has no exported member`), a module
used as a type or value that it is not, a circular alias and a non-string argument
fail at TypeScript's diagnostic position. An alias that resolves to nothing fails
at the import type. An import type of a JavaScript `module.exports = name` module
follows its `export=` as it does `export =`. A type qualifier that `name` does not
export is then looked up among the module's own exports, which hold none, since the
JSDoc `@typedef` exports that such a module could add are refused at loading. So it
fails as a missing qualifier.

Member references find occurrences inside `typeof import("…")` qualifiers
(`value.nested` in `typeof import("./lib").value.nested`), and a candidate inside a
failing import type is a gap. Such a qualifier name is not a selectable seed: select
the member by its declaration or by a dotted `--name`, also one [through a
type](references.md#members-through-a-type).

An `import("…")` or `import.defer("…")` call is the promise of its module's type,
with TypeScript's synthetic default for a module without one
(`checkImportCallExpression`), and `Promise<any>` when its argument is no string
literal. A module that is missing is a located failure.

### A missing module

An import that leads nowhere does not keep a project from answering. A type that
needs nothing of the missing module is complete, exit 0, and says nothing about the
module: a type is no claim about the whole project. Where the type needs it, the
answer is a failure at the import that leads nowhere, with exit 1, and names what is
missing:

```text
src/app.ts:1:22: cannot resolve "src/draft"
```

- TypeScript has its error type there, which prints as `any`. Here neither `any` nor
  `unknown` stands for a missing module, whether the name is annotated, inferred, a
  base class or a part of an intersection.
- In a [table of members](#the-members-of-a-type), a member that needs the module keeps
  its row with that reason, the others have their types, and the answer is partial. A
  base class or a part of an intersection from the module may have members of any name,
  so the first row says that members may be missing:

  ```text
  src/app.ts:4:14 class Derived: Derived — members may be missing: cannot resolve "src/draft" (src/app.ts:1:22)
  src/app.ts:4:37 property mine: number
  ```
- A mapped type over a type of the module, as `Partial<Draft>`, has no known key, so it
  has no row, where TypeScript goes on with an index signature. The first row gives the
  reason in place of a type that would be written with `any`.
- A name that a barrel does not export otherwise may come through a missing
  `export * from "./draft"` in it, so it fails and names `./draft`. A name that the
  barrel exports itself does not.
- After `import * as ns from "./part"`, where `./part` has `export { a } from "./draft"`,
  `ns.a` fails and every other export of `./part` has its type. `keyof typeof ns` fails,
  because `a` may be a type and so no key. Of a CommonJS module that an ES module
  imports so, which gets a `default` that it does not declare, `ns` fails with all of
  its members.
- A module that an ambient `declare module "x"` provides is not missing.
- An expression that reads a value of the module fails as a whole, also where its type
  would be the same whatever the value is, as `` `${value}` `` and `!value`, and an object
  literal with such a value fails with all of its members.

## The members of a type

`--type --expand` without `--depth` prints the selection, as `FILE:LINE:COLUMN KIND NAME:
TYPE`, and a row of the same form for each member. Here `Conversation` is
`Pick<Fields, "id" | "turns" | "open">`, and `Fields` an interface above it:

```text
$ tsparse --type --expand --project tsconfig.json src/conversation.ts:Conversation
src/conversation.ts:6:13 type Conversation: { id: string; readonly turns: number; open?: boolean | undefined; }
src/conversation.ts:2:3 property id: string
src/conversation.ts:3:12 property readonly turns: number
src/conversation.ts:4:3 property open?: boolean | undefined
```

The members are those that TypeScript gives the type (`getPropertiesOfType`), in its
order: the inherited ones of a class or an interface after its own, every part of an
intersection in one list, and what a mapped type, `Pick`, `Omit` or an inferred type
makes. The name of a class stands for its instance side, and `typeof C` for its static
side. A generic type without arguments has its own parameters in the types, and `this` in
a member's type is the type that was asked for, as at a use. A row has the type that
`--type` gives the member's dotted name. The members of `Object`, and those of `Array` or
`String` for an array or a string, are not listed: of `string[] & { size: number }` only
`size` is.

An optional member under `exactOptionalPropertyTypes` is the one whose row and name differ.
The row is as TypeScript writes the member in a type, `next?: T` and for a method
`clone?: () => T`: `undefined` may not be assigned to it. The name has the type of a use,
`T | undefined`.

- **The position** is the member's declaration in the project's own files: the first of
  several, but a getter before its setter. `--references --at` and `--type --at` select the
  member by it. For a parameter property that is its modifier, since its name selects the
  parameter, and for a computed name, `["label"]` or `[key]`, the bracket, since `key`
  inside it is a use of the constant. A shorthand property (`{ launch }`) is the exception:
  its name is a use of the value, and the member's search, by its object's name as in
  `FILE:api.launch`, is on stderr. A member that a symbol names, `[Symbol.iterator]`, has a
  type at its position, and no name to search. A mapped type has the declaration of the
  original property. A member that only a library declares, or nothing, has `-`.
- **A member that nothing declares**, as `home` of `Record<"home", number>`, has `-` also
  where it is asked for: `- property Scores.home: number`, and `- Scores.home` in place of
  the position without `--expand`. In JSON its `target` has `member`, the name, and `head`,
  the location of the declaration that the name begins with, instead of `location`.
- **The members of a library come last**, in TypeScript's order too, so that a cut list
  keeps those of the project. In a union this holds for each alternative.
- **The kind** is the word of `--outline`: `property`, `method`, `getter` or `setter`, and
  `enum_member`. `private`, `protected` and `readonly` stand before the name, and `?` after
  that of an optional member. A name that is no identifier is quoted as in a type, and a
  symbol is in brackets.
- **Signatures** come first, as `call (x: number): string`, `construct (x: number): Box` and
  `index [key: string]: unknown`. Their position is the start of the signature.
- **A union** has a row `alternative TYPE` for each alternative with the members below it,
  and one that is no object is its row alone. The position is that of the name, so an
  alternative without a name has `-`. `null` and `undefined` are no rows: the first row
  names them, at its end where the name of the type hides them. If one type remains
  beside them, its members are listed as if it stood alone.
- **An enum** has a row for each of its members. A primitive, `any`, `unknown`, `never`, an
  array, a tuple, or a function without properties has the first row alone.
- **A member whose type cannot be established** keeps its row, as `property bad: not
  established: REASON (FILE:LINE:COLUMN)`, and a signature so too. The outcome is partial
  with exit 1, and stderr counts such rows. One of these is a member that an assignment
  such as `f.label = "x"` declares on a function, which the graph leaves out without a
  word. It has that row also where another part of an intersection declares the name.
- **Members that may be missing**, as those of a base class that cannot be resolved, or of
  one part of an intersection or a union, have no row to say so. The first row then ends in
  `— members may be missing: REASON (FILE:LINE:COLUMN)`, also where another row has the same
  reason for its own type. The others are printed, and the outcome is partial. A type of
  which no member can be listed fails the query.

A row is one line, whatever is in its type, and it needs no other: `… | rg promptCount`
finds the member with its type, and `… | tsparse --show -` prints the declarations of the
rows. The first row of a member has the position and the name that its row in the table of
its type has, however the source writes it. Where the selection is a use, `expression` or
`reference`, nothing is declared at the position of the first row, and `--show -` skips it.
A row whose member is no longer at its position selects nothing, and fails. A member that a
constant names, `[key]`, cannot be told from one of another key that took its place in the
same brackets.

At most 200 rows are shown, and 200 characters of each type, which then ends in `…`. So
does a type in which more than 32 types are nested, at the innermost, and one of more than
65,536 bytes where a part is left out. A notice on stderr has the number of members and the
command that shows the rest. `--limit N` sets the number of rows; `--limit all` and `-o` cut
none of these, up to the limits of the process, and nest up to 1,024 types. An alias is
printed by its name inside itself, `Stack<T>`; a type without a name that contains itself
has `…` there, whatever the limit. Each of these reasons is on stderr at once.

```text
src/ui/Card.tsx:35:18: 290 members, the first 200 and 200 characters of each shown; see all with: tsparse --type --expand --project tsconfig.json src/ui/Card.tsx:CardProps --limit all
```

In a document, `expansion` is the graph, and each member of it that the project's files
declare has the same position as `anchor`: `{"file", "line", "column"}`.

## Results and limits

Type output is text by default; `--json` gives a structured result. `--expand`
prints [a row for each member](#the-members-of-a-type), and `--expand --depth N` a
graph of N type edges, 0 through 32. A document always has the graph, by default of
one edge. Presentation also limits the graph to 2,000 nodes and the type
description to 256 KiB, without the positions of the members. Omitted detail is explicit. These presentation limits
do not alter type identity or reference matching.

Labels here and in `--constructs` use TypeScript's reduced spelling, including
nested types ([display reduction](type-presentation-reduction.md)). A graph node
can keep its intersection kind and edges while its label is `never`, so identity is
in the graph and the construction alternatives. A display that meets a missing or
malformed global dependency fails the query, even where an alias name would have
fit. An unsupported child that was visited keeps the result partial, with a located
issue, even if its text is elided. A child that was excluded before a visit is
unchecked.

References are text, and with `--json` their result document, which
`--pretty` alone writes indented. `--calls` retains direct call, constructor,
and tagged-template targets; `--no-tests` removes occurrences in tests and
stories; `--file FILE` keeps the occurrences in one searched file. Each
preserves selected declarations, and results disclose their effective filters. The precise path
and call rules are in [references.md](references.md).

A successful complete answer exits 0. Partial semantic answers, missing or ambiguous type/dotted-reference
selections, and analysis failures exit 1; usage, transport, and delivery
failures exit 2. A partial reference result includes located coverage gaps; a
partial type expansion includes issues. An unavailable selected root type is a
failure, not a successful `any` fallback. With `--json`, analysis failures are
result documents, and so are usage and transport failures, on the
[channels](navigation.md#exit-codes-and-channels) navigation gives them: a
usage failure's document on stdout, never `-o`, and a transport failure's
(`transport.*`, such as a runtime directory that is not private) on stdout or
`-o`, never beside stderr. Without `--json`, each is `CODE: message` on stderr.

TypeScript 7.0.2 defines the native semantics. This tool is not a whole-program
diagnostics replacement: each query follows its own documented demand schedule,
and unsupported dependencies remain explicit. Supported families and deliberate
normalizations are detailed in the [technical design](types-design.md) and
[semantic differences](references.md#semantic-type-and-member-query-differences).

## Process protection

Read-only CLI queries use an 8192 MiB process-memory threshold and a 120-second
elapsed-time limit. Override them with positive integer environment variables:

```sh
TSPARSE_MAX_MEMORY_MB=12288 TSPARSE_QUERY_TIMEOUT_MS=180000 tsparse --type --direct --project tsconfig.json --name createRunHost
```

A service inherits limits when it starts. Stop it with `--references-stop
--project tsconfig.json` before changing them; `tsparse --doctor --project
tsconfig.json` reports a running service whose limits differ from the current
environment's, with that command. A memory or time failure terminates
that query process and discards its cache, and its message names the variable,
its value (and for memory the footprint observed), and that cost:
`query exceeded TSPARSE_QUERY_TIMEOUT_MS (120000 ms) in the project service;
that service and its cache exited, and the next request starts a replacement`,
or `…; this query process exited` with `--direct`. Its remedy, `set a higher
TSPARSE_QUERY_TIMEOUT_MS before retrying` (or `TSPARSE_MAX_MEMORY_MB`), is the
`  next:` line in text and `error.remedy` in JSON. The next service request
starts a new process with its own environment; the failed query is not
automatically retried. Other clients queued on the old process may receive a
transport failure.

Memory is sampled every 25 ms using macOS physical footprint or Linux resident
plus swapped memory. This is a threshold that can overshoot, not a hard OS cap;
reporting a structured failure is best effort if the allocator or OS fails first.
Monitoring currently supports macOS and Linux. Normal query completion cancels
and joins its watchdog before response delivery. File application is outside
this scope. The Rust library does not terminate its embedding process.

Native cycle rules and a separate recursion guard remain active. A depth failure
stays a whole-query failure. The implementation has no per-allocation or per-work
fee ledger.
