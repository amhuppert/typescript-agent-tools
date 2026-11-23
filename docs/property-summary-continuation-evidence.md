# Public property-summary continuation: P3a proof and P3b handoff

P3a establishes a public Q4 mismatch: early admission of a completed property
read/mode operation drops later acquired child and sibling failures. Six source
templates in two families suffice. Nine of eighteen final `Project::type_of`
outcomes fail the intended ordered-cause assertions; the other nine controls
pass. The temporary failing test is archived and removed. Production Rust,
shared compiler observers, existing expectations and all earlier uncommitted
implementation work are unchanged. This is proof/design, not a repair or
completion of capability F. The bounded next step is P3b in the existing public
presentation owner. Round-one review passed; the optional advice dispositions
and documentation-only follow-up are recorded below.

The explicit user task and run charter authorize this capability F work; the
ticket's proposal-only description is historical. `AGENTS.md` and the reviewed
`type-presentation-reduction.md` govern the failure and display boundaries.
Accepted P2b remains baseline: its `diagnostic_type_node` completion chaining,
RED witnesses and cache-location limitations are recorded in
[diagnostic-continuation-implementation.md](diagnostic-continuation-implementation.md).
Its diagnostic proof is not Q4 proof. This document supplies separate Q4 evidence.

## Envelope and bounded question

The envelope is the local single-author CLI and serialized per-project service
in `ENVELOPE.md`, used by agents in independent worktrees, with hostile source
inputs and request-local semantic state. Existing large-project memory and
latency constraints rule out eager inventory normalization. No new persistence,
service protocol, tracing framework, compiler demand or public API is needed.

The question is whether an actually visited public property row has a real
recovered native read or mode-selection value, followed by a native acquisition
that Q4 should visit but omits. The final observable difference is ordered
secondary causes, not native summary spelling. Invalid recovery remains a whole
product failure even when the compiler's root and printed summary look useful.

Q4's independent limits remain 512 summary bytes, 32 nested semantic visits,
2,000 graph nodes and 262,144 encoded description bytes. Graph expansion depth
is independent of summary nesting. The selected inputs have two top-level
properties, at most one nested property, short exact identifier names and no
reverse mapping, optional properties, unions, enum display or expanded tuple
parameters. Every relevant clause fits. Neither a name preview nor a row/child
lower bound excludes these dependencies. The ordinary accessor's getter and
setter use fixed signatures; the repaired-write control reaches nested property
preparation through its getter, not an expanded-parameter recovery.

## One question from selection to final admission

| Question | Native owner at pinned commit | Product owner and caller |
| --- | --- | --- |
| Select and acquire the expression's root | `getTypeAtLocation` / `checkExpressionEx`, then `getTypeOfSymbol(value)` and the type-literal annotation | `Project::type_of` → `semantic::type_of_here` → `selection::select` → `Evaluator::establish` |
| Present the established root | `TypeToString` → `typeToStringEx` → `typeToTypeNode` | `presentation::present` → `complete_summary` → `summary_at`; graph building follows a successful summary |
| Prepare an entered semantic display node | `typeToTypeNode` → `getReducedType` | `type_display_view_completion` read by `SummaryContext::sequence`; P1b already sequences this preparation |
| Inventory and choose shown clauses | `createTypeNodeFromObjectType` → `createTypeNodesFromResolvedType` | `summary_body` → `summary_members`; this is the live code's object-summary operation |
| Decide whether a property row fits | Native length/truncation policy is separate | `summary_members` syntax lower bound, then nonforcing `preview_property_name`; no value or computed/unique-name dependency for an excluded row |
| Read the property for display | `addPropertyToElementList` → `getNonMissingTypeOfSymbol` → `getTypeOfSymbol` → `removeMissingType` | `property_parts` → `prepare_summary_property_completion` → `prepare_property_display_name_completion` → `non_missing_property_type_completion`; retains the actual read |
| Serialize its name in the right context | `addPropertyToElementList`, `getPropertyNameNodeForSymbol`, `getPropertyNameNodeForSymbolFromNameType`, `trackComputedName` | `property_display_name_completion`; saves/restores enclosing declaration, tracks late-bound names before installing the property's declaration context; preview remains a distinct nonforcing operation |
| Choose plain, method or accessor display | The remainder of `addPropertyToElementList` | `finish_summary_property_completion` → `finish_property_display_completion` → `serialize_property_after_read_completion` |
| Render children/signatures and later rows | `serializeTypeForDeclaration`, `signatureToSignatureDeclarationHelper`, recursive `typeToTypeNode`, then the enclosing property's loop | `SummaryPart` clauses → `summary_parts` / `summary_demand` / `summary_at`, then `summary_members`' next row |
| Admit failures | Native can keep a recovery value and finish printing | `complete_summary` restores scopes, handles literal rollback, then `sequence.finish(result)?.admit()`; invalid/resource/internal failures cannot become unsupported leaves |

`property_parts` is shared by three summary invocation paths, not only the
Q4 root proved here:

| Caller | Sequence and consumers | P3a proof limit / P3b obligation |
| --- | --- | --- |
| Q4 root `present` | `complete_summary` owns its `SummaryContext::sequence` and final admission | The eighteen archived final queries cover this path |
| Q5 `bounded_summary` (`presentation.rs:81`, call at `:88`) | Calls `complete_summary`; `constructs.rs` uses it for declared targets, constructed instances, contextual types and alternatives | No new Q5 witness is claimed; include `tests/constructs.rs` and `tests/constructs_cli.rs` in P3b compatibility validation |
| `graph_summary` (`presentation.rs:693`) | Owns a separate `SummaryContext::sequence`, suffix handling and final admission; used for node and omitted-edge labels | No new graph-label witness is claimed; P3b needs a final-query case where root summary succeeds and an expanded child label enters recovered property preparation |

In particular, root-summary REDs with `expand: true` do not prove graph-label
continuation: the root error prevents graph construction. A prospective P3b
case is a nominal interface root whose expanded child type-literal label has
two failing properties, at depth 1 or more. First prove its native acquisitions
and final public difference; it is a candidate for P3b, not a seventh P3a
source template or an already verified outcome. Keep each invocation's sequence
local; do not share recovery state between Q4, Q5 and graph labels.

Pinned TypeScript Go 7.0.2 is commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`. Relevant immutable source anchors:
`checker.go:16437` (`getNonMissingTypeOfSymbol`),
`nodebuilderimpl.go:2459` (`addPropertyToElementList`), `:2600`
(`createTypeNodesFromResolvedType`), `:2663` (`createTypeNodeFromObjectType`),
`:2167` (`serializeTypeForDeclaration`) and `emitresolver.go:581`
(`requiresAddingImplicitUndefined`). The receipt inventories hash these sources.
The shared product operations and their native names were searched before
selecting candidates; no new decision owner was added.

The native rule matters in full:

- A placeholder substitutes its native `any` and skips the initial property
  read. Otherwise read precedes name. The enclosing declaration changes only
  for the name and is restored before later serialization.
- An accessor always acquires its independent write type before testing whether
  either read or write is an error type. An error selects **plain display of
  the retained read**. Healthy unequal read/write types select getter/setter
  signatures. Thus a failed write can precede traversal of a perfectly real
  structural read value.
- Method selection asks for object properties, readonly state and call
  signatures after filtering undefined. Optional state affects the no-signature
  fallthrough. These are not the graph's raw read/write questions and must not
  be substituted for them. No optional or method candidate is claimed here.
- `getNonMissingTypeOfSymbol` removes Missing only for an Optional symbol;
  it is not `getWriteTypeOfSymbol`, name serialization, or display mode choice.
  None of the six selected templates is optional, so strict/loose and exact
  optional profiles are not multiplied without a distinguished rule.

The source defect is local: `property_parts` already chains preparation into
mode selection, but calls `.admit()` before creating/rendering the resulting
children/signatures. Its placeholder branch has a separate immediate admission.
On invalid recovery, `Issues::record_failure` propagates the whole failure and
the summary stops. It does not silently turn invalidity into Partial. This
source observation alone was insufficient; the final-query RED below proves
that actual selected requests lose later evidence.

Raw versus observed recovery stays separate. Shared native preparation/mode
operations retain the actual read, and diagnostic serialization keeps completion
raw until its outer display boundary. The two summary wrappers observe returned
copies at the retained property-serialization consumer, including outer errors.
The property read cache and `PropertyValueQuestion` provenance remain owned by
the property operation. A raw completion can already carry concrete acquired
locations; P2b's cache-location policy must not be weakened to “raw means
location-free.” Canonical unsupported identity comes from `failed_property`
when present; `Issues` falls back to a display/deferred question only otherwise.

### Evidence that the shared operations complete with recovery

The public P3a RED alone cannot distinguish a recovered `NativeCompletion`
from an outer `Err`: either would produce today's whole failure and empty
secondary causes. The additional evidence is the existing public test
`tests/type_recovery_display.rs::native_display_continues_across_properties_and_accessor_error_type_gates`,
which passed in P3a's final bounded checkpoint
`vrun-89357bc9-12d3-480b-b80f-540ae1092d6d`. Its `accessorDisplays` row asserts
ordered evidence for MissingRead, MissingWrite and MissingTail; `missingRead`
asserts MissingReadOnly followed by MissingReadTail; `missingWrite` asserts
MissingWriteOnly followed by MissingWriteTail. The ordinary-property row also
retains MissingOrdinary and MissingOrdinaryTail. These assertions run through
public `Project::type_of` in strict, loose and exact configurations.

Source establishes why that behavior discriminates the completion kind:
`native_display.rs::diagnostic_property` chains the same
`prepare_property_display_name_completion` and
`finish_property_display_completion` operations used by the summary wrappers.
The latter uses `members.rs::serialize_property_after_read_completion`, whose
accessor branch chains `property_write_type_completion`. `NativeCompletion::and_then`
in `model/completion.rs` continues only with an actual completion value; an
outer `Err` interrupts. Consequently, the passing diagnostic read/write/tail
controls show that this unresolved-annotation rule supplies recovered values
through those shared owners. They support the completion premise, while the
new ordinary matrix and public RED establish Q4's separate ordering and final
omission. This is not a claim that all invalid demands recover, or that the
P2b diagnostic entry correction itself proves Q4 continuation.

## Dedicated ordinary compiler matrix

Assets are task-independent:

- `fixtures/types/property-summary-continuation/`: six `.ts` templates, six
  explicitly named configurations, one shared `globals.d.ts`.
- `tools/type-property-summary-continuation-oracle.test.mjs`: fresh ordinary
  hook/API requests, phase and acquisition assertions, exact input capture.
- `tests/type_property_summary_continuation.rs`: only the three correct final
  controls, each in summary-only and expansion depths 0 and 2.

Each config has exactly `strict: true`, `noLib: true`, `noEmit: true`, with
`files: ["globals.d.ts", "<row>.ts"]`. The shared globals supply the core
interfaces, including String; there is no failed-global premise here. The
expression anchor is `/*#query*/value` at **2:11** in every source. All six use
ordinary baseline history and one checker per hook request. Requests enable
only existing expression, display/cache, reduction and diagnostic-continuation
observations plus single-thread binding. No observer extension or process
handling change was needed; therefore there are no new fields to erase and no
new plain/observed-equivalence obligation. Existing observer compatibility
expectations remain unchanged.

| Row / source template | First property | Later sibling | Native full summary mode / ordered invalid annotation acquisitions |
| --- | --- | --- | --- |
| `plain-failed` | `first: MissingFirst` | `tail: MissingTail` | plain; First → Tail |
| `plain-first-repaired` | `first: number` | `tail: MissingTail` | plain; Tail |
| `plain-repaired` | `first: number` | `tail: boolean` | plain; none |
| `accessor-failed` | `get first(): { child: MissingChild }; set first(value: MissingWrite)` | `tail: MissingTail` | **plain** retained object; Write → Child → Tail |
| `accessor-write-repaired` | same getter, `set first(value: string)` | `tail: MissingTail` | getter/setter; Child → Tail |
| `accessor-repaired` | `get first(): { child: number }; set first(value: string)` | `tail: boolean` | getter/setter; none |

Repaired variants count as templates: **six total, two families, one config
per template**. Exploration stopped here. The three correct rows are controls,
not evidence that every property path conforms. No additional optional, computed,
placeholder, class, method, cap or process-failure candidate was tried.

Every record saves source text, config path and bytes, exact hook/API requests,
full results, captured input hashes and compiler options. The API request sets
`properties: false`, preventing the helper's independent property enumeration
(which otherwise runs before its root `describeType`). `diagnostics: true`
collects API diagnostics only after root display; those diagnostics are not
used to infer acquisition order. The hook snapshots and ordered observations,
not mere diagnostic code presence, establish the demand phases. All six root
results have `errorType: false`; the relevant **dependency** exits have
`errorType: true`. There is no native process-limit result among the candidates.

### Exact phases and ordering

Events below are zero-based indices in `native.displayAcquisitions`. Every row
has the same clean initial six events (0–5): expression entry, value-symbol
entry, type-literal entry/exit, value-symbol exit, expression exit. The initial
root is a real object; no invalid annotation is acquired. Before-summary
`diagnosticContinuation` is absent/zero and diagnostic codes are empty.

| Rows | Events in full summary | Relevant exits / boundaries |
| --- | --- | --- |
| All plain rows | 6–17 | first annotation exit 8; first symbol exits 9 and 11; tail annotation exit 14; tail symbol exits 15 and 17 |
| `accessor-failed` | 6–23 | healthy getter-object annotation exit 8, first symbol exit 9; invalid write annotation exit 11; nested child annotation exit 14, child symbol exits 15/17; tail annotation exit 20, tail symbol exits 21/23 |
| Both repaired-write accessor rows | 6–29 | getter-object exit 8, first symbol exit 9; healthy write annotation exit 11; getter return annotation exit 13; child annotation exit 16, child symbol exits 17/19; setter parameter annotation exit 22, parameter symbol exit 23; tail annotation exit 26, tail symbol exits 27/29 |

One outer `string` interval starts at acquisition count 6 and ends at 18, 24
or 30 respectively. There is no nested `string` interval and no internal
error-message rendering during acquisition. In `accessor-failed`, a `node`
interval starts at count 12, after write recovery, and ends at count 18, after
child serialization and before tail entry. This is the retained first property's
child, not a sibling. Tail is the next top-level row. The oracle asserts these
relations and ordered annotation errors; it does not infer them just from the
presence of a serializer in native source. The hook returns immediately after
summary/observation capture, with no subsequent property inventory traversal.
The API helper also disables its separate property traversal explicitly.

Native plain properties have two symbol reads. The second is the native
`serializeTypeForDeclaration` → `requiresAddingImplicitUndefined` read even for
these nonoptional signatures. The current Q4 product design formats the retained
`TypeDemand::Known(read)` from `serialize_property_after_read_completion` and
does not run that declaration serializer. This is a description of the current
operation, not a newly established general native-conformance exception. The
P3a task explicitly requires that a mismatch be in an actually entered path,
"not an unshown child or native-only extra traversal"; the charter's
`question-boundaries` invariant likewise separates native full display from
Q4's operation. Under that scope, the P3b expectations require **one** recovery
acquisition per entered Q4 property read, plus the independent accessor write.
The first annotation acquisition per child/sibling proves the omitted demand.

This does not deduplicate native acquisitions. P2b and the diagnostic serializer
still preserve both real native reads and their multiplicity. P3b must preserve
every acquisition its public-summary operation actually makes; if evidence
requires adding another acquisition, revisit its expected cause count with
native/final-query proof rather than suppressing the additional cause. No claim
here relies on native-only rereads, extra traversal or exact native spelling.

## Genuine final Project RED

The temporary integration used only `Fixture::copy_from_repository`, public
`Project::type_of` and public result/error fields. Each row was requested as
`(expand, depth) = (false, 0), (true, 0), (true, 2)`, eighteen outcomes total.
No private helper, test API, debug-field assertion or production edit establishes
the claim. Debug output is archived only as an observation of all outcomes.
All primary assertions ran successfully before collecting cause mismatches.

Expected primary failures are `InvalidSemantic` / `UnresolvedSymbol`, message
`cannot find \`NAME\``, canonical path to the exact fixture file, and the start
location below. Ordered causes have that same reason/message convention and
exact file/start/end ranges. `omitted_causes` must be `None` in every invalid
row. Public primary range ends are not exposed and are not claimed as asserted.

| Row | Expected and actual primary | Expected ordered secondary causes | Actual secondary causes |
| --- | --- | --- | --- |
| `plain-failed` | MissingFirst at 1:31 | MissingTail at 1:51–1:62 | empty — RED |
| `plain-first-repaired` | MissingTail at 1:45 | empty | empty — correct control |
| `plain-repaired` | Found `{ first: number; tail: boolean; }` | no issues, not truncated | correct control |
| `accessor-failed` | MissingWrite at 1:79 | MissingChild at 1:46–1:58, then MissingTail at 1:100–1:111 | empty — RED |
| `accessor-write-repaired` | MissingChild at 1:46 | MissingTail at 1:94–1:105 | empty — RED |
| `accessor-repaired` | Found `{ get first(): { child: number; }; set first(value: string); tail: boolean; }` | no issues, not truncated | correct control |

This table applies to all three request modes. In the failed accessor, the
write occurs later in source than the child but is acquired first; public
cause order must follow acquisition, not source sorting. The error remains a
whole failure, not a usable native string or a Partial graph. Expansion never
runs after failed summary; these are summary continuation witnesses across
expansion requests, not graph-traversal defect claims.

`public-red/` records the first assertion RED, run
`vrun-0b0d8e59-68e5-41f3-b6b9-69f6196141ba`.
`public-red-certified/` repeats the identical test and inputs as
`vrun-1b49365d-3ad7-48eb-ba36-5b8a12a4440a`, adding before/after Rust test-binary
hashes to the receipt. Both report nine missing-cause outcomes, not compilation
or setup errors. The second run is a provenance checkpoint, not a different
witness. Each archive holds the exact test source, copied inputs, complete
terminal result, source hashes and all eighteen outcome observations.

The test was then removed from `tests/`. Only the three correct control rows
remain in `tests/type_property_summary_continuation.rs`; no characterization
assertion endorses the known omission. This proof-only increment has no
production GREEN. The lasting controls verify useful independent outcomes,
not the missing behavior. Their added expansion-presence assertions are checked
by the bounded checkpoint.

## Bounded P3b correction

Owner: `presentation.rs`'s complete-summary/property operation, with the existing
shared native preparation/mode operations unchanged unless implementation
reveals a necessary local contract adjustment. The correction must carry
completed preparation/mode recovery into the already existing invocation-local
`SummaryContext::sequence`, render the actual returned clauses, continue to
admitted siblings and admit only at the existing whole-summary boundary.
Retaining recovery only until the end of one property would fix the inner
child example but still omit the sibling: that is insufficient.

Compare two approaches under the Ousterhout skill:

1. **Complete the operation in its current owner.** Let property formatting
   participate in the existing summary sequence. Ordinary callers still request
   one complete summary. Native read/name/mode decisions remain with their
   current owners; Q4 retains row admission, nesting and display policy. This
   hides the recovery protocol and resolves the demonstrated source of lost
   information with the existing completion abstraction.
2. **Caller workarounds.** Catch errors in `present`, graph building or the
   sibling loop and reread child/property types, or prewalk properties to collect
   failures. This exposes lazy ordering and recovery details to multiple callers,
   can invent continuation without an actual value, duplicate cached causes and
   force omitted rows. It increases change amplification and cognitive load.
   Reject it. Replacing Q4 with a truncated diagnostic string likewise merges
   distinct questions and loses product child-identity/budget policy.

The evidence forces the whole-summary recovery boundary and actual-value
continuation, not a particular helper split or parameter list. Either a small
private completion-returning property operation or integration with the existing
context can satisfy it. Keep internal choices open; no presentation-wide API
conversion or generic tracing/recovery framework is justified.

Required preservation and validation for P3b:

- Promote the archived public RED unchanged in substance: the same six rows and
  three modes must pass all primary, ordered-cause, range and omission checks.
  This includes both recovered preparation and recovered mode selection, nested
  property recovery after repairing the mode, and the healthy controls.
- Do not send an outer error with no native value through a continuing sequence.
  Classify established unsupported leaves at the existing child/property
  boundary before consuming a completed value into the sequence, as P1b's
  contract requires. Preserve canonical `PropertyValue` identity and shared
  read versus independent accessor-write issues. An outer invalid demand with
  no completion interrupts; resource/I/O/internal failures terminate and take
  whole-operation precedence. Native source's ability to recover elsewhere
  cannot manufacture a value for those product errors.
- Keep the placeholder's no-read exception, name context restoration, retained
  read, optional/method/accessor gates, raw caches and observation copies.
  Leave the separate placeholder admission branch unchanged in bounded P3b.
  These selected plain identifiers do not prove placeholder-name or computed-name
  recovery reachability. Before recommending a separate change there, its owner
  must obtain a pinned native path and genuine final-query reproduction under
  `AGENTS.md` and the charter's `proof-only` invariant. Preserve the existing
  no-read behavior without claiming this unproved branch needs correction.
- Keep lower-bound/name previews and 512-byte/32-level caps. Rerun existing
  unshown-invalid-child, oversized metadata, recovery rollback and literal-handle
  rollback controls in `tests/type_presentation.rs`. No cap change is proposed;
  existing limit distinctions must remain. Add a focused entered-then-rolled-back
  property recovery test only if the local change exposes a new unpinned path;
  do not expand into unrelated summary sites.
- Preserve unsupported-child identities and permitted outer unsupported leaves
  through summary and expansion using
  `property_failure_edges_distinguish_shared_reads_from_independent_accessor_writes`
  and its existing controls. Do not poison the invocation sequence and then try
  to resume it after converting an outer unsupported error to a leaf.
- Cover all three callers named above. Add a behavior-level graph-label
  reproduction through `Project::type_of` where the root succeeds before
  expansion enters the failed child label; prove its entered acquisitions before
  asserting a correction. Include Q5 compatibility in `tests/constructs.rs` and
  `tests/constructs_cli.rs`, preserving bounded-summary failure conversion and
  public output. Do not claim Q5 or graph-label continuation fixed from the
  existing root-only REDs. New caller-specific behavior expectations need their
  own failing final-query witnesses.
- Before promoting the archived RED or editing existing expectations, audit
  empty-cause assertions on public queries. The follow-up search
  `rg -n 'causes\.is_empty\(\)' tests` finds 23 occurrences in 22 files,
  archived in `review-follow-up/empty-cause-inventory.txt`. This is a starting
  inventory, not a completed semantic classification; also check alternate
  empty-vector/zero-length assertions. For each relevant assertion, trace whether
  failure occurs before summary, in a visited property, in Q5 or in a graph label,
  and distinguish genuine interruption from completed recovery. Retain valid
  empty-cause expectations (including P3a's sole-tail control). Any proposed
  migration must have native acquisition evidence and a genuine public RED;
  list affected files explicitly and run their registered checks before broader
  delivery gates. Do not blanket-update expected causes to the new output.
- Run the dedicated ordinary oracle and explicit property-name, recovery-display
  and reduction compatibility batch, then the bounded Rust presentation/recovery
  checkpoint plus `tests/constructs.rs` and `tests/constructs_cli.rs` during P3b.
  Include any files identified by the assertion audit. Scope each RED/GREEN
  iteration to its single test file. Broader delivery gates belong to the
  implementation workflow.

No fresh resource-limit or computed-name recovery experiment is claimed here.
The source map and unchanged compatibility tests are preservation evidence,
not universal proof of every outer-failure or placeholder path.

## Validation and preservation

| Receipt | Run | UTC start–end (2026-10-27) | Terminal result |
| --- | --- | --- | --- |
| `dedicated-final` | `vrun-1ef757c3-2fd8-43b9-ab88-9ac0d3e4d5e4` | 02:12:31–02:12:41 | Six fresh hook/API rows; 1 oracle test, zero skips |
| `oracle-batch` | `vrun-ced3b9a0-8114-41a4-92c8-af50d2eb5080` | 02:13:16–02:14:59 | Three explicit oracle files; 16 tests, zero skips |
| `public-red-certified` | `vrun-1b49365d-3ad7-48eb-ba36-5b8a12a4440a` | 02:10:29–02:10:38 | Expected assertion RED: nine cause mismatches, nine correct controls |
| `format-certified` | `vrun-38f617b3-0c8b-4174-a494-993c6597ae7c` | 02:20:54–02:21:01 | Registered format passes |
| `rust-checkpoint-final` | `vrun-89357bc9-12d3-480b-b80f-540ae1092d6d` | 02:21:25–02:21:34 | Three explicit Rust files pass, zero skips |
| `lint-final` | `vrun-9990eca9-a867-4b64-b075-bb3ebc6ed41e` | 02:22:12–02:22:20 | Registered full lint passes |

All checks use registered `cctl validate run` commands serially, with explicit
file paths for test/harness work. Receipts under `.cc/temp/p3a/receipts/` save
exact argv, UTC start/end, complete terminal result, exit status and before/after
source hashes. Certified RED and final checkpoints additionally hash native
sources, all cached native overlay/binary files and the relevant Rust test
executables. Final checkpoints also hash the ordinary API package JS and native
API compiler binary. Native source is pristine/pin-verified by the ordinary
harness. `compiler-manifest/` archives the selected overlay source and manifest;
its identity and executable SHA are recorded below. Hashes refer to bytes,
not merely a validation status lookup.

The initial ordinary harness capture failed only an authored diagnostic-count
assertion (two missing names produce two TS2304 diagnostics); the compiler had
returned an ordinary result. The count was corrected without altering compiler
requests or old expectations, and all six rows then passed. Two format checks
reported only the new lasting test's layout; both corrections were made before
the final Rust checkpoint. The first checkpoint also passed, but the repeated
checkpoint binds the proof to the final formatted test bytes. The preliminary
receipts are `dedicated-initial`, `dedicated-capture`, `public-red`,
`format-preflight`, `format-final` and `rust-checkpoint`. `public-red` remains
genuine assertion evidence; `public-red-certified` supersedes it only for
expanded provenance. The certified/final receipts in the table are the final
proof gates.

The first dedicated capture and first RED preceded expanded binary provenance;
final dedicated and certified RED receipts supersede them for that purpose.
The final dedicated oracle is followed by the explicit compatibility batch,
then the bounded Rust checkpoint. Final format passed; a repeated bounded
Rust checkpoint covers the final formatted test, followed by lint. No full Rust suite,
changed-scope harness, raw cargo test or evolving-switch oracle ran.
`product-outcomes.txt` in any later copied native-output directory is the
certified RED observation, not a fresh product execution by an oracle. Fresh
lasting-control evidence is its registered Rust execution.

`final-integrity.json` compares all 6,559 pre-existing nonignored files against
the starting byte hashes. Production `src/`, all existing tests/fixtures/oracles,
and agent distribution surfaces are identical. Only append-only P3a status
paragraphs in `flow-plan.md` and `type-presentation-reduction.md` differ among
those existing files; their original bytes remain prefixes. The new files are
this evidence, the dedicated fixtures/oracle and the correct public controls.
The archived RED matches the executed input inventory exactly; its temporary
test path is absent. No source file was changed during a validation run.
Only documentation/status was written after the final code/asset checks.

The source/observer baseline is unchanged, so no observer equivalence recapture
or directly affected instrumentation suite is required. Native compiler
hashes are stable across final ordinary checks. Rust binary hash changes during
build checkpoints are recorded build outputs, not source drift. Historical P0,
P2a and P2b receipt directories were not edited or recaptured. Final process
inventory is recorded separately; all submitted commands reached terminal
results, and no task-owned compiler, service or validation process remains.
No commit, merge or workflow was created. Format and lint passed at the initial
handoff. The owner has since reported that round-one review passed; the
documentation-only advice follow-up below records the revised handoff.

The shared CLI skill, portable AGENTS block, COMMANDS and CLI reference remain
unchanged from the starting snapshot. This increment changes no CLI operation,
flag, selector, cap, exit/failure code, service behavior or editing contract, so
no agent-distribution or generated package update is required.

No universal Q4 parity, same-evaluator cache proof, production repair or fresh
P2b conformance is claimed. Union formatting, expanded parameter continuation,
enum display, generic Index-origin instantiation, diagnostic wording, N8c
closeout, binder/service advisories, N9, C-N1 and Part V retain their separate
owners, as the P3a charter's non-goals require. The next owner is the public
presentation continuation owner implementing bounded P3b. Passed review of
this proof/design does not claim that P3b is implemented.

## Input and executable fingerprints

| Fixture file | SHA-256 |
| --- | --- |
| `accessor-failed.json` | `364a686bdea9b1854ddb4cd2068c9be3f23674099aca7c2989c4c088489364a5` |
| `accessor-failed.ts` | `f11e954fb7f83e02853d61848b3b7bce9b0bcdf4ea98d1e567900842f4b51ec8` |
| `accessor-repaired.json` | `546af51a75da57c37f8e922351a75fccd963285ba2e9732f3dfe204769b91696` |
| `accessor-repaired.ts` | `baeff37859b9bfe68e3744cb159b9d1ddc2de803bf8d745c96c09ea9f26a61a4` |
| `accessor-write-repaired.json` | `83d9e81a56d525cb2a08f40c629a27046b30e5d7748c58b0d87ed8a1b2f4554a` |
| `accessor-write-repaired.ts` | `635e2199baa90995ec102a79ed184a80c0fa3d777d4ddf6d004a372403e2c104` |
| `globals.d.ts` | `e6d0333545c7870892015cdddb09b38d1e788b37da5f600b186aba8c6c0bf299` |
| `plain-failed.json` | `d86b1a10dcce3161109b40a8c89652e058df898ab783ae36132aecc65b6cb2cb` |
| `plain-failed.ts` | `75fc39f0b4d66a649631a9a56c482db7b313b3ccf84762ec275f355b054f7ee0` |
| `plain-first-repaired.json` | `a71bd986cb68d268b1e7f11b8a11a7785ac2e132e15c02d9b622537e9f61386d` |
| `plain-first-repaired.ts` | `1021172cc34550ae57ef914ced54830eb744fea2b93b652d344ea30ed4c2f909` |
| `plain-repaired.json` | `1e8eb3d20746ed7abc513531d53951367a70408fee38c1f5001c6ffbf8cdcc91` |
| `plain-repaired.ts` | `d55c3788c9d2ee7fdd3e2b7d0c3cadf204fa407655339ebbf71af69141bfd390` |

`tools/type-property-summary-continuation-oracle.test.mjs` SHA-256: `7704ca6601da84a71828b90d0d413135b87c530a98f0afa7283471cc2d3d93bb`.

`tests/type_property_summary_continuation.rs` SHA-256: `8c107dfe59e1c79f9bfe39a7fbdaffbb52f0a6680ec6c785ff41ec1edd75a8d6`.

Native overlay identity: `4061dfcebf9c5c458e69b072d69361580e8002e14bae66a8bb996e8d6b7402a2`.
Native executable SHA-256: `458c15430ea8e30ecada517e0b018d6f8dc8828a89b68e540ab351643d68bccc`.

Archived RED source SHA-256: `d96177cfe0f0aa5c7493386dbd9b4ce241ca58a9e8e634bc9b49f6cf781c3f7b`.


## Round-one optional advice dispositions

The owner reports that P3a passed review. This follow-up changes documentation
only; production Rust, tests, fixtures, observers and historical receipts remain
unchanged. No test-first loop is needed for these nonbehavioral corrections.
No new templates or native observations were added. Earlier validation remains
the evidence for the unchanged executable assets; the follow-up preservation
check and registered format receipt are recorded separately under
`.cc/temp/p3a/receipts/review-follow-up*`.

- **run-5fdf87a0-bb01-4f6e-a18a-d9ff5697e67e.property-continuation-proof:round:1:reviewer-1:1 — addressed.** Named all three summary callers and their separate invocation sequences. Added Q5 compatibility files and a required graph-label final-query reproduction to the P3b validation plan; P3a itself still proves only the root-summary mismatch.
- **run-5fdf87a0-bb01-4f6e-a18a-d9ff5697e67e.property-continuation-proof:round:1:reviewer-1:2 — addressed.** Removed the recommendation to change placeholder admission. Bounded P3b leaves that branch unchanged; a separate correction requires pinned native and public-query evidence first.
- **run-5fdf87a0-bb01-4f6e-a18a-d9ff5697e67e.property-continuation-proof:round:1:reviewer-1:3 — addressed.** Cited the passing public diagnostic read/write/tail controls and traced their shared preparation/mode operations and completion chaining. The Q4 RED alone is explicitly insufficient to distinguish recovery from outer failure.
- **run-5fdf87a0-bb01-4f6e-a18a-d9ff5697e67e.property-continuation-proof:round:1:reviewer-1:4 — addressed.** Recast the retained-read behavior as current Q4 product design and cited the task’s native-only-traversal carve-out. Preserved diagnostic multiplicity and prohibited deduplication of actual public-summary acquisitions.
- **run-5fdf87a0-bb01-4f6e-a18a-d9ff5697e67e.property-continuation-proof:round:1:reviewer-1:5 — deferred.** Captured the current 23-hit/22-file inventory and made semantic classification and evidence-based expectation migration an explicit pre-promotion P3b gate. The complete audit belongs before the implementation changes behavior; no assertion migration or completed semantic audit is claimed by this documentation-only follow-up.
- **run-5fdf87a0-bb01-4f6e-a18a-d9ff5697e67e.property-continuation-proof:round:1:reviewer-1:6 — addressed.** Named dedicated-initial, dedicated-capture, public-red, format-preflight, format-final and rust-checkpoint as preliminary receipts, and distinguished genuine RED evidence from its later provenance certification.


Follow-up verification: registered format passed as
`vrun-f739d548-7f6f-411c-97bb-26ab8283f6a7`, with stable before/after input hashes.
`review-follow-up/integrity.json` verifies that only the three documentation
files changed from this follow-up's starting snapshot; all production, test,
fixture and oracle bytes are unchanged, and the archived failing test remains
absent from `tests/`. Behavioral suites were not repeated for prose changes.
Historical receipts remain intact; no new compiler probe, service or workflow
was started. The final disposition wording and this verification paragraph were
written after format; no executable input changed after that check.
