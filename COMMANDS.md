# `tsparse` CLI Commands Reference

`tsparse` parses TypeScript 7 and TSX into a compiler-style JSON AST, and navigates, queries, and edits declarations across files and `tsconfig.json` projects. It builds and runs on macOS and Linux only.

> `tsparse --apply-patch --help`, `tsparse --edit-batch --help` and `tsparse --apply --help` need no file. Use `./--help` or `./-h` to pass a file with one of those names. For full flag rules, failure codes, and exit tables per operation, run `tsparse --OP --help` or see [docs/cli-reference.md](docs/cli-reference.md).

---

## Quick Index

| Category | Flag / Command | What it does |
| --- | --- | --- |
| **Parse & Validate** | *(no operation flag)* | Parse a TypeScript/TSX file or stdin into a TypeScript 7 JSON AST. |
| | `--check` | Validate the syntax of a file and print a one-line verdict instead of the AST; with `--project`, check that names still resolve after an edit. |
| **Navigate** | `--outline` | List the declarations of files in source order, one complete row each. |
| | `--test-outline` | List a test file's `describe`/`it`/`test` calls and hooks in source order, indented by containment, as `LINE:COLUMN call name`. JSON includes the reusable path. |
| | `--show` | Read one or more declarations, named as `FILE:NAME`, `FILE:LINE` or `FILE:LINE:COLUMN`, or with `-` those around the hits of a search, with original coordinates. |
| | `--show-batch FILE` | Read several declarations in order, including diagnostics for every unsuccessful selection. Use `-` for stdin. |
| **Project Queries** | `--type` | Inspect the type (and optional structural graph) of a declaration or token. |
| | `--references` | Group declarations and occurrences of a symbol or member across a project. |
| | `--definition` | Print the declarations a name denotes, following import and export aliases. |
| | `--constructs` | List the object literals that construct a type, and the properties each lacks. |
| | `--call-paths` | Compare entry points against one target and find other callers. |
| | `--value-flow` | Trace runtime sources or sinks through bindings, array-length conversion effects, compound/update write-back, primitive property reads, ordinary calls and construction, instance prototype lookup, object methods and own accessors, public and authored private class auto-accessor backing storage, lexical private fields/methods/accessors and brand tests, receivers and lexical arrow `this`, plain-object fields and array elements; deferred effects are located unknowns. |
| **Edit Code** | `--apply-patch PATCH` | Check a Codex patch from a file or stdin (`-`) and apply it in one batch, or save it with `--plan`. Add `--project CONFIG` for new name problems. |
| | `--replace-body` | Preview replacing the body of a function, method, constructor, accessor, or arrow. |
| | `--insert-after` | Preview inserting statements after a selected statement or declaration's statement. |
| | `--edit-batch EDITS` | Preview edits against the original files from a JSON file or stdin (`-`). |
| | `--apply PLAN` | Write a saved edit plan's exact bytes after checking original files and absent destinations. |
| **Service & Health** | `--references-status` | Report the state of the project's background service without loading or refreshing. |
| | `--references-stop` | Stop the project's background service and release its cached snapshot. |
| | `--references-serve` | Run the project's service in the foreground until idle. |
| | `--doctor` | Check build capabilities, environment variables, runtime directory, and project compiler compatibility/service state. Add `--load` to diagnose project loading. |
| **Meta** | `-h, --help` | Print the operation index, or `tsparse --OP --help` for one operation (`--json` for JSON). |
| | `-V, --version` | Print the version and build stamp (`tsparse 0.1.0 (build ...)`). |

---

## 1. Parse & Validate

### Parse (`tsparse [FILE|-]`)
Parses one TypeScript file or stdin (`-` or omitted) into a TypeScript 7 compiler-style JSON AST. `.tsx` filenames and JavaScript filenames (`.js`, `.jsx`, `.mjs`, `.cjs`) enable JSX automatically; pass `--tsx` to enable JSX for stdin or other filenames. A JavaScript file is parsed as TypeScript parses one, so TypeScript-only syntax in it, such as a type annotation, is a syntax error (exit `1`).

```sh
tsparse [--tsx] [--check] [--pretty] [-o OUTPUT] [FILE|-]
```

- **`--check`**: Validate syntax only (without `--project`); prints `ok: FILE parses as TypeScript 7 (jsx: off|on)` on stdout instead of the AST. Like TypeScript 7, it also fails on a namespace declared with `module` (`module X {}`, TS1540), whose AST is still written without `--check`, and on TypeScript-only syntax in a JavaScript file.
- **`--tsx`**: Enable JSX parsing when the filename is neither `.tsx` nor a JavaScript filename.
- **`--pretty`**: Pretty-print the JSON AST.
- **`-o, --output OUTPUT`**: Write the AST to `OUTPUT` instead of stdout.

**Examples:**
```sh
set -o pipefail  # so that a pipe fails when a command in it does
tsparse --pretty src/example.ts
tsparse --check src/example.ts
printf 'const x: number = 1;' | tsparse --check
```

### Check names (`tsparse --check --project TSCONFIG [FILE ...]`)
After an edit, reports the names that no longer resolve, the imports that their module does not export, the missing modules and the unused imports, in the changed files and in the files that import from them: what TypeScript 7 reports of names and imports, and no type error. Without `FILE` the changed files are those that git reports, staged, unstaged and untracked.

```sh
tsparse --check --project TSCONFIG [--direct] [--limit N|all] [--json [--pretty] | --jsonl] [-o OUTPUT] [FILE ...]
```

```text
src/app.ts:12:9 unresolved_name retryPolicy; exported by src/lib/retry.ts:4:14
src/app.ts:2:10 not_exported checkRun from "./index"
src/app.ts:4:10 unused_import Job from "./types"
src/app.ts:5:21 missing_module "./draft"
checked 1 changed file and 0 importers: 4 problems, 1 name not judged (missing module "./draft")
```

Places of one file with the same kind, name and module are one row, which ends in `; 5 places`; `--json` and `--jsonl` have each place. The exit code is `1` for a problem and for a name that a missing module keeps from being judged. An unused import is a problem only where the project sets `noUnusedLocals`. [Checking names](docs/navigation.md#checking-names) has the codes of TypeScript that each row stands for.

---

## 2. Navigate Declarations

`--outline` and `--show` work on files, and `--outline` also on directories (no project loaded), or with `--project TSCONFIG` (queries the project's searched files via the background project service, or in-process with `--direct`). `--test-outline` reads a single file only; JavaScript tests can be shown and patched as unchecked text. A file is TypeScript (`.ts`, `.tsx`, `.mts`, `.cts`) or JavaScript (`.js`, `.jsx`, `.mjs`, `.cjs`).

### Selectors

`--show`, `--references`, `--definition`, `--type` and `--call-paths` take one or more selector operands:

| Operand | Selects |
| --- | --- |
| `FILE:NAME` | The declaration with that exact or dotted name. With `--references` and `--type`, also a member of its type (`Conversation.promptCount`, where `Conversation` is inferred from a schema), and `NAME` may begin with a name that `FILE` imports. |
| `FILE:LINE` | The innermost named declaration, test or hook around that line, as `rg -n` prints it; `--show` takes the innermost one of several lines. In a leading comment, the declaration below. |
| `FILE:LINE:COLUMN` | The declaration at that exact position. |
| `FILE:ITEM,ITEM` | Several of the above in one file. |
| `FILE` | With `--show`, the file's top-level rows, as `--outline --depth 1` prints them. |
| `NAME` | With `--project`, that name in any searched file. |
| `-` | With `--show`, `--outline` and `--references`, what the [lines of a search](#input-from-a-search) on stdin name. |

```sh
tsparse --show src/a.ts:parseRow,toRow src/b.ts:createStore.read src/c.ts:219
tsparse --references --project tsconfig.json src/a.ts:parseRow --no-tests
```

One selector answers exactly as its `--name` or `--at` form does. Several give one result, with a section per selector in request order after a line that counts them and names those that failed or match nothing (up to five each), and every one that is partial or was cut. A failed selection hides no other, and the highest individual exit code wins. With `--json`, read `found` and `results`, where each result carries its `selector`. Each file is parsed once, and a project answers the whole call from one state of its files. A failure of the whole call, such as a project that does not load or a time limit, is reported once, as for one selector. Only `--references` [keeps what it has answered](#input-from-a-search) when a limit ends it.

Use `--name`, `--at` or `--test-path` for names that do not fit, for tests by path and for programs. A selector beside one of them is a usage error. Text names files under the working directory relative to it and others absolutely; JSON does not depend on the directory. See [selectors](docs/navigation.md#selectors) for the whole rule.

### Input from a search

`--show -`, `--outline -` and `--references -` read what a search or the compiler prints, so that a hit leads to its whole declaration, and not to a guessed range of lines, or to the uses of its symbol:

```sh
set -o pipefail  # so that a pipe fails when a command in it does
rg -n 'claimOne|releaseClaim' src/lib/peer-messages | tsparse --show -
rg -l 'z\.lazy\(' src | tsparse --outline -
tsc --noEmit --pretty false | tsparse --show -
rg -n -w toRow src | tsparse --references --project tsconfig.json -
tsparse --outline src/a.ts --jsonl | jq -r .selector | tsparse --references --project tsconfig.json -
tsparse --show 'src/a.ts:12:  const x = 1;'
```

- **Lines**: `FILE:LINE:TEXT` and `FILE:LINE:COLUMN:TEXT`, as `rg -n`, `rg --vimgrep`, `grep -Hn` and `git grep -n` print them; `FILE(LINE,COLUMN): error TS…`, as `tsc` does; `at NAME (FILE:LINE:COLUMN)`, a frame of a stack trace; or a line that is a selector with a FILE. `rg` needs `-n`, and `-H` for one file: the usage error for a search without them says which to add. One such line is an operand of `--show` too.
- **`--show -`**: Each declaration around the hits once, in the order of the first hit, as [several selectors](#selectors) are printed. When they have more than 100 lines of source in all, each has one row instead, as `--outline` prints it, which ends with its hits, as in `hits 12, 45`. `--limit N|all` sets how many rows ([display caps](#display-caps)), and `--all` prints the source. `--lines` and `--match` choose lines before they are counted.
- **`--outline -`**: The outline of each file that a line names, once, with every flag of `--outline` but `--json`. With `--match`, one line on stderr counts all the files without a matching row.
- **`--references -`**: The uses of the symbol that each line names, as [several selectors](#selectors) are printed. A line with a column on a name, as `rg --column` and `tsc` print it, selects that name; any other the declaration around it, as `FILE:LINE` does. A symbol that several lines name is answered once: `[src/a.ts:9 and 3 more] found`, with the others in `others` in JSON. The filters and `--limit` apply to each symbol. When a memory or time limit ends the call, the finished answers are printed, the others are `not searched`, stderr has the command that searches them, and the call exits 1; the searches with the fewest places to judge come first.
- **What fails**: A hit whose text is not on its line, because the file changed after the search, is named on stderr and selects nothing. The others are answered, and the exit code is `1`. Input that selects nothing exits `1` too.
- **What is skipped**: Context lines, separators, frames of a stack trace in `node_modules`, and files that are not TypeScript or JavaScript. stderr counts them.
- **Answers of this tool**: The text of `--outline`, `--references`, also with `--summary`, `--definition`, `--constructs` and `--call-paths` is input too, whole or filtered, also with `2>&1`. Their rows select what they name, and the lines around these are skipped, unless one is a hit whose text is on its line. A failure in free words, such as a syntax error of `--outline`, may be named as a hit that is out of date.

No other operation takes `-` for its selectors. See [input from a search](docs/navigation.md#input-from-a-search) for the whole rule.

### Old revisions

`--show` and `--outline` with `--rev REV` read files as `git show REV:FILE` prints them, in place of the disk, with every selector, filter and limit of a read without a project:

```sh
tsparse --outline --rev main src/a.ts
tsparse --show --rev HEAD~3 src/a.ts:parseRow src/b.ts:createStore.read
git grep -n 'claimOne' main -- src | tsparse --show --rev main -
```

- **`REV`**: Any name that git gives a commit. It is resolved once, and every printed command repeats `--rev` with the abbreviated commit.
- **`FILE`**: A path as on disk, relative to the working directory or absolute. It need not exist there. One that the commit lacks is named with those near it there, or with how to ask git for its old name.
- **Rows** begin with `COMMIT:FILE:`, as `git grep REV` prints them. FILE counts from the working directory, while `git show COMMIT:FILE` counts from the top of the repository. JSON has the whole commit in `rev`.
- **`-`** takes such rows, of the same commit. Without `--rev` they are refused with the command that reads them, and so is `REV:FILE` as an operand.
- **Not with** `--project`, nor a `DIR`: `git ls-tree -r --name-only REV DIR` lists its files for `-`.

See [old revisions](docs/navigation.md#old-revisions) for the whole rule.

### `--outline`
Lists the declarations of files and directories in source order, one row each, so that a pipe through `rg`, `sort` or `head` leaves every row it keeps readable:

```text
1:8 import def, alias, Only from "./other"
4:17 function export function createRunHost(deps: Deps)  6 lines
5:12 function function createRunHost.startEligible()  3 lines, 1 more inside
11:3 constructor constructor(private readonly db: Db) in Store
```

A row is `[FILE:]LINE:COLUMN KIND SIGNATURE`. `FILE:LINE:COLUMN` selects the declaration in every other operation. The signature has the qualified name in place of the declared one. A declaration without a name ends with `in PARENT`, and an import or re-export with `from "MODULE"`. An import declaration is one row; `export *` and imports for side effects have none. See [rows](docs/navigation.md#rows).

```sh
tsparse --outline ((FILE | DIR) ... | -) [--project TSCONFIG [--direct] | --rev REV] [--match TEXT] [--no-tests] [--depth N|all] [--limit N|all] [--literal-limit N|all] [--all] [-H] [-o OUTPUT]
tsparse --outline ((FILE | DIR) ... | -) --jsonl [--project TSCONFIG [--direct] | --rev REV] [--match TEXT] [--no-tests] [--depth N|all] [--limit N|all] [--all] [-o OUTPUT]
tsparse --outline FILE --json [--pretty] [--project TSCONFIG [--direct] | --rev REV] [--depth N|all] [--limit N|all] [--literal-limit N|all] [--all] [-o OUTPUT]
```

- **`FILE ...`**: Several files are answered in the order given, each row beginning with `FILE:`. One that fails is reported on stderr and stops no other; the highest exit code wins. With `--project`, one state of the project answers all. `-H` (`--with-filename`) adds `FILE:` for one file too.
- **`DIR`**: The TypeScript and JavaScript files that git tracks or would track in it, in path order. Outside a repository, without `git`, or for a directory that git ignores, all but `node_modules` and names that start with a dot. With `--project`, the project's searched files in it. A directory without such files is a failure, and a file that fails stops no other. With `--all`, rows are written as files are read. See [directories](docs/navigation.md#directories).
- **`-`**: The files that the [lines of a search](#input-from-a-search) on stdin name.
- **`--jsonl`**: Each row as one line of JSON for `jq`, always with `file`, `rev`, `line`, `column`, `end`, `kind`, `name`, `exported`, `signature`, `module` and `selector`, `null` where one does not apply. An import has one row for each name, and no limit shortens a row. `selector` is an operand that `--show` takes back. See [rows of JSON](docs/navigation.md#rows-of-json).
- **`--match TEXT`**: Only the rows that contain TEXT, in any case. `|` separates literals, any of which matches, and `\|` is a bar. Every level is searched unless `--depth` is given, and each row is read whole, as `--all` prints it. No match exits `1` and says on stderr how many rows were searched.
- **`--no-tests`**: Leave the [tests and stories](#--references) out of a `DIR` and of the files that `-` names, and say on stderr how many. A file named as an operand is printed in any case.
- **`--depth N|all`**: Levels to print (default two; `1`, or `0`, is the top level alone and `all` every level). A row says how many it hides, as `N more inside`.
- **`--literal-limit N|all`**: Characters to print of each literal in a signature or callback label.
- **`--limit N|all`**: Rows to print of each file or directory ([display caps](#display-caps); removed when writing to `-o` without `--limit`).
- **`--all`**: Everything: `--depth all --limit all --literal-limit all`, and every name of an import. A narrower flag beside it wins.

Only rows are on stdout. What a limit cuts or shortens is announced on stderr with the command that shows it, and the exit code stays `0`. The notice comes before the rows, except that literals shortened in a directory are announced after them when its rows are written as files are read. `--json` prints a document of nested entries for one file, without `--match`. A reader that closes the pipe early, as `head` does, ends the command quietly.

**Examples:**
```sh
set -o pipefail  # so that a pipe exits as tsparse does
tsparse --outline src/host.ts
tsparse --outline src/host.ts src/lease.ts --match 'lease|expir'
tsparse --outline src/host.ts --all | rg Promise
tsparse --outline --all src | rg ' import .* from "zod"'
tsparse --outline --all --jsonl src | jq -r 'select(.exported and .kind == "function") | .selector'
tsparse --outline --project tsconfig.json src/host.ts --json -o outline.json
tsparse --outline --rev main src/host.ts
```

### `--test-outline`
Lists one test file's test calls in source order (`LINE:COLUMN call name`), indented by containment, at every level: `describe`, `it`, and `test` with Vitest's modifiers (`only`, `skip`, `todo`, `concurrent`, `sequential`, `shuffle`, `fails`, and `each(...)`, `for(...)`, `skipIf(...)`, `runIf(...)` called before the test), and the hooks `beforeAll`, `beforeEach`, `afterAll`, and `afterEach`. Syntax alone decides what is a test call (no import check, no project). The name is the call's first argument as written, without line breaks. Each position is the test statement's first token, so `--show --at` prints the whole test and `--insert-after --at` inserts after it.

```sh
tsparse --test-outline FILE [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--limit N|all`**: Cap displayed entries ([display caps](#display-caps); removed when writing to `-o` without `--limit`).

**Examples:**
```sh
tsparse --test-outline src/app.test.ts
tsparse --test-outline src/app.test.ts --json -o tests.json
```

After lines move, copy the `test_path` array from `--test-outline --json` into `--show --test-path` or a read batch. Each segment keeps the call plus its exact first argument as source. Hooks and calls with no arguments use the call alone. Dynamic names are never evaluated. See [test paths](docs/navigation.md#test-view).

### `--show`
Prints the exact source of each selected declaration with original 1-based line numbers. Overloads, merged declarations, and shadowed locals remain distinct.

**A read that selects no one declaration exits `1`, and still prints what its retry would, when that is at most 100 lines in all.** An ambiguous selection prints every candidate, and a missed position or line prints the declaration that contains it. The answer is then a result, on stdout or in the `-o` file, whose first line says why the selection failed and whether the source is cut. Longer candidates, and any of which the filters leave no line, are listed on stderr, each with the command that reads it. A missed name prints no source: it lists up to three names of `FILE` close to it, its import hint, and the command that searches the nearest `tsconfig.json` above `FILE` (no project is loaded to name it). See [failed reads](docs/navigation.md#failed-reads).

```sh
tsparse --show (SELECTOR [SELECTOR ...] | -) [--lines RANGES] [--match TEXT [--context N]] [--compact] [--uses] [--project TSCONFIG [--direct] | --rev REV] [--limit N|all] [--all] [--json [--pretty]] [-o OUTPUT]
tsparse --show --test-path JSON FILE [--rev REV] [--lines RANGES] [--match TEXT [--context N]] [--compact] [--uses] [--limit N|all] [--all] [--json [--pretty]] [-o OUTPUT]
tsparse --show (--name NAME [--kind KIND] [--top-level] [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--lines RANGES] [--match TEXT [--context N]] [--compact] [--uses] [--project TSCONFIG [--direct] | --rev REV] [--limit N|all] [--all] [--json [--pretty]] [-o OUTPUT]
```

- **`SELECTOR`**: One of the [selectors](#selectors). For `FILE:LINE`, a longer declaration shows the lines around LINE, with a smaller default limit ([display caps](#display-caps)).
- **`-`**: The declarations around the [hits of a search](#input-from-a-search) on stdin.
- **`--name NAME`**: Select by exact declared name or dotted containment path (e.g., `RunHost.run`). With `--project`, `FILE` is optional and searches all project files when omitted. An import or export specifier has a name only where it renames, so a miss on a name `FILE` imports or re-exports without renaming names each such specifier, its module when present and the `--definition --at` command that finds its declaration, in the given project or the nearest above `FILE`. A dotted name may be a member of a type, which `--show` does not ask for: with `--project`, the miss gives the `--references` command that does.
- **`--at [FILE:]LINE:COLUMN`**: Select the declaration whose name or anchor is at the 1-based line and UTF-16 column; where there is none, a statement's first token selects that statement (kind `statement`), such as an `it(...)` test or an `expect(...)` line.
- Add `--kind function` or another exact outline kind to `--name`. Add `--top-level` to exclude all catalog children, including those under keyless callbacks. These filters intersect and apply only to reads.
- Where candidates or suggestions are listed without source, follow the `--show` retry of the one you want (`next.argv` per item in JSON). With source, JSON adds `range` and `source` to each.
- `--lines 1-3,8,20-25` selects inclusive, one-based file lines within the declaration. `--match TEXT` adds the lines that contain TEXT in any case, where `|` separates literals and `\|` is a bar, as for `--outline`. `--context N` adds N lines around each hit (default zero).
- `--compact` prints one file and line range per span. Touching spans merge, gaps are marked and an empty view still succeeds. [Excerpt JSON](docs/navigation.md#selected-lines) uses `spans` and `omitted` and limits declaration metadata to kind, anchor and range.
- `--uses` lists below the source [what it uses](docs/navigation.md#what-a-declaration-uses): one row of `--outline` for each declaration outside it whose name the source uses, in the order of first use, which `--show -` and `--references -` take back. An imported name is the row of its import, and with `--project` the row of its declaration, followed through re-exports. A last line names what the file does not declare, or with `--project` what does not resolve. FILE alone, and `-` with `--project`, take no `--uses`.
- `--limit N|all` caps the selected lines of each declaration printed, after filtering, or the list of candidates ([display caps](#display-caps)). It does not change the 100 lines under which a failed read prints source. `--all` prints every line, unless `--limit N` is beside it.

**Examples:**
```sh
set -o pipefail  # so that a pipe fails when a command in it does
tsparse --show src/host.ts:createRunHost,launch src/main.ts:219
rg -n 'createRunHost' src | tsparse --show -
tsparse --show --uses --project tsconfig.json src/host.ts:createRunHost
tsparse --show --rev HEAD~3 src/host.ts:createRunHost
tsparse --show --project tsconfig.json RunHost.run src/api.ts
tsparse --show --name createRunHost src/host.ts --lines 1-3,8,20-25 --match 'deadline|timeout' --context 2 --compact
tsparse --show --project tsconfig.json --name RunHost.run
tsparse --show --at src/host.ts:42:10
tsparse --show --name launch --kind function --top-level src/host.ts
tsparse --show --test-path '["describe Widget.name","beforeEach"]' src/app.test.ts
```

### `--show-batch`

Read a JSON object with a nonempty `selections` array from a file or stdin. Each file is parsed once without a project. Paths start at the working directory.

```sh
tsparse --show-batch reads.json --json -o results.json
tsparse --show-batch - <<'JSON'
{"selections":[{"file":"src/host.ts","name":"RunHost.run"},{"at":"src/main.ts:12:3"}]}
JSON
```

Use `file` with a bare or dotted `name` (optional `kind` string and `top_level` boolean), `file` with a `test_path` array, `file` with `at` as `LINE:COLUMN`, or `at` as `FILE:LINE:COLUMN`. Each selection uses the same rules as `--show`, also when it is ambiguous or missing. The `--limit N|all` option and the 100 lines of a failed read apply per selection.

Keep the result even on a nonzero exit. Text and JSON both deliver successful excerpts and diagnostics together in order. With `--json`, inspect `results` for each outcome and `found` for the count. The highest individual exit code wins. Malformed input rejects the whole request before reading sources. See [batch reads](docs/navigation.md#batch-reads).

---

## 3. Semantic Project Queries

Project queries require an explicit `--project TSCONFIG` (no ancestor directory search). They automatically start and reuse a per-project background service that rebuilds when inputs change; pass `--direct` to run in the CLI process instead. Project loading reads only regular files: a source, `tsconfig.json`, or `package.json` that is a pipe, device, or socket is refused with `PATH: not a regular file` (exit `2`), never read.

`--show` and `--outline` with `--project` read syntax alone, so an import that leads nowhere changes nothing in them: they answer, with exit `0` and no note. `--references`, `--definition`, `--call-paths` and `--constructs` answer with what is missing as gaps. `--type` answers whatever needs nothing of the missing module, with exit `0` and no note, and names the module where a type or a member needs it. `--value-flow` and edits refuse such a project.

Demanded JSX dependencies, including contextual JSX, use `jsx_typing_required`. Partial search gaps name excluded locations, not proven matches; other unsupported dependencies keep their distinct reasons. Resource and internal failures still end the whole query.

The nearest `node_modules/typescript/package.json` above the configuration's canonical directory selects the project dialect: any TypeScript 5.x version selects TypeScript 5.6 rules for configuration, resolution and the installed compiler's standard libraries; only 5.6.3 is validated. No installed compiler, or another major version, selects TypeScript 7. TypeScript 7.0.2 remains the semantic authority. `tsparse --doctor --project TSCONFIG` reports the installed manifest/version, selected dialect, validation caveat and standard-library source in its `compatibility` check.

In the 5.6 dialect, `baseUrl` and `paths` participate in module resolution and import hints, ambient `@types` packages follow 5.6.3's selection rules, and standard libraries come from the installed compiler's `lib` directory, with every library they reference there. The TypeScript 7 dialect refuses `baseUrl` as `Unsupported` (exit `1`). Project namespace declarations written `module X {}` load under the 5.6 dialect; under TypeScript 7, TS1540 fails loading where the file's diagnostic policy requires checking it. File-local `--check` always applies TypeScript 7's rule. See [compiler selection](docs/references.md#compiler-selection) for option inheritance, diagnostics and the retained ordering differences.

Under the **TypeScript 5.6 dialect**, configuration failures remain failures:

- **`Config`, exit `1`:** Unknown options or enabled removed settings (such as `stableTypeOrdering`, `libReplacement`, `charset`, `out`, or `importsNotUsedAsValues`), a library name absent from 5.6.3 (such as `es2024`), or an `include` of `[""]` or `[null]` that finds no inputs. Remove or correct the named setting. Inactive removed settings such as `importsNotUsedAsValues: "remove"` remain allowed.
- **`Unsupported`, exit `1`:** `target` ES5; `moduleResolution` `classic`/`node10`; `module` `none`/`amd`/`umd`/`system`; false `esModuleInterop`, `allowSyntheticDefaultImports`, or `alwaysStrict`; `outFile`; `noResolve`; `paths` written as a non-empty array instead of an object; a `paths` pattern `__proto__`; a root-level `__proto__` object; or a null `moduleSuffixes` entry. The message names the option and whether TypeScript 5's default selected it. Set the named option explicitly or remove the entry; for `alwaysStrict`, set `strict` or `alwaysStrict` to true.
- An unreadable compiler manifest or required installed library is **`Io`, exit `2`**; a manifest with no version is **`Unsupported`, exit `1`**. Repair or reinstall the compiler package. See [compatibility limits](docs/references.md#compatibility-limits) for the bounded profile.

**Duplicate package copies (`Unsupported`, exit `1`):** Copies with the same package name, version and installed peer versions share the first input encountered in depth-first program loading (TypeScript 5 always; TypeScript 7 unless `deduplicatePackages` is false). Types and references resolve through that primary file. A project query or edit naming another copy's file is refused and names the primary file to query instead; use that path, or inspect the duplicate with file-local `--outline`/`--show` without `--project`.

With `allowJs`, JavaScript files are project inputs, and `node_modules` JavaScript is within `maxNodeModuleJsDepth` (default `0`): queries answer for plain ES module JavaScript, and for a CommonJS file whose one export is a top-level `module.exports = name;`, as TypeScript does, with a variable's JSDoc `@type` as its declared type. JavaScript-only meaning is refused where it is written: loading fails with `FILE:LINE:COLUMN: unsupported JavaScript: CONSTRUCT` (exit `1`) for other CommonJS exports, `require`, assignments that add members to a function, class, or object, class `this` members, and other JSDoc types or tags TypeScript turns into syntax, in any project file whatever checks it, and at a project import of a dependency file that has one. A TypeScript 5.x project also refuses what only TypeScript 5.6 gives meaning, such as `this.x =` in a function. See [docs/references.md](docs/references.md#javascript-inputs).

### `--type`
Inspects the type of a selected declaration (`--name`) or token (`--at`) in a project. `--type --at` at a use site follows the compiler's control-flow narrowing; declaration selection (`--name` or a declaration anchor) asks the declaration's type. Member receivers and construction dependencies use the same narrowing behavior. Unsupported or invalid/recovery dependencies remain explicit; resource and internal failures remain whole-query failures. `--value-flow` provides the bounded runtime relationship query described below.

A one-name `import("pkg").T` type resolves through the same project rules and reports the whole type; an import type TypeScript rejects is a located failure, not `any`. Literal widening follows the declaration's mutability, including mutable versus readonly constructor parameter properties.

```sh
tsparse --type --project TSCONFIG (SELECTOR [SELECTOR ...] | --name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--direct] [--expand [--depth 0..32]] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`SELECTOR`**: One or more [selectors](#selectors), each a declaration or position whose type to print.
- A dotted name may be a member that no declaration contains, [as `--references` finds it](#--references). It has the type that it has through its head: `Conversation.promptCount` is `number`, not the type of the schema's field.
- **`--expand`**: Print one row for each member of the type, as [below](#the-members-of-a-type).
- **`--depth 0..32`**: With `--expand`, print a bounded graph of the type instead, with that number of type edges. `--json` has that graph always, by default with one edge.
- **`--limit N|all`**: Cap the member rows and ambiguity candidates ([display caps](#display-caps)).

**Examples:**
```sh
tsparse --type --project tsconfig.json src/host.ts:createRunHost,42
tsparse --type --project tsconfig.json --at src/host.ts:42:10
tsparse --type --project tsconfig.json --name createRunHost --expand --depth 2 --json
```

#### The members of a type

`--expand` prints the selection and then one row for each member that TypeScript gives the type, also those that are inherited, inferred from a schema, or computed by `Pick`, `Omit` or `Partial`:

```text
$ tsparse --type --expand --project tsconfig.json schema.ts:Conversation
schema.ts:7:13 type Conversation: { id: string; promptCount: number; }
schema.ts:6:44 property id: string
schema.ts:6:53 property promptCount: number
```

A row is complete by itself: `FILE:LINE:COLUMN KIND NAME: TYPE`. The position is that of the member's declaration. `--references --at` finds the uses of the member from it, and `| tsparse --show -` prints the declarations of the rows. `-` stands for the position of a member that the project's own files do not declare, such as one of a library. That of a computed name, `[key]`, is its bracket. A row fails when its member is no longer at its position.

- `private`, `protected` and `readonly` stand before the name, and `?` after that of an optional member. An accessor is a `getter` or a `setter`.
- Signatures are the rows `call (x: number): string`, `construct (x: number): Box` and `index [key: string]: unknown`.
- Each alternative of a union is a row, `alternative TYPE`, with its members below. `null` and `undefined` are in the first row alone.
- A primitive, an array, a tuple or a function has the first row alone.
- A member whose type cannot be established has the reason in place of its type, and the answer is partial, exit `1`. Where members may have no row, as those of a missing base class, the first row ends in `— members may be missing: REASON`.
- A cut is said on stderr, with the command that shows the rest. `--limit N` sets the number of rows, and `--limit all` also shows long types whole.
- A member that nothing declares, as `home` of `Record<"home", number>`, is `- property Scores.home: number`.

[docs/types.md](docs/types.md#the-members-of-a-type) has the details.

### `--references`
Groups declarations and occurrences of a symbol across a project, following import/export aliases and keeping shadowed bindings in separate groups.

A missing import can leave a lexical or member search `partial` (exit `1`). Read the confirmed hits and the gaps on stdout (`coverage.gaps` in JSON). Zero confirmed calls on a partial result cannot rule out callers. `--no-tests` can exclude an unrelated broken test. Neither it nor `--file` hides a dependency of a file still in scope. See [missing imports](docs/references.md#missing-imports).

After a line with the counts, and the number of members that a bare name did not search, text prints what the answer leaves out, then one row for each occurrence, which ends with the name of its symbol. A renamed alias has its spelling in parentheses before that name. That `--limit` cut the rows is said on stderr, before the text; among several selections each notice begins with its selection as given.

```text
tsconfig.json: `run` 1 group, 3 occurrences in 2 files; coverage lexical, complete
group 1: run, declared at src/api.ts:1:17
src/api.ts:1:17 declaration, export run
src/app.ts:1:17 import (start) run
src/app.ts:2:1 use (start) run
```

**Gaps** are places that have the name and could not be judged, and imports that lead nowhere. Those with one cause are one line, which names the first three places to check by hand. A missing module is one cause however its importers spell it. Text shows 10 lines, and `--limit all` every line and place; a notice on stderr gives that command when some were left out. `--constructs` and `--call-paths` print their gaps so too:

```text
gap: cannot resolve "src/lib/build-info/build-info.generated" (14 imports: scripts/bind-editor-fixtures.ts:27:28, scripts/build-agentd.test.ts:19:28, scripts/build-agentd.ts:5:28, …)
gap: cannot resolve package "zod" (src/config.ts:3:19)
```

**A miss exits `1`** with outcome `not_found` or `ambiguous`, never as a search without uses:

- A bare name that only members have searches the member when they are one symbol, and the first line names it. Several, such as a static and an instance method, are listed with the position that selects each.
- A name that nothing declares but that a file has, such as a library's `toUpperCase`, gives the number of places and the command that searches the symbol at the first that has one, of at most 50 tried. When `FILE:NAME` misses and another file declares the name, the command without `FILE` follows.
- A position in no name says that nothing was searched.

A shorthand property (`{ launch }`) counts as a member that was not searched. No position on it selects it, because its name is a use of the value; the line gives its place and the search by its object's name, `FILE:api.launch`. Where the object has no name, a position on a use searches it.

A dotted name that no declaration contains is looked up through the type of the longest part that one has: `Sub.run` of a base class, `api.launch` of an object, or a member of an inferred, mapped or imported type, or an export of a package such as `z.object`. Its answer is that of a position on a use. A name that is a type and a value gives the groups of both, as `FILE:NAME` of its declaration does, and a position on a use the group of one. A member below such a name, or below a class that is also a namespace, is looked for in the type first. `null` and `undefined` are removed between segments; arrays, promises and return types are not entered. A shorter part is asked where the longest lacks the member.

- A member of only some alternatives of a union is found, and the first line says of how many: `` `Shape.r` in 1 of 2 alternatives ``.
- Several different members are listed by what selects each.
- A miss names the declaration and the segment that its type lacks, the `--type --expand` command that lists the members, and up to three declarations with the last name.
- A type that cannot be established is a located failure, exit `1`, not a missing member. So is a property that an assignment gives a function, as `f.label = "x"` does, also one with the name of a library's member, and every member of a type made from that function, as `Readonly<typeof f>`. Add `FILE:` to leave out other declarations of the name.

Zero occurrences with exit `0` are always about a symbol that was found, for example under `--calls`, `--writes` or `--file`.

If a dependency declaration uses `export *` or `export type *` from a missing optional package, that re-export supplies no names. The remaining exports stay searchable.

```sh
tsparse --references --project TSCONFIG (SELECTOR [SELECTOR ...] | - | --name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--direct] [--calls | --writes] [--no-tests] [--file FILE] [--limit N|all] [--json] [--pretty] [-o OUTPUT]
tsparse --references --summary --project TSCONFIG ((SELECTOR | FILE) ... | - | --name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--direct] [--calls | --writes] [--no-tests] [--file FILE] [--limit N|all] [--jsonl] [-o OUTPUT]
```

- **`SELECTOR`**: One or more [selectors](#selectors). The project is loaded once and the filters apply to each search.
- **`-`**: The symbols that the [lines of a search](#input-from-a-search) or a list on stdin name.
- **`--name NAME`**: A bare name (e.g., `run`) searches lexical declarations, imports, and export aliases and counts the members of that name in the first line, or searches the one member that has it; a dotted name (e.g., `RunHost.observe`) searches a member by resolved receiver type, one that the name contains or one of the type of its first part. Optional `FILE` operand narrows candidate declarations to `FILE`.
- **`--at [FILE:]LINE:COLUMN`**: Select the identifier at the given position.
- **`--calls`**: Keep only direct call, `new`, and tagged-template occurrences.
- **`--writes`** keeps the places that give the symbol a value, including assignments, updates, deletion, literal keys and declarations with a value. Choose either `--calls` or `--writes`. See [what counts as a write](docs/references.md#writes).
- **`--summary`**: Print [one row for each symbol](#counts-of-uses) in place of its occurrences. A bare `FILE` then stands for each name that it exports.
- **`--jsonl`**: With `--summary`, print each row as one JSON object.
- **`--no-tests`** filters out the occurrences in tests and stories after the configured project loads: files in a directory `test`, `tests`, `__tests__` or `.storybook`, and files whose name ends in `.test`, `.spec`, `.stories` or `.story` before the extension. These files and their dependencies still load, and selected declarations stay in the result. Coverage follows imports from included files even through a test.
- **`--file FILE`**: Filter occurrences to `FILE` without narrowing candidate declarations.
- **`--limit N|all`**: Cap displayed occurrences across groups, lines of gaps and their places, and candidates ([display caps](#display-caps)).
- **`--pretty`**: Alone or with `--json`, emits the indented JSON result document.

**Examples:**
```sh
tsparse --references --project tsconfig.json src/api.ts:run,stop --no-tests
tsparse --references --project tsconfig.json --name run
tsparse --references --project tsconfig.json --name RunHost.observe --calls --no-tests
tsparse --references --project tsconfig.json Job.state --writes
tsparse --references --project tsconfig.json --at src/app.ts:12:8 --pretty
tsparse --references --summary --project tsconfig.json src/api.ts src/app.ts:start
```

#### Counts of uses

`--summary` answers for many symbols at once who still uses each:

```text
tsconfig.json: 4 symbols: 2 without uses, 1 not found; coverage lexical, complete
src/a.ts:9:17 toRow  6 uses: 2 own, 3 production, 1 tests; 2 imports, 1 re-export
src/a.ts:3:17 parseRow  no uses; 1 import; 1 member named parseRow not searched: src/a.ts:Table.parseRow
src/index.ts:2:10 begin  no uses; 2 re-exports; re-exports src/b.ts:4:14
src/a.ts:gone  not found: no declaration, import, or export matches `gone`; candidates narrowed to src/a.ts
```

- `own` is the file that declares the symbol; the others are the [classes of files](docs/references.md#command). Imports and re-exports are not uses. `literals` are the object literals that give a member its value.
- `no uses` is proven: every file was searched. `no uses found, partial` is not, since a gap may hide a use, and `no uses; tests, stories not searched` says what `--no-tests` left out. With `--calls` a row counts only calls.
- With `--writes`, a row counts writes by file class, including literal keys. The symbol's own declaration is excluded.
- A member's name in a string is not found, as in `Pick<Api, "live">`. Before you delete a member, [look for it](docs/references.md#unused-exports-from-knip).
- The counts of a re-export are those of the symbol in the whole project. `export *` has no row, and stderr counts them.
- A row selects by its position and name together, since a shorthand property and a parameter property share their position with another symbol: `src/a.ts:5:41 Box.id`. Members of the same name are not counted, and the row gives the selector of one.
- A symbol of a package or a library has the position of its import or first use, and ends in `declared at node_modules/pkg/index.d.ts:1:25`. Where no searched file names it, or no position selects it alone, `-` stands for the position.
- `no file searched: --no-tests leaves out src/a.test.ts` says that `--file` and `--no-tests` left nothing to search.
- Exit `0` needs every selection found and complete coverage. A symbol without uses is no failure.
- The rows are input for `--show -` and `--references -`. `--jsonl` has `null` for what was not searched.

[docs/references.md](docs/references.md#unused-exports-from-knip) has a command that takes the report of `knip`.

### `--definition`
Use `--at` to follow a known import chain while other imports are broken. If a selected alias needs a missing module, the diagnostic gives its dependency path and the command exits `1`. A bare name needs every matching candidate to resolve.

Prints the declarations of the symbols a position or name selects, following import and export aliases (including re-exports and `export *`) to the original declarations: one group per symbol, one row `FILE:LINE:COLUMN declaration NAME` per declaration, which `--show -` reads. A call or `new` lists every declaration of the callee, never one signature. A position in no identifier (a keyword, whitespace, a module specifier) or a name with no candidate exits `1` with `not_found`, never an empty result; a member position (a property access, a member's name, a literal key, a parameter property's modifier) exits `1` naming the `--references --at` command that finds the member's declarations.

```sh
tsparse --definition --project TSCONFIG (SELECTOR [SELECTOR ...] | --name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--direct] [--json [--pretty]] [-o OUTPUT]
```

- **`SELECTOR`**: One or more [selectors](#selectors), each naming one identifier.
- **`--name NAME`**: One identifier (a dotted name is refused with the `--show --name` command that selects it). Selects every declaration, local import, or exported alias spelled exactly `NAME`; an optional `FILE` narrows the candidates to `FILE`, such as a name `FILE` only imports or re-exports.
- **`--at [FILE:]LINE:COLUMN`**: Select the identifier at the given position, such as an import specifier, a use of an imported name, or a re-export.

**Examples:**
```sh
tsparse --definition --project tsconfig.json src/app.ts:formatTitle
tsparse --definition --project tsconfig.json --at src/app.ts:1:10
tsparse --definition --project tsconfig.json --name formatTitle src/app.ts
```

### `--constructs`
Lists the object literals whose contextual type constructs the selected interface, class, or type alias (per union alternative, generic instantiations included), and the properties each does not certainly provide, optional ones included. Presence is the compiler's model of the literal: `absent`, or `unknown` through optional or conditional spreads, index signatures, or `any`. By default it examines the literals with a member naming one of the target's keys, or with no named member (`{}`, only spreads, only computed names); the header reads `N of M literals examined`, and a line counts the rest. Each site is a row that `--show -` reads.

```sh
tsparse --constructs --project TSCONFIG (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) [--direct] [--missing KEY] [--all-literals] [--no-tests] [--file FILE] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--name NAME`**: The declaration to construct, by `--show`'s selectors; optional `FILE` narrows the candidates.
- **`--missing KEY`**: Keep only the sites whose constructed type declares the string key `KEY` (compared exactly; `''` is a key) and that do not certainly provide it. A key the target does not declare as a string key fails with `UnknownProperty` (exit `1`).
- **`--all-literals`**: Examine every literal, also those whose named members name only keys the target does not declare (for example a type assertion such as `{other: 1} as Options`, a union member those keys choose, a union context with a member accepting any key such as `View | {}`, or an excess-property error). Several times slower on a large project; narrow it with `--file` or `--no-tests`. A target with an index signature, an empty alternative, or the global `Object` as an alternative always examines every literal.
- **`--no-tests`**: Skip the literals in [tests and stories](#--references).
- **`--file FILE`**: Keep only the sites in `FILE`.
- **`--limit N|all`**: Cap displayed sites, lacking properties per construction, gaps, and ambiguity candidates ([display caps](#display-caps)).

**Examples:**
```sh
tsparse --constructs --project tsconfig.json --name RunView
tsparse --constructs --project tsconfig.json --name RunView --missing lane --no-tests
tsparse --constructs --project tsconfig.json --at src/views.ts:12:18 --file src/fixtures.ts --json
tsparse --constructs --project tsconfig.json --name Options --all-literals --json -o sites.json
```

---

## 4. Edit Declarations

Structural editing has two steps. Preview commands (`--replace-body`, `--insert-after`, `--edit-batch`) validate syntax, comment directives (`@ts-ignore`/`@ts-expect-error`), and JSDoc attachment, print a unified diff, and never modify source files. With `--project`, a preview also lists `new name problems`: the rows of `--check --project` that the proposed text has and the original has not, in the changed files and in those that import from them. Moves and re-export removals refuse new name problems. For other edits this report leaves the exit code unchanged. This check loads the project once more, so with `--project` a preview takes as long as a first request to the service; name the `FILE` without `--project` to go without it. Passing `--plan PLAN` saves the prepared edit batch to a new file, which `--apply PLAN` then installs with rollback on failure.

Structural edits require TypeScript files (`.ts`, `.tsx`, `.mts`, `.cts`). Applying a structural plan also refuses a JavaScript file with `FILE: JavaScript files cannot be edited; editing needs a .ts, .tsx, .mts, or .cts file` (`Unsupported`, exit `1`).

### `--apply-patch`

```sh
tsparse --apply-patch PATCH [--project CONFIG] [--plan PLAN] [--limit N|all] [--json [--pretty]] [-o OUTPUT]

tsparse --apply-patch - <<'EOF'
*** Begin Patch
*** Update File: src/host.ts
@@ start
-  return false;
+  return true;
*** End Patch
EOF
```

This writes immediately unless you give `--plan`. Use `*** Add File:`, `*** Delete File:` or
`*** Update File:` with optional `*** Move to:`. A new path must be absent. Matches use original
lines with indentation significant. Unique matches can be in any order. Use `@@` alone,
a source line, or a declaration selector, including a test title. A name includes comments
directly above the declaration. A second header searches within the first. A miss shows current source. An ambiguous change offers
headers or asks for more context. New TypeScript syntax errors refuse the whole patch.
Other UTF-8 files, including JavaScript, are marked `not checked`.
Add `--project tsconfig.json` to see new name problems in changed files and their
importers before the outcome line. Configuration changes compare the whole project.
The last line counts changed TypeScript files outside the project separately.
With `--plan` the comparison uses the proposed files in memory. A successful write or
plan stays at exit 0 even if names fail to resolve or the check fails. The last line
gives the count or the reason names could not be checked. `--json` includes the diffs. See [patches](docs/editing.md#patches).

### `--replace-body`
Previews replacing the complete body (`{ ... }` block, or expression for an arrow function) of a selected function, method, constructor, accessor, or function-initialized variable/property.

```sh
tsparse --replace-body (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) --from FRAGMENT [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--from FRAGMENT`**: File containing the replacement body (`-` for stdin).
- **`--plan PLAN`**: Save the prepared edit plan to a new file `PLAN` for `--apply`.
- **`--limit N|all`**: Cap ambiguity candidates, new name problems and diff lines per file ([display caps](#display-caps)).

**Examples:**
```sh
tsparse --replace-body --name start src/host.ts --from body.ts
tsparse --replace-body --project tsconfig.json --name RunHost.start --from body.ts --plan start.plan.json
```

### `--insert-after`
Previews inserting complete statements after the statement designated by the selected declaration (in its file, block, namespace, or case clause). Where no declaration is named or anchored at the position, `--at` on a statement's first token selects that statement, so statements can be inserted after a statement in a statement list, such as an `it(...)` test or an `expect(...)` line. A selected callback is refused; when its innermost enclosing statement is in a statement list and `--at` on that statement's first token selects only that statement, the refusal ends with `select it with --at LINE:COLUMN`, that position.

```sh
tsparse --insert-after (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) --from FRAGMENT [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`--from FRAGMENT`**: File containing the statements to insert (`-` for stdin).
- **`--plan PLAN`**: Save the prepared edit plan to a new file `PLAN` for `--apply`.

**Examples:**
```sh
tsparse --insert-after --at src/host.ts:3:7 --from helpers.ts
tsparse --insert-after --at src/host.test.ts:10:3 --from new-test.ts
tsparse --insert-after --project tsconfig.json --name projectRunHalts --from helpers.ts --plan insert.plan.json
```

### `--edit-batch`
Preview edits against the original files. Read JSON from a file or use `--edit-batch -`
for stdin. A batch on stdin cannot also use `"from":"-"`.

```sh
tsparse --edit-batch EDITS [--project TSCONFIG [--direct]] [--plan PLAN] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

Wrap the edit objects in `{"edits": [...]}`. For example, a body or
statement edit uses `{"operation":"replace_body","name":"run","file":"app.ts","fragment":"{ return 42; }"}`.
Use `insert_after` for statements. Supply `from` instead of `fragment` to read
source from a file.

For a small change, copy the exact text from `--show`. For example,
`{"operation":"replace_text","file":"app.ts","name":"run","old":"call(x)","new":"call(x, 2)"}`.
Select by `name` or `at`. Nonempty `old` must occur once inside the declaration.
A miss and several matches give different refusals, with positions for several.
Line breaks adapt to the file. Supply an empty `new` to remove the match.
The result must stay inside the declaration and the change cannot overlap another edit.

Use `add_import` or `remove_import` with `file` and one named import in
`fragment` or `from`. Omit `name` and `at`. For example,
`{"operation":"add_import","file":"app.ts","fragment":"import { run as start } from './lib';"}`.
The module text, local alias and type markers must match exactly. An
addition extends one matching named group or creates a new statement.
An ambiguous group or duplicate local binding stops preparation.
Removing the last named binding leaves the default binding if present,
otherwise it removes that import statement. Check side effects in the diff.

Use `insert_member`, `replace_member` or `delete_member` on a unique
owner selected by `name` or `at`. For insert and replace the fragment is
one named property, such as `enabled: z.boolean()` on a `z.object({...})`
binding or `enabled?: boolean` on an interface. For deletion the fragment is
the exact key, for example `enabled`. A binding can hold the object directly
or pass a single object literal to a call. Interfaces and object type aliases
also work. Duplicate keys, dynamic keys, spreads and ambiguous owners stop
preparation. Check punctuation and comments in the preview.

Use `replace_declaration` with `name` or `at` to replace the complete
statement, including its signature, modifiers and body. Supply exactly
one declaration with the same kind and name. Write any `export` again.
A variable statement must have one simple binding.

With `--project`, use one `move_declaration` per declaration in a batch.
Give the same source and destination for all of them. For example,

```json
{"edits":[
  {"operation":"move_declaration","file":"old.ts","name":"helper","to":"lib/retry.ts"},
  {"operation":"move_declaration","file":"old.ts","name":"retry","to":"lib/retry.ts"}
]}
```

A move selects by name among the module's top-level declarations.
An existing destination keeps its directives. A new file gets the source
file's directives, including `"use client"`. The declarations arrive in
source order with their imports and the comments directly above them.
A blank line or a directive ends the comment group. The file header stays
when the first import goes. Literal paths inside the moved source, including
`import("./handlers")`, `import("./types").T` and `typeof import("./types")`,
are resolved from the new file.

Private helpers used only by the moved code travel with it, including
private `let` bindings. A shared helper stays, gains `export` and is imported
at the destination. Review these rows, imports for side effects that remain
in the old file and modules that now import values from each other.
Shared mutable bindings, default declarations, namespaces, declaration
files and code tied to the original module such as `import.meta` cannot move.

The old file drops imports that served only the moved declarations and
imports any moved exports it still uses. It stays on disk even when a row
says it `has no declaration left`. Callers now import directly from the
destination. To keep callers unchanged, put `"reexport":true` on a move
to forward that export from the old file. Forwarding works even when
a whole-module use prevents a complete search. Check module initialization
order, especially across cycles. Review the rows for `vi` and `jest` calls
that still name the old module. The edit leaves their strings alone.

Use a batch of `remove_reexport` edits with `--project` to bypass a barrel.
Give its file and the public name, for example
`{"operation":"remove_reexport","file":"src/index.ts","name":"toRow"}`.
The edit redirects callers to the declaring project module and drops the
specifier and any import that served it alone. Each row counts the importer
files changed for that name. Check framework entry points even for
`0 importers`. Review reported mocks of the old module as for a move.
Names supplied by `export *` cannot be removed this way.

Repointing follows `--references`, including tests. It splits or merges
named imports and exports, keeping local names, type markers and the
relative or alias style of the replaced path. A default type import stays
separate from named types. A single name stays on one line. Longer lists
wrap after 80 columns with one name per line. This also applies to
`add_import` and `remove_import`. A comment inside a list prevents rewriting it.

Repointing also updates `import("./a").T`, `(await import("./a")).run` and a
destructured awaited import when all its keys go to one module. A mixed
pattern, a use through a namespace or a stored module object, or an
incomplete search stops the batch. Check the reported places. Preparation
reloads the proposed project and refuses new name problems, lost references
and binding changes. Run the project typecheck for type compatibility.

With `--project`, delete a declaration by name or a statement at its first token.

```json
{"edits":[
  {"operation":"delete_declaration","file":"src/lib.ts","name":"run"},
  {"operation":"delete_declaration","file":"src/lib.test.ts","at":"17:3"}
]}
```

A name selects all declarations of one symbol, including overloads.
The batch can also replace a call, delete a member, remove a re-export or
make other edits. The batch must account for every use in `--references`.
Change remaining uses first or in the same batch. Feed their rows to
`--show -` to read the enclosing declarations or tests. If one should
also go, copy the JSON at the end of its row into `edits`. A deletion
includes nested deletions. Use `at` on `export default meta;` or a whole
destructuring statement. The check covers every binding in the statement.
Deleting a declaration takes the comments directly above it.

Imports of the deleted symbol and imports that lose their last use go
with it. Previously unused imports of other names stay. Review rows for
newly unused dependencies, dependencies whose uses could not be judged,
mocks and files with no declaration left. A helper that only calls itself
is unused. You decide what to delete next.

To rename a binding, use `--project` with one rename in its own batch
or include it in a deletion batch. For example,
`{"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}`.
Select the original lexical declaration and a non-keyword identifier valid
in strict mode. The edit follows `--references` through module objects,
including `(await import("./a")).run` and `module.run`. A destructured
awaited import becomes `{ launch: run }` so the local spelling stays.
Documentation links such as `{@link run}` follow the binding in the declaring
file and in importers. Explicit aliases keep their local spelling.
Review rows for mock factories that still mention the old name.
A partial group, merged declaration, parameter property, shared alias,
capture or unsupported shorthand stops the batch. Check external consumers
and run the project typecheck.

Incomplete references stop a deletion or rename. If a whole-module use
prevents the search, read the reported places and use `--apply-patch`
with `--project` to check a manual change.

For moves, re-export removals, declaration deletions and renames, the preview
counts changed files and places. It shows the move source and destination
first. Repeat with `--limit all` and the same batch, including on stdin,
to see every file, diff line and remaining use. After applying, use
`git diff` for tracked files and check new files separately.

`--apply` prepares the recorded request in the current project. If a new
caller or another change alters the result, it writes nothing and prints
a command for a fresh plan. Patches and other structural edits still
apply without loading a project.

- **`at`**: Selects as `--show --at` does, so where no declaration is named or anchored, a statement's first token selects that statement for `insert_after` or `delete_declaration`.

**Example:**
```sh
tsparse --edit-batch edits.json --project tsconfig.json --plan batch.plan.json
```

### `--apply`
Writes a saved plan's exact bytes to disk after verifying that every target file still matches its original bytes and identity. New destinations must still be absent. Project refactorings must also produce the same edits in the current project. If a later installation fails, earlier creations, deletions, moves and replacements are rolled back or reported for recovery.

```sh
tsparse --apply PLAN [--json [--pretty]] [-o OUTPUT]
```

**Example:**
```sh
tsparse --apply batch.plan.json
```

---

## 5. Service Administration & Diagnostics

`--references-status`, `--references-stop`, and `--references-serve` manage the background project service that answers all `--project` queries (`--references`, `--definition`, `--type`, `--constructs`, `--value-flow`, `--outline`, `--show`, and project edits).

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
Runs the project's service in the foreground (for process supervisors) until its idle timeout expires. After a load or refresh, a `--references` or `--constructs` search, or a `--value-flow` request, the service returns free memory to the system on a separate thread. It sends the `--value-flow` reply before freeing the solver and graph. A following request can queue for several seconds during cleanup on a large project. This counts toward the client wait and falls outside the next query’s watchdog.

```sh
tsparse --references-serve --project TSCONFIG
```

### `--doctor`
By default, checks project prerequisites without loading a project or starting a service. Without `--project`, checks build capabilities, `TSPARSE_*` environment variables, and the runtime directory (the rule that chose it, `0700` permissions, and socket path length). With `--project`, also checks `tsconfig.json` readability; compiler compatibility (the nearest installed TypeScript manifest/version, the selected dialect, the 5.6.3-only validation caveat and standard-library source); service status; and whether a running service's inherited limits differ from the current environment. An unreadable or versionless compiler manifest is a finding, as loading would fail.

With `--project`, add `--load` to ask the project service to load and bind the project, starting the service if needed. A `project load` finding (exit `1`) names the failing stage and its effect on coverage. For unresolved imports in a bound project, it gives the count and one dependency path with the importer, source position and module specifier. For a missing type definition file (`Cannot find type definition file for 'NAME'`) it says what to do: install the project's packages where the one that should have the file is absent, remove `typeRoots` or name the file with `/// <reference types>` where `typeRoots` keeps an installed one from being found, and otherwise correct the `types` entry or `/// <reference types>` that names it. Fix the input and retry. The service checks for changes, including newly created files, on every request.

A passing runtime metadata check does not prove lock writability. On ordinary project queries, directory creation/inspection and lock failures retain exit `2` and name `TMPDIR`/`TSPARSE_SERVICE_DIR` remedies, including why `TMPDIR` was skipped. A directory privacy failure instead names the permission or ownership remedy, such as `chmod 700`.

The client reads a complete reply even if the service has already closed the connection. If a query reports `transport.socket` and the doctor finds no issue, repeat the query once with `--direct` to isolate the service.

```sh
tsparse --doctor [--project TSCONFIG [--load]] [--json [--pretty]]
tsparse --doctor --project tsconfig.json --load
```

---

## Shared Flags, Environment Variables & Exit Codes

### Shared Output & Meta Flags

| Flag | Description |
| --- | --- |
| `--json` | Emit one structured JSON result or error document on stdout or `-o` (stderr remains empty). |
| `--pretty` | Indent JSON output. Valid alone on `parse`, `--references`, and `--references-status`; requires `--json` elsewhere. |
| `-o, --output FILE` | Write output to `FILE` instead of stdout. Removes default display caps and respects explicit `--limit` and `--literal-limit` values. |
| `--limit N\|all` | Show at most N items of each list an operation bounds, or `all`; without it each list has the default in [display caps](#display-caps). |
| `-h, --help` | Print general help, or combine with an operation flag (`tsparse --references --help`) for operation help. |
| `-V, --version` | Print `tsparse` version and build stamp. |

### Display Caps

Use `--limit N|all` for list length, `--literal-limit N|all` for outline literals, and `--all` to lift every cap of `--outline` or `--show`. Writing to `-o` removes default caps and respects explicit ones. A cut never changes a result's outcome, counts, or exit code: text ends with the command that shows the rest, an outline and a reference search announce it on stderr and print only rows of their answer, and `--json` reports the cut under `display`. The command names no transport: for a project query (one with `--project`) it runs through the service like any request without `--direct`, and to continue a `--direct` request (for example when the service directory is unusable), add `--direct` to it; a single-file request without `--project` reads its file in the process again.

<!-- BEGIN generated display caps: cargo test --test cli_registry -- --ignored write_reference -->
| Operation | List | Default | What it bounds |
| --- | --- | --- | --- |
| `--show` | `lines` | `400` | source lines in file order after selection |
| `--show` | `lines` | `100` | source lines around the line of FILE:LINE |
| `--show` | `candidates` | `50` | candidates of an ambiguous selection whose source is not printed |
| `--show` | `declarations` | `50` | rows of --show -, whose cut is announced on stderr |
| `--outline` | `entries` | `200` | rows of each FILE or DIR in the levels --depth shows (entries with --json) |
| `--outline` | `literal_chars` | `120` | characters per literal in signatures and callback arguments (--literal-limit) |
| `--test-outline` | `entries` | `200` | entries, in source order |
| `--show-batch` | `lines` | `400` | source lines in file order after selection |
| `--show-batch` | `candidates` | `50` | candidates of an ambiguous selection whose source is not printed |
| `--references` | `occurrences` | `200` | occurrences counted across groups |
| `--references` | `symbols` | `200` | rows of --summary |
| `--references` | `gap_lines` | `10` | lines of the gaps of a partial answer, one for each cause |
| `--references` | `gap_places` | `3` | places of each of those lines |
| `--references` | `candidates` | `50` | candidates of an ambiguous selection |
| `--type` | `members` | `200` | rows of the members of a type (--expand without --depth) |
| `--type` | `type_chars` | `200` | characters of the type in each of them (whole only with --limit all) |
| `--type` | `candidates` | `50` | candidates of an ambiguous selection |
| `--constructs` | `sites` | `200` | construction sites |
| `--constructs` | `lacks` | `20` | properties each construction lacks |
| `--constructs` | `gap_lines` | `10` | lines of the gaps of a partial answer, one for each cause |
| `--constructs` | `gap_places` | `3` | places of each of those lines |
| `--constructs` | `candidates` | `50` | candidates of an ambiguous selection |
| `--call-paths` | `results` | `200` | call edges across paths, other callers and branches |
| `--call-paths` | `unknowns` | `50` | unknowns of a partial answer |
| `--call-paths` | `gap_lines` | `10` | lines of the gaps of a partial answer, one for each cause |
| `--call-paths` | `gap_places` | `3` | places of each of those lines |
| `--call-paths` | `candidates` | `50` | candidates of an ambiguous selection |
| `--value-flow` | `results` | `200` | results (origins or destinations) |
| `--value-flow` | `unknowns` | `50` | unknowns of a partial answer |
| `--value-flow` | `steps` | `16` | steps of each path shown |
| `--value-flow` | `candidates` | `50` | candidates of an ambiguous selection |
| `--check` | `problems` | `200` | rows of --check --project |
| `--replace-body` | `candidates` | `50` | candidates of an ambiguous selection |
| `--replace-body` | `problems` | `50` | rows of new name problems with --project, whose cut is announced on stderr |
| `--replace-body` | `diff_lines` | `400` | diff lines per changed file |
| `--insert-after` | `candidates` | `50` | candidates of an ambiguous selection |
| `--insert-after` | `problems` | `50` | rows of new name problems with --project, whose cut is announced on stderr |
| `--insert-after` | `diff_lines` | `400` | diff lines per changed file |
| `--edit-batch` | `candidates` | `50` | candidates of an ambiguous selection |
| `--edit-batch` | `problems` | `50` | rows of new name problems with --project, whose cut is announced on stderr |
| `--edit-batch` | `files` | `50` | changed files for project refactorings, with move sources and destinations first |
| `--edit-batch` | `uses` | `50` | remaining declarations or statements on a refused deletion |
| `--edit-batch` | `diff_lines` | `400` | diff lines in total for project refactorings, per file for other edits |
| `--apply-patch` | `problems` | `50` | rows of new name problems with --project, whose cut is announced on stderr |
<!-- END generated display caps -->

### Environment Variables

| Variable | Default | Description |
| --- | --- | --- |
| `TSPARSE_MAX_MEMORY_MB` | `8192` | Positive integer MiB memory ceiling for read-only queries. |
| `TSPARSE_QUERY_TIMEOUT_MS` | `120000` | Positive integer millisecond deadline for read-only queries. |
| `TSPARSE_SERVICE_IDLE_SECS` | `600` | Positive integer idle timeout in seconds before a background service exits. |
| `TSPARSE_SERVICE_DIR` | `$TMPDIR/tsparse-<UID>` when `TMPDIR` is a non-empty absolute path short enough for socket paths, else `/tmp/tsparse-<UID>` | Private runtime directory (must be owned by current user with mode `0700`). `--doctor` names the rule that chose it. |

### Exit Codes

| Code | Meaning |
| --- | --- |
| `0` | **Success:** Complete answer, valid syntax (`--check`), edit preview generated, or plan applied. |
| `1` | **No complete answer:** Syntax/analysis error, ambiguous or missing selection, partial result, rejected edit, stale plan, or doctor finding. |
| `2` | **Usage / I/O / transport error:** Invalid CLI flags, unreadable file, position outside file, file outside project, service unreachable, or failed write/rollback. |

## Call paths

```sh
tsparse --call-paths --project tsconfig.json checkWorkflow launchWorkflow --to compileBind2
tsparse --call-paths --project tsconfig.json src/cli.ts:check,launch src/api.ts:42 --to src/compile.ts:compileBind2
```

```sh
tsparse --call-paths --project TSCONFIG ENTRY [ENTRY ...] --to TARGET [--direct] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- **`ENTRY`**: One or more [selectors](#selectors), each a callable to start from: `NAME`, exact or dotted, `FILE:NAME`, `FILE:LINE` or `FILE:LINE:COLUMN`. `FILE:ITEM,ITEM` gives several entries in that order.
- **`--to TARGET`**: One selector, the callable to reach.

Compare possible [call paths](docs/call-paths.md) using the same whole-project
solve as value flow. A line that is about no one declaration, or about several,
answers the whole search with that failure. Look for argument differences on shared
routes, calls beside them and other direct calls to the target. Uncertain
dispatch or missing imports give partial coverage and exit 1.

## Runtime value relationships

A path through a project function's locals returns to the call it entered by. Shared storage and dispatch through a parameter or field can combine callers. Witnesses show possible flows and do not prove execution.

```sh
tsparse --value-flow --project tsconfig.json --name value --sources
tsparse --value-flow --project tsconfig.json --at src/app.ts:8:19 --sinks
tsparse --value-flow --project tsconfig.json --at src/app.ts:7:20 --sources
tsparse --value-flow --project tsconfig.json --name identity --returns --sources --json -o flow.json
```

```sh
tsparse --value-flow --project TSCONFIG (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) (--sources | --sinks) [--returns] [--direct] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```
- **`--limit N|all`**: Cap displayed results, unknowns, steps per path shown, and ambiguity candidates ([display caps](#display-caps)). A cut keeps the first items in the answer's order and never changes the outcome, the counts, or the exit code (`partial` still exits 1); text marks a cut path with `… N more steps` and ends with the command that shows the rest, and `--json` reports it under `display` (a cut path carries `omitted_steps`).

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
`includes`, `indexOf` and `join` (V4h-1), and `sort`, `reverse`, `at`,
`shift`, `pop`, `findLast`, `findIndex`, `findLastIndex`, `unshift`,
`splice`, `reduce` and `entries` (V4h-3) on an array the project created (a
literal, a rest array, an `entry_pair`, or an `array_method_result` array
one of them returned) carry values as their ECMA-262 definitions do: `push`
and `unshift` add their arguments to the elements and `splice` its items, a
callback receives each element, a `computed` index and the array (`thisArg`
as `this`), `sort`'s comparator receives two elements and `reduce`'s
callback the accumulator (the initial value, or an element, and every
callback return, which the call returns); `map`, `flatMap`, `filter`,
`slice`, `splice` and `flat()` return a new array per call site, `sort` and
`reverse` the array itself, `find`, `findLast`, `at`, `shift` and `pop` an
element, and `entries()` an `array_iterator` that yields `entry_pair`
arrays of a `computed` index and the elements. Removal is not modeled: a
`shift`ed, `pop`ped or spliced-out element stays among the elements, and a
method that removes or moves elements lets a later array pattern's default
apply. `Array.from(items, mapFn?, thisArg?)` with the library's `Array`
returns a new `array_method_result` of what iterating a project array,
`Map`, `Set` or iterator yields, or with `mapFn` of what `mapFn` returns
(called with each value, a `computed` index and `thisArg` as `this`); any
other `items` value (an external value, `{ length: n }`, a string) keeps
the external call, into which `items` escapes.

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
the unknown at the call. Other built-in calls keep their external boundary,
among them `toSorted`, `reduceRight`, `fill`, `Array.isArray`, `Object.*`
and `Promise.*`.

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

This query scans the whole searched universe on each request; do not issue it
in loops. On a ~4,000-file project one request takes about a minute and about
7 GB of memory, so a 16 GiB machine runs one at a time. Its only budget is the
process watchdog, `TSPARSE_QUERY_TIMEOUT_MS` (default `120000`) and
`TSPARSE_MAX_MEMORY_MB` (default `8192`): a request over either exits 1 naming
the variable to raise, and no count of nodes, edges or values stops it. Through
the service the client waits 300 s or, when longer, its own deadline plus
15 s, so a request over the deadline reports the deadline failure, not
`transport.timeout`. A running service keeps the limits it started with
(`--doctor` reports a difference), and time queued behind other requests
counts against the wait. A
`partial` answer's unknowns name, by reason, where the answer may miss
values: `external_code` (values cross to or from code outside the project),
`unsupported_semantic_form` (an unmodeled construct),
`unrepresentable_identity` (a key with no exact spelling) or
`too_many_values` (a project slot past its 256-value limit, an analysis
limit, not external code). Unlike another query's gaps, a re-run never
removes them. A `complete` answer whose output is cut still counts every
result in its header; the cut line or `display` says how many are withheld.
For a whole answer use `--json -o FILE` and read `results` before
`coverage.unknowns`. The dynamic oracle
checks the repository's authored fixtures (V2, V3a, V3b, V3e, V3g, V3h, V3i, V3j, V3k, V3m, V3n, V3o, V3p, V3q). The
iteration other than of arrays and JSON values, V4–V5 runtime breadth/escape
precision remain open. See [the bounded contract](docs/value-flow.md).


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
