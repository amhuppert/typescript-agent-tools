# Enum summary continuation: P5a proof and bounded P5b design

P5a establishes two reachable public continuation mismatches with production
Rust unchanged above `1d203535f29620e7c2c131ac127fafcad05e519f`. Both arise in
short lazy property summaries. Union formatting interrupts before returned
constituents are displayed; enum spelling interrupts before a later sibling.
The temporary final-query assertion failed for these missing acquisitions in
all three requested modes. Repaired controls pass. This is proof/design, not
an implemented correction or completion of capability F.

The governing scope is the P5a charter and explicit user instruction, with
AGENTS.md's ownership/final-outcome rules and the reviewed
[type presentation contract](type-presentation-reduction.md). Historical
proposal-only ticket language does not override that instruction. Accepted
P2b/P3b/P4b behavior remains the baseline, including their separate fidelity
limits. Round-one review passed; its four optional advisories are addressed in
the review follow-up below. Review certification is distinct from implementation
checks and does not authorize a production correction in this increment.

## Envelope and exploration bound

The envelope is the local single-author CLI and serialized per-project service
in ENVELOPE.md: request-local checker state, hostile source data, disposable
runtime state, large projects, and bounded summaries. No new protocol, persistent
state, serializer, retry, transport or public option is justified.

Exactly **two families and seven source templates** were explored, counting
repairs. Each uses one strict/noLib/esnext config with the same small valid
globals. No const, ambient, isolated or loose matrix was needed: the selected
native rule checks a nonconstant initializer of an ordinary enum, and none of
these witnesses asks an option-dependent enum question. Existing native enum
suites retain their broader distinctions and unchanged expectations.

Dedicated assets are in `fixtures/types/enum-summary-continuation/`, with the
ordinary oracle in `tools/type-enum-summary-continuation-oracle.test.mjs` and
five correct final-query controls in `tests/type_enum_summary_continuation.rs`.
The failed sources remain native fixtures, not passing product characterizations.
All sources fit well below 512 bytes of rendered summary and 32 nested visits.

| Template | First property | Initializer return | Later dependencies | Native summary / disposition |
| --- | --- | --- | --- | --- |
| union-failed | `E.A \| { child: MissingChild }` | `MissingEnum` | child, then `MissingTail` | `{ first: E.A \| { child: MissingChild; }; tail: MissingTail; }`; public RED |
| union-enum-repaired | same | `number` | child, then tail | same spelling; correct whole failure retains child and tail |
| union-repaired | `E.A \| { child: string }` | `number` | healthy | `{ first: E.A \| { child: string; }; tail: boolean; }` |
| spelling-failed | `E.A` | `MissingEnum` | `MissingTail` | `{ first: E.A; tail: MissingTail; }`; public RED |
| spelling-enum-repaired | `E.A` | `number` | tail | same spelling; correct whole failure retains tail |
| spelling-repaired | `E.A` | `number` | healthy | `{ first: E.A; tail: boolean; }` |
| union-coalescing | `E.A \| E.B \| true \| false \| null \| undefined` | literal enum members | healthy | `{ first: boolean \| E \| null \| undefined; tail: boolean; }` |

The first six use `enum E { A = bad(), B = 1 }`. The seventh uses
`enum E { A = 0, B = 1 }`; it separates healthy coalescing/nullable ordering
from recovery evidence. Every selection is the final `/*#query*/value` at
line 4, column 11, except coalescing at line 3, column 11. Each config names
only its corresponding source and `globals.d.ts`. Stop condition was met at
these witnesses and controls; no eighth template or new owner was explored.

## Separate owner and caller maps

Pinned native source: TypeScript Go 7.0.2, commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`. Source searches covered all Rust
copies of the six native function names and all completion/admitting callers.
The source extraction and compiler overlays are retained with the receipts.

| Native question | Product owner and cache contract | Actual callers relevant here |
| --- | --- | --- |
| `checker.go:23783 getDeclaredTypeOfEnum` | `evaluation/enums.rs::declared_enum_type_completion`: actual parent symbol; install each member slot from its own value acquisition, then install the completed parent union with accumulated recovery | `declared.rs::declared_type_completion`, through `declared_reference_type_completion`; cold member acquisition and both display parent reads |
| `checker.go:23835 getDeclaredTypeOfEnumMember` | `declared_enum_member_type_completion`: warm member slot replays its own completion; cold parent computation returns its completion mapped to the installed member identity, without rereading that slot | type annotation `E.A` while acquiring lazy property `first`; the actual member and parent remain distinct |
| `checker.go:23846 computeEnumMemberValues`, `getEnumMemberValue` | `enum_member_value_completion` and `compute_enum_member_value_completion`: computed flag published before ordered member evaluation; cached value slot distinct from declaration flag | cold parent acquires A, computes A and B; later B read sees computed flag and its clean installed value; ordinary `bad()` initializer checks its return annotation |
| `checker.go:25378 getBaseTypeOfEnumLikeType` | `base_type_of_enum_like_completion`: only an actual member symbol asks its actual parent's declared type; other enum-like types retain identity | `formatted_union_types_completion`; also subset/widening callers in enums/unions, outside this repair |
| `printer.go:383 formatUnionTypes` | `formatted_union_types_completion`: Boolean coalescing, complete enum group coalescing, canonical null/undefined suffix; member parent acquisition retained in its NativeSequence | diagnostic serializer `native_display.rs` already composes its result; public `presentation.rs::summary_body` immediately admits it before iterating the returned constituents |
| `nodebuilderimpl.go:3233 typeToTypeNode`, EnumLike branch | `native_display/enums.rs::diagnostic_enum_type_node`: render parent name, acquire parent's declared type, compare identity to choose parent-only or qualified/indexed member spelling | complete native diagnostic serializer; `enums.rs::enum_display_summary` calls `diagnostic_type_display_completion(DEFAULT)` and immediately admits it; public summary dispatches here **before ordinary alias dispatch** |

These last two operations are separate questions. Neither the coalescing rule
nor member spelling moves into the other. `source/enums.rs` owns source recipes,
not declared-type acquisition. `evaluation/relations/enums.rs` reads member
values for relations; `check_enum_declaration_completion` and
`check_enum_member_completion` own declaration checking. None needs a change.

Public caller map:

- `Project::type_of` establishes the selected root, then `presentation::present`
  runs `complete_summary`. These witnesses establish an anonymous object without
  acquiring its lazy enum property. P3b carries the completed property read into
  the existing summary sequence, which exposes both selected admissions.
- `present` calls `Graph::build` only after root summary succeeds. All six RED
  outcomes fail the root summary; **none proves graph execution**. Only the Found
  controls (`union-repaired`, `spelling-repaired`, `union-coalescing`) execute
  expansion at depths 0 and 2. The initializer-repaired rows
  (`union-enum-repaired`, `spelling-enum-repaired`) also fail the root summary
  and never enter `Graph::build`. `graph_summary` uses the shared
  summary body for node/omitted-edge labels but has its own final admission and
  source suffix. Failed graph-label continuation remains unproved here; P5b may
  add one separate bounded graph witness if needed.
- Q5 `constructs.rs` calls `bounded_summary` for declared targets, construction
  instances, contextual types and alternatives. It shares `complete_summary`;
  this is a caller map, not a new Q5 reachability proof. No Q5 enumeration or
  relation contract changes.

`summary_at` prepares the actual visited node, then `summary_body` uses that
node for enum/alias dispatch and the prepared structural body only afterward.
Do not re-enter preparation on an origin or move enum dispatch behind aliases.
The nominal enum union in the healthy coalescing row spells `E` without a
member-parent spelling read. It is not evidence that every enum reaches the
ordinary union body.

## Native phase and acquisition evidence

Each row runs three fresh requests: observed hook, plain hook, ordinary public
API. Both hooks use baseline history, one checker and ordinary `TypeToString`;
no alternate no-reduction/no-truncation flags or extra enum demands are supplied.
API requests set `properties: false`, preventing the helper's separate property
traversal before root serialization. API diagnostics are requested after the
summary and corroborate membership only. Hook diagnostics are the checker's
already-emitted diagnostics; no whole-file diagnostic sweep intervenes.

`beforeSummary` is taken after initial query acquisition, before the one summary
call. All seven rows have six acquisition stream entries, no errorType exit and
no diagnostics at that boundary. The hook ends after that serializer, root
errorType inspection and copying observations. There is no later oracle property
walk whose errors could be mistaken for summary acquisitions.

The small opt-in `inspectEnumContinuation` overlay is active only together with
`inspectDiagnosticContinuation`. It reuses the existing boundary stream, adding
entry/exit offsets for parent, member, value computation, base lookup, union
formatting and enum spelling. Immediately after the native existing cache getter,
it samples only the already-held `links.declaredType` or computed flag. Cache
boundary `flags=0` means cold, `flags=1` warm; these are observer data, not compiler
flags. It calls no semantic getter or ID allocator, changes no native return,
branch, cache, limit, process handling or compiler identity, and adds no generic
tracing framework. The original process path and request fixture hook are unchanged.

The dedicated test compares all prior fields recursively between plain and
observed results. It separately compares every preexisting diagnostic boundary
in order (discarding only new enum records and their shared ordinal counter).
It pins exact new phase tuples, annotation failure byte spans, source hashes,
request positions, summaries and diagnostic membership in `expected.json`.
The native offsets below count entries in the existing acquisition stream,
not diagnostic count or synthetic acquisitions.

| Phase | Union failed and repairs | Spelling failed and repairs |
| --- | --- | --- |
| clean initial root acquisition ends | 6 | 6 |
| cold member, cold parent, cold enum values enter | 9 | 8 |
| bad return annotation exits (failed row only) | entry index 15, `MissingEnum` | entry index 14, `MissingEnum` |
| initializer expression exits (failed row) | index 16, errorType | index 15, errorType |
| values complete; B's warm computed check; parent/member complete | 17 | 16 |
| property acquisitions finish | 24 | 20 |
| union formatting → base lookup → warm parent read, all complete | 24, no new expression acquisition | not entered |
| enum spelling → warm parent read, complete | 24, no new expression acquisition | 20, no new expression acquisition |
| later child annotation failure | index 26, `MissingChild` | absent |
| later sibling annotation failure | index 32, `MissingTail` | index 22, `MissingTail` |

Repaired annotations retain the same phase offsets with healthy type values.
Coalescing has cold A/parent/values at 9, warm B member slot at 11, formatting at
28 and one warm parent read. Returned enum-parent spelling at 28 does not ask
for its parent. Boolean/null/undefined controls add no recovery.

A warm parent read **replays a cached completion counted as a cause** under the
product declared-type owner's actual policy. This is not fresh initializer or
expression acquisition and produces no new native diagnostic. The stored
NativeCompletion retains the recovery of the operation that installed it.
Conversely, warm `computeEnumMemberValues` skips evaluation;
B's own value is clean, so it adds no failure. Cold member lookup does not
replay A's installed slot after acquiring the parent. This is why parent/member
identity and slot publication matter to multiplicity.

Native plain-property serialization also records two `getTypeOfSymbol` reads
per property. P3b's accepted public operation retains one read and its value;
this increment does not convert native-only property rereads into extra Q4
causes. The P4b required-initialized predicate limit is unrelated. Source-sorted
`[2304, 2304, 2304]` and `[2304, 2304]` establish diagnostic membership only;
they cannot count parent-cache recovery or determine acquisition order.

## Final public assertion RED

Archive: `.cc/temp/p5a/receipts/type_enum_summary_continuation_red.rs`,
`public-red.json`, and `public-red.terminal.txt`. Registered run
`vrun-a049cb58-ad59-4a76-a996-27aaa7c6c094` compiled and executed the single
integration file, failing its final assertion **“final Project query omitted
acquired causes”**. This was an assertion RED, not setup/import/build failure.
Production was unchanged. All seven rows were tested with `(expand, depth)`
`(false,0)`, `(true,0)`, `(true,2)`: six mismatches, fifteen correct controls.
The archived source is removed from `tests/`; only the five correct controls
remain in the lasting test.

For both failed sources, every mode has primary `InvalidSemantic`, reason
`UnresolvedSymbol`, message `cannot find \`MissingEnum\``, canonical path to that
source in the disposable fixture, start **1:25**, exact range **1:25–1:36**.
All secondary causes have the same kind/reason and `cannot find \`NAME\`` text
for their respective dependency. `omitted_causes` is **None**, never an elision
or unsupported partial answer. The archive preserves the full terminal errors,
including actual canonical temporary paths; the test checks the path against
the fixture's canonical file rather than hard-coding a process-specific path.

| Source | Actual secondary causes | Required ordered secondary causes |
| --- | --- | --- |
| union-failed.ts | MissingEnum 1:25–1:36 | MissingEnum 1:25–1:36 (format parent); MissingEnum 1:25–1:36 (spelling parent); MissingChild 3:46–3:58; MissingTail 3:68–3:79 |
| spelling-failed.ts | MissingEnum 1:25–1:36 | MissingEnum 1:25–1:36 (spelling parent); MissingTail 3:42–3:53 |

The primary is the retained property's cold enum acquisition. Union formatting
then replays one cached parent completion, currently admitted immediately.
Completing that operation must visit its actual returned E.A and object child;
E.A spelling replays a second cached parent completion, and the child and sibling
then acquire their own unresolved annotations. Spelling-only independently
isolates the second admission without entering union formatting. Thus the union
row is not used alone to infer the spelling defect, and the combined expected
sequence does not deduplicate legitimate repeated parent reads.

**Attribution limit:** the union row's current public output alone does not
isolate the union-formatting admission. If formatting returned a clean
completion, the downstream E.A spelling admission could still stop the row with
exactly two total MissingEnum occurrences before MissingChild. Attribution to
formatting therefore combines the observed native `formatUnionTypes` →
`getBaseTypeOfEnumLikeType` → warm parent read with the verified product
`declared_enum_type_completion` warm branch, which returns the stored completion
including recovery. The spelling-only row independently proves the spelling
interruption. The archived union RED requires three total MissingEnum occurrences
(cold property acquisition, formatting replay, spelling replay), then child and
sibling; restoring it in P5b will detect a missing replay or wrong attribution.
No separately isolated union public witness is claimed. P5a retains seven
templates; no eighth template or production change is needed for this
clarification.

Initializer-repaired union has primary MissingChild **3:46–3:58** and one
secondary MissingTail **3:68–3:79**. Initializer-repaired spelling has primary
MissingTail **3:42–3:53** and no secondary causes. Both remain whole failures,
with no omitted causes. Fully repaired/coalescing rows are Found, exact native
summary, no issues, no summary truncation, and expansion present exactly when
requested. These controls isolate the initializer's recovery from later display
work and show that caps or root acquisition do not explain the REDs.

## Recommended bounded P5b contract

Recommend one bounded implementation increment with **two distinct owner-level
continuations**, limited to these evidenced public summary questions:

1. Public union formatting consumes the actual completion returned by existing
   `formatted_union_types_completion(..., false, ...)` through the current
   invocation-local `SummaryContext::sequence`. It then formats those exact
   returned constituents under existing visit/byte policy. Keep coalescing,
   enum parent lookup, canonical nullable order and caches in `evaluation/enums`.
2. The enum summary bridge exposes the actual diagnostic display completion,
   mapping its completed string to the existing public representation without
   admitting recovery there. Public enum dispatch reads that completion through
   the same invocation-local sequence and applies existing bounded-token policy.
   Keep `DiagnosticTypeFormat::DEFAULT`, enum-member parent/name logic and the
   complete native diagnostic serializer in their current owners. Do not build
   another serializer or synthesize/retry a spelling after failure.

The public operation remains complete: keep root/Q5 and graph final admission
where they are, after normal scope cleanup. No caller catch, reread, pending
side channel or evaluator-wide state is needed. NativeCompletion carries the
real value and ordered evidence; an outer error without a value interrupts
immediately. Invalid recovery stays a whole product failure even when the
native string is useful. Preserve unsupported-child/property identity, original
TypeId/alias/enum identity, graph inventory/edges and source suffix policy.

The bounds remain 512 UTF-8 bytes and 32 nested summary visits (independent of
requested graph depth), plus existing graph node/byte limits. Only retained
children acquire types; this design does not demand omitted children or force
whole graph inventory. Preserve established literal checkpoints and rollback
for body errors, discarded clauses and graph suffix replacement. The known
final-admission caveat remains: body success followed by sequence admission
failure does not take the earlier `result.is_err()` rollback branch. Existing
callers abandon that operation; P5b introduces no catching/reusing caller, so
this is not new rollback repair scope.

Alternative: catches or rereads in root/property/graph callers would expose
cache policy and enum formatting order to multiple callers, risk different
member/parent recovery, and require reconstructing values an outer failure does
not possess. Carrying completions through the existing complete operation
keeps one owner per decision and reduces change amplification and caller
knowledge (Ousterhout P04/P06/P10/P12). A presentation-wide conversion or
shared enum “decision” is larger than this evidence and violates the distinct
native questions. No new public API or agent distribution surface is needed.

P5b should restore the archived behavior assertion, retain correct controls,
and establish any additional graph-specific witness separately before claiming
that caller's recovery path. This design does not claim universal enum coverage,
Q5 recovery reachability, graph-failure execution or repaired production behavior.
Parameter optionality/name/predicate/type-parameter admission, late signature
argument/synthetic-array recovery, property placeholder/mode advisories and
reread fidelity, generic Index-origin instantiation, diagnostic wording,
binder/service lifecycle, N8c, N9, C-N1 and Part V remain separate owners.

## Validation and preservation

Receipts under `.cc/temp/p5a/receipts` bind argv, UTC start/end, terminal output,
source/test/fixture hashes before and after each run, pinned compiler sources,
compiled overlay manifests/content hashes and Rust executable hashes. Cached Go
binaries are verified against their manifest on every hook request; the two
selected overlay binaries were additionally SHA-256 checked and their manifests
and overlay bytes archived under `compilers/`. The original certified native
records remain in `receipts/native/`. Routine oracle reruns now write to
`.cc/temp/enum-summary-continuation/`, outside that archive; any future evidence
capture must copy records explicitly into a distinct receipt location.
Request records include exact
source/config/positions and captured input hashes. No broad goldens were changed.

The initial dedicated oracle passed in `vrun-9427d0f6-33f4-472d-9055-24b5885ddb60`.
The phase-pinned dedicated oracle passed in
`vrun-bba1fa4a-1acb-446f-99d5-049a50b5a011`, and the first six-file compatibility
batch passed in `vrun-49b70382-2679-47dc-82db-6e2d30e2f59a` (23 tests, zero skips).
The receipt wrapper was then extended to hash the ordinary API package/native
binary explicitly before and after each command, in addition to Go overlays and
Rust binaries. The final dedicated rerun
`vrun-0593988a-a661-4bc1-b570-b99fcc2148f4` passed (one test, zero skips);
the corresponding compatibility/Rust gates are recorded below. These reruns
close the compiler-hash receipt gap; they do not expand the candidate matrix.
A preliminary format check requested one line wrap in the new Rust control;
that exact formatting-only correction was applied. Test-first is inapplicable
to the documentation and observation-only harness wiring; the behavior claim
uses the genuine final-query RED above, with no production implementation.
Validation submissions are serial and use explicit file paths, despite the
runner's displayed `scope changed` label. No changed-file harness selection,
raw cargo, full Rust suite, evolving-switch oracle, process-failure experiment,
new workflow, detached job or commit is part of this increment.

| Final registered checkpoint | Run | Terminal result |
| --- | --- | --- |
| Dedicated ordinary oracle, exact file | `vrun-0593988a-a661-4bc1-b570-b99fcc2148f4` | 1/1 passed, zero skips |
| Explicit six-file ordinary compatibility batch | `vrun-0fefe332-7bbb-4db0-b834-04b69fcb3d2b` | 23/23 passed, zero skips |
| Explicit seven-file Rust batch | `vrun-1ad70d7a-67de-4d39-b5f4-7341679de8e4` | passed, zero skips |
| Full registered format | `vrun-a1a07294-c7d4-4acf-a537-b5c0caaa6108` | passed |
| Full registered lint | `vrun-63c33d7e-5746-4541-9da5-80eee1e4ec36` | passed |

The compatibility argv names `tools/type-native-enum-types-oracle.test.mjs`,
`tools/type-native-enum-relations-oracle.test.mjs`,
`tools/type-presentation-reduction-oracle.test.mjs`, plus the directly affected
ordinary diagnostic/property/signature continuation tests. The Rust argv names
`tests/type_enum_types.rs`, `tests/type_enum_relations.rs`,
`tests/type_presentation.rs`, `tests/type_property_summary_continuation.rs`,
`tests/type_signature_summary_continuation.rs`,
`tests/type_diagnostic_continuation.rs` and the new correct control file.
All commands were awaited to terminal completion before the next submission.

`invariants.json` compares every starting nonignored file against the final tree:
only `tools/type-oracle.mjs` and the two requested current-status documents differ
among preexisting files; none was removed. Production Rust, all old tests/goldens,
and HEAD are unchanged. Removing exactly the three opt-in observer insertions
reconstructs the starting oracle helper's SHA-256; `observer.diff` records this
increment separately from accumulated work. There are 19 new maintained files,
seven candidate sources plus shared globals, and no temporary RED in `tests/`.
`stability.json` verifies unchanged executable inputs across every validation.
The exact failed test, inputs, owner sources, search results, compiler provenance
and terminal records remain under the receipt directory. No task command remains
running at handoff; no commit was created.

At the initial handoff, the configured workflow's engine format/lint checks
and **blocking Opus xhigh review** using the Ousterhout focus were pending.
The owner subsequently reported that the work passed review and supplied four
optional advisories. No new workflow or substitute reviewer was launched.

## Round-one optional advice dispositions

All four advisories below are addressed in this documentation/output-location
follow-up. No production Rust, native observer, fixture, golden, cause expectation
or template count changes. Test-first is inapplicable to prose and this mechanical
output-path wiring; rerunning the dedicated ordinary oracle verifies its existing
behavior and that the original receipt archive remains unchanged.

- **run-dfecd7c9-af73-48d8-88b7-20cfe7345543.enum-continuation-proof:round:1:reviewer-1:1 — addressed.** Named the union attribution basis and its limit explicitly: current public output alone cannot isolate formatting from downstream spelling; attribution also uses the native phase observation and the product's verified cached-completion replay. The three-occurrence archived RED remains P5b's required check. No eighth template was added.
- **run-dfecd7c9-af73-48d8-88b7-20cfe7345543.enum-continuation-proof:round:1:reviewer-1:2 — addressed.** Restricted the expansion-execution claim to the three Found controls. Both initializer-repaired rows fail before `Graph::build`.
- **run-dfecd7c9-af73-48d8-88b7-20cfe7345543.enum-continuation-proof:round:1:reviewer-1:3 — addressed.** Routine oracle output now goes to `.cc/temp/enum-summary-continuation/`; the certified `.cc/temp/p5a/receipts/native/` records remain untouched. Follow-up receipts are separate under `.cc/temp/p5a/review-follow-up/`.
- **run-dfecd7c9-af73-48d8-88b7-20cfe7345543.enum-continuation-proof:round:1:reviewer-1:4 — addressed.** Reworded warm parent reads as replayed cached completions counted as causes, distinct from fresh initializer/expression acquisition and new diagnostics.

Follow-up validation: registered dedicated oracle
`vrun-01df0fcb-ec12-4fc2-8ee9-fae3de90c4a4` passed (one test, zero skips).
`review-follow-up/integrity.json` verifies every pre-follow-up receipt file is
byte-identical, all seven fresh records match the archived records except UTC
capture timestamps, and the validation's inputs remained stable. Only this
evidence document and the dedicated oracle's output path/comment changed among
maintained files. No additional Rust or broad oracle rerun was needed: production,
observer semantics, fixtures and expectations are unchanged.
