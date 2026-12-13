# V3q: class inheritance and super transfers

## Submission and scope

Implemented above accepted V3p tree `26c1afed395e8d9176793ced8dcf8c6d870689e3`
in run `run-0a1e52e2-1f49-4ebe-81a1-ef7a0b33a874`. The accumulated worktree
is preserved, uncommitted; no merge or release. This is submission evidence,
not an independent-review verdict or owner acceptance. The engine's blocking
Astra xhigh rereview and candidate acceptance remain pending. The first blocking
review found two omissions; the corrections below are submitted for rereview.

The claim is bounded runtime inheritance and super value transfers. Full V3,
C-V0, C-N1, Capability F, and final performance/footprint gates remain open.
No corpus or timing campaign, semantic cache, or new instrumentation framework.

## Implementation and boundaries

- `facts::admitted_class` replaces the base-only admission question for facts
  and selection. Existing heritage, `getSuperContainer`, `GetThisContainer`,
  exact-key, field-emit and binding owners remain authoritative. Undecorated
  class declarations/expressions resolve extends from runtime constructor values.
- `Class` keeps incoming construction, initialized receiver, prototype and final
  new-result storage separate. `Solver::dispatch` shares argument/default/rest/
  spread and receiver entry for ordinary construction, explicit super and implicit
  forwarding. Forwarding deduplicates finite class/argument-list candidates;
  superclass and prototype watches handle late arrivals and cycles. Super entry
  waits for a construction input, so unused constructors do not initialize fields
  from a base replacement return. Class return roots still project only existing
  new-expression sites; super adds no new allocation site.
- `Solver::access` keeps the lexical lookup base separate from the actual receiver,
  sharing ordinary reads/stores and getter/setter dispatch. Static initializers,
  blocks and lexical arrows retain this distinction. A data store cannot replace
  the actual receiver's own accessor. Unmodeled receivers retain the ordinary
  located store boundary rather than panicking. Inheritance edges preserve
  alias/class-root witnesses, including constructed sinks for explicit super.
- Base fields project actual subclass owners; base replacement objects receive
  derived initialization but not base fields or unrelated final-return fields.
  Selection adds no construction, property access or invocation. As before,
  receiver candidates and object returns accumulate without execution-order or
  exact replacement-return exclusion; shared class receiver slots may merge sites.
- External bases retain `external_code` through the existing conservative whole-
  universe effect envelope, covering arguments, construction this, derived methods
  and missed reads. This is not V5's localized escape implementation. Invalid
  heritage and null heritage/prototype chains retain located
  `unsupported_semantic_form`; they are not silently treated as external code.
  Whole loader/request/resource failures retain their existing owners.
- Object-literal super, auto-accessors, ECMAScript private names, dynamic/symbol
  keys, decorators, general descriptor/prototype mutation and later V phases stay
  deferred. No application input is executed by the product.

## Behavior proof

The first missing-transfer assertion (inherited payload) failed before production
changes: `vrun-a54a37c0-a6c7-47df-a257-57971f7ec1b2`. Subsequent failing
reproductions covered unused-constructor replacement initialization and lexical
arrow super (`vrun-c68d076a-5bd0-41c2-8274-ccbff2cd5aea`), base-class super's
built-in terminus (`vrun-ad8f1632-881e-4a4c-9008-eaa2a7892be7`), unknown
super-store receivers and null heritage (`vrun-eb8a774a-3f6b-44ab-a870-f81a76d32d77`),
null/invalid prototype candidates (`vrun-9fa0f979-10cb-44d5-8155-5233f4ce7ae4`),
class-root construction witnesses (`vrun-57f7369a-1808-4508-8c14-42ea3e4e2894`),
and super-store ownership/explicit-super sink classification
(`vrun-e20a56c2-e6b5-4d43-8afc-6b755fb40e94`). All now pass.

`tests/value_flow_inheritance.rs` has 16 behavior tests: implicit/explicit and
multilevel forwarding, multiple/late class and ordinary-function base values,
inner names, defaults/rest/spreads, both field-emit modes and targets, replacement
receivers, exact storage owners and witnesses, instance/static methods/accessors,
lexical arrows, unused roots, external entries, null/invalid boundaries and cycles.
Library Sources/Sinks and class/member roots are compared with direct/service
results. Existing initializer tests also pin nested ordinary-function ownership.
Old deferred-class fixtures now use decorators; null-heritage expectations retain
the newly located class boundary. Existing loader refusals were not relaxed.

The existing pinned TypeScript 7.0.2 emitter oracle adds one small authored
`class-inheritance` fixture: ten payload observations (nine tagged and one
undefined), with independent static expectations. Its two fixture-authoring
corrections resolved an ambiguous observation anchor and an ambiguous catalog
name; neither changed the product. Final oracle: 18 fixtures, 107 registered
allocations, 198 observed slots, 182 observed tags (181 by origin, one by the
existing declared unknown), 228 static cases. These observations are lower bounds,
not completeness, application compatibility or performance evidence.

## Blocking-review corrections

Both review findings reproduced before the fixes in registered inheritance run
`vrun-ca753c04-1cf4-4283-a682-9fb8b8c6d543`: the factory-produced heritage
missed the inherited static payload, and derived construction missed the regexp
replacement. The other 14 tests passed.

- Class collection now establishes the class-object and prototype inheritance
  slots through `Graph::prototype_links` before lookup can observe the class.
  Existing access watchers therefore receive late factory-returned bases.
  The regression checks static reads and setter writes owned by the derived class.
- Construction results now use the existing `Objects` filter, independently
  of receiver-storage admission. Implicit and explicit super regressions require
  regexp identity in Sources, Sinks and class return roots, with and without
  derived fields. Opaque field initialization retains located
  `unsupported_semantic_form`; flow-insensitive instance candidates remain.

The first green inheritance run was
`vrun-d6deb19c-ac9b-4684-9b79-865fd4242a17`. The final formatted bytes and
affected checks are recorded below. These are correction evidence, not a passing
review verdict.

## Original submission registered checks

Rust commands were serialized; every test/harness row below used one explicit
file with `--queue-if-busy --require-match` and matched one file. All passed.
Logs are retained under `.cc/temp/v3q-checks/`. Registry generation used the
existing writer through a temporary invocation in its scoped registered test;
`tests/cli_registry.rs` was restored before the final drift check below. Formatting
and documentation have no behavior to test first. Generated Codex packaging was
not edited; the source plugin is version 0.1.13.

| Registered check / explicit file | Passing receipt |
| --- | --- |
| `test -- tests/value_flow_inheritance.rs` | `vrun-778a04bd-62d4-47f4-983d-8f4165481288` |
| `test -- tests/value_flow_class_initializers.rs` | `vrun-2d70854a-eaba-4f9c-bdee-60dd82732502` |
| `test -- tests/value_flow_classes.rs` | `vrun-e8d9222c-4a75-4883-9f20-2d6215984dc0` |
| `test -- tests/value_flow_construction.rs` | `vrun-2b369518-b4dd-4608-a9c6-265b193efba0` |
| `test -- tests/value_flow_receivers.rs` | `vrun-69e124a0-ba07-4994-8770-ec1d6b1fb32e` |
| `test -- tests/value_flow_accessors.rs` | `vrun-9439e6e9-ca72-4b42-b9a2-3b31efaf3a38` |
| `test -- tests/value_flow_heap.rs` | `vrun-cc5064df-0dcf-4c57-bfa9-dab5e3964698` |
| `test -- tests/value_flow_selection.rs` | `vrun-81383b6f-fd35-4b4a-a8f4-6b3376d57eb1` |
| `test -- tests/value_flow_accessor_selection.rs` | `vrun-1423c31c-efa5-4ca4-b2d6-c967dbb1bc5f` |
| `test -- tests/value_flow_computed_selection.rs` | `vrun-09a4f7bc-c0ac-419a-9c96-1f388202ddd3` |
| `test -- tests/value_flow_function_objects.rs` | `vrun-e6db0a52-6daa-4271-ba29-beb9a9ee9887` |
| `test -- tests/value_flow_unknown_stores.rs` | `vrun-d1e28ae2-8cb1-4a22-90dc-ced42ba6f692` |
| `test -- tests/value_flow_spread_arguments.rs` | `vrun-c5b7c020-6a02-412b-bea2-a568c3df87da` |
| `test -- tests/value_flow_rest_parameters.rs` | `vrun-5b1179d1-7a6f-4c71-a43a-1258b7da41cb` |
| `test -- tests/cli_registry.rs` | `vrun-426cb4b3-8c26-488b-a497-9703018f6559` |
| `harness-test -- tools/value-flow-oracle.test.mjs` | `vrun-94ddc96b-3add-4beb-8000-76ed5adf2408` |
| `format` | `vrun-34310468-0838-4db0-b80c-4a1dc5b6ec63` |
| `lint` (full targets) | `vrun-16feb5ac-4fde-4eb7-b115-54e44ca666be` |

Oracle harness: **11 total, 11 executed, 11 passed, zero skipped**. Full-target lint passed as recorded below.

## Final correction checks

All checks passed on the corrected implementation; Rust checks were serialized.
Each test/harness command selected one explicit file with
`--queue-if-busy --require-match`. Logs: `.cc/temp/v3q-review-checks/`.
The inheritance file has 16 passing tests; the oracle reports 11 executed,
11 passed and zero skipped. Format and full-target lint passed.

| Registered check / explicit file | Passing receipt |
| --- | --- |
| `test -- tests/value_flow_inheritance.rs` | `vrun-77e2a90b-4fe9-43bc-91d1-dcf40acd610e` |
| `test -- tests/value_flow_class_initializers.rs` | `vrun-e9fa36ed-fc89-4420-9967-a12ee4846d64` |
| `test -- tests/value_flow_construction.rs` | `vrun-eae87c55-7dcd-4ea5-a9ca-e5d3bd700659` |
| `test -- tests/value_flow_classes.rs` | `vrun-78cf2886-01c1-46d1-aa65-70e798903fde` |
| `test -- tests/value_flow_accessors.rs` | `vrun-fc24b0a1-d9b7-4f0e-8b79-0a5583c534d5` |
| `test -- tests/value_flow_selection.rs` | `vrun-0abcfc74-3e50-4bdc-80b2-f5409ae0e46f` |
| `harness-test -- tools/value-flow-oracle.test.mjs` | `vrun-26c6f39a-4406-4b93-84af-e95210ebaa22` |
| `format` | `vrun-a0287620-d33f-4362-be9c-d8884617911b` |
| `lint` | `vrun-be93a629-da98-41b0-a326-50abc220f0dd` |

## Corrected submission SHA-256

These are the scoped implementation, proof and guidance bytes. The evidence
document itself is excluded from its own table; the engine candidate will bind
it and the independent rereview. No review verdict on these corrected bytes is claimed.

| File | SHA-256 |
| --- | --- |
| `src/project/semantic/value_flow.rs` | `b392fe3fd7e4bf0ecbfe826a8ebef8bf517c11bf9ea80f7314e270f8ee9fba2b` |
| `src/project/semantic/value_flow/facts.rs` | `fdb676ffc6d2abe19a15297812ae7981fd5228db7a987a3b320d26dd253b1547` |
| `src/project/semantic/value_flow/graph.rs` | `e494ac110ccc5be37b4817347d8fe2364951157194f49a7a9b48bf719984e8a1` |
| `src/project/semantic/value_flow/solve.rs` | `64368467d7c8c6bb5d30740bd12cb3cae1e8c61b9547d95902b8d4a53a475cfd` |
| `src/cli/registry.rs` | `0c39197de82c5fd159bfb0fff1da82b3f4191ceda8e1eebb38448410200e1730` |
| `tests/value_flow_inheritance.rs` | `d0e985df804272b78ec25087c451d65e49dcaeb8aaedd64706cb2afff79b1e96` |
| `tests/value_flow_class_initializers.rs` | `04fcbc633c01387c68a4facd17a974681a76205b44a062b8a85d14cd0c62bf2c` |
| `tests/value_flow_classes.rs` | `afeef7eb5b06429dbf394cebfbe2d7d9c73e8697f8c828c6fa513d835a18f973` |
| `tests/value_flow_construction.rs` | `a97752685ec2410bf388c830e8b85f3c9484a6cc5a63ef390ed91695f4ed0dad` |
| `tests/value_flow_receivers.rs` | `b0033b2576de6d1b1e6079e132454bc4c09456c346fa3dfb5b78a902e0fac4e0` |
| `tests/value_flow_accessors.rs` | `1057ba7ff7d797efa6b2251cfefffd7635bae07c4cdcdcd5857f589c67d0ab09` |
| `tests/value_flow_heap.rs` | `c1bc358718e7e3a5f5a4ac4e39ae4a24fcde6a87bd56abd638e1a704ae57976e` |
| `tests/value_flow_selection.rs` | `555a33cb5969587563c43f93d240e77ed15fdd42badd587cb066f2fdfd4e6792` |
| `tests/value_flow_accessor_selection.rs` | `1247c6b107e5a4e92404ef158db934ef0804244f26fadaec45aebc80b71735d6` |
| `tests/value_flow_computed_selection.rs` | `c1f3f51f20eed20eb1812205ae3ee555466718cc716d24ad853b55b2de770b84` |
| `tests/value_flow_function_objects.rs` | `4663c8139e7857c4d82dd137d2ef88aac3626fb0ba14007907ddf5ee3d3784bd` |
| `tests/value_flow_unknown_stores.rs` | `a5d57fe19e46d27f5646599cd9235d30692f554f627bd04ee30ced3d419c242f` |
| `tests/value_flow_spread_arguments.rs` | `1a8ef8d228518fd438bd767bf61b43c261cd64a60e16dc49ce0623721be0c8a8` |
| `tests/value_flow_rest_parameters.rs` | `5f294b2c848dbd612a5881bc4bc1a66ec71c7ae2ed133a2cbf6edf1572a73a8e` |
| `tests/cli_registry.rs` | `34d2f74b19913a75ef273963fcce4cc34f01ee3f7e53f71ecab47793c4493ed0` |
| `tools/value-flow-oracle.mjs` | `0ec31521aace40a7f1aa3bfd78ed5d9bd38165d7f5f70c48c4807a14b5010696` |
| `tools/value-flow-oracle.test.mjs` | `95fbd7da5f04ce7bf8b2626fa6fa81e60b02df02e48d7d66fb0c784293d05dcf` |
| `fixtures/value-flow/class-inheritance/README.md` | `84d9020bd4b61eb4786ad63907516509cc161288d910cd16872b5e4735e9abe0` |
| `fixtures/value-flow/class-inheritance/expected.json` | `85485970343c242d94955edf5995d73f664ba6969880d3ac145c5a5224b3efdc` |
| `fixtures/value-flow/class-inheritance/main.ts` | `45ed8e1a409222da09483fe9270aa719e5fbc3c052fca5f7c58405d72aa60822` |
| `fixtures/value-flow/class-inheritance/observations.json` | `9719c77f53de8b6d003c393fadafe66da706987c0c17615081064a58f5e0e863` |
| `fixtures/value-flow/class-inheritance/tsconfig.json` | `d064d7a7c67073c198937a8a1789cfe85277ea861035f91a015e232601d7da1c` |
| `COMMANDS.md` | `1148ccf939d222cc52b7e8e081e3ddd2af2865fa36171326e4f1c5a57e32915b` |
| `SHARED_AGENTS_BLOCK.md` | `2f99dd458ed36c39e73da5a1439f3d21b5963f252ccd35214569b28be8a5a20c` |
| `docs/cli-reference.md` | `66e28fd5338c2165590aef81fee9be742b1be927f3f72c6ae504cae44d256aab` |
| `docs/value-flow.md` | `26a9dc743beebe31989314a71a7649e1a77c3bb744c23ec440b666d66c05c35b` |
| `docs/validation.md` | `892eb73b9075f68a76deb9fefc46341afd828203d8c615f463baffdd4d27d569` |
| `docs/flow-plan.md` | `a7d282d5bffa7fa7ad8a74b9978d83345da1f2a49224fef0f12f851f21d763e3` |
| `docs/flow-design.md` | `905b9bba14c6c5c8104bfc7c01fed11113d574ddad539650b0687e010f6f9865` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `8f8b7fa97ab0bbfe9062cc10c02d6b69d957931f5c4096d6875cda2314043aa4` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `9e9c8c08d60ede74a2ec1132995a0361b497a4e975e4a42ca082da813837f3a5` |

## Owner acceptance — 2026-10-29

Run `run-0a1e52e2-1f49-4ebe-81a1-ef7a0b33a874` accepted candidate 2 tree
`df735fdb9e21c1c20837f2a2bf4e917aa53e544c`. Round 2 is a completed full
review by the independent blocking Astra xhigh reviewer: pass, with both
first-round findings resolved and no remaining findings or advice. Engine
format/lint also passed. No checks-only advisory revision followed.

Before this note and the plan/design status update, the owner verified all
36 listed hashes plus this evidence file against current files and that candidate.
The hash table remains the accepted submission snapshot; these acceptance notes
postdate review. The earlier pending-rereview wording records submission time.
The bounded V3q claim is accepted; full V3, C-V0, C-N1, Capability F and final
performance/footprint obligations remain open. No commit, merge or release.
