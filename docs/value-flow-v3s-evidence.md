# V3s: value-resolved property access keys

Implementation candidate above accepted V3r tree
`1e65870c770b849eed35fffd9c83537f829047ac`. The engine’s first blocking review found an omitted unknown-key prototype
transfer in construction and heritage (ac-2). The correction below awaits
independent re-review; no approval is claimed. Accumulated
work remains uncommitted. Full V3, C-V0, C-N1, Capability F and final
performance/footprint gates remain open. No corpus, benchmark, merge or release
was attempted.

## Claim and owners

Element-access identifier/property keys with exactly one string/number literal
origin use the existing exact-name/numeric rules. A second origin widens
monotonically to dynamic, even with the same spelling. Other expressions are
dynamic without constant evaluation. Syntax-known names keep their existing
owner. Computed definitions with runtime keys, destructuring, symbol/private identities and
implicit object-to-key conversion calls remain deferred with explicit boundaries.

- `facts.rs` retains Source-spelled literal metadata before syntax release and
  records owned key slots. Unrepresentable literals retain their located boundary;
  other spelling errors propagate. No rendered name/witness is parsed.
- `graph.rs` owns disjoint unknown-key storage, actual allocation ownership,
  public-name indexing and declaration projection. Unknown-key destinations are
  fields with `role: "unknown_key"`, no exact key, and their actual owner.
- `solve.rs` watches keys, receivers, public fields and inherited links. Keyed
  lookup watches replay late public shape changes for exact and dynamic keys. Dynamic
  reads join public storage and descriptor results; writes feed unknown storage
  and array elements, with existing setter/special-store effects. Exact reads
  consult unknown stores. Immutable exact operations keep pending auto-accessor
  backing watches valid after widening. Conversion checks process arriving
  origins under existing request checks. Empty keys, receivers and super lookup bases stay explicit.
- Text, JSON, deterministic ordering and witnesses distinguish unknown storage;
  `unknown_key_store`/`unknown_key_load` have no fabricated key. Known-key JSON is
  unchanged. Descriptor callables, internal links and generated backing are not
  public data. Language-created public values share one origin per read site.

No new checker dependency, duplicate property resolver, per-generation cache
or provenance framework was added. Product code executes no application input. The graph remains
request-local and flow-insensitive, with the existing whole-universe effect
boundary and no new performance claim.

## Focused proof

`tests/value_flow_dynamic_keys.rs` asserts final Sources/Sinks, storage owners,
exact/unknown witness keys, late arrivals, aliases/property-value keys, numeric
spelling, special/empty/star/Unicode names, unrepresentable names, late public
definitions on constructor replacement receivers, inherited
methods/accessors, static and instance super, auto-accessors, hidden backing,
external stores, deferred conversions, and declaration roots. Direct/service
JSON matches the library and text exposes the unknown-key role.

Expected transfers follow Part V's inclusion rules and ECMA-262 Get/Set,
OrdinaryGet/OrdinarySet and MakeSuperPropertyReference. The existing Source
owners port TypeScript 7.0.2's spelling/numeric rules. The authored
`fixtures/value-flow/dynamic-keys` fixture is emitted by pinned TypeScript 7.0.2
and executed only by the existing oracle in a disposable copy; its eight payload
observations must be explained by actual origins, not merely by unknowns. The
late-definition observation checks soundness without freezing incidental
computed-value overapproximation.

Red-green evidence: `vrun-442b5454-c135-4941-b466-ba79f628f840` failed on the
missing singleton-alias transfer (empty final origins).
`vrun-fd404510-0511-462a-8fc2-88018616b938` reproduced the pending-backing panic
when a key widened; immutable exact operations fixed it.
`vrun-7cef7529-2d9f-432f-90b7-fba70d6526d9` found duplicate computed origins at
one dynamic read; site identity now deduplicates them. `vrun-c207cc18-2214-43bf-9752-22a8c76b5593` pinned the missing transfer
from a late field definition replacing a class object's computed `name`; keyed
public-shape watches now replay literal and runtime-key operations together.
`vrun-8f3cca50-8c4a-435e-957e-63aa1ff3aa10` pinned an empty super lookup
base returning a false complete answer; final queue classification now keeps
that boundary explicit alongside empty keys and receivers.
Further focused failures pinned unrepresentable alias boundaries, declaration projections and text roles.

The affected regression selection covers heap/array storage, accessors and their
selection, auto-accessors, inheritance, field initialization, function objects,
unknown stores, selection, CLI and registry delivery. It found two stale deferred
expectations: singleton function-object stores newly supported here, and a static
auto-accessor already supported by V3r. Both now have positive transfer assertions.
No production auto-accessor regression was inferred from the stale expectation.

## Initial candidate checks (before blocking review)

All commands used registered validation with explicit paths where supported;
Rust test batches were serialized. The final help-prose registry check was submitted
while lint was running and waited on Cargo’s build lock. No skipped test is used as evidence.

| Check | Receipt | Result |
| --- | --- | --- |
| Scoped TDD: `test --require-match -- tests/value_flow_dynamic_keys.rs` | `vrun-ceb633c0-22f3-484a-a557-c145b92413fa` | 25 tests passed; 1 file matched; 0 skipped; before final formatting only |
| Final `test --require-match`: focused suite plus 13 affected regression files | `vrun-7cbc3877-5d7f-4fe3-8cb2-831ceaaeb58a` | 14 files matched; passed; 0 skipped |
| Final `format` | `vrun-b9833504-e2aa-44a9-a9ee-064a40b8489c` | Passed |
| Final help-prose `test --require-match -- tests/cli_registry.rs` | `vrun-2e4b4c77-4716-4a39-b9e4-03e8bfb27ed7` | Passed; 1 file matched; 0 skipped |
| `harness-test --require-match -- tools/value-flow-oracle.test.mjs` | `vrun-cffdaee4-cb82-4a58-98ad-491cb52c9008` | 13 executed, 13 passed, 0 skipped; 1 file matched |

Regression paths are `tests/value_flow_{heap,arrays,accessors,accessor_selection,
auto_accessors,inheritance,selection,computed_selection,cli,unknown_stores,
function_objects,class_initializers}.rs` and `tests/cli_registry.rs`.

The lint run passed (`vrun-07870b26-537e-4880-9739-e8a0fd676374`); it began
before the final help-only wording correction, subsequently checked by the registry
suite and format. The flow implementation was unchanged after the 14-file checkpoint.
Engine format/lint and independent
blocking review remain the final gates; local validation is not their verdict.

## Blocking review correction: implicit prototype reads

Accepted ac-2: construction and class heritage read only the exact `prototype`
field, omitting an unknown-key store that an explicit read already included.
`vrun-9eb0b006-7538-42d5-a13a-bfbfa63146f7` reproduced empty final Sources for
`new Base().item` after `Base[("prototype")] = replacement`.

`Graph::read_field` now owns exact data-field plus unknown-key transfers for
explicit reads, GetPrototypeFromConstructor and ClassDefinitionEvaluation.
Construction preserves object filtering; heritage watches both unfiltered input
slots for late invalid candidates while only objects enter lookup links. Ordinary
unknown-key reads share the same storage transfer. No new property resolver or
cache was added. The source test covers direct and call-delayed stores, final
Sources/Sinks for construction, inherited reads and instance super, exact item
witnesses, and the replacement store's actual owner and keyless store/load steps.
Null, number and string prototype candidates retain explicit heritage boundaries.

The corrected 27-test focused suite passed with zero skips in
`vrun-4e0c69f3-488f-4042-b669-069bc3e4cf05` before formatting only. The authored
fixture adds three observed payloads for construction, heritage and super (eight
total); application input is still executed only by the disposable oracle.
Final checks for the corrected candidate:

| Check | Receipt | Result |
| --- | --- | --- |
| Focused suite plus construction, inheritance, heap, arrays, accessors and auto-accessors | `vrun-bb0b3a4e-b000-440f-81a4-85b8ffedeb95` | 7 files matched; passed; 0 skipped |
| Format | `vrun-d75bb901-a69a-4c01-a8ff-d163415e8cf8` | Passed |
| `harness-test --require-match -- tools/value-flow-oracle.test.mjs` | `vrun-637a00ff-7bc0-44c7-8a7c-a95090a15388` | 13 executed, 13 passed, 0 skipped; eight observed payloads explained by origins, zero by unknowns |

Fresh lint belongs to the engine final gates;
the initial candidate lint receipt above predates this correction. The engine's new
blocking review remains pending; the prior review was not an approval.

## Checked files

SHA-256 values below bind the scoped candidate files; they are not a whole-tree,
review, corpus or performance certificate. The CLI reference was regenerated
with the existing `cli_registry::write_reference` writer; its registered drift
check verifies the result. The source agent skill and plugin metadata are updated;
the generated Codex package remains owned by the pre-commit generator.

<!-- hashes -->

| File | SHA-256 |
| --- | --- |
| `src/project/semantic/value_flow/facts.rs` | `230fed4562471b369605717bed7ef46f7f5c81c13ef9bda99ed2e4c18d1eb423` |
| `src/project/semantic/value_flow/graph.rs` | `a245a5d1f8a6ce467d74eb736058abac876b7238814aa81fea2aa9286e932257` |
| `src/project/semantic/value_flow/solve.rs` | `ae65c6db5d68f097c74605613a8520e567d10521bb329d893efb7fd23d2559c0` |
| `src/project/semantic/value_flow/search.rs` | `472751bf9628b5110fc5c78430c0f608175c03dc2ec9feb83a21d012c75feaa4` |
| `src/value_flow.rs` | `a11b53dc07bcd1060f19630c2ab73659165bdb11a131ea1d5b3a1c421c2f9761` |
| `src/cli/value_flow.rs` | `7b22c9f4ef24e4bce25579f36d82700f0b51821d6417e4b4185e7e706f6e33b9` |
| `src/cli/registry.rs` | `aa517d9c2e8b0f10d057781690a3ff3b516879fb0b851c42ecf3a65c6e06b824` |
| `tests/value_flow_dynamic_keys.rs` | `7d740dc5c52cda181fc5a1b61bed0e88aeb07db5c8746cd6b887a270edb4bcac` |
| `tests/value_flow_heap.rs` | `88a7e83dc162c5e06e801fe695e7b3e720de7afac4f0abbf072fed694ad48a74` |
| `tests/value_flow_arrays.rs` | `7a4863c6c418794bf7906c769a19231dac486d6998627dd6d1c975d3104de0ab` |
| `tests/value_flow_function_objects.rs` | `2ef04960c6c73edb1cfa99acb058049ef1be4ded435a6849d1453550476e9cbe` |
| `tools/value-flow-oracle.test.mjs` | `8047d1aefae33c8de756c53fc11856c3e79da172c1ae060e0cf9d7daa0716f73` |
| `fixtures/value-flow/dynamic-keys/main.ts` | `2987e13908c1bc0611fead9f6821d05e00f3f14a6f639bfc7755baf8bf9ac01d` |
| `fixtures/value-flow/dynamic-keys/tsconfig.json` | `a50187ea0ddb53ede75dcc0089cbd75563527d3eccf521272642c50e01a827de` |
| `fixtures/value-flow/dynamic-keys/observations.json` | `6ee7459039b7e589717832c50c8a15a99f52fa2bcdaf5b6a731cc891fe4bf401` |
| `fixtures/value-flow/dynamic-keys/expected.json` | `21f021b31cb7e5dbca9f1b0f23fb3f9eb8506d75ec6ea34cdacf3d4d66010399` |
| `docs/flow-plan.md` | `97ed678e2216b59527894362795c1a8157fbe99338162beef3b0404dee60de31` |
| `docs/flow-design.md` | `9615bbb0a4074c095bcb239bd2fd334fbcc20e63fe43821647cab8301264967b` |
| `docs/value-flow.md` | `061db108615a68d67a70be66b411f8aca2fe4d3f8b75d50fc79d783c3957816a` |
| `docs/cli-reference.md` | `264af1e7938609624e5002373017b041e6643841c44352c22bc3a611992af312` |
| `COMMANDS.md` | `b88ab613dc2226353aa810c93a8f3ac136aed701ba589e37dda1cd5b9ff667a3` |
| `SHARED_AGENTS_BLOCK.md` | `520f4d4a492edacd23bf2bcb19288dacfb9f6409648581ddc6ffce8b893d7642` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `8694ae7d459d75ca340054c9801fedd47ded22a75620c1b61e485256f6b0aa3e` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `7dd1c2db2f4ae5a1bbe042f16eb65e723291af290a4c4f4ec39a635bcfa5762c` |

## Owner acceptance — 2026-10-29

Run `run-8e468b22-52b2-41ec-ba0d-9bfb6654a815` accepted candidate 2 tree
`e0f8cc6e122cd42dedd0531d78653af9fb05ac47`. Round 2 is a completed full review
by the independent blocking Astra xhigh reviewer: pass, with the implicit-prototype
read finding resolved and no remaining findings or advice. Engine format/lint
passed on that candidate. No checks-only advisory revision followed.

The owner verified all 24 listed hashes and this evidence file against current
files and candidate 2 before this note and the plan/design status update. The
hash table remains the accepted submission snapshot; these prose edits postdate
review and have no behavior to test first. Earlier pending-review wording records
submission time. Full V3, C-V0, C-N1, Capability F and final performance/footprint
obligations remain open. No commit, merge or release.
