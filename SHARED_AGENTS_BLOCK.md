## Reading and editing TypeScript

Use `tsparse` to read, search and edit TypeScript and TSX, before you read whole files or
ranges of lines. It finds declarations by name and follows imports. Use text search for
comments, strings, prose, configuration, other languages and names of files.

```sh
set -o pipefail
tsparse --show src/store.ts src/host.ts                             # what each file declares
tsparse --show src/store.ts:createStore,Cache.read src/host.ts:9    # by name, or around a line
rg -n 'claim' src | tsparse --show -                                # the code around the hits
tsparse --outline src --match 'claim|launch'                        # find declarations in a directory
tsparse --test-outline src/store.test.ts                            # the tests of a file
tsparse --references --project tsconfig.json src/store.ts:createStore --no-tests  # who uses it
tsparse --references --summary --project tsconfig.json src/store.ts # is each of its exports used?
tsparse --check --project tsconfig.json                             # after an edit: do all names resolve?
tsparse --apply-patch change.patch --project tsconfig.json          # edit: a patch for all files, checked whole
```

- Ask for everything you already know you need in one call.
- Exit 1 means that the answer is not complete. Read what it printed before you retry: it often
  has what the retry would show.
- Load the `tsparse` skill before your first read in a task, with your skill tool, or in Command
  Center with `cctl skill read tsparse/tsparse`. It is short, and names a reference for uses,
  types, value flow, editing and failures.
- `tsparse --help` lists every operation, and `tsparse --OP --help` explains one.
- To rename, move or delete a declaration, use `--edit-batch` as the skill says: it changes every
  importer, and refuses rather than leave a use behind.
- `--check` and `--apply-patch` with `--project` find a forgotten import or a missing export in
  seconds, and check no types. Run the type checker of the project before you finish.

Do not work around a problem with `tsparse` silently. In your final response, report any bug,
misleading message, stale or wrong result, or missing capability that made you fall back to text
search or raw file reads. Include the exact command, its output, and what you needed instead.
