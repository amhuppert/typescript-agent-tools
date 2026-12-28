# Edit TypeScript

How to change code with a patch, and how to rename, move or delete declarations together with
everything that uses them. The paths and names in the commands are examples. The help of
`--apply-patch` and `--edit-batch` lists every field and flag.

| To | Use |
| --- | --- |
| change code in one place or in several files; add, delete or move a file; change Markdown, JSON or JavaScript | `--apply-patch` |
| rename a function, class, variable or type | `rename_symbol` |
| move declarations to another file | `move_declaration` |
| delete declarations, and learn what still uses them | `delete_declaration` |
| stop exporting a name from an `index.ts` | `remove_reexport` |
| make edits by name, from JSON | the other operations of `--edit-batch` |

Do not rename, move or delete with a patch and a search for the uses. The operations also find uses
that a search misses, such as `(await import("./host")).launchRun`, and change all of them or
nothing.

## Change code with a patch

Put everything that belongs together into one patch. All changes are checked first, and then
all are written or none.

```sh
tsparse --apply-patch - --project tsconfig.json <<'PATCH'
*** Begin Patch
*** Update File: src/host.ts
@@ RunHost.launch
-    return job;
+    return finish(job);
*** Add File: src/finish.ts
+import type { Job } from "./types";
+
+export function finish(job: Job): Job {
+  return { ...job, state: "done" };
+}
*** End Patch
PATCH
```

```text
src/host.ts:13:5 RunHost.launch +1 -1
src/finish.ts added +5
src/host.ts:13:12 unresolved_name finish; exported by src/finish.ts:3:17
applied: 2 changes in 2 files; syntax ok; 1 new name problem
```

- The last line is the outcome. A `new name problem` does not undo the patch: it is written, and a
  name or an import does not resolve now. Here the import of `finish` is missing, and the row says
  where it is exported. The patch below adds it.
- With `--project` the project is loaded again, about 8 s for 5,000 files. Without it a patch
  takes milliseconds, and only the syntax is checked. Then run `--check` once, as below, after the last
  patch.
- The format is that of `apply_patch`: `*** Update File:`, `*** Add File:` and `*** Delete File:`, with
  `*** Move to:` in the line after `*** Update File:`. The lines of a change begin with a space, `-` or `+`.
- The lines with a space or `-` have to stand in the file as you write them, indentation included.
- `@@ RunHost.launch` is a name as in `--show FILE:NAME`. It says where the change goes, so that you
  need no lines of context for that. The change has to stay in the declaration or in the comment
  above it. The number of a line, the title of a test and a line of the source work too.
- The rows are input for `--show -`, which prints the changed declarations.

Without a name, the lines of context say where. They have to be unique in the file:

```sh
tsparse --apply-patch - --project tsconfig.json <<'PATCH'
*** Begin Patch
*** Update File: src/host.ts
@@
 import type { Job } from "./types";
+import { finish } from "./finish";
*** End Patch
PATCH
```

To add a function or a test beside another one, do not name the other one: the new one is not in it.
Write a bare `@@` and the lines around the place, or name what holds both, such as the class or the
title of the `describe`:

```sh
tsparse --apply-patch - <<'PATCH'
*** Begin Patch
*** Update File: src/store.test.ts
@@
     store.claim("a");
   });
+
+  it("reads a claimed job", () => {
+    createStore({ limit: 0 }).read("a");
+  });
 });
*** End Patch
PATCH
```

A refused patch exits 1 and has written nothing. It lists all that is wrong, so correct the patch
and send all of it again:

- `ambiguous`: the lines stand in several places. Each is a row with the `@@` line that selects it.
- `not found`: the closest source follows, with line numbers, and `!` marks the lines that differ. Copy
  from there. With `already there` an earlier patch has made the change.
- `syntax error`: the place is in the new text.
- `path already exists`: `*** Add File:` never overwrites a file. Update it.

## Rename, move and delete

These print what will change, and write nothing until you apply the plan.

```sh
tsparse --edit-batch - --project tsconfig.json --plan rename.plan.json <<'JSON'
{"edits": [{"operation": "rename_symbol", "file": "src/host.ts", "name": "launchRun", "to": "startRun"}]}
JSON
tsparse --apply rename.plan.json
```

| Operation | Fields | What it does |
| --- | --- | --- |
| `rename_symbol` | `file`, `name`, `to` | changes every use in the project, `{@link}` and tests included; alone in its batch |
| `move_declaration` | `file`, `name`, `to` | moves it to the file `to`, which may be new, and changes every importer; give several entries to move several from one file to one other |
| `delete_declaration` | `file`, `name` | deletes it if nothing uses it, with the imports that led to it; other edits may stand in the same batch |
| `remove_reexport` | `file`, `name` | deletes the name from an `export { … } from`, and lets its importers import from the file that declares it |

`"at": "LINE:COLUMN"` in place of `name` selects by position, also a test or another statement
without a name.

- **A move** takes along the imports, comments and private helpers that the source needs. A helper
  that the old file also uses stays there and gets `export`. The old file keeps no re-export: ask for
  one with `"reexport": true`.
- **A deletion** that something still uses exits 1, changes nothing and lists the users. Decide about
  each. If it should stay, change it, with a `replace_text` in the same batch or with a patch before.
  If it should go too, add the entry in its row. Afterwards look at the rows `is now unused`, which
  served only what you deleted, and `is now used only in its own file`, which need no `export` now.
- **Act on the other rows** that follow the counts. A file that `has no declaration left` stays until you
  delete it, with the patch line in its row. `still names the old module` is a `vi.mock` or
  `jest.mock`, whose path is a string that no compiler checks. Change it with a patch.
- **`incomplete references`** exits 1: a use cannot be decided, so nothing is done. The gap names the
  place. Read it, and if it is no obstacle make the change with a patch.
- At most 50 files and 400 lines of diff are printed. Read the rest with `git diff` after `--apply`.
- `--apply` prepares the edit again. If a new use has come since, it writes nothing, and says how to
  prepare a new plan.
- A property, a method and a parameter cannot be renamed so. `--references` lists their uses.

## Check before you finish

After your ordinary edit tool, or patches without `--project`:

```sh
tsparse --check --project tsconfig.json
```

```text
src/host.ts:6:22 unresolved_name Job; exported by src/types.ts:6:18; 5 places
src/index.ts:1:20 not_exported launchRun from "./host"
checked 1 changed file and 2 importers: 2 problems
```

- It checks the files that git reports as changed, and those that import from them. Name files to
  check others.
- `not judged` in the last line, with exit 1: a missing module may declare the name.

Neither this nor an edit checks types: a wrong argument or a missing member passes. Run the type
checker of the project, or its tests, before you finish.

## Edits by name, from JSON

A patch does the same with less to write. These are for a program that makes edits, or for a new body
that would repeat a long old one. Name the `file` in each edit and leave `--project` out: the answer
then takes milliseconds.

```sh
tsparse --edit-batch - --plan edits.plan.json <<'JSON'
{"edits": [
  {"operation": "replace_text", "file": "src/store.ts", "name": "Cache.read", "old": "id + this.size", "new": "`${id}:${this.size}`"},
  {"operation": "replace_body", "file": "src/host.ts", "name": "checkRun", "fragment": "{\n  return launchRun(id);\n}"}
]}
JSON
tsparse --apply edits.plan.json
```

All edits are selected in the files as they are now, so an earlier one does not move a later one.
One that fails stops all, and two that overlap conflict. `fragment` holds the new text, or `from` names a
file that does.

| Operation | Text |
| --- | --- |
| `replace_text` | `old`, which stands exactly once in the declaration, and `new` |
| `replace_body` | the whole new body, `{ … }`, or for an arrow function also an expression; `({ ok: true })` for an object |
| `replace_declaration` | the whole statement, of the same kind and name; write `export` again, or it is gone. A method is no statement: replace its body |
| `insert_after` | whole statements, which go after the selected one. `at` selects an `import`, an `it(...)` or an `expect(...)`; `--test-outline FILE` lists the tests |
| `insert_member`, `replace_member` | one property of an interface, a type or an object, such as `lane?: string` or `lane: z.string()` |
| `delete_member` | the key alone, such as `lane` |
| `add_import`, `remove_import` | one named import, without `name` or `at`; module, alias and `type` must match exactly |

`--replace-body` and `--insert-after` do one such edit without JSON:

```sh
tsparse --insert-after --at src/store.test.ts:8:3 --from - --plan test.plan.json <<'TS'
it("reads a job", () => {
  createStore({ limit: 1 }).read("a");
});
TS
```

## Plans and failures

- `--plan` and `-o` write new files only. Take a new name, or delete the old plan.
- `--plan` with `--apply-patch` saves the patch and writes nothing else.
- If a file changed since the plan was made, `--apply` writes nothing and exits 1. Prepare the plan
  again. The same holds for a plan from another version of `tsparse`.
- `--limit all` prints all of a cut preview.

| Effect of a write | Files |
| --- | --- |
| `applied`, `no change` | written, or already so |
| `unchanged` | not touched; the message says why |
| `rolled_back` | a write failed, and all files are as before |
| `recovery_required` | a file could not be restored; the message names it, so repair it first |

A replaced file keeps its permission bits, not its extended attributes, ACLs or owner. A file with
another hard link is refused.
