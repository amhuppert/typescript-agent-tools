# Capability F V1 evidence

Implemented and validated on its final bytes, uncommitted, above
`1d203535f29620e7c2c131ac127fafcad05e519f`; accepted in blocking review round 4. The first
blocking review found three false-complete answers, fixed with final-outcome
RED/GREEN ([review round 1](#review-round-1-blocking-findings)). The second
review confirmed those fixes and found one surface inaccuracy, now corrected
([review round 2](#review-round-2-blocking-finding)). The third review
confirmed that, and found that the JSON `selection` echo used absolute paths.
That is fixed with final-outcome RED/GREEN
([review round 3](#review-round-3-blocking-finding)). The fourth review passed
with no blocking findings ([owner acceptance](#review-round-4-and-owner-acceptance));
the [current validation](#current-validation-status) remains the final-byte proof.
The approved [2026-10-28 acceptance policy](flow-acceptance-policy.md) and
activated Alignment version 2 authorize this increment. Historical C-N1
failures remain unchanged. No performance measurement, commit, merge or release
is part of V1. C-N1 and Capability F remain incomplete.

The first V1 run (`run-7cd7b85d-c936-43f5-9b8a-059a35164620`) was cancelled by
its owner after a server restart and a provider HTTP 429 interrupted it. That
was not a code rejection; it had no accepted candidate or review round. Its
chronological receipts below remain as recorded. The continuation's own
receipts are under `.cc/temp/value-flow-v1-continuation/`.

## Review round 4 and owner acceptance

The continuation run `run-8c2c6113-b0de-40c0-8aa6-be8aab391b5e`
accepted candidate 4 at `2026-10-28T17:56:06.290Z`. Independent blocking
Opus 5.5 xhigh review passed with no findings; engine format and lint passed.
Its receipt is
`snapshot:git:65ebd57751ad8d3919fce45ce34f9b03b2bd4c6a:65ebd57751ad8d3919fce45ce34f9b03b2bd4c6a:1d203535f29620e7c2c131ac127fafcad05e519f`.
The reviewer verified the final manifest against 728 Rust files and 12 other
files, with no mismatches, and checked the RED/GREEN and final gate receipts
listed below. The full Rust gate's three macOS file-name skips remain skips.

The owner extracted the certification, acceptance receipt and advisory
dispositions into `.cc/temp/value-flow-v1-owner-acceptance.json`, retaining
the full source audit and its hash. The saved implementer result predates the
fourth review, so its “review pending” statement is superseded by this receipt.
This owner status update follows acceptance; it changes no product or test
bytes and claims no fresh tests or review of the status prose.

V1 is accepted within its bounded contract. V2 owns dynamic soundness checks;
V3–V5 own semantic breadth and envelope narrowing, V6 call/return pairing,
V7 measured resource budgets, and V8 display caps and remaining refresh proof.
The recorded V5 global-script entry-point gap and the other advisory follow-ups
remain assigned to their existing owners. C-N1, gate D and Capability F remain
incomplete. Nothing was committed, merged or released.

## Implemented scope

The public `value_flow` module and `Project::{value_flow,value_flow_unless}`
answer both directions, also through `ProjectRequest::ValueFlow` and the
existing service query action. The CLI registers `--value-flow`, exactly one
of `--sources`/`--sinks`, and optional `--returns` for ordinary functions.
There is no new protocol or V1 display cap.

The slice covers lexical initializers and reassignment, live aliases, ordinary
function objects, direct argument/parameter/return transfers, erased wrappers,
logical/conditional alternatives and computed-origin controls. It excludes
implicit undefined, declares `closed_project`, and distinguishes uncalled
exports' external parameters/escaping returns, including an anonymous
`export default function`. Declaration files and `declare` declarations are
external values. `--returns` addresses the selected function declaration's own
return slot, refuses variables, parameters and setters, and makes deferred
callables located unknowns. Call inclusion is sound for
the two-caller identity fixture; cross-caller precision is not claimed.

The runtime syntax match is closed: known identity/computation/structural
forms have explicit rows; types and erased forms use existing syntax owners;
the remaining runtime row introduces a located unknown. Potential writes and
callbacks from deferred forms affect the whole searched universe in V1,
including unused expressions. Plain object-field stores expose their values
and callbacks to terminal uncertainty. JSON modules remain explicit deferred
uncertainty and are not sent to the TypeScript parser. This deliberately broad
boundary is sound but coarse. Every examined slot may receive an effect's value
and reach it, so every examined callee may hold an unknown value and every call
is also an `external_code` unknown. One deferred site anywhere in the searched
universe therefore makes every answer partial and lists every deferred site
and call; the listed results remain the modeled relationships. Narrowing it
soundly means classifying each deferred family's operand escapes, binding
writes, function-like entries and dynamic-scope forms. That is V3–V5 work, not
a V1 refinement. A property-access name, such as `p` in `sink.p`, also reports
an `external_code` identifier unknown beside its deferred access. That
attribution is imprecise but never removes uncertainty; V3 owns property
access.

Selection reuses Source and the declaration catalog, lexical identities for
variables and raw native binder identities for member candidates. The final
answers cover absent and ambiguous candidates, getter/setter deduplication,
exact type-only refusals, non-callable `--returns`, and deferred member roots.
Shared delivery handles JSON/text, stdout/stderr, exit 0/1/2, and output files.
Both direct and service CLI paths are exercised, with isolated directories
and the existing Service drop cleanup. No application input is executed.

## Independent expectations and RED

The six files in `fixtures/value-flow/basics` were authored before the runtime
implementation. An independent read-only review approved the corrected
`expected.json` SHA-256
`a03aa1384d7cf1f90a2580e626a4c635212bd2b1bc4079d2adc7c21cf475173c`.
The review corrected a parameter selector from `identity.value` to
`main.ts:8:19`: parameters are excluded from the existing declaration catalog.
All other expected relationships were accepted. Sink lists are explicit
inclusion/exclusion constraints, not an exhaustive expected list.

Exact RED test/fixture bytes and SHA-256/timestamp manifest are saved under
`.cc/temp/value-flow-v1/red-bytes/`. Focused registered receipts:

- Library RED `vrun-3bd7871a-afbc-4db2-95e0-abc0e6d930a7`:
  six final-outcome failures, including expected relationships versus
  `Unselected(NotFound)` and exact Q4 candidates versus an empty selection.
  `.cc/temp/value-flow-v1/library-red-02.txt`.
- CLI RED `vrun-e3925a03-d90d-4a96-adbc-2643db745230`:
  three final-outcome failures after requests reached the minimal public
  scaffold. Both directions, file output and ambiguous selection were missing.
  `.cc/temp/value-flow-v1/cli-red.txt`.
- The first library attempt failed to compile registry scaffolding and is
  **not** RED evidence: `vrun-c072fa19-f2fe-4713-b420-ae1c74aa4bcf`.

A narrow TypeScript 7.0.2 emit probe compiled only the authored fixture with
`--project fixtures/value-flow/basics/tsconfig.json --outDir .cc/temp/value-flow-v1/emit`.
Its output confirms live ES imports/exports, erased `as`/non-null/`satisfies`
wrappers, erased parameter annotations, and explicit returns. The fixture uses
`noLib`, so the receipt reports missing global types while still emitting;
this is emit evidence, not a diagnostic-clean compiler gate. No emitted code
or project input was executed. Receipt and JavaScript remain in that temp
folder. V2 must run these same origin-tagged fixtures with its dynamic oracle;
V1 claims no dynamic soundness certification.

## Ownership and operating envelope

The existing local CLI and single-project service accept hostile source data
and serialize service requests. This increment retains the existing worker,
control/interruption, immutable Project snapshot and shared delivery owner.
It adds no persistence, protocol, crate or production compiler/runtime dependency.

Alternatives considered: solving directly over retained syntax would couple
runtime transfers to graph traversal and retain every file arena. Owned facts
and constraints let each file capture be released and keep selection, runtime
rules, storage, inclusion solving and witness search independent. These are
the reviewed Part V boundaries, applied using the Ousterhout design skill.

Existing owners inventoried: `Source::select`, `Project::declaration_name_sites`,
`syntax::is_in_ambient_or_type_node` (TypeScript `isInAmbientOrTypeNode`, now
also exposed as its `is_ambient` and `is_in_type_declaration` halves),
`syntax::is_part_of_type_node` and `is_expression_node`, the binder's
anonymous default-export anchor (`collect.rs` `default_keyword`),
`Bindings::index` lexical occurrence/symbol/alias groups, searched-file policy,
`syntax::{is_part_of_type_node,is_expression_node,function_flags,is_token}`,
source text positions, captured parent tables, exact property-name syntax,
`syntax::return_statements` (TypeScript `ForEachReturnStatement`),
`semantic::worker`, `ProjectRequest::operands`, and `cli::delivery`.
Runtime transfers cite ECMAScript semantics and pinned emit rather than
inventing checker rules. Unsupported effects use an explicit conservative
boundary; V5 owns narrowing it. No Evaluator participates in the value query.

The continuation kept every module boundary and changed two internals. The
graph owner holds the effect envelope as one implicit relation between its
effects and the slots the facts owner created, instead of one stored edge per
pair. The solver uses one FIFO worklist with difference propagation, as Part V's
algorithm specifies: an arriving origin dispatches the calls whose callee holds
it, and an arriving function escapes through edges into unknowns. Search
discovers the envelope at the first examined slot it visits. Facts now ask
`ForEachReturnStatement` which returns belong to a body, rather than walking
parents. Three parser-shape expectations are now `Internal` failures instead
of panics. The design's failure table already gives them that outcome through
the worker's panic conversion, but now the message says what failed.

## Review round 1: blocking findings

The first blocking review reproduced three false-complete answers on the built
binary. All three are fixed. One RED test per finding was saved before any
production change (`review-red-bytes/`, SHA-256 `b33773646b275852…`), and run
`vrun-c543b770-21ea-41b1-898c-51a91c81733a` failed exactly those three on
their final outcomes while the 16 existing cases passed:

- `an_anonymous_default_export_is_an_uncalled_export_unless_the_project_calls_it`:
  `received` and `req` in `export default function (req) {…}` were `Complete`
  instead of `Partial` with the "exported and not called inside the project"
  unknown. Its control imports and calls the default export and requires the
  closed-project `Complete` answer with the caller's literal.
- `declaration_file_bindings_are_external_values_not_examined_definitions`:
  bindings imported from a declaration file were `Complete` with no origins.
  They must be `Partial` with an `external_code` unknown at each access. A type
  in the same file keeps the exact type-only refusal.
- `returns_address_the_selected_callable_and_refuse_bindings_that_hold_functions`:
  `--returns` on the variable `chosen` returned `Complete` with only the default
  callback, although an external callback may return anything. The parameter
  selection behaved the same. Both must be `UnsupportedTarget`. The function
  declaration's own returns stay `Partial`. Methods, classes and async
  functions are located unknowns, and a setter is refused.

Fixes, each at its existing owner:

- The facts owner records an anonymous `export default function` as the
  module's default-export binding. ES module emit keeps the function object
  as that export. Its slot is the binder's symbol anchored at the `default`
  keyword, the symbol default imports resolve to; when nothing uses that
  symbol, it is a fresh slot. The slot is an export, so solve's existing
  uncalled-export rule classifies it.
- Erasure is now one decision, `facts::erasure`. It is built from TypeScript
  `isPartOfTypeNode`/`isExpressionNode`, type parameters, and both halves of
  `isInAmbientOrTypeNode`: the type-declaration families and
  `NodeFlags.Ambient`, which the parser sets for declaration files and
  `declare`. The facts walker uses it per node, inheriting the parent's
  classification. Selection uses `erasure_at` on the selected token. This
  replaces the walker's `declare`-modifier test and selection's hand-rolled
  Interface/TypeLiteral/TypeAlias/TypeQuery walk. Type syntax is refused for
  selection. Ambient syntax stays selectable as an external value; an unused
  ambient root is an `external_code` unknown.
- Selection classifies `--returns` from the selected declaration's own node, as
  the design's selection table specifies:
  - a function declaration addresses its own return slot; an overload
    signature addresses its symbol's implementation;
  - methods, getters, constructors and classes are deferred and become
    located unknowns, as are async or generator functions;
  - setters and every other selection are `UnsupportedTarget`.
  It no longer takes the returns of whatever functions a binding holds.

GREEN: library `vrun-2cc6bca6-2621-4bfd-b2fc-96a2f7ab9e3c` (19 passed,
0 skipped) and CLI `vrun-b556f4d6-23a6-4e75-a271-797e3fa3c224` (5 passed,
0 skipped). On the built binary, the reviewer's seven reproductions now give
`partial` (exit 1) or `UnsupportedTarget` (exit 1), as required
(`review-repro/`; authored inputs only, never executed).

Advice dispositions:

- Deferred callables under `--returns` now give located unknowns rather than
  a refusal.
- The text header names the root by its role (for example `parameter req`),
  as the design's text form does.
- The other items are deferred to their owners: earlier envelope narrowing or
  display caps (V3–V5, V8), concentrating envelope policy in one module (when
  V5 replaces it), global-script entry points (a design gap for V5), and
  per-node allocation cost (V7).

## Review round 2: blocking finding

The second review verified every round-1 fix on the reviewed bytes. Its one
blocking finding (ac-8) was that the guide, the skill and this evidence said
`--returns` reaches "a function expression or arrow selected with `--at`".
The shared Q4 selector, `Source::select`, forms declaration selections for
function declarations, classes, variables and similar declarations. It never
selects a `FunctionExpression` or `ArrowFunction`, so round 1's fallback that
searched for such a span could never match. On the built binary, every
position on an arrow or a function expression was "no runtime target" or
`UnsupportedTarget`. Each was an explicit exit 1, so nothing was unsound, but
the surfaces promised a selection agents could not make.

Fix, following the design's declaration-only selection table and keeping the
shared selector unchanged:

- The unreachable fallback and the unreachable `FunctionExpression` and
  `ArrowFunction` arms are deleted from `value_flow.rs`. `--returns` addresses
  function declarations (and overload implementations); the deferred and
  refused cases are unchanged.
- The guide, skill, `COMMANDS.md` and this evidence now say that function
  expressions and arrows are not selectable in V1. To see what one returns,
  agents select a call's value with `--at` on its closing parenthesis, or the
  binding that call initializes.

`function_expression_and_arrow_returns_are_traced_through_their_calls` pins
both statements. Every `--returns` request on a function expression or arrow
(its variable, its name, its `function` keyword, its parameter list and its
`=>`) is either no selection or `UnsupportedTarget`. Each call's closing
parenthesis answers `Complete` with exactly the returned literal (ECMA-262
EvaluateCall). It passed on its first run. It guards the corrected
documentation and is a passing baseline, not RED evidence: no product
behavior changed, and the defect was in the surfaces.

## Review round 3: blocking finding

The third review verified round 2 on the reviewed bytes. Its one blocking
finding (ac-6) was that the JSON `selection` echo named files absolutely, for
example `"at": {"file": "/private/…/app.ts"}`. In the same document, every
location was relative to the configuration's directory. The design's JSON
contract shows `"selection": {"at": {"file": "src/host.ts", …}}` with only
`project` absolute, and `--references` follows that rule. The cause:
`ValueFlowResult.selection` echoed the internal request after
`ProjectRequest::operands` had made its paths absolute, so it bypassed the
presentation owner. The defect dated from the first run and was missed in
earlier reviews.

RED: `selection_echo_and_output_files_follow_the_value_flow_contract` now
asserts `selection.at.file` for both `--at FILE:LINE:COLUMN` and the separate
FILE operand, and the whole echo of `--name first main.ts`, which names its
file. It also asserts `selection.file` of an unselected answer. Every
assertion runs through the service and `--direct` (byte-identical,
`Service::both`). Run `vrun-d36b9596-aacf-42c5-933b-35862c3cdbbd` failed that
case on its final outcome: the absolute
`/private/var/…/main.ts` where `main.ts` was expected. The other four CLI cases
passed. Exact bytes: `round3-red-bytes/` (SHA-256 `420031d1a6a24785…`).

Fix, at the existing owner: `project::references` already owns the echo form
(`selection` and `echoed_file`: the searched file relative to the
configuration's directory, with `/` separators). It now also provides
`type_selection` for the semantic queries' `TypeQuery`. `--constructs`'
private copy of that conversion now calls it, and both value-flow outcomes,
selected and unselected, echo through it. The guide states the rule.

GREEN: CLI `vrun-ddbe0809-dec1-426f-8c58-b2a9a24665ea` (5 passed, 0 skipped),
library `vrun-6b1d5d8a-60bb-4995-ad3d-0558d2245a72` (20 passed, 0 skipped), and
`--constructs` `vrun-2565417c-495c-434d-bc9e-5ba98a4599c0` (`tests/constructs.rs`
and `tests/constructs_cli.rs`, 0 skipped) after the owner move.

Outside V1, noted for its owner: the unselected answers of `--type` and
`--constructs` still echo `request.query` as given to the semantic layer,
which is absolute. Their selected and reference answers are relative. No V1
document depends on that, and it was not changed here.

## Current validation status

Review round 3, on the final bytes recorded by
`.cc/temp/value-flow-v1-continuation/round3-manifest-final.json`
(SHA-256 `c2d26eda8b517d912f354dfefeb7e7a191b782badcce97a3f0feb7d1857c372a`):

| Check | Run | Result |
| --- | --- | --- |
| CLI RED | `vrun-d36b9596-aacf-42c5-933b-35862c3cdbbd` | 4 passed; the selection-echo case failed on its final outcome |
| CLI GREEN | `vrun-ddbe0809-dec1-426f-8c58-b2a9a24665ea` | 5 passed, 0 skipped |
| Library | `vrun-6b1d5d8a-60bb-4995-ad3d-0558d2245a72` | 20 passed, 0 skipped |
| `--constructs` after the owner move | `vrun-2565417c-495c-434d-bc9e-5ba98a4599c0` | 2 files passed, 0 skipped |
| Format | `vrun-6c0a45dd-e3dd-40cd-8a97-44533bddb437`, then `vrun-ad25c863-21da-4283-a13e-75939513028a` | test layout edits applied, then passed |
| Lint | `vrun-c6935faf-07b8-4791-839f-9aa52418b1ba` | passed |
| Compatibility batch (the five named files) | `vrun-c6a7fd28-6f50-4eb4-8be6-ed91472cb7ab` | 5 files passed; 1 platform skip |
| Isolated full Rust gate | `vrun-ca54b134-019d-49bf-a50f-882e0b62ea9e` | all test executables passed; 3 platform skips |

Receipts: `round3-red.txt`, `round3-green-cli.txt`, `round3-library.txt`,
`round3-constructs.txt`, `round3-format*.txt`, `round3-lint.txt`,
`round3-compatibility.txt` and `round3-full-rust.txt`. The final manifest equals `round3-manifest-pre-batch.json`, which was taken after the format and lint passes, so all four checks bind to the same bytes. The skips are the macOS non-UTF-8 file-name cases named in the superseded tables below: platform skips, not certification of those cases.
The registry and generated reference are unchanged this round.

## Review round 2 validation (superseded)

Review round 2, on the final bytes recorded by
`.cc/temp/value-flow-v1-continuation/round2-manifest-final.json`
(SHA-256 `3b8d0fa27f32ea03347d15f99e5dc49e0bbe4ba3b6b45faf8cb05ade2d24f61d`):

| Check | Run | Result |
| --- | --- | --- |
| Library | `vrun-8fe2623e-444b-4aad-91bc-528660923644` | 20 passed, 0 skipped |
| CLI | `vrun-8a746fd9-bd80-41e7-852a-cb83f6e6a38c` | 5 passed, 0 skipped |
| Format | `vrun-fe986105-6c4a-4091-bd74-881118f97e64`, then `vrun-9d6a432f-08ed-43d3-9439-5450cebcecc1` | two layout edits applied, then passed |
| Lint | `vrun-4d4c440c-7881-4878-9389-e70652c4ad58` | passed |
| Compatibility batch (the five named files) | `vrun-592c3b6b-dec8-44e0-a74c-a67676669fee` | 5 files passed; 1 platform skip |
| Isolated full Rust gate | `vrun-2e5386d0-c867-4dd4-9f75-fd09232e3ad1` | all test executables passed; 3 platform skips |

Receipts: `round2-library.txt`, `round2-cli.txt`, `round2-format*.txt`,
`round2-lint.txt`, `round2-compatibility.txt` and `round2-full-rust.txt`.
The final manifest equals `round2-manifest-pre-batch.json`, which was taken after the format and lint passes, so all four checks bind to the same bytes. The skips are the macOS non-UTF-8 file-name cases named in the superseded tables below: platform skips, not certification of those cases. The registry and generated reference are unchanged this
round; they never made the corrected claim.

## Review round 1 validation (superseded)

Review round 1, on the final bytes recorded by
`.cc/temp/value-flow-v1-continuation/review-manifest-final.json`
(SHA-256 `d07765b269a2f2ce6990c578e656a443f26f5a78db8a43f556ef8190df47ebf6`):

| Check | Run | Result |
| --- | --- | --- |
| Library RED | `vrun-c543b770-21ea-41b1-898c-51a91c81733a` | 16 passed, 3 new cases failed on final outcomes |
| Library GREEN | `vrun-2cc6bca6-2621-4bfd-b2fc-96a2f7ab9e3c` | 19 passed, 0 skipped |
| CLI | `vrun-b556f4d6-23a6-4e75-a271-797e3fa3c224` | 5 passed, 0 skipped |
| Reference generator (direct Cargo exception) | `reference-generation-02.txt` | 1 passed, 6 filtered; wrote only `docs/cli-reference.md` (the `--returns` flag text changed) |
| Format | `vrun-3ae8743c-e265-477c-8c88-600189f2c5e4`, then `vrun-d634e40e-724b-4cce-a445-474ebbc64cd1` | four layout edits applied, then passed |
| Lint | `vrun-da889293-47a5-43e4-a620-66a42023150f` | passed |
| Compatibility batch (the five named files) | `vrun-da07b524-4873-4284-85fa-910b58dff110` | 5 files passed; 1 platform skip |
| Isolated full Rust gate | `vrun-8d84ec51-e728-4e8b-9bc2-f5f3e16ab28e` | all test executables passed; 3 platform skips |

Receipts are in the continuation folder (`review-red.txt`,
`review-green.txt`, `review-green-cli.txt`, `review-format*.txt`,
`review-lint.txt`, `review-compatibility.txt`, `review-full-rust.txt`).
The final manifest equals `review-manifest-pre-batch.json`, which was taken
after the format and lint passes, so all four checks bind to the same bytes.
The skips are the same non-UTF-8 file-name cases the macOS file system refuses
(OS error 92), named under the superseded table below. They are platform
skips, not certification of those cases.

## Continuation validation before review round 1 (superseded)

Continuation of 2026-10-28, on the final bytes recorded by
`.cc/temp/value-flow-v1-continuation/manifest-final.json`
(SHA-256 `654a599d8c91219aeb3c0ef52791153b9938c85368306b6fe5359505be9bc564`; 728 Rust/build files plus fixtures and
surfaces). Compared with the pre-batch manifest `8672116697501f13…`, every
`src/` byte and the batch's five files are unchanged. Afterward, only the three
CLI contract tests of the scope migration below changed, plus a
`docs/value-flow.md` wording trim that no test reads:

| Check | Run | Result |
| --- | --- | --- |
| Focused CLI, deadline RED | `vrun-361fe432-90b7-492a-9ca4-7f0816df76dd` | 4 of 5 passed; the new case failed on its final outcome (`error`, `SemanticDeadline`, the service exited) instead of `partial` |
| Focused CLI, GREEN | `vrun-75f69f7a-288c-49c9-b3d9-2e2d44a08547` | 5 passed, 0 skipped |
| Focused library | `vrun-bb3657ce-e7d5-488e-a1ce-edd31f5a15de` | 16 passed, 0 skipped; every reviewed answer unchanged |
| Reference generator (direct Cargo exception) | `reference-generation.txt` | 1 passed, 6 filtered; wrote only `docs/cli-reference.md` |
| Format (preparatory) | `vrun-9f009914-c23d-4a3f-a401-d79b22e6769a`, then `vrun-0d27cc4f-6e36-4904-8f12-d02fe6730539` | four `facts.rs` layout edits applied, then passed |
| Lint (preparatory) | `vrun-730e0052-3f27-4937-9263-dab6eb9a06d7`, then `vrun-ef00debf-7b0f-4992-8d01-d22bda4a2873` | failed: `is_multiple_of` needs Rust 1.87 and the crate's MSRV is 1.85 (three sites, all the interrupted run's idiom); `% 65_536 == 0` as elsewhere; then passed |
| Compatibility batch: `tests/value_flow_basics.rs`, `tests/value_flow_cli.rs`, `tests/project_service.rs`, `tests/cli_registry.rs`, `src/main.rs` | `vrun-eecea999-2139-44d5-b30f-a6ae3cfd3fb3` | 5 files passed; 1 platform skip |
| Isolated full Rust gate, first | `vrun-71b48059-3e19-42df-b358-b454f128a526` | failed: 3 of 318 executables (`tests/cli_failures.rs`, `tests/cli_flags.rs`, `tests/refusals.rs`); see the scope migration below |
| Migrated CLI contract files | `vrun-650b10d6-8661-4ee1-9063-0c3583d0c02d` | 3 files passed, 0 skipped |
| Isolated full Rust gate, repeated after the migration | `vrun-5c855ede-c2c0-4921-bbd2-cf220e76974e` | all 318 test executables passed; 3 platform skips |
| Final format | `vrun-e4cfe5da-08af-4600-9a07-17eb9f3d0e15` | passed |
| Final lint | `vrun-b222c420-2a4d-4f5a-bde2-7b2ba0b9a599` | passed |

The compatibility skip is
`a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command`.
The full gate also skipped
`a_working_directory_that_is_not_unicode_is_unsupported_input` and
`an_included_file_without_a_unicode_name_is_unsupported`. The macOS file
system refuses non-UTF-8 names (OS error 92), so these are honest platform
skips, not certification of those cases. The final format and lint ran on the
final manifest's bytes, which equal those the repeated full gate ran on
(`manifest-pre-full-02.json`). Receipt tails with UTC
timestamps are in the continuation folder (`deadline-red.txt`,
`deadline-green-cli.txt`, `library-green.txt`, `format-pre*.txt`,
`lint-pre*.txt`, `compatibility.txt`, `full-rust.txt`, `scope-green.txt`,
`full-rust-02.txt`, `format-final.txt`, `lint-final.txt`). The exact RED test bytes and hashes are in
`deadline-red-bytes/`. The final `tests/value_flow_cli.rs` is identical to them
(`eb396a5462eb4a31…`). No assertion changed after the RED.

### Deadline defect: RED and GREEN

Review of the interrupted run's code found the effect envelope stored as one
edge per (effect, examined slot) pair. Each insertion also scanned the effect's
whole edge list for duplicates, and the solver repeated this for every newly
external call, with no control check inside the loop. A throwaway probe on the
debug binary
(`.cc/temp/value-flow-v1-continuation/envelope-probe/`, generated authored
input, never executed) took 2.1 s for 27 lines and 39 s for 52 lines. A 102-line
file ended in `SemanticDeadline` at the default 60 s. Through the service, that
deadline exits the service. Existing control and interruption therefore did not
hold for realistic files. That contradicted Part V's per-step control checks
and ac-5. This probe is diagnostic only, not a V1 performance measurement or
claim.

`a_modest_program_with_deferred_effects_is_answered_within_the_request_deadline`
generates 120 statements. Each one passes `value` through its own identity
function, then stores the result into an ambient object. It asserts the
ECMA-262 answer through the service and `--direct` under an explicit 20 s
deadline: a `partial` answer with every parameter, return and `a{i}` binding,
an unknown on every store line, and byte-identical documents. Before the fix,
both routes returned the deadline failure. After it, the case passes, and the
library's sixteen reviewed answers are unchanged. The same probe now answers
5,000 statements in 1.6 s in the debug binary. The answer and unknown counts
match the old output where the old code finished (50 statements: 150 results,
250 unknowns). Memory and time still grow with the examined syntax; V7 owns
measured budgets and `ValueFlowLimit`.

### Operation-list expectations outside the named batch

The interrupted run registered `--value-flow` but never ran the full gate.
Four existing contract tests had hard-coded lists of the operations that
accept `--json`, `--pretty` and `--output`, the registry-order `INVOCATIONS`
table, and the `SERVICE_ADMINISTRATION` sentence. The plan requires the new
operation to accept those three flags and to be named in that sentence. The
product's registry-derived messages were correct, and the expectations
predated the operation. Each migration inserts `--value-flow` at its registry
position after `--constructs`. The `INVOCATIONS` row selects a direction,
because the base invocation must be accepted. `tests/display_caps.rs`'s
`--limit` list stays unchanged, because V1 has no `--limit`. Before the
migration, the failing assertions compared the full registry-derived text with
the old literals (`full-rust.txt`). The exact pre-migration bytes are in
`scope-red-bytes/`. No product code changed for this.

## Interrupted run's validation status (historical)

Recorded by `run-7cd7b85d…` before its interruption. Its final-byte manifest
`d0570056…` matched every Rust byte when the continuation started. Its gates
were never completed, and `compatibility-final.txt` is an empty file kept as
found. It is not a pass. The continuation's source changes supersede this
status.

The focused library run `vrun-82212e2b-9380-4798-89e1-4d24c52e88f2`
passed all fourteen cases with zero skips. The focused CLI run
`vrun-e3da3218-04de-473d-9a65-c57e71ac0991` passed all four cases with zero
skips, including direct/service byte equality. Receipts are
`library-green-04.txt` and `cli-green-01.txt` under the temp evidence folder.
An intermediate wiring attempt (`vrun-01d8cc49-d3af-46fa-9317-b8e885690c80`)
called the JSON predicate on the wrong binding facade and failed compilation;
it is not behavioral RED evidence.

The second registered formatter check
`vrun-5b18beb8-f359-404e-92e2-80d9be93356a` supplied five files' remaining
formatting edits, now applied. No assertion changed. At
`2026-10-28T07:25:30.532515+00:00`, exact final test/fixture bytes were saved
under `final-bytes/`. Test hashes after formatting:

- `tests/value_flow_basics.rs` (17,225 bytes):
  `2ce6ff5f5c1152d3ee5fb9bb3abafa9e6da25bf4c010bac8a0a93b106aa8d1b1`.
- `tests/value_flow_cli.rs` (7,103 bytes):
  `edbb6033304d28e20cbcf6c31722f0e3fa3381b35db8033228e18c9c026bea94`.

`final-bytes/rust-manifest.json` records SHA-256 and byte length for all 726
Rust/build files; its SHA-256 is
`d0570056589482e5c885a789bf23f30ff2b556e5b910f6d5df8681d608095050`.
The final gates below will be bound to that manifest, with any subsequent
source changes explicitly recorded. Compatibility, full Rust and final
format/lint are still pending.

## Deferred obligations

**Next bounded obligation: V2.** Add `tools/value-flow-oracle.mjs` and its test
as the plan specifies. It must execute only authored fixtures with the pinned
7.0.2 emitter, starting with `fixtures/value-flow/basics` (origin tags,
bare-identifier observation slots and the removal guards), and certify that
every observed origin is reported or lies behind a reported unknown. Until it
passes, V1's expectations are hand-reviewed and source/emit grounded only.

Design gap raised for V5: the frozen design defines export reachability only
for ES exports. A top-level function in a global script, which other scripts
can call, is not yet an entry point, so its parameters can look complete.

Remaining after V2: V3 objects/prototypes/dispatch; V4 async/modules/patterns;
V5 refined escape effects; V6 matched call/return precision; V7 measured graph
budgets; V8 display caps and remaining refresh proof; D integration, full
harness/corpus/semantic acceptance and version decision. Non-member performance,
BackendModelInfo construction timing and the settled-footprint ceiling remain
open under the approved policy. Historical reports and unrelated accumulated
changes are preserved; the package version remains unchanged.

## Boundary reproductions during implementation

The original six library tests passed in
`vrun-1ae1fd29-6e99-4cab-804f-0f33b570e7cc` (zero skips). Subsequent focused
inspection found cases that could otherwise report false completeness.
The split reproduction run `vrun-7db1124e-4a91-49d6-a77b-357113b7d347`
passed those six and failed six new final-answer assertions: a `null` origin,
`this`, a deferred property root, a callback stored in a field, an external
binding store, and an imported type-only target. Exact test bytes are in
`.cc/temp/value-flow-v1/boundary-red-split-bytes/`; receipt tail is
`boundary-red-split.txt`. The first grouped reproduction is retained separately
as `vrun-34bdf457-5a0d-4858-8c08-90ebddb7469f`.

`vrun-9dd019a2-21cd-4d31-9eb9-76ab225e2151` then passed eleven of twelve;
the remaining failure showed that Source deliberately classifies a plain object
property name as a Variable declaration. V1's root mapper must still classify
that actual property declaration as deferred field flow. Source's shared Q4
classification was preserved.

CLI run `vrun-84d7c399-f6d0-4911-8380-031f2150f358` passed direct/service
sources/sinks in text/JSON and basic output files. Its added selection-echo
assertion failed on the internal TypeQuery shape, establishing the RED for the
public `name`/`at` wire shape. Another assertion incorrectly expected
`unsupported_target`; `src/analysis.rs` explicitly specifies QueryErrorKind's
stable variant-name serialization, `UnsupportedTarget`. The expectation was
corrected from that existing owner; delivery and its error spelling did not
change. Exact pre-correction tests are in `cli-schema-red-bytes/`.

A preparatory registered format check,
`vrun-bae1ca84-96a4-4eac-86a0-01e98b8221ca`, reported formatting differences.
Its complete artifact was saved and the suggested edits applied, without
running an unregistered formatter. This is not a final format pass.

The candidate/module reproduction run
`vrun-3b5391bf-cf19-4d7a-bc2c-2b67939957cc` passed twelve and failed two
public-answer cases: member candidates lacked their declaration sites, and a
JSON dependency was incorrectly sent to the TypeScript syntax parser. Exact
bytes are in `candidate-red-bytes/`, receipt `candidate-red.txt`. The JSON case
asserts a selected partial answer: JSON module transfer is V4, not a reason to
parse JSON as TypeScript or silently omit its runtime effects.

An independent read-only final assertion review at `2026-10-28T06:24:30Z`
found no mistaken expectations in these test bytes:

- `tests/value_flow_basics.rs`:
  `7f6c62799983ff84e199d5e62b290a16ea5f6ec74de6fd928776c60e87e6121e`.
- `tests/value_flow_cli.rs`:
  `cbfe02bf8545cd8f73e46bb4207c93e67240f1b59b2a4b4364498b01bf38d4a2`.

That review checked the full Q4 candidate vectors (including getter/setter
identity), stable refusal serialization, public selection echo, output-file
preservation, and deferred uncertainty. It did not run the implementation or
certify runtime soundness. Later formatting may change test hashes without
changing assertions; final-byte evidence is recorded separately.

A final erased-overload guard passed on its first execution in
`vrun-f6cfcafd-1c67-49aa-809a-77108ad07435` (fifteen library cases, zero
skips). The existing function-flags owner already excludes bodyless signatures;
no production fix was needed. This is a passing baseline, not RED evidence.
The independent reviewer confirmed the single implementation-origin expectation
against Part V's erasure row and the pinned 7.0.2 authored emit in
`overload-emit/overload.js`; it also caught a missing test configuration, which
was corrected before the test ran. The noLib emitter diagnostics are retained
in `overload-emit.txt`; emitted input was never executed. Exact pre-run bytes
are saved in `overload-red-bytes/` (the directory name records the intended
probe, not its actual passing verdict); receipt `overload-red.txt`.

The documented direct Cargo reference generator passed: one generator test,
six unrelated tests filtered, receipt `reference-generation.txt`. Its only
output artifact is `docs/cli-reference.md`; COMMANDS was updated separately.

The first five-file compatibility batch,
`vrun-67b5e67b-15f4-404d-a100-0cacb1bb2fa8`, passed the four integration
executables but failed one of 43 main-binary tests: the registry had no
executable example using `--returns`. The existing spelling-coverage assertion
was preserved. An ordinary function-return example was added to the registry,
which requires regenerating the reference and repeating the unresolved batch.
This changes help coverage, not runtime analysis or the reviewed expectations.
Receipt: `compatibility.txt`.

The unchanged main-binary contract then passed in the scoped run
`vrun-a8fc0193-0df6-47f6-9906-e98b106fece8` (`main-green.txt`), with one
platform skip: `a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command`.
The filesystem refuses non-UTF-8 names (`Illegal byte sequence`, OS error 92).
This is an honest skip, not V1 behavior certification for that platform case.

The external-access boundary reproduction
`vrun-08e36d18-a223-4d03-a3bd-acbf5dec2120` passed fifteen library cases and
failed the new final-answer assertion: an unused ambient-global read left the
sources of a script-global binding falsely complete. The independently
reviewed runtime argument is ECMA-262 GetValue/PutValue through Global/Object
Environment Records and [[Get]]/[[Set]]: ambient syntax emits no binding, so
an unexamined property may be an accessor that reads/writes the script global.
This does not assert that every global is an accessor, and closed_project does
not suppress external code invoked by examined accesses.

Exact RED bytes are in `external-effects-red-bytes/`, receipt
`external-effects-red.txt`. The test covers ambient and unresolved globals,
reads and stores, both directions, and unknowns located at the runtime access.
V1 now uses its coarse effect envelope for unexamined binding accesses;
V5 still owns distinguishing narrower external/data-binding cases. Known
examined lexical bindings retain their ordinary identity transfers. The
previous compatibility pass (`vrun-507ac035-1a83-4b34-a238-0d14b21fcce2`,
five files, one filesystem skip) preceded this correction; final validation
below supersedes it for the runtime code bytes.

The pinned authored `external-access.ts` emit probe erases the ambient
declaration and preserves both runtime accesses in `external-access-emit/`.
Its noLib diagnostics are saved in `external-access-emit.txt`; no emitted
code was executed. The accessor possibility is grounded in runtime environment
semantics, not in a type-based dispatch guess.

The external-access correction passed all sixteen library cases in
`vrun-9720146f-7271-45c5-ac64-5fa2cb297540`, zero skips
(`external-effects-green.txt`). Registered format run
`vrun-454b52f0-308b-4c70-8dad-a946c9593a06` supplied only import ordering
and test layout edits; they were applied after that run. The final-byte
manifest above has been refreshed for this correction and formatting.

The final focused CLI rerun passed all four cases with zero skips in
`vrun-374338ea-5fa2-41e3-b274-698243a6bf4c` (`cli-green-02.txt`), after
the external-effect correction and formatting. Direct/service text and JSON,
selection/refusal channels, both directions, returns and output files remain
green on the current implementation.
