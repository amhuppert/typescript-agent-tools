---
name: tsparse
description: "Read, search and edit TypeScript and TSX by declaration with the
  `tsparse` CLI, in place of whole-file reads and line ranges. Use it when you
  work in .ts, .tsx, .mts or .cts code and want to know: what does this file or
  directory declare; what is the source of these functions, methods, types or
  tests, several at once; what code surrounds these rg, tsc or stack trace
  lines; what did it say at an old git revision; who uses or calls this symbol
  or member, and is it still used at all; where is this imported name declared;
  what type does this expression have, and which members has an inferred type;
  do all names still resolve after an edit; which object literals build this
  type; how does a value get from here to there. It also applies patches, and
  renames, moves and deletes declarations with all their uses. Read it before
  the first look at TypeScript code in a task, and again when a tsparse command
  exits 1 or 2."
---

# Read TypeScript with `tsparse`

The paths and names in the commands are examples. `tsparse --OP --help` has the flags, limits
and failures of an operation.

## Start here

Ask for everything you already know you need in one call.

```sh
set -o pipefail  # so that a search that fails does not look like an answer

# What do these files declare? One row for each top-level declaration.
tsparse --show src/store.ts src/host.ts

# Read declarations by name, and the code around a line, from several files.
tsparse --show src/store.ts:createStore,Cache.read src/host.ts:9 src/store.test.ts:9

# Read the declarations around the hits of a search.
rg -n 'claim' src | tsparse --show -

# Find declarations in a directory by a word in their name, signature or import.
tsparse --outline src --match 'claim|launch'

# Who uses each export of a file, or this member? One row for each, with counts.
tsparse --references --summary --project tsconfig.json src/store.ts src/types.ts:Job.state
```

- With several selections, the first line names those that failed or were cut.
- A row is `LINE:COLUMN KIND SIGNATURE`, after `FILE:` where there are several files. It ends
  with the length of the declaration and how much is inside it. `--outline` prints two levels,
  `--outline --all` every level.
- `--match` reads the rows of every level, not bodies. For other text pipe `rg -n` into `--show -`.
- A name is better than a range of lines: you get the whole declaration and nothing else, also
  after an edit has moved the lines.
- A line may lie in a smaller declaration than you want. The first line of the answer says what it
  is in, `property onExit (createHost.run.onExit)`. Then ask for `FILE:createHost.run`.
- `--show --uses` adds a row for each declaration that the source uses, for the next read.
- `--show --rev main src/store.ts:createStore` reads an old revision, in place of `git show`.

## Selectors

| Selector | Selects |
| --- | --- |
| `FILE:NAME` | the declaration with exactly this name, at any depth |
| `FILE:Class.member`, `FILE:outer.inner` | the one inside that parent |
| `FILE:LINE` | the smallest declaration or test of several lines around the line, at most 100 lines of it |
| `FILE:LINE:COLUMN` | with `--show`, the declaration whose row begins so; with the others, the name at that place |
| `FILE:ITEM,ITEM` | several of one file, names and lines |
| `FILE` | with `--show`, its top-level rows; with `--references --summary`, its exports |
| `NAME` | the declaration in any file, with `--project tsconfig.json` |
| `-` | the lines of a search, or selectors, on stdin |

`--show`, `--references`, `--definition`, `--type` and `--call-paths` take selectors. The last
four want `--project`.

## With `rg` and `jq`

Use `rg` alone for comments, messages and other strings, for prose, configuration and other
languages, for names of files, and to count. Where you would open the files that it found, pipe
it on:

```sh
set -o pipefail
rg -n 'claim\(' src -g '!*.test.ts' | tsparse --show -   # the code around each hit
rg -l 'createStore' src | tsparse --outline - --depth 1  # what those files declare

# A question about structure: one JSON object for each row. Who imports or re-exports from a module?
tsparse --outline --all --jsonl src | jq -r 'select(.module == "./store") | "\(.file) \(.name)"'
```

- Use `rg -n` or `rg -l`, and `rg -nH` for one file.
- Up to 100 lines of source are printed. For more, each declaration has one row with the
  lines of its hits. Then read the ones you need by name, or add `--all`.
- Every row that begins with `FILE:LINE:COLUMN` is input again, for `--show -` and for
  `--references --project tsconfig.json -`. Filter rows with `rg` between them.
- Rows that are cut and lines that are skipped are counted on stderr, so do not hide it.

## Change code

Put all places and files of a change into one patch. All are checked, then all are written or
none, and the answer names what does not resolve now, such as a forgotten import.

```sh
tsparse --apply-patch - --project tsconfig.json <<'PATCH'
*** Begin Patch
*** Update File: src/host.ts
@@ RunHost.launch
-    return job;
+    return { ...job, state: "done" };
*** End Patch
PATCH
```

`@@ NAME` says in which declaration. To rename, move or delete one, do not search for its uses:
`--edit-batch` changes them all. First read the reference on editing, below.

## Exit 1 is an answer to read

The answer is not complete. Look at what was printed before you run anything else. It is often
what the retry would show.

```sh
tsparse --show src/store.ts:read         # exit 1: two have this name, and both are printed
tsparse --show src/store.ts:creatStore   # exit 1: the close names, and a search command
```

- A name that is only imported in the file: the message has the command that finds its
  declaration.
- `partial`: what is listed is right, and more may exist. Each `gap` or `unknown` names a place
  that could not be decided. Read it before you conclude that nothing else is there.
- With `-`: a file changed after the search, so search again. Or the search found nothing.

Exit 2 is a mistake in the command, or a file or service that cannot be reached.

## The other operations

- `--test-outline FILE`: the suites, tests and hooks of a test file.
- `--references`: every use of a symbol or member, before you change it. With `--summary` the
  counts, before you delete it. `--no-tests`; `--calls` for callers; `--writes` for what sets it.
- `--definition`: where the name behind an import or a use is declared.
- `--type`: the type of an expression. With `--expand` a row for each member of a type, also of
  one that is inferred from a schema.
- `--constructs`: the object literals that build a type, after you add a property to it.
- `--call-paths`: how several functions reach one call. Slow.
- `--value-flow`: where a value comes from, or goes. Slow.
- `--check --project tsconfig.json`: after an edit with another tool, whether names and imports
  still resolve. It checks no types.
- `--apply-patch`, `--edit-batch`, `--replace-body`, `--insert-after`: edits.
- `--apply`: writes a saved plan.
- `--doctor`: why a question to a project fails.
- `--references-status`, `--references-stop`, `--references-serve`: its background service,
  which starts by itself.

## References

Open the one for your task.

- [references/reading.md](references/reading.md): read part of a long declaration, one of
  several with the same name, or a test; write a `jq` question; other input for `-`.
- [references/uses.md](references/uses.md): is it unused, `knip`, dead code; all callers before
  you change a signature.
- [references/types.md](references/types.md): the members of a type, the type at a place, the
  literals to update after a type changed.
- [references/value-flow.md](references/value-flow.md): follow a value or a call through
  several functions. Read it before you run `--value-flow` or `--call-paths`.
- [references/editing.md](references/editing.md): rename, move or delete; a refused patch.
- [references/project.md](references/project.md): a command with `--project` fails, is slow, or
  says that a file is not in the project; JavaScript; a sandbox.
