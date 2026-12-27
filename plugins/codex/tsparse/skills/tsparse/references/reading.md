# Long declarations, tests, and questions about structure

How to read a part of a long declaration, pick one of several declarations with
the same name, read a test, and answer a question about the structure of many
files. These operations read files and load no project, so they take a few
milliseconds. The paths and names in the commands are examples.
`tsparse --show --help` and `tsparse --outline --help` list every flag.

## A part of a long declaration

`--show` prints 400 lines of a declaration. When it cuts, the last line says so
and gives the command for the rest. Choose the part instead:

```sh
tsparse --show src/store.ts:createStore --lines 5-8,15 --match 'jobs|limit' --context 1
tsparse --outline src/store.ts --match 'createStore.'     # what is declared inside it
tsparse --show src/store.ts:createStore.claim             # then that one alone
```

- `--lines` counts lines of the file, not of the declaration. With `--match`, a
  line is printed when either asks for it.
- `--match` ignores case, and `|` separates literals. It is not a pattern. Write
  `\|` for a bar.
- `--context N` works only with `--match`.
- `--compact` prints the file and the lines once for each span, not a number on
  each line.
- The flags apply to every selection of the call. A cut or an omitted range is
  marked where it is.
- `no lines selected` exits 0: the declaration was found and the filter chose
  nothing in it. Do not take it for a miss.

`FILE:LINE` prints at most 100 lines around that line. Name the declaration to
read all of it. It takes the smallest declaration of several lines, which may be a
property or a variable inside the function that you want. The first line of the
answer has the qualified name in parentheses, so drop its last part to select what is
around it. A constructor, a callback and a statement have no name to select, and end with
the name of what they are in, `in RunHost`:

```sh
tsparse --show src/host.ts:13           # method launch (RunHost.launch)
tsparse --show src/host.ts:RunHost      # the class around it
```

## What a declaration uses

```sh
tsparse --show --uses src/host.ts:RunHost.start
tsparse --show --uses --project tsconfig.json src/host.ts:checkRun
```

Below the source there is a row for each declaration of the file that it uses directly, and for
each imported name, with its length. Pass on the ones that matter, or name them in the next call.
With `--project` an imported name has the row of its declaration in its own file.

- `not declared in this file: fetch`: a global, or a mistake. Only `--project` can tell, and
  then says `unresolved`.
- Members that are read from a value, as `this.store`, are not in the list.

## An old revision

`--rev REV` reads files as they were in a commit, with any selector, in place of `git show REV:FILE`
and a range of lines:

```sh
tsparse --show --rev HEAD src/store.ts:createStore
tsparse --outline --rev HEAD src/store.ts
```

The operand is the path in that commit, also of a file that no longer exists. `--rev` takes no
directory and no `--project`. To see what changed in one declaration, compare both without
line numbers:

```sh
diff <(tsparse --show --compact --rev HEAD src/store.ts:createStore) <(tsparse --show --compact src/store.ts:createStore) # exit 1: they differ
```

## One of several with the same name

`FILE:Parent.name` picks by what contains it, at any depth: `src/store.ts:Cache.read`.
`FILE:LINE:COLUMN`, as every row begins, always picks one. To pick by kind, or to
leave out mocks and nested functions, use `--name`:

```sh
tsparse --show --name read --kind method src/store.ts
tsparse --show --project tsconfig.json --name checkRun --kind function --top-level
```

- Copy the kind from a row. A variable that holds an arrow function is a
  `variable`, not a `function`.
- `--top-level` leaves out everything inside another declaration, also inside a
  callback without a name.
- Overloads, and the parts of a merged interface, are separate declarations with
  one name. The name alone prints them all, with exit 1, or lists them when they are
  long.
- An import has a name to select only where it renames. For the declaration behind
  an import, run the `--definition` command that the failed read prints.
- A name with a space, a slash or a comma in it, such as a key of an object, goes to
  `--name`.

## Tests

```sh
set -o pipefail
tsparse --test-outline src/store.test.ts          # the suites, tests and hooks
tsparse --test-outline src/store.test.ts --limit all | rg 'claims a job'
tsparse --show src/store.test.ts:9                # the test around a line
tsparse --show --test-path '["describe \"createStore\"","beforeEach"]' src/store.test.ts
```

- Every row of `--test-outline` begins with `LINE:COLUMN`, for
  `--show FILE:LINE:COLUMN`, and ends with a `--test-path`. The path still finds the
  test after its lines have moved. Copy all of it, with its shell quotes.
- It has no `--match`. Filter it with `rg`, and with `--limit all`, because it prints 200
  rows and says so only in its last line.
- `--outline` shows a test only as its callback. Read a test file with
  `--test-outline`.
- It lists `describe`, `it` and `test` with Vitest's modifiers, and the four hooks. It
  does not list `suite`, Playwright's `test.describe` and `test.step`, or a call behind
  `await`. Find those with `rg -n` and read them with `--show FILE:LINE`.
- Two tests with the same path stay ambiguous. Take one by its position.

## What an outline row says

```text
src/store.ts:7:12 function function createStore.claim(id: string): Job  5 lines, 2 more inside
```

That is the file, the position, the kind, and the header as written, with the
qualified name in it. `5 lines` is its length. `2 more inside` counts rows that the
two default levels hide.

- `--match` finds its text anywhere in a row, so `Store.` also finds `createStore.`.
- `--all` prints every level, every row, long literals, and all names of an import.
- A signature ends with `…` after about 160 characters, also with `--all` and in
  `--jsonl`. `--match` reads no further, so a long type can hold a word that no row
  shows. Search for the word with `rg -n` and pipe it into `--show -`. That also
  searches bodies.
- The word `export` in a row is the source text. A name that a separate `export { … }` or
  `export default` exports lacks it at its declaration. To list exports, use the field
  `exported` below.
- `export *` and imports for side effects have no row. Search for them with `rg`.
- A directory lists the TypeScript and JavaScript files that git tracks or would
  track. Name an ignored or generated file itself.
- `tsparse --outline src --no-tests` leaves the tests and stories out.
- Add `--depth 1` when variables and properties inside functions fill the list.

## A question about structure

`--jsonl` prints one JSON object for each row, for `jq`. Its fields are `file`,
`line`, `column`, `end` (the last line), `kind`, `name` (qualified), `exported`,
`signature`, `module` (of an import or re-export) and `selector`, which `--show -`
reads. A field that does not apply is `null`, as `signature` is for an import, and `jq`
stops when you test a `null`. Write `(.signature // "")`.

```sh
set -o pipefail
# Who imports a module or re-exports from it, and which names?
tsparse --outline --all --jsonl src | jq -r 'select(.module == "./store") | "\(.file) \(.name)"'
# The longest functions and methods.
tsparse --outline --all --jsonl src | jq -r 'select(.kind == "function" or .kind == "method") | "\(.end - .line + 1) \(.selector)"' | sort -rn
# What do the files export?
tsparse --outline --all --jsonl src | jq -r 'select(.exported) | "\(.selector) \(.kind)"'
# Read every exported interface.
tsparse --outline --all --jsonl src | jq -r 'select(.exported and .kind == "interface") | .selector' | tsparse --show -
```

Use `--all`. Without it, rows below the second level are missing, and only a notice
on stderr says so.

`module` is the text in the source, not the file that it resolves to. Add
`.kind == "import"` to leave out re-exports. For all uses of
a declaration, whatever path they import it by, ask `--references`.

## Input from a search

`--show -` and `--outline -` read these lines from stdin:

| Lines | Printed by |
| --- | --- |
| `FILE:LINE:TEXT`, also with a column | `rg -n`, `grep -Hn`, `git grep -n` |
| `FILE` | `rg -l`: the rows of each file |
| `FILE(LINE,COLUMN): error TS…` | `tsc --pretty false` |
| a selector with a file | `jq -r .selector`, or a list that you write |
| a row that begins with a file | `tsparse --outline`, `--type --expand`, `--references --summary` and `--show --uses`: the declaration; `tsparse --references`: the code around the use |

- `rg` leaves out the file when it searches one file. Use `rg -nH` then.
- Do not pipe in `rg -c`, or `rg -o` without line numbers: a count or a match is read as a
  line number or a name.
- `rg` may print the files in another order each time. Use `rg --sort path` when you page through
  the rows.
- `tsc` exits with an error when it reports one. Under `pipefail` that is the exit code
  of the whole line, also when the read succeeded.
- Several hits in one declaration read it once. Lines that name nothing in a TypeScript
  or JavaScript file are counted on stderr.
- A hit whose text is not on its line fails with exit 1 and is named. Most often the file
  changed after the search. Search again. If it fails again, the two tools count the lines
  of that file differently: open it at the hit.
- Over 100 lines of source, each declaration has one row, which ends with the lines of
  its hits. 50 rows are printed; `--limit all` prints the others. Read the ones you need by
  name, or run the same line with `--all` for the source of all of them.
- Rows that are left out are counted on stderr. Source that is cut is marked where it is and
  named in the first line of the answer, on stdout.

## JSON for a program

`--json` prints one document. For several selections it has `outcome`, `found` and
`results`, in the order asked. Each result has its own `outcome`: `found`, `not_found`,
`ambiguous` or `error`. The next command, where there is one, is an array of arguments
in `next.argv`. With `--show --lines` or `--show --match`, read `spans` and `omitted` in place of
`source`. A document that leaves something out counts it in `display`.

A program decides by the exit code and by `error.code` or `error.kind`, not by the text of a
message. One that builds its selections as JSON can pass them to `tsparse --show-batch`;
`tsparse --show-batch --help` gives the format.
