# Evolving-array switch: saved evidence and decision

Status (2026-10-26): **N8c-facts is implemented and verified, uncommitted**;
the formatting acceptance finding is fixed and format/regression revalidation
passed. The candidate passed round-two Opus 5.5 xhigh review. Optional
advice dispositions and validation of the later comment-only revision are
recorded below.
The [ordinary-correction evidence](#n8c-facts-ordinary-correction) below is new
and separate from the historical record. **N8c1 remains unaccepted**. Run
`run-59deccda-b9f6-473c-a4a6-cc81d5a490d0` stopped with
`turn_failed: This content was flagged for possible cybersecurity risk` and
was cancelled by its owner. It had no accepted candidate, review or completed
tasks. The historical documentation-only follow-up read saved data and then-current
source without executing, retrying or extending those experiments. Test-first
and runtime checks did not apply to that documentation change; it claimed no
new pass or implemented correction. Those historical limits still apply to
the evidence in the following sections.

The governing [plan](flow-plan.md#n8c-evolving-array-switch-boundary),
`AGENTS.md` and the evidence-review charter govern conflicting historical
claims. The assumed envelope is `ENVELOPE.md`: a trusted local agent-operated
CLI/service, separate worktrees, large projects and request-local checking.
The recommendation adds no service, retry, fallback or public failure kind.
The historical documentation passed round-two **Opus 5.5 xhigh** review after addressing
the first review's three blockers and five optional refinements. The three
round-two advisories are addressed below by subsequent documentation edits;
no repeated review or runtime certification of those edits is claimed.

## Receipts and provenance

All paths below are under `.cc/temp/n8c1/receipts/`. These are throwaway local
observations, not committed goldens. Their JSON was parsed and their current
bytes hashed; terminal text was read as text. That checks preservation and
internal consistency, not execution. All thirteen directory entries are
inventoried here and retained by the **N8c evidence owner**.

| File | Actual shape and established scope |
| --- | --- |
| `baseline.json` | `{utc, head, files}`; 6,512 path→SHA-256 entries, at 21:06:39 UTC, HEAD `1d203535f29620e7c2c131ac127fafcad05e519f`. A hash inventory, not validation. |
| `capture.json` | Bare array of 115 `{profile, name, request, native, api}` or `{profile, name, request, error}` rows. No registered-validation envelope or enclosing capture timestamp. |
| `product.json` | `{startUtc, binary, binarySha256, version, rows, endUtc}`; 115 direct JSON CLI observations, 21:10:45–21:10:47 UTC. Each row records selector, arguments, exit status, stdout and stderr. Not registered validation. |
| `product-build.json` | Local command/timestamp/before-and-after-hash wrapper whose `stdout` contains a cctl response. It ran **`test -- tests/type_switch_flow.rs`**, not `benchmark-build`: saved pass, zero skips, `vrun-8a1f3269-bcd9-4651-827d-15b6ea3e50db`. It does not test the new matrix. |
| `red-transport.json` | Same wrapper; one-file harness failure: missing process-termination facts, `vrun-0cdb8efb-a2ef-4159-aae3-419653a79ecf`. |
| `red-unwind.json` | One-file harness failure: secondary nil dereference obscures the original native failure, `vrun-915982e1-1229-4e75-9b7a-166e5d481182`. |
| `green-transport.json` | Despite its name, **failed**, exit 1: missing process-termination facts, `vrun-299a33cc-8ca7-4f2b-b153-225bdedf15e5`. The saved assertion does not establish why those facts were absent. |
| `green-transport-stable.json` | Saved pass, one test executed, zero skips, `vrun-316129a3-f177-4d5d-8a3c-03e874cbcb36`. Only the draft's strict `switchSelf` failure-transport assertion; not 115-row proof. |
| `probes.json` | Exploratory array of 22 native probes on `.cc/temp/n8c1/probe/`: 14 answers and 8 error strings, predating structured failure transport. Includes markers absent from the capture: `selfNull`, `selfObject`, `typeofUndefined`, `selfDecl`, `selfDiscriminant`, `selfBranch`, `annotated`, `finalized`. Not matrix coverage or durable proof. |
| `exploration-before-transport.json` | Byte-identical copy of `probes.json`, SHA-256 `b4037e67b548bd4de8352c42b9bbd4826b1bbd10d14b471674f6ee6c6bcd9030`; not another 22 observations. Its eight exploratory errors remain unresolved evidence under the N8c owner, not successful answers or authorization to replay. |
| `product-wrong-selector.json` | Superseded direct-query attempt, 115 rows at 21:10:13–21:10:15 UTC on the same binary hash/version as `product.json`. Every row exits 2 with `OutsideProject`; relative `--at` selectors did not identify project files. No semantic comparison follows. |
| `product-terminal.txt` | Human-readable console companion to the corrected product attempt. Not independent validation or additional observations; use `product.json` for structured outcomes and provenance. |
| `product-wrong-selector-terminal.txt` | Console companion to the superseded selector attempt. Not semantic evidence or additional observations; retained with its JSON by the N8c evidence owner. |

The four transport receipts all select
`tools/type-flow-switch-boundary-oracle.test.mjs`. Wrapper hashes bracket
only the listed files: the wrapper reads `git ls-files -co --exclude-standard`
once and excludes `.cc/`. Ignored `.cache/` hook-build state is **not bracketed**.
No tool/test/hook-code change separates the failed `green-transport` from the passing
`green-transport-stable`: both before/after manifests have tool `a22feaab…`,
draft test `a126db17…` and hook fixture `176b86a9…`. The failed run spans
21:08:38–21:09:56 UTC; current cache mtimes place `oracle.test` at 21:09:55
and `manifest.json` at 21:09:56, near its end. Moreover, all eleven switch
config hashes change within that failed run, and its fixed inventory omits
`controls.ts` and `boundaries.ts`, which appear in the stable receipt. Thus
neither cache state nor all input bytes are shown stable across the attempts.
These facts do not establish the failure's cause. The sole transport pass has
**not been shown reproducible**; do not infer a code-induced red-to-green
transition from the receipt names. No receipt makes capture a registered run.
The two RED receipts also used different inputs from the stable pass:
`red-transport` and `red-unwind` retain the pre-change config hashes, including
the draft test's `tsconfig.json` hash `5685880b…`, versus stable `0d22e087…`.
Both RED inventories omit `controls.ts` and `boundaries.ts`. The full
red-to-green sequence therefore does not establish an identical-input
comparison either.
The owner audit `.cc/temp/n8c1-owner-audit.json` is itself an **artifact
receipt**, not the audit body. Its referenced response was read and matched
SHA-256 `63bb724513a1b02f615d254de064e3e5a7a585e1e2aaca19b645959dde5852e5`;
it records the provider halt and open task ledger.

Capture request objects contain only `at`, `singleThreadBinding`,
`inspectDiagnosticCache` and `inspectExpressionAcquisitions`. Each native
result or failure's `error.replay` records TypeScript **7.0.2**, source commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b` and baseline history; successful
`api` results record compiler/history but no source commit. The
91 native successes record `status: observed`, one checker and
`errorType: false`; their API summaries agree. Successful rows retain program
inventories and input hashes; failures retain `error.cause` process data and
`error.replay` request/options/input hashes, serialized-input digest and oracle
identity. All 26 distinct recorded input files still match their hashes.
Configs extend the corresponding flow-family profiles and include the three
switch files and shared noLib globals. This is instrumented native-hook
evidence; failed rows contain no successful API/native type answer.

All 24 failed rows record status 2, null signal/errorCode, and the original
`Unhandled case in resolveStructuredTypeMembers` panic. Their hook identity is
`c9568712da40c30897e425bb88a99c2846118a8d80714729e1d2a43d4e87bbd1`.
Its cached manifest names the pinned commit; all ten retained overlay payloads
match its hashes. `overlay.json` still names ten absent temporary build paths;
comparison used the retained files with matching basenames, without rewriting
paths or executing them. Neither the serialized request bytes behind each
`inputSha256` nor a historical hook-executable digest is supplied by the rows;
those cannot be independently authenticated from these receipts alone.
The cached manifest does supply `binarySha256`
`90cbe8ec28f7604008c6be5db4e57129106950601560b08a57475d6662b8e7ea`,
matching the current cached executable. This corroborates cache identity,
but does not prove that executable produced the rows.

Static reading shows `capture.mjs` rewrites the array after every row. Its
mtime is 21:09:29 UTC and `capture.json`'s is 21:11:04, after the product
attempt ended at 21:10:47 and the stable pass ended at 21:10:50, before the
saved provider halt at 21:11:59. These file timestamps provide only an
approximate enclosing capture window overlapping those runs, not authenticated
start/end or per-row times. No sequential, isolated capture is established.

The product version observation is `tsparse 0.1.0 (build 18e22f2b73f1c390-220a)`;
`target/debug/tsparse` still matches recorded SHA-256
`950bf941615b95a30daaf50dfc4c35ec3d008ed803daaee3b49890732bd7fd7f`.
All 115 profile/name/position pairs align with the capture. The saved arguments
use `--direct --json`, so they establish no service behavior. Matching bytes
do not independently prove a source-to-binary build chain or reproducibility.
Local static audit hashes are in `.cc/temp/n8c-static-audit.json`; the principal
data digests are:

| Data | SHA-256 |
| --- | --- |
| `capture.json` | `e40503cd705ba24ec5972ddb1c1e3ce89d1c666e0785f48eb0ffbcd1ddc141d8` |
| `product.json` | `80d63020863dc5ddbbbfd7641edc78e519bc8a0921a741c09859364e98a40bb9` |

## Actual coverage and outcomes

There are 26 distinct markers, 115 unique profile/marker cells:

| Profiles | Markers per profile | Cells |
| --- | --- | --- |
| `tsconfig`, `nullable` | All 26 | 52 |
| `loose`, `exact`, `unchecked`, `nocheck`, `legacy`, `implicit`, `uninitialized`, `catchany`, `unset` | `switchTrue`, `switchTypeof`, `switchSelf`, `annotatedSelf`, `annotatedTypeof`, `finalizedSelf`, `finalizedTypeof` | 63 |

**Missing cells:** each of the latter nine profiles lacks all 19 boundary
markers: `selfEmpty`, `selfDefault`, `selfNumber`, `selfAny`, `selfNever`,
`typeofEmpty`, `typeofDefault`, `typeofNonliteral`, `typeofString`,
`typeofUnknown`, `typeofEmptyString`, `declaration`, `discriminant`, `branch`,
`post`, `typeofDeclaration`, `typeofDiscriminant`, `typeofBranch`, `typeofPost`.
That is **171 missing cells** of a possible 286; having eleven configs is not
full eleven-profile coverage. No answers are inferred for those cells.

Of the 115 cells, 80 successful native/API summaries match product summaries,
24 native requests fail (product also wholly fails), and **11 native successes
have product mismatches**. Every mismatch below is product exit 2,
`Internal/internal_failure`, with message “an operation inspected an evolving
array type, which has no structure”; none is a partial type answer.

| Saved successful cases | Native and API summary | Mismatch cells |
| --- | --- | --- |
| `typeofEmpty`, `typeofDefault`, `typeofUnknown`, `typeofEmptyString`, in `tsconfig` and `nullable` | `number[]` | 8 |
| `switchTypeof`, in `nullable` | `(string \| number)[]` | 1 |
| `typeofBranch`, `typeofPost`, in `nullable` | `number[]` | 2 |

`typeofUnknown` uses the host witness `"host"`; `typeofEmptyString` is the
separate empty-string witness path. They must not be collapsed into one branch.
The object seed is `switchTypeof`'s `"object"` case. `nullable` retains strict
automatic inference but explicitly sets `strictNullChecks: false`.

Both original seeds, `switchSelf` and `switchTypeof`, now have saved whole
product failures in `tsconfig`, `exact`, `unchecked`, `nocheck`, `legacy`,
`uninitialized`, `catchany`, and `unset`; native requests fail in those cells
too. The old N5b `switchSelf → undefined` observation is historical, not the
current saved result. In `nullable`, `switchSelf` succeeds as `number[]` on
both sides; in `loose` both seeds are `any[]`, and in `implicit` both are
`never[]`, matching product. Do not generalize “both seeds fail” to all options.
`unset` has no explicit `strict` key in the saved options; its saved failures
remain observations, not a reason to substitute another profile's answer.

The 24 native failures comprise eight in `tsconfig` (the two seeds plus
`selfNumber`, `typeofString`, `branch`, `post`, `typeofBranch`, `typeofPost`),
two in `nullable` (`selfNumber`, `typeofString`), and the two seeds in each of
the other seven failure profiles above. Successful controls include
`switchTrue` and all four annotated/finalized markers in every profile; in
the two boundary profiles, self empty/default/any/never, nonliteral typeof,
declaration and discriminant reads also match. This supports rejecting a
blanket switch/array refusal. Summary agreement is not complete diagnostic,
acquisition-order, graph or consumer conformance.

## Source ownership and recommendation

This section preserves the pre-correction source review. The later facts-only
implementation and its runtime proof are recorded separately below.

The cached native checkout reports the pinned commit. Source inspection used
its `internal/checker/checker.go`, `flow.go` and `relater.go`, with current
Rust source; patched-stack line numbers need not equal unpatched source lines.

The original seed stacks fail during `GetTypeAtLocation` → expression/identifier
flow evaluation, before a type is returned for display. `switchSelf` reaches
`narrowTypeBySwitchOnDiscriminant` → comparability → relation weak-target
inspection (`isWeakType`) → `resolveStructuredTypeMembers`. `switchTypeof`
reaches `narrowTypeBySwitchOnTypeOf` → `narrowTypeByTypeName` →
`narrowTypeByTypeFacts`' reverse subtype relation → the same weak-target/member
resolver. The resolver has no evolving-array object case. The saved failure
is not evidence that `isFunctionObjectType` itself panics: native explicitly
returns false for evolving arrays before resolving members. The earlier
secondary nil dereference was in the hook's deferred `referenceFlow`
observation of a missing return, not a second successful compiler result.

For the **normal successful** cases, native `getTypeFactsWorker` first obtains
the base constraint where required, dispatches on type flags, then checks the
object possibilities mask before any member demand. Its possible mask is the
OR of empty-object/function/object facts. The existing Rust
`TypeFacts::empty_object(strict)` covers that same mask; the evidence does not
call for different fact bits. With a zero requested mask, native returns no
facts immediately. Otherwise its Anonymous guard and evolving-array guard in
`isFunctionObjectType` can answer from object flags alone. Host equality and
inequality remain distinct possibilities; empty witnesses retain the switch
owner's separate handling.

In `evaluation/facts.rs::type_facts_completion`, the equivalent object-mask
tests are **inside** `match self.model.get(ty)?`. `Model::get` rejects an
evolving array before those tests, despite `model.rs` already exposing its
`OBJECT` and `EVOLVING_ARRAY` flags without structural inspection.
`facts.rs::is_function_object_type_completion` already has the native evolving
early-out, and `is_empty_anonymous_completion` uses the existing Anonymous
flag owner. The premature dispatch prevents using both. This is a source-level
ordering defect with corroborating saved final-query mismatches, not a tested fix.
Source reading identifies this facts call as the first structural demand on
all eleven mismatch paths: empty/default paths reach facts directly, while
the host and object paths' preceding relation checks answer from flags.
This does not establish that correcting facts suffices for the final result;
later operations, including union construction in non-strict `case "object"`,
remain unverified.

`reads/switches.rs` owns `narrowTypeBySwitchOnTypeOf`, witness/default selection
and `narrowTypeByTypeFacts`; its strict-subtype → facts → reverse-subtype order
matches native. `relations.rs::isSimpleTypeRelatedTo` owns object-to-nonprimitive
and non-strict null/undefined shortcuts. Completing the native nullable object
seed also requires `isRelatedToEx`'s object-to-primitive early-out for the
forward strict-subtype question from the evolving array to null. Rust mirrors
that in `relations.rs::related_in_session_completion`. Only then does the
reverse non-strict null shortcut finish without structural inspection.
`structure.rs` owns scalar-preserving map/filter operations;
`reads/evolving.rs` and `reads.rs` own evolving state and finalization.
None of these decisions belongs in a CLI syntax check or display workaround.

**Recommended next ordinary correctness increment:** repair the object-fact
dispatch order within the existing complete `getTypeFactsWorker` port, using
the existing flag/mask and function/anonymous owners before structural view
acquisition. Move the whole object decision into that owner, rather than adding
an evolving exception in each switch caller. Keep real structural demands and
their whole failures intact. Start with the saved successful empty/default
typeof controls; the listed host and nullable successes bound the remaining
ordinary coverage. A future authorized task must establish durable
successful-case expectations and failing final-`Project` regressions before
implementation, then show the intended successful results and compatibility.
The shared-owner change also affects saved native-failure paths, so the task
**cannot limit its product regressions to native successes**.

Required failure-preservation coverage for that same future increment is:
`switchTypeof` in `tsconfig`, `exact`, `unchecked`, `nocheck`, `legacy`,
`uninitialized`, `catchany`, `unset`, plus `typeofBranch` and `typeofPost` in
`tsconfig` (**ten existing cells**). In these paths the forward strict-subtype
relation to `object` answers from flags (the evolving array is not Anonymous),
then `type_facts_completion(EQ_OBJECT)` currently reaches `Model::get` first.
After correcting facts, source reading predicts continuation through the null
question to `relations.rs::weak_relation_target_completion`, whose initial
`Model::get` still fails. This corresponds to native's saved
`isWeakType` → `resolveStructuredTypeMembers` failure, but preservation at
that later owner is a prediction, not proof.

The ten-cell list is complete for the facts-first paths among the **24 saved
native-failure cells**, by source reading. The other fourteen reach the
relation weak-target check before facts: twelve self-switch cells
(`switchSelf` in the eight failure profiles above, `selfNumber` in `tsconfig`
and `nullable`, and `branch`/`post` in `tsconfig`) enter comparability from
`switch_discriminant_completion` without a facts call; the two `typeofString`
cells (`tsconfig`, `nullable`) reach reverse string-to-array subtype first.
The proposed facts-only ordering change therefore leaves those earlier
failure paths unaffected. This is a source-level partition of the saved
cells, not proof about missing cells or later changes to relation shortcuts.

The **facts increment owner**, coordinating with the relation owner, must add
final-query product regressions on those exact existing fixture/profile cells
and require whole `Internal/internal_failure` results before and after the
change, with no successful or partial type answer. These are mandatory
compatibility assertions alongside the successful-case REDs, not new native
oracle requests or an expansion of the failure corpus. Their normative basis
is `AGENTS.md`'s **“Failures stay failures”** and the plan's existing whole
`Internal/internal_failure` boundary. They assert that no successful or partial
answer appears; they do not assert a TypeScript type answer. Throwaway capture
rows identify the affected cells but cannot serve as goldens, and product
output cannot supply an oracle expectation. Committed native-failure goldens
remain the blocked N8c evidence owner's obligation. No such tests run in this
documentation task; broader blocked matrix and native proof remain unaccepted.

This follows Ousterhout's information hiding and “pull complexity downward”:
one facts question hides when members are needed. Compared with expanding
`Model::get` to invent a general structural view or teaching every switch about
evolving arrays, the local correction has less change amplification and keeps
existing callers simple. Confidence is high in the source-order mismatch and
the saved outcomes, but final repair sufficiency and compatibility are untested.

For **native-failure cases**, retain the existing whole-failure boundary.
All 24 saved product failures use exit 2, JSON stdout, empty stderr and null
path/position; no located-failure or service-recovery proof follows from them.
Do not introduce an unsupported leaf, manufacture a type, finalize early or
add a new refusal predicate. `Model::get`'s boundary and the relation/member
owners remain responsible for genuine demands. Whether every relevant caller
preserves failure kind, order, location and channel remains unproved.

## Partial work and retained owners

The 6,512-entry baseline comparison found only two changed listed paths at
this review's entry: `tools/type-oracle.mjs` and the already-updated
`docs/flow-plan.md`. All listed Rust sources/tests and prior fixtures match.
The new untracked assets are three switch `.ts` files, eleven configs and the
one-case draft oracle test; there are no complete switch goldens or new Rust
regressions. They remain untouched and unvalidated as a complete deliverable.

P1b's `receipts/full-rust/hashes.json` and
`receipts/review-focused-oracles/hashes.json` both agree with the N8c1 baseline
on the oracle tool, hook fixture and inspected Rust owners. Contrary to the
interrupted-work description, **`fixtures/types/compiler-hook/oracle-test.go`
has no delta from those baselines**: SHA-256
`176b86a9694aca28d4e7d1b76403f6d726a46f66c3f12062be745a8abda9ac81`.
Its HEAD diff is the earlier `NoTypeReduction` display support, not this
failure-transport change. Both process-failure metadata/replay identity and
the deferred-flow nil-return guard are in `tools/type-oracle.mjs`.

That tool's current hash is
`a22feaabb86e284f80b4c146affd4383dc184ab2664a33a503ede93a1823c98a`.
Removing only the nil-return guard **in memory** reconstructs the saved
transport intermediate `5486a7abb04b3383f4bac1a242beafd012de71b25a3ff9a943d8ebba33af1663`;
removing all three changed blocks reconstructs the exact P1b/N8c1 baseline
`2dde6565f4d7f60eba2aeab047985ebea02418cd5228958d1e643ca0b32efcf2`.
No file was restored. The draft test still matches the receipts' hash
`a126db171c8009074a85df9e97ee57b1d01535f359708aaeade5df5f381483fc`.
The earlier plan bytes were not reconstructed; its baseline digest alone is
not a recoverable snapshot. P1b passes precede the tool changes and cannot
validate them. The lone draft pass cannot establish broad hook compatibility,
full input provenance, all profiles or ordinary-oracle failure distinctions.

| Work | Retained owner and boundary |
| --- | --- |
| Partial N8c1 assets and failure evidence | N8c evidence owner: all thirteen receipt files, including exploratory probes/errors and superseded selector/terminal attempts; provenance, transport reproducibility, missing cells, durable assertions and review remain open. Failure experiments remain provider-blocked; no replay or acceptance is claimed. |
| Ordinary facts correction and failure preservation | Existing facts owner, coordinating with the relation owner for the ten named product-only whole-failure regressions required in the same increment. Completed by the bounded N8c-facts implementation and final-query proof below; broader native-failure evidence remains outside it. |
| Native-failure product disposition | N8c closeout owner: whole-failure semantics, caller/option coverage and final-query/channel/location/consumer proof remain unverified. No new refusal design is approved. |
| Depth-2000 tail | Separate flow-depth/tail evidence and disposition owner, before N9; unrelated to this recommendation. |
| Failure vocabulary and distribution | N9 owns `flow_required` retirement and agent surfaces; not started. |
| Real-project checkpoint | C-N1 owns post-N9 corpus journeys, identifier-operation-target and constructor/static inference costs; not started. |
| Presentation continuation | Diagnostic native-display owner and the separate public `presentation.rs` Q4 early-admission owner retain the debts listed in the plan, including enum coordination. |
| Generic origin concern | `generics.rs::instantiate_type_completion` owner retains the unverified Index-origin reachability/final-query concern; no confirmed defect or repair here. |
| Other F work | Optional N6/N7 compiler controls retain their plan owners; Part V, C-V1 and final delivery gates remain open. |

Historical documentation-only handoff: review these documents with Opus 5.5 xhigh within this same static
scope. Any review advice requiring execution or code edits remains an explicit
deferred obligation. Return to the owner after documentation review; do not
launch another run. Preserve N0–N8b/P0/P1a/P1b and every partial N8c asset,
uncommitted. Only a separately authorized ordinary correctness task may take
up the successful-case recommendation; blocked proof is not its prerequisite.

The follow-up's preservation comparison is saved in
`.cc/temp/n8c-static-preservation-result.json`: only `docs/flow-plan.md` and
the status paragraph of `docs/flow-design.md` changed, and this document was
added. Source, tests, tools, fixtures and distribution bytes were unchanged.
This is a static invariant check, not a runtime or test pass.
The review-response audit `.cc/temp/n8c-static-review-response.json` also
records hashes for all thirteen receipt files and confirms that the original
receipt hashes and all non-documentation repository bytes remain unchanged.
The three blockers are addressed by the ten-cell product-preservation gate,
the explicit transport reproducibility gap and the complete receipt inventory.
All five optional refinements are incorporated: request/result provenance,
manifest binary digest, timestamp-limited capture window, both nullable
relation shortcuts and the distinction between first structural demand and
unproved repair sufficiency. At that handoff, runtime obligations remained
future work under the historical charter's `documentation-only` and
`respect-block` invariants.


## N8c-facts ordinary correction

The existing `getTypeFactsWorker` port in `evaluation/facts.rs` now handles
`TypeFlags::OBJECT`, the possible-facts mask, Anonymous inventory resolution,
and function-object classification before `Model::get`. The three structural
object branches became one decision. Base-constraint acquisition still runs
first; union/intersection combination, masks, primitive/nonprimitive and
literal/enum distinctions, and `NativeSequence` completion stay with their
existing owners. Existing anonymous and function-object operations retain
actual structural demand, including the evolving-array flag early-out.

Under `ENVELOPE.md`'s local CLI/service envelope, this follows Ousterhout's
information-hiding and pull-complexity-down principles: every facts caller
receives the complete native decision. A switch workaround would distribute
that decision; a new structural view would add an abstraction for a type whose
members must not be fabricated. Neither was added. Relations, switch logic,
array finalization and the product failure policy are unchanged.

`fixtures/types/flow-object-facts/requests.json` is the exact frozen 91-request
inventory (SHA-256 `a363ad703e6ef0656b3a633165d8f3c9ad7816e19f3fbd65d4cc748f0716c444`).
The separate `expected.json` contains fresh TypeScript 7.0.2 answers, source
commit `2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, resolved config options,
all captured source/config hashes, selected locations, and before/after-summary
acquisition evidence. `nullable` retains `strict: true` and sets only
`strictNullChecks: false`, so automatic inference remains enabled.
`tools/type-flow-object-facts-oracle.test.mjs` uses fresh ordinary baseline
`compilerHookOracle` and `typeOracle` requests at exactly those positions.
It asserts source/version pins, input bytes, options, location and summary,
and rejects error-type acquisitions or recorded recovery failures. All 91
have zero such acquisitions/failures and no demand diagnostics. No semantic
diagnostic sweep, failed native request, inventory expansion, old exploration
script or draft transport oracle was run.

The first registered capture intentionally ended at the absent expected-data
file after all 91 requests completed. Its saved compiler output supplied the
new expected artifact; a second fresh registered run verified it before Rust
used it. This capture failure is not the behavior RED.
`tests/type_flow_object_facts.rs` then produced exactly eleven successful-type
assertion failures, with 80 positive controls, ten product-only whole-failure
controls and one inventory assertion passing. After the facts correction, all
102 tests pass. All eleven summaries match the verified native answers,
including nullable `switchTypeof`'s `(string | number)[]`; no later union-owner
correction was necessary. The ten product-only cases still return
`Internal/internal_failure`, with no successful or partial result. Their
final outcomes confirm failure preservation; the relation weak-target route
remains source-traced, not a newly instrumented runtime-stack claim.

### Terminal validation receipts

Each directory under `.cc/temp/n8c-facts/receipts/` contains the exact `cctl`
argument vector, UTC start/end bracket, terminal response, and before/after
SHA-256 manifests of checked inputs. The final batches include canonical
validation tools, pinned compiler source/package inputs, cached overlay
manifests, and the full repository source/test/fixture closure. No checked
input changed during any run. The RED-to-GREEN manifests differ only in
`facts.rs`; the regression, goldens and all existing fixture bytes are equal.
The table reports UTC on 2026-10-26; full precision is in each `receipt.json`.

| Receipt directory | UTC start–end | Run | Terminal result |
| --- | --- | --- | --- |
| `native-capture` | 22:06:12–22:07:43 | `vrun-c025f038-a799-45fa-8ae7-21e37a12107f` | Capture complete; missing expected file (not behavior RED) |
| `native-verify` | 22:08:18–22:09:28 | `vrun-6c0f53c1-4948-47fb-8ad6-7c6d172e60aa` | 1 oracle test passed, 0 skips |
| `rust-red` | 22:09:55–22:10:11 | `vrun-9687aef7-1976-4d26-8b8f-64dba9614247` | 11 expected assertion failures; 91 passed |
| `rust-green` | 22:10:41–22:12:47 | `vrun-fda41019-9cbb-46dc-81b4-74a8f9a3fc76` | 102 tests passed, 0 skips |
| `rust-compatibility` | 22:13:13–22:13:34 | `vrun-2e628952-b667-4272-87b5-edf5eb5745fc` | Explicit 13-file Rust batch passed, 0 skips |
| `oracle-compatibility` | 22:14:09–22:15:17 | `vrun-c75ce949-e54b-4849-866d-c5c8086886eb` | Explicit 3-file oracle batch: 4 passed, 0 skips |
| `rust-full` | 22:15:34–22:21:21 | `vrun-660ba404-48da-4ec6-bf58-7a52c24b5e3d` | Full Rust passed; 3 platform skips |

The 13 Rust files are exactly the authorized object-facts, facts, truthy
operators, evolving, switch flow/properties, continuation, basic flow, loop
cache, flow identity/predicates, identifier completion and intersections
batch. The oracle batch is exactly the new positive oracle, `type-facts` and
`type-oracle-sessions`. The initial full Rust gate ran once, alone, using
`cctl validate run test --queue-if-busy --scope full` (plus receipt JSON output).
Production `facts.rs` SHA-256 throughout the initial GREEN, both batches and
initial full Rust:
`c59d6820d3506e5386e4f53152e082b5da83ecb29d356d9168e987fb4749d4f3`.
The formatting-only revision preserved those production bytes. The later
advisory comment changes the source hash and has separate validation below.

All prior uncommitted work is preserved. `tools/type-oracle.mjs`, its hooks,
the draft failure oracle, existing cases/configs, and all flow-family inputs
remain unchanged. External guidance was inspected: no operation, flag,
selector, output cap, failure category or service/editing contract changed,
so no generated-file or version churn is needed. Broader narrowing guidance
and `flow_required` retirement remain N9's work. The initial submission left
engine checks and blocking Opus 5.5 xhigh review pending; the formatting
acceptance follow-up is recorded below.
The N8c evidence owner retains the unfinished transport/native-failure proof
and missing cells; the N8c closeout owner retains broader failure delivery
proof. The formatting acceptance finding and its disposition are recorded
below; the later round-two review pass and optional advice are recorded in
the next follow-up section. Depth-tail,
presentation/generics work, Part V and completion of F remain outside this fix.

Final preservation and single-owner checks are recorded in
`receipts/invariant-audit.json` under `.cc/temp/n8c-facts/`. One remaining
full-suite test service was stopped after the gate; `receipts/process-closeout.json`
records the verified process and cleanup. No task product/oracle processes
remain, and no service-lifecycle change was made.


### Formatting acceptance follow-up

The acceptance check identified two rustfmt differences in
`tests/type_flow_object_facts.rs`: wrapping the `include_str!` expression and
the location assertion. Both requested changes are applied. This revision is
formatting only, so there is no new behavior RED. Production code, oracle
code, expected data and existing fixtures are unchanged; no new native
requests or production changes were made.

Registered `format` passed in `vrun-2d79186d-04a6-4a12-acde-37a852d6f64c`
(2026-10-26 22:26:21–22:26:39 UTC). The single regression file then passed all
102 tests with zero skips in `vrun-d7915d6d-7167-44ea-af60-8889cc9cdcf8`
(22:26:52–22:27:05 UTC). Exact commands, full timestamps, terminal outcomes
and before/after checked-input hashes are in `receipts/review-format/` and
`receipts/review-format-regression/` under `.cc/temp/n8c-facts/`; neither run
had input changes. The original full Rust receipt applies to unchanged
production bytes and the pre-format test bytes. The new scoped receipt
verifies the formatted regression; no second full run or oracle replay was
performed for that formatting-only revision. The candidate then returned for
subsequent acceptance checks and review.


### Round-two optional advice

The candidate passed Opus 5.5 xhigh review. These dispositions respond to the
three optional advisories; they do not expand the ordinary correction.

- **run-63c005ba-d137-4751-a39b-46b6fec5cee1.object-facts:round:2:reviewer-1:1 — deferred.**
  Runtime proof that the failure moved from facts to the relation weak-target
  operation remains with the N8c closeout owner. The ten controls prove only
  preserved whole `Internal/internal_failure` results. No error-message check,
  instrumentation or native-failure experiment was added. This respects the
  charter's bounded ordinary mission, `bounded-native-queries` invariant and
  native-failure-experiments non-goal; the existing evidence limit remains.
- **run-63c005ba-d137-4751-a39b-46b6fec5cee1.object-facts:round:2:reviewer-1:2 — addressed.**
  Added one comment at the unreachable structural-view arm naming
  `Model::flags` as the owner that assigns OBJECT to every type producing
  those views. Removing that exact comment reproduces the reviewed production
  file byte for byte. No new behavior RED applies to this comment-only edit.
- **run-63c005ba-d137-4751-a39b-46b6fec5cee1.object-facts:round:2:reviewer-1:3 — declined (no implementation change needed).**
  The behavior is already correct: when the mask requests no object facts,
  native `getTypeFactsWorker` returns none without demanding a reference
  target's structure, including while that target is being built. Preserving
  that short-circuit avoids an unnecessary demand; it does not tolerate an
  actual failed dependency. The observation is retained here for later review.

Registered format and full Rust were rerun serially, with full Rust alone,
on the final comment-bearing production bytes. No oracle requests were added.
Exact commands, UTC brackets, terminal responses and transitive checked-input
hashes are retained under `.cc/temp/n8c-facts/receipts/`:

| Receipt | Run | UTC start–end (2026-10-26) | Result |
| --- | --- | --- | --- |
| `advisory-format` | `vrun-902eb74e-834a-414a-be10-6351a485b3f8` | 22:35:10–22:35:21 | Passed |
| `advisory-full` | `vrun-89365c06-1080-4584-bd4b-057c92de83d3` | 22:35:44–22:41:41 | Passed; three filesystem-platform skips |

Final `facts.rs` SHA-256: `c2e30f834ae00da91a109a4f90fa34571e5427315c13e723345cf5c1fc4bff53`.
The earlier full-suite receipt remains evidence for its earlier bytes; this
new full run covers the comment revision and formatted regression together.
The executable code, tests, native expectations, request inventory and all
prior unrelated work are unchanged by this advisory follow-up. The follow-up
preservation and process check is in
`receipts/advisory-closeout.json`. No independent re-review of the added
comment is claimed. Work remains uncommitted; broader
N8c proof and F completion remain outside this correction.

## N8c-delivery closeout cross-reference

The later [product delivery proof](flow-switch-delivery-evidence.md) passes the
selected ten existing failures across Q4 expansion off/depth 0/depth 2, direct
and service text/JSON, strict file output and same-process health, with fourteen
accepted positive controls. It changes no production or compiler evidence and
remains uncommitted. Round-one Opus 5.5 xhigh review passed; the dedicated
record retains optional advice dispositions and follow-up validation. This extends delivery proof
only: it does not establish runtime weak-target attribution, graph child-label
execution, Q3/Q5 reachability, other historical failure cells or the blocked
native matrix. Those retain the closeout/consumer and evidence owners above;
broader N8c and capability F remain incomplete.


## N8c-consumers closeout cross-reference

The [bounded consumer proof](flow-switch-consumer-evidence.md) passes all eight
selected profiles at the independent call-result Q4 declaration, member seed,
member candidate and spread-construction surfaces. Each preserves the exact
whole `Internal/internal_failure`; reference/construction file filters and
named-key presence give identical complete results after only the irrelevant
caller use is removed. These are product policy and metamorphic assertions;
unchanged N8a supplies the independent native-backed semantic inventories.
There is no new compiler execution, product defect or production repair.
The proof is uncommitted and passed Opus 5.5 xhigh review, as reported by the
owner. The consumer record documents optional advice changes and their checks;
no independent re-review of that follow-up is claimed.

This closes no historical evidence gap by implication. The next N8c closeout
disposition is recording the reviewed bounded consumer obligation as satisfied,
followed by explicit treatment of the weak-target runtime-attribution advisory and
the separately blocked, unaccepted native matrix before N9. Equal errors do
not establish an internal call stack. The fourteen other historical failure
cells, missing matrix cells and transport reproducibility keep their evidence
owner. Broader N8c/F and the other scopes in the plan remain open.
