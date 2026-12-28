# Declaration navigation

`tsparse --outline` lists the declarations of TypeScript or JavaScript files and
directories, one complete [row](#rows) each, and
`tsparse --show` prints the exact source of one of them. Without `--project`
they read only the files named, or those of the directories named; with `--project TSCONFIG` they answer from the
project's captured snapshot, over the files reference queries search, through
the same local service as references. The Rust library exposes the same
operations as `typescript_parser::navigation::outline_file` and `show_file`,
and over a project's searched files as `Project::outline` and `Project::show`
(see [Library](#library)). `tsparse --test-outline` lists one test file's
`describe`, `it`, and `test` calls and hooks ([test view](#test-view)), an
addition with no TypeScript counterpart. The design is recorded in
[navigation-design.md](navigation-design.md); this document describes the
implemented behavior and where it deliberately differs from TypeScript 7.0.2.

## Commands

```sh
set -o pipefail  # so that a pipe exits as tsparse does
tsparse --show src/runs/host.ts:createRunHost.startEligible
tsparse --show src/runs/host.ts:createRunHost,launch src/main.ts:219 src/api.ts:12:3
tsparse --show --project tsconfig.json createRunHost.startEligible src/api.ts
rg -n 'claimOne|releaseClaim' src | tsparse --show -
tsc --noEmit --pretty false | tsparse --show -
rg -l 'z\.lazy\(' src | tsparse --outline - --depth 1
tsparse --outline src/runs/host.ts
tsparse --outline --depth all --json --pretty src/runs/host.ts
tsparse --outline src/runs/host.ts src/runs/lease.ts --match 'lease|expir'
tsparse --outline src/runs/host.ts --all | rg 'async|Promise'
tsparse --outline --all src | rg ' import .* from "zod"'
tsparse --outline --all --jsonl src | jq -r 'select(.kind == "class" and .exported) | .selector'
tsparse --outline --rev main src/runs/host.ts
tsparse --show --rev HEAD~3 src/runs/host.ts:createRunHost
tsparse --show --name createRunHost.startEligible src/runs/host.ts
tsparse --show --name launch --kind function --top-level --project tsconfig.json
tsparse --show --test-path '["describe Widget.name","beforeEach"]' src/runs/host.test.ts
tsparse --show --name createRunHost src/runs/host.ts --lines 1-3,8,20-25 --match 'deadline|timeout' --context 2 --compact
tsparse --show --uses --project tsconfig.json src/runs/host.ts:createRunHost.startEligible
tsparse --show --at 42:10 src/runs/host.ts --json -o shown.json
tsparse --show-batch reads.json --json
tsparse --outline --project tsconfig.json src/runs/host.ts
tsparse --show --project tsconfig.json --name createRunHost.startEligible
tsparse --show --project tsconfig.json --at 42:10 src/runs/host.ts --json
tsparse --show --project tsconfig.json --at /abs/src/runs/host.ts:42:10
tsparse --show --project tsconfig.json --direct --name startEligible src/runs/host.ts
tsparse --test-outline src/runs/host.test.ts
tsparse --check --project tsconfig.json
```

| Operation | Project | File | Selector | Options |
| --- | --- | --- | --- | --- |
| `--outline` | optional | one or more files and [directories](#directories), or `-` for [those that a search names](#input-from-a-search); one file with `--json` | none | `--match TEXT` (not with `--json`), `--depth N` or `--depth all` (default 2, and all with `--match`; 0 is the top level alone, as 1 is), `--literal-limit N` or `--literal-limit all` (not with `--jsonl`), `--limit N` or `--limit all`, `--all`, `-H` or `--with-filename`, [`--rev REV`](#old-revisions) without a project, [`--jsonl`](#rows-of-json) or `--json`, `--pretty` with `--json`, `-o` |
| `--show` by selector | optional | in each selector; `NAME` alone with a project | one or more [selectors](#selectors), or `-` for the [lines of a search](#input-from-a-search) | [excerpt options](#selected-lines), [`--uses`](#what-a-declaration-uses), `--limit N` or `--limit all`, `--all`, `--json`, `--pretty` with `--json`, `-o` |
| `--show` by name | optional | required without `--project`; optional with it, to narrow the search | `--name NAME [--kind KIND] [--top-level]` | [excerpt options](#selected-lines), [`--uses`](#what-a-declaration-uses), `--limit N` or `--limit all`, `--all`, `--json`, `--pretty` with `--json`, `-o` |
| `--show` by position | optional | exactly one named file, as the operand or in `--at` | `--at LINE:COLUMN FILE` or `--at FILE:LINE:COLUMN` | [excerpt options](#selected-lines), [`--uses`](#what-a-declaration-uses), `--limit N` or `--limit all`, `--all`, `--json`, `--pretty` with `--json`, `-o` |
| `--show` by test path | none | exactly one named file | `--test-path JSON` with the `test_path` array from [`--test-outline --json`](#test-view) | [excerpt options](#selected-lines), [`--uses`](#what-a-declaration-uses), `--limit`, `--all`, `--json`, `--pretty` with `--json`, `-o` |
| `--show-batch` | none | JSON file or `-` for stdin | [selections](#batch-reads) in the JSON request | `--limit N\|all` per selection, `--json`, `--pretty` with `--json`, `-o` |
| `--references` | required | required for `--at`, as for show; optional for `--name`, to narrow the candidates | one or more [selectors](#selectors), `-` for the [lines of a search](#input-from-a-search), or exactly one of `--name`, `--at` | `--calls` or `--writes`, `--summary` with `--jsonl`, `--no-tests`, `--file FILE`, `--limit N` or `--limit all`, `--json`, `--pretty` (alone, the indented document), `-o` ([find references](references.md)) |
| `--test-outline` | none | exactly one named file | none | `--limit N` or `--limit all`, `--json`, `--pretty` with `--json`, `-o` ([test view](#test-view)) |

Each `--show` without a project also takes [`--rev REV`](#old-revisions).

`--direct` answers a project query (outline, show, or references with
`--project`) in the CLI process instead of the [service](#project-mode).
One request parser
decides validity before anything runs, and nothing starts or loads for an
invalid request. Usage errors include stdin (`-`) for any operation but
`--show`, `--outline`, `--references`, `--show-batch`, parsing and `--check` without `--project`, `-` beside another operand,
`--direct` without `--project`, `--rev` with it, `--tsx`, `--pretty` without `--json`, `--depth`
with `--show`, `--uses` with a whole FILE or with `-` and `--project`, `--at` or `--name` with `--outline`, more than one of `--at`, `--name`
and `--test-path` with `--show`, or none of them without a selector, a missing file, a FILE operand beside
`--at FILE:LINE:COLUMN`, more than one file beside one of those flags or for
`--outline --json`, a directory or `--match` with `--outline --json`, `--jsonl`
with `--json` or `--literal-limit`, a
selector beside one of them, a `--limit` that is neither a
positive number nor `all`, a value
option (`--project`, `--rev`, `--name`, `--kind`, `--test-path`, `--at`, `--depth`, `--limit`, `--literal-limit`, `--lines`, `--match`, `--context`, `--output` or
`-o`) given twice, a second operation such as `--references` or a service action, and a
flag the operation does not accept, whose error lists every operation that
does. Parse and reference requests keep their established rules, including
the last value of a repeated option. Project
selection is explicit: no project is loaded without `--project`. A name that
FILE lacks looks above FILE for a `tsconfig.json`, only to name it in a command
([failed reads](#failed-reads)).
`--at` takes a one-based line and one-based UTF-16 column, `LINE:COLUMN` with
the FILE operand or `FILE:LINE:COLUMN` without one, the form text results
print, so a printed location can be pasted back. It is read from the right, so
FILE may contain `:`, as a Windows path does. `--show`, `--references` and
`--type` take an exact or dotted `--name`, and the last two also find a dotted one
[through a type](references.md#members-through-a-type). `--definition` follows one identifier,
so a dotted name there is a usage error, which names the `--show` command that
finds the member in the project. An argument that is
not Unicode is a usage error, since a request names its file exactly. Argument
paths are relative to the working directory.

Navigation input is a `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`, or
`.cjs` file, including declaration files, classified by the same rule as project
inputs (case-folded on case-insensitive file systems). A JavaScript file parses
with JSX. File-only navigation does not report the TypeScript-only syntax
diagnostics that `--check` reports in JavaScript, or the TS1540 diagnostic
for `module X {}`. Project navigation follows the selected dialect
and the project loading policy. JSON and other files are unsupported input. A file that does not parse is a syntax error; there is no
partial outline.

The file is read as TypeScript reads it (`decodeBytes` in
`internal/vfs/internal/internal.go`): a leading UTF-8 byte order mark is not
part of the text, so first-line columns, anchors, ranges, excerpts, and
syntax-error positions count from the character after it, as `tsc` and
editors report them (`\u{FEFF}const a = 1;` has `a` at 1:7). Project loading
reads sources, configurations, and package manifests through the same rule.
Contents that are not UTF-8, including UTF-16, are unreadable (`Io`). A pipe,
device, or socket that project loading selects is refused before it is opened,
as `Io`, `PATH: not a regular file`, where TypeScript would read it. Parse
mode is unchanged: it parses the bytes it is given, mark included.

### Selectors

`--show`, `--references`, `--definition` and `--type` take one or more selector
operands, and `--call-paths` takes them for its entry points and for `--to`.
A selector says which file and what in it:

| Operand | Selects |
| --- | --- |
| `FILE:NAME` | the declaration with that exact or dotted name, as `--name NAME FILE` does; with `--references` and `--type` also a [member of its type](references.md#members-through-a-type) |
| `FILE:LINE:COLUMN` | the declaration named or anchored there, as `--at` does |
| `FILE:LINE` | the [declaration, test or hook around that line](#a-line), the form `rg -n` prints |
| `FILE:ITEM,ITEM` | several names, lines or positions in one file |
| `FILE` | with `--show`, the file's top-level outline |
| `NAME` | with `--project`, that name in any searched file |
| `-` | with `--show`, `--outline` and `--references`, what the [lines of a search](#input-from-a-search) on stdin name |

```sh
tsparse --show src/a.ts:parseRow,toRow src/b.ts:createStore.read src/c.ts:219
tsparse --references --project tsconfig.json src/a.ts:parseRow --no-tests
```

FILE ends in an extension navigation reads, and at the first `:` after which the
rest is a list of items, so FILE may contain `:` (`C:\x.ts:run`), and a shell's
`src/a.ts:{x,y}` is two operands. An item that begins with a digit is a line, or
a position with its column. Any other is a name: identifiers and private names
joined with `.`, in which `-` may also stand, and indexes after the first
(`settings.display-name.0`). Give a name with other characters to `--name`. An
operand without items is a file when it ends in such an extension or contains
`/`, and a `NAME` otherwise. Text that is none of these is a usage error that
says what to write.

`--name`, `--at`, `--test-path` and `--show-batch` keep their forms. An
operand beside one of them is one FILE, and a selector there is a usage
error.

One selection prints exactly what its `--name` or `--at` form prints, in text
and in JSON. Several print one section each, in request order, labelled with
the selector as given, after a line that counts them:

```text
3 of 5 selections found; failed: src/a.ts:toRows, src/b.ts:12; cut: src/c.ts:Host

[src/a.ts:parseRow] found
src/a.ts:12:17 function parseRow
…

[src/a.ts:toRows] failed
src/a.ts: no declaration matches `toRows`; names close to it:
src/a.ts:15:14 variable toRow (toRow)  tsparse --show src/a.ts:toRow
search the nearest project for it with: tsparse --show --project tsconfig.json --name toRows
```

The first line names the selections that need a look, before the text of any,
in this order:

- `failed`: not found, ambiguous, or an error. An ambiguous selection or a
  missed position is one also where its section
  [prints source](#failed-reads), and it is not counted as found.
- `no match`: a reference search whose name or position
  [selects no symbol](references.md#misses), which exits 1. One that several
  symbols have is `failed`. Neither is counted as found. A symbol that was found
  and has no occurrence under the filters is a found selection.
- `partial`: a result with exit 1, such as a search with gaps.
- `cut`: a [display limit](#display-limits) withheld part of what is printed
  below. The section has the command that shows the rest, or for the rows of
  `--references` a [notice on stderr](references.md#display-limit). A
  [type](types.md#results-and-limits) that left out details for its own limits
  is named too; its section marks where.

It names up to five that failed or match nothing and counts the rest, but every
partial and every cut one, as both leave something out that the reader may
not notice. A failed selection hides no other, and the exit code
is the highest of the individual ones. The whole answer is one result, on stdout
or `-o`, diagnostics included; only notices of cut reference rows are on stderr.

With `--json` it is one document: `operation`, `outcome` (`ok`, or `partial`
when a selection was not found or exits above 0), `found` (the count), and
`results`, which holds the document of each selection alone with its
`selector` added.

Each file is read and parsed once. A project answers all the selections of a
call as one request, from one state of its files, with `--direct` too: a file
that changes during the call cannot give two of them different versions. The
time and memory limits then cover the whole call. `--limit` and the
[line filters](#selected-lines) apply to each selection. Where a cut withholds something, the command it names reads
that selection alone and writes no `-o` file.

A failure of the whole call is reported once, exactly as for one selection, with
its own exit code and without sections: a project that does not load, a time or
memory limit, or a service that cannot start. It is the same with `--direct` and
through the service. A selection that was refused before the call ran, such as a
dotted name for `--definition`, is not mentioned then. It is reported when the
call can run.

A `FILE` prints its [rows](#rows) of the first level (`"operation": "outline"` in
JSON). Alone, it prints what `--outline --depth 1` prints, and stderr gives a
command that reads one of its declarations. Among several selections, its rows
begin with `FILE:`, and that command is the last line of its section. The line
filters do not apply to it. The other operations take no bare `FILE`.
`--definition` follows one identifier: a dotted name alone is a usage error, and
among several selections it is one that failed.

#### A line

A line is about the innermost named declaration, test or hook that covers the
whole of it. Only the tokens on the line count: the blanks and comments around
them, and a `,` or `;` that ends it, belong to no declaration.

- A callback, or any other function or class that nothing names, is skipped for
  the declaration around it. An unnamed `export default` counts, as it is a
  declaration.
- In the body of an `it` or `test` call, or of a hook such as `beforeEach`, the
  line is about that test or hook, unless a declaration in it covers the line.
  `describe` is a callback like any other.
- A line of a comment that leads a declaration, a test or a hook is about it.
  This includes a comment above its decorators or modifiers.
- A line with several declarations that none of them covers is about each of
  them. So is a line that names several bindings of one statement, such as
  `const a = 1, b = 2`.
- A line of an import or export is about the one name it holds, or else the
  whole statement, also where it binds no name: `import "./x.css"`,
  `import {} from "./x"`, `export * from "./x"`.

**`--show` prints more than the line**, which the caller has usually seen in a
search result. It takes the innermost declaration, test or hook that spans
several lines: for a property of an interface, the interface; for a one-line
method, its class; for a one-line `const` in a test, the test. Several lines
means that the source `--show` prints has several. A statement of several lines
that binds several names is shown as a whole. Where nothing larger holds the
line, `--show` prints the line's own declaration. When it has several, it is
ambiguous (exit 1), and `--show` prints each or lists them as for
[any failed read](#failed-reads).

It then prints at most the [lines around LINE](#display-limits) that the default
allows, fewer than for a name, and says which it omits. `--limit N` sets another
number, and `--limit all` or `-o` prints the whole. In JSON, lines that begin
after the declaration's first are `spans`, beside the `omitted` ranges. Lines
that begin at its first are `source`, as in any other cut.

**The other operations ask about the innermost declaration itself**, so
`src/host.ts:4` on a property searches for that property. A test, a hook, or a
statement that binds no name is no selection there (exit 1), and a line about
several names lists them. `--definition` has no `--limit`, so it lists every one.

A line selects what the declaration's name selects, and so does each position in
such a list. For `--references`, a parameter property such as
`constructor(public id: number)` is the member `Box.id`, and
`namespace Foo.Bar {` is `Bar`. For `--definition`, which follows no member, the
parameter property is its parameter. A computed name such as `["read"]()` or
`[key]` is the member, which the position of its bracket selects too, while one
inside the brackets selects what is there. `--references` refuses a line about a
declaration that no reference can name, such as a constructor, an index
signature or a member that a symbol names, `[Symbol.iterator]` (exit 1), and
`--definition` finds no identifier there. Where such a declaration shares its line
with others, the list leaves it out, and a single other one is what the line
selects.

A line that nothing named covers, such as a blank line between declarations,
selects nothing (exit 1). `--show` then prints the declaration that contains
the whole line, such as a `describe` callback, when that is
[short](#failed-reads), and otherwise suggests the sites around it. A line
past the end of the file is an invalid position (exit 2). The empty line after
a final line break exists. In a project, FILE is matched and must be
a searched file as for [every project query](#project-mode).

### Input from a search

A [patch](editing.md#patches) row `FILE:LINE:COLUMN NAME +N -M` selects the
innermost declaration at that changed position in the new text. A change to
a leading comment selects the declaration below it. The reader checks the printed label at that position, including when two declarations
share a name. File operations and changes without a declaration supply no
declaration row.

`--show -`, `--outline -` and `--references -` read lines from stdin, as a search or
the compiler prints them. `-` is the only operand of its call.

```sh
set -o pipefail  # so that a pipe fails when a command in it does
rg -n 'claimOne|releaseClaim' src/lib/peer-messages | tsparse --show -
rg -l 'z\.lazy\(' src | tsparse --outline -
tsc --noEmit --pretty false | tsparse --show -
rg -n -w toRow src | tsparse --references --project tsconfig.json -
tsparse --outline src/a.ts --jsonl | jq -r .selector | tsparse --references --project tsconfig.json -
tsparse --show 'src/a.ts:12:  const x = 1;'
```

The last command has one such line as an operand of `--show`, alone or among
other selectors. No other operation takes a line with a text.

| Line | Printed by | Selects |
| --- | --- | --- |
| `FILE:LINE:TEXT` | `rg -n`, `grep -Hn`, `git grep -n` | the [declaration around that line](#a-line), as `FILE:LINE` does |
| `FILE:LINE:COLUMN:TEXT` | `rg --column`, `rg --vimgrep` | the same; `--references` reads [the column](#who-uses-what-a-search-names) |
| `FILE(LINE,COLUMN): error TS…` | `tsc --pretty false` | the same |
| `FILE:LINE:COLUMN - error TS…` | `tsc --pretty` | the same |
| `    at NAME (FILE:LINE:COLUMN)`, `    at FILE:LINE:COLUMN`, ` ❯ NAME FILE:LINE:COLUMN` | a stack trace of Node.js, Bun or Vitest; FILE may be a `file:` URL | the same |
| a [selector](#selectors) with a FILE | `rg -l`, a list | what that operand does |
| any of these with `COMMIT:` before FILE | `git grep REV`, and this tool with `--rev` | the same [at that commit](#old-revisions), with `--rev` alone |
| `FILE:LINE:COLUMN KIND …` | `--outline` and long answers of `--show -` | the declaration there; an import or export by its line |
| `FILE:LINE:COLUMN ROLES …` | [`--references`](references.md) and [`--definition`](references.md#definition-result) | the declaration around that line, or on a line with several the one around the position |
| `FILE:LINE:COLUMN NAME  N uses: …` | [`--references --summary`](references.md#counts) | the declaration there, or the one around an export, import or use there |
| `FILE:LINE:COLUMN [in …] [as …] lacks …` | [`--constructs`](constructs.md) | the same |
| `FILE:LINE:COLUMN KIND NAME: TYPE` | [`--type --expand`](types.md#the-members-of-a-type) | the declaration there; for what has no entry of its own, such as a member of a type literal or a parameter, the declaration around it, if it is still declared at the position |

FILE stands at the start of the line and ends at the first `:LINE:`, so it may
contain spaces and `:`. Colours, a byte order mark and CRLF line ends are no part
of a line. Three outputs read as another form: `rg -c` prints `FILE:COUNT`, a
line; `rg -o` without `-n` prints `FILE:WORD`, a name; and a match of `rg -o -n`
that is a number alone reads as a column. A row of `tsparse` is known by the word
after its column, a kind or a role, and names what is at its position: where nothing
declares that there any more, the row fails and selects nothing beside it. So a row with
the role `declaration` needs its whole name to be declared at the position, by a
declaration, a parameter or another binding, an import, a member, or a key of an object
literal. A use of the name, or the word in a string or a comment, is none.

**Lines that name nothing** are skipped, and stderr counts them: the lines around
a hit (`FILE-LINE-TEXT`) and `--` between them, the frames of a stack trace in
`node_modules`, in the runtime and of `eval`, other indented lines, such as those that
continue a message, the source and the summary that `tsc --pretty` prints, the
lines of an answer of `tsparse` that are no rows, and lines about files that
navigation does not read. When more lines lack a number
(`FILE:TEXT`) or a file (`LINE:TEXT`) than name a place, the search lacks a flag,
and the usage error names it: `-n`, `-H`, or `--no-heading` where the file stands
above its hits and the lines around them. `rg` over one file prints no file name
without `-H`.

**An answer of `tsparse`** may be piped whole, with `2>&1` too: only its rows
select. Around them stand the header, a failure or a notice, which begin with the
configuration, the notice of a cut selection, gaps, the target of `--constructs`
and that of `--call-paths` (`NAME at FILE:LINE:COLUMN  partial under modeled
dispatch`), the end of a cut list, the headings of groups and of several selections,
and messages of fixed words, such as `src/a.ts:9: no declaration covers this line; …`
or `src/a.ts: no row contains "x"; 12 rows searched`. Each is known by its whole
form, and a row is looked for first, since a file may have a name that begins as one
of them does: `group 1: result.ts:1:17 declaration task` is a row. The commands,
candidates and paths that an answer gives are indented, or known by their words.

Why a selection failed can be any text. Among several selections it is the line below
`[SELECTOR] failed`, which is skipped too. It has no such heading when the selection
was the only one, or when a file of `--outline` does not parse:
`src/bad.ts:1:7: Expected a binding identifier`. That has the form of a hit whose text
begins with a space, and is reported as one that is out of date (exit 1). The rows
beside it are answered.

A source can hold the same words as an answer. So a line of either kind that reads as
a hit is one as long as its text is on its line, and is skipped only otherwise.
`--outline -` compares no text, and skips it.

**A hit is on its line, or it fails.** The TEXT has to occur in the line, apart
from the whitespace it begins with, since `rg -o` and `cut` print a part of one.
Colours are taken off first, so a line whose source holds such an escape sequence
fails. The messages that `rg --max-columns` prints for what it leaves out, such as
`[Omitted long matching line]` and `[... 2 more matches]`, are no part of the TEXT.
Where it does not occur, the file changed after the search, or the tool splits
lines differently: `rg` ends a line only at LF, and TypeScript also at a lone CR,
U+2028 and U+2029. The hit then selects nothing near it. stderr names it with
that reason (`LineMismatch` in JSON), the others are answered, and the exit code
is 1.

**Each declaration is read once**, however many hits it has, in the order of the
first one. Up to 100 lines of source in all have the form of
[several selections](#selectors), also when there is one, since the caller
cannot foresee how many a search finds. A declaration inside another is not
printed again, unless a limit cuts the outer one of longer source, as `--json` can.
Two names of one import, or of one destructuring, are its statement.

**Longer source is listed** instead, one [row](#rows) for each declaration, which
ends with the lines of its hits:

```text
src/store.ts:3:17 function export function claimOne(id: string)  14 lines  hits 3, 9
src/store.test.ts:26:1 statement test("claims", () => { … })  31 lines  hits 27
src/api.ts  60 declarations
```

A row begins with a selector that reads the declaration. A test, a hook or
another statement has a row too, and so has a whole FILE, which counts its rows
of the first level. `--limit` bounds the [rows](#display-limits). stderr has,
before the rows, the selections that failed, the lines skipped, and the counts:

```text
-: 80 declarations have 400 lines of source, and the first 50 have a row; see the other 30 too with the same input to: tsparse --show - --limit all
-: print all source with the same input to: tsparse --show - --all
```

`--all` prints the source however long it is, and so does `-o` without `--limit`.
The [line filters](#selected-lines) choose lines before they are counted, and
apply to no whole FILE. More than 100 selections are listed too, though their
source may be short, as those that failed are. Both counts leave out a declaration
inside another, and `--limit` plays no part in them, so the command for the rest
shows the rest of the same answer. `--json` is always the document of several
selections. It has `skipped`, the number of lines that name
nothing, where there are any, and each result `hits`, its lines, where they are
several.

**`--outline -`** prints the rows of each file that a line names, once, in the
order of its first line, as the same files print as operands: each row begins with
`FILE:`, also for one file. It takes the flags of `--outline` but `--json`, which
prints one file. `--jsonl` prints rows of JSON.

#### Who uses what a search names

`--references -` searches the symbol of each line, and loads the project once. It
always has the form of [several selections](#selectors), and the filters and `--limit`
apply to each.

- **A line with a column on a name** selects that name: a use, an import or a
  declaration. The column of `rg` counts bytes, and those of `tsc` and a stack trace
  UTF-16 units. The answer is labelled `FILE:LINE:COLUMN`, with the column that
  selectors have, so the label selects the same symbol by itself.
- **Any other line** selects the declaration around it, as `FILE:LINE` does. So a hit of
  `rg -n` in the body of a function asks who uses that function; `rg --column` asks who
  uses the name that was found. A line that imports several names lists them and fails.
- **A row** of an answer of `tsparse` selects what is declared or used at its position. One
  of [`--summary`](references.md#counts) selects the symbol that it counts, which its name
  tells from what else the position denotes: `src/s.ts:4:20 api.run` is the member, and the
  position alone the value of the shorthand.
- **A list of names** without a file selects nothing (exit 1), since any word of a message
  could be one. The message says that names go on the command line, as in
  `tsparse --references --project TSCONFIG NAME…`.
- **A whole FILE** names no symbol. It fails with exit 2, and the others are answered.
  With [`--summary`](references.md#counts) it stands for each name that it exports.

A symbol that several lines name is searched and printed once, below the first of them:
`[src/a.ts:9 and 3 more] found`. The JSON result has that one in `selector` and the
labels of the rest in `others`. The first line counts symbols, not lines.
A line can name several symbols, as a type and a value of one name. Those that a line
before it named stay there, the rest are searched for this line, and its label is with
each answer that has a part of it.

**A limit keeps what is answered.** Each symbol is searched by itself, those with the
fewest places to judge first, whatever the order of the list, which the answer keeps. When
the memory or the time runs out, the searches that ended are printed. The others are
`not searched` on the first line, stderr has the command that searches them, and the exit
code is 1. A search fails with the limit only when it was the first of its request, and
so needs more than the limit by itself. So each such command answers or fails at least
one more. Before the first search, as while the project loads, there is no answer to keep,
and the limit is the one failure of the call.

```text
2 selections were not searched, since a limit ended the request first: query exceeded TSPARSE_QUERY_TIMEOUT_MS (120000 ms); …; search them with: tsparse --references --project tsconfig.json src/a.ts:P.id src/a.ts:P.name
```

In JSON each of them is a result with that failure. Several operands are treated alike.

#### Failures and empty input

A project answers all lines from one state of its files, through its service and
with `--direct`. Input that selects nothing exits 1 and says so. A terminal is
not read: the usage error says what to pipe in. Input over 16 MiB is refused
whole (`input.read`, exit 2). Input need not be UTF-8: only a file whose name is
not fails, as such a file does everywhere (`Unsupported`), and each of them on its
own, though a message shows two names alike.

### Paths in text

Text names a file under the working directory relative to it, and any other
file absolutely. Every printed `FILE:LINE:COLUMN` and command therefore works as
printed from the directory the command ran in. The configuration that
project results begin with is named the same way. A working directory
entered through a symbolic link is recognized by both of its names, the second
from `PWD` when it names the same directory. A relative name that would begin
with `-` begins with `./`. A command that repeats the request, such as the one
a display limit names, keeps the arguments as given, and `--doctor` gives the
absolute names of the configuration and the runtime directory, which are what
those two lines are about. JSON does not depend on the working directory: file
navigation names files absolutely, and project results name them relative to
the configuration's directory.

### Old revisions

`--show` and `--outline` with `--rev REV` read files as they were at a commit:

```sh
tsparse --outline --rev main src/a.ts
tsparse --show --rev HEAD~3 src/a.ts:parseRow src/b.ts:createStore.read
git grep -n claimOne main -- src | tsparse --show --rev main -
```

```text
4f3c2ab:src/a.ts:12:17 function parseRow
12 | export function parseRow(line: string): Row {
```

- **REV** is anything that `git rev-parse --verify 'REV^{commit}'` accepts, and is never
  read as an option of git. A tree or a blob is no commit. It is resolved once for a call,
  so that all its files are of one commit.
- **FILE** is a path as on disk, relative to the working directory or absolute, below the
  top of the repository. It need not exist on disk. As far as its directories do, a link
  among them leads where it does there. The repository is that of the nearest directory
  around the first file that exists.
- **The text** is what `git show` prints, without the conversions of a checkout, such as
  its line ends. A link that the commit has is followed, as one on disk is, where
  `git show` prints the path in it. One `git cat-file --batch` reads all files of a call.
- **Every selection, filter and limit** works as on disk, `--uses`, `--match` and
  `--test-path` among them. A missed name lists the close ones of that file, but no
  project to search, since a project is read from disk.
- **Text names a file** `COMMIT:FILE`, with the commit as git abbreviates it, in each row
  and heading, so that no row can be taken for the file on disk. `git grep REV` prints the
  same form, FILE relative to the working directory too. `git show COMMIT:PATH` reads PATH
  from the top of the repository, so below it a row is no argument for that.
- **Commands** that an answer prints repeat `--rev` with the abbreviated commit, which moves
  with no branch, and name FILE alone.
- **JSON** has the whole commit as `rev`, in each document about a file, a failure among
  them, and in each [row](#rows-of-json). `file` is without it.
- **`-` with `--rev`** takes rows with that commit, by any of its names, or with none. A row
  of another commit is a usage error, as one call reads one commit. Without `--rev`, a row
  with a commit is a usage error too, which gives the command that has it; so is an operand
  such as `main:src/a.ts`, unless a file has that name or git knows no such commit. For
  files of two commits, or of a commit and of the disk, it gives no command and says to
  ask for them apart. An operation on a project refuses both.
- **Not with `--rev`**: `--project`, and a directory of the commit, for which the usage error
  names `git ls-tree -r --name-only COMMIT DIR`. `-` takes that list.

Failures are told apart. Without a git to run, outside a repository, for a name that is no
commit, and where git fails, with its own words, the call ends with `input.revision` (exit
2). These are failures of one file, as an unreadable file on disk is (`Io`, exit 2), and
hide no other:

```text
4f3c2ab:src/pasre.ts: no such file at this commit; near it is src/parse.ts
4f3c2ab:lib/b.ts: no such file at this commit; near it is src/deep/b.ts
4f3c2ab:src/new.ts: no such file at this commit; if it was renamed since, its old name is in git log --follow --name-status --format=%h 4f3c2ab.. -- src/new.ts
4f3c2ab:/other/x.ts: it is outside the repository /work, whose files --rev reads
```

Near an absent file is one of its directory with a name like it, by TypeScript's rule for
a misspelled name, or else up to three with its name elsewhere, first those that share the
most of its path.

### Selected lines

Use one `--show` request to compare parts of a large declaration.

```sh
tsparse --show --name createRunHost src/runs/host.ts --lines 1012-1015,1972,2452-2506 --match 'deadline|timeout' --context 2 --compact
```

- `--lines` takes a comma-separated list of positive, one-based **file**
  line numbers and inclusive ranges. The ends of each range must be in
  ascending order or equal. Empty items, signs, whitespace and zero fail
  with exit 2. Items may repeat or arrive out of order.
- `--match TEXT` keeps each line that contains TEXT, by [the rule of every
  `--match`](#match). `--context N` adds up to N lines on either side of each hit. It requires
  `--match` and defaults to zero. Use unsigned decimal integers that fit the
  platform's `usize` for line numbers and context.
- Together the filters take the union. Overlaps and adjacent lines form
  one span, in source order. Both filters stop at the declaration's first
  and last tokens, even when another declaration shares a line. Line breaks
  are CR, LF, CRLF, U+2028 and U+2029. Comments, indentation and blank lines
  inside the selection remain intact.
- Text keeps file line numbers. `--compact` prints `FILE:START-END` above
  each span instead, with the original source between its endpoints.
  It works alone for the whole declaration. Gaps before, between and after
  spans appear as `… lines START-END omitted`. No hits or ranges entirely
  outside the declaration give `no lines selected` and exit 0 when the
  declaration was found. A missing or ambiguous declaration still exits 1.
  The filters then apply to each declaration that a
  [failed read](#failed-reads) prints, before its lines are counted.
- With any excerpt option, JSON keeps `file` and the declaration's kind,
  anchor and range, replacing the single `source` with `spans` and `omitted`.
  Coordinates are inclusive. Each span keeps internal line breaks and
  excludes the break after its last line. An empty selection has `spans: []`.
  For example, these are the two arrays for a four-line declaration.

```json
{"spans":[{"start":42,"end":43,"source":"  // Check deadline\n  cancel()"}],
 "omitted":[{"start":41,"end":41},{"start":44,"end":44}]}
```

`--limit` counts selected lines after merging. The omitted ranges include
any withheld tail. Only a cap adds a replay command, which keeps the
filters. Omit the excerpt options to read the ordinary declaration.
These options apply to every declaration that `--show` reads, in a project
too, and not to `--show-batch`.

### What a declaration uses

`--show --uses` prints below the source one [row](#rows) for each declaration
that the source uses directly, so that the next read can be chosen without
guessing:

```text
$ tsparse --show --uses src/a.ts:parseRow
src/a.ts:10:17 function parseRow
10 | export function parseRow(line: string): Row {
11 |   const cells = line.split(",", LIMIT);
12 |   return toRow(cells);
13 | }
uses:
src/a.ts:2:15 import Row from "./types"
src/a.ts:8:14 variable export const LIMIT = 10
src/a.ts:15:10 function function toRow(cells: string[]): Row  3 lines
```

`--show -` and `--references -` take the rows back.

- **What counts** is every name in the source, of a value or of a type, whose
  declaration is outside the selected one: at the top level of the file or in
  whatever surrounds a nested declaration. JSX tags, `typeof`, decorators,
  heritage, default values, shorthand properties and names of an `export` list
  are such names. The declaration's own type parameters, parameters, locals and
  members are not listed, and neither is itself, where it recurs. A member that
  is read from a value, such as `this.x`, is not either, since finding it needs
  types, and an `import("./a").Name` type is no name in scope.
- **Order** is that of the first use in the text, and each declaration has one
  row. Overloads and merged declarations are the first of them; where one name
  is a type and a value, each use counts for the one it means.
- **A declaration without a row of its own**, which is a parameter, a type
  parameter or the name of a class expression around the selection, is the row of
  the innermost declaration that contains it, whose header shows it.
- **An imported name** without `--project` is the row of its import. With
  `--project` it is followed through re-exports to its declaration, which has the
  row of its own file. The row stays that of the import for a name of a package,
  for one that names a whole module (`import * as ns`, `import x = require()`)
  and for what no row declares, as `export default 1 + 1`.
- **Names that nothing in the file declares** are on the last line, without a
  project: `not declared in this file: fetch, MyGlobal`. With `--project` a global
  of the project's files is a row, one of the language's or of a package's library
  is left out, and the last line has what resolves to nothing:
  `unresolved: MyGlobal`. The row of an import whose module or export is missing
  ends with two spaces and `unresolved`.
- **A selection that uses nothing** says `uses: nothing outside itself`.
- **With `--lines` or `--match`**, the rows are of what the selected lines use.
  A [line inside a long declaration](#a-line) shows a part of it and lists what
  the whole of it uses.
- **Each declaration that is printed has its list**, also one of several
  selections, of the hits of a search, or of a [failed read](#failed-reads).
  Candidates and hits that are listed without source have none. `--uses` is a
  usage error for FILE alone, which prints rows and no source, and for `-` with
  `--project`, since hits are read from their files alone.
- **At most 50 rows** are listed for a selection. A cut is announced on stderr
  with the command that lists all, and `--limit` sets the number, as it sets that
  of the lines. The rows are not counted among the lines of the source.
- **The exit code** is that of the source. A file that the binder refuses, such
  as one with a `with` statement, fails with its position, and `--show` without
  `--uses` still reads it. In JavaScript, the binder reads no JSDoc but a
  variable's `@type` ([refused JavaScript](references.md#refused-javascript)). So a
  selection fails, with the words of a project load, where its text has other JSDoc
  that TypeScript reads, such as `@param {Row}`, or a name that a tag of the file may
  declare, such as `@typedef`.

Names are resolved by the binder that `--references` uses, over the one file
without `--project` ([library](#library)). In JSON the declaration's document, or
a candidate with source, gains `uses`, an array of the rows with the fields of
[`--outline --jsonl`](#rows-of-json) and `"unresolved": true` on an import that
leads nowhere, and `undeclared`, the names of the last line:

```json
{"operation":"show","outcome":"found","file":"/abs/src/a.ts","declaration":{…},"source":"…",
 "uses":[{"file":"src/a.ts","rev":null,"line":2,"column":15,"end":2,"kind":"import","name":"Row","exported":false,
   "signature":null,"module":"./types","selector":"src/a.ts:2:15"}, …],
 "undeclared":[]}
```

### Batch reads

Use `tsparse --show-batch reads.json` to read several declarations in one
invocation. Use `-` to supply the same document on stdin.

```sh
tsparse --show-batch - <<'JSON'
{"selections":[
  {"file":"src/runs/host.ts","name":"createRunHost","kind":"function","top_level":true},
  {"file":"src/runs/host.test.ts","test_path":["describe Widget.name","beforeEach"]},
  {"file":"src/runs/host.ts","name":"createRunHost.startEligible"},
  {"at":"src/runs/host.test.ts:12:1"},
  {"file":"src/runs/host.ts","at":"42:10"}
]}
JSON
```

Supply a nonempty array. Each entry takes exactly one of `name`, `at` or
`test_path`, plus `file` unless the position already includes it. The
`name`, `at` and `file` fields take strings and treat `null` as absent.
With `name`, optionally give `kind` (an outline kind) and `top_level` (a
boolean, default false). Copy the entire `test_path` array from
`--test-outline --json`, including its ancestors. These three new fields reject `null`. Unknown and
duplicate fields are errors. Invalid JSON or a malformed request fails
the whole batch with `input.batch` (exit 2). Inspect `error.issues` in
JSON for paths such as `selections[1].at`. Validation precedes source reads.

Paths are relative to the caller's working directory. Each distinct absolute
path is read and parsed once, without loading a project. The selectors use
the same rules as standalone `--show`, including statement positions from
`--test-outline`. A file error affects its selections. A bad position,
missing name or ambiguity affects only that selection, which prints source,
close names and commands as [it would alone](#failed-reads), under the same
limit of its own.

Text starts with the number found, and the numbers of the results that a limit
cut, as in `2 of 3 selections found; cut: 1, 3`. It labels each result in request
order, starting at 1. With `--json`, the `show-batch` document has a `found` count,
an `outcome` of `ok` if every selection succeeded or `partial` otherwise,
and an ordered `results` array. Each element is a `--show` document with its
`query`, including on hits and errors. The outcomes are `found`, `not_found`,
`ambiguous` and `error`. Duplicates retain their own slots. Always read the
result, even when every selector failed. The exit code is the highest code
of the individual reads.

### Project mode

With `--project`, a file must be one of the project's searched files, the files
reference queries search, named as they name them: relative to the working
directory, matched lexically under the project's case policy. Dependency and
standard-library files and files outside the configuration's inputs are
`OutsideProject`, whose message names the configuration whose `files`,
`include`, and `exclude`, or those of a configuration it extends, decide which
files are searched; a searched JSON module is `Unsupported`, and so is a
duplicate copy of a package that the program reads from another file, whose
message names that file ([package identity](references.md#package-identity)). `--show --name`
without a file searches every searched file, and candidates across files are
ordered by file and then position. The whole project loads as for references:
a project that fails to load answers no operation, and its failure is never
replaced by an answer from the file alone. An import that leads nowhere is no such
failure here: outline and show read syntax, which a missing module cannot change, so
they answer as in a project that lacks nothing, with exit 0 and no note.

Project queries go to the project service, the one that
answers every project query for the same configuration (its `--project` path
made absolute against the working directory, without resolving `..` or
symbolic links), started on demand and stopped with `--references-stop`. The
service checks the captured inputs before every request, whichever operation
it is, and loads a new generation when any changed: a source, the
configuration or a file it extends, a dependency or package manifest, or a
standard-library replacement package. A failed reload answers no request,
from any operation, until the input is repaired. `--direct` loads the project
in the CLI process through the same request boundary; both entries give the
same bytes on stdout and stderr and the same exit code for the same inputs.
Before either entry answers, the client makes the file operand absolute
against its working directory (`ProjectRequest::make_absolute`, for every
operation), so clients in any directory share the service and a direct answer
is the service's; a diagnostic that names the operand (`OutsideProject`,
`InvalidPosition`, `LineMismatch`) spells it as the request did, and a working directory that
cannot be read fails with `Io` (exit 2) in both.
See [the service](references.md#persistent-cli-service) for its lifecycle.

### Exit codes and channels

One delivery policy applies to file navigation, direct project queries, and
service answers alike. The [CLI reference](cli-reference.md#outline) lists
the exit code of each outcome (also for [show](cli-reference.md#show) and
[test-outline](cli-reference.md#test-outline)), as `tsparse --OP --help`
does; this table gives the channel that receives it:

| Outcome | Text | JSON (`--json`) |
| --- | --- | --- |
| Outline | Only [rows](#rows) on stdout or `-o`. On stderr, before them: what they leave out and the command that shows it, or that the file has none. Exit 0, also for a cut | `"outcome": "ok"` document on stdout or `-o` |
| Outline whose [`--match`](#match) finds no row | Diagnostic on stderr with the number of rows searched, one line for all such files of `--outline -`, exit 1 | A usage error: `--json` takes no `--match` |
| Several outlines, or a [directory](#directories) | The rows of each operand in the order given, together on stdout or `-o`. On stderr: what each leaves out, and the diagnostic of each file that failed; before the rows, unless they are [written as files are read](#directories). The exit code is the highest of any; what cannot be read in a directory gives 1 | A usage error: `--json` takes one FILE |
| Directory without a TypeScript or JavaScript file | Diagnostic on stderr, exit 1 | A usage error |
| `--outline --jsonl` | As text: only [rows of JSON](#rows-of-json) on stdout or `-o`, everything else on stderr | A usage error: give one of them |
| References | Result on stdout or `-o`, exit 1 when it is partial. On stderr, before it: that `--limit` cut its rows or its [gaps](references.md#gaps), of several selections one notice for each | Its document on stdout or `-o` |
| References or definition of [no symbol, or of several](references.md#misses) | Diagnostic on stderr with the candidates or the commands that find more, exit 1 | `"not_found"` / `"ambiguous"` document on stdout or `-o` |
| Test view, or one declaration found | Result on stdout or `-o` | `"outcome": "ok"` / `"found"` document on stdout or `-o` |
| Valid read batch, including failed selections | All outcomes together on stdout or `-o` | One `ok` or `partial` document on stdout or `-o` |
| Several [selectors](#selectors), including failed selections | All outcomes together on stdout or `-o` | One `ok` or `partial` document on stdout or `-o` |
| [`--show -`](#input-from-a-search) with up to 100 lines of source, with `--all` or `--json` | As several selectors. On stderr, before it: the count of lines skipped, and each hit whose text is not on its line | The document of several selectors, with `skipped` |
| `--show -` with more | [Rows](#rows) on stdout or `-o`. On stderr, before them: each selection that failed, the count of lines skipped, the count of rows and how to print all source. Exit 0, or the highest code of any that failed | As above |
| `--outline -` | As several outlines, after the count of lines skipped | A usage error |
| `--references -` | As several selectors, after the count of lines skipped and each hit whose text is not on its line | The document of several selectors, with `skipped`, and `others` in a result that answers several lines |
| [`--references --summary`](references.md#counts) | One row for each selection on stdout or `-o`, also for one that failed. On stderr, before it: the count of lines skipped, the selections of a symbol that has a row, the `export *`, a cut. Exit 1 when a row is partial, or the highest code of any that failed | A usage error that names `--jsonl`: rows of JSON on stdout or `-o`, everything else on stderr |
| [`--check --project`](#checking-names) | Its rows and the line that counts them on stdout or `-o`; with `--jsonl` that line on stderr. On stderr, before them: a cut, and each FILE that was not checked. Exit 1 for a problem, a name not judged or a FILE not checked | `"ok"`, `"problems"` or `"partial"` document on stdout or `-o` |
| `--check --project` where a checked file does not parse | What `--check` says of its syntax, on stderr, exit 1 | `"error"` document on stdout or `-o` |
| References of several selections that a memory or time limit ends | The finished answers as above. On stderr, last: how many were not searched, the limit and the command that searches them. Exit 1, or the highest code of any that failed | A failure for each that was not searched |
| `-` whose lines select nothing | Diagnostic on stderr, exit 1 | `"partial"` document without results, exit 1 |
| Ambiguous selection, or missed position or line, whose [source is printed](#failed-reads) | Result on stdout or `-o`, exit 1 | `"ambiguous"` / `"not_found"` document on stdout or `-o` |
| Any other ambiguous or missing selection | Diagnostic on stderr: the candidates or suggestions, or a missed name's [close names](#failed-reads), [import hint](#import-hint) and project search | `"ambiguous"` / `"not_found"` document on stdout or `-o` |
| Syntax error, unsupported input, project analysis failure (`Config`, `Binding`, `UnresolvedImport`) | `path:line:column: message` on stderr | `"error"` document on stdout or `-o` |
| Unreadable file, invalid position, file outside the project | Diagnostic on stderr | `"error"` document on stdout or `-o` |
| Commit that [`--rev`](#old-revisions) cannot read (`input.revision`) | `CODE: message` on stderr | `"error"` document on stdout or `-o` |
| Usage error | `CODE: message` on stderr | `"error"` document on stdout, never `-o` |
| Service transport failure (`transport.*`) | `CODE: message`, then `why` and `next` where it has them, on stderr | `"error"` document on stdout or `-o` |
| Failure to write the result | `CODE: message` on stderr | `CODE: message` on stderr |

A JSON outcome never writes stderr, so its document and exit status identify
it. A display cut ([Display limits](#display-limits)) changes neither an exit
code nor a channel. A reader that closes stdout early, as `head` does, had what
it wanted: a query stops reading files and ends without a message, with the exit
code of what it did until then. An edit reports it, since its reader must learn
what the edit did. A document is built only in the format requested. Its `file` and
`error.path` hold exact paths only: a path that is not Unicode (possible on
Linux, for example under a working directory whose name is not Unicode) is
`null` there, and the error message names it in a lossy form. A text failure
never creates or replaces the `-o` file. Of several outlines, `-o` receives the
rows of those that succeeded, and is left alone when none has a row to print
because each failed or matched nothing. A usage error, a transport failure
(the service could not start or be reached, or its runtime directory is not
private), and a failed write leave no outcome: each is a failure with a
category and a code from the [CLI reference](cli-reference.md#failure-codes),
whose text is `CODE: message` and whose document is
`{"operation", "outcome": "error", "error": {"category", "code", "message"}}`.
A lock failure (`transport.lock`, exit `2`) retains its path and OS cause,
and names the selected runtime directory's `TMPDIR`/`TSPARSE_SERVICE_DIR`
remedy, including why `TMPDIR` was skipped. A passing doctor metadata
check does not prove permission to create or open a lock.

A failure with a remedy adds it: a runtime directory of this user's that is
not private prints `  why: …` and `  next: chmod 700 DIR`, which the document
gives as `why` and `next: {"argv": [...]}`, and a remedy that is not one
command, such as setting `TSPARSE_SERVICE_DIR`, prints as `  next: …` and is
`remedy` in the document. Each transport cause keeps its own code
(`transport.directory`, `transport.socket`, `transport.lock`,
`transport.startup`, `transport.timeout`, `transport.protocol`,
`transport.identity`), with `--json` as with text.
A usage failure's document goes to stdout, never `-o`, since the request
that named `-o` was not valid; a usage error about `--json` itself, or an
argument that is not Unicode, stays text. A transport failure never becomes
a direct load. A result that cannot be written is one diagnostic, never
followed by a second document. An empty file has an empty,
successful outline, which stderr says in text. Unlike reference name queries, which succeed with no
groups, a show selector that matches nothing exits 1. A position outside the
file, past the end of its line, or inside a surrogate pair is invalid (exit 2);
a valid position on no declaration name or anchor and in no statement's first
token ([statement sites](#statement-sites)) is a missing selection.

## The declaration catalog

Outline and show use one catalog of **syntax sites**, not merged symbols:
overloads, merged interfaces, and two blocks of one namespace are separate
entries. Inclusion, containment, and labels port TypeScript 7.0.2's document
symbols (`getDocumentSymbolsForChildren`, `newDocumentSymbol`, and
`getUnnamedNodeLabel` in `internal/ls/symbols.go`), apart from the differences
below. An entry's children are the entries inside it; other syntax is
transparent.

| Syntax | Kind | Children |
| --- | --- | --- |
| Function declaration; function expression or arrow that is not a variable's or property's initializer | `function` | body |
| Class declaration; class expression that is not an initializer | `class` | members (a static block is transparent) |
| Interface | `interface` | members |
| Type alias | `type` | none |
| Enum, enum member | `enum`, `enum_member` | members, none |
| `namespace A.B.C` (one entry) | `namespace` | innermost body |
| `declare module "m"`, `declare global` | `module` | body |
| Method (class or object literal), method signature | `method` | body |
| Get or set accessor | `accessor` | body |
| Constructor | `constructor` | body; parameter properties follow it as `property` siblings |
| Call, construct, and index signatures | `signature` | none |
| Property declaration, property signature, property assignment | `property` | initializer's contents |
| Variable or binding element with an identifier name | `variable` | initializer's contents |
| Default import, namespace import, import specifier, `import x =` | `import` | none |
| Export specifier; `export =` | `export` | none; the expression |

A variable declared with a binding pattern has one entry per identifier
binding and no children from its initializer. An initializer adds no entry of
its own: `const run = () => { function step() {} }` lists `step` under `run`,
and `const run = wrap(() => {})` lists `wrap() callback` under `run`. Function
bodies are traversed; parameters, types, type parameters, decorators, and
heritage clauses are not. Shorthand properties, spreads (object, array, and
argument spreads alike), `export default <expression>`, `export *`, and
assignments have no entry and are transparent: their contents belong to the
enclosing entry. `const merged = { ...{ run() { function step() {} } } }`
lists `run` under `merged` and `step` under `run`, and `{ ...build(() => {}) }`
lists `build() callback`; a shorthand property's default in a destructuring
assignment, `({ a = function fallback() {} } = value)`, lists `fallback`.

Kinds are this tool's own vocabulary, shared by text and JSON. A
function-valued variable is still a `variable`; a class arrow field or object
property is still a `property`. One more kind, `statement`, belongs only to
[statement sites](#statement-sites), which `--at` selects and which are never
outline entries.

### Labels, keys, and selectors

Each entry has a **label** for presentation and, when its name is exact, a
**key** for selection. Labels follow `getTextOfName` and
`getUnnamedNodeLabel`:

- Identifiers and private names: decoded (`caf\u00e9` is `café`, `#count`).
- String names: double-quoted and escaped as the compiler's printer does
  (`"display-name"`, `"\uD800"`); numeric names: normalized (`0x10` is `16`).
- Computed names: a literal's rendering (`["lit"]` is `"lit"`), else source
  text (`[Symbol.iterator]`).
- A dotted namespace: its chain, `A.B.C`. `export =`: `export=`.
- An anonymous default-exported function or class: `default`.
- An anonymous function passed directly to a call whose callee is a name or
  property-access chain: `name(args) callback`, with string and template
  arguments as written and line breaks removed (`describe('runs') callback`).
- A function or class expression assigned with `=`: the assigned name
  (`handler = function () {}` is `handler`).
- Otherwise `<function>`, `<class>`, `constructor`, `()`, `new()`, or `[]`.

A key exists only for a decoded identifier or private name, a string name
without an unpaired surrogate (its exact value), a numeric name (its normalized
text), and a dotted namespace (its segments). Computed names, string names with
an unpaired surrogate, assigned names, and every synthesized label have none;
such entries are selected by position. Imports and exports have keys only
where TypeScript's project-wide name search counts them as declarations
(`ProvideWorkspaceSymbols` over `computeDeclarationMap`, which `tsc --lsp`
answers as `workspace/symbol`): an import or export specifier only when it
renames (`{ a as b }` declares `b`; `{ a }` and `export { a }` declare
nothing), a namespace import and `import x =` always, and a default import's
name never. So `--name createThing` selects the function, not each file that
imports or re-exports it, while `--name made` selects
`import { createThing as made }`. A specifier without a key keeps its entry,
label, and anchor, and `--at` on its name shows its whole declaration; a
`--name` that misses its file names it ([import hint](#import-hint)).
The project edit [`remove_reexport`](editing.md) selects by the name
the module exports, including an unrenamed specifier.
A `move_declaration` name searches only the top level. In a
`delete_declaration` batch a name selects all declarations of one symbol,
and a test statement can be selected at its first token. The rows of a
deletion refusal select the smallest enclosing declarations or tests in
`--show -`, including a local helper in a suite. An `at` entry can also
select a default export assignment or an entire destructuring statement.
The deletion checks uses of every binding it removes.
Only imports and exports follow workspace symbols: object-literal properties
keep their keys (workspace symbols omit them), so a name shared by a
declaration and a property, often a test mock, is ambiguous and `--at`
chooses; a dotted namespace is keyed by its segments, not by its joined
name. Two different unpaired surrogates have
different labels and no keys, so they never merge with each other or with a
literal U+FFFD, whose escape `"\uFFFD"` and literal form name one property.

`--name` matches exact keys, with exact case and no fuzzy matching. A selector
is key segments joined with `.`, so it can spell exactly the segments that are
non-empty and contain no `.`; one rule decides both which selectors match and
which entries report a `selector`. Each entry's key is one segment, except a
dotted namespace's, which is its chain's segments (`namespace A.B.C` has the
segments `A`, `B`, `C`). A selector matches an entry when its segments, read
from the end, are the entry's key segments and then the key segments of its
nearest keyed ancestors, in order, ending anywhere: ancestors without a key,
such as callbacks, are skipped, and ancestors beyond the selector are
unconstrained, so `b.c` also matches inside `X.a.b.c`. Hence `C`, `B.C`, and
`A.B.C` select `namespace A.B.C`, and `C.deep` and `A.B.C.deep` select `deep`
inside it, while `A` and `A.B` select nothing, because the site declares `C`
within `A.B`. `settings.display-name`, `Secrets.string method`, and
`@scope/pkg.X` are selectors; a selector with an empty segment (`settings..e`,
`.x`, `x.`, or the empty name) matches nothing, and an entry whose key contains
`.` or is empty (the properties `"a.b"` and `""`), and every entry inside it,
has no `selector` and is selected by position. Each entry's `selector` field is its full qualified name, present
exactly when `--name` can spell it. Other entries may share it, as the static and
the instance `run` of one class do. The command in a candidate's `next.argv`
selects that candidate alone.

`--at LINE:COLUMN` selects the entries whose name token (any segment of a
dotted namespace, a constructor's `constructor` keyword, a computed name's
whole `[…]`), a parameter property's first modifier, or anchor contains the
position; a name's end is outside it. One
entry is found; several are candidates. Only when no entry matches does the
position select a [statement site](#statement-sites). An entry's **anchor** is
its name's first character, the first segment of a dotted namespace, or the
first token of an unnamed site (including decorators and modifiers). Outline
entries and ambiguity candidates always carry an anchor that `--at` selects.

When several entries match, show [prints or lists](#failed-reads) every candidate rather than choosing:
overloads, same-named locals in different blocks, merged declarations, and a
renaming import or export beside a declaration of the same name all remain
separate.

### Narrowing a read

For `--show --name launch`, add `--kind function` to exclude methods and
variables, including variables initialized by arrows. Use the exact,
case-sensitive [outline kind](#the-declaration-catalog). The kind
`statement` is invalid here. Add `--top-level` to keep only catalog roots
(depth 1). An anonymous callback has no key but its children are still
nested. Syntax transparent to the outline remains transparent. The two
filters intersect before counting matches, even in a project-wide search.
A filtered miss stays a miss. References and edits accept neither filter.

### Failed reads

A `--show` that selects no one declaration exits 1. Where the answer to its
retry is short, it prints that answer at once: **at most 100 lines, and at least
one, of all the declarations together**. The rule is the same for every selector and flag, for
[a batch](#batch-reads), and for each of several selections, whose limits are
separate. It holds in file mode, through the service and with `--direct`, and
the source comes from the same text that the selection was made in. Edits and the
other operations refuse such a selection as before, without source.

**An ambiguous selection** prints every candidate, each under its own heading:

```text
src/stores.ts: `read` matches 2 declarations; the source of each follows

src/stores.ts:2:3 method read (Memory.read)
2 | read(key: string) {
3 |     return this.rows.get(key);
4 |   }

src/stores.ts:9:3 method read (Disk.read)
 9 | read(key: string) {
10 |     return open(key);
11 |   }
```

Above the limit it lists the candidates, each with the command that reads it.

**A missed position or line** prints the smallest declaration that contains it.
That declaration contains the whole of a missed line, from its first token to its
last:

```text
src/stores.ts:3:15: no declaration is named or anchored at this position
src/stores.ts:3:5 statement return this.rows.get(key)  tsparse --show --at src/stores.ts:3:5

src/stores.ts:2:3 method read (Memory.read) contains 3:15
2 | read(key: string) {
3 |     return this.rows.get(key);
4 |   }
```

Several names can share one statement: `const a = f(1), b = 2`, a destructuring, an
import or an export. Each contains only its own part of it, such as `a = f(1)`, or
`x as y` in an import, and is still shown with the whole statement. None contains
what they share, such as the module's name. A name that has a statement to itself
contains all of it.

The innermost statement around the position is only suggested, with its command.
So is a containing declaration above the limit, and the nearest declaration where
none contains the position, as on a blank line between two. Ties for the
nearest favor the nearest anchor by UTF-8 byte distance, then the earlier
anchor. A suggestion is omitted if its anchor would select a different site.
An invalid position remains an error (exit 2).

The lines counted are those the retry would show with the request's
[line filters](#selected-lines), so `--lines` and `--match` can bring a long
candidate under the limit. A candidate in which they select nothing says so, as
its retry does, and adds no line. Where they select nothing in any candidate, there
is no source to print, so the candidates are listed. More than 100 candidates are
always listed.

`--limit` does not decide whether source is printed. It cuts the lines of each
printed declaration, as it does for a declaration found, around the missed
position. The first line then says so: `the source of each follows, 1 of 2 cut`, or
`the source that follows is cut`. Where the candidates are listed, the limit bounds
that list.

An answer with source is a result: text on stdout or in the `-o` file, whose
first line says why the selection failed. An answer without source is a
diagnostic on stderr, and leaves the `-o` file alone. In JSON each printed
candidate or suggestion gains `range` and `source`, or `spans` and `omitted`
with an excerpt option, and `display` where a limit cut it. A containing
declaration also has `"contains": true`.

**A missed name** never prints a declaration in its place. After its first line
come, where there are any:

1. At most three names of FILE close to it, each with the command that reads its
   declaration. These are, in this order: the same last segment under another
   parent; the same name in another case; the one that TypeScript would suggest
   for a misspelling; and a name of whole words that contains the asked one or is
   contained in it, as `runReviewSchema` contains `reviewSchema`.
   Within each, names under the parent that the request gives come first, and
   then their order in the file decides. The overloads of a function are one name.
   `--kind` and `--top-level` hold for them too.
2. The [import hint](#import-hint).
3. The command that searches a project for the name. It names the nearest
   `tsconfig.json` in FILE's directory or above it, which TypeScript would use
   there, or the request's own project. Looking for one reads no
   configuration, so it may not include FILE. Where there is none the command has
   the placeholder `TSCONFIG`. Where one cannot be looked for, such as in a
   directory without permission, the line says so.

```text
src/a.ts: no declaration matches `Queue.read`; names close to it:
src/a.ts:5:3 method read (Store.read)  tsparse --show src/a.ts:Store.read
src/a.ts:10:3 method read (Cache.read)  tsparse --show src/a.ts:Cache.read
search the nearest project for it with: tsparse --show --project tsconfig.json --name Queue.read
```

A close name is `FILE:NAME` where NAME selects it alone and fits the
[operand grammar](#selectors), and its position otherwise. JSON lists them under
`suggestions`, each with its command, and with its `selector` only where that
selects it alone. The document's `next.argv` is the search, or `next.failure` the
reason that there is none. A name that no file of a project declares, searched
without FILE, has only the first line.

With `--project`, a dotted name may be a [member of a
type](references.md#members-through-a-type), which a show does not ask for. Where a
declaration has the first part of the name, or FILE imports it, the miss gives the search
that does. It does not say that there is such a member. JSON has the part and the command
in `head`.

```text
tsconfig.json: no declaration matches `Conversation.promptCount`
`Conversation` is declared; ask its type for the rest with: tsparse --references --project tsconfig.json --name Conversation.promptCount
```

Each suggestion and each candidate includes an exact `--show` retry: the
shell-quoted command in text, except under a heading with source, and `next.argv`
in JSON. The retry names its file [as text does](#paths-in-text), or absolutely in
JSON, and keeps the original `--project` spelling, which reaches the same
service. Run it from the working directory it was printed in. It reads the
whole site with ordinary display defaults. It omits output paths, excerpt
filters and `--direct`. A cap's `display.next` separately expands the original
request.

### Statement sites

When no entry matches a position, `--at` selects the statement whose first
token contains it, from the token's first character up to but not including
its end, as a **statement site**; otherwise the selection is missing, with
the text `no declaration is named or anchored at this position` and exit 1.
Every position that selects an entry keeps selecting exactly that entry or
those candidates, so a statement site never shadows an entry. This is a
deliberate addition: TypeScript's document symbols have no statements.

A statement is any node of the final syntax tree that TypeScript's
`IsStatement` accepts (`syntax::is_statement`): expression, control-flow,
variable, declaration, import, and export statements, wherever they are,
including the unbraced body of an `if`, `else`, loop, `with`, or label, and
every block except a function body and a `try`, `catch`, or `finally` block,
so a class static block's body is one. Its first token is the first token of
its range (TypeScript's `getFirstToken`, `Ast::first_token_span`): decorators
and modifiers included, leading comments and JSDoc excluded, scanned without
the parser's rescans, so a statement that begins with a regular expression or
JSX has `/`, `/=`, or `<` as its first token. A token is the first token of at
most one statement, so a position selects a statement site only alone, never among
an ambiguous selection's candidates. A [line](#a-line) that several tests or
imports share lists each.

In this file:

```ts
 1 import { describe, it, test, beforeEach, expect } from "vitest";
 2 class Widget {}
 3 describe(Widget.name, () => {
 4   beforeEach(() => {});
 5   it.each([1, 2])("adds %i", (n) => { expect(n).toBeTruthy(); });
 …
10   it.skip("skipped one", () => {});
```

`--at 10:3` and `--at 10:4`, both in `it`, select line 10's statement, and
`--at 10:5`, the `.`, selects nothing. `--at 4:3` selects the hook's
statement and `--at 5:3` the `it.each` statement, while `--at 5:30`, the `(`
of `(n)`, is the callback entry's anchor and still selects the callback.
`--at 1:1`, on `import`, selects the import declaration (`--at 1:10`, on
`describe`, still selects that specifier, with the same excerpt), and
`--at 2:1`, on `class`, selects the class statement while `--at 2:7` selects
the class. Likewise `export` in `export { a }` or `export function f() {}`,
`function` in `function f() {}`, and `const` in `const x = 1;` select their
whole statements. A position an entry claims keeps the entry: the first token
of `x => {};` and `async () => {};` is the arrow's anchor;
`export default function () {}`, `export default class {}`, and `export = f(…)`
have entries anchored at `export`; and a statement inside a computed name,
`[(() => { f(); })()]() {}`, lies in the member's name token. `@dec export
class C {}` is one statement whose first token is `@`; its `export` and
`class` begin no statement and select nothing. In `a: b: f();` the first
tokens are `a`, `b`, and `f`, and in `if (a) if (b) f();` the two `if`s and
`f`.

A statement site is reported as a declaration of kind `statement`:

- `label`: the statement's text without a final `;`, rendered as a signature
  is: each run of whitespace and comments between tokens becomes one space,
  function block bodies and class member lists become `{ … }`, a string,
  template, or JSX text literal that spans lines becomes `…`, and past 160
  characters the text is cut at the renderer's last boundary and ends with
  `…`. With no name, the cut may fall at the start, so a statement whose first
  160 characters hold no boundary, such as a long `a.b().c()…` chain, is `…`
  alone. This is the one label that abbreviates: the rule that labels are
  never truncated protects names, and a statement site has none. An empty
  statement, `;`, has the empty label, so its text line ends `statement `
  with the space before the label.
- `anchor`: the start of its first token. `range`, and the excerpt `--show`
  prints: the statement from its first token through its last, including a
  final `;`. The `lines` display limit applies as to any excerpt.
- `depth`: one more than the greatest depth among the outline entries whose
  range contains the statement's range and differs from it, or 1. Show does
  not print it; edit documents and plans, which serialize the whole site, do.
- No `key`, `selector`, or `signature`, so `--name` never selects a statement
  site. Statement sites are kept apart from the catalog's entries: the
  outline, every entry, its place, and name selection, in a file or a
  project, are unchanged.

```text
edge-cases.test.ts:10:3 statement it.skip("skipped one", () => { … })
10 | it.skip("skipped one", () => {});
```

```json
{"declaration":{"anchor":{"column":3,"line":10},"kind":"statement","label":"it.skip(\"skipped one\", () => { … })","range":{"end":{"column":36,"line":10},"start":{"column":3,"line":10}}},"file":"/abs/edge-cases.test.ts","operation":"show","outcome":"found","source":"it.skip(\"skipped one\", () => {});"}
```

With `--project`, through the service or `--direct`, a position selects as
in the file, with files named as project results name them. Edits select
the same sites: [statement insertion](editing.md#statement-insertion-e2)
inserts after a statement site in a statement list, and its refusal at a
callback names the position that selects the callback's innermost enclosing
statement when that statement is in a statement list and the position
selects only it;
[body replacement](editing.md#body-replacement-e1) refuses one. `--type` and
`--references` select tokens by their own rules, not catalog sites, and are
unchanged.

### Ranges, excerpts, and signatures

An entry's range, which show prints, runs from its first token, including
decorators and modifiers, through its last token; leading comments, including
JSDoc, are excluded. A variable binding's range is its variable statement,
which may include sibling bindings (a loop's declaration list, or the variable
alone in a `catch` clause). An import or export specifier's range is its whole
import or export declaration. The library returns the exact excerpt. The CLI can [select lines](#selected-lines) and [cap output](#display-limits).

A signature summarizes written syntax on one line, without inferred types:
the header through the parameters and return type for callables, the
declaration up to its member list for classes, interfaces, enums, and
namespaces, and the whole declaration for other entries. Whitespace and
comments between tokens collapse to one space; nested function and class bodies
become `{ … }`; a string, template, or JSX text literal that spans lines becomes
`…`; and a signature longer than 160 characters ends with `…` at a token
boundary after the name. Before outline display limits, literal and token contents are never altered: a
literal the signature keeps is kept whole, including trailing spaces, tabs, or
NBSP in JSX text, and only the whitespace generated between tokens can end
before the `…`.
Callbacks and other anonymous function or class expressions, bindings in a
pattern, and import or export specifiers have no signature; their label
identifies them.

## Output

### Rows

The text outline prints one row for each declaration, complete in itself, so
that `rg`, `sort` or `head` leaves every row it keeps readable:

```text
1:8 import def, alias, Only from "./other"
2:13 import ns from "./other"
4:17 function export function createRunHost(deps: Deps)  6 lines
5:12 function function createRunHost.startEligible()  3 lines, 1 more inside
8:27 method createRunHost.run()
10:14 class export class Store  6 lines
11:3 constructor constructor(private readonly db: Db) in Store
11:15 property private readonly Store.db: Db
12:10 method static Store.read(id: string)  3 lines
16:19 export other from "./other"
```

A row is `[FILE:]LINE:COLUMN KIND SIGNATURE`:

- **Position.** `FILE:LINE:COLUMN` finds in `--show` and every other operation
  what the row names. That is the first character of its name, except where a
  position there finds something else: the row of a parameter property begins at
  its first modifier, such as `private`, which finds the member and not the
  parameter, and the row of `namespace A.B` at `B`. A document's `anchor` is the
  [name](#labels-keys-and-selectors) for these too. A computed name, such as `["read"]`, is found
  by `--show` at its row's position, and by `--references` only
  [inside the brackets](#a-line). `FILE:` begins a row when several files or a
  directory are given or with `-H` (`--with-filename`), spelled as
  [every path in text](#paths-in-text). No line names the file above the rows.
- **Signature.** This is the [signature](#ranges-excerpts-and-signatures) with
  the declared name written as its qualified name, `static Store.read(id:
  string)`: the names of the declarations around it, then its own. A name that is
  no part of a selector stays as written, in quotes or brackets, such as
  `Name."my key"` and `Range.[Symbol.iterator]()`. Two entries may have the same
  qualified name, as overloads do; the position tells them apart. An entry
  without a signature prints its qualified name, and each name that a pattern
  binds has its own row.
- **Without a name.** A callback, a constructor, a call signature or an unnamed
  default export prints its signature or else its label, then `in PARENT` when a
  declaration is around it: the qualified name of the nearest one that has a name,
  or the label of the one around it when none has. The words keep the text from
  being taken for a selector.
- **Size.** Two spaces and `N lines` follow when the declaration spans several
  lines, and `N more inside` when `--depth` hides rows in it. Each hidden row is
  counted once, in the row nearest to it.
- **Imports and re-exports.** An import declaration is one row, at its first
  name, of all names it declares: the first eight and `… N more`, or all of them
  with `--all`. Its row and that of each re-exported name end with
  `from "MODULE"`. `export *` and an import for its side effects declare no name
  and are no entries, so they have no row.
- **One line.** A line separator or another control character that a literal
  contains is written as its escape, such as `\u2028`. A tab stays.

`--depth` shows two levels by default. `--all` shows everything: it means `--depth all --limit all
--literal-limit all`, and every imported name. A narrower flag beside it wins,
in either order. What rows leave out is announced on stderr, with the command
that shows it ([display limits](#display-limits)).

Several files are answered in the order given. One that fails is reported on
stderr and stops no other, and the exit code is the highest of any. With
`--project` one state of the project answers them all.

### Directories

A directory stands for the TypeScript and JavaScript files in it, `.d.ts` files
among them, in the order of their paths' bytes:

- **In a git repository,** those that git tracks or would track: its untracked
  files that no ignore rule excludes are among them, and a tracked file that was
  deleted is not, nor one whose path now leads through a link to a directory.
- **Outside a repository, for a directory that git ignores, and where `git`
  cannot be run,** those a walk finds, which skips `node_modules` and every name
  that starts with a dot. The directory named may itself be either.
- **With `--project`,** the project's searched files in it, from one state of the
  project, whatever git ignores.

A repository that git or a walk meets on the way, a submodule or any directory with
a `.git`, answers for its own files through its own git. Files that the outer
repository itself tracks there are the outer one's.

A symbolic link to a directory is not followed, except one that the request
names. A directory without such a file exits 1 and says so. Any other failure of
`git` is reported and never replaced by a walk. A file that fails, or a directory
or repository that cannot be read, is named on stderr with exit 1, and every other
file is answered. So is each warning of `git`, which lists files that it should
ignore when it cannot read a `.gitignore`. Only a warning that it cannot read a file
named by its whole path is a notice that changes no exit code: that is the ignore
file from the user's configuration, which a sandbox may withhold. A repository whose
`.git` cannot be read is one that cannot be read, although git takes it for none. A
file that two operands name is answered for each.

`--limit` counts rows over the whole directory. Its rows then wait for the last
file, because the notice that comes before them counts them all, but no more of
them are kept than are printed. Under `--limit all`, `--all` and `-o` nothing is
counted in advance: the rows of each file are written before the next is read, so
that the first appear at once and memory grows with the number of paths, not with
source or rows. A literal that `--literal-limit` still shortens is then announced
after the rows.
With `--project` the service sends the text of the directory's files in one
answer, which the command holds while it writes their rows.

`--no-tests` leaves the [tests and stories](references.md#command) out of a
directory and of the files that `-` names, and stderr counts them. Without
`--project` a path counts from the working directory, and one outside it by its
last segments. A file that is an operand itself is answered in any case. Where a
directory or a list has nothing else, the exit code is 1.

```text
src: --no-tests left out 41 of 130 files (tests and stories)
src: 254498 rows, the first 200 shown; see all with: tsparse --outline src --limit all
docs: no TypeScript or JavaScript files that git tracks or would track
```

### Rows of JSON

`--outline --jsonl` prints the same rows as JSON for `jq`, one flat object on each
line. It takes the operands and filters of the text form. Every object has these
eleven fields in this order, `null` where one does not apply:

| Field | Value |
| --- | --- |
| `file` | The file, spelled as [every path in text](#paths-in-text) |
| `rev` | The whole commit that [`--rev`](#old-revisions) reads the file at, which `selector` does not say |
| `line`, `column` | The position that a text row begins with |
| `end` | The last line of the declaration |
| `kind` | The kind, as in a text row |
| `name` | The qualified name as a text row writes it, for reading; `null` for a callback, a constructor or another declaration without a name |
| `exported` | Whether the file itself exports it (below) |
| `signature` | What a text row prints after the kind; `null` where that is a name alone, as for a name of an import, of `export { … }` or of a binding pattern |
| `module` | The module that an import or a re-export names, exactly and without quotes |
| `selector` | The operand that selects this declaration and no other, for `--show` and the operations of a project |

```json
{"file":"src/app.ts","rev":null,"line":12,"column":10,"end":14,"kind":"method","name":"Store.read","exported":false,"signature":"static Store.read(id: string)","module":null,"selector":"src/app.ts:Store.read"}
```

- **An import has one row for each name,** and `--limit` counts them so.
- **No limit shortens a row:** each literal is whole, and characters that a text
  row escapes are themselves. A signature ends where it does with `--all`.
- **`exported`** is true for a declaration with an `export` modifier, for each
  declaration whose name an `export { … }` without `from`, an `export default` or
  an `export =` of the same module lists, an import among them, and for the rows
  of those exports themselves. It is false for a member, also of an exported
  class, and for an assignment to `module.exports`, which is no syntax of an
  export.
- **`selector`** is `FILE:NAME` when that selects this declaration alone and fits
  the [grammar](#selectors), and otherwise `FILE:LINE:COLUMN`.
- **`module`** is given as its literal, with its quotes, when it is not Unicode or
  itself begins with a quote, so that two modules never have one name.
- **`--match`** tests the text of the row, not its JSON, and an import that
  matches has all its names.
- **`--depth`** hides rows as in text. A row of JSON cannot say how many are hidden
  in it, so stderr does, unless the request gives `--depth`. The command lifts the
  limit too where all levels together exceed it:

```text
src: 6 rows, not the 1 that --depth 2 hides; see all with: tsparse --outline --jsonl src --depth all
src/app.ts: 97 rows, not the 122 that --depth 2 hides; see all with: tsparse --outline --jsonl src/app.ts --limit all --depth all
```

### Match

`--outline --match TEXT` prints the rows that contain TEXT, and `--show --match
TEXT` the lines of the declaration that do ([selected lines](#selected-lines)).
Both follow one rule:

- Case is ignored, by Unicode's simple case folding, so `É` finds `é`, and `ß`
  does not find `ss`.
- `|` separates literals, any of which matches. `\|` is a bar. Every other
  character is itself, `\` and spaces included; there are no patterns.
- An empty literal, as in `a|`, and a line break are usage errors (exit 2).

A row is matched as `--all` prints it, without its `FILE:`: the position, the
kind, the qualified name, the module and the line count are all text of it. The
outline searches every level unless `--depth` is given. A row is matched before a
limit shortens it, and is printed with the text that matched: a literal continues
as far as the match, and an import row names what matched beyond its eighth name.
The signature itself ends after about 160 characters, with `--all` too, and
nothing after that is searched. When no row matches, stderr says how many were
searched, and how many `--depth` hid:

```text
src/host.ts: no row contains "nope" or "nada"; 5 rows searched, not the 6 that --depth 1 hides
```

Files that a search names, as in `rg -l lease src | tsparse --outline - --match
Host`, are one question: all of them without a matching row are one line, and the exit
code is 1 as for one file.

```text
-: no row contains "nope" or "nada" in 214 of 230 files; 5120 rows searched
```

### Source and documents

Text show prints the anchor, kind, and label, then the excerpt with its
original line numbers. A declaration inside another also has its qualified name in
parentheses, as candidate lists have, so that a line which fell into a small one
leads to what is around it: drop the last part of the name. One that no `FILE:NAME`
selects, such as a constructor, a callback, a statement or a property `"a.b"` or
`"a b"`, ends with `in` and the nearest name around it that one does, as in
`src/host.ts:9:3 constructor constructor in RunHost`. `--lines` and `--match` leave
both as they are.

```text
src/host.ts:2:12 function startEligible (createRunHost.startEligible)
2 | function startEligible() {
3 |     return true;
4 |   }
```

The JSON outline is a document of entries, not of rows: it nests them, and has one
for each imported name. JSON documents share `operation`, `outcome`, and a path base: an absolute
`file` in file navigation, and `project` in project mode. Entries carry
`label`, `kind`, `anchor`, `range`, and `children`, and `key`, `selector`, and
`signature` when present. An entry whose children the depth hides has
`"children": []` and `omitted_children`. A `found` document's `file` is the
declaration's file; an `ambiguous` or `not_found` document's `file` is the file
the selection searched, absent when a project-wide name searched every file.

```json
{"operation":"outline","outcome":"ok","file":"/abs/src/host.ts","entries":[
  {"label":"createRunHost","key":"createRunHost","selector":"createRunHost","kind":"function",
   "anchor":{"line":1,"column":17},
   "range":{"start":{"line":1,"column":1},"end":{"line":6,"column":2}},
   "signature":"export function createRunHost(deps: Deps)","children":[],"omitted_children":2}]}
{"operation":"show","outcome":"found","file":"/abs/src/host.ts","declaration":{…},"source":"run() {}"}
{"operation":"show","outcome":"ambiguous","file":"/abs/src/host.ts","query":{"name":"overload"},
 "candidates":[{"file":"/abs/src/host.ts","label":"overload","kind":"function","key":"overload",
   "selector":"overload","anchor":{"line":7,"column":10},
   "range":{"start":{"line":7,"column":1},"end":{"line":7,"column":36}},
   "source":"function overload(a: string): void;","next":{"argv":["tsparse","--show","--at","/abs/src/host.ts:7:10"]}}, …]}
{"operation":"show","outcome":"not_found","file":"/abs/src/host.ts","query":{"at":{"line":3,"column":12}},
 "suggestions":[{"file":"/abs/src/host.ts","kind":"statement","label":"return true","anchor":{"line":3,"column":5},
   "next":{"argv":["tsparse","--show","--at","/abs/src/host.ts:3:5"]}},
  {"file":"/abs/src/host.ts","kind":"function","label":"startEligible","key":"startEligible",
   "selector":"createRunHost.startEligible","anchor":{"line":2,"column":12},"contains":true,
   "range":{"start":{"line":2,"column":3},"end":{"line":4,"column":4}},
   "source":"function startEligible() {\n    return true;\n  }",
   "next":{"argv":["tsparse","--show","--at","/abs/src/host.ts:2:12"]}}]}
{"operation":"outline","outcome":"error","file":"/abs/src/broken.ts","error":{"kind":"Syntax",
 "message":"Expected a binding identifier","path":"/abs/src/broken.ts","position":{"line":1,"column":7}}}
```

A candidate's `file` and `anchor` form the next request directly:
`tsparse --show --at /abs/src/host.ts:7:10`, or
`tsparse --show --at 7:10 /abs/src/host.ts`. File navigation's error kinds are
`Io`, `Syntax`, `ResourceLimit` (a file nesting deeper than the parser's
grammar budget), `Unsupported`, `InvalidPosition`, and `LineMismatch`, for a [hit whose text is not on its line](#input-from-a-search); each kind's exit code
has one owner shared with reference commands.

In project mode, as in reference results, `project` is the configuration's
canonical path and every `file` is relative to its directory with `/`
separators (`../` for a searched file outside it). Text names files
[from the working directory](#paths-in-text) instead: the configuration's
directory joined with the relative file, with `..` segments resolved, which is
exact because that directory is canonical. Join a JSON
candidate's `file` to the directory of `project`, or pass a text candidate's
`FILE:LINE:COLUMN` as a selector. A text candidate line includes its
qualified `selector` in parentheses when it has one, so containment can choose
between candidates without opening their files. A project-wide name names the
configuration as the scope of its text diagnostics.

```json
{"operation":"outline","outcome":"ok","project":"/abs/app/tsconfig.json","file":"src/host.ts","entries":[…]}
{"operation":"show","outcome":"ambiguous","project":"/abs/app/tsconfig.json","query":{"name":"run"},
 "candidates":[{"file":"src/host.ts","label":"run","kind":"method","key":"run",
   "selector":"createRunHost.run","anchor":{"line":5,"column":27},"range":{…},"source":"run() {}","next":{"argv":["tsparse","--show","--project","/abs/app/tsconfig.json","--at","/abs/app/src/host.ts:5:27"]}},
  {"file":"src/other.ts","label":"run","kind":"function","key":"run","selector":"run",
   "anchor":{"line":1,"column":17},"range":{…},"source":"export function run() {}","next":{"argv":["tsparse","--show","--project","/abs/app/tsconfig.json","--at","/abs/app/src/other.ts:1:17"]}}]}
{"operation":"show","outcome":"found","project":"/abs/app/tsconfig.json","file":"src/other.ts",
 "declaration":{…},"source":"export function run() {}"}
{"operation":"outline","outcome":"error","project":"tsconfig.json","error":{"kind":"OutsideProject",
 "message":"not one of the project's searched files; the files, include, and exclude of tsconfig.json, or of a configuration it extends, decide which files are searched",
 "path":"outside/x.ts","position":null}}
```

```sh
tsparse --show --project /abs/app/tsconfig.json --at /abs/app/src/host.ts:5:27
tsparse --show --project /abs/app/tsconfig.json --name createRunHost.run
```

From `/abs/app`, the text of the ambiguous name is:

```text
tsconfig.json: `run` matches 2 declarations; the source of each follows

src/host.ts:5:27 method run (createRunHost.run)
5 | run() {}

src/other.ts:1:17 function run (run)
1 | export function run() {}
```

and, were the two [too long](#failed-reads) to print:

```text
tsconfig.json: `run` matches 2 declarations; select one with --at FILE:LINE:COLUMN
src/host.ts:5:27 method run (createRunHost.run)  tsparse --show --project /abs/app/tsconfig.json --at src/host.ts:5:27
src/other.ts:1:17 function run (run)  tsparse --show --project /abs/app/tsconfig.json --at src/other.ts:1:17
```

A project `error` document names the configuration as the request spelled it,
since a project that failed to load has no canonical path, and no `file`;
`error.path` locates the failure. Project error kinds add the project's
(`Config`, `Binding`, `UnresolvedImport`) and the query's (`OutsideProject`).
A diagnostic about the request's own file (`OutsideProject`,
`InvalidPosition`, `LineMismatch`) names it as the request spelled it; every other failure
names the captured file by its canonical path.

### Import hint

`--show --name NAME FILE` selects declared names only, so it misses a name
FILE imports or re-exports without declaring it. Such a miss, in file mode or
project mode, adds after the [close names](#failed-reads) one line per specifier of FILE
whose catalog entry has kind `import` or `export`, no key, and an identifier
name decoded exactly to NAME, in source order: a default import, `import {
a }` (also `import type { a }` and `import { type a }`), `export { a } from
"m"`, and `export { a }`. A renaming specifier, a namespace import, and
`import x =` have keys, so `--name` finds them; `export * as ns`, `export *`,
and `export default x` have no entry; a string name (`export { "a-b" }`) and
`export =` have no identifier name. Matching is by syntax alone, so an
undeclared `export { a };` matches too; what a specifier denotes is
`--definition`'s answer at its anchor ([references](references.md)).

```text
src/view.ts: no declaration matches `formatTitle`
`formatTitle` is imported from "./index" at src/view.ts:1:10; find its declaration with: tsparse --definition --project tsconfig.json --at src/view.ts:1:10
search the whole project for it with: tsparse --show --project tsconfig.json --name formatTitle
```

An import or re-export shows its decoded module as a JSON string.
A local `export { name }` reads `exported locally` and has no `module`,
even beside an import. An unrepresentable module name fails the affected
read as `Unsupported`. The document's command names FILE absolutely.
In project mode the command repeats the request's own
`--project` spelling, quoted where a shell needs it, and names no `--direct`,
so the service's and a direct answer are byte-identical. In file mode it names
the nearest `tsconfig.json`, as the [search](#failed-reads) after it does, or
`--project`'s placeholder, `TSCONFIG`, for the caller to fill in where there is
none. The `not_found` document gains `specifiers`, one
object per line with `kind`, optional `module` and `anchor` (in the document's `file`), and
`next` only where the command is complete:

```json
{"file":"src/view.ts","next":{"argv":["tsparse","--show","--project","tsconfig.json","--name","formatTitle"]},"operation":"show","outcome":"not_found","project":"/abs/tsconfig.json","query":{"name":"formatTitle"},"specifiers":[{"anchor":{"column":10,"line":1},"kind":"import","module":"./index","next":{"argv":["tsparse","--definition","--project","tsconfig.json","--at","/abs/src/view.ts:1:10"]}}]}
```

A miss that matches no specifier, a project-wide `--name`
without FILE, and an edit whose selection misses have no hint. The facts
come from FILE's complete catalog: in project mode one more projection of its
captured text, only on a miss, as `--at` projects it, and a failure to
project it fails the request as that input failure.

### Display limits

Outline, show, and the test view bound what they display; the library's
results are always complete, and a cut is a rendering decision. Each list has
a default, which `tsparse --OP --help --json` publishes under `limits`:

| List | Default | Counted |
| --- | --- | --- |
| Outline `entries` | 200 | [rows](#rows) of each FILE or [directory](#directories) after `--depth` chooses the levels and `--match` the rows, in source order; entries with `--json` |
| Outline `literal_chars` | 120 | per literal in a signature or per written callback argument |
| Test view `entries` | 200 | in source order, every level |
| Show `lines` | 400 | in file order after any line filters |
| Show `lines`, for a [`FILE:LINE`](#a-line) | 100 | around LINE, after any line filters |
| Show `candidates` | 50 | of an ambiguous selection whose source is not printed, in the order they are listed |
| Show `uses` | 50 | rows of [`--uses`](#what-a-declaration-uses) for each declaration printed, in the order of first use |
| Show `declarations` | 50 | rows of [`--show -`](#input-from-a-search), where the source is longer than 100 lines, and the selections that failed there |

For `--outline`, `--literal-limit N` keeps the first N Unicode scalar
values per literal (including delimiters and escapes as written) and
marks cuts with `…`. Use a positive decimal integer or `all`. The budget
applies to string, template, regular expression and JSX text tokens in
signatures and each string or template argument in a callback label.
Each entry keeps its own quoted name in full. Keys, selectors, anchors and ranges stay exact. This is independent
of `--limit` and does not cap entire rows. `--literal-limit all` restores
the ordinary one-line rendering, including its existing signature boundary
and multiline elisions. Use `--show` for the full source. A cut reports
the total and returned literal characters across displayed entries in
`display.literal_chars`. The expansion command lifts only the caps that cut this result.
For example, if only rows were omitted, the replay keeps the literal budget, and
may announce that a row it adds is shortened. Each budget defaults to unlimited with `-o`,
unless its flag supplies an explicit number.

`--limit N` (a positive number) shows at most N items of the list, in every
channel; `--limit all` shows every item. `--all` lifts every limit of an outline
or a show that no flag beside it sets. `-o` is the spillover channel: with
`-o` and neither limit specified, no list or literal is cut, so an excerpt that
reaches `-o` is complete, and an outline but for the names of an import past the
eighth, which only `--all` prints. Without `-o`, `--json` is cut like text and says so. A cut
keeps the first items and changes no outcome, field, or exit code: the
outline's `omitted_children` and `N more inside` still count what
`--depth` hides, a cut show is still `found`, and a cut ambiguity still exits
1 with every candidate counted in its first line. An ambiguity short enough to
[print](#failed-reads), whatever `--limit` says, shows every candidate, and the
limit cuts the lines of each.

For `--show-batch`, the show limits apply independently to each entry.
No limit removes a selection. Each cut gives a standalone `--show` command
that retrieves just that selection in full on stdout. This works with a
request read from stdin and leaves any saved batch result intact.

An outline's stdout holds only rows, so its notice goes to stderr, also with `-o`:
before the rows, unless they are [written as files are read](#directories). It
names the file or directory, the number of rows (of matching rows with `--match`),
how many are shown and how many a limit shortened, and the command that shows them
all. Names of an import past the eighth are lifted by
`--all`, for which the command keeps the depth of the request:

```text
src/app.ts: 1012 rows, the first 200 shown; see all with: tsparse --outline src/app.ts --limit all
src/app.ts: 231 rows match, the first 200 shown, 2 of them shortened; see all with: tsparse --outline src/app.ts --match run --limit all --literal-limit all
src/app.ts: 1 row shortened; see it whole with: tsparse --outline src/app.ts --depth 2 --all
```

The command shows everything that the notice says is missing, and every row that
the answer had, as whole as it was there. Of several files it reads one, on
stdout, so it asks for what the request had otherwise: `-H` for the file in each
row, and, in place of the `-o` that lifted a limit, `all` for that limit.

```text
src/app.ts: 3 rows shortened; see them whole with: tsparse --outline src/app.ts --literal-limit all -H --limit all
```

A cut `--references` result says so in the [same way](references.md#display-limit).
Other operations, and the test view, end a truncated result with the number of
items withheld
and a shell command to see them. The command repeats the original request
with `--limit all` in place of any `--limit` value.

```text
… 600 more lines; see all with: tsparse --show --name run src/host.ts --limit all, or write them to a file with -o FILE
… 12 more candidates; narrow with --name a.b or --at FILE:LINE:COLUMN, or see all with: tsparse --show --project tsconfig.json --name run --limit all
```

The command keeps the request's form and channel: a text outline's command
prints rows, and a document's prints the document. A cut show
prints the first N selected lines.
For a single read, listed candidates go to stderr even with `-o`. Their last line
suggests narrowing the selection. A cut document adds `display`, present
only when something was withheld, so every document that shows all its items
is unchanged; an unfiltered cut show's `source` is the first N lines of the excerpt,
ending before the line break after the last:

```json
"display": {"entries": {"returned": 200, "total": 1012},
            "next": {"argv": ["tsparse", "--outline", "src/app.ts", "--json", "--limit", "all"]},
            "truncated": true}
```

`next.argv` is the same command as an argument list, `tsparse` first.
Outside a read batch it keeps the request's `-o`, so following it writes
every item to the file the request named. It omits `--direct` to keep
service and direct answers byte-identical. Followed from the same working directory, a
project request's command (one with `--project`) answers through the
project's service, as every project request without `--direct` does; to
continue a `--direct` request (for example when the service directory is
unusable), add `--direct` to the printed command. A file request's command
reads its file in the process again.

## Checking names

`tsparse --check --project TSCONFIG [FILE ...]` says after an edit whether the names in
the changed files, and in the files that import from them, still resolve: a forgotten
import, an import that is left over, an export that is gone. It is no type check, and
refuses nothing. `--check` without `--project` stays the check of one file's
[syntax](#parsing).

```text
src/app.ts:12:9 unresolved_name retryPolicy; exported by src/lib/retry.ts:4:14
src/app.ts:2:10 not_exported checkRun from "./index"
src/app.ts:4:10 unused_import Job from "./types"
src/app.ts:5:21 missing_module "./draft"
checked 1 changed file and 0 importers: 4 problems, 1 name not judged (missing module "./draft")
```

[`--apply-patch PATCH --project TSCONFIG`](editing.md#patches) compares
these rows across the write or a proposed plan. Configuration changes compare
the whole project. The last line counts changed TypeScript files outside both
versions of the project. The patch prints only new problems and keeps its exit code.

**The rule** is TypeScript 7's: there is a row exactly where its checker reports one of
these codes, at the same place, under the options of the project. `Code` in
`src/checking.rs` names each, and `src/project/binding/link/unresolved.rs` ports the
functions that choose among them (`onFailedToResolveSymbol`,
`errorNoModuleMemberSymbol`, `reportUnusedImports`).

| Row | Codes | Of |
| --- | --- | --- |
| `unresolved_name` | 2304, 2552 | a name without a declaration; 2552 suggests another |
| | 2503, 2833 | the head of a qualified type name, the same way |
| | 18004 | a shorthand property |
| | 2693, 2585, 2689 | a type used as a value, also one with a value in a later `lib`, or as the class to extend |
| | 2749, 2709 | a value or a namespace used as a type |
| | 2702, 2713 | a type used as a namespace |
| | 2708 | a namespace of types used as a value |
| | 1361, 1362 | a name used as a value that is imported or exported as a type |
| | 2662, 2663 | a member of the class around it, without the class or `this` before it |
| | 2583, 2584 | a global of a later `lib`, or of `dom` |
| | 2580 to 2582, 2591 to 2593, 2867, 2868 | a global of the types of node, jquery, a test runner or bun, which are not installed or not listed |
| | 2311 | `await` where it is a name |
| `not_exported` | 2305, 2724, 2614 | a name that the module does not export; 2724 suggests another, and the module of 2614 has a default export |
| | 2459, 2460 | one that it declares and does not export, or exports by another name |
| | 1192, 2613 | the default of a module without one; the name `default` |
| | 2694 | a member that a namespace or `import("m")` does not have |
| `missing_module` | 2307, 2882 | an import that leads nowhere, and one for its side effects |
| | 2306 | one that leads to a script |
| | 2580, 2591 | a module of node without its types |
| `unused_import` | 6133, 6196 | an import that nothing in the file uses, and one of a type |
| | 6192 | a statement with several names of which none is used: one row for all |

Rarer codes are left to the type check, as are names whose judgement needs a type:
`x.nope` (2339), also where `x` is a namespace or an enum used as a value, and the unused
declarations that are no imports. Known differences:

- An unused name that a missing module would declare has no row, since that of the module
  stands for it. TypeScript reports 6133 there too.
- 2662, 2663 and 2713 know the members that the class or the type declares itself. For an
  inherited one the row has the same place and 2304, 2552 or 2702.
- 2307 stands for 2834 and 2835, of a relative import without its extension.
- A type-only import with the name of a global, used as a value, has no row: the global is
  taken for it. TypeScript reports 1361.
- A project that is read with the TypeScript 5.6 dialect has the defaults of that compiler:
  an import for its side effects that leads nowhere is no error there unless
  `noUncheckedSideEffectImports` is set.

What suppresses the compiler's error suppresses the row: `// @ts-ignore`,
`// @ts-expect-error` and `// @ts-nocheck`, `skipLibCheck` for declaration files, JavaScript
that is not checked, and `noCheck`. The automatic JSX runtime uses no import of `React`, and
the classic one does. A `{@link NAME}` in a documentation comment is a use.

**Which files.** Without FILE the changed files are those of `git status` in the
repository of TSCONFIG: staged, unstaged and untracked ones with a TypeScript or JavaScript
name (`navigation::changed_files`). Where git has no say, outside a repository or in a
directory that it ignores, FILE is required. Checked are these files and their importers:
those that import a name which leads to one of them, directly or through `export … from` and
`export *`, and those that import a whole module on such a way. A file that takes another
name from the same barrel is no importer. Two changes reach further:

- a deleted or renamed file, whose importers no import leads from any more: every file
  with an import that leads nowhere is checked;
- a script, a `declare global` or an augmentation of a module: every file is.

**Rows** are in the order of their files and positions, the changed files before their
importers. After the first `;` stands why, where the name has a declaration that its place
does not take, then what TypeScript suggests, `did you mean NAME`, and for an unresolved
name up to three places in files of the project that export exactly this name with the
meaning asked for, the nearest directory first. The rows are input for `--show -`.

The places of one file with the same kind, name and module are one row, at the first of
them, which says why and who exports for that place and ends in their number:

```text
src/host.ts:6:22 unresolved_name Job; exported by src/types.ts:6:18; 5 places
```

Such a row is one problem, for the last line and for `--limit`. `--json` and `--jsonl` keep
every place as a row of its own, as the compiler reports them, and their counts are of
places.

**The last line** counts all problems, also those that `--limit` cuts, which stderr
announces. After them it has, where there are some:

- `N unused imports`, where the project does not set `noUnusedLocals`: they have rows and are
  no problems;
- `N names not judged (missing module "x")`: the names in the checked files that a missing
  module would declare, or that may come through its `export *`. They are neither problems
  nor fine;
- `N problems elsewhere`: in files that the change does not reach, which the same load
  has found;
- `N changed files not in the project`. A FILE that is not in it is named on stderr
  instead, as is one that does not exist.

`--jsonl` prints each row as one object, `file`, `line`, `column`, `kind`, `name`, `module`,
`code`, `exportedBy` (`file`, `line`, `column` each) and `suggestion`, and the last line on
stderr. `--json` prints one document: `outcome` (`ok`, `problems`, or `partial` where only
something was not judged or not checked), `checkedFiles`, `importers`, `problems`,
`unusedImports`, `notJudged` (`names`, `modules`), `problemsElsewhere`, `filesOutside` and
`rows`, whose files are named from the directory of the project.

An edit with `--project` asks the same of its proposed text and prints what is new
([New name problems](editing.md#new-name-problems)).

The exit code is 0 without a problem and with every name judged, and 1 otherwise, also for
a FILE that was not checked. Where a checked file does not parse, stderr has what `--check`
says of its syntax and that names were not checked, and the exit code is 1. The service
and `--direct` answer alike.

## Parsing

Navigation parses with the same policy as project loading: the deep grammar
budget (`ParseOptions::DEEP_MAX_DEPTH`, 1,024 grammar entries) on an
operation-owned thread with `DEEP_PARSE_STACK_BYTES`. Callers never choose a
budget or stack. For example, 204 nested function declarations are accepted
and 205 are a syntax error, while parse mode's default budget rejects 52.
`--depth` filters what is displayed only; it never changes which files parse
or which entries exist. The catalog is built by an iterative walk of the final
syntax tree, so deep files need no deeper native stack, and none of its
helpers recurses on input either: a callback's callee chain, which the parser
reads in a loop and so is as long as the file allows, is walked in a loop,
and a signature reads its source only until it is long enough. Loading a
project builds each searched file's index without rendering signatures or
the labels of unnamed sites, which only outlines and shows use.

## Library

File reads take `Selector::Name(NameSelector)` with an optional kind
and a `top_level` flag in `NameFilter`. Use `.into()` on a name for the
unfiltered case. `Selector::TestPath` takes a `TestPath` decoded from a
JSON array or constructed with `TestPath::try_from(Vec<String>)`.
Project reads take `ShowQuery<NameSelector>`. Edit targets keep plain
string names and positions.

`Selector::Line` takes a one-based [line](#a-line) and reads one file alone, as
`--show` does.

A `Show` whose outcome is `Ambiguous` or `NotFound` has what its
[failed read](#failed-reads) prints. `sources` holds the range and source of each
candidate in order, or of the last of `suggestions`, which contains the missed
position, and is empty above `UNSELECTED_LINES` and where there is no line. `close` holds the close names of
a missed name, and whether each is `unique` in its file. `show_file_lines` and
`Project::show_lines` take a `LineFilter`, the lines that a reader asked for,
which decides what counts, and whether each declaration that is given with its source
comes with what it [uses](#what-a-declaration-uses) (`uses`), all of it, as `Used`. `show_file`
and `Project::show` count every line and ask for no uses. The
source of a declaration found is always whole. `project::nearest_config` finds the
`tsconfig.json` nearest above a file, without reading it.

`ProjectRequest::Selections(SelectionsRequest { question, selections })` asks
one question (`Show`, with the lines asked for, `References`, `Definition` or `Type`) of several
selections: files, lines, names and positions. One generation answers them all.
`ProjectResponse::Selections` holds each one's result in request order, the
response of its own request. A line about no one declaration answers with a
`Show`. `ProjectRequest::CallPaths` takes the same `Choice`s.

`navigation::directory_files` lists the files that a [directory](#directories)
stands for, with what of it could not be read and what git said of the user's own
configuration. `ProjectRequest::Files(Vec<FilesOf>)`
gives the captured text of files and of a project's files in directories, from one
generation, and `CapturedFile::outline` the outline of each, so that a caller can
lay them out one at a time.

`navigation::hits_in_file` answers what the hits of a [search](#input-from-a-search)
select in one file, and `CapturedFile::hits` the same of a captured one. A `Hit`
is a `Selector`, with the `LineText` that must be on its line, if any. Each of
`FileHits::selections` is one declaration with its hits, the entry of the
file's outline that it is, and the selection that contains it. A text that is
not on its line is `AnalysisError::Query` (`LineMismatch`).

`navigation::Revision::resolve` finds a [commit](#old-revisions) in the repository of a file.
`outline_file_at`, `show_file_lines`, `answer_files` and `hits_in_file` take one, to read
their files there in place of the disk.

`navigation::answer_files` answers outlines and reads of any files in one call
and parses each file once. `navigation::show_files` accepts a vector of `(PathBuf, Selector)` pairs
and returns a `FileShow` per request, in order. Each carries the input file,
the selector and its own `Result<Show, AnalysisError>`.

```rust
use std::path::Path;
use typescript_parser::navigation::{outline_file, show_file, Selector, ShowOutcome};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let outline = outline_file(Path::new("src/host.ts"))?;
    for entry in &outline.entries {
        println!("{}{} {}", "  ".repeat(entry.depth - 1), entry.kind, entry.label);
    }
    let shown = show_file(Path::new("src/host.ts"), &Selector::Name("createRunHost".into()))?;
    if let ShowOutcome::Ambiguous(candidates) = shown.outcome {
        for candidate in candidates {
            let again = show_file(Path::new(&candidate.file), &Selector::At(candidate.anchor))?;
            assert!(matches!(again.outcome, ShowOutcome::Found(_)));
        }
    }
    Ok(())
}
```

`Outline::entries` is the complete hierarchy in source order, each entry with
its containment `depth`; display depth is the caller's choice. For the entry at
an index, `Outline::name_range` gives the bytes of its declared name in its
signature or, without a signature, in its label, if its own syntax declares one, and `Outline::module`
the module that an import or re-export names, quoted (`module_name`, exactly).
`Outline::exported` and `Outline::unique_name` are what `exported` and `selector`
of a [row of JSON](#rows-of-json) are made from. `Needle::parse` reads the text of a
[`--match`](#match), and is how a `LineFilter` takes it. A
`Selector::At` that selects a [statement site](#statement-sites) finds a
`Declaration` of kind `Kind::Statement`, which no outline entry has. Failures are
`analysis::AnalysisError`s, the type every analysis operation reports, file
or project: input failures (`Io`, `Syntax`, `ResourceLimit`, `Unsupported`) are
`AnalysisError::Input` (`analysis::InputError`), and an invalid position is
`AnalysisError::Query` (`InvalidPosition`); positions are
`source::SourcePosition`s. Results and errors serialize with serde; no
syntax-tree or arena identifiers appear in them.

### Project navigation

A loaded `Project` answers the same operations over its searched files, the
files reference queries search, from the text it captured:

```rust
use std::path::Path;
use typescript_parser::navigation::{ShowOutcome, ShowQuery};
use typescript_parser::project::Project;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let project = Project::load(Path::new("tsconfig.json"))?;
    let outline = project.outline(Path::new("src/host.ts"))?;
    assert_eq!(outline.file, "src/host.ts");
    let shown = project.show(ShowQuery::Name { name: "run".into(), file: None })?;
    if let ShowOutcome::Ambiguous(candidates) = shown.outcome {
        let base = shown.project.as_deref().and_then(Path::parent).unwrap();
        for candidate in candidates {
            let again = project.show(ShowQuery::At {
                file: base.join(&candidate.file),
                position: candidate.anchor,
            })?;
            assert!(matches!(again.outcome, ShowOutcome::Found(_)));
        }
    }
    Ok(())
}
```

- **Membership.** A file must be one of the project's searched files, named as
  reference queries name them (relative to the working directory, matched
  lexically under the project's case policy). Dependency, external-library,
  and default-library files, and files outside the configuration's inputs, are
  `OutsideProject`. A searched JSON module is `Unsupported` ("JSON files are
  not navigation input"), as in file navigation, naming the module by its
  canonical path, as other input failures do. A duplicate copy of a package,
  which the program reads from another file, is `Unsupported` too, naming
  the package id and that file
  ([package identity](references.md#package-identity)). A path names a file only by its
  exact text: a path that is not Unicode is `Unsupported` for every operation,
  as in file navigation, even when its lossy form, with U+FFFD for each
  invalid byte, is a searched file's name.
- **Selection.** `ShowQuery::Name` with no file searches every searched file;
  with a file it narrows the search to that file. `ShowQuery::At` needs a
  file. Name matching, positions, ambiguity, and missing selections are those
  of file navigation, and one rule decides every name match and candidate,
  in a project or a file; candidates across files are ordered by file and
  then position.
- **Paths.** A project result names its configuration file in `project`, the
  canonical path reference results report, and every `file` relative to its
  directory with `/` separators. File navigation leaves `project` absent and
  names absolute files. `Show::file` is the file a selection searched, absent
  for a project-wide name; `Found::file` and `Candidate::file` name each
  declaration's file, so a candidate's file, joined to the project's
  directory, and anchor select it with `ShowQuery::At`.
- **Snapshot and session.** A `Project` never refreshes: edits after loading
  are not seen. `ProjectSession::execute` takes a `ProjectRequest`
  (`References`, `Outline`, or `Show`), refreshes the generation when inputs
  changed, and answers through `Project::execute`; a failed refresh answers no
  operation from the earlier generation, and a project failure never falls
  back to navigating the file alone.
- **Cost.** The snapshot keeps a compact index of each searched file's named
  sites. A name search, across files or narrowed to one, reads only the
  indexes when it finds several matches, whose source it slices from the captured
  text, or none; a single match, a miss in one FILE, an outline, and a
  show by position parse the selected file's captured text again with the
  navigation parsing policy below, so their cost grows with that file's size
  ([measurements](navigation-performance.md)). Through the CLI on unchanged
  Command Center, a warm service request takes 0.40–0.49 s, almost all of it
  the session's freshness validation, against 5–91 ms for file-only
  navigation of the same files ([Command Center
  performance](performance-command-center.md#current-state-2026-10-08)).

## Test view

`tsparse --test-outline FILE` lists one test file's test calls, its
`describe`, `it`, and `test` calls and hooks, in source order, indented by
containment, with each test's name. It is a deliberate addition with no
TypeScript counterpart. TypeScript's document symbols list a test only as its
callback (`it("adds") callback`), a table-driven test as `<function>`, and
`it.todo("…")` not at all, and the outline keeps those labels because it
ports them. So the test view has its own owner (`navigation::test_outline`),
which ports no TypeScript function. Its rules are not document-symbol
differences: the [table below](#differences-from-typescript-702-document-symbols)
and the conformance runner do not cover it, and `--outline` is unchanged.

FILE is [navigation input](#commands), read, classified, and parsed as for
`--outline FILE`; only that file is read, with no project and no service. The
operation takes `--limit`, `--json`, `--pretty` with `--json`, and `-o`, besides
`--help` and `--version`. Any other flag, such as `--project`, `--direct`,
`--depth`, `--at`, or `--name`, is a usage error that lists the operations
accepting it, and so is stdin (`-`).

**Test calls.** Syntax alone decides what is a test call, with no import
check, so Vitest globals count. A test call is an expression statement whose
expression is a call C with nothing wrapping it (no parentheses, `await`,
`void`, or other operator), whose callee is:

- a **hook**: an identifier named `beforeAll`, `beforeEach`, `afterAll`, or
  `afterEach`; or
- a **test chain**: an identifier named `describe`, `it`, or `test` (the
  root); a property access `X.m`, where `X` is a test chain and `m` is
  `only`, `skip`, `todo`, `concurrent`, `sequential`, `shuffle`, or `fails`;
  or a call `X.m(…)`, where `m` is `each`, `for`, `skipIf`, or `runIf` and
  its arguments, the table or condition, are not part of the chain.

Names are decoded identifier names, compared exactly, and node kinds decide
the rest, so `?.` and type arguments change nothing. Nothing else forms a
chain: an element access, a non-null assertion, parentheses, a receiver such
as `this.it`, another name, or a modifier in the other form (`it.each("n",
fn)`, `it.skip(c)("n", fn)`). A tagged template is not a call, so
``it.each`a | b`("n", fn)`` is not a test call, nor are `it.each(table);`
alone, `test.extend(…)`, `test.describe(…)`, `await test.step(…)`,
`suite(…)`, and `expect(…)`. The modifiers are Vitest 3.2.4's (the
`@vitest/runner` types `ChainableTestAPI`, `ChainableSuiteAPI`, `TestAPI`, and
`SuiteAPI`), so a modifier a later Vitest adds is a known gap. The list is
fixed because fixture objects are often named `test`: `test.runtimeHost.advance(…)`
is not a test. Playwright's `test.describe` and `test.step` are not
recognized. Test calls count wherever their statements are, in helper
functions, conditionals, loops, and unbraced bodies alike, except inside a
computed property name: nothing inside the `[…]` that names a member is
listed, because `--at` gives every position in it to the member
([selection](#labels-keys-and-selectors)).

**Entries.** Each entry has:

- a **position**: the start of its statement's first token, the root or hook
  identifier. No declaration names it and no unnamed site anchors it, so
  `--at` there always selects the test's statement as a
  [statement site](#statement-sites): `--show --at` prints the whole test,
  and `--insert-after --at` inserts after it when the statement is in a
  statement list.
- a **call**: the hook's name, or the root and each modifier in source order
  after a `.`, with `()` after a called modifier (`it.skip`, `it.each()`,
  `describe.concurrent.each()`), spelled with the decoded names that matched,
  so `\u0069t.skip(…)` is `it.skip`.
- for a test chain, a **name**: C's first argument as written, from its
  first token through its last, with every line break (LF, CR, U+2028,
  U+2029) removed and nothing else changed or truncated:
  `"adds %i"`, `` `handles ${"x"}` ``, `Widget.name`. For `.each`, `.for`,
  `.skipIf`, and `.runIf`, C is the outer call, so
  `it.each(table)("adds %i", fn)` is named `"adds %i"`. A callback-first
  call is named by the whole callback, so `it(() => {`, `  expect(1);`, `});`
  over three lines is `1:1 it () => {  expect(1);}`. A hook and a call
  without arguments have no name.

An entry's parent is the nearest test call whose statement contains its
statement. Every other syntax is transparent, including calls that are not
test calls, such as `test.describe(…)`, and an entry with no such ancestor is
at the top level, even inside a helper function. Entries are ordered by
position, which is a pre-order, and every level is shown; there is no
`--depth`.

**Stable paths.** Copy the `test_path` array of the entry from
`--test-outline --json`. Pass the entire array unchanged to
`--show --test-path JSON FILE` or a read batch. These are file-only reads.
Each segment is the decoded call above plus, if named, one space and the
first argument exactly as written, including quotes, escapes and internal
line breaks. Hooks and argumentless calls use the call alone. Dynamic
expressions stay as source. No code runs. A path starts at the outermost
test call and ends at the selected statement. Punctuation never splits a
segment. A nonempty array of nonempty strings is required.

Shifting lines above a test leaves the selector intact. Changing the call
or argument spelling, including the choice of quotes, can change it.
Repeated paths (including hooks and equal dynamic expressions) return
ordered candidates and exit 1. Use a candidate's position for that
occurrence. The selected source is the whole statement, just as at its
listed position. Edits continue to require a name or position.

**Output.** Text prints the file's [path](#paths-in-text), then one line per entry:
two spaces per containment level, `LINE:COLUMN`, the call, and, when the
entry has a name, a space and the name. For this file:

```ts
 1 import { describe, it, test, beforeEach, expect } from "vitest";
 2 class Widget {}
 3 describe(Widget.name, () => {
 4   beforeEach(() => {});
 5   it.each([1, 2])("adds %i", (n) => { expect(n).toBeTruthy(); });
 6   describe.each([["a"], ["b"]])("case %s", (x) => {
 7     it(`handles ${"x"}`, () => {});
 8   });
 9   it.todo("writes later");
10   it.skip("skipped one", () => {});
11   test("with options", { timeout: 1000 }, async () => {});
12   it.skipIf(process.env.CI)("conditional", () => {});
13   test.concurrent("parallel", async () => {});
14 });
15 test.describe("playwright suite", () => {
16   test("pw case", async ({ page }) => {
17     await test.step("first step", async () => {});
18   });
19 });
```

```text
edge-cases.test.ts
3:1 describe Widget.name
  4:3 beforeEach
  5:3 it.each() "adds %i"
  6:3 describe.each() "case %s"
    7:5 it `handles ${"x"}`
  9:3 it.todo "writes later"
  10:3 it.skip "skipped one"
  11:3 test "with options"
  12:3 it.skipIf() "conditional"
  13:3 test.concurrent "parallel"
16:3 test "pw case"
```

Line 16's `test` is at the top level, since `test.describe(…)` is not a test
call, and `await test.step(…)` is not listed. `--show --at 10:3` prints line
10's whole statement, and `--insert-after --at 10:3` inserts after it
([statement sites](#statement-sites)). The document is
`{"operation":"test-outline","outcome":"ok","file":FILE,"entries":[…]}`, with
the absolute FILE and each entry as
`{"anchor":{"line","column"},"call","name","test_path":[…],"children":[…]}`: `name` is absent
when the entry has none, and `children`, always present, nests the entries
the text indents.

```json
{"entries":[{"anchor":{"column":1,"line":3},"call":"describe","test_path":["describe Widget.name"],"children":[
  {"anchor":{"column":3,"line":4},"call":"beforeEach","children":[],"test_path":["describe Widget.name","beforeEach"]},
  {"anchor":{"column":3,"line":5},"call":"it.each()","test_path":["describe Widget.name","it.each() \"adds %i\""],"children":[],"name":"\"adds %i\""}, …],"name":"Widget.name"},
 {"anchor":{"column":3,"line":16},"call":"test","test_path":["test \"pw case\""],"children":[],"name":"\"pw case\""}],
 "file":"/abs/edge-cases.test.ts","operation":"test-outline","outcome":"ok"}
```

**Bounds.** `--limit N|all` caps the entries in source order, by default 200
([display limits](#display-limits)); with `-o` and no `--limit`, nothing is
cut. A cut keeps a prefix, so every shown entry's parent is shown and the
document nests the shown entries. The cut text ends with the shared cut line,
and a cut document adds `display`, as an outline's does:

```text
edge-cases.test.ts
3:1 describe Widget.name
  4:3 beforeEach
  5:3 it.each() "adds %i"
… 8 more entries; see all with: tsparse --test-outline edge-cases.test.ts --limit all, or write them to a file with -o FILE
```

**Failures.** A file without test calls prints its path alone and exits 0;
its document has `"entries": []`. Input failures are the outline's, through
the same input owner (`navigation::file`), with the same exit codes and
[channels](#exit-codes-and-channels): a file that cannot be read is `Io`
(exit 2), a syntax error is `Syntax` (exit 1), a file nesting deeper than the
parser's grammar budget is `ResourceLimit` (exit 1; 85 nested
`describe("d", () => {` suites list and 86 fail, and other shapes reach the
budget at other counts), and a JSON or other non-source file is
`Unsupported` (exit 1). With `--json` each is an `error` document naming
`test-outline`. A usage error and a result that cannot be written are each
`CODE: message` (exit 2).

JavaScript test files are accepted by the same file reader. Their listed
positions select statements for `--show`. Structural edits refuse JavaScript.
[`--apply-patch`](editing.md#patches) treats it as unchecked text. The view reads no project, so a project capability refusal or
TS1540 does not prevent this syntax-only listing.

**Library.** `navigation::test_outline_file(path)` returns a `TestOutline`
with the absolute `file` and flat `entries` in source order, each a
`TestEntry` with `anchor`, `call`, `name` (`None` without one), and `depth`, as
`Outline::entries` are. `TestOutline::paths()` yields the full sequence of
`segment` values for each entry. Its failures are the outline's `AnalysisError`s. The
owner walks the final syntax tree with an explicit stack and walks a chain in
a loop, so nothing recurses on input.

## Differences from TypeScript 7.0.2 document symbols

TypeScript's `textDocument/documentSymbol` answers an editor-outline question;
this catalog selects exact syntax sites. `tools/navigation-conformance.mjs`
matches entries by selection position and label, then checks every catalog
entry's kind against the syntax at its range in the TypeScript 6.0.3 tree (the
fine vocabulary: `type` is a type alias, not a class; `import`, `export`, and
`variable` are told apart; so are `module` and `namespace`, and `accessor` and
`property`), and every matched entry's compiler kind (through the mapping
below), range, and containment. It accepts only these differences, each counted
in its report and each decided by the entry's own syntax; no allowance passes
to an entry's descendants:

| Code | Difference | Reason |
| --- | --- | --- |
| `shorthand` | No entries for shorthand properties or spreads, which the compiler lists as leaves labelled by the name or the spread expression | `return { run }` must not duplicate the declaration of `run`; a spread declares no name. |
| `transparent` | The declarations inside a spread's expression, or a shorthand property's default, are entries under the enclosing entry; the compiler lists nothing inside the leaf | A spread such as `{ ...{ run() {} } }` or `{ ...build(() => {}) }` contains real methods and functions, which must stay selectable. |
| `merged` | No merging: a later namespace, ambient module, or `declare global` block, or a property assignment, declaration, or signature, parameter property, or accessor (not a shorthand) that shares its name with a sibling class, function, or variable, stays a separate entry with its own children. The compiler merges such a property into every same-named sibling, so it lists the property's contents once under each; the copies are `merged` too | The compiler keeps only the first span; each site must stay selectable with its own excerpt. |
| `untraversed` | No entries from parameters, types, type parameters, decorators, or heritage clauses | They contribute to signatures. The compiler lists them inside initializers and class headers but not for function declarations; one rule is easier to predict. |
| `expando` | No entries for `f.x = …` expando assignments; a function assigned there is an entry labelled by the assigned name where the assignment is | Assignments are not declaration syntax. The compiler moves the assignment's entry under `f`; the declarations inside the assigned function must still match, contained where the assignment is. |
| `jsdoc` | No entries for JSDoc `@typedef` and `@callback` tags | In TypeScript files they declare nothing; in a JavaScript file they declare types, which project loading refuses ([references.md](references.md#refused-javascript)); the compiler lists them in every file kind (and a comment that mentions `@typedef` mid-sentence becomes one). The compiler entry's range must lie inside a JSDoc comment. |
| `truncated` | Catalog labels are never truncated. CLI callback previews expand with `--literal-limit all`. | The compiler cuts names and callback text at 150 characters plus `...`; exact names are identities here. |

Kinds map to the compiler's `SymbolKind` as follows: `function` 12; `variable`,
`import`, and `export` 13; `class` and `type` 5; `interface` 11; `enum` 10;
`enum_member` 22; `namespace` and `module` 3; `method` 6; `accessor` and
`property` 7; `constructor` 9; and `signature` 6 for `()`, 9 for `new()`, and 7
for `[]`. A matched entry's range must equal the compiler's, except that a
variable binding's range is its statement (or loop declaration list) and an
import or export specifier's is its whole declaration, which must contain the
compiler's narrower range: the compiler's `range` for a variable is its
declaration without `export const`.

After the final review's fixes (2026-10-08), the fixtures and all 5,319
searched Command Center files again match with 0 unexplained differences and
the same totals; keys, which the comparison does not match on, are the only
catalog change. Evidence at plan step 6 (2026-10-08, commit `dfc65e2`) with the pinned 7.0.2
binary and the range and kind checks: the 17 `fixtures/navigation` files
match with 0 unexplained differences (325 compiler entries, 317 catalog
entries, 303 matched; allowances: 17 merged, 7 transparent, 5 untraversed, 5
shorthand, 4 expando, 4 jsdoc), and so does **every** searched TypeScript file
of unchanged Command Center (`7706073d2`): 5,319 files, 696,497 compiler
entries, 668,704 catalog entries, 663,664 matched (allowances: 28,567
shorthand, 3,767 untraversed, 3,221 merged, 2,647 transparent, 424 expando, 84
truncated), as does a 69-file sample that adds eight dependency declaration
files, among them `@tiptap/core`'s, which repeats `declare module
'@tiptap/core'` 57 times ([validation](validation.md#navigation)). On
2026-10-07, two Command Center samples at
revision `7706073` also matched with 0 unexplained differences: a 42-file
sample (the
largest tests and sources, the largest TSX files, and a spread of smaller
files) with 38,535 compiler entries and 36,709 catalog entries, 36,427 matched
and their ranges checked (allowances: 1,868 shorthand, 232 untraversed, 192
transparent, 123 merged, 8 expando, 6 truncated); and a 43-file sample of other
large and sampled sources and TSX files plus eight declaration files
(`@types/node` `fs`, `child_process`, and `http`, `@types/react`,
`@types/better-sqlite3`, `@types/d3-array`, `next/types/global.d.ts`, and
generated Next.js route types) with 29,833 compiler entries and 28,601 catalog
entries, 28,386 matched (allowances: 1,329 shorthand, 131 merged, 108
untraversed, 95 transparent, 14 truncated, 10 expando).

## Verification

```sh
export TYPE_SCRIPT_NATIVE=/path/to/typescript-<platform>-7.0.2/package/lib/tsc
export TYPE_SCRIPT_API=/path/to/typescript-6.0.3/package/lib/typescript.js
node tools/navigation-oracle.mjs --pretty fixtures/navigation/factory.ts
node --test tools/navigation-oracle.test.mjs tools/navigation-conformance.test.mjs
cargo build --offline
node tools/navigation-conformance.mjs fixtures/navigation [PATH ...]
```

`tools/navigation-oracle.mjs` speaks the language-server protocol to
`tsc --lsp --stdio` and requires `Version 7.0.2`. It sends file text without a
leading byte order mark, as editors and the compiler's own reads do, and
converts the protocol's positions, whose lines end only at CR, LF, and CRLF
(7.0.2's `ComputeLSPLineStarts`), to ECMAScript lines, which also end at U+2028
and U+2029, as `tsc` diagnostics and this tool count them. It owns
the server process: a failed start ends and reaps it before rejecting, and
closing reports a server that exits with a nonzero status or a signal. After
`shutdown` it ends the server's input rather than sending `exit`, because
7.0.2's `Server.Run` exits with status 1 whenever it handles `exit` before it
reads the end of its input. Its harness test pins each fixture's document
symbols in `fixtures/navigation/<file>.symbols.json`, so a compiler change is
detected; regenerate them with `--write-expectations`.

Both the conformance runner and `tools/navigation-flows.mjs` request
`--outline --json --depth all --limit all --literal-limit all` for catalog
comparisons. This keeps every entry and the full callback labels needed to
compare with TypeScript's 150-character prefixes and with `--show`. The flow
runner passes explicit `--request` arguments through with their own limits.

The conformance runner uses `TSPARSE` (default `target/debug/tsparse`), writes
`.cache/navigation-conformance.json`, and exits 1 on any unexplained
difference. The registered `semantic` validation command runs it over
`fixtures/navigation` (see [validation](validation.md#navigation)).
`tools/navigation-conformance.test.mjs` proves the comparison fails on
regressions: with real TypeScript 6.0.3 syntax, it mutates the catalog entries
pinned in `fixtures/navigation/<file>.outline.json` (written by
`node tools/navigation-conformance.mjs --write-outlines FILE` and kept equal to
the tool's output by `tests/navigation_cli.rs`) by dropping an expando's
assigned function or its contents, reparenting a declaration under an expando,
listing the returned `{ startEligible }` shorthand, and giving an entry a wrong
range or fine kind. `tests/navigation.rs` and `tests/navigation_cli.rs` assert
the catalog and command contracts with expectations taken from compiler
observations: document symbols, workspace symbols for which imports and
exports have keys, and `tsc` diagnostic positions for the byte order mark. On
a real project, `tools/navigation-flows.mjs` repeats the outline, show, and
ambiguity round trips through the service and with `--direct`, and
`tools/name-selection.mjs` measures how many exported declarations a
project-wide name selects ([validation](validation.md#command-center-checkpoint)).
