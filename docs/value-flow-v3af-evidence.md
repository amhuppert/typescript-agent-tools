# V3af: array-length conversion effects

Implemented above accepted V3ae tree `8a62d487e31ca599bac5947b7a0471c0c03c5eb9`.
Existing uncommitted work is preserved. No commit, merge or release. Final engine
format/lint and the sole Astra xhigh review remain gates; no approval is claimed.

## Rule and bounded implementation

ECMA-262 [ArraySetLength](https://tc39.es/ecma262/multipage/ordinary-and-exotic-objects-behaviours.html#sec-arraysetlength)
converts a present descriptor value with ToUint32, then ToNumber, before checking
the old length and applying the descriptor. In ECMA-262 2025,
[ToUint32](https://262.ecma-international.org/16.0/#sec-touint32) calls ToNumber
directly; ToNumber on an object calls
ToPrimitive with the number hint. Thus both numeric conversions may call hooks.
The existing may-call abstraction represents possible transfers, not invocation
counts, stopping order, exceptions or numeric results. All three hook candidates
remain conservative; primitives invoke none.

`facts::lookup` classifies ArrayLength without duplicated name tests. The ordinary
property solver admits a data branch on the actual receiver, independently of the
lookup owner, and asks `Graph::convert` to dispatch the RHS. Dynamic operations
include actual-receiver intrinsic keys. `define_key` requests conversion for a
present data value before retaining the incompatible nonconfigurable-definition
boundary; accessor/backing/private initialization is distinct. Conversion
registration now handles requests created after solver startup, replays existing
operands and watches later arrivals. The existing external effect envelope also
covers newly registered conversions. IsLooselyEqual eligibility has one shared
predicate for initial replay and subsequent arrivals.

Computed array length reads exclude raw unknown-key storage. Simple/logical
assignment retains RHS identity; compound/update writeback stays computed. No
numeric evaluator, array-index precision, destructive removal or descriptor
framework was added. Existing elements remain monotone after shrink writes.
Read-created slots, explicit definitions and candidate own-data state retain their
separate meanings; inherited setters and function metadata-write boundaries remain.

## Proof

`tests/value_flow_array_length.rs` has 13 final-query tests, reusing shared rows:
exact/value-resolved/unknown keys, logical writes, compound/update writeback,
late receivers/values/keys/hooks, all three hooks and computed hint, actual this,
mixed plain/array receivers, lookup-owner distinction, inherited setters,
constructor replacements and DefineField, inactive receiver/initialization
controls, primitive/key controls, callback escape, computed reads, monotone
elements, both Sources/Sinks and representative library/direct/service parity.
Private and auto-accessor backing initialization and unrelated final constructor
returns are no-conversion controls. The existing array regression now expects the
shared external conversion alternative rather than the removed blanket deferral.

The pinned TypeScript 7.0.2 emitter probe preserved ordinary assignment and
emitted ES2021/useDefineForClassFields fields as Object.defineProperty. Node
observed two valueOf calls for assignment and two more before the incompatible
field definition threw TypeError. Native ES2022 class fields in Node 24.16.0
instead rejected before invoking the field value's hooks. This runtime distinction
is recorded, not used to erase the conservative specified conversion path. The
retained oracle fixture explicitly uses the downlevel DefineProperty emit.

`fixtures/value-flow/array-length` observes authored payloads from valueOf,
toString, Symbol.toPrimitive, moved super and replacement-field conversion.
It grants no unknown allowance for payload credit. Negative variants remove each
transfer or turn the plain-field control into an array write. A small emitted
runtime test asserts two conversions, actual this, number hint, RHS identity,
computed runtime length, shrink behavior, no-hook plain/primitive controls and
receiver-accessor rejection. Runtime element deletion is deliberately not the
analysis's monotone element semantics.

## Registered receipts

- Red: `vrun-cd9857f8-7b23-4c25-94bb-8908e4b96345`, single file
  `tests/value_flow_array_length.rs`: missing hook-body payload assertion; the
  plain-field/primitive control passed.
- Focused green: `vrun-22c4599e-0bea-422f-bf7c-34d132fb4bbd`, the same explicit
  file, 13 tests and zero skips, including parity and added initialization controls.
- First 22-root checkpoint: `vrun-ced5a262-a106-4430-a44a-59e7913afc80`;
  21 roots passed, only the obsolete array deferred-reason expectation failed.
  This run also regenerated the CLI reference through its existing renderer;
  the temporary generation call was removed before final checks.
- Local registered formatting check: `vrun-624aae4a-8f8e-424a-bd14-481c8e3142e9`, pass.

- Final checkpoint: `vrun-2e3f40aa-64a8-4155-9a28-5070fe031606`, all 22 explicit
  roots passed, zero skips. Roots: `src/lib.rs` and `tests/{value_flow_array_length,
  value_flow_arrays,value_flow_conversions,value_flow_dynamic_keys,value_flow_updates,
  value_flow_inheritance,value_flow_class_initializers,value_flow_regexp,
  value_flow_function_objects,value_flow_heap,value_flow_accessors,
  value_flow_auto_accessors,value_flow_object_super,value_flow_computed_members,
  value_flow_symbols,value_flow_primitives,value_flow_construction,
  value_flow_receivers,value_flow_private,value_flow_unknown_stores,cli_registry}.rs`.
  This includes the changed classification owner's built-in inventory;
  `src/lib.rs` and the restored `tests/cli_registry.rs` match accepted V3ae.
- Final oracle: `vrun-feb5e9a4-4e9a-42a0-af77-a2ecf59082fc`, explicit
  `tools/value-flow-oracle.test.mjs`: **26 executed, 26 passed, zero skips**.
  All five new runtime payload observations earned origin credit, zero unknown
  credit. The preceding harness run caught ambiguous fixture anchors and the
  stale missing-tool control's expected test count; both were corrected without
  changing runtime implementation or relaxing payload expectations.

## Remaining limits and gates

Conversions retain built-in/external alternatives and the existing broad effect
envelope. This is flow-insensitive may-call analysis, not reachability, temporal
execution, exception simulation, frozen-array descriptor modeling or numerical
validation of legal lengths. Incompatible definitions and unsupported stores
remain explicit. No resource/corpus campaign or performance claim is included.

The current design, plan, completion inventory, CLI help/reference and external
agent guidance describe these effects and limits. The V3 inventory still needs
its final check; C-V0's measured/projected time and memory gate precedes V4.
V3/C-V0/C-N1/F and final resource gates are not marked complete.

## Scoped final SHA-256

Hashes bind the submitted implementation, tests, fixture and guidance; the evidence
document is excluded from its own manifest. Engine review remains independent.

```text
e58c0e7c95ee9ba5bcda2dd74e0d7cef4f1a0f31931b82bec3ba3e3ebe7ce373  src/project/semantic/value_flow/facts.rs
affd76a2f0afd5185e84f24eca78d3e3c28ff4ae79cf21b03190144ad86f1b57  src/project/semantic/value_flow/graph.rs
902a26d10f70f590b7b0d13011648b3025ff637e125878ce50f8d996204af256  src/project/semantic/value_flow/solve.rs
8d50212836364d85afe00750efbdda3ff50f272c5123c8f807f5ba661d8dc410  src/cli/registry.rs
9759f23471cacac0506ffb3b134d392dbb202be9473ef2c64669221df68da65f  tests/value_flow_array_length.rs
3a2d0bfb108e1591c917bc13df3071694fd9dd9592b50a6ff52e83341a780dc2  tests/value_flow_arrays.rs
f6ea4a66707ef97f86b1fda2c31b4ce3a29be9cfa87deb9c81cb8f811de1a434  tools/value-flow-oracle.test.mjs
eed7ad0c9ab0f0578c38cf71654ac2c749fcc4396cfcc5eb97b8b3ac10931ddf  docs/flow-design.md
4df1edce4f5e6578885c337cc1b92764f799c47cb0865cd9c1e825269be7c354  docs/flow-plan.md
dbadf0a4d92359934bb7b66edb4ca756574d516b5c302ad811bd3210c5787ae6  docs/value-flow-v3-completion.md
646cf1a9082b01f5e8045f15f3b97734998e434014e1b0523f1f020b5a54cba7  docs/value-flow.md
00a0615d191a399a39e55cb817bae672cd056828ea797aaec96a1ea1e1165cbc  docs/cli-reference.md
bdff8031b9f5bbb50150907f16ebf45e29a14bb88cbe41208f40772ef6149061  COMMANDS.md
70667f358ddbc6553d910820f252728477a40e9c25e30fdd760118d2b72ac925  SHARED_AGENTS_BLOCK.md
4cb7848afd6681fee97f17f96a21d8fbc2eeb00724a0fd83249926bca9c19c5b  plugins/tsparse/skills/tsparse/SKILL.md
2d0aafd9ae399d18a67e89c6a6c6cbe6ccac88ace2c16013cf9f151931fce1a7  plugins/tsparse/.claude-plugin/plugin.json
9883d1f3be774141840fb015a4241ebe3d72877aede7241cdcf54db6a8a2dc0b  fixtures/value-flow/array-length/README.md
8a49afb4f17a7056e8d324123d1e3d4dd59e53f5507c571031fd6dadd74afa2f  fixtures/value-flow/array-length/expected.json
cfde0270e8b79d95154a80e98b53b89dda3a8d25e4bf84727fc1651d10fb4087  fixtures/value-flow/array-length/main.ts
15fe3e1217ad9941f752b2e935f5ead910a0eec6550d87a2f15f9dd8d02ebffc  fixtures/value-flow/array-length/observations.json
7ed930c7a3a1f9cb809c86c3ab3a63983e9f46dc8664a1d63ca4e6de864edc1c  fixtures/value-flow/array-length/tsconfig.json
```

Tested tools: `tsparse 0.1.0 (build 18e4051bd1fa9440-2c93)`; Node `v24.16.0`.

```text
7e04028eb6ae7d302c70fadeae1cccddb02551eda0d1410698f8995a750ad231  target/debug/tsparse
76e4987d060ef8207875a53a73619ce665ff16fb2800c0d57a452e21c829bd7b  TypeScript 7.0.2 native tsc (darwin-x64)
```

## Owner acceptance (2026-11-01)

Run `run-5f3a2b3e-a685-4f7a-8b24-8fe2a4372c8b` accepted candidate 2,
tree `afaac2b42f04502ee3d9cd2a6737ec55d9adc891`. Candidate 1 at
`f8269b8c3c5619517d53c4ddb00ada7c1584e34c` passed full engine format/lint
and sole Astra xhigh review. Candidate 2 received format/lint checks only;
its sole diff corrects the ToUint32 citation/call chain in this evidence
document. Production, tests and guidance are identical to the reviewed candidate.
The owner inspected that diff and verified all 21 scoped hashes and the evidence
document against the accepted tree/current files. Recorded validation: 13 focused
tests, 22 regression/inventory roots and 26 oracle tests, zero skips.
These status notes postdate the accepted snapshot; no tests were rerun for them.
V3 inventory closure and the C-V0 measured/projected gate remain ahead of V4.
Full C-N1/F and final resource gates remain open.
