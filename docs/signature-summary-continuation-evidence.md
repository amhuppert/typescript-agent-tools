# Public signature-summary continuation: P4a proof and P4b contract

P4a establishes a bounded public mismatch, with production Rust unchanged.
Eight source templates in two families yield 15 genuine final-query cause
assertion failures and nine correct outcomes across summary-only, expansion
at depth zero, and expansion at depth two. The temporary failing test is
archived and removed. P4b must complete the existing signature-summary
operation through **expansion, parameter display and return display**; changing
only `ExpandedSignature` cannot satisfy this proof.

This is proof/design evidence, not an implemented correction or a claim that
capability F is complete. Accepted P2b, N8d2 and P3b remain baseline. Their
proof does not establish signature continuation. The user explicitly authorizes
this proof increment; historical proposal-only ticket wording does not override
that instruction. The run charter and AGENTS.md govern failure semantics;
`type-presentation-reduction.md` governs native/public display differences.

## Envelope and bounded selection

`ENVELOPE.md` describes a local single-author CLI and serialized per-project
service, with request-local semantic state and large-project latency/memory
constraints. A failed query costs the author's time. This correction needs no
new service, protocol, cache, persistent state, retry, public option or generic
tracing framework. Hostile source stays subject to existing resource limits.

The dedicated, task-independent assets are
`fixtures/types/signature-summary-continuation/` and
`tools/type-signature-summary-continuation-oracle.test.mjs`. Every source has
its own config. All use strict, noLib and noEmit with the same compatible
minimal globals, including Array. These required, nongeneric parameters have
no optionality-dependent branch; loose/exact/eleven-profile multiplication
would not isolate this question. No source template beyond the eight below
was executed. Common globals/config plumbing is not a candidate template.

Source selection followed the existing expanded-parameter, parameter-name and
signature tests and the native-expanded-parameters README's sixteen controls.
The raw family isolates rest recovery, then parameter recovery, then return
recovery. The tuple family checks actual expansion instead of fallback. The
eighth raw-family control isolates return-to-next-overload continuation after
healthy rest expansion; it is not a third expansion family. Exploration stopped
once these queries distinguished all three relevant admissions.

| Template | Declaration shape (query is `/*#query*/f`) | Native summary | Intended public acquisitions, in order |
|---|---|---|---|
| raw-failed | `f(p: P, ...s: S): R` | `(p: P, ...s: S) => R` | S, P, S, R |
| raw-rest-repaired | `f(p: P, ...s: number[]): R` | `(p: P, ...s: number[]) => R` | P, R |
| raw-parameters-repaired | `f(p: string, ...s: number[]): R` | `(p: string, ...s: number[]) => R` | R |
| raw-repaired | `f(p: string, ...s: number[]): boolean` | `(p: string, ...s: number[]) => boolean` | none |
| tuple-failed | `f(p: P, ...s: [a: A, b: number]): R` | `(p: P, a: A, b: number) => R` | A, P, R |
| tuple-argument-repaired | `f(p: P, ...s: [a: string, b: number]): R` | `(p: P, a: string, b: number) => R` | P, R |
| tuple-repaired | `f(p: string, ...s: [a: string, b: number]): boolean` | `(p: string, a: string, b: number) => boolean` | none |
| raw-return-tail | `f(...s: number[]): R; f(q: Q): boolean` | `{ (...s: number[]): R; (q: Q): boolean; }` | R, Q |

All declarations are `declare function`; no body checking or predicate inference
is required. Native useful strings with invalid dependencies remain **whole
product failures**, never Found or Partial. Missing names are separate failures;
S's repeated acquisition is the same cached dependency read twice.

## Owner and caller map

Native references are to TypeScript Go 7.0.2 commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, ordinary fresh baseline requests.
The pinned source is unchanged.

| Native question | Product owner and actual public path | Evidence / boundary |
|---|---|---|
| Root expression `f`, `getTypeOfSymbol`; signature inventory / `getSignatureFromDeclaration` | `Project::type_of` selection → evaluator expression/value owners → structural member/signature inventory; `signatures.rs::signature_completion` / `signature_from_declaration_completion` | Root acquisition returns a function identity; signature factory records lazy parameter and return questions. Initial function acquisition is not parameter expansion. Existing signature inventory is not replaced. |
| `getExpandedParameters` (`nodebuilderimpl.go:1906`), raw rest-symbol read | `presentation.rs::summary_parts`, `ExpandedSignature` → `signatures/expanded.rs::expanded_parameters_completion(..., true, ...)` → `demand_completion(rest.value_type)` → `property_raw_type_completion` and canonical raw symbol cache | A completed recovered parameter list exists. The public `.admit()` rejects it before formatting. No-rest public signatures bypass `ExpandedSignature`; native full display still calls its expansion helper. |
| Tuple arguments before labels; `getTupleElementLabel`, duplicate names | `expanded.rs::expand_tuple_parameters_completion`, `tuples.rs::get_type_arguments_completion`, then `tuple_parameter_element_name` and source binding-label owner | Fixed tuple rows acquire A while obtaining raw s's tuple type, before the later cached argument lookup and labels. They do not prove a separately recovering deferred argument lookup. |
| Synthetic symbols and actual computed types; `createArrayType` for rest elements | `create_parameter_symbol`, `set_property_value_state(Installed(value.clone()))`, `synthetic_parameter_value` | Fixed A is stored as its actual error TypeId in a clean synthetic computation, not with the expansion prefix's recovery. No rest-array construction occurs in these fixed tuple rows. Synthetic rest-array recovery remains unproved. |
| `signatureToSignatureDeclarationHelper` (`:1786`), expansion before interior-variadic fallback | `signature_display_parameters`, `signature_parts_for_parameters` | Interior variadic chooses the original list only after expansion. Existing sixteen native controls cover this rule; no new recovery witness for it. `skip_union_expanding=true` retains union-of-tuple fallback. |
| `symbolToParameterDeclaration` (`:1648`): type before name | `SummaryPart::Parameter` → `summary_demand` → `Evaluator::demand` → `demand_completion(...).admit()`; then `summary_at` and `summary_parameter_name` | P is actual recovery with a value. After healthy expansion, its admission independently prevents s/a/b and R display. Raw S would be read again through its original symbol; synthetic a has a clean installed error TypeId, so it does not replay A recovery. |
| `parameterToParameterDeclarationName`, binding syntax | `native_display/binding_names.rs::summary_parameter_name`, shared clone worker | Entered names here are identifiers or synthetic names and clean. Its separate admission is not proved defective; computed/pattern-name continuation stays separate. Preview name work is not parameter-type acquisition. |
| `serializeReturnTypeForSignature`; `getReturnTypeOfSignature` and predicate question | `SummaryPart::SignatureReturn` → `type_predicate_of_signature`; `SignatureReturnOperand` → `get_return_type_of_signature` → completion `.admit()` | Explicit nonpredicate annotations yield clean predicate None without checking R. Return R is actual recovery, not an outer error. The return-tail row proves that its admission loses later Q. Predicate continuation is not established here. |
| Internal native diagnostic rendering | `evaluation/native_display.rs::diagnostic_signature` | Already composes expansion, parameter rendering and return with `NativeCompletion::and_then`; it is a separate renderer. P2b is baseline, not this proof. |
| Public root/Q5 complete spelling | `present` and `bounded_summary` → `complete_summary` | Q4 root is directly reproduced. `constructs.rs` calls bounded_summary for target, instance, contextual type and alternatives. Same owner applies, but no new Q5 execution is claimed. |
| Graph node/omitted-edge label | `Graph::skeleton` and omitted-edge label → `graph_summary` | Independent invocation-local sequence. Structurally applicable; failed root summaries stop before graph execution in these witnesses. Healthy expanded controls verify original p/s graph inventory, not a failing child-label reproduction. |

The same-question rule matters here: public Q4 retains one parameter type read
per displayed parameter. Native full declaration display is not a mandate to
copy every diagnostic-only traversal. Unlike the P3a plain-property extra native
read, the second S read is an existing public operation: expansion consumes
`value_type`, then `SummaryPart::Parameter` consumes `display_type`, which is
that original parameter's same raw demand for these required parameters.
There is no optional transform, caller reread or deduplicated list.

## Native phases and observations

Each row has three independent ordinary requests: the hook with the new phase
observer, the same hook with only that observer disabled, and the public API.
Each uses one fresh checker; no diagnostics-first history or reused checker.
The API request has `properties: false`, eliminating its separate property
traversal. Exact source, config text/path, query file/line/column, request flags,
input hashes, phase snapshots and complete answers are archived for every row.
Existing expression, acquisition, display-cache, reduction and diagnostic
boundary observations remain enabled. No process-failure experiment ran.

The existing acquisition stream identified values but could not delimit the
selected expansion versus parameter and return serializers. The narrowly
opt-in `inspectSignatureContinuation` adds only three deferred entry/exit
callbacks to `getExpandedParameters`, `symbolToParameterDeclaration`, and
`serializeReturnTypeForSignature`. It is nested under the existing
`inspectDiagnosticContinuation` observer and reuses its offset snapshots.
It reads no semantic getter, allocates no compiler identity, changes no return,
branch, cache, flag, resource or process handling, and adds no demands. It adds
no new Go fixture logic or generic framework. Default requests insert none of
these three callbacks.

For **all eight rows**, the dedicated ordinary test compares every existing
output field after removing only the extended boundary stream/counter, then
separately compares all original string/node boundaries after filtering out the
three new operations. Acquisition types/IDs, flags, diagnostics, cache/reduction
observations, before-summary snapshot, input hashes and final results match.
This is bounded plain/observed equivalence, not universal instrumentation proof.
`observer-equivalence-builds.json` additionally verifies that the plain and
observed native overlay sets differ only by the three deferred callbacks in
nodebuilderimpl.go; every other overlaid file is byte-identical. Both complete
overlay sets/manifests are archived under `compiler-manifests/`. Instrumentation
is nonsemantic scaffolding; its proof is equivalence, while the behavioral
recommendation is pinned by the separate failing Project query test.

Every `beforeSummary` has four events: expression entry, f-symbol entry,
f-symbol exit, expression exit. Both exits are clean, and diagnostic codes are
empty. No parameter or return is read in that initial root acquisition. Native
structural display obtains the signature inventory before expansion; the
source-mapped factory installs lazy questions and contributes no events on
these rows. The phase observer does not separately instrument that factory.
The outer summary string begins at acquisition offset 4. There is exactly one
string interval per row, no internal diagnostic string before it or nested in
it, and no later helper property traversal. Diagnostic codes after summary
corroborate the acquisitions; they do not prove recovery by themselves. The
API's optional diagnostic enumeration happens after its returned summary;
those whole-program diagnostics are recorded but are not phase/order evidence.

Offsets below are zero-based acquisition event offsets, intervals end-exclusive.

| Row | Expansion | Parameter rendering | Return rendering / later overload |
|---|---|---|---|
| raw-failed | [4,8): raw s reads S; error-type symbol exit 7 | p [8,12), s [12,14); s exit 13 has exactly the same type ID as exit 7 | R [14,16) |
| other raw single signatures | [4,10): raw s obtains number[] | p [10,14), cached s [14,16) | R/boolean [16,18) |
| all fixed tuple signatures | [4,16): raw s obtains tuple; element annotations evaluated inside that read | p [16,20), synthetic a [20,22), synthetic b [22,24) | R/boolean [24,26) |
| raw-return-tail | first [4,10); second no-rest [14,14) | s [10,12); second q [14,18) | first R [12,14); second boolean [18,20) |

For tuple-failed, A's annotation exit is 8 and the named-tuple wrapper exit is
9: two nested returns from one acquisition chain, not two independent failures.
Raw s's tuple identity exits cleanly at 15 while carrying the failed argument
dependency in the product completion. Synthetic a exits at 21 with the same
error-type identity as A, no declaration position, and no new annotation lookup.
The port stores `NativeCompletion::clean(ty)` for a fixed synthetic element;
argument-prefix recovery belongs to the expansion invocation. Thus intended
product causes are A, P, R, **not** A, P, A, R. In contrast raw-failed's original
s symbol replays its installed recovered completion when parameter display asks
it again: S, P, S, R is required. No cause-deduplication policy is introduced.

The current public path actually stops at different points:

| Rows | Entered public admission and result | Not entered after it |
|---|---|---|
| raw-failed, tuple-failed | Expansion returns an actual list with recovery S/A; `.admit()` fails | All parameter type/name and return rendering |
| raw-rest-repaired, tuple-argument-repaired | Expansion clean; first parameter P returns an actual recovered TypeId; `demand` admits | P's name, later parameters and return |
| raw-parameters-repaired | Expansion, parameters/names and predicate-None clean; return R completes with recovery and is admitted | No later clause exists; current sole-R failure is correct |
| raw-return-tail | First expansion, s type/name and predicate-None clean; return R completes with recovery and is admitted | Second overload's Q parameter and boolean return |
| raw-repaired, tuple-repaired | All entered summary questions clean | No recovery interruption |

Thus downstream reads in the failed expansion rows are native evidence plus
source-mapped product obligations, not a claim that current Rust already ran
past its early admission. No selected unresolved name is a legitimate outer
error without a value: existing native completion owners retain the error type
or tuple/list value. Unsupported name syntax, failed metadata/resource/I/O and
other outer errors retain their separate contracts, without a fabricated
witness or fallback in this increment.

No candidate failed to return an ordinary compiler result. The tuple candidate
settles continuation after recovered raw tuple acquisition; it does not establish
late tuple-argument recovery, synthetic rest-array recovery, interior-variadic
recovery or union-alternative expansion. Those source branches remain separate
proof obligations, not inferred bugs.

## Final public query evidence

The temporary integration file was
`tests/type_signature_summary_continuation_red.rs`. It called real
`Project::type_of` on a disposable Fixture copy, for `(expand, depth)` equal to
`(false,0)`, `(true,0)`, `(true,2)`. All 24 final outcomes were checked. No raw
cargo, CLI service or substitute evaluator harness was used. The single exact
registered test file failed at the final assertion on omitted acquired causes,
not setup/import/loading/selection. All primary errors and nine control outcomes
passed before the aggregate cause assertion failed.

Every invalid outcome is `AnalysisError::Semantic`, kind `InvalidSemantic`,
reason `UnresolvedSymbol`, message `cannot find \`NAME\``, with the absolute
canonical fixture file path and the primary source start. `omitted_causes` is
None. Each listed secondary has that same reason/message and the exact relative
file plus [start,end) source range. All names below are one ASCII character,
so each end column is start+1. No cap is approached or omission invented.

| Row | Current primary start | Required ordered secondary starts | Current secondary list |
|---|---|---|---|
| raw-failed | S 1:32 | P 1:23, S 1:32, R 1:36 | empty (wrong) |
| raw-rest-repaired | P 1:23 | R 1:43 | empty (wrong) |
| raw-parameters-repaired | R 1:48 | none | empty (correct) |
| tuple-failed | A 1:36 | P 1:23, R 1:52 | empty (wrong) |
| tuple-argument-repaired | P 1:23 | R 1:57 | empty (wrong) |
| raw-return-tail | R 1:37 | Q 2:23 | empty (wrong) |

raw-repaired and tuple-repaired are Found, with the exact strings in the matrix,
no issues or summary truncation, and an expansion only when requested. The
lasting correct-control file additionally asserts that healthy depth-two graph
signatures keep the original two parameters `(p, rest=false)` and `(s, rest=true)`;
synthetic a/b remain display-only. It retains the correct sole-R failure too.
No characterization test endorses an empty cause list on a mismatching row.

The exact RED source, fixture inputs and oracle source are under
`.cc/temp/p4a/receipts/red-source/`; `public-red/terminal.txt` is the complete
terminal output. Its run manifest binds source/test/fixture/compiler/overlay/
executable hashes and UTC start/end. The removed source remains executable
handoff material for P4b, but no knowingly failing test remains in `tests/`.
Production Rust hashes match the initial preserved worktree, not merely HEAD.

## Bounded P4b repair contract

Choose completion of the existing owner operation over caller catches/rereads.
The latter would make Q4 root, graph labels and Q5 reconstruct signature order,
raw versus synthetic cache provenance, and failure multiplicity. Catching an
admitted error cannot recover the actual returned parameter list or TypeId;
rereading could change caches and duplicate causes. This is concrete cognitive
load and change amplification. Ousterhout's deep-module/information-hiding
principles favor the existing presentation owner and `NativeCompletion` values.

Proposed operation contract: **format an admitted signature's selected parameter
list and return inside the current SummaryContext sequence, retaining actual
recovered values and all entered acquisitions until complete-summary admission;
outer errors with no value keep their current interruption/classification.**
No new public interface or completion framework is needed. Internal helper
shape remains an implementation choice.

1. In `ExpandedSignature`, retain the actual completed parameter lists from
   `expanded_parameters_completion`. Put only completed values through the
   existing invocation-local sequence; classify an outer failure at the current
   `SignatureParameters` boundary before reading the sequence. Preserve
   `skip_union_expanding=true`, first-list selection and interior-variadic fallback.
2. In `SummaryPart::Parameter`, use the existing `demand_completion` for
   `parameter.display_type` and carry its value through the existing child
   formatting boundary. This specific path must stop calling the admitting
   `demand` wrapper. Preserve the original deferred demand and failed-property
   identity for unsupported children; an outer Unsupported can still be a
   permitted placeholder without poisoning and resuming NativeSequence.
   Invalid recovery remains whole failure. Do not convert every summary_demand
   caller merely because this arm shares that helper.
3. In `SignatureReturnOperand`, use
   `get_return_type_of_signature_completion`, preserving its existing observed
   copy and raw cache. Carry that value through the same child formatting boundary
   before later signature clauses. The raw-return-tail RED proves this is
   required, not speculative. Its clean predicate-None check stays separate.
4. Keep final admission in `complete_summary` and `graph_summary`, after existing
   dynamic cleanup. Compose later outer errors with earlier completed recovery
   through `finish`, retaining resource/I/O/internal precedence. Do not invent
   a fallback for an outer error, discard recovery, reread to find another cause,
   or filter repeated locations. No raw evaluator/cache policy changes are needed.

The entire evidenced dependency path is:
`Project::type_of → present → complete_summary → summary_at/body → signature_parts
→ ExpandedSignature → expanded_parameters_completion → raw rest/tuple acquisition
→ actual selected parameters → Parameter → demand_completion → summary_at/name
→ SignatureReturn → clean predicate None → SignatureReturnOperand
→ get_return_type_of_signature_completion → summary_at → later overload parts
→ complete_summary.finish/admit`.
Graph-label and Q5 entrypoints substitute their own wrapper/consumer but do not
share a session-level recovery buffer. Current primary/cause multiplicity follows
these calls, not native diagnostic event counts.

The proposed shared-arm change reaches more than top-level signatures.
`signature_parts` / `signature_parts_with_return` feed Parameter and
SignatureReturnOperand for non-rest overloads, methods, construct signatures,
accessor getter returns and setter parameters; `signature_parts_for_parameters`
also prepends `this` parameters. P4b's charter must explicitly include this
continuation reach and its validation obligations. It cannot describe those
clauses as unaffected while changing their shared arms. For example,
`{ m(x: X): Y; t: Z }` is a source-motivated candidate for continuation from X
to Y and Z, not a newly executed P4a witness or an approved expectation migration.

This reach does not settle the separate P3b method-family property advisory:
recovered property read/mode selection and zero-clause rendering still require
their own proof. Parameter-name admission, explicit/inferred predicate recovery,
type parameters, union/enum admissions, placeholder behavior and generic
Index-origin instantiation likewise remain unproved by this matrix. They must
not be folded into a general presentation conversion. Native diagnostic_signature
already continues and is a compatibility owner, not a repair target.

### Validation obligations for P4b

Promote the archived RED and preserve all eight rows/three query modes, including
the repeated S and the nonrepeated synthetic A distinction, exact primary/cause
ranges, and no omission. Keep the two fully repaired graph identities and sole-R
control. Before changes, audit cause expectations for method, accessor, construct,
`this` and non-rest overload clauses, including clauses followed by another
member. Pin any changed final outcome against the native path before migrating
an expectation. The P3b accessor-failed row selects plain-property display;
its repaired getter/setter types are clean, so those rows are compatibility
controls, not witnesses of recovered accessor parameter/return continuation.

P4b RED/GREEN must add strictNullChecks=true/false variants for optional and
initialized parameters, with healthy/repaired controls and exact acquisition
multiplicity. Follow the actual owner predicate: `requires_adding_implicit_undefined`
in signatures.rs is `strict_null_checks && !optional && initializer.is_some()`.
A required initialized parameter (for example, one before a later required
parameter) enters `DemandRecipe::ParameterDisplay` under strict checking;
without strict null checks it uses the raw demand. Ordinary optional parameters,
including optional trailing initialized parameters, use the raw display demand
under this predicate. Cover those cases too, through their existing optionality
owner; do not assume that every optional parameter creates a ParameterDisplay
wrapper. Pin the wrapper's underlying raw acquisition and replay behavior rather
than counting a wrapper as an invented extra missing-name cause. These variants
belong to P4b, not a recapture or expansion of P4a's required-parameter matrix.

P4a pins the primary, multiplicity and the recorded sequence, but every expected
secondary list also happens to be in ascending source position. It therefore
does not distinguish acquisition-order preservation from sorting secondaries by
location. Defer the optional discriminating RED extension to P4b: a candidate
such as `f(p: P, ...s: [a: A, b: B]): R` should first obtain ordinary compiler
proof, then assert A as primary and B, P, R as secondaries if that path is
confirmed. B before P would distinguish the two orders. This is a proposed
candidate, not a ninth executed P4a template or a newly proved cause list.

Add caller-specific proof if claiming graph execution: a nominal clean root with
an entered signature-bearing child label, plus depth-zero/unexpanded controls.
This P4a matrix does not supply that witness; an invalid root prevents graph
construction. Omitted-edge label execution under bounds is separate. Q5 uses the
same summary owner; validate its existing failure conversion through constructs
and constructs_cli compatibility, and use a genuine Q5 witness before claiming
new Q5 behavior proof.

Keep the sixteen expanded-parameter controls (fixed/optional/rest/binding/collision/
union/interior-variadic), parameter-name and signature ordinary oracles and Rust
checks. Preserve existing summary byte/nesting and graph bounds, canonical
unsupported child/question identities, unentered-child controls, display rollback
and literal rollback through the existing presentation regressions. Do not use
native full display's extra traversal to bypass a product cap. The P4a queries
are short and uncapped, so boundary correctness is a preservation obligation,
not a newly established limit proof.

**Current final-admission rollback caveat (accepted P3b):** complete_summary and
graph_summary roll back literal handles when formatting returns Err, but not
when formatting is Ok and final sequence admission rejects recovery. Current
present and graph callers propagate whole failure; bounded_summary owns a fresh
LiteralPresentation. A future caller that catches admission failure and reuses
that presentation must handle rollback. P4b must retain this constraint and must
not add a speculative catching caller or claim a rollback repair here.

## Validation, integrity and handoff

| Receipt / run | UTC interval (2026-10-27) | Result |
|---|---|---|
| `initial-native` / `vrun-88098279-5609-4f83-a7fa-88c569fc19dc` | 03:44:38–03:44:52 | Initial seven-row native capture; pass |
| `observed-native` / `vrun-7505427a-206b-41d5-b431-c21db95bcd20` | 03:46:11–03:47:39 | Seven-row phase/equivalence capture; pass |
| `dedicated-final` / `vrun-23f74f35-a794-4e52-b6b2-51622ed945fb` | 03:48:13–03:48:28 | Eight-row native capture; pass |
| `public-red` / `vrun-c231b6b1-5588-4b5f-b3a7-c847c6cbb096` | 03:48:44–03:49:14 | Expected RED: 15 omitted-cause outcomes; nine controls pass |
| `dedicated-certified` / `vrun-5e9c2765-94b3-4491-82a6-d5b8f7181383` | 03:50:01–03:50:17 | Final dedicated oracle: eight fresh observed/plain/API triples; pass |
| `signature-oracle-batch` / `vrun-1955e31f-7c78-4048-b954-089bd1d66d90` | 03:50:39–03:51:18 | Three signature oracle files, 16 tests; pass |
| `observer-compatibility` / `vrun-35b424ed-ff9c-4481-b211-9f4db1086c3a` | 03:54:12–03:54:36 | Two selected observer compatibility files, three tests; pass |
| `rust-checkpoint` / `vrun-727fa040-45c1-465e-a649-36d2fbeac685` | 03:54:48–03:55:06 | Six explicit Rust files; pass |
| `format-final` / `vrun-4e2c1b49-f2f4-44f1-b7f7-3aed7722d8f0` | 03:55:50–03:55:59 | Registered format; pass |
| `lint-final` / `vrun-84e2eebe-fdc6-4db0-9cc7-c3af2866fdeb` | 03:57:13–03:57:21 | Registered lint; pass |

All local gates passed with zero test skips. The owner reports that round-one
review passed; the optional advice dispositions are recorded below.

Every command was registered cctl validation, awaited serially with stable
inputs and explicit file paths for scoped test runs. Receipts under
`.cc/temp/p4a/receipts/` include exact argv, UTC intervals, complete terminal
output, before/after nonignored input hashes, pinned compiler-source and native
overlay/binary hashes, API compiler hashes and relevant Rust executable hashes.
Status lookup alone is not used as ordering evidence. The initial captures and
intermediate seven-row observer run remain historical receipts; the final
certified dedicated run covers all eight rows and exact strings/equivalence.

The ordinary signature batch is exactly expanded-parameters, parameter-names
and signatures. The selected observer compatibility batch is diagnostic
continuation and property-summary continuation, both using the existing boundary
observer. It is not an exhaustive list of inspectDiagnosticContinuation users:
`tools/type-native-diagnostic-cache-oracle.test.mjs` also sets that flag in its
recovered-reduction control, but does not set inspectSignatureContinuation.
The added callbacks are gated on that inner flag being exactly true; this
oracle's generated overlay is consequently byte-identical to its pre-P4a overlay.
The original P4a batch did not include it; this exemption explains why no
additional run is needed for the documentation follow-up, without claiming an
unreported execution. The Rust checkpoint is the five requested files plus the lasting correct
control. No full Rust run, changed-scope harness, draft evolving-switch script,
new workflow, detached job, commit or production Rust edit is part of P4a.

The final integrity manifest checks every baseline file against its saved hash,
with only the new opt-in observer in tools/type-oracle.mjs and the two concise
status documents allowed to differ. It also checks the eight-template bound,
absence of the temporary RED, unchanged historical fixtures/goldens, unchanged
production Rust and distribution surfaces, and task-process cleanup. The new
assets and documentation are uncommitted. The owner reports that the Opus 5.5
xhigh review passed; this documentation follow-up adds no production repair.

No CLI operation, selector, cap, failure code, service behavior or editing contract
was changed, so distribution-surface regeneration is not applicable. Union/enum,
method-family property advisory, omitted-edge-label proof, generic Index-origin
instantiation, diagnostic wording, N8c, binder/service, N9, C-N1 and Part V keep
their separate owners under the charter's non-goals. This bounded recommendation
does not authorize them or mark F complete.


Final preservation checks: all 397 production Rust files match the starting
worktree hashes, HEAD remains `1d203535f29620e7c2c131ac127fafcad05e519f`, and
only three of the 6,580 baseline nonignored files changed: tools/type-oracle.mjs
(the isolated opt-in observer), flow-plan.md and type-presentation-reduction.md
(verified append-only status updates). The archived RED source SHA-256 is
`0c2184e09b558d94f3801e0ec941a811aa856dd31f290b95f01ae6476ab98ed6`.
Final-assets and executable-binding manifests preserve the delivered bytes.
Post-lint changes are evidence prose/receipt metadata only, with no behavior
requiring another behavior test run. The original final-assets manifests bind
the pre-review handoff; separate review-follow-up receipts bind the revisions below.


## Round-one optional advice dispositions

The owner reports that this work passed review. This follow-up changes only the
P4b design/validation handoff and P4a evidence wording, plus a concise plan status.
There is no behavior to pin with a new test-first loop. The eight templates,
ordinary oracle assertions, archived RED, production Rust and historical receipts
remain unchanged. No extra compiler request or P4b implementation is claimed.

- **run-a31cc55b-74fa-4ba7-9a77-aaf5f81628de.signature-continuation-proof:round:1:reviewer-1:1 — addressed.** The P4b contract now explicitly includes the shared Parameter/return arm reach into method, accessor, construct, this and non-rest overload clauses. Its pre-change cause audit must cover these clauses. This scope clarification does not claim proof of the separate method-family property-mode/zero-clause advisory. The P4b charter owns implementation coverage.
- **run-a31cc55b-74fa-4ba7-9a77-aaf5f81628de.signature-continuation-proof:round:1:reviewer-1:2 — addressed.** Added strict/non-strict optional and initialized parameter RED/GREEN obligations, repaired controls and multiplicity checks. Qualified the advice using the live owner: only strict required-initialized parameters create ParameterDisplay here; ordinary optional display follows the raw demand. The P4b validation plan owns execution.
- **run-a31cc55b-74fa-4ba7-9a77-aaf5f81628de.signature-continuation-proof:round:1:reviewer-1:3 — deferred.** Recorded the precise current order-proof limitation and the proposed two-missing-tuple-argument discriminator. The optional P4b RED extension owns fresh native confirmation and final-query proof; executing another source template in P4a would exceed its eight-template charter bound.
- **run-a31cc55b-74fa-4ba7-9a77-aaf5f81628de.signature-continuation-proof:round:1:reviewer-1:4 — addressed.** Named the native diagnostic-cache oracle as another diagnostic-continuation observer user and documented its inner-flag/byte-identical-overlay exemption. The historical batch is accurately described without claiming an additional test run.

The charter's proof-only and bounded-evidence invariants govern these dispositions.
AGENTS.md's same-question ownership and option-dependent validation rule govern
the qualified ParameterDisplay requirement. P4b must use those actual branches,
not the broader optional-parameter shorthand in the advice.


Follow-up verification: registered format passed as
`vrun-d37ec071-ccbd-48cf-8942-c18723bd7fa0` with stable inputs. The before/after
hash audit in `.cc/temp/p4a/receipts/review-follow-up/integrity.json` permits only
this evidence document and flow-plan.md to change; production, tests, fixtures,
oracles and distribution surfaces remain unchanged. Historical receipts and
pre-review source archives are preserved. Behavior suites and lint were not
repeated for prose-only revisions. No new test-first behavior change, compiler
request, service, commit or workflow was introduced.
