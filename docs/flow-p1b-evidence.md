# P1b public display reduction evidence

Status: implemented and validated, uncommitted candidate on HEAD `1d20353`
plus the preserved N0–N8b/P0/P1a work. The submitted candidate passed
round-one Opus 5.5 xhigh review. Its five optional advisories and the
validation of subsequent edits are recorded below.
Earlier P1a receipts are baseline evidence only.
The governing contract is the public-display charter for
`run-22ca6597-cead-42b0-b0dd-266ea298cbfa`, `AGENTS.md`, `ENVELOPE.md`, the current
P1b delivery split and [presentation design](type-presentation-reduction.md).
This local query checker retains request-local semantics and the existing
summary/graph budgets; no service architecture, semantic family or interface
is added.

## Implemented ownership and recovery

`native_display.rs::type_display_view_completion` remains the single
`typeToTypeNode` preparation owner. It takes the origin out of its copied
dispatch metadata into the body identity before exposing the view. Its
original metadata/model identity is unchanged. The diagnostic caller retains
its immediate admission and internal flags. P1b changes neither
`structure.rs` reduction nor `model/completion.rs` sequencing/cache policy;
receipt hashes compare both with the starting P1a bytes.

`presentation.rs::summary_at` is the sole position-aware public semantic-node
entry. It prepares with reduction enabled before alias, nesting and spelling
choices. `summary_body` formats the prepared node/body within that visit;
constituents and substitution bases enter independently. The removed
`emitted_type_precedence` pass no longer selects an origin or demands a
speculative child/inventory. Structural forms attach precedence to the
spelling they actually produce, including references, function types,
substitutions, NoInfer and infer constraints. Context and active-type scopes
unwind on errors as well as success.

Each complete root/Q5 or qualified graph-label invocation owns a
`SummaryContext` with one `NativeSequence`. A completed recovered preparation
supplies its real native value and subsequent formatting runs. Only completed
values enter `read`; an outer error reaches root/child classification without
interrupting a sequence that may continue through an admitted unsupported
leaf. Complete wrappers finish after spelling/context/literal cleanup; graph
qualification is inside its completion. `DemandError` stays typed through
summary and graph-child formatting until the existing public error boundary.
Q5 retains its conversion of an unsupported summary detail to a query failure.

The existing child handler now includes formatting as well as demand.
`unsupported_child` preserves a deferred demand or an existing failed-property
identity; it cannot invent one for a known root. Invalid recovery and whole
failures remain errors. Ordered cause composition uses the unchanged native
sequence rather than a presentation-specific merge.

The design cost is local: callers still request complete summaries, and neither
renderer knows how to choose an origin. This follows the accepted Ousterhout
choice over duplicated reduce-first protocols or a general rendering framework.

## Public behavior and precise migrations

The seven original native-algebra object rows are Found in strict and loose
configurations, for summary-only, depth-zero and depth-two expansion:

| Row | Summary |
| --- | --- |
| `intersectionConflict` | `never` |
| `intersectionProductConflict` | `never` |
| `intersectionProductPartial` | `{ kind: "c"; d: string; } & { kind: "c"; c: boolean; }` |
| `intersectionConflictElement` | `never[]` |
| `intersectionConflictMember` | `string` |
| `intersectionConflictProperty` | `{ value: never; }` |
| `intersectionOptionalConflict` | Original strict/loose optional-property spelling |

The only existing noLib success migrations are
`intersectionConstrainedNarrow`, `intersectionLiteralEmptyString`,
`intersectionLiteralEmptyNumber` and `intersectionLiteralEmptyBigint`, in both
original profiles. They now fail with located InvalidSemantic/ErrorType and
the named String/Number/BigInt secondary producer. The original inputs and
native display facts remain unchanged. `intersectionProduct` remains Found
with its original distributed-origin spelling in both profiles.

`predicateKeyPropertyUnknownKey` now uses Exact normal `never` in all eleven
existing profiles. The now-unused product `Unreduced` adapter is removed;
historical `unreducedSummary` facts and every flow-family input/golden remain
byte-identical to the starting state.

Separate original P0 controls establish supplied-global success, missing and
wrong-shape failure provenance, alias-before-display recovery, healthy primitive
wrappers with missing Object augmentation, nonliteral and private discriminant
alternatives, NoInfer substitution and distributed origin. The satisfies
control fails from pre-display Number recovery in missing/wrong configurations;
TS1360 alone does not reject the supplied configuration. Independent
`MissingDisplay` remains the later cause after String recovery; supplied globals
leave only that unresolved annotation.

## Identity, partial results and bounds

Reduced labels do not replace graph roots, constituent edges or Q5 targets.
The public regressions retain intersection kind under a `never` label, array
kind under `never[]`, and both original constituents of a distributed semantic
union. Depth-zero arrays retain an omitted **intersection** edge labelled
`never`; admitted children retain their actual intersection nodes.

The repeated-visit control names one non-generic `Shared` intersection alias
whose key reads the existing unsupported JSX getter. In an anonymous summary,
its first visit becomes `unsupported`, later visits print `Shared`, and the
answer stays Partial. In a nominal host's graph, the first visit becomes a
failed edge and later successful references share one intersection node.
The source/model alias identity and final shared references establish reuse;
matching text alone is not the argument. The native computed marker survives
the interrupted walk and is neither cleared nor re-walked.

The unsupported boundary control derives complete-clause byte counts from
public syntax. A 494-byte key retains the exact 512-byte clause; 495 through
504 enter reduction then roll back to an elision while preserving the JSX
issue. Keys of 505 and 512 bytes exclude the child before its visit and remain
Found in summary-only output. Separate pinned `bounds.ts` controls use a
`Named = {} & string` child at key lengths 500, 501, 504, 505 and 512: encountered
String recovery fails even when its clause would be rolled back; an excluded
child remains undemanded until graph expansion enters it. Supplied globals
keep the exact 512-byte result or the normal elision. Existing graph node/byte,
field admission and summary nesting controls remain in the same test file.

The separate Q5 control uses two contextual `Carrier<conflict>` literals and
one unrelated literal. Both contextual/construction summaries become
`Carrier<never>`, while the generic target, alternative IDs, source sites,
optional lack and default/all-literal enumeration stay correct. The new
compiler control initially observed optional iterator-global fallbacks; its
own `constructs-globals.d.ts` supplies those four globals. No original noLib
fixture was modified to conceal recovery. The corrected control passed its
registered oracle proof before use in the product assertion.

## Validation provenance

Exact commands, UTC start/end, exit codes, terminal responses and input hashes
are under `.cc/temp/p1b/receipts`. Every invocation uses registered `cctl`
validation, serially; no raw cargo test, detached command or broad changed-scope
harness is used. Hash manifests include checked Rust/test files, tools and
fixture/config/oracle inputs. Final receipt manifests also include the vendored
pinned library and distribution surfaces. Oversized responses are retained with
their resolved terminal artifacts. Ordinary compiler runs leave P0 observation
capture disabled.

The initial single-file REDs are genuine final-answer mismatches:

- `vrun-8dfdc9b4-b01a-43ab-8923-66881997ff99`: unreduced conflict instead of `never`,
  and old constrained noLib success instead of the required recovery failure.
- `vrun-35e1d1ef-268d-4584-b9e1-577972c8edab`: unreduced NoInfer base.
- `vrun-b9ba9e9c-e294-4bb3-97e7-25ed2c039705`: the predicate mismatch in all eleven profiles.
- `vrun-089c64d8-e9e8-4da9-b0df-f7f09d7f1108`: unreduced Q5 contextual generic argument,
  with the exact preserved P1a production bytes temporarily restored and then
  replaced by the P1b candidate. The three original Q5 tests passed in that RED.

The additional cache RED distinguishes summary classification from graph
classification: `vrun-2c58b40d-a952-4438-a7bd-dc9936203afc` fails the summary;
`vrun-d0f40c5a-d034-49db-83b5-50a57f628e05` passes summary reuse but fails the first
graph child. `vrun-0ed6eb79-e55a-4630-9af0-d15425e9282f` passes both. The implementation
compile correction and depth-zero test-count correction are recorded as such;
neither is represented as the required behavioral RED.

Each changed behavioral test file completed its registered single-file loop:
intersections `vrun-b1250a86-8867-4601-8014-ed10b5261c14`, presentation
`vrun-5b7e402f-d4c2-4838-977b-6ed20ec53775`, predicates
`vrun-00835143-5f76-46d4-9556-faa7c9f335df`, and constructs
`vrun-bf3d4677-9161-48af-899a-3ee8fdeb0eba` all passed with zero skips. These
are intermediate checkpoints; the following batch/full receipts cover the
submitted pre-advisory candidate's final formatted production bytes.

| Check | Receipt | Result |
| --- | --- | --- |
| Explicit 12-file Rust batch from the charter | `vrun-a75c18e1-dadf-455b-a30d-14acf96aee68` | Pass, 12 matched, zero skips |
| Explicit presentation-reduction/native-algebra/native-diagnostic-display oracle batch | `vrun-efdeb4d7-e629-4bc2-bd36-022cd606e45b` | Pass, 21 executed, zero skips |
| Full Rust, run alone | `vrun-bd22247e-3d93-4110-9c73-a2c9ad7c2876` | Pass, three filesystem-platform skips |
| Registered format on final production bytes | `vrun-e6c89b7e-759e-408e-a26d-55aaf793beec` | Pass |

The full run started `2026-10-26T20:00:47.464842Z` and finished
`2026-10-26T20:10:17.641482Z`. Its only skips were
`a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command`,
`a_working_directory_that_is_not_unicode_is_unsupported_input`, and
`an_included_file_without_a_unicode_name_is_unsupported`: this filesystem
refuses those names. There were no additional behavior migrations or test
failures at the final checkpoint.

The new Q5 compiler control passed `vrun-c8d8d132-1fc1-4ea2-80c4-d386193239ab`
before its product assertion; the additional byte-boundary compiler controls
passed `vrun-459c03b4-efa9-486d-a40b-48dd76068c4f` before their product assertions.
The final oracle batch includes both. Formatting suggestions were applied from
the registered format response; no formatter or test runner was invoked raw.

`receipts/index.json` records every pre-advisory attempt's terminal output, exact command,
UTC chronology and whether its production hashes match the final bytes. It
verifies serial execution and exact final-byte matches for both focused batches
and the full suite. `receipts/invariants.json` records concrete source/hash
checks for all six charter invariants. The final artifact hash manifest covers
the changed production, tests, compiler controls, guidance and documents.
Repository whitespace checks passed; generated commands, registry, version and
Codex package have no changes.

## Review, distribution and retained ownership

The P1a advisory to remove origin information from dispatch metadata is
implemented. The extraction's reachable Index-origin behavior remains a
preservation claim, not a newly fixed public behavior. Its diagnostic flags,
cache and index-origin regressions remain in the explicit validation batch.
Round-one blocking Opus 5.5 xhigh review passed. The review then requested
five optional refinements; approval of the submitted candidate does not
substitute for validation of the advisory edits below.

The external skill and portable AGENTS block now describe reduced summaries,
identity-preserving graph labels and encountered recovery. The operation
registry, generated command references and plugin version/scope remain accurate
and unchanged. No Codex package was hand-edited. Broader narrowing language and
`flow_required` retirement stay with N9.

Still open: diagnostic early-admission continuation (native-display owner and
its separate pinned reproduction); unverified generic Index-origin
instantiation (the existing follow-up owner); evolving-switch panic
disposition; depth tail; N9; C-N1, including identifier/constructor costs;
Part V and final capability gates. This candidate launches no subsequent
workflow, commits nothing and does not claim capability F complete.

## Handoff sequence

The original candidate passed its configured review. Return the advisory
follow-up to the same bounded workflow for its engine checks;
if production bytes change, renew affected validation and the final full Rust
checkpoint rather than reusing these receipts. The workflow definition was
read from revision 1 and confirms the blocking Claude `opus`/`xhigh` seat and
no human-approval gate.

After acceptance, a separate bounded continuation can establish the deferred
diagnostic early-admission reproduction: pin a native recovered reduction
followed by an independent later display acquisition, reproduce its final
query failure, and only then decide the smallest native-display repair. The
native-display owner and `tests/type_diagnostic_display.rs` own that work.
Generic Index-origin instantiation remains its separate proof task; neither
belongs to this candidate, and no later workflow is launched here.


## Round-one optional advice

All IDs below share prefix
`run-22ca6597-cead-42b0-b0dd-266ea298cbfa.public-display:round:1:reviewer-1:`.

1. **Addressed — literal rollback at an unsupported child.**
   `summary_demand_result` checkpoints presentation references before formatting
   and rolls them back on error before classifying/recording the existing leaf.
   Evaluator demand has no access to this presentation-local registry; both
   precomputed demand errors and formatting errors pass this boundary. No
   recovery causes or issues are rolled back. The final-query reproduction
   combines the existing generated-private-name identity construction with an
   unsupported lazy index-signature dependency. Its failed union subtree first
   registers a literal identity, then becomes `unsupported`; the next visible
   literal must start at `s0`. A prior accepted literal must keep its own handle.
   Summary-only and graph depths 0/2 retain the same Partial outcome and one
   located JSX issue. The first mapped-type attempt passed before the fix and
   is not claimed as RED. The index-signature attempt produced the genuine
   `s1` versus `s0` failure before production edits.
2. **Addressed — record remaining early-admission ownership.**
   [The public presentation continuation owner](flow-plan.md#p1b-review-follow-up-remaining-q4-early-admissions)
   now owns union-formatting, signature-expansion, property-display and enum
   early-admission debt, with native acquisition and final-query proof required
   before a separate repair. Enum work coordinates with the diagnostic owner.
   These sites still fail the whole query; later cause sequencing remains
   unimplemented. The charter excludes turning other semantic owners into
   recovery completions in this increment.
3. **Addressed — encountered versus unvisited children.**
   Both external agent surfaces now say *encountered* unsupported children
   retain Partial/issues through elision. They explicitly state that children
   excluded before a visit are unchecked and advise expansion when those
   details matter. Existing 505/512-byte Found-but-truncated controls support
   that distinction; this documentation correction changes no operation.
4. **Addressed — native Q5 facts and the just-under boundary.**
   The presentation-reduction oracle now invokes the existing native constructs
   operation for the Carrier control, asserting declared/generic identity,
   alternatives, three literals, default inclusion, source lines, contextual
   construction identity, and optional absent `value` versus present `value`.
   These are fixed semantic expectations, not captured product output. The
   unsupported-child boundary matrix adds 503 beside 504 and 505 bytes, keeping
   494/495 for the separate complete-clause fit boundary. No existing family
   golden or original noLib fixture changes.
5. **Addressed — document reduced alias labels.**
   The live presentation design explicitly records `never (file:line:column)`
   for an aliased intersection whose spelling reduces to `never`. The suffix
   retains established alias identity under the existing source-suffix policy;
   the public summary is still `never`, and omitted edges use the same policy.
   This adopts the offered documentation option; no new regression for this
   exact alias-label combination is claimed.

Advisory validation receipts are recorded separately below; the original
candidate table above remains historical proof for its earlier bytes.

The expanded graph test initially required its later label to equal the first
summary. That assertion was removed because the established interrupted-cache
contract permits later clean visits to print retained structure. The test still
asserts the initial public summary, Partial outcome and original located issue
for every expansion setting; no production cache behavior changed.

The new Q5 proof initially treated `contextIsTarget` as generic-instance
matching. Inspection of `fixtures/types/compiler-hook/oracle-test.go` showed
that it is the independent exact-identity/alias floor, which is false for an
interface instance with different type arguments. The separate constructed
alternative uses the native shared-reference-target rule from
`docs/constructs-design.md`. The assertion now distinguishes those two facts;
this correction is not a product expectation migration.


### Advisory validation

- Genuine literal-handle RED: `vrun-c8329a14-c08a-49f2-b7da-2361e81d5864`
  (`tests/type_presentation.rs`), visible `s1` instead of `s0`.
- Single-file green: `vrun-d60f541c-1f37-457a-a1b9-059d53802aae`, zero skips,
  including prior accepted handles, graph requests and the 503-byte case.
- Strengthened native construction proof: `vrun-77a191e6-9c69-4428-8b78-efc47b51e6fb`,
  12 oracle tests passed, zero skips.
- Registered format: `vrun-9c94133d-7b5a-45b7-a703-4b874f61fc06`, passed.
- Required explicit 12-file Rust batch:
  `vrun-a908e0fc-2683-4b64-ba13-5dc0a2dba287`, passed with zero skips.
- Required explicit three-file oracle batch:
  `vrun-10442c83-778f-4ad2-87ea-7da8c4cfe5c3`, all 22 tests passed, zero skips.

The production delta from the advisory RED is exactly the checkpoint and
rollback in `summary_demand_result`; removing those two lines reproduces that
receipt's production hash. `review-*` receipt directories preserve every
attempt's command, UTC start/end, result and input hashes, including the
passing first probe and both corrected test expectations. These are separate
from the original candidate's receipts.


The final full Rust suite ran alone on the advisory production bytes:
`vrun-f86cd550-e8aa-48cf-b86d-ccfdd8920379`, UTC `2026-10-26T20:52:02.005579+00:00` through
`2026-10-26T20:57:16.413153+00:00`. It passed with only the same three filesystem-platform skips
listed in the original candidate checkpoint above. No additional expectation
migration or unrelated semantic change was needed.

`receipts/review-index.json` records every advisory attempt chronologically;
`review-invariants.json` verifies serial execution, the two-line production
delta, preserved owners/inputs/bounds, and final production hash matches for
the focused Rust, compiler, full Rust and format receipts.
`review-final-artifacts.json` hashes the final changed artifacts. The original
`index.json`, `invariants.json` and artifact manifest remain historical
pre-advisory evidence. Repository whitespace checks pass, the main evidence
file remains below 256 KiB, and no generated agent package or registry surface
was edited.

All five optional advisories are addressed as described above. Round-one
review passed for the submitted candidate; subsequent engine checks/review
must use these advisory bytes. The unimplemented continuation owners and all
other charter non-goals remain open. No subsequent workflow, commit, merge or
publication was performed, and capability F is not claimed complete.
