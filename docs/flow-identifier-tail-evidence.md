# N8d1: identifier completion after the ordinary analysis limit

Status: evidence increment, uncommitted, 2026-10-26, above `1d20353` and the
preserved N8c-facts candidate. Round-one review passed; optional advice dispositions
are recorded below. **A public mismatch is confirmed.** The selected
identifier's later index dependency is absent from the final error's ordered
causes. This is not a successful-type discrepancy or a compiler termination.
No production Rust is changed. This document proposes a small follow-up;
it does not implement or claim review acceptance of that correction.

The operating envelope is the existing local, single-operator CLI/service
(`ENVELOPE.md`). The governing rules are `AGENTS.md`'s single owner and final-query
proof requirements, the N8d plan and the identifier-tail charter. N9 and
capability F remain incomplete. Native-failure/transport, diagnostic/display,
generics and Part V work remain outside this increment.

## Owner inventory and the actual boundary

Pinned TypeScript source is 7.0.2, commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`.

| Question | Native owner and production path | Existing Rust owner |
| --- | --- | --- |
| Identifier setup and completion | `checker.go::checkIdentifier`: narrowed symbol, assignment kind, initial type, flow call, automatic non-null conversion, operation-target question, automatic/used-before-assigned cases, compound-assignment base type | `evaluation/reads.rs::check_identifier_completion` |
| Already-disabled flow invocation | `flow.go::getFlowTypeOfReferenceEx` **returns `errorType` before looking up flow** when `flowAnalysisDisabled` is already true | `reads/reference.rs::flow_type_of_reference_completion` has that same early-out; access, indexed-access, before-use, narrowed-read, class-check and signature-predicate callers use this owner directly; variable and this callers use its admitting wrapper |
| First depth-limit producer | `getTypeAtFlowNode`, at recursive depth 2000, sets the flag, reports TS2563 and returns `errorType` | `reads.rs` continuation interpreter and `native_flow_depth_error`; this is native semantic recovery, not a product budget |
| Completed flow's own tail | `getFlowTypeOfReferenceEx` finalizes evolving arrays, possibly asks its operation-target question, then handles unreachable/non-null parents | `read_flow_inner_completion`; its error-type return is separate from identifier completion and is not the defect proved here |
| Operation target | `flow.go::isEvolvingArrayOperationTarget`, using `getReferenceRoot`, asks ordinary `getTypeOfExpression(index)` for an element-assignment receiver | `reads/evolving.rs::is_evolving_array_operation_target_completion`; ordinary expression completion, then number-like assignability |
| Target syntax and assigned values | `GetAssignmentTarget`/`IsAssignmentTarget`, `getAssignmentTargetKind`, `getInitialOrAssignedType`, access syntax | `syntax/assignment.rs`, `reads.rs::assignment_kind`, `source/reads.rs::array_operation_syntax`, `source/access.rs::AccessRecipe`, `source/assignments.rs::assignment_type_recipe` |
| Recovery propagation and admission | Native retains its actual recovery type and continues ordinary callers | `model/completion.rs::NativeSequence` and `NativeCompletion`: ordered acquisitions continue with native values; `admit` rejects recovered answers. `DemandError::append_failure` retains order; product whole-operation failures still dominate |

The production caller inventory is `evaluation/access.rs`,
`evaluation/indexed_access.rs`, `reads/before_use.rs`, `reads/narrowed.rs`,
`type_checks/classes.rs` and `signatures/predicates.rs` for the completion entry;
`evaluation/variables.rs` and `evaluation/this.rs` reach it through
`flow_type_of_reference`, which admits the completion. This list was checked
against both entry-point names after review; N8d2 should repeat that search when
choosing compatibility coverage for its actual diff.

The identifier caller currently bypasses the shared flow-reference owner. After
initial-type setup, `reads.rs` checks `analysis_disabled` and **returns from the
identifier operation**. When its own flow call first reaches the limit, however,
the caller reads the recovered completion and still runs the identifier tail.
These are different paths. The valid native flow-operation early-out must remain;
removing every error-type early-out would conflate ownership and weaken the model.

The operation-target index is an ordinary expression acquisition. The distinct
array-mutation owner uses a context-free index question; substituting that owner
would change the question and would not correct this defect.

## Bounded matrix and exact inputs

The dedicated descriptor is
[`fixtures/types/flow-identifier-tail/cases.json`](../fixtures/types/flow-identifier-tail/cases.json).
The ordinary test is
[`tools/type-flow-identifier-tail-oracle.test.mjs`](../tools/type-flow-identifier-tail-oracle.test.mjs).
It reads, but does not modify, the first four cases from the established
`fixtures/types/flow-families/depth/cases.json`: guards 1999/2000/2001 and flat
4000 assignments. Its old goldens are neither rewritten nor recaptured.

There are exactly three new families, each at 1999, 2000 and 2001 guards and
4000 flat unrelated assignments, in strict and loose profiles: 24 new cases
plus eight existing controls = **32 source/profile queries**. Each case runs
one observed hook, one hook without the phase markers, and one API oracle,
each with a fresh checker. The test compares the two hooks' ordered acquisition
streams, diagnostic codes and failure observations, and both hooks' native
summary/errorType with the API. There is no cross-request priming.

The exact template (the descriptor owns newlines and spelling) is:

```ts
export function tail(index: number): void {
let other: any;
const seed: number = 1;
// Repeat `if (other) throw 0;` 1999, 2000 or 2001 times;
// or repeat `other = 1;` 4000 times instead.
const receiver = seed;
/*#query*/receiver[index] = 1;
}
```

Only the last statement varies: `receiver[0] = 1` (simple),
`receiver[index] = 1` (dependent), or `receiver!` (non-null, non-target control).
The selected node is the identifier `receiver`, not the entire assignment or
non-null expression. Its inferred type is not automatic; this non-null control
separates target scheduling, and does not prove the automatic-non-null branch.
No array type is required: native asks the target question for every eligible
identifier, independently of the receiver's declared type. The syntax is
ordinary; demand-only query diagnostics are not a whole-file semantic check.

Options are exactly `{"compilerOptions":{"strict":true|false,"noLib":true},
"files":["flow.ts"]}`. For new families with N repeated lines, receiver selection
is `flow.ts:N+5:11`, initializer `seed` is `N+4:18`, and dependent `index` is
`N+5:20`. At 2000, these are `2005:11`, `2004:18`, and `2005:20`.
The saved evidence includes UTF-8 byte offsets, one-based UTF-16 positions,
full generated source/config bytes, request options, captured input hashes,
complete ordered acquisitions and before-summary observations.

| Inputs (both profiles) | Maximum native flow depth | Native result | Ordinary diagnostic codes |
| --- | --- | --- | --- |
| Existing 1999 guards | 1999 | `string \| number`, not errorType | Initialization TS2318 only |
| Existing 2000/2001 guards | 2000 | `any`, errorType | Initialization TS2318, then one TS2563 |
| Existing flat 4000 | 0 | `string`, not errorType | Initialization TS2318 only |
| Three new families, 1999 guards | 1999 | `number`, not errorType | Initialization TS2318 only |
| Three new families, 2000/2001 guards | 2000 | `any`, errorType | Initialization TS2318, then one TS2563 |
| Three new families, flat 4000 | 0 | `number`, not errorType | Initialization TS2318 only |

Exact code arrays contain ten TS2318 entries in strict mode, eight in loose
mode, followed by TS2563 only for the limit cases. The ordinary oracle asserts
those arrays. `demandFailures` is `['error_type']` at the limit and empty otherwise:
that existing observer records the depth producer, not one entry per later
errorType consumption. Later recovery is proved by phase/result acquisitions.
TS2563 is a normal diagnostic. Every matrix request returned an ordinary result.

## Same-request evidence and instrumentation limits

In the dependent 2000 case, the ordered observations before summary are:

1. The selected receiver enters `checkIdentifier` while enabled. Its inferred
   symbol type acquires the initializer `seed`.
2. `seed` enters the flow operation while enabled, reaches depth 2000 and
   completes its identifier tail with errorType and the disabled flag set.
3. The receiver enters the flow operation **already disabled** in that same
   checker, receives errorType, and reaches its identifier tail and target check.
4. That target check acquires the independent typed parameter `index`: its
   declared symbol type is `number`, then its own flow entry is already disabled
   and its expression completion is errorType. Receiver completion follows it.

The simple family instead acquires the numeric literal after the receiver's
target check. The non-target control acquires no expression after that check.
Under-limit and flat cases keep all corresponding flow-entry flags false.
This proves the later-flow-entry premise even though the selected receiver's
outer `checkIdentifier` entry precedes the initializer's first-limit read.
The dependent `index` additionally enters `checkIdentifier` itself after disablement.
Separate `Project::type_of` calls reset request state and are not used to establish
any of these orderings.

The existing hook acquisition stream already records symbol, type-node and
expression enter/exit results. It lacked the disabled-state phase. The only new
instrumentation is opt-in `inspectIdentifierTail` in `tools/type-oracle.mjs`:
four marker sites (`identifierEnter`, post-flow `identifierTail`, `flowEnter`,
`targetEnter`) append existing-counter/observation entries with the current
acquisition count, node spans, disabled flag and already-returned errorType
identity. It allocates no compiler IDs, resolves no symbols, demands no types,
resets no state, and changes no branch or return. Default overlays stay unchanged.
The pinned compiler checkout and hook fixture files are unchanged.

The phase-disabled hook is generated from identical compiler source except for
these observational insertions. All 32 observed/plain comparisons preserve
ordered acquisitions, diagnostics, recovery observations and final summaries.
This is bounded evidence plus an insertion audit, not proof of equivalence for
all compiler inputs. Normal termination handling was neither changed nor tested
with exceptional inputs.

## Genuine final-query RED

Registered command:

```sh
cctl validate run test --queue-if-busy --require-match -- tests/type_flow_identifier_tail_repro.rs
```

Run `vrun-9da1edf1-142a-4e8e-a32b-119902721489` failed on the **missing final
ordered cause**, after compiling and completing all 64 public calls (32 cases,
expansion false/true). It did not fail on setup, imports, a helper assertion or
compiler termination. The saved test checks admission, primary path/position,
reason, ordered causes and omitted-cause metadata; it records every final result.
The complete test is preserved at
`.cc/temp/n8d1/receipts/product-red/type_flow_identifier_tail_repro.rs` (copy it
back to `tests/` to run, so its relative `include_str!` paths resolve). Its two
descriptors are preserved repository inputs, and complete generated TypeScript
sources/configs are saved with the oracle evidence. The temporary integration
file was removed from `tests/` after its receipt; there is no newly failing
checked-in test or characterization test that blesses this omission.

| Observable | Expected from native acquisition order and existing admission contract | Current final Project result |
| --- | --- | --- |
| Category, simple/dependent/non-null at limit | Whole `InvalidSemantic`, `error_type`; expansion must not yield a partial graph | Same |
| Primary dependency at 2000 | Initializer `seed`, `flow.ts:2004:18` | Same |
| First later cause | Selected receiver, `flow.ts:2005:11`, `error_type` | Same |
| Dependent family's next cause | Index, `flow.ts:2005:20`, `error_type` | **Absent** |
| Simple/non-null later causes | Receiver only | Same |
| Omitted-cause metadata | None | None; this is an unacquired dependency, not output truncation |

The RED identifies exactly eight mismatches: dependent × 2000/2001 ×
strict/loose × expansion false/true. All other asserted failure sequences match.
The 32 healthy public calls return `Found` without issues, and their recorded
summaries match the native rows. The 32 limit calls remain whole semantic errors.
This evidence does not propose weakening that failure policy.

The native and product TypeScript sources are byte-identical. Their tsconfig
objects have identical keys and values, but their serialized config bytes differ
in key order: the Node oracle uses `JSON.stringify`, while the RED's
`serde_json` object serialization sorts keys. Config-byte identity is not claimed;
this ordering difference does not change the compiler options.

The public primary dependency location is not the compiler diagnostic span.
Native `reportFlowControlError` locates TS2563 at the containing block's first
statement token; the existing hook records diagnostic codes, not diagnostic
ranges. The product's established contract locates the failed semantic acquisition
(`seed` here). No diagnostic range parity is claimed. Product work, memory and
output budgets remain different failure categories; the existing diamond control
in `type_flow_limits.rs` separately retains its product `OutputLimit` expectation.
No new product-budget experiment was introduced.

## Proposed next workflow: one owner, continued caller

Recommend a bounded N8d2 correction, subject to review, in the existing identifier
owner. Compare the two possible repairs:

- Keeping the duplicate disabled check but assigning its recovered value instead
  of returning would be small, but retain two owners of the same native decision.
- Route identifier flow acquisition through the existing
  `flow_type_of_reference_completion`, then run the existing identifier tail.
  This removes duplicate knowledge and preserves the valid flow early-out.

Choose the second (Ousterhout information hiding and complete operations), but
preserve the attachment contract before rerouting the caller. The original
illustrative snippet passed `read_flow.flow.map(Into::into)` into the shared
owner's optional `flow` field. It is withdrawn as a drop-in implementation:
those two `None` values mean different things.

- `value_reference_flow(file, anchor, in_type_query)` selects the identifier's
  captured attachment through its lexical reference. A resolved absent flow
  currently produces `declared` when analysis is enabled.
- `flow_type_of_reference_completion` interprets `flow: None` as a request for
  `reference_flow_node` / `flow_node_of_node` lookup. It is not an explicit
  resolved-absent attachment.

**N8d2 owns this prerequisite:** either prove that the two lookups agree for
all identifier positions, including type-query positions, or pass a resolved
attachment that explicitly distinguishes absent flow from a requested lookup.
Absent that proof, use the explicit resolved-attachment approach. Do not rely
on the current optional field to preserve resolved absence. This increment
establishes neither lookup equivalence nor an implementation of that contract.

The shared flow owner must still check already-disabled state before either
attachment lookup or the declared-type fallback. With analysis enabled, a
resolved absent attachment must preserve the declared result. In both cases,
the identifier caller consumes the flow completion and runs its existing tail;
absence must not create another early return from `checkIdentifier`.
Preserve the existing initial-type setup, automatic/used-before-assigned and
assignment-kind ordering. Leave the flow interpreter's own completion rules,
depth threshold, public reasons and `NativeCompletion` admission unchanged.

Next-workflow tests: promote the genuine final-query reproduction, with native
summary assertions for healthy rows, and make its ordered-cause RED green.
Retain all 32 source/profile cases and both expansion modes. Run the dedicated
oracle and its explicit limit/identifier batch; scope Rust checks to the new test,
`type_flow_limits.rs`, `type_identifier_completion.rs`, plus the shared-owner
access/evolving compatibility tests warranted by the actual diff. The correction
owner also owns absent-flow/type-query/alias attachment coverage and engine
format/lint. This proof increment applies no correction and claims no green
production-fix test.

## Validation and provenance

Every validation used `cctl`, serially, with stable inputs and a terminal receipt.
Receipt directories under `.cc/temp/n8d1/receipts` contain exact argv, UTC
start/end, terminal output/run ID and before/after transitive repository hashes.
Final runs additionally hash the canonical validation wrappers, semantic API/native
compiler package and the plain/observed compiled-hook overlays and binaries.
The compiler manifests bind all overlay hashes, Go environment and pinned source
commit. Captured input hashes in each native result bind source/config bytes.
Historical receipts and old fixtures are preserved.

- `oracle-observer-red`: the new phase assertion failed as intended, after an
  ordinary typed diagnostic result; this was instrumentation TDD, not product RED.
- `oracle-observer-green`: all three 2000-guard family probes passed.
- `oracle-matrix`: an initially overbroad expectation of ten noLib initialization
  diagnostics failed in loose mode (which has eight). The native result was
  ordinary. The profile-specific expectation was corrected from saved evidence.
- `oracle-matrix-codes`: all 32 rows passed; raw evidence is archived in its
  receipt's `evidence/` directory.
- `product-red`: the genuine final-query missing-cause RED above; exact bytes and
  all 64 results are preserved in that receipt.
- `oracle-final-single`: strengthened exact code, summary and acquisition-order
  assertions pass: `vrun-02e57648-9002-45f6-af5d-f7f750178143`,
  2026-10-26 23:03:31.682474–23:04:26.944031 UTC, one test, zero skips.

Final terminal checkpoints:

- `oracle-final-batch`: `cctl validate run harness-test --queue-if-busy
  --require-match -- tools/type-flow-identifier-tail-oracle.test.mjs
  tools/type-flow-limits-oracle.test.mjs
  tools/type-native-identifier-completion-oracle.test.mjs`;
  `vrun-37a81ea2-1b09-49e1-a66d-432e0853691a`,
  2026-10-26 23:07:27.968451–23:08:15.503344 UTC: **8/8 pass, zero skips**.
  These are the directly affected ordinary identifier/flow compatibility tests;
  no general tracing or transport tests are substituted for them.
- `rust-checkpoint`: `cctl validate run test --queue-if-busy --require-match --
  tests/type_flow_limits.rs tests/type_identifier_completion.rs`;
  `vrun-934026ab-6edc-4ac6-9f78-51f4c002d7e6`,
  2026-10-26 23:08:23.698392–23:08:26.493793 UTC: **pass, zero skips**.

The existing workflow definition (revision 1, saved as
`.cc/temp/cctl-artifacts/n8d1-definition.json`) schedules engine **format/lint**
and blocking **Opus xhigh** review after this candidate is returned. Those verdicts
were pending at the original handoff. The owner subsequently reported round-one
review passed; this documentation follow-up does not invent additional check receipts. No additional workflow is launched. No full Rust suite, changed-scope harness, N8c draft test/script,
compiler-termination case or unrelated semantic family is part of this evidence.

## Remaining owners and limits

N8d2 owns the proposed production correction and green final-query proof. The
current workflow's Opus 5.5 xhigh review passed, as reported by the owner.
The four optional advisories are addressed or explicitly assigned below. N8c's existing closeout owner
retains transport/native-failure and evolving-switch disposition work. P work
retains diagnostic/display and generic obligations; C-N1 retains performance,
N9 failure-vocabulary/distribution retirement, and Part V value-flow work.
No new owner or approval is inferred for those deferred tasks.

## Invariant audit at handoff

`.cc/temp/n8d1/receipts/invariant-audit.json` binds these checks to the candidate:

- `normal-diagnostics`: every saved native row is `observed`, with the exact
  normal diagnostic/result assertions above; only named ordinary oracle files
  occur in receipts. No process-termination handler was modified.
- `one-owner`: inventory includes both the native flow early-out and its existing
  Rust owner; the proposed caller change reuses that owner. Only four opt-in
  observational insertions and their recording helper were added to the oracle.
- `proof-not-fix`: every pre-existing `src/` hash matches the start snapshot;
  the genuine RED and complete temporary test are retained outside `tests/`.
- `preserve-failures`: all 32 limit public calls are whole `InvalidSemantic`
  errors in the saved final results, including expansion; the discrepancy is
  the missing last cause, not permission for partial success.
- `bounded-work`: exactly three new families and 32 native case/profile rows;
  existing fixture/test hashes match. Stripping only the two N8d1 opt-in overlay
  insertion blocks reproduces the starting `type-oracle.mjs` hash, including all
  unrelated partial transport work. Only that tool and the two status documents
  differ among pre-existing files; new files are the descriptor, oracle test and
  this evidence. All submitted checks terminated and inputs stayed stable.


## Round-one optional review advice

All ids below have prefix
`run-f8244794-9ba5-4a4c-b199-8b8a1ef7d1d5.identifier-tail-proof:round:1:reviewer-1:`.
The evidence result and production scope are unchanged. This follow-up changes
only this document and the concise plan/design status; no runtime test is rerun
for prose-only changes. Historical receipts and the original invariant audit
remain immutable. The follow-up preservation check is saved separately under
`.cc/temp/n8d1/review-advice-round1/`.

| Advisory id suffix | Disposition | Action or follow-up owner |
| --- | --- | --- |
| `1` | **addressed** | Withdrew the drop-in snippet and made the two absence meanings explicit. N8d2 must prove both attachment lookups agree for every identifier, including type queries, or preserve resolved absence explicitly in the shared owner's input. The disabled-state check must retain precedence over absent-flow fallback. The prerequisite is documented, not claimed proven. |
| `2` | **deferred** | Owner: **P diagnostic/display**. Distinguish first reaching depth 2000 from encountering already-disabled analysis in the human-readable message. Both currently use `native_flow_depth_error`; keep `error_type`, recovery order and whole-failure admission unchanged. Message changes are outside this charter's diagnostic/display non-goal and must follow the repository's message-change requirements. N9 may coordinate vocabulary work but is not a second owner of this wording decision. |
| `3` | **addressed** | Completed and verified the inventory with `type_checks/classes.rs` and `signatures/predicates.rs`, and distinguished direct completion callers from variable/this callers through the admitting wrapper. N8d2 chooses compatibility scope from the complete live inventory. |
| `4` | **deferred** | Owner: **N8d2**, when promoting the oracle. Move writable evidence to a task-independent test-owned name, update its audit/consumers, and validate that relocation through the registered single-file oracle. Keep the archived N8d1 receipt evidence unchanged. Also recorded that source bytes match while semantically identical tsconfig objects differ in serialized key order; config-byte identity is not claimed. |
