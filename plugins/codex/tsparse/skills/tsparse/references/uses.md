# Every use of a declaration

How to find the uses and callers of a symbol or a member, how to find where an
imported name is declared, and what to check before you conclude that something is
unused. These operations load a project, so each takes `--project` with the
`tsconfig.json` that includes the files. The paths and names in the commands are
examples. `tsparse --references --help` and `tsparse --definition --help` list every
flag.

## Find uses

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
- To read the callers, pass the rows on. The code around each use is printed once. The
  position in a row is that of the use, so `--show` with the position alone finds no
  declaration there.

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
| `FILE:LINE:COLUMN` | what the identifier there is |

- A bare name does not search members. When members have the same name, a line below the
  header counts them and gives the position that searches one. Do not take the answer for
  a member until you have run that.
- A bare name that matches nothing exits 0 with `0 groups` when the search was complete, and 1
  when it was partial. Check the count, not only the exit code. A dotted name that matches
  nothing exits 1.
- A member search takes several seconds in a large project. A lexical one does not.
- A member search finds uses of that member, not of a copy. Where the value is stored under a
  property that another type declares, `{ count: record.count }`, the readers of the copy
  belong to that other property. Ask for it too, and compare with `rg -w` when the name is
  distinctive.
- In `constructor(private readonly size: number)`, the position of `size` selects the
  parameter, with its uses in the constructor. The position of the first modifier,
  `private`, selects the property, with its uses everywhere.

## Filters

- `--no-tests` leaves out uses in `test`, `tests` and `__tests__` directories, and in files whose
  name ends in `.test` or `.spec` before the extension. Fixtures, stories and
  `store.test.helper.ts` stay in.
- `--calls` keeps calls, `new` and tagged templates. A JSX tag is not a call. To find
  where a component is rendered, leave `--calls` out.
- `--file FILE` keeps the occurrences in one file. The file in a selector does something
  else: it chooses which declarations are meant.

```sh
tsparse --references --project tsconfig.json src/store.ts:createStore --file src/app.ts
```

The filters choose what is printed and where the search starts. They do not hide a
problem in a file that the remaining files depend on, even when it is a test.

## Before you conclude that nothing uses it

1. The header says `complete`. With `partial`, every row is right and some may be
   missing. Each `gap` line names a place that could not be searched, and why. It is not
   a use. Read those places, or repair the cause and ask again.
2. No line says that members were not searched.
3. The project includes the callers. A search covers the files of one `tsconfig.json`.
   Scripts, other packages and generated code often belong to another, or to none.
   `rg -lw NAME` over the whole repository shows files that the answer lacks.
4. Nothing reaches it by text: `object[key]`, a name in a configuration file, a route, a
   template. Search for the name in quotes with `rg`.

Common gaps:

- `cannot resolve module on path A -> "B"`: the import in A is broken. Repair it, or
  install the package. `tsparse --doctor --project tsconfig.json --load` counts all such
  imports and names one. While they are broken, `--references --no-tests` leaves out
  those that only tests need.
- `jsx_typing_required`: the member may be set by an attribute there. Read the JSX. An
  attribute is found by text: `rg -n 'title=' src | tsparse --show -`.
- Another reason names a construct whose type could not be decided. Read that place.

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

## Types from `import("…")`

A member search finds `value.nested` inside `typeof import("./lib").value.nested`. You
cannot select the member at that place. Select its declaration, or give its dotted name.
