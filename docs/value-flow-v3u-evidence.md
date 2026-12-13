# V3u: well-known symbol values and public keys

Implemented above accepted V3t tree `65eb0c6de0ed8b86670b21ac60aaa7666e5e1c31`.
Accumulated uncommitted work is preserved. No commit, merge or release.
The engine's format/lint and sole independent blocking review are final gates;
no forthcoming review result is claimed. Full V3, C-V0, C-N1, Capability F and
final performance/footprint gates remain open. No corpus/performance campaign.

Binding's read-only `library_global_at` consumes the existing lexical occurrence
identity, retained global declaration scope and Program default-library provenance.
It rejects ambient-module/namespace exports even in replacement libraries, plus user declarations,
module exports and shadows without a basename or inferred-type heuristic.
Source spells dot/literal-element property names. Admitted intrinsic reads bypass
ordinary ambient receiver/property effects. Selecting the receiver expression
still reports its local external-value unknown; that unknown does not flow into
the intrinsic result. Symbol constructor aliases gain no
new admission; Symbol() and Symbol.for() remain external.

Each standard symbol has one request-local primitive origin, named `Symbol.NAME`
and located at the configured global Symbol declaration (the earliest retained
library declaration in program order). Repeated reads and cross-file aliases
reuse it. `Key::Text` and `Key::Symbol` distinguish storage identity, including
fields, descriptors, initialization, generated backing, prototype lookup,
projection and watcher indexes. No string is reserved. Singleton symbol keys
stay exact; mixed/multiple candidates widen through V3s/V3t. Array numeric
classification applies only to text. Symbol fields/steps add optional
`key_kind: "symbol"`; ordinary string JSON and `unknown_key` metadata retain
their previous shape. Ordering includes name and key discriminator. Text uses
bracketed canonical symbols and quoted strings. Selection still distinguishes
computed brackets from their interior; readable projections do not execute code.

## Inventory and boundaries

ECMA-262 2026, 17th edition, Well-Known Symbols table: `asyncDispose`,
`asyncIterator`, `dispose`, `hasInstance`, `isConcatSpreadable`, `iterator`,
`match`, `matchAll`, `replace`, `search`, `species`, `split`, `toPrimitive`,
`toStringTag`, `unscopables` (15). The configured TypeScript 7.0.2 `lib.esnext`
closure's SymbolConstructor inventory is these names plus `prototype`, `for`,
`keyFor`, and proposal-only `metadata`; its call signature is Symbol(). The
inventory guard uses captured library provenance, not filename classification.

Admitted array kinds have iterator/unscopables symbol termini; functions/classes
have hasInstance. Plain objects have no symbol terminus key. Explicit reads and
calls of these built-ins remain external even beside authored properties.
The special Function.prototype[Symbol.hasInstance] exemption belongs only to
future implicit instanceof handling. Symbol primitive-wrapper reads keep the
existing unmodeled-receiver boundary. Automatic iteration, primitive conversion,
async/disposal protocols, authored private keys, decorators and later V phases
remain staged. Metadata is external, not silently treated as an ECMA intrinsic.

## Scoped proof

The first test failed on the final missing-symbol-origin assertion, not setup:
`vrun-3a8775ee-3378-4876-a726-de56f01776d5`. A second behavior red pinned literal
element intrinsic reads: `vrun-292f4bbe-31f0-439d-952a-c0551c62deb5`.
Prior-submission registered checks (retained as history):

- `test -- tests/value_flow_symbols.rs`: `vrun-db959c73-0898-4dde-b36d-0c78a1febe27`, 13 tests, no skips.
- `test -- src/lib.rs`: `vrun-654a347f-75bc-4ce6-9866-353ad632a3da`, passed, no skips; includes the configured-library inventory and terminus guards.
- Affected regression checkpoint: `vrun-a709e644-2c62-4918-ae4d-380766a15d75`, all 18 explicit files matched/passed, no skips: symbols, dynamic_keys, computed_members, heap, arrays, accessors, auto_accessors, classes, class_initializers, inheritance, construction, function_objects, selection, accessor_selection, computed_selection, unknown_stores and cli (all `tests/value_flow_*.rs`), plus `tests/cli_registry.rs`.

- `harness-test -- tools/value-flow-oracle.test.mjs`: `vrun-9e4fb11d-ec84-4d99-b901-e642b37ef38e`, 15 executed/passed, zero skips. The symbols fixture emitted with zero compiler diagnostics; all 8 payload observations were credited to origins, none to unknowns. The harness also retains its deliberate missing-binary child-process negative control.

The prior regression checkpoint verified registry/reference consistency.

Review corrections reproduced both reported behavioral failures in
`vrun-9df86f0b-52ec-4ffe-a414-ac5010c76794`: a fabricated origin for a replacement
library's ambient-module export and a complete empty receiver selection. Both
failed at final-answer assertions. The corrected focused suite passed in
`vrun-1286b502-4259-43e8-89c1-eb444319f9b3`; the final expanded 16-test suite
passed in `vrun-0269573c-e8ab-4d79-b637-b9fca9838d2d`, zero skips. Scope variants
include script globals, valid global augmentations, nested namespace exports,
and a fake module export beside a real global. Public help and portable guidance
now qualify non-well-known symbol deferrals; generated-reference consistency is
checked by the registered CLI registry test. Re-review remains pending.

Current-byte regression/inventory check:
`vrun-aeb64a66-69af-40f4-b7b8-93679674829b`, all 9 explicit roots matched/passed,
zero skips: `src/lib.rs`, `tests/value_flow_symbols.rs`,
`tests/value_flow_selection.rs`, `tests/value_flow_computed_selection.rs`,
`tests/value_flow_dynamic_keys.rs`, `tests/value_flow_computed_members.rs`,
`tests/value_flow_cli.rs`, `tests/cli_registry.rs`, and
`tests/reference_libraries.rs`. This includes the built-in symbol terminus
inventory and exact generated-reference equality check.

Current-byte oracle check: `vrun-171c0c4c-6219-43a9-9d2f-b9a92039acb6`,
`harness-test -- tools/value-flow-oracle.test.mjs`: 15 executed/passed, zero
skips. The authored symbol fixture still proves all eight payload observations
by origins, with no compiler diagnostics or unknown credit.

The authored `fixtures/value-flow/symbols` payload program uses match, iterator
and toStringTag. The oracle asserts host availability (no symbol-specific skip)
and requires all eight observations to be credited to origins, not broad unknown
coverage. Its mixed-key case uses a computed definition: an arbitrary-key
assignment retains V3s's possible Annex B setter effect, independently covered
by the library tests. Other standard symbols have source/inventory proof, not runtime proof.
Product code never executes application input.

## Handoff SHA-256

Final scoped source/guidance hashes (this evidence file is excluded from its own digest):

```text
a9c1390154d7f8707948a1774f786ff191ab50f9bc0d5278316ce45067f4eab3  src/project/binding/retained.rs
0f1c23a6475d1232204e8b65373fbf3106fe75febbbe3323964bb619ea2101f1  src/project/semantic/value_flow/facts.rs
2c2e63fcf51e51c06463626b52d4bd91f1096d3b2de01b824c7294f6e289c603  src/project/semantic/value_flow/graph.rs
4c7d960eaa1bbee66df1e0f7d850dc4fe7c0f5984234cd0280032d9326b583c9  src/project/semantic/value_flow/solve.rs
e1fdc3fd5368be80c42f2cef489d60f23a2f561ad0c77a00eb6e701530ec6066  src/project/semantic/value_flow/search.rs
e7726afead8afb21f151404020d12a3e0c3f03d011187105b1ea94813adad833  src/value_flow.rs
1f082e1703bb389a6fa1c819f2fe4c808fd187fd4691d695249c111acccf7b44  src/cli/value_flow.rs
0376224e5bff2b6932fdf641dc318983430ab0ec9723abd8dae1b600e988793f  src/cli/registry.rs
5aac0ac4e758602e4154fe01569fa8ed430bc4a107792cf90c4f9453946df2f5  tests/value_flow_symbols.rs
98d478a1604641499aaa5e01688803bb57ad14a1afc8aacbf9bd03acf17aaaf4  tools/value-flow-oracle.test.mjs
491ed2ba6a254c8ea97cf9fd782c42c9903a74895960b83f7b7dd66c5935a50e  fixtures/value-flow/symbols/main.ts
35124f49e51e17306b21cf3b16af97df85a8245c5592274655d7838dcd8388de  fixtures/value-flow/symbols/tsconfig.json
4d386d98950a2ac1fa6259fd683269d92a76b79fa97d3f0bd710289ee334c34c  fixtures/value-flow/symbols/observations.json
6a40f3290f9f9fd614121832e453ba75f00189299aeedab9e989424deb11a055  fixtures/value-flow/symbols/expected.json
5b820b537e1f40e04ad2834b2765e9f5e8e13fb19d342a71b18e34d00406988a  plugins/tsparse/skills/tsparse/SKILL.md
f5da0b5c380821dd7c2dca3e2ede42bfc706378521765087899fb341c582228a  plugins/tsparse/.claude-plugin/plugin.json
2ef0d95df1444966cb19927a0557487c52ba63ed843310a4b033c7b55f445690  SHARED_AGENTS_BLOCK.md
4546512a568cab9b02c73a24fa2eb6d6b972082e1fe795a619ff36e1526f495e  COMMANDS.md
3b048b4a08d45cf84d56c7bc5d943a78797cd4cdb70999e5355fed285d1d9459  docs/cli-reference.md
591cdeb7112a83e3ad620d30b8c6b7221ec7930ea8f0720cabcb1a158fa16fcc  docs/value-flow.md
89a8b51a32dfee83a76f62f91610a3d2aac93f07c60618d0fc4f8eece27ddb96  docs/flow-plan.md
6db698d2c4111f705f9a97ea02bef79fb05b21e7f7abf7c622723b8a8644c4ad  docs/flow-design.md
```

## Owner acceptance

V3u owner acceptance (2026-10-29): run
`run-09d922dd-8812-4596-b28a-fc8317306c69` accepted candidate 2, tree
`915b92eebdd0dab55eed0608f4b63885e82affe7`, after engine format/lint
and blocking Astra xhigh rereview passed with no findings or advice. The owner
verified all 22 scoped hashes and the evidence against that tree. The final
16-test symbol suite, nine-root regression/inventory check and 15-test oracle
passed with zero skips. Full V3, C-V0, C-N1, Capability F and final resource
gates remain open.

The hashes above preserve the accepted submission snapshot. Subsequent owner
acceptance and next-increment prose in the plan/design postdates that review.
