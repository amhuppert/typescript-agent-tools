# typescript-parser

A Rust library and `tsparse` CLI for parsing TypeScript and TSX into a TypeScript compiler API shaped JSON AST. The scanner uses **nom 8**. Syntax nodes live in a borrowing arena; JSON output uses an iterative writer so long operator chains do not require a recursive serialization stack. The package has `publish = false`.

The parser targets TypeScript 7, including TSX, deferred imports, import attributes, and explicit resource management. All 14,935 cases in the upstream conformance/compiler corpus pass the native syntax comparison. Eligible syntax trees also match the compiler API projection, including positions, context flags, and scanner hints. See [validation results](docs/validation.md). JSON contains syntax fields and compiler node positions; compiler caches, binding data, JSDoc trees, and comment directives are omitted.

## Build and run

Rust 1.85 or newer is required. The crate builds and runs on macOS and Linux only; any other target fails to compile. Dependencies are included in `vendor/` and selected by `.cargo/config.toml`, so this checkout builds without accessing crates.io:

```sh
set -o pipefail  # so that a pipe fails when a command in it does
cargo build --offline --release
./target/release/tsparse --pretty example.ts
printf 'const answer: number = 42;' | ./target/release/tsparse
./target/release/tsparse --tsx component.tsx -o component.ast.json
./target/release/tsparse --check example.ts
```

Run Cargo from this repository so its dependency overrides apply. If your usual Cargo home is read-only, set `CARGO_HOME="$PWD/.cache/cargo"` before building. Nothing is published or installed globally.

The CLI reads UTF-8 from one input file or stdin (`-`, or no file); a `.tsx` or `.jsx` filename enables JSX. Diagnostics use one-based lines and UTF-16 columns. The [CLI reference](docs/cli-reference.md) gives every operation's flags, examples, and exit codes ([parse mode](docs/cli-reference.md#parse), [exit codes](docs/cli-reference.md#exit-codes)); it is generated from the registry that `tsparse --help` and `tsparse --OP --help` print. The [skill](plugins/tsparse/skills/tsparse/SKILL.md) says which operation answers a task and the command to start with, for people as well as agents.

## Agent plugin

The `tsparse` skill ships as a Claude Code plugin from this repository's marketplace. It teaches agents to use the CLI above, which must be on their `PATH`. The skill is one page of at most 8 KB, with a reference for each kind of task beside it ([what each page owns](docs/agent-guide.md)):

```sh
/plugin install tsparse --marketplace amhuppert/typescript-agent-tools
```

For Codex, add the repository's marketplace and install the same plugin from it:

```sh
codex plugin marketplace add amhuppert/typescript-agent-tools
codex plugin add tsparse@typescript-agent-tools
```

In a repository whose agents should use it, copy [`SHARED_AGENTS_BLOCK.md`](SHARED_AGENTS_BLOCK.md) into its `AGENTS.md`. The block is at most 3 KB and names the first commands and the skill.

The Codex package in `plugins/codex/tsparse` is generated from `plugins/tsparse` by [`skill-sync`](scripts/hooks/pre-commit) in a pre-commit hook; run `scripts/hooks/install.sh` once per clone to enable it.

## Find references

`tsparse --references` loads one `tsconfig.json` project and groups the declarations and occurrences of a symbol, following import and export aliases and keeping shadowed bindings separate:

```sh
./target/release/tsparse --references --project ./tsconfig.json --at 12:8 src/app.ts
./target/release/tsparse --references --project ./tsconfig.json --name run --pretty
```

The answer is text: a header with the selection, its counts and coverage, any coverage
gaps, one line for each cause, then
each group with its declarations and its occurrences by file; `--json` writes the
result document instead. A name or position that selects nothing exits 1 and says
what to search, never that there are no uses. The
[CLI reference](docs/cli-reference.md#references) lists its flags and filters.

A project whose nearest installed `typescript` package is a 5.x release has
its configuration read and its modules resolved, `baseUrl` included, with
TypeScript 5.6.3's rules, the TypeScript 5.6 dialect; every other project is
read as TypeScript 7.0.2 reads it, which also decides every answer ([compiler selection](docs/references.md#compiler-selection)).
`tsparse --doctor --project ./tsconfig.json` names the compiler and dialect.
Add `--load` to check the project through its service, starting it if needed.
A missing import can leave known definitions usable while hiding callers.
The [load report](docs/references.md#checking-a-project-load) shows where the dependency path breaks.
Definitions and construction queries use that same program. File-only test
outlines and statement selection also accept JavaScript. `--apply-patch` changes
any text file; every other edit remains TypeScript-only.

Project queries (references, definitions, types, construction sites, value flow,
and outline and show with `--project`)
automatically start a local service and reuse its snapshot across CLI
invocations. Every query checks the captured inputs; changed sources,
configuration, or resolution inputs trigger a full rebuild. A failed refresh
reports its error. A source, configuration, or package manifest that is not a
regular file, such as a pipe, is refused with `PATH: not a regular file`
rather than read. Services stop after ten idle minutes. `--direct` answers in
the CLI process instead, with the same output. The agent guide's
[cost model](docs/agent-guide.md#cost-model) gives what a load, a warm query
(most of it that check), a member search, and the first query after an edit
cost on Command Center, from the latest measurements.

```sh
./target/release/tsparse --references-status --project ./tsconfig.json
./target/release/tsparse --doctor --project ./tsconfig.json
./target/release/tsparse --references-stop --project ./tsconfig.json
./target/release/tsparse --references --direct --project ./tsconfig.json --name run
```

`--references-status`, `--references-stop` (which prints `stopped: pid N`, or
`no service: CONFIG`), and `--references-serve` administer the project service,
which answers every project query, not only references. Use
`--references-serve --project CONFIG` for a foreground service managed by a
supervisor. `TSPARSE_SERVICE_DIR` selects a private runtime directory (by
default `$TMPDIR/tsparse-UID` when `TMPDIR` is absolute and short enough for
socket paths, else `/tmp/tsparse-UID`), and
`TSPARSE_SERVICE_IDLE_SECS` sets its positive idle timeout in seconds. The [service design](docs/reference-service-design.md)
describes freshness, process ownership, and the current full-rebuild limitation.

The library exposes immutable snapshots through `typescript_parser::project::Project`
and refreshable generations through `ProjectSession`; reference queries and results are in
`typescript_parser::references`. Program inputs, their order, and their provenance follow
TypeScript 7.0.2's program; on the unchanged Command Center configuration all 7,639 inputs agree
with `tsc --listFilesOnly` ([validation](docs/validation.md#command-center-checkpoint)). Standard
libraries follow `target`, `lib`, `noLib`, `libReplacement`, and `/// <reference lib>` from the
TypeScript 7.0.2 declarations vendored in [`vendor/typescript-7.0.2-lib`](vendor/README.md), or,
for a project whose installed compiler is TypeScript 5, from that compiler's own `lib` directory
by TypeScript 5.6.3's rules ([compiler selection](docs/references.md#compiler-selection)): their
declarations join groups, but library files are never searched. JSON modules are program inputs
under `resolveJsonModule`, read with the grammar `tsconfig.json` shares. Member references
use resolved semantic identities; positions inside JSON are not selectable. Module
augmentations merge as TypeScript's checker merges them, so TipTap's augmented `Commands` is one
group with its 78 declarations. Project references are not followed. See
[find references](docs/references.md) for the result format, binding model, and
compatibility limits, and the [CLI reference](docs/cli-reference.md#references) for exit codes.

## Inspect types and member references

```sh
./target/release/tsparse --type --project tsconfig.json --name RunHost --expand
./target/release/tsparse --type --project tsconfig.json --at src/runs/host.ts:42:10 --expand --depth 3
./target/release/tsparse --references --project tsconfig.json --name RunHost.observe --calls --no-tests
./target/release/tsparse --references --project tsconfig.json Job.state --writes
```

Type queries report a summary and, with `--expand`, a row for each member with its
position and type, or with `--depth` too a bounded graph.
`--name` or a declaration anchor asks for the declaration's type. At a use,
`--at` follows TypeScript's control-flow narrowing. Member searches
(`--references`) and object literal searches (`--constructs`) use the same
narrowing for receivers and contextual types. Member references match
resolved receiver and member identities. Bare reference names
keep their lexical search and disclose matching members that were not searched;
one that a single member has alone searches that member.
Partial results exit 1. Check the reported gaps or issues before ruling
out a match. See the
[type and member query guide](docs/types.md) for selection, limits, and failures.

Read-only CLI queries default to an 8192 MiB process-memory threshold and a
120-second deadline. Set positive `TSPARSE_MAX_MEMORY_MB` and
`TSPARSE_QUERY_TIMEOUT_MS` values to change them; a running service keeps the
values it started with, which `--doctor --project CONFIG` reports, so stop it
first. A limit failure discards that process and its cache, and the next service
request restarts it. Memory is sampled and may overshoot. Edit application is
outside the watchdog, and the Rust library does not terminate its caller.

## Trace possible runtime values

For a small example, use `{"compilerOptions":{"strict":true},"files":["app.ts"]}`
in `tsconfig.json` and this module in `app.ts`.

```ts
function label(id: string | number) {
  if (typeof id === "string") return id;
  return "guest";
}
const nameTag = label("Ada");
export {};
```

```sh
./target/release/tsparse --type --project tsconfig.json --at app.ts:2:38 --direct
./target/release/tsparse --value-flow --project tsconfig.json --at app.ts:5:7 --sources --direct
```

The first query reports `string` for the guarded use of `id`. The second
traces `nameTag` back to both `"Ada"` and `"guest"`. Value flow combines
branches, so even a `complete` answer can include a path this call never
takes. Use `--sinks` instead of `--sources` to follow values to destinations.

- `complete` (exit 0) means no unknown was reached within the searched
  project and [model assumptions](docs/flow-design.md#examined-universe).
  It assumes unmodified built-ins, source semantics and a closed project.
  For example, an export called inside the project can have outside callers
  the query never sees.
  Implicit `undefined` is omitted, and computed accessors can be missed.
- `partial` (exit 1) still gives paths. Inspect the located unknowns
  (`coverage.unknowns` in JSON) before drawing conclusions from a missing
  result.
- During analysis each slot keeps the first 256 distinct value origins.
  Unknown markers don't count. Passing the same object to a parameter 257
  times counts once, while 257 separate occurrences of the same literal
  can overflow it. Overflow adds `too_many_values` and can lose later flows.
- Display limits hide results, unknowns or path steps without changing
  counts, coverage or exit. `--limit all` shows the whole answer but
  cannot recover values lost to overflow.

Each request analyzes the whole searched project. On a 16 GiB machine
run one at a time across all services and allow for [cleanup after the
reply](ENVELOPE.md#capability-f-value-flow-exception-approved-2026-11-30).
To [compare call paths](docs/call-paths.md) across entry points, run
`tsparse --call-paths --project tsconfig.json checkWorkflow launchWorkflow --to compileBind2`.
Shared calls appear once alongside argument text, other branches and callers.
This uses the same whole-project analysis and resource budget as value flow.

See the [value-flow options](docs/cli-reference.md#value-flow).

## Navigate declarations

`tsparse --outline` lists the declarations of TypeScript files, one row each with its position,
kind, and signature under its qualified name, for reading or for a filter such as `rg`;
`tsparse --show` prints one declaration's exact source with its
original line numbers:

```sh
set -o pipefail  # so that a pipe fails when a command in it does
./target/release/tsparse --outline src/runs/host.ts
./target/release/tsparse --outline src/runs/host.ts src/runs/lease.ts --match 'lease|expir'
./target/release/tsparse --outline --depth all --json src/runs/host.ts
./target/release/tsparse --show --name createRunHost.startEligible src/runs/host.ts
./target/release/tsparse --show --at 42:10 src/runs/host.ts
rg -n 'createRunHost' src | ./target/release/tsparse --show -
./target/release/tsparse --outline --project ./tsconfig.json src/runs/host.ts
./target/release/tsparse --show --project ./tsconfig.json --name createRunHost.startEligible
```

For [selected lines](docs/navigation.md#selected-lines) in a large declaration,
add `--lines 1-3,8,20-25 --match 'deadline|timeout' --context 2 --compact` to a show
request. Each span keeps its file coordinates. `--all` leaves nothing out of an
outline or a declaration, and `--literal-limit all` expands only the long literals
of an outline.

To compare several declarations, use [`tsparse --show-batch reads.json`](docs/navigation.md#batch-reads)
or pass the request on stdin. The command reads each named file once without a project.
It keeps excerpts and diagnostics in order and exits nonzero if any selection fails.

```sh
./target/release/tsparse --show-batch - <<'JSON'
{"selections":[{"file":"src/runs/host.ts","name":"createRunHost.startEligible"},{"at":"src/main.ts:42:10"}]}
JSON
```

Narrow a name read with `--kind function`, `--top-level` or both.
`--test-outline FILE` lists tests as `LINE:COLUMN call name`. To find a test
after its lines move, copy its `test_path` array from `--test-outline --json FILE`
into `--show --test-path JSON FILE` or a read batch.
Valid position misses and ambiguities offer exact retries when available.

Entries are syntax sites: overloads, merged interfaces, and same-named locals stay
separate, so an ambiguous name lists every candidate's `FILE:LINE:COLUMN` and qualified
selector and exits 1, and `--show --at FILE:LINE:COLUMN` with that location selects one.
`--name a.b` qualifies by the names of containing declarations. As in TypeScript's
workspace symbols, an import or export specifier has a name only where it renames, and a
default import never does, so a name selects
the declaration, not the files that import it. The outline shows two levels unless `--depth`
says otherwise, with one row per import declaration. Long answers are cut for display (200
outline rows or reference occurrences, 400 lines of a declaration or of a preview's diff
per file, 50 candidates) unless `--limit N|all` or `-o` says otherwise, and a cut's last line, or for an
outline a notice on stderr, names the command that shows the rest ([display limits](docs/navigation.md#display-limits));
`--json` returns one document for every outcome, including errors. Without `--project`,
navigation reads only the named file and parses with the deep budget that project loading
uses. With `--project`, it answers over the files reference queries search, from the same
service and snapshot as references (or in the CLI process with `--direct`); `--show --name`
then needs no file, and JSON names files relative to the configuration's directory, as
reference results do. The library exposes the same operations as
`typescript_parser::navigation`, and over a project's searched files as `Project::outline`
and `Project::show` (also through `ProjectSession::execute`, which refreshes first). See
[navigation](docs/navigation.md) for the catalog rules, output formats and channels, and
differences from TypeScript's document symbols; every searched file of Command Center matches
TypeScript's document symbols apart from those documented differences.

## Edit declarations

`tsparse --apply-patch` applies a patch in the format of Codex's `apply_patch`. It checks
every change, then writes all files or none. `@@` also takes the name of a declaration,
and `--project` reports names and imports that no longer resolve:

```sh
./target/release/tsparse --apply-patch change.patch --project ./tsconfig.json
```

`tsparse --replace-body` replaces the complete body of a selected function, method,
constructor, accessor, or arrow function, and `tsparse --insert-after` inserts statements
after the statement a selected declaration designates. Edits use unfiltered names or positions, in one file
or, with `--project`, over the project's searched files:

```sh
./target/release/tsparse --replace-body --name createRunHost.startEligible --from body.ts src/runs/host.ts
./target/release/tsparse --insert-after --project ./tsconfig.json --name projectRunHalts \
  --from helpers.ts --plan change.plan.json
./target/release/tsparse --edit-batch edits.json --project ./tsconfig.json --plan change.plan.json
./target/release/tsparse --apply change.plan.json
```

Use `--edit-batch` to change named imports, edit properties on an object or
type, or replace a declaration including its signature. With `--project` it also
renames a symbol, moves declarations to another file, deletes them, and removes
re-exports. It changes every use, or refuses and names what prevents it. TSParse
binds the proposed project to verify the result before offering a plan.

A preview prints the selected sites and a unified diff. `--plan` saves the
prepared batch. `--apply` checks the original bytes and identity of every
target before writing and attempts to restore earlier replacements if a
later write fails. Edits preserve syntax outside the selected regions,
comment directives and JSDoc attachments. Run the project typecheck to
check compatibility. The library exposes the same
operations as `typescript_parser::editing`. See [editing](docs/editing.md) for the sites each
operation supports, layout, plans, and the filesystem effects of applying, and the
[CLI reference](docs/cli-reference.md#apply) for exit codes.

## Library

```rust
use typescript_parser::{parse, Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = "const answer: number = 42;";
    let ast = parse(source)?;
    assert_eq!(ast.root().kind, "SourceFile");

    if let Some(Value::Nodes(statements)) = ast.root().field("statements") {
        for &statement in statements {
            println!("{}: {}", ast.node(statement).kind, ast.text(statement));
        }
    }
    ast.write_json(std::io::stdout().lock(), true)?;
    Ok(())
}
```

`parse_with_options` accepts `ParseOptions { jsx, file_name, max_depth }`; `ParseOptions::for_file(name)` derives them as TypeScript does, with JSX for a `.tsx` or `.jsx` extension in any case. Declaration filenames `.d.ts`, `.d.mts`, `.d.cts`, and arbitrary extensions such as `.d.css.ts`, matched exactly, set the compiler's ambient context. The recursive grammar budget defaults to 256. It counts grammar entries and scoped context callbacks rather than AST levels, including entries made while trying an interpretation that is later discarded, so an input whose final tree would fit can still be rejected. A `<` after an expression is tried as type arguments only when enough `>` tokens remain to close every list the attempt would open, so long flat lists of comparisons such as `f(x < 0, x < 1, …)` stay shallow; one statement that holds dozens of `<` comparisons and as many later `>` tokens can still exceed it, because TypeScript's own attempt nests that deep. Exceeding the budget anywhere returns the `Maximum syntax nesting depth exceeded` diagnostic; the parser never substitutes another interpretation that fits. Raising the budget requires a correspondingly larger stack: `ParseOptions::DEEP_MAX_DEPTH` (1024) is measured to fit a thread of `DEEP_PARSE_STACK_BYTES` (256 MiB), as find references uses for generated declaration files. Parsing requires complete input and returns the first error; there is no recovery tree or type checking.

`Ast` borrows its input; keep the source alive while using it. The arena is immutable: use `source()`, `nodes()`, `root_id()`, `root()`, and `node(id)` to inspect it. Children are `NodeId` links in `Value::Node` or `Value::Nodes` and belong to their originating arena. Rust node kinds are names such as `BinaryExpression`; JSON kinds are numeric `SyntaxKind` values. [The JSON contract](docs/ast-json.md) explains positions, fields, and serialization.

## Syntax coverage

- JavaScript statements, control flow, labels, automatic semicolon insertion, functions, generators, async functions, arrows, classes, private names, decorators, accessors, and static blocks.
- Expressions, operators, optional chains, generic calls and instantiation expressions, assertions, `as`, `satisfies`, regex literals, templates, destructuring, spread, and dynamic imports.
- Type annotations, interfaces, aliases, unions, intersections, conditional and mapped types, `infer`, type queries, indexed access, tuples, template literal types, predicates, function and constructor types, and generic constraints/defaults/variance.
- Enums, namespaces, ambient modules and global augmentation, imports and exports, type-only and deferred imports, `with` attributes, import types, `using`, and `await using`.
- JSX elements and fragments, generic tags, namespaced names, attributes, spread, embedded expressions, and text scanning.

TypeScript 7 uses the TypeScript 6 syntax baseline, with changes such as `namespace` for unquoted namespaces and `with` for import attributes. It still parses an unquoted `module` declaration as a namespace, but its checker reports TS1540 there: `--check` rejects it, and project loading reports it where TypeScript checks the file. The parser rejects the removed `assert` import attributes and legacy standalone `?` and `function(...)` JSDoc type spellings. Identifier classification is checked across every Unicode code point against the native compiler. See Microsoft's [TypeScript 7 announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/) and [native compiler repository](https://github.com/microsoft/typescript-go).

## Verification

```sh
cargo test --offline
cargo clippy --offline --all-targets --no-deps -- -D warnings
cargo bench --offline --bench parse
cargo bench --offline --bench parse -- --corpus /path/to/sources
cargo bench --offline --bench memory -- /path/to/sources
node tools/robustness-corpus.mjs

# Supply your installed compiler paths; these tools do not download anything.
TYPE_SCRIPT_API=/path/to/typescript/lib/typescript.js \
  node tools/conformance.mjs --positions --flags --scanner-hints
TYPE_SCRIPT_API=/path/to/typescript/lib/typescript.js \
  node --test tools/*.test.mjs
TYPE_SCRIPT_API=/path/to/typescript/lib/typescript.js \
  node tools/generate-compiler-schema.mjs --check
TYPE_SCRIPT_NATIVE=/path/to/typescript-7/tsc \
  node tools/native-conformance.mjs
node tools/declaration-corpus.mjs /path/to/typescript-7/lib
TYPE_SCRIPT_API=/path/to/typescript/lib/typescript.js \
  node tools/grammar-corpus.mjs --positions --flags --scanner-hints
TYPE_SCRIPT_API=/path/to/typescript/lib/typescript.js \
  node tools/source-corpus.mjs --positions --flags --scanner-hints /path/to/sources
TYPE_SCRIPT_API=/path/to/typescript/lib/typescript.js \
  node tools/upstream-corpus.mjs /path/to/typescript-checkout --positions --flags --scanner-hints
TYPE_SCRIPT_API=/path/to/typescript/lib/typescript.js \
  TYPE_SCRIPT_NATIVE=/path/to/typescript-7/tsc \
  node tools/upstream-native-corpus.mjs /path/to/typescript-checkout
# Editing flows on a disposable copy of a project; they change its files.
TSPARSE=$PWD/target/release/tsparse TYPE_SCRIPT_NATIVE=/path/to/typescript-7/tsc \
  node tools/editing-flows.mjs /path/to/copy/tsconfig.json scenario.json
```

Find references is checked against TypeScript 7.0.2's language service, its semantic oracle, and benchmarked separately:

```sh
export TYPE_SCRIPT_SEMANTIC_API=/path/to/typescript-7.0.2/package
export TYPE_SCRIPT_NATIVE=/path/to/typescript-<platform>-7.0.2/package/lib/tsc
cargo build --offline --example reference_batch
node tools/semantic-conformance.mjs markers               # fixtures/references markers
node tools/semantic-conformance.mjs compare [PATH ...]    # positions, names, and roles
node tools/reference-combinations.mjs --count=400 --out=.cache/reference-combinations
node tools/semantic-conformance.mjs compare .cache/reference-combinations/*
cargo bench --offline --bench references [-- path/to/tsconfig.json]
```

Navigation is checked against TypeScript 7.0.2's document symbols, read from its language server:

```sh
export TYPE_SCRIPT_NATIVE=/path/to/typescript-<platform>-7.0.2/package/lib/tsc
export TYPE_SCRIPT_API=/path/to/typescript-6.0.3/package/lib/typescript.js
node --test tools/navigation-oracle.test.mjs tools/navigation-conformance.test.mjs
cargo build --offline
node tools/navigation-conformance.mjs fixtures/navigation [PATH ...]
```

A real project's program inputs are compared with the compiler's in two steps (see [validation](docs/validation.md#command-center-checkpoint)):

```sh
TSPARSE_PROGRAM_CONFIG=/abs/app/tsconfig.json TSPARSE_PROGRAM_LISTING=/abs/listing.json \
  cargo test --offline --release --lib -- --ignored --exact project::program::tests::list_configured_program
node tools/program-inputs.mjs /abs/listing.json /abs/app/tsconfig.json
```

`scripts/validate/semantic-full.sh` runs the build, `markers`, fixture `compare`, and the `fixtures/navigation` comparison as the `semantic` validation command, finding the compilers in the canonical checkout's `.cache/compiler-oracles` when the variables are unset; see [validation](docs/validation.md#reference-semantics).

`scripts/validate/harness-test-full.sh` runs the Node tests as the `harness-test` validation command. It fills unset compiler variables from the same cache and prints one line with the total, executed, passed, and skipped counts. `scripts/validate/harness-test-changed.sh` runs only the existing `tools/*.test.mjs` files it is given and exits 2 for any other path. With `HARNESS_REQUIRE_COMPILERS=1`, a missing compiler or any skipped test fails the run; see [validation](docs/validation.md#harness-tests).

The API oracle must be TypeScript 6.0.3; the recorded native syntax baseline is TypeScript 7.0.2. Native runners verify a working TypeScript 7 executable and record its version. Optional `TSPARSE` selects another built CLI. The authored fixture, declaration, grammar, and source runners default to `target/debug/tsparse`; upstream and robustness runners default to `target/release/tsparse`. Differential failures and reports are written under ignored `.cache/`. Every Rust parser runner treats only exit 1 as a syntax rejection; usage/I/O errors, launch errors, crashes, and timeouts fail validation. The process tests include invalid fixtures run through failing executables.

API runners share the TypeScript 6-to-7 syntax eligibility and diagnostic rules and one source comparison, which reports facts; each runner decides what they mean. Source and upstream runners count syntax removed in TypeScript 7 separately; eligible invalid inputs are checked for rejection. Authored positive fixtures must be eligible and valid. Corpus paths must select at least one comparison, and explicit `--limit` values must be positive integers. Missing upstream corpus layouts, empty selections, and failed oracle setup return a nonzero status.

MIT license. Third-party dependencies retain their own licenses; see [vendor provenance](vendor/README.md).
