# V3n: ordinary construction and instance lookup

Status, 2026-10-29: independent blocking engine Astra review passed candidate
`4cc123b428f2d0ec32092207358c621b9233669e` against accepted V3m tree
`6749ec8c32a93e700768ec89ed53afe3e184469b`. The reviewed implementation passed
focused tests, the oracle, formatting and lint. Post-review advisory changes and
their verification are recorded separately below; they have not had a second
independent review. No full V3, C-N1 or Capability F completion is claimed.

## Authority and baseline

Active `.cc/session-alignment/charter.md` governs acceptance and performance.
The frozen contract is
`.cc/run-docs/run-c4288dda-a0aa-4ac6-b3b9-3c6493f32c36.ordinary-construction/v3n-handoff.md`.
Baseline is accepted V3m tree `6749ec8c32a93e700768ec89ed53afe3e184469b`, above
unchanged HEAD `1d203535f29620e7c2c131ac127fafcad05e519f`. All four runtime-owner
files matched the accepted tree before editing. The owner's later plan/design
status updates and all accumulated uncommitted work remain preserved.
CC audit identifies this implementer and the engine blocking reviewer as
`gpt-6-astra`; no additional agent, reviewer or lane was launched.

## Implementation and proof

`Facts::function_object` retains MakeConstructor independently of own property
stores. NewExpression uses shared call facts and ArgumentListEvaluation; a
reserved per-site instance becomes an origin only when dispatch admits a known
ordinary constructor. Dispatch reuses fixed/rest/default/spread and receiver
entry. Admitted constructor values reach `constructed`; known nonconstructors
enter no body and produce no result. Unknown calls retain the existing envelope.

Graph filters distinguish object returns (including regexp objects) from the
narrower modeled-receiver predicate and from constructible targets. Propagation
and both witness directions use the same predicates and intersections. An
exact-origin filter preserves paths from authored bindings to inherited
accessor receivers without mixing other candidates. Ordinary explicit return
selection stays unchanged.

Internal prototype links are owned internal storage, separate from fields and
instance values. They retain object/unknown candidates from the constructor's
own prototype slot; primitive candidates use the existing Object.prototype
terminus. Property lookup queues (operation, original receiver, visited owner),
subscribes to late link values, and deduplicates visits. Common kind/key
classification still owns fields, elements, computed members and special
writes. Inherited data stores write receiver storage; accessor calls keep the
original receiver and distinct candidate callables. Export traversal follows
owned links and uses its existing visited set. Escape uncertainty remains the
existing broad envelope, not V5 refinement. Each queued lookup checks the
existing request control through the solver's tick operation.

The reviewed suite's 14 tests in `tests/value_flow_construction.rs` pin final library/project
answers for constructor declarations/expressions and aliases, erased wrappers,
parenthesized and bare new, property callees, multiple targets and sites,
fixed/default/rest/spread entry, receiver fields, primitive/null/computed versus
object/function/array/regexp returns, unchanged --returns, and nonconstructible
targets including arrows/methods with assigned prototypes. Prototype proof
covers original/replacement/late candidates, primitive fallback, modeled array
and function candidates, opaque regexp and external candidates, inherited
methods and paired/getter-only/setter-only accessors, original receiver paths,
receiver-owned writes, rejection of unknowns on exact receiver paths,
chained instances/cycles, export traversal and uncalled
constructor policy. Staged and external constructors preserve uncertainty;
operand effects survive nonconstructor rejection. Library, direct CLI and
service agree on new anchors, roots, sources/sinks, identities, witnesses and
text/JSON delivery for complete and partial answers.

The authored `fixtures/value-flow/construction` adds two tagged payloads and
eight runtime observations through construction, fields, inherited methods and
accessors, and object-return replacement. Its static projection also checks
per-site instance identity and conservative inclusion. TypeScript 7.0.2 emit
and Node observations are independent lower bounds; no new-allocation
instrumentation or oracle semantics changed. Expected sets were authored from
runtime rules before product execution. The full oracle now checks 13 fixtures,
97 registered allocations, 150 slots, 146 observed tags and 170 static cases
(141 observed with tags, nine only untagged, 20 static-only). All 11 harness
tests executed and passed with zero skips.

Public/agent guidance distinguishes ordinary function construction from deferred
class/super, bound/native construction and general descriptor mutation. Source
plugin version is 0.1.10. Generated Codex packaging is untouched. Registry
summary/details were rendered with the existing reference renderer's prose
conversion; the registered full-reference drift check is the verification.
Documentation/version and fixture-registration wiring have no separate RED.

## Registered validation

All Rust test runs select one explicit file; builds/tests are serial. The
Node harness selects only `tools/value-flow-oracle.test.mjs`.

| Check | Receipt | Result |
| --- | --- | --- |
| Construction RED | `vrun-1e5c95fe-996e-4ee8-88e8-79ab3016d39b` | Three missing-construction assertions failed |
| Initial construction GREEN | `vrun-ca82f183-6452-4982-a7c9-526b06eaf575` | Three tests passed |
| Prototype/spread RED | `vrun-975416b6-9250-4d24-975e-debdd4f28016` | Missing inherited transfers and new-spread admission |
| Prototype/spread GREEN | `vrun-939d49fb-51e4-4133-951e-a66d466f414d` | Six tests passed |
| Receiver witness RED | `vrun-90550273-d31b-4433-b9f4-644be04b466d` | Binding-to-inherited-this sink path missing |
| Receiver witness GREEN | `vrun-1783731c-9eb0-4d36-9606-d07765026c74` | Nine tests passed |
| Exact unknown receiver RED | `vrun-9609920b-0002-40d0-9b4f-410afd6a196f` | Unknown crossed an exact receiver witness filter |
| Exact unknown receiver GREEN | `vrun-37f6d26b-0ce4-477c-83d3-05f1570a10eb` | 14 tests passed |
| Production-path suite | `vrun-4c9fc7ea-7768-4796-9910-47e561da6fea` | 13 tests passed |

Final scoped checks on the reviewed candidate (formatting-only test edits
were followed by the two affected suites again):

| Check | Receipt | Result |
| --- | --- | --- |
| `tests/value_flow_construction.rs` | `vrun-9ac266c9-64b9-45d8-9fce-41e2427e25cf` | Passed |
| `tests/value_flow_function_objects.rs` | `vrun-fe6ec2c6-caae-4abf-91cb-ab449329dcb8` | Passed |
| `tests/value_flow_receivers.rs` | `vrun-ff6ab5cb-98f1-49f7-94dd-caefae5990d8` | Passed |
| `tests/value_flow_accessors.rs` | `vrun-4f8d71c2-171c-4845-a8b1-faf224cbca52` | Passed |
| `tests/value_flow_accessor_selection.rs` | `vrun-8866fce6-7eff-4dab-bad0-f3269fa09d71` | Passed |
| `tests/value_flow_heap.rs` | `vrun-33445d66-15b3-4f70-8deb-28a8d0116735` | Passed |
| `tests/value_flow_arrays.rs` | `vrun-a91d69c7-cb1b-4330-ad3b-440283b7fdf1` | Passed |
| `tests/value_flow_rest_parameters.rs` | `vrun-b6a67672-9268-437c-a8f9-9c573eb2d455` | Passed |
| `tests/value_flow_spread_arguments.rs` | `vrun-48874409-e878-4651-a389-8e65eb9cc1ea` | Passed |
| `tests/value_flow_unknown_stores.rs` | `vrun-9d015882-9967-40ab-b587-f15e559b60c2` | Passed |
| `tests/value_flow_basics.rs` | `vrun-9409749e-0f06-433b-9bd2-7fd1170af568` | Passed |
| `tests/value_flow_cli.rs` | `vrun-f307b712-b336-431a-bb40-d7b752898209` | Passed |
| `tests/cli_registry.rs` | `vrun-3929e063-d6e8-45ea-8fe0-41419788c7fe` | Passed |
| `src/lib.rs` | `vrun-6e821e94-27d7-49bb-9082-99ff1d997cad` | Passed |
| `tools/value-flow-oracle.test.mjs` | `vrun-1c7c5868-f3d7-4ef5-8df2-94c22d9c98de` | 11 passed, zero skips |
| Format | `vrun-2707886c-c55a-450a-ac31-f0fb52282f6c` | Passed |
| Lint | `vrun-2952ebc0-9ab5-4c47-b102-9718a844a28b` | Passed |

Intermediate failures are retained: `vrun-035a00f6-b155-4fb3-b3a9-88949c009afa`
exposed a test's unsupported bare parameter-name selection (corrected to --at).
`vrun-e9d072db-30fe-4c02-8828-13591e66cfb1` exposed test expectations for text
ordering and a return-specific unknown witness despite the frozen broad effect
envelope; corrected to existing delivery and located uncertainty contracts.
`vrun-c2307180-1922-46e4-afc5-03de4c7709b6` reported formatting differences;
its exact formatter diff was applied without bypassing registered validation.

The rest-parameter regression `vrun-e2eae713-7001-436d-964a-961a4db6c581`
exposed an expectation predating V3m's accepted simultaneous function/object
escape rule. That unchanged rule (`cross` plus MakeConstructor's allocation)
makes the escaped function's owned-field uncertainty a broad effect. The test
now preserves exact rest/payload origins and asserts that existing partial
coverage and its located witnesses. No production escape policy changed.
Focused GREEN: `vrun-c4a549f3-897c-49dc-8047-04eaaed6f943`.

The first oracle receipt `vrun-8fd506aa-9ef7-4dd3-aa24-c9fbeba6ad77`
rejected the fixture observation anchor `inherited`, which occurred twice on
its line. Renaming the binding to `viaInherited` satisfied the unchanged
instrumentation contract. The successful rerun used the same authored payload
expectations. The second format receipt `vrun-3b7d30ff-79bc-487c-8285-0705df7e3a48`
identified the two added-test formatting changes; its exact diff was applied.

## Invariants and remaining obligations

Focused delta checks: no Evaluator or per-generation cache in runtime owners;
no lossy identity conversion, `.ok()` or new Result error suppression; property
key spelling still uses existing syntax/numeric owners. Constructibility is
assigned only by MakeConstructor, objectness by Graph, and call admission and
result filtering by shared dispatch. Prototype links enter owned traversal,
not instance values. Lookup is iterative and visited; cancellation propagates
through the existing whole-query error boundary. No request/resource limits,
exit/channel policy or historical measurements changed.

Full V3, C-V0, V4–V8/D, C-N1, final performance/footprint and BackendModelInfo
obligations remain open. Class syntax/super, bound/native constructors, general
descriptor mutation, dynamic/symbol keys, async/generators, precision/caching
and corpus/performance campaigns are outside this run's charter. No commit,
merge or release was performed. Engine review coverage is recorded separately
from validation and post-review advisory changes below.

## Reviewed candidate bytes and review coverage

Round 1's independent blocking engine Astra review found no blocking violations
of ac-1–ac-6 or the authority, semantics and astra-only invariants in candidate
`4cc123b428f2d0ec32092207358c621b9233669e`. It confirmed all 25 hashes below and
this evidence document matched that candidate, and verified recorded RED and
passing validation receipts, including library/direct/service coverage and all
11 oracle tests with zero skips. The reviewer ran no validation and edited no
source files. This pass covers only the frozen V3n increment; it does not certify
C-N1 or Capability F. No additional agent, reviewer or lane was launched.

The SHA-256 table below preserves the reviewed candidate's 25 scoped artifacts.
It is historical review evidence, not a claim that the advisory follow-up was
independently reviewed. This evidence document is excluded from its own hash
table; the context publication receipt and engine candidate bind its reviewed
bytes. Follow-up hashes and checks appear after the table.

| Artifact | SHA-256 |
| --- | --- |
| `src/project/semantic/value_flow/facts.rs` | `4aad69cbdd89731ee6fffe89faa43b17e60a2c64423800eb9aac0febaf45af42` |
| `src/project/semantic/value_flow/graph.rs` | `b594b1c4cdc272c78bd0d77c5cd39bcee90bcbca897dd3751c107a89a34af0fa` |
| `src/project/semantic/value_flow/search.rs` | `43cdc89492bfdf96df19f4291f0785dd9f996daff5eddca598d8ac9a84ecd60f` |
| `src/project/semantic/value_flow/solve.rs` | `6107e680c07710a3267bde11f5c137908859c1dfc1282089a6462e55ee372da2` |
| `src/cli/registry.rs` | `6d3b807c29068258c053243f4d2e5a0f8de74a321274cd83700f7ffd708b5928` |
| `tests/value_flow_construction.rs` | `d7e45370affe7c5e9fad65a06c75c8e2b74820ff4af1b5dc4298e9b911c06acf` |
| `tests/value_flow_function_objects.rs` | `0eaeca26022df51558cd37d4754f6305d9e47c0b64e308741c86cec4f1c57f69` |
| `tests/value_flow_spread_arguments.rs` | `1a8ef8d228518fd438bd767bf61b43c261cd64a60e16dc49ce0623721be0c8a8` |
| `tests/value_flow_rest_parameters.rs` | `5f294b2c848dbd612a5881bc4bc1a66ec71c7ae2ed133a2cbf6edf1572a73a8e` |
| `tools/value-flow-oracle.mjs` | `185126091f1201c9f46f0649d0a6c1648142e7ff5a9aaba7ca0750cacab996a3` |
| `tools/value-flow-oracle.test.mjs` | `28fcbeaa9517ac12f2454219da4987ea988d70df4b9a65c4c983c4e14a360b3c` |
| `docs/value-flow.md` | `ae6705ab99eb2c8f66ddc6c3131ff2d71025c45a9ce757893f73b4bbe2fab5ca` |
| `docs/flow-plan.md` | `a5bdcbd5ccf6ac532d36af64b69c3487cfa441cf15299627a1b5d52571e7ec71` |
| `docs/flow-design.md` | `27da40bdf3f0964640a8d2d7063ac276cd68c3a42bd76aa38e29251b20264e43` |
| `docs/validation.md` | `d379a6abe252a9f918a52dc4a902bf2a1da100bbf04a188aca769739811cae20` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `98045c78c4b4588f656199b84daf349a1e49b8153f2b5096eca97469152263fc` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `93afc53a2fcb9765ec8b2cc2bc8a3090ccede4e3894b0b3b50c5293e7f9dce11` |
| `SHARED_AGENTS_BLOCK.md` | `fb88a9d2538ddb6e7674ba4e23388cabedbd5c0784ab507ef8ec32638a0675eb` |
| `COMMANDS.md` | `840623acd38c842faa1be1aa2a5d2cbd99bb09c8bcf603d0cef4490783fe4af5` |
| `docs/cli-reference.md` | `57ba892ff5337fe5efd81a9d6f095e90b05a6dd98c18607054a84d0209252fa5` |
| `fixtures/value-flow/construction/README.md` | `a4dde12d17bf9455a1eab425182d8be32c1ae4d1207ca9de46a0001790dfb0f3` |
| `fixtures/value-flow/construction/expected.json` | `3b7c0de18c80c8d5ed2f1368643672d294dab9e2bac3828e3c641be6b5e354d9` |
| `fixtures/value-flow/construction/main.ts` | `1e1c6fe411f112a6e54cd1bffeeed6ea8c44ec64b5a51658e775f387bb86f9e5` |
| `fixtures/value-flow/construction/observations.json` | `4f08306aeaadb0118548d12c2893d80c4abdf0338d37aa387cd083be6faa80f9` |
| `fixtures/value-flow/construction/tsconfig.json` | `8bc945404eaf9a68780cacd508229b8cd02cb4f605be2294c7dfce6143062612` |

## Post-review advisory follow-up

Advisory `run-c4288dda-a0aa-4ac6-b3b9-3c6493f32c36.ordinary-construction:round:1:reviewer-1:1`
is addressed by a separate instance-only export test. Its constructor stays
local and its callback exists only on the constructor prototype. The final
library query must report the callback parameter's external-code uncertainty
because external code can reach that callback through the exported instance.
The original test that also exports the constructor remains intact.

A temporary mutation made only the export walk skip internal prototype-link
storage. Registered single-file RED `vrun-98203d4b-e30a-4a81-ba92-3c96674640fc`
failed only the new test (14 passed): the query incorrectly reported complete
coverage with no origins or unknowns. The solver was then restored byte-for-byte
to reviewed SHA-256 `6107e680c07710a3267bde11f5c137908859c1dfc1282089a6462e55ee372da2`.
This was a test-strengthening mutation check, not a production fix. Registered
single-file GREEN `vrun-050eb9b7-3e76-42b1-9ad8-929c01151774` passed the 15-test
construction suite with zero skips, including library/direct/service parity.
Registered format check `vrun-450f1534-cc86-4efd-a129-e05acb2bc1ef` also passed.

Advisory `run-c4288dda-a0aa-4ac6-b3b9-3c6493f32c36.ordinary-construction:round:1:reviewer-1:2`
is addressed by recording the passed candidate and review coverage above while
preserving its original hashes and validation history. Only this evidence
document and `tests/value_flow_construction.rs` changed after review. The other
24 scoped artifacts still match the candidate, including all runtime-owner
bytes. Follow-up checks do not extend the independent review verdict to these
advisory edits. The active Alignment and frozen charter still leave C-N1 and
Capability F incomplete; no corpus/performance or milestone claim is added.

The follow-up construction-test SHA-256 is
`944696848fb6e8ab0d73cc0d39d1f98c4cbf2d447f2165baffb3ba7f5ab220ed`.
Its checked-byte snapshot and validation outputs are retained under
`.cc/temp/v3n-advice-*`. This evidence revision's publication receipt binds its
own bytes separately.

Final advisory delta checks confirm the original construction test is unchanged,
the only added case exports the instance alone, and no added code uses Evaluator,
a cache, lossy conversion or error suppression. All runtime owners match the
reviewed candidate, so exact identity, filtering, traversal termination and
request/failure controls retain their reviewed bytes. CC audit still records
one Astra implementer and one blocking Astra reviewer, with no additional seat.
HEAD remains `1d203535f29620e7c2c131ac127fafcad05e519f`; no commit, merge or release
was performed, and historical validation and measurement records remain intact.

## Owner acceptance, 2026-10-29

Run `run-c4288dda-a0aa-4ac6-b3b9-3c6493f32c36` accepted candidate 2 tree
`e516188ef80f0f2a5c24e7554373880c448f7fc2` at 2026-10-29T10:24:37.745Z after
engine format/lint passed. Candidate 1 tree
`4cc123b428f2d0ec32092207358c621b9233669e` passed independent blocking Astra
review with no blocking findings. Only the added instance-only export test and
this evidence changed afterward; production code is unchanged.

The owner verified all 25 original hashes against the reviewed tree and all 25
latest scoped hashes against accepted/current bytes, without mismatches, and
inspected the added regression. The compact record is
`.cc/temp/value-flow-v3n-owner-hash-verification.json`. Advisory test/evidence
changes are validated, not independently re-reviewed. This acceptance prose
postdates the snapshots. V3n is accepted within its bounded scope; full V3,
C-N1, Capability F and final validation obligations remain open. No commit,
merge or release was made.
