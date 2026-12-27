# Edit declarations

How to replace a body, insert statements, change several files at once, rename a symbol or
move an export. TSParse finds the place by name, keeps every other byte, and refuses an edit
that would break the syntax. Use your ordinary edit tool for a change inside a statement, for
the parameters or the return type alone, for the members of a class, for comments, and for
JavaScript, which TSParse does not edit. The paths and names in the commands are examples.
`tsparse --edit-batch --help` and the help of the other three list every flag.

## Prepare, then apply

An edit command prints a diff and changes nothing. With `--plan` it also saves the exact
bytes, and `--apply` writes them.

```sh
tsparse --replace-body --name createStore.read src/store.ts --from - --plan read.plan.json <<'TS'
{
  return jobs.find((job) => job.id === id) ?? claim(id);
}
TS
tsparse --apply read.plan.json
```

- Read the diff before you apply it.
- `--from FILE` reads the new text from a file, `--from -` from stdin.
- `--plan` and `-o` write new files only. Take a new name, or delete the old plan.
- Do not change the files between the two steps. If one changed, `--apply` writes nothing and
  exits 1. Prepare the plan again. The same holds for a plan from another version of
  `tsparse`.
- Name the FILE and leave `--project` out for an answer in milliseconds. With `--project` the
  project is loaded with the new text, about 7 s for 5,000 files, and the answer also lists the
  names and imports that the edit leaves unresolved, under `new name problems`. It does not refuse
  for them. For several edits, one `--check` afterwards, as below, costs less.
- Nothing is type-checked. Run the project's type checker or its tests afterwards.
- An ambiguous name changes nothing and lists the positions. Pass one to `--at`. After any
  edit, positions below it are old.
- Selection is by `--name` with a FILE, or `--at FILE:LINE:COLUMN`. `FILE:NAME` does not work
  here. With `--project tsconfig.json`, `--name` finds the FILE itself. A position always needs
  its FILE.

`--apply` reports what happened to the files:

| Effect | Files |
| --- | --- |
| `applied`, `no_change` | written, or already as planned |
| `unchanged` | not touched; the message says why |
| `rolled_back` | a write failed and all files are as before |
| `recovery_required` | a file could not be restored; the message names it, so repair it first |

A replaced file keeps its permission bits, not its extended attributes, ACLs or owner. A file
with another hard link is refused.

## Check the names after any edit

Also after an edit with your ordinary tool, or a patch:

```sh
tsparse --check --project tsconfig.json
```

```text
src/host.ts:6:22 unresolved_name Job; exported by src/types.ts:6:18; 5 places
src/index.ts:1:20 not_exported launchRun from "./host"
checked 1 changed file and 2 importers: 2 problems
```

- It checks the files that git reports as changed, and those that import from them. Name files
  to check others: `tsparse --check --project tsconfig.json src/host.ts`.
- `exported by` names files that export the name, for the import that you forgot.
- `not judged` in the last line, with exit 1: a missing module may declare the name.
- It is no type check: a wrong argument or a missing member passes. It takes a fraction of the
  time, so use it between edits, and run the type checker of the project before you finish.

## Replace a body

The text is the whole new body: `{ … }`, or for an arrow function also an expression. An arrow
that returns an object needs parentheses, `({ ok: true })`. Without them `{ ok: true }` is
accepted as a block that returns nothing.

It works on functions, methods, constructors, getters, setters, and on a variable or property
that holds a function directly. For a class, select the method. To change the signature of a
top-level function together with its body, use `replace_declaration` below. It does not take a
method: replace the body here, and change the signature with your ordinary edit tool.

## Insert statements

```sh
tsparse --insert-after --at src/store.test.ts:8:3 --from - --plan test.plan.json <<'TS'
it("reads a job", () => {
  createStore({ limit: 1 }).read("a");
});
TS
```

The text is one or more whole statements. They go after the statement that you select, with its
indentation:

- `--name` selects the statement that holds the declaration, so a variable means its whole
  `const` statement.
- `--at` on the first character of a statement selects that one: an `import`, an `it(...)`, an
  `expect(...)`. For tests, `tsparse --test-outline FILE` lists those positions.
- Do not select an import with `--name`. An imported name has none unless the import renames it,
  and `--name` may then find another declaration, such as a function of that name inside a test.
- A callback cannot be selected. When the message names the statement around it, use that
  position.

## Several edits at once

Put them in a file. All are selected in the files as they are now, so an earlier edit does not
move a later one, and one that fails stops all. Two edits of the same text conflict.

```sh
cat > edits.json <<'JSON'
{"edits": [
  {"operation": "insert_member", "file": "src/types.ts", "name": "StoreOptions", "fragment": "timeoutMs?: number;"},
  {"operation": "add_import", "file": "src/app.ts", "fragment": "import type { Job } from \"./types\";"},
  {"operation": "replace_declaration", "file": "src/host.ts", "name": "checkRun", "from": "check-run.ts"}
]}
JSON
cat > check-run.ts <<'TS'
export function checkRun(id: string, times = 1): Job {
  return new RunHost().start(id.repeat(times));
}
TS
tsparse --edit-batch edits.json --plan edits.plan.json
```

Each edit has an `operation`, a `file`, a `name` or an `at`, and the new text as `fragment`, or as
`from` with the name of a file. `at` may be `FILE:LINE:COLUMN` without `file`. A mistake in the
file exits 2 and lists every wrong field.

| Operation | Text |
| --- | --- |
| `replace_body`, `insert_after` | as above |
| `replace_declaration` | the whole declaration, of the same kind and name; write `export` again, or it is gone. It has to be a statement: a function, class, interface, type, enum or namespace, or a variable alone in its `const`, `let` or `var`. A member of a class is not |
| `insert_member`, `replace_member` | one property, such as `lane?: string` or `lane: z.string()` |
| `delete_member` | the key alone, such as `lane` |
| `add_import`, `remove_import` | one named import, such as `import { run as start } from "./lib";`, without `name` or `at` |

- The member operations work on an interface, an object type alias, a variable that holds an
  object literal, and a call with one object literal, such as `z.object({...})`. They refuse
  a class, a spread, a computed key and a duplicate key.
- An import must match the module text, the alias and `type` exactly. Adding extends an import
  with the same module text and the same `type`, and otherwise writes a new statement:
  `import type { Job }` does not go into `import { run }` from the same module. Removing the last
  name removes the statement, unless a default import is left. Check that nothing relied on the
  module's side effects.

## Rename or move

Each needs `--project`, a batch of its own, and `to` in place of a text.

```sh
cat > rename.json <<'JSON'
{"edits": [{"operation": "rename_symbol", "file": "src/host.ts", "name": "launchRun", "to": "startRun"}]}
JSON
tsparse --edit-batch rename.json --project tsconfig.json --plan rename.plan.json
```

`rename_symbol` changes a function, class, variable or type and every reference to it in the
project, imports included. An alias keeps its own name. Select the original declaration. It
refuses a member, a parameter property, a shorthand property, a name that would be captured, and a
project where some reference cannot be decided.

After `import * as lib from "./lib"`, it renames `lib.run()`. It does not rename `lib["run"]()`, a
use through a copy of the namespace, `const m = lib; m.run()`, or through `await import("./lib")`,
names in strings, or other projects. `--references --summary` before the rename counts the uses
through a copy too. Search for the others with `rg`, and run the type checker.

`move_declaration` moves one exported top-level declaration to another file of the project. It
takes the same fields, with `to` naming the other file, which must exist and may be empty. The
old file keeps an import and a re-export, so callers go on working. It refuses a declaration
that uses other names or imports of its file, a namespace and a `let`. Check in both diffs that
the order in which the modules run still fits.

Prepare the plan again after any other change to the project, not only to the files in the diff.
