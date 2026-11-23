# V3o: base-class construction and callable members

Implemented above accepted V3n tree `e516188ef80f0f2a5c24e7554373880c448f7fc2`,
with HEAD unchanged at `1d203535f29620e7c2c131ac127fafcad05e519f`.
This is scoped implementation/validation evidence for the frozen V3o handoff.
The implementation-time checks below were submitted for independent review;
the subsequent owner disposition is recorded at the end. No additional agent, reviewer,
lane, commit, merge or release was created. Source plugin version is 0.1.11;
generated Codex packaging is untouched.

## Behavior and ownership

ClassDefinitionEvaluation creates one class origin and an owned prototype,
with no separate explicit-constructor function origin. Shared MakeConstructor,
argument/receiver entry, dispatch, object-return filtering and new-site identity
implement explicit and implicit base construction. Callability is independent
of constructibility, including witness filters for mixed callees. Class calls
and tags have no ordinary body entry, result or invoked sink.

Class callable members use existing exact-name/definition/descriptor/lookup
owners. Instance/static storage stays distinct, inherited accessors retain the
actual receiver, and arrows use GetThisContainer. Own static name/length
definitions retain data/accessor semantics; non-writable class prototype stores
are deferred without a replacement edge. Class construction-result roots project
existing new values and destinations after solving. Member roots borrow existing
fields or returns without creating calls. Overload selection uses binder
identity, never spelling or checker types.

Constructor anchors now share one token-span operation between navigation and
Source::select. The catalog intentionally has no constructor lookup name:
`--at` selects its anchor or constructor token, including after modifiers.
Bodyless signatures are erased as whole subtrees, including abstract computed
names, while overload declaration roots still resolve their implementations.
Export traversal includes construction results, prototype callables and callbacks
stored on instances. Existing explicit unknowns and the broad effect envelope
remain; no precision refinement is claimed.

## Test-first evidence

All behavior iterations used registered `test` scoped to the single file
`tests/value_flow_classes.rs`. Expectations were authored from the frozen
ECMAScript/TypeScript runtime contract, not captured product output.

| RED | Missing behavior asserted |
| --- | --- |
| `vrun-4c5c6885-7e7e-4c73-8689-e2698083b9a4` | Class/prototype/instance identities and ordinary-call rejection |
| `vrun-44afbdb7-6b12-4095-929e-a40bf90d1c81` | Callable transfers, construction roots, prototype write boundary, implements erasure |
| `vrun-23449e76-fa24-4547-ad06-bb3c29dd9aee` | Construction-result sinks, overload member roots, instance callbacks through exported class |
| `vrun-3cff8d61-3d6d-43c0-8805-88a9bdc287af` | Authored static name setter/getter transfers |
| `vrun-2f7a374b-d767-4361-8465-dfda6f39874a` | Constructor token selection after accessibility modifiers |
| `vrun-013b4228-0df7-439a-8260-72bc4759b7af` | Abstract symbol-key signature must not evaluate its external key |

Initial constructor GREEN: `vrun-fc47bb9d-99e6-4f61-bb1e-60a3ffb984aa`.
The 19-case GREEN was `vrun-ec3b80cf-fe69-47ae-855c-c715088b375c`;
the added erasure reproduction passed with all 20 cases in
`vrun-5310285a-dc7d-42fa-a444-995c565c2c40`. Final formatted-byte checks follow.

Intermediate compile failure `vrun-ef4450d8-1716-4c43-b0f1-943af4697650`
was an uncovered enum variant, not behavior RED. Intermediate test failures
also identified invalid static-prototype/accessor-data cases that already fail
Project::load; tests now assert those located whole failures. The initially
attempted `Box.constructor` name was corrected to the existing unnamed-catalog
`--at` contract, not added as a new selector. Six older deferred-class regression
cases were updated to derived classes, and an uncalled admitted method now
asserts an empty receiver; the new class suite proves the admitted behavior.
All original failed receipts remain available.

Registry drift RED `vrun-71203d00-5b74-4084-9e26-2ffec23622b5` was followed by
the existing ignored write_reference generator and registered GREEN
`vrun-5e1ebff4-3273-44ed-beae-e22fc70ec0ce`. The generator only wrote the reference;
validation remained registered. Format receipts
`vrun-74db5175-764b-4712-ae9d-c146613087cd` and
`vrun-dc716992-ac3a-4e90-9107-3e31d107489a` supplied the exact formatting diffs
applied before the final checks. Documentation and fixture-list wiring have no
new runtime behavior to test first.

## Production and runtime proof

The class suite exercises Project::value_flow and project request dispatch,
then real direct/service requests in text and JSON. Complete and partial answers
agree on roots, source/sink identities, owner metadata, coverage and witnesses;
constructor/member --returns are included. The service helper compares stdout,
stderr and exit status byte for byte and stops its private service afterward.

The authored `fixtures/value-flow/classes` fixture uses the existing pinned
TypeScript 7.0.2 emitter and Node oracle. Only literal payloads are instrumented;
there is no class allocation instrumentation or generic oracle expansion.
The independently authored expectations passed with these runtime observations:

| Binding | Observed literal payload |
| --- | --- |
| viaField, viaMethod, viaGetter | first |
| viaSetter | second |
| viaStaticMethod, viaStaticGetter | second |
| viaStaticSetter | first |
| replaced | second |

The expected static replacement result also includes the conservative instance.
Class/prototype/instance identities and roots have static-only Rust/fixture rows.
Runtime observations substantiate these executed paths; they do not prove
arbitrary-program completeness or precision.

## Invariants and remaining work

The scoped added-code scan has no Evaluator dispatch, semantic cache, lossy
identity conversion, `.ok()` or new defaulted Result failure. Exact names still
come from existing name/numeric owners; construction, calls and witness search
share identity restrictions. Syntax scanning uses the request Control, loops
retain existing checks, and whole-query failure boundaries and request/resource
limits are unchanged. `base_class` uses heritage/modifier owners, and collection
reuses its class allocation map instead of rescanning siblings per member.

The concrete invariant scan is `.cc/temp/v3o-invariant-scan.json`: 460 added
runtime-owner lines have no matches for the forbidden patterns above. Its scoped
byte comparisons preserve the acceptance policy, both corpus checkpoint reports,
member design checkpoint, ENVELOPE and generated Codex skill; the accepted V3n
evidence is intact with its later owner-acceptance appendage. The only added
`unwrap_or` selects an Option class identity, not a failed Result.

The CC audit records gpt-6-astra for the implementer and the single configured
blocking reviewer. Active Alignment, historical measurements and accumulated
work remain intact. No corpus/performance campaign was run. Field initialization,
parameter-property stores, static blocks, auto-accessors, private/dynamic/symbol
keys, inheritance/super, decorators, async/generators and general descriptors
remain outside this run's charter. Full V3, C-V0, V4–V8/D, C-N1, Capability F,
BackendModelInfo timing and final performance/footprint obligations remain open.

## Final-byte validation and review boundary

The following receipts and SHA-256 hashes bind the submitted scoped bytes.
All Rust behavior checks used the registered `test` command with the displayed
single file; format and lint use their registered full-scope commands.
The evidence file excludes itself from its hash table; its context publication
and the engine candidate bind it. Engine format/lint and independent Astra review
are separate gates; the engine's later review/acceptance records own their verdicts.
No post-review changes are claimed here.

| Check | File/scope | Final receipt | Result |
| --- | --- | --- | --- |
| `test` | `tests/value_flow_classes.rs` | `vrun-92475e63-fdf9-48ca-9a8d-bf369167986b` | PASS, 20 cases |
| `test` | `tests/value_flow_construction.rs` | `vrun-01c63e11-0f35-4fa3-905a-2436c4ca1f82` | PASS |
| `test` | `tests/value_flow_function_objects.rs` | `vrun-1befb9b2-f7b4-4aee-8767-ac7cdd2756cb` | PASS |
| `test` | `tests/value_flow_receivers.rs` | `vrun-868ac89b-376a-4c05-8054-c983796b55d9` | PASS |
| `test` | `tests/value_flow_accessors.rs` | `vrun-7acbf35c-b624-4042-afa5-24641e9d0c0e` | PASS |
| `test` | `tests/value_flow_accessor_selection.rs` | `vrun-a7897bac-39ef-40e7-8635-66eeac58fb4a` | PASS |
| `test` | `tests/value_flow_basics.rs` | `vrun-4631c9a9-0a7d-416b-a5bb-af9da2176802` | PASS |
| `test` | `tests/value_flow_selection.rs` | `vrun-7088c340-5db9-413f-98df-0c992d264e00` | PASS |
| `test` | `tests/value_flow_computed_selection.rs` | `vrun-c4899723-8cc4-43aa-8902-807e7b8a8d2f` | PASS |
| `test` | `tests/navigation.rs` | `vrun-df846337-913a-4fed-88d9-f1af6e14b312` | PASS |
| `test` | `tests/type_constructor_selection.rs` | `vrun-4b8e8c99-d560-4668-94c9-b4904e9fded1` | PASS |
| `test` | `tests/cli_registry.rs` | `vrun-f56302e4-e41f-4c0c-af09-232689e4f768` | PASS |
| `test` | `src/lib.rs` | `vrun-97aaa50c-4cf0-4688-9692-5733bf1dd2f3` | PASS |
| `harness-test` | `tools/value-flow-oracle.test.mjs` | `vrun-4df667c0-4823-4d4a-9d1e-6ed95b561ccb` | PASS, 11/11, zero skips |
| `format` | `full` | `vrun-0f18e965-d306-4216-b486-5e7c63fb0c7b` | PASS |
| `lint` | `full` | `vrun-50e45595-9369-4125-aaf9-730c5b6dddab` | PASS |

The final oracle receipt covers 14 fixtures, 99 registered allocations, 158
observed slots, 154 tags (153 matched by origin, one by declared unknown), no
unregistered objects, and 179 static cases (149 observed, nine only untagged,
21 static-only). The class fixture contributes two payload allocations, eight
observed slots and nine static cases. Earlier harness receipts
`vrun-e0b43092-f135-433f-b5fb-cecfd9f741ef` and
`vrun-ac94c9dd-487a-4b0d-b05c-79559eb4ff3c` passed the runtime/static assertions
but failed the stale aggregate-count expectation; updating those authored
fixture totals produced the final green receipt. Negative controls ran without
skips. No oracle comparison or uncertainty rule was relaxed.

### Scoped SHA-256

These are the final implementation/test/guidance bytes submitted for review.
The owner disposition below records their subsequent review coverage.
Frozen run documents retain their engine publication
identities. Unchanged historical evidence and the remaining repository are not
included in this scoped inventory.

| File | SHA-256 |
| --- | --- |
| `src/project/semantic/value_flow/facts.rs` | `8458f329db52de308e2e6a029876bba16d0106eace912e612d4595ec1ec40059` |
| `src/project/semantic/value_flow/graph.rs` | `98b6a22c2dd46071f060b79f658beb5fe85d32dff7edf6a42261daa69a204404` |
| `src/project/semantic/value_flow/solve.rs` | `7c0a40998b5fa183c27f63884a8ba5883edb7a076a6b89fe6f7b3da3dd866162` |
| `src/project/semantic/value_flow.rs` | `0ec596c3b86edea85a85ed94ddfa78b1b3d5de67a48a981a9e6e1d112791d8e9` |
| `src/project/semantic/source.rs` | `af3575de40dd155c5bfa38e8a40540dd1fd55a6b8bbde76e54cd48c3ca84db33` |
| `src/syntax.rs` | `a029e8b77c8f55a0c4fc7f08bb8dc1a9c150e111e73d2443af5925436a08e744` |
| `src/navigation/projection.rs` | `56f4fad0bcf468aa91dd9dc3533bcd0ce57de60461032e48d050fcb63656a1e8` |
| `src/cli/registry.rs` | `a660853951cbb4506611fc5ebd6262820b7596ede77b2f125561a6bb7ee3b80a` |
| `tests/value_flow_classes.rs` | `49e4d28497bef7b2fba585d2ad431568255ed93b56a7f45be83ef30514dc95b3` |
| `tests/value_flow_construction.rs` | `a97752685ec2410bf388c830e8b85f3c9484a6cc5a63ef390ed91695f4ed0dad` |
| `tests/value_flow_function_objects.rs` | `67add2289d709fb39c24035512d31b06c92c18ce8f7b931c1bcc002e819026cb` |
| `tests/value_flow_receivers.rs` | `dd3f87463afd1a1808344caf67938463b38220ba66c39ada0d2cf2470fb20767` |
| `tests/value_flow_accessors.rs` | `1057ba7ff7d797efa6b2251cfefffd7635bae07c4cdcdcd5857f589c67d0ab09` |
| `tests/value_flow_accessor_selection.rs` | `b16ae2d1c5d63b41ce951495fa498850bac9e71374db170e7d04020984b647e2` |
| `tests/value_flow_computed_selection.rs` | `a403fb159d0eef24faecea0cc004fc2fba1b5e3ea2c792417423c632c369d0c3` |
| `tools/value-flow-oracle.mjs` | `734e96e763530f4f39f1cc08f27129adc6e4f7caf47d9673b2025eafcc205649` |
| `tools/value-flow-oracle.test.mjs` | `5071e972c878a8621f9260bb2dad958accf901aec3c0e1e830ab11fa802e2509` |
| `fixtures/value-flow/classes/main.ts` | `5feb84c7bd2bcf44b7eb3435b77429fd098665d36d1eac81d0cdc73518ae5f92` |
| `fixtures/value-flow/classes/tsconfig.json` | `8bc945404eaf9a68780cacd508229b8cd02cb4f605be2294c7dfce6143062612` |
| `fixtures/value-flow/classes/expected.json` | `8716f303405766f6b73dfcc186556160514a348f0fc37da8365efb537941d375` |
| `fixtures/value-flow/classes/observations.json` | `b64ddd78827d2f78f7a3e2d210aa2884a30e650173d477b7f50b7f308f722ad7` |
| `fixtures/value-flow/classes/README.md` | `f29dc9ae21912badc06078ec0cc910cf18edb9b23f0de16e6129de55c163b821` |
| `docs/value-flow.md` | `7a345ab6bac2ca307730f242fb1f50636ab70a69cc05ec9f282a337a278550dd` |
| `docs/flow-plan.md` | `c9359a29e417f87af6fdc7793842557a4181ddb04d89eaa8a6a6a3020f493017` |
| `docs/flow-design.md` | `b0981623c96a4cc859070797b8d1d9434b7dc04c6d6ae2349be85ba3e5e67e0a` |
| `docs/validation.md` | `b72b56737f7cc817e65c977b4940152f1a143ea44d09f10d9cdaa071f701ebb0` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `50fd336e8cca69f8692b4ded22d2d33c082db3bf1be889379b9dbf7b9d491cf8` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `20e0a81e2f380882255be15e960681bc108cc009b37972431ccb04efb38923a7` |
| `SHARED_AGENTS_BLOCK.md` | `b3b475f6c996292aa1f0569ae0bf72408b1ae5374f0aa0facd1d868e8b15ea4e` |
| `COMMANDS.md` | `486a5a1667f8ed22688796e7f3f008bbabadffa1b9130aa8d48286e395d299ab` |
| `docs/cli-reference.md` | `598c1eb7ee1d4fa8fbb456a2d25040fca244a59c188324f1343444eefb5db66d` |

## Owner disposition — 2026-10-29

Accepted within V3o's bounded scope. Run
`run-f3242b53-d768-44bb-9fa4-aaae30e4e9bf`, context `base-classes`, passed its
first full certification round: engine format/lint passed and the independent
blocking Astra reviewer returned pass with no findings or advisories. Acceptance
at `2026-10-29T11:18:04.049Z` binds the same reviewed candidate tree
`478b928f66f43203dbff2977605c880185434fe5`.

The owner compared all 31 scoped hashes above with the accepted tree and current
files; every hash matched. There were no post-review implementation or advice
changes. This disposition and the next-slice plan/design updates postdate that
snapshot; historical hashes and measurements remain unchanged. No commit,
merge or release occurred. Full V3, C-N1, Capability F and their final
performance/footprint obligations remain open.
