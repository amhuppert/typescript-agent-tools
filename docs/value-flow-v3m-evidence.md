# V3m: ordinary function objects and own prototypes

Status, 2026-10-29: independent blocking engine Astra review passed. The optional
anchor correction below is checked but has not received a new independent review.
Owner acceptance remains separate; full V3, C-N1 and Capability F remain incomplete.
The initial handoff and its original checked hashes are retained below.

## Authority and baseline

Active `.cc/session-alignment/charter.md` and `docs/flow-acceptance-policy.md`
govern. The frozen slice is
`.cc/run-docs/run-52c5c160-2d29-43b1-af12-64661eca764a.function-objects/v3m-handoff.md`.
Its simultaneous callable/object identity, inclusion-store and conservative
terminus/escape contracts govern the representation below.

Baseline is accepted V3l tree `72d578bb73b91394e914f17e8f999d64bcc9bbb4`, above
unchanged HEAD `1d203535f29620e7c2c131ac127fafcad05e519f`. All 22 latest V3l
artifact hashes match that tree; the handoff's owner-acceptance and selection
prose postdates it. Accumulated implementation remains uncommitted.

## Implementation and focused proof

`Facts::function_object` extends existing ordinary-body admission. Every examined
function origin gains `Allocation::Function`; only declarations/expressions get
MakeConstructor's prototype. Prototype origins use `Graph::owned_site`, ordinary
object lookup, and normal `define`/field storage for the two-way
function.prototype / prototype.constructor relationship. This keeps prototype
fields separate from function fields while sharing storage, watchers and export
traversal. Calls still dispatch on the same function origins. Receiver propagation
and witness search both reuse `receiver_identity` without a function special case.

`lookup` owns function own/computed/terminus and special-write classification.
Computed own reads and deferred writes now share solver operations with array
length. Function.prototype string keys retain external uncertainty under shadows;
symbols remain deferred. The vendored lib.esnext guard covers Function,
CallableFunction and NewableFunction, including the separately classified
`Symbol.hasInstance` and `Symbol.metadata` members. `cross` independently applies
callable entry and owned-storage uncertainty; a function can satisfy both.
Existing visited sets terminate constructor/export cycles. No alternate solver,
Evaluator dispatch, inherited lookup or descriptor engine was added.

The 11 behavior tests in `tests/value_flow_function_objects.rs` assert independently
authored final results for exact fields, aliases, distinct sites/numeric keys,
function receivers, later arrivals, prototype owner metadata, constructor
back-references and terminus uncertainty, replacement inclusion and isolation,
nonconstructible prototype absence/explicit stores, computed names/lengths,
every string terminus and allowed own shadows, special stores, staged operations,
exports/nested callbacks/escapes, overload erasure and unchanged function/return
roots. Library/project requests, direct CLI and service agree on both directions,
complete/partial exits, text/JSON, exact owners and meaningful witnesses.

Heap and unknown-store regressions now assert modeled function/prototype stores;
primitive and external receiver rows retain exact located uncertainty. Existing
receiver/accessor/basics suites preserve free/boxed this and ordinary call behavior.
The array suite additionally checks the shared computed/special-write owner.

The new authored `fixtures/value-flow/function-objects` fixture uses the existing
TypeScript 7.0.2 emitter and Node instrumentation unchanged: two tagged payloads,
eight observed slots and three static-only function/prototype identity rows.
Observed transfers include function fields, a callback receiver, numeric keys,
ordinary calls and an own prototype field. No prototype is runtime-tagged.
The complete oracle now checks 12 fixtures, 95 registered allocations, 142 slots,
138 observed tags and 161 static cases (19 static-only). Runtime observations
are lower bounds, not completeness or performance certification.

Public/agent guidance and registry prose describe this scope and its remaining
boundaries. Source plugin version is 0.1.9; the generated Codex package is untouched.
The reference's changed prose was regenerated from registry text with the existing
renderer's prose conversion; the registered full-reference drift check passed.
Documentation/version wiring has no behavior to pin with a separate RED test.

## Registered checks

Every Rust test invocation selected one explicit file; builds/tests and all
focused checks ran serially. The harness selected only its explicit test file.
Successful test wrappers report zero skips; the harness executed all 11 tests.

| Check | Receipt | Result |
| --- | --- | --- |
| Initial function-object RED | `vrun-6214091d-5e3f-4268-ae2d-bc763af71573` | Four expected missing-field/prototype/receiver behavior failures |
| Initial core GREEN | `vrun-cd77557f-d039-4998-aaab-e135b04fec13` | Passed |
| Boundary RED | `vrun-17895927-d4cc-49a0-8f94-ca73fe61bd09` | Missing terminus/special-store behavior and false complete escaped fields |
| Final function-object suite | `vrun-4cf53fba-f3a6-457e-a793-d69ac5f72955` | Passed, 11 tests |
| `src/lib.rs` | `vrun-3d3bae0b-e868-4b7a-a13f-441d2b16a52c` | Passed, includes Function library guard |
| `tests/value_flow_heap.rs` | `vrun-95be507f-78ea-44c4-81e7-0a4476129563` | Passed |
| `tests/value_flow_unknown_stores.rs` | `vrun-feab8f5c-18b8-405f-baf2-6e74ebe9c339` | Passed |
| `tests/value_flow_receivers.rs` | `vrun-071cd787-4d8d-48c3-be70-06045949bb4b` | Passed |
| `tests/value_flow_accessors.rs` | `vrun-3e01e6cb-2cee-4b4f-a47a-3c131e16c5f6` | Passed |
| `tests/value_flow_accessor_selection.rs` | `vrun-43916c02-eff8-4e60-8550-c939133e2f82` | Passed |
| `tests/value_flow_basics.rs` | `vrun-f9e997b1-d451-41ba-853b-2adb9aca8674` | Passed |
| `tests/value_flow_arrays.rs` | `vrun-81a3ae21-70f7-4f81-ba18-04bd39213d3e` | Passed |
| `tests/cli_registry.rs` | `vrun-c4591ec7-aae6-47e8-9ca0-8747f94c3fff` | Passed |
| `tools/value-flow-oracle.test.mjs` | `vrun-35199b4b-717c-4ef1-9ecc-31c674e4eaf3` | 11 executed/passed, zero skips |
| Final format | `vrun-db4f28ed-47d0-4469-9dc5-fa37da86f6f8` | Passed |
| Full lint | `vrun-2681716e-aefa-486c-a788-98cd74cee776` | Passed |

Intermediate failures remain recorded: `vrun-53559a0a-1409-4f6e-bb78-0c5f9d1fa1ba`
exposed a temporary classification-tuple ordering error;
`vrun-3589818a-9ec0-4d6e-99ca-26dced310661` rejected the test's unsupported
`--limit` invocation; `vrun-e084658d-bbd5-4dcc-8967-b9c1df81013c` identified
lib.esnext.decorators' `Symbol.metadata` member missing from the test's expected
deferred-symbol list. The corrected expectation comes from the pinned library,
not product output. Format receipts `vrun-49cb1d57-2c66-4b9b-b030-98b7ddb3f85a`
and `vrun-ac8b3bb6-4012-4b6c-aea8-2498ede6a4a8` preceded formatting corrections.
None of these setup/format corrections is claimed as behavior-level RED proof.

## Invariant audit and remaining obligations

The audit compares all 6,905 accepted-tree paths with current bytes, accounts for
three hydrated LFS payloads by their accepted SHA-256 identities, and finds no
missing path. Exactly 18 existing paths in the hash table below changed for V3m;
the separate V3l evidence change is the pre-existing owner-acceptance note.
The new test, five fixture files and this report are the only added deliverables.
Historical evidence, the acceptance policy and generated Codex package remain
unchanged. HEAD and the empty staged diff were checked; `git diff --check` passes.
The bounded audit is saved at `.cc/temp/v3m/final-audit.json`.

The final production delta was searched for Evaluator coupling, caching, lossy
identity conversions, `.ok()` and `unwrap_or` failure suppression: none was added.
Ordinary function admission still has its existing flags/erasure owner; one new
creation operation names its ECMAScript rules. Exact key classification stays in
`lookup`; numeric spelling stays in its existing owner. Creation now checks
request control on each precollection iteration. Solver propagation and export
traversal retain their control ticks and visited sets. No resource limit, failure
category, output cap, inherited-lookup rule or runtime backend changed.

The run audit records one session implementer and the existing independent
blocking reviewer contract, both `gpt-6-astra`. No additional agent, reviewer,
lane, commit, merge or release was created. This is implementer validation of the
listed bytes, **not an independent review verdict**. Engine review and its
format/lint gate still determine candidate acceptance.

The run charter's non-goals remain excluded: instance construction, classes,
`super`, inherited lookup, general descriptors, dynamic/symbol keys,
async/generators, native call/apply/bind summaries, precision/cache work and
corpus/performance campaigns. `Symbol.metadata` is classified as deferred, not
implemented. Full V3, C-V0, V4–V8/D, C-N1, final performance/footprint and the
BackendModelInfo timing obligation remain open under active Alignment.

## Checked candidate hashes

These SHA-256 values identify the final code, tests, fixture and guidance. No
independent review coverage is claimed yet. Unchanged focused regressions are
bound by the accepted V3l tree and the receipts above. The publication receipt
identifies this evidence document itself.

| Path | SHA-256 |
| --- | --- |
| `COMMANDS.md` | `b1d1b1b2346187277bd0e873b6c746fd50d2551ff2c004a2fef4fcff5a3ac93f` |
| `SHARED_AGENTS_BLOCK.md` | `c5f791401c4549aaec38c0c4c30b3b58daded5aeb90e509a6a77bc683652e9a2` |
| `docs/cli-reference.md` | `ac374b34d3f49665ebb449a4a45b66ae8f500bad58d7025c22a76214b403254b` |
| `docs/flow-design.md` | `1de93234ac2e2a8cfdb0a6043a0d09c0cfac266c50d6b50aaad174be038fbc88` |
| `docs/flow-plan.md` | `029eccffb794003abd5c59283949c66aee16a4cb6e4cca489827f4111bb4ce4b` |
| `docs/validation.md` | `12b3a8aabda8f05c17bdfb749975140cd130b24f0d75fbf290b3426dc2a50c95` |
| `docs/value-flow.md` | `1fe2fbd717b7128bf235e7151f69a80953411ddcbf4193cfb276fa9035691bfd` |
| `fixtures/value-flow/function-objects/README.md` | `417d49c2b20baf9fc848e41a9191e7d82cc33476dfad04f66e48c370c956e493` |
| `fixtures/value-flow/function-objects/expected.json` | `324bd48b37b05566ffbc17f185d037a7022ec93ae9799cfff438b45ada2f7fd1` |
| `fixtures/value-flow/function-objects/main.ts` | `89451043814bae8e13a76f6e83d68c9cd58dc46b4258ef907293af75b89a72a7` |
| `fixtures/value-flow/function-objects/observations.json` | `caca9a8dc557a7207f499aef1028d2cf0dc2a0a228510735a0fb3292b789e996` |
| `fixtures/value-flow/function-objects/tsconfig.json` | `8bc945404eaf9a68780cacd508229b8cd02cb4f605be2294c7dfce6143062612` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `fc98aab5b127dd898e3df3da568fcbd1a5fb52d31943b7fc974a2b0c09dcf441` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `947a63f02ca19e03d4ba5367e6082a8570add9f455a36928a27b4e1f689d5a29` |
| `src/cli/registry.rs` | `f28ffc1af195553e328139c83c112047b703723379ebf392f65e44f10ac3fb71` |
| `src/project/semantic/value_flow/facts.rs` | `1ece933b906e96b0de8d978e510fd0bed0a9afd73cb88694bad129e82305cc85` |
| `src/project/semantic/value_flow/graph.rs` | `c219f5bde47c75fe0394f63561b8a95bd7ffbe6e9b56bf24aa1283101e691c41` |
| `src/project/semantic/value_flow/solve.rs` | `5389318c613f9e4c1f7af997a81eab460f1e1ed2c62dcb56ab397bec66525e00` |
| `src/value_flow.rs` | `fbe25b140e07b28ab9f920d33a7cdaa0b823a26e6be9c5d3b96b4cd7a7d83577` |
| `tests/value_flow_function_objects.rs` | `268a87090583531ab86441bb3103e8a2d0d671b562abf7446aa5c81ed366432a` |
| `tests/value_flow_heap.rs` | `adeecea65732b51992dfae5682c77a158c161547a052e90cd85eb64ba2e1bfc3` |
| `tests/value_flow_unknown_stores.rs` | `a5d57fe19e46d27f5646599cd9235d30692f554f627bd04ee30ced3d419c242f` |
| `tools/value-flow-oracle.mjs` | `a6a928eb40d6ba1fb018ec2fda4a0d6b4ef5590088135268a5562f523372cd2f` |
| `tools/value-flow-oracle.test.mjs` | `12a2f11eb1d1b1563defa4b240aa055a83986a3dc7a381455a104774dd6a75ba` |

## Round-one review advice

Advisory `run-52c5c160-2d29-43b1-af12-64661eca764a.function-objects:round:1:reviewer-1:1`
— **addressed**. Moved the unique `own-object-accessors` HTML anchor directly
above the Own object accessors heading. Existing links now land on that section
instead of the function-object section. A direct anchor/heading check and
`git diff --check` passed. No behavior-level test was added or rerun for this
documentation-only move.

The reviewer confirmed all 24 original candidate hashes and the cited registered
checks, with no blocking finding or charter violation. This follow-up preserves
all executable/test/fixture bytes and the other 23 candidate hashes; reversing
only the anchor move reproduces the reviewed guide hash. The current guide hash
below supersedes its initial table entry. The advisory change is checked, not
newly independently reviewed. No agent, reviewer, lane, commit or scope expansion
was added; the Capability F obligations above remain open.

| Path | SHA-256 after advisory correction |
| --- | --- |
| `docs/value-flow.md` | `213a5eefbcad917da642a80977da4f027b39aaae7a08a1827a190cedb6761fe8` |

## Owner acceptance, 2026-10-29

Run `run-52c5c160-2d29-43b1-af12-64661eca764a` succeeded. Candidate 1 tree
`b7d29b02b0dffad302f162b1b96db0d6a84d785a` passed independent blocking Astra
review with no blocking findings and engine format/lint. Candidate 2 tree
`6749ec8c32a93e700768ec89ed53afe3e184469b` was accepted at
2026-10-29T09:19:47.786Z after its checks-only round passed format/lint.
Its only differences are the guide anchor correction above and evidence prose.

The owner verified all 24 original scoped hashes against the reviewed tree and
all 24 latest hashes against the accepted tree and current files. There were no
mismatches. The compact verification is
`.cc/temp/value-flow-v3m-owner-hash-verification.json`. The executable changes
retain independent review coverage; no new independent review is claimed for
the documentation correction. Owner acceptance/status prose postdates these
hashes. V3m is accepted within its bounded scope; V3, C-N1, Capability F and
final validation obligations remain open. Nothing was committed, merged or released.
