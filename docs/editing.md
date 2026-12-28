# Source-preserving editing

[`tsparse --apply-patch`](#patches) applies ordinary text changes immediately.
Use `--plan` to check them now and write them later with `--apply`.
`tsparse --apply-patch --help` needs no patch file.

`tsparse --replace-body` replaces the body of one declaration, and
`tsparse --insert-after` inserts statements after one, selecting it as
[`--show`](navigation.md) does. A request prints the exact change as a unified
diff and writes nothing; `--plan` saves the prepared batch, and
`tsparse --apply PLAN` writes exactly those bytes. Every structural edit is prepared
against the original files, composed with the others for its file, parsed,
and checked so that the syntax it does not replace keeps its meaning and
comment directives and JSDoc keep governing what they governed. The Rust
library exposes the same operations as `typescript_parser::editing` (see
[Library](#library)). The design is recorded in
[editing-design.md](editing-design.md); this document describes the
implemented behavior. Historical implementation plans and reviews are available
in Git history.

Use `tsparse --edit-batch --help` or `tsparse --apply --help` without a file.
To use a file named `--help` or `-h`, pass `./--help` or `./-h`. A preview
that saves a plan with either name prints the explicit path for applying it.

Structural edits check syntax and edit boundaries. A prepared structural edit parses and
keeps every protected relationship; it is not type-checked. With `--project` the
preview also says which [names](#new-name-problems) the edit leaves unresolved.

## Patches

```sh
tsparse --apply-patch - <<'EOF'
*** Begin Patch
*** Update File: src/host.ts
@@ Host.start
-    return false;
+    return true;
*** Add File: notes.md
+Start now returns true.
*** End Patch
EOF

tsparse --apply-patch change.patch --plan change.plan.json --json
tsparse --apply change.plan.json
```

Read a UTF-8 Codex patch from a file or `-` for stdin. Write only the patch,
from `*** Begin Patch` to `*** End Patch`. An invalid patch gives
`input.patch`, the patch line and the expected form. A path is absolute or
relative to the working directory.

- `*** Add File: FILE` takes lines prefixed with `+`. It creates missing
  directories and refuses any existing destination.
- `*** Delete File: FILE` takes no body. Deletions and updates require
  regular files. A symbolic link in the final component is refused.
- `*** Update File: FILE` may be followed by `*** Move to: NEW`, with
  the same destination rules as an addition. Multiple updates to the same
  file are read together, all against the original. Each change starts
  with `@@`, optional for the first. Prefix context with a space (even
  when the context begins with `@@`), removals with `-` and additions with `+`. A final
  `*** End of File` requires the match to reach the end. A bare addition
  with no context appends. Updates preserve the byte order mark, line
  endings and presence or absence of a final break.
- Matching first tries exact lines, then tolerates differences in trailing
  whitespace. Indentation and punctuation matter. Unique matches may be listed
  in any order. When the unique matches are in source order, a repeated match
  must have just one possible place between its neighbours. Otherwise it
  stays ambiguous. Overlapping changes are refused and identify the other change.
- `@@ TEXT` accepts a [selector](navigation.md#selectors) such as
  `Host.start`, `42` or `42:9`, an exact test title, or a source line
  without indentation. If a line number selects nothing else, it selects
  the one `--test-outline` entry starting there, including a suite.
  A declaration or its opening line confines the change to that declaration,
  including the comments directly above it.
  You can add, edit or remove those comments. A second header searches
  inside the first selection. Other source lines start the search on the
  next line. If the two readings give different places the patch fails.
  Include context or a removal under a header. Unchanged context may
  extend past the declaration or be shared by adjacent changes.
- Changed or added TypeScript files must parse. A broken original can be
  repaired using text. JavaScript and other text files are marked
  `not checked`. Declaration selectors require a parseable TypeScript
  original. The syntax check is independent of the optional name check.

Add `--project tsconfig.json` to compare [names](#new-name-problems) in the
service before and after the write. A change to the selected configuration
or any configuration it extends compares the whole project. The patch can repair a missing import.
With `--plan` the second check uses a project loaded in memory with the
proposed additions, deletions, moves and updates. Only the plan is saved.
A successful write or plan stays at exit 0 even if the check finds problems
or either project fails to load. The patch does no type checking.

Each change prints a row. An update gives the first changed line in the
new text, its first nonblank column, the innermost declaration when there
is one, and the counts of added and removed lines. On a line shared by
declarations the column follows the actual difference if needed to select
the right one. Pass those rows to `tsparse --show -`.
Other rows say `FILE added +N`, `FILE deleted -N` or `FILE moved to NEW +N -M`.
The outcome comes last, for example `applied: 2 changes in 2 files; syntax ok; 1 file not checked`.
With `--plan` the last line gives the saved plan and its apply command.
An identical result says `no change`.

With `--project`, new problem rows come just before the outcome. Its last
line includes the count, for example `applied: 1 change in 1 file; syntax ok; 1 new name problem`,
or `names were not checked` and the reason. It counts TypeScript paths outside
both versions of the project, for example `1 changed file not in the project`.
When no changed TypeScript path belongs to either version, it omits
`0 new name problems`. JSON includes `checkedFiles` and `filesOutside` for
these paths and `wholeProject` for the scope of a successful comparison.
A cut at 50 rows by default
is announced on stderr. Choose `--limit N` or `--limit all` up front.
The follow-up command checks current names after application, including
older problems. It never repeats the write.

A refusal lists failing changes together. An ambiguity gives possible
`@@` headers checked for placement and declaration boundaries, or asks for
more context. For a change outside the named declaration, a refusal suggests
a bare `@@` only when it places the change uniquely. A miss with one match
elsewhere gives its line number. Other misses show the closest lines,
ignoring indentation for the search. The tool numbers the lines and marks
differences with `!`, including indentation, up to 100 lines across all misses.
It says the new text is already there and gives its line only for a single
match in the searched range. Syntax errors give the change
number and proposed position. The last line counts failures, for example
`unchanged: 2 of 5 changes do not apply; nothing was written`.
`--json` returns one document with the changes and file diffs on success or
the problems on refusal. Application uses the [same recovery and exit
rules](#plans-and-applying) as a saved plan.

## Commands

```sh
# Preview one edit; body.ts holds the complete new body, { ... }.
tsparse --replace-body --name createRunHost.startEligible --from body.ts src/runs/host.ts

# Preview and save a plan, in a project, through its service.
tsparse --insert-after --project tsconfig.json --name projectRunHalts \
  --from helpers.ts --plan .cc/temp/helpers.plan.json

# Several edits, prepared together against the original files.
tsparse --edit-batch edits.json --project tsconfig.json --plan .cc/temp/change.plan.json

# Apply the saved plan after checking it.
tsparse --apply .cc/temp/change.plan.json
```

| Operation | Selection | Inputs | Options |
| --- | --- | --- | --- |
| `--apply-patch PATCH` | in the patch | a file or `-` | `--project CONFIG`, `--limit N\|all`, `--plan PLAN`, `--json [--pretty]`, `-o` |
| `--replace-body` | `--name NAME [FILE]` or `--at LINE:COLUMN FILE` / `--at FILE:LINE:COLUMN`, as `--show` takes them; FILE is required without `--project` | `--from FRAGMENT`, a file or `-` for stdin | `--project TSCONFIG [--direct]`, `--plan PLAN`, `--json [--pretty]`, `-o` |
| `--insert-after` | as `--replace-body` | as `--replace-body` | as `--replace-body` |
| `--edit-batch EDITS` | in the batch | JSON file or `-` and the fragments it names | as `--replace-body` |
| `--apply PLAN` | none: the plan records its files and sites | the plan | `--json [--pretty]`, `-o` |

Read a batch from a file or stdin with `--edit-batch -`. An edit in a batch
on stdin cannot read stdin too (`"from":"-"`, usage error).
A batch is `{"edits": [...]}`. Each edit has an `operation` and
the fields in the corresponding row. To select by position, use `at`
with `LINE:COLUMN` and `file`, or use `FILE:LINE:COLUMN` alone.
A selection by `name` needs `file` unless you supply `--project`.

| Operation | Target | Input |
| --- | --- | --- |
| `replace_body`, `insert_after` | `name` or `at` | `fragment` or `from` with the body or statements |
| `add_import`, `remove_import` | `file` | `fragment` or `from` with one named import |
| `insert_member`, `replace_member` | Owner by `name` or `at` | `fragment` or `from` with one member |
| `delete_member` | Owner by `name` or `at` | `fragment` or `from` with the exact key |
| `replace_text` | `name` or `at` | `old` and `new` strings |
| `replace_declaration` | `name` or `at` | `fragment` or `from` with the complete declaration |
| `move_declaration` | `name` or `at` with `--project` | `to` with a new or existing destination file, optional boolean `reexport` |
| `remove_reexport` | `file` and exported `name` with `--project` | No fragment |
| `delete_declaration` | `name` or `at` with `--project` | No fragment |
| `rename_symbol` | `name` or `at` with `--project` | `to` with the new identifier |

A member that is
`null` is absent; an unknown member, one given twice, and a value of another
type are errors, as are a document or an edit that is not an object, an
operation that is not a string, and a batch that has no edits. A batch is
checked whole before any fragment is read or anything is prepared, and every
problem is reported at once (see [Output](#output)).
Paths in arguments and batch files are relative to the working
directory; plans record absolute paths, so a plan applies from anywhere.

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

For a small change, copy the exact text from `--show`. For example,
`{"operation":"replace_text","file":"app.ts","name":"run","old":"call(x)","new":"call(x, 2)"}`.
Select by `name` or `at`. Nonempty `old` must occur once inside the declaration.
A miss and several matches give different refusals, with positions for several.
The search includes comments and decorators within the shown range.
Line breaks adapt to the file and other whitespace is significant.
Supply an empty `new` to remove the match.
The result must stay inside the declaration and the change cannot overlap another edit.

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
says it `has no declaration left`. The row gives the `*** Delete File: PATH`
line for `--apply-patch`. Callers now import directly from the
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
newly unused dependencies, exports now used only in their own file,
mocks and files with no declaration left. A helper that only calls itself
is unused. A `not judged` row gives the location and reason for a gap.
As after a move, the empty file's row gives the patch line to delete it.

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

Structural edits target TypeScript files (`.ts`, `.tsx`, `.mts` and `.cts`).
A structural request or plan naming a JavaScript file is refused as
`Unsupported` with the file name and exit 1. Patches can edit it as text.

The request parser rejects, as usage errors (exit 2): two operations;
`--from` or `--plan` without an edit operation; a missing `--from`; both or
neither of `--at` and `--name`; `--name` without FILE or `--project`; FILE `-`;
`--direct` without `--project`; `--apply` with a selection, file, or project;
`--edit-batch` with a selection, `--from`, or FILE; `--check`, `--tsx`,
`--depth`; `--pretty` without `--json`; and a value option given twice.
An editing command writes `-o` and `--plan` only as new files: a path that
exists, even as a symbolic link to nothing, is a usage error before anything
is prepared or applied, so no outcome's document or plan can replace a file it
read, selected, or edits. Each output refusal below names the flag as
registered, whichever spelling was given, and its remedy and reason, for
example `usage.output: --plan start.plan.json already exists; an edit command
writes its result and plan only as new files; choose another path`, then
`  why: no outcome may replace a file the command read or edits` (`error.why`
in a document); one path given as both outputs says why one file cannot hold
both. Nor may either create a file the command names that
does not exist, such as a deleted target: a FILE or batch `file`, the
project's configuration, the plan being applied, or a name the plan records
(each file's names, the file they resolved to, and the project's
configuration), which applying reads from a plan's text even when the plan
cannot be loaded. `-o` and `--plan` may not name one new file either. When
such a name does not exist, the file system decides which spellings name one
file, through links, case, and Unicode forms alike: `tsparse` creates the
output for the question, looks for it under each such name, and removes it
again; an output it cannot remove is reported as left there, empty.
A fragment file and the batch file are files the command reads, so neither
may be an output either. A plan whose text cannot be read, or does not decode
as a plan, names files no one can know, so with `-o` its load failure goes to
stderr, exit 2, and nothing is written; so does the failure of a batch file
that cannot be read or is not a valid batch, which says the result is not
written to `-o` and why. A plan that does not decode as one ends with
`  next: tsparse --apply --help` (`error.next` in a document), whose help
says a plan is what `--plan` saved. Every other input is read only after these checks: a fragment that
cannot be read is an
`input.read` failure delivered as the command's other outcomes are, with
`--json` a document in `-o` when one is given. A usage failure, the paths
above included, is `CODE: message` on stderr, and with `--json` a document on
stdout, never `-o`, with `operation` and `effect` as the command's other
documents have them; the [CLI reference](cli-reference.md#failure-codes) lists
the codes.

## Body replacement (E1)

The selected site's callable is the site itself when it is a function
declaration or expression, arrow function, method, constructor, get or set
accessor, or, for a variable, property, binding element, or parameter
property, its initializer when that is directly a function or arrow
function, inside any parentheses. Nothing else is unwrapped: a call,
condition, `as`, or `satisfies` around a function leaves the variable without
a body to replace, and the function inside is selected by its own position. A
callable without a body (an overload, abstract member, or signature), an
ambient one, and every other kind of site, such as a class, are
`UnsupportedSite`. A class, interface, or enum, whose content is a member
list, adds the remedy: `Shape cannot have its body replaced: this interface
has no body to replace; body replacement does not edit a member list; select a
declaration with a body`, such as one of a class's methods. A
[statement site](navigation.md#statement-sites) designates its statement,
not a callable in it, so it is `UnsupportedSite` too, also when the statement
is a function declaration selected by its `export` or `function` keyword:
`export function start() { … } cannot have its body replaced: a statement
site has no body to replace; select the function, method, or arrow function
by its name or anchor`. The function's name selects the function.

The fragment is the complete new body: a block `{ ... }`, or, for an arrow
function only, an expression. It replaces the body's tokens exactly: the
name, modifiers, type parameters, parameters, return type, and everything
around the callable stay byte for byte, and a comment before the body is
kept. A `return` is the caller's to write. An arrow may change between a
block and an expression; `{ a: 1 }` is a block, as TypeScript parses it, and an
object needs `({ a: 1 })`. Comments at the fragment's edges are allowed when
the checks below hold.

## Statement insertion (E2)

The selected site designates a statement, as `--show` excerpts it: a binding
designates its whole variable statement, a specifier its whole import or
export declaration, a [statement site](navigation.md#statement-sites) its
statement, and any other site itself. That statement must be an item of a
statement list: a file, block (including a function body or class static
block), namespace body, or `case` or `default` clause. A binding in a loop
header, a `catch` variable, a parameter property, a class or object member,
a callback, and a declaration or statement that is the unbraced body of an
`if`, `else`, loop, `with`, or label, or a class static block's body, have no
such list and are `UnsupportedSite`; selection never climbs to an enclosing
statement instead. A selected callback designates itself and is refused;
the refusal names the position that selects its enclosing statement when
there is one (below).

A statement site is how an edit inserts after a statement in a statement
list that is not a declaration, such as a test call: `--at` on a statement's
first token selects it when no entry is there. In the sample of
[statement sites](navigation.md#statement-sites), with `new-test.ts` holding
`it("new test", () => {});`,
`tsparse --insert-after --at 10:3 edge-cases.test.ts --from new-test.ts`
previews:

```text
edge-cases.test.ts:10:3: insert_after statement it.skip("skipped one", () => { … }): after the statement at 10:3-10:36
validated: syntax and edit boundaries; not type-checked
--- edge-cases.test.ts
+++ edge-cases.test.ts
@@ -8,6 +8,7 @@
   });
   it.todo("writes later");
   it.skip("skipped one", () => {});
+  it("new test", () => {});
   test("with options", { timeout: 1000 }, async () => {});
   it.skipIf(process.env.CI)("conditional", () => {});
   test.concurrent("parallel", async () => {});
preview only: save a plan with --plan PLAN to apply it
```

The edit document's `site` is the statement site with `"kind": "statement"`
and its `depth`, here 2, since the `describe() callback` entry at depth 1
contains the statement. A batch `insert_after` whose `at` selects a statement
site inserts after it alike, and two insertions after one statement conflict,
as two insertions at one place do. A statement site outside a statement list
is refused without a remedy:
`run() cannot have statements inserted after it: this statement is not a
statement in a statement list (statements can be inserted only after a
statement of a file, block, module block, or case clause)`.

An insertion refused at a function or arrow function expression (a
callback, an assigned or returned function, or a default-exported arrow)
names the position that selects its innermost enclosing statement, its
nearest ancestor that is a statement, which a function body or a `try`,
`catch`, or `finally` block never is. The refusal names it only when that
statement is an item of a statement list and `--at` on the start of its
first token selects one site, which designates the statement: its statement
site, or an entry that designates it, such as `export = f(…)`'s `export=`.
The message then ends with
`; to insert after the enclosing statement, select it with --at LINE:COLUMN`,
a one-based line and UTF-16 column. In the sample,
`tsparse --insert-after --at 5:30 edge-cases.test.ts --from new-test.ts`
exits 1 with this on stderr, and the JSON `error.message` is the same text
after `edit 1: `:

```text
edge-cases.test.ts:5:30: edit 1: <function> cannot have statements inserted after it: this function is not a statement in a statement list (statements can be inserted only after a statement of a file, block, module block, or case clause); to insert after the enclosing statement, select it with --at 5:3
```

`--at 5:3` selects line 5's `it.each(…)(…)` statement and inserts after it.
Only the innermost statement is considered, so no remedy is printed for
`if (c) f(() => {});`, whose innermost statement is the unbraced `if` body,
or for `x => {};`, whose first token selects the arrow again. Every other
refusal, at a class expression, member, parameter property, or loop or
`catch` binding, is unchanged.

The fragment is one or more complete statements; a fragment of only
whitespace and comments inserts none and is rejected. It goes after the
comments that trail the anchor on its line, which stay with the anchor, and
before the comments, JSDoc, and directives on later lines, which stay with
what follows. It starts a line of its own at the anchor's indentation; code
that followed the anchor on its line moves to a line of its own after it. A
blank line after the anchor, as between declarations, separates the
insertion from the anchor too. The preview reports the anchor statement's
range, including when several bindings share it.

A line break alone does not always end a statement. A `;` is inserted after
the anchor when it ends without one, is not closed by its own body, and the
fragment starts with a token that would continue its expression: `(`, `[`, a
template, `+`, `-` (not `++` or `--`), `/`, or `<`. At the fragment's end,
when the following statement starts with such a token, a `;` goes right after
the fragment's last token, before any comment after it, whenever the
fragment's last statement can take one: an expression, a declaration without
a body, a `do` loop, the unbraced body of an `if`, loop, or label, and any
other statement that ends with an optional `;`, which is harmless where it is
not needed. Both are shown in the diff. A fragment that ends with an incomplete statement,
such as `if (x)`, is rejected.

## What every structural edit keeps

Bytes outside the replaced spans and insertion seams stay identical,
including a byte order mark, a `#!` line, comments, line breaks, and the final
newline. Inline import and member edits retain the fragment's internal
layout. For body and declaration replacements and statement insertion,
new lines take the seam's indentation and line-break style (the
line break that ends the seam's line, else the file's first, else LF): every
line of the fragment moves from the fragment's common indentation to the
seam's, and blank lines lose their spaces. A line that begins inside a string,
template, regular expression, JSX text, or comment keeps its bytes and the
line break before it.

Preparation parses the proposed file in its own file name (`.tsx` parses JSX)
and rejects it unless:

- **Syntax.** It parses (`Syntax`, located in the proposed text and the
  edit), within the parser's grammar budget (`ResourceLimit`).
- **Boundaries.** Every node outside the opened slots corresponds to the
  original by kind, fields, exact values, flags, and token positions through
  the change map (`Boundary`). A body fills exactly its slot; inserted
  statements lie in their gap; preserved statements stay separate, in order,
  in their list. A deprecation tag that would now apply to a preserved
  declaration changes its flags and is rejected. The file's dynamic-import
  and `import.meta` summaries may change. Adding `export {}` may make a script
  a module, and is allowed unless it reparses preserved code, such as
  `await(foo)`, which becomes an `await` expression.
- **Comment relationships.** Every preserved line is governed by the same
  `@ts-ignore` or `@ts-expect-error` directive as before, or by none, under
  TypeScript's `getDiagnosticsWithPrecedingDirectives` reach; a directive in
  a fragment may govern only new code, and may not take over a line another
  directive governed (TypeScript would report the old `@ts-expect-error` as
  unused). The first preserved syntax after each change collects the same
  JSDoc comments as before, under `GetJSDocCommentRanges` (`Attachment`).
  A header on a removed first import passes to the following statement.
  Leading file references and TypeScript and JSX pragmas must keep their
  effect. A new import goes after the file header and directive prologue,
  ahead of the first declaration's JSDoc. If those attachments cannot be
  preserved together, preparation stops.

## Batches

All edits of a request are selected in the original files, never in the
results of other edits, and every edit of a file is composed and validated
together, so the checks cover the complete result. A file named two ways, such
as through a symbolic link, is one file; names that would parse it differently
(`.ts` and `.tsx`) are refused. Deletions inside another deletion are
part of the enclosing cut. Other edits conflict (`Conflict`) when their changes
overlap or nest, repeat, insert at the same place, or insert at the boundary
at the start of a body another edit replaces, since each would need an
ordering rule. A type member cannot be replaced while another edit needs
to add a separator to that same member. Prepare conflicting edits separately
or replace the enclosing declaration. An insertion after a statement whose
body another edit replaces follows that body. A batch succeeds or fails
as a whole. A batch that changes nothing is
`no_change`.

## Plans and applying

Version 2 plans record a patch with the place of each change in the original.
Replay checks those slices directly, reconstructs the proposal and requires
the same text. Creations record absence, deletions record the original and
moves record both paths. Applying refuses an occupied destination or a
changed original as `Stale`. The writer links each new file into place
without overwriting. It backs up a deletion before unlinking it. Rollback
restores the originals, removes newly installed files and removes directories
the batch created. Failure to undo a creation identifies the file as
`removal_required` under the batch outcome `recovery_required`.

A structural plan is an inspectable JSON file recording, per file, the path analysis
parsed it by (as named, or the canonical path a project selected), any other
names the request used for it, the regular file they resolve to, its device,
inode, mode, and link count,
whether it begins with a byte order mark, its original and proposed text, and
each edit's operation, selected site with its anchor, fragment, and changes.
A move to a new file records absence in place of a file identity. Applying
requires that name still to be free. The plan includes any mock warnings,
empty-file notices and counts of redirected importers for the apply report.
Loading a plan reads no current file, fragment, or project: it prepares the
recorded edits again, from their anchors, against the recorded originals, and
accepts the plan only if that gives exactly the recorded proposed text. A
statement site's anchor, the start of its first token, selects the same
statement site again, since no entry matched anywhere in that token. Its
file names must be ones preparation would edit. A plan from another build of
`tsparse` is refused; prepare it again. A plan
changes nothing until applied.

A project refactoring also records the original request with absolute paths
and embedded fragments. Before staging, apply repeats selection and
verification using that request. A difference in the files, text or
findings leaves the plan unapplied and reports the change. The retry
command pipes the saved request into a preview with a new plan path.

Applying is supported on macOS and Linux. It checks every existing file: each name
still resolves to the same regular file with one link, the same device, inode,
and mode, and exactly the original bytes; timestamps are not identity. Then it
stages every replacement beside its file: a new file with exactly the proposed
bytes and the original's permission mode, synced to disk. The new file does
not keep the original's extended attributes, access control lists, flags,
owner, or group; a file whose other metadata must survive an edit is outside
the operating envelope (ENVELOPE.md). A file with macOS flags (`chflags`, such
as `hidden` or `uchg`) is not edited; Linux file attributes (`chattr`) are not
inspected. Staging links the original under a backup name; a name it did not
create is never removed. It checks the targets again and installs the changes
in path order, using one rename per replacement, a link per creation and an
unlink per deletion. It then removes the backups. If installation fails, it
undoes earlier changes in reverse order after checking that the installed
files or absences still match. Applying a nonempty plan again finds its files
changed.

Keep other writers away from the files while applying. Readers may see some
files replaced before others; a crash may leave temporary or backup files
(`.NAME.tsparse-PID-N.new` and `.orig`) and some files replaced.

| Situation | `effect` |
| --- | --- |
| The plan changes nothing | `no_change` |
| Every change installed | `applied`, with any file that could not be removed in `leftovers` |
| A file changed since preparing | `unchanged` |
| A file could not be read, staging failed, or the first installation failed | `unchanged` |
| A later installation failed and earlier changes were undone | `rolled_back` |
| A change could not be undone | `recovery_required`, with each affected file and the backup path for any retained original |

The [CLI reference](cli-reference.md#apply) gives the exit code of each, as
`tsparse --apply --help` does.

When an apply's result cannot be written, stderr gives the write failure,
`write.output: the result could not be written: …`, and, for every effect but
`no_change`, then the outcome's text (`applied: …`, the restored files, each
file needing recovery and where its original is kept, why nothing changed, or
why the plan could not be loaded), with any leftovers; the command exits 2.
When a preview's result cannot be written after its plan was saved, stderr
gives the write failure, that the plan was saved and where, and the command
that applies it as `  next: tsparse --apply PLAN`. A plan that cannot be saved
is a `write.plan` failure, delivered as the command's other outcomes are: in
text on stderr, and with `--json` a document with `effect` `none`, in `-o`
when one is given.

## Project mode

For structural edits with `--project`, the project's service (or this process, with `--direct`)
selects each edit over one generation of the project: the searched file a
FILE names, the one file whose declaration a name alone selects, or the
ambiguous or missing outcome `--show` gives. It returns each edited file's
captured text. A project refactoring can also inspect syntax in that text. This process then reads each file, requires
the text the project selected in, which refuses a file changed since then
(`Stale`), and prepares the edits once, as for named files. Only this process
writes, so a lost service reply never leaves an unknown write.

The client then loads a fresh project with the proposed text in memory, and
compares its [names](#new-name-problems) with those of the project that
selected the edits. For moves and re-export removals it verifies the new
import targets and the bindings of moved names. For deletions it checks
which dependencies have lost their last use. For renames it compares every
reference, including unchanged aliases. That load takes as long as the
first request to a project's service, about 7 s for 5,400 files. Editing a
named FILE without `--project` skips that load. A rename preview reports `verification.renamed`, the number of changed identifier
tokens, and `verification.remaining`, the number of missed references in
the selected reference group. The JSON field `verification.scope` is
`"references"`. The text preview reports the renamed and remaining
counts above the diff. A nonzero remainder prevents a plan. Apply checks
the recorded files. The next project query refreshes as usual.

## New name problems

With `--project` a structural preview lists the names that the edit leaves unresolved, in the
rows of [`--check --project`](navigation.md#checking-names), before the line of what
was validated:

```text
src/host.ts:7:17: replace_body function stop (stop): body 7:30-7:32
new name problems: 2
src/host.ts:8:14 unresolved_name Log; exported by src/types.ts:2:18; 2 places
src/host.ts:10:3 unresolved_name retry
validated: syntax, edit boundaries and names; not type-checked
```

They are the problems that this check finds with the proposed text and does not
find without it, in the files that the edits change and in those that import from
them before or after the edit, or in every file where the edits touch a global declaration. Their places are
in the proposed text. A problem from before is one of the same file, kind, name and
module, also on another line. Where a file has more of one than before, those at new
places are new. Problems that the edits solve are not printed, and without a new one
there is no line. A line `new names not judged: 1 (missing module "./draft")` counts the
names that the edits put behind a missing module.

Moves, re-export removals, declaration deletions and renames refuse new problems. For other operations this
report leaves the exit code unchanged. Plans omit the report. Run
`--check --project` after applying. An edit without `--project` has no project to ask. A structural edit
of a project that already has an import that leads nowhere is refused. A patch can still proceed. Where the project
does not load with the proposed text, for example because it imports a package without
types, the line `names were not checked: MESSAGE` says why, and `validated: …` does not
name them. A move, re-export removal or rename is refused then.

JSON has the rows as `nameProblems`, one for each place, and the names not judged as
`notJudged` (`names`, `modules`), both as in the document of `--check --project`. Where
the names were not checked both are `null`, and `namesError` has the failure.

## Output

A project refactoring can also have rows about unchanged mocks, files with
no declarations left and importer counts. JSON gives these in `notices`
with `file`, `position` (or null) and `message`. Preview positions are in
the original files. On apply the positions follow the edited text and a
removed re-export has only its file and message.

Text names files [from the working directory](navigation.md#paths-in-text),
in a diff's header too. Project refactorings give one row per changed file
with its number of places. Other edits give each selected site as `FILE:LINE:COLUMN: operation kind label
(selector)`, where it changes the file (`body L:C-L:C`, or `after the statement
at L:C-L:C`), then in a project the [new name problems](#new-name-problems), then
`validated: syntax and edit boundaries; not type-checked`
and a unified diff of each changed file (a `# line breaks:` line names breaks
other than LF), and the plan's path with the command that applies it, as
`plan: PLAN; apply it with: tsparse --apply PLAN`, or `preview only`. A printed
command runs as printed in a POSIX shell from the same directory: an argument
that is not a plain word is single-quoted, so `my plan.json` prints as
`'my plan.json'`. A plan path that is not Unicode cannot be an argument, so
no command names one. Applying a structural plan prints `applied: FILES changed`. Failures are
one diagnostic on stderr. An invalid batch is one `input.batch` failure that
lists every issue, each on its own line, named by its JSON path with
zero-based indexes, then the command that prints the batch format:

```text
input.batch: edits.json: 2 edits are invalid
  edits[0]: give exactly one of name and at
  edits[1].extra: unknown field
  next: tsparse --edit-batch --help
```

The summary counts the invalid edits, or says `not an edit batch` when the
document itself is wrong, such as an empty `edits` or a member beside it. A
file that is not JSON has the one issue `$` with the message serde reports,
which gives the line and column where it stopped.

A structural request with `--json` returns one document with `operation` (`edit` or `apply`), `outcome`,
and `effect`. A preview has `outcome` `preview` or `no_change`, `effect`
`none`, `validation`, `plan`, `next` when a plan was saved (the command that
applies it as an argument list, `{"argv": ["tsparse", "--apply", PLAN]}`),
`project`, `nameProblems` and `notJudged` in project mode, and `files`, each with
`file`, `path`, `changed`, `edits` (index, operation, site, fragment, and
changes with byte spans, positions, and text), and `diff`. Ambiguous and
missing selections are `show`'s documents with `operation` `edit` and the
`edit` index; an analysis failure is the navigation error document with
`operation` `edit` and `effect` `none`; a failure that left no outcome, such
as a fragment that cannot be read, has `outcome` `error` and `error` with
`category`, `code`, and `message`, and an invalid batch's also `issues`, each
`{"path", "message"}`, and `next`; a rejection has `outcome` `rejected` and `error` with `kind`,
`message`, `edit`, `file`, `position`, `proposed` and any reference `gaps`.
A deletion blocked by surviving uses has kind `RemainingUses`. The message
contains one row per enclosing declaration or statement after the summary.
A refactoring preview and a successful apply include any `notices` at
their respective positions. An apply has `files`
with each file's `state` (`unchanged`, `replaced`, `restored`, or
`recovery_required` with what it holds and where its original is), `leftovers`,
and, on failure, `error` with `kind` `Stale` or `Io`. When the refactoring
needs a fresh plan, `next.command` gives the shell command to prepare it.
A failure to inspect the next plan path appears in `nextError` instead.

The [CLI reference](cli-reference.md#replace-body) lists what each exit code
reports for every editing operation, as `tsparse --replace-body --help` does;
analysis failures reach the same
[channels](navigation.md#exit-codes-and-channels) as navigation's.

### Display limits

Project refactorings show up to 50 changed files and 400 diff lines
in total. JSON gives totals in `counts.files` and `counts.places`.
The preview counts omitted files and diff lines. A refused deletion
shows up to 50 remaining declarations or statements. The `applied:`
line names up to 50 changed files and counts any others.

Other structural previews allow 400 diff lines per changed file.
Diff headers count toward the limit. A preview shows at most 50 new
name problems and 50 ambiguity candidates. `--limit N|all` sets the
limits. With `-o` and no `--limit`, the preview is complete. A cut
leaves the plan, outcome, effect and exit code intact. For example,
a cut in an ordinary edit names each file with omitted diff lines.

```text
… 520 more diff lines in src/host.ts, src/app.ts; the plan start.plan.json holds the complete proposed text; see all with: tsparse --replace-body --name start src/host.ts --from body.ts --limit all, or write them to a file with -o FILE
```

The command is the request as given with `--limit all` in place of any
`--limit` value, but without `--plan` and `-o`, which name files that now
exist, and without `--direct`, since a project's service and a direct load
prepare alike: followed from the same directory, it prints the complete
preview and writes no file. Supply the same input again for a project
refactoring on stdin. For other edits a preview that reads stdin
(`--edit-batch -`, `--from -`, or a batch edit's `"from": "-"`) is never cut.
With one of these, `--limit N` is a usage error (`usage.flag_scope`); `--limit all` is accepted. A
cut document's `files[].diff` holds the lines shown, and `display` counts
every file's diff lines together:

```json
"display": {"diff_lines": {"returned": 800, "total": 1320},
            "next": {"argv": ["tsparse", "--replace-body", "--name", "start", "src/host.ts", "--from", "body.ts", "--json", "--limit", "all"]},
            "truncated": true}
```

A cut ambiguity is `show`'s, with the edit's command:
`… 12 more candidates; narrow with --name a.b or --at FILE:LINE:COLUMN, or see all with: …`.
A batch names its selections in its file, so its line says
`narrow the edit's name to a.b or give its at as FILE:LINE:COLUMN` instead.

## Library

`editing::patch::Patch::parse` reads a patch. Its `prepare` method captures
targets and returns a `PreparedBatch` or a refusal. `PreparedFile::action`
distinguishes creations, replacements and deletions, including empty files.
For `Operation::ReplaceText`, construct the fragment with
`editing::TextReplacement { old, new }.fragment()`. Both strings are part of
the plan, so replay requires no batch input.

```rust
use typescript_parser::editing::{self, Edit, EditRequest, Operation, Outcome};
use typescript_parser::navigation::ShowQuery;

let request = EditRequest { edits: vec![Edit {
    operation: Operation::ReplaceBody,
    target: ShowQuery::Name { name: "start".into(), file: Some("src/host.ts".into()) },
    fragment: "{ return true; }".into(),
}] };
if let Outcome::Ready(batch) = editing::prepare(&request)? {
    print!("{}", batch.files()[0].diff());
    batch.save(std::path::Path::new("change.plan.json"))?;
}
```

`editing::prepare` prepares edits of named files; in a project,
`ProjectSession::execute(ProjectRequest::Edit(request))` answers a
`Selected`, and `editing::bind` prepares its selection. They give an
`Outcome<PreparedBatch>` and an `Outcome<Bound>`, which has the `batch` and what it does
to the project's `names`: `Ready`, `Unselected` (with `show`'s outcome), or
`Rejected` (a `Rejection` with its `RejectionKind`); inputs that cannot be
analyzed are `AnalysisError`s. A `PreparedBatch` exposes each file's original
and proposed text and bytes, edits, and diff, and is constructed only by
preparation: `PreparedBatch::save` writes a plan, `PreparedBatch::load` prepares
one again, and `PreparedBatch::apply` applies it, returning an `Applied` with
its `Effect` and per-file `FileState`s.

## Verification

`tests/editing.rs` covers sites, layout, separators, comment relationships,
batches, and limits. `tests/apply_patch.rs` covers patch commands and replay, `tests/editing_apply.rs` the filesystem effects, with
failures injected at each step of applying; `tests/editing_plans.rs` plans;
`tests/editing_project.rs` project selection and binding; and
`tests/editing_cli.rs` the command contract, including service and direct
agreement. `tests/structural_edits.rs` covers import, member and declaration
edits, cross-file moves, lexical rename and plan replay. `tests/repoint.rs`
covers importer changes, private dependencies and re-export removal.
`tests/project_edits.rs` exercises mixed deletions, caller rows, module
object renames and the fresh project check at apply.
`tests/edit_name_problems.rs` covers the new name problems. `tools/editing-flows.mjs` runs preview, plan, apply, and follow-up
queries on a disposable project copy; see
[validation](validation.md#editing-on-command-center).
