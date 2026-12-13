# Capability F V3v: implicit instanceof dispatch

Candidate above accepted V3u tree `915b92eebdd0dab55eed0608f4b63885e82affe7`.
Accumulated uncommitted work is preserved. No commit, merge or release.
This is scoped implementation evidence, not a full V3 or Capability F pass.
The engine's format/lint and sole independent blocking review remain final gates;
no forthcoming review pass is claimed. The first blocking review found a lost
inherited branch under an own definition; the correction below awaits rereview.

`facts::lookup` owns the narrowly scoped implicit Function.prototype terminus
exemption. `InstanceofOperator` facts add an ordinary symbol-key property read
and ordinary call: RHS receiver, LHS argument zero, separate internal return
slot. The binary expression owns its computed origin. Existing solver storage,
descriptor calls, prototype watchers and external effects remain responsible
for authored alternatives and uncertainty. No type dispatch, Evaluator,
prototype solver, runtime execution or boolean evaluation was added.

## Behavior and proof

The first registered single-file run failed on the missing final payload
origin, not setup: `vrun-eef19b69-9553-4485-bf28-b4b72c8f69dc`.
An intermediate compile exposed a missed lookup-signature caller and was
corrected. The next run passed transfer/boundary cases and exposed an omitted
existing function-initialization witness in the test expectation; it was added.
The expanded suite passed in `vrun-5e9625d5-149c-4eb2-9f69-6c5c3a38681b`.
A stricter assertion then exposed the existing dynamic-write `__proto__` setter
effect; the test now explicitly preserves that uncertainty beside the authored
payload. The final 11-test focused run passed with zero skips in
`vrun-bfa1779a-cf39-4f76-ae54-5326d2886314` (26.246 s).

`tests/value_flow_instanceof.rs` covers object/static/inherited authored hooks,
getter-produced callees, RHS `this` and LHS parameter identities, unknown-key
data/descriptors, late hook/base candidates, Sources/Sinks witnesses, computed
result isolation, hook effects, ordinary class/function no-escape controls,
external/mixed RHS, opaque bases, escaped receiver state, explicit built-in
reads/calls, primitive/noncallable uncertainty, and library/direct/service parity.

The small `fixtures/value-flow/instanceof` fixture observes the LHS payload in
an inherited getter-produced hook and the derived receiver's payload in both
the getter and hook. It also observes an inherited hook called by a static
initializer before a distinct own hook field exists. `tools/value-flow-oracle.test.mjs` requires all four
observations to be explained by actual origins, with zero broad-unknown credit,
through the pinned TypeScript 7.0.2 emitter. Product code never executes input.

Public/agent guidance includes the narrow exemption and the remaining boundary.
Registry reference prose is synchronized and checked by the registered registry
contract test; no unregistered Cargo invocation is used.

The first 16-root checkpoint (`vrun-283cfe63-f874-4185-9afb-03fadc2b935e`)
passed 14 roots and found stale V1/V3j assertions in `value_flow_basics.rs` and
`value_flow_receivers.rs`: static-block writes and computed method definitions
were still expected to be deferred. These programs contain no `instanceof`;
lookup calls keep their previous explicit classification. Their expectations
now reflect accepted V3p/V3t behavior, retaining payload/receiver identity and
unrepresentable-key/async/generator boundaries. No additional product behavior
was changed to accommodate them.

## Limits

Primitive RHS values without modeled own storage retain a located unsupported
lookup; noncallable hook values retain the existing conservative external-call
boundary. An empty modeled object with no hook has no callee origin.
A setter-only descriptor contributes no own callee; inherited candidates still
participate.
These answers do not establish successful execution or a boolean value.
Inherited alternatives follow the existing conservative property policy.
No general conversions, disposal, iteration protocols, async, private names or
later V phases are admitted. No performance campaign was run. Full V3, C-V0,
C-N1, Capability F and final performance/resource gates remain open.

## Initial candidate check receipts (superseded below)

- Focused: `test -- tests/value_flow_instanceof.rs`, 11 tests, zero skips;
  `vrun-bfa1779a-cf39-4f76-ae54-5326d2886314` (26.246 s).
- Regression checkpoint: `vrun-283cfe63-f874-4185-9afb-03fadc2b935e`
  (120.415 s), 14 of 16 explicit roots passed. The two stale-expectation
  roots then passed together with zero skips in
  `vrun-7acec995-fc1b-4c81-ac71-6baf07820f1e` (6.910 s).
  **Final full checkpoint of the same 16 explicit roots: passed, zero skips**,
  `vrun-1c68127c-8d4c-461e-9998-0ace6e6d1e51` (24.010 s).
  Roots: `value_flow_symbols`, `value_flow_heap`, `value_flow_dynamic_keys`,
  `value_flow_computed_members`, `value_flow_accessors`, `value_flow_inheritance`,
  `value_flow_function_objects`, `value_flow_receivers`, `value_flow_basics`,
  `value_flow_unknown_stores`, `value_flow_selection`, `value_flow_accessor_selection`,
  `value_flow_computed_selection`, `value_flow_cli`, `cli_registry` (all explicit
  `tests/<name>.rs` paths), and `src/lib.rs` including the terminus inventory.
- Oracle: `harness-test -- tools/value-flow-oracle.test.mjs`, 16 executed,
  16 passed, zero skips; `vrun-a91059ea-9ddc-41be-a3ea-c2c46b9ed4d6`
  (25.711 s). The new fixture credits all three observations to origins and
  zero to unknowns. The first oracle attempt required a fixture-only explicit
  `this` type annotation (TS2683) and updating the missing-tool child's test
  count for the added case; both are corrected in these checked bytes.
- Engine format/lint and independent blocking review: pending submission.

All Rust build/test/lint executions were serialized. Every check used a
registered command. The registry-only prose and formatting changes have no new
behavior to test first; the registry drift check passed. Generated Codex plugin
files were not hand-edited.

## First blocking review correction

Accepted the ac-1/ac-2 finding. The previous shared access owner stopped both
reads and stores at `graph.defined`, even though definitions have no execution
ordering. It now stops only stores. Reads follow the existing prototype
watchers beside own data/accessor candidates. The ECMA-262 OrdinaryGet and
OrdinarySet comment records that distinction; no hasInstance-specific walker
or change to the built-in exemption was added.

The distinct-hook static-initializer reproduction failed with an empty final
Sources result (`vrun-bc8f045e-337a-4c37-bab4-1df06b02ff6b`, 6.716 s), then
passed after the shared fix (`vrun-db5c5f39-88fa-4d70-bdf2-5eacbc50d544`,
27.621 s). It asserts both Sources and Sinks with an argument witness at the
operator. Additional cases distinguish inherited/own data and getter hooks,
ordinary text-key reads, and an own store that must not call an inherited
setter. The original builtin/external/receiver/result-isolation tests remain.

The 20-root checkpoint exposed four prior assertions expecting own reads to
exclude inherited values, in `value_flow_auto_accessors.rs` and
`value_flow_inheritance.rs`. Their exact expected origin sets now include both
own and inherited candidates. Separate backing/declaration-root and store
assertions remain unchanged and pass, including the absence of an own data
field after a super store to an actual receiver's accessor. The initial run
was `vrun-ef322695-7191-4c62-a84f-d0cbc60e09e8` (112.545 s; 18 roots passed);
the two corrected roots passed in `vrun-ecab09fc-5946-4ee6-8211-a906976082a3`
(6.932 s, zero skips).

## Revised candidate final receipts and hashes

- Focused: `test -- tests/value_flow_instanceof.rs`, 14 tests, zero skips;
  `vrun-60003caf-12da-4872-bcbb-e3e11cb30e02` (5.700 s).
- Shared-read regression checkpoint: `vrun-d79d5d4c-c8b5-4623-9053-d83cbee06393`
  (30.409 s), all 20 explicit roots passed, zero skips. These are the 16
  roots listed above plus `tests/value_flow_classes.rs`,
  `tests/value_flow_class_initializers.rs`, `tests/value_flow_auto_accessors.rs`,
  and `tests/value_flow_construction.rs`.
- Pinned-emitter oracle: `harness-test -- tools/value-flow-oracle.test.mjs`,
  `vrun-79472ec0-7de3-4bef-8589-23ab341e95be` (29.634 s): 16 executed,
  16 passed, zero skips. All four instanceof observations are credited to
  actual origins, zero to unknowns. The first correction run
  (`vrun-72836539-cd2c-4582-acc3-1160f869fb5d`) passed the new instanceof
  case and exposed old exclusive-read projections in six existing fixtures.
  Their exact static origin sets now retain the inherited alternatives;
  their emitted programs and runtime observations were not changed.
- Engine format/lint and sole independent blocking rereview: pending.

Scoped SHA-256 (candidate source bytes; excludes this self-referential evidence
file and pre-existing work outside the increment):


```text
47b6bdfb890c1d0a3cc85609c1d0700c94a89c2400a0da5466eaca7a431616c9  src/project/semantic/value_flow/facts.rs
71b9bfe6c5c66024c30abcb7d8d9360967f7d875c1ec280221484e9cff57b81e  src/project/semantic/value_flow/solve.rs
87d408d7f94745649dd70cb00ddb1aa30e05717f767e5606a23a84f9e402f4da  src/project/semantic/value_flow/graph.rs
b2a04f6e0da42960ab8332e116545e99a209ad994db24545241ce331756cd6db  src/cli/registry.rs
a7d4a982f2834e644784fafb5f76280b12f4d6cbf64fb0642e358eb44bae9dd7  tests/value_flow_instanceof.rs
6bf05fb38d91db39f311a8f70b267baac7d5168e4ccc44ed7cf9139672cef1c6  tests/value_flow_basics.rs
3797a78ca3eb72441a7cf53cbb7d8f6131fe671bc7fe2608beeacdf4c052a4c1  tests/value_flow_receivers.rs
80bf4b6230914ff57a021545020b0b8e8e4823d1afdea4f70f14a0df72a13e9a  tools/value-flow-oracle.test.mjs
94b315da330d3a630dd0c2afdc8fddabea7de6e4527e35d0c7465166063437bf  fixtures/value-flow/instanceof/expected.json
4d94b2cfa71171806a1aea11b4d65ce9473eb98708540237803cd88bbd2c0da3  fixtures/value-flow/instanceof/main.ts
75818a4436b22574211a5065c4dd54e2cc59ff7573c62d124e6029769c066390  fixtures/value-flow/instanceof/observations.json
35124f49e51e17306b21cf3b16af97df85a8245c5592274655d7838dcd8388de  fixtures/value-flow/instanceof/tsconfig.json
7cca9adb668bd0ec83add38e010044dfca2246307f0af9cf872b5f7d9ecef1f3  docs/value-flow.md
7cf7887323839a0eed05e932cfbcf09eaec70f8f2eb87f91cc99501eb9963ce9  SHARED_AGENTS_BLOCK.md
68b1b0eb7256680b354ffa3c8b25379864ccce90c70f0a6714d641a3ef91497a  plugins/tsparse/skills/tsparse/SKILL.md
ddc123af21a9221d1f0ef640749fe8537e518dddbf46f05711702f6d9fd18dde  plugins/tsparse/.claude-plugin/plugin.json
5a7b73264bdacd499970ae9617eaca0f5a5fd757f5766d8cb918ea507daaee64  COMMANDS.md
deefde2d37c737f5630440915ad3a207d403985ae45d09911341057ffdd4cd5c  docs/cli-reference.md
7d2e733664042e2ef597c3eab10895696972747ae040963553414f1fb0bff4c8  docs/flow-plan.md
d3bfa8ca0e4d4ef4586b812f99ef8193d172a5b2754f4a0e1378c21f4cb492d3  docs/flow-design.md
f40d926fd421cbabf6ce795e75a5eafabf74b44fe0ed47a3a7018db36374a23a  tests/value_flow_auto_accessors.rs
6b5bb4ab4756b2f933e612912e3bfe98e74f1c4920bb79c12b62edbf5aeee6c7  tests/value_flow_inheritance.rs
0688906f9f8884a37807a170d711d1e9a39411fe4993e404072ed769a7107ec8  fixtures/value-flow/class-inheritance/expected.json
9bdf01b09c899f98495bfc8db3459a67bb52b8f842906273f533617e19d0dd74  fixtures/value-flow/auto-accessors-define/expected.json
9bdf01b09c899f98495bfc8db3459a67bb52b8f842906273f533617e19d0dd74  fixtures/value-flow/auto-accessors-set/expected.json
9bdf01b09c899f98495bfc8db3459a67bb52b8f842906273f533617e19d0dd74  fixtures/value-flow/auto-accessors-native-fields/expected.json
9bdf01b09c899f98495bfc8db3459a67bb52b8f842906273f533617e19d0dd74  fixtures/value-flow/auto-accessors-native-set/expected.json
eb7ba666ab29a11996f7b7dab1fbce140d2a013312259c0dc39d74df0b78f033  fixtures/value-flow/auto-accessors-owner-define/expected.json
```

## Owner acceptance

V3v owner acceptance (2026-10-29): run
`run-51a167a7-39d6-42be-af93-d4d5cda4694a` accepted candidate 2, tree
`fb3b1703e7af12b8bc5bed5888f1506d64730408`. Engine format/lint and blocking
Astra xhigh rereview passed with no findings or advice. The owner verified all
28 scoped hashes and the evidence against that tree. Final proof comprises
14 focused tests, 20 regression roots and 16 oracle tests, all with zero skips.
The shared-read correction retains inherited candidates beside own definitions;
stores keep their cutoff. Full V3/C-V0/C-N1/F and final resource gates remain open.

The hashes retain the accepted submission snapshot. Owner acceptance and
next-increment plan/design prose postdate that review.
