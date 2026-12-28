# Who uses a declaration

How to find out whether something is still used, how to list the uses and callers of a
symbol or a member, and how to find where an imported name is declared. These operations
load a project, so each takes `--project` with the `tsconfig.json` that includes the files.
The paths and names in the commands are examples. `tsparse --references --help` and
`tsparse --definition --help` list every flag.

## Is it still used?

Ask for the counts first. `--summary` prints one row for each symbol, and a FILE stands for
everything that it exports:

```sh
tsparse --references --summary --project tsconfig.json src/store.ts src/types.ts:Job.state
```

```text
src/store.ts:3:14 DEFAULTS  1 use: 1 production; 1 import
src/store.ts:5:17 createStore  3 uses: 2 production, 1 tests; 3 imports, 1 re-export
src/store.ts:18:14 Cache  no uses
src/types.ts:8:3 Job.state  no uses; 1 literal
```

An import and a re-export are no uses, and one that renames, `export { a as b }`, counts as two,
once for each name. A `literal` is an object that gives the member its value. `own` counts the
uses in the declaring file. How to read a row:

| Row | What to do |
| --- | --- |
| `N uses: N own` | The `export` can go. The declaration stays. |
| `N uses: … tests` | Only tests need it. |
| `no uses` | The declaration can go, with its imports and literals. |
| `no uses; … N re-exports` | Look at the re-exporting files first. A framework may load them, as Next.js loads `GET` of a `route.ts`, or the package may publish them. If not, all can go. |
| `no uses; own file not searched` | A package declares it, and only the re-export can go. |
| `no uses found, partial` | Something could hide a use. Read the `gap` lines, or repair their cause. |
| `… not searched` | A filter or a limit left files or members out. The row says which. |

`no uses` holds for the files of this `tsconfig.json` and for what TypeScript resolves. Before you
delete, check two things that no compiler reports as a use:

- Another project, a script or a published package may import it: `rg -lw NAME` over the whole
  repository.
- Text may name it: a route, a configuration, `object[key]`, and for a member also a type such
  as `Pick<Job, "state">`. Search for the name in quotes with `rg`.

Read or check many at once. The rows are input for the next command:

```sh
set -o pipefail
# The source of every export that nothing uses.
tsparse --references --summary --project tsconfig.json src/store.ts | rg '  no uses($|;)' | tsparse --show -
# Who uses the names that a search finds?
rg -nH --column 'launchRun' src/host.ts | tsparse --references --summary --project tsconfig.json -
```

- A hit of `rg -n --column` stands for the name that it found. Without the column it stands for
  the declaration around the line.
- `--jsonl` prints the same rows for `jq`, with `selector` and a field for each count.

`knip` lists exports that no other file imports. This says who still needs each of them,
where `knip.json` is the output of `knip --reporter json`:

```sh
set -o pipefail
jq -r '.issues[] | .file as $f | ((.exports // []) + (.types // []))[]
  | "\($f):\(if .name == "default" then "default" else "\(.line):\(.col)" end)"' knip.json |
  tsparse --references --summary --project tsconfig.json -
```

Let `--edit-batch` delete what can go. It finds the imports, refuses while something uses the
declaration, and names what is unused afterwards:

```sh
tsparse --edit-batch - --project tsconfig.json --plan delete.plan.json <<'JSON'
{"edits": [{"operation": "delete_declaration", "file": "src/store.ts", "name": "Cache"}]}
JSON
tsparse --apply delete.plan.json
```

Run the project's type checker after the deletion.

## List the uses

```sh
tsparse --references --project tsconfig.json src/store.ts:createStore --no-tests
tsparse --references --project tsconfig.json src/host.ts:RunHost.start,checkRun --calls
```

The header has the counts, the filters, and `complete` or `partial`. Then each symbol is
one group: where it is declared, and one row for each occurrence.

```text
src/app.ts:3:22 use createStore
```

- The search follows imports, exports and renames, also through `index.ts` files. A
  renamed use has its own spelling in parentheses. A local variable with the same name is
  another group.
- To read the callers, pass the rows on. The code around each use is printed once:

```sh
set -o pipefail
tsparse --references --project tsconfig.json src/store.ts:createStore --calls --no-tests | rg ' use ' | tsparse --show -
```

## A name, or a member

The form of the name decides what is searched.

| Selector | Search |
| --- | --- |
| `createStore`, `FILE:createStore` | lexical: every declaration, import and export with this name |
| `RunHost.start`, `FILE:RunHost.start` | member: uses on a receiver of that type |
| `Conversation.title` | the same, where `Conversation` is a type that is inferred from a schema, or a `Pick` or an intersection |
| `FILE:LINE:COLUMN` | what the identifier there is |

- A bare name does not search members. When members have the same name, the header or the row
  counts them and gives a selector that searches one. Do not take the answer for a member
  until you have run that.
- You need not know where a member is declared. If the type lacks it, the answer says so
  and prints the command that lists its members.
- A dotted name goes through properties, not through a call, an array or a promise. For those,
  give the position of a use.
- A bare name that matches nothing exits 1 with `not found`. That is not `no uses`.
- A member search takes several seconds in a large project, and for a common name, such as
  `open` or `status`, up to a minute. A lexical one takes a moment.
- For the places that set a member, add `--writes`, as under "Filters".
- A member search finds uses of that member, not of a copy. Where the value is stored under a
  property that another type declares, `{ count: record.count }`, the readers of the copy
  belong to that other property. Ask for it too, and compare with `rg -w` when the name is
  distinctive.
- In `constructor(private readonly size: number)`, the position of `size` selects the
  parameter, with its uses in the constructor. `Cache.size` selects the property, with its
  uses everywhere.

## Filters

- `--no-tests` leaves out tests and stories: files in a `test`, `tests`, `__tests__` or
  `.storybook` directory, and those whose name ends in `.test`, `.spec`, `.stories` or `.story`
  before the extension. A helper such as `store.test.helper.ts` stays in.
- `--calls` keeps calls, `new` and tagged templates. A JSX tag is not a call. To find
  where a component is rendered, leave `--calls` out.
- `--writes` keeps the places that give it a value: assignments and `delete`, keys of object
  literals, and its declaration if that has a value. With `--summary`, `no writes` says that
  nothing sets it after its declaration.
- `--file FILE` keeps the occurrences in one file. The file in a selector does something
  else: it chooses which declarations are meant.

```sh
tsparse --references --project tsconfig.json src/store.ts:createStore --file src/app.ts
tsparse --references --project tsconfig.json src/types.ts:Job.state --writes   # who sets it?
```

Some writes name no member, so `--writes` cannot list them. Search for them with `rg`: a spread or
`Object.assign`, a change inside the value, as in `job.tags.push(tag)`, and a value that is built
without the type, as in a database decoder. A JSX attribute that sets a prop is a `gap`, not a row.

The filters choose what is printed and where the search starts. They do not hide a
problem in a file that the remaining files depend on, even when it is a test.

## When the answer is partial

Every row is right, and some may be missing. Each `gap` line names a cause and the first places
that it hides. It is not a use. Read those places, or repair the cause and ask again.

- `cannot resolve "x" (14 imports: …)`: these imports lead nowhere. Generate the file or install the
  package. Only what may come from there is in doubt, so a use that is listed still counts.
- `module_object`: a module is passed on as a whole there, `register(ns)` or
  `await import(path)`, and with it perhaps each of its exports. Read the place.
- `jsx_typing_required`: the member may be set by an attribute there. Read the JSX. An
  attribute is found by text: `rg -n 'title=' src | tsparse --show -`.
- Another reason names a construct whose type could not be decided. Read that place.

When a list reaches a time or memory limit, the finished answers are printed, and stderr has the
command for the others. Run that.

## Find where a name is declared

```sh
tsparse --definition --project tsconfig.json src/app.ts:createStore
tsparse --definition --project tsconfig.json src/app.ts:6:15
```

- Select the import or a use of the name. It follows aliases and re-exports to the
  original declaration, and prints positions only. Read one with
  `tsparse --show FILE:LINE:COLUMN`.
- If you know the name and only want its source, one call does both:
  `tsparse --show --project tsconfig.json createStore`.
- Select a call to a function with overloads and all its declarations are listed.
- It does not follow members. On `store.claim` it exits 1 and prints the `--references`
  command, whose group header says where the member is declared.
- When a missing module blocks one of several candidates, select the import you want by
  its position.
- A keyword, a space or the text of a module path selects nothing, and exits 1.
