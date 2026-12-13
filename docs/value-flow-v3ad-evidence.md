# V3ad: object-literal super properties

Above accepted V3ac tree `695c1ed1793ba155a42cbc1e89c734733ae2e8a0`.
Accumulated uncommitted work is preserved. No commit, merge or release.

Object methods/getters/setters and lexical arrows use the shared
GetSuperContainer/this-container and class-super/property path. Base classes
and object methods reuse one lookup-only built-in terminus operation; the
existing key/terminus owner classifies its properties. Object super lookup
starts at Object.prototype, excluding home and receiver own fields. Calls and
stores use actual invocation this, including moved methods and returned arrows.
There is no new solver, Evaluator dispatch, built-in summary or prototype model.

Named/computed text, well-known symbols, dynamic keys and conversion effects
retain existing identities. Ordinary/logical/compound/update stores reuse
actual-receiver storage and descriptor rules. The internal lookup base receives
no authored public stores. Absent known base keys are implicit undefined;
built-in reads/calls and __proto__ setter escapes retain external uncertainty.
Escaped/mutated homes and authored prototype initializers retain the broad
existing effect envelope. This does not precisely model prototype mutation.

Invalid object super construction, ordinary-function super, super-private and
delete-super retain their boundaries; malformed syntax remains a whole-project
failure. Callable/accessor roots and --returns project existing values without
invoking declarations. No syntax owner, public selector, output shape, exit
code or resource limit changes. Class and object super share receiver lookup.

## Proof

`tests/value_flow_object_super.rs` covers payload entry through actual method,
getter/setter and arrow invocations; moved methods and captured receivers;
nested method versus ordinary-function boundaries; own-field exclusion;
standard built-in versus absent exact keys; text/symbol/dynamic keys and key
conversion; plain/logical/compound/update stores; late receivers and own
accessors; external calls, __proto__ and unknown receivers; invalid forms;
uncalled declaration roots; Sources/Sinks witnesses and library/direct/service
parity, including --returns and complete/partial exits.

`fixtures/value-flow/object-super` has four payload observations. The pinned
TypeScript 7.0.2 emitter and runtime oracle require all four to be credited to
their real allocation, with zero unknown excuses. Removing the receiver store
fails the oracle. A separate small authored runtime control checks lookup
exclusion, moved lexical homes after prototype mutation, arrows, built-in
calls, update write-back, key evaluation/conversion, actual receiver descriptor
rejection and __proto__ receiver mutation. Only the harness executes these
authored fixtures; product code never executes input.

## Validation receipts

- Initial red: `vrun-fe8b6e13-ba99-47c0-af1e-67155a27e7bb` failed the final
  Sources payload assertion for a moved method's receiver field, with the old
  unsupported object-super boundary. No import/setup failure.
- Early focused green: `vrun-f226cb11-c998-4f35-8389-b414ea1b9913`;
  expanded focused green: `vrun-a5b90d0c-52b1-4265-ba7d-003f4dbcab21` (17 tests).
- First oracle run `vrun-f31afdd6-1902-4281-abbf-2ba3ad45d959` passed the new
  fixture/runtime test but failed the harness's fixed child skip-count assertion;
  its intentional absent-tool child now has 23 tests. The outer final run must
  have zero skips.
- First affected regression run `vrun-97c1f251-fca1-4f40-b6f7-aea24ed4a419`
  passed 19 of 21 files. Two old staging expectations still required object
  super to be unsupported. The accessor control now uses invalid super(); the
  method external control now uses the real built-in toString rather than an
  absent key. Positive exact absence is pinned in the focused file.

- Final single-file TDD checkpoint after shared-receiver refactoring:
  `vrun-44848950-f991-4ecc-a19e-41a23fd1b80f`, 18 focused tests, zero skips.

The explicit affected set is inheritance, classes, construction, class
initializers, receivers, accessors, auto-accessors, computed members, dynamic
keys, symbols, conversions, updates, delete, private, selection, computed
selection, accessor selection, unknown stores, function objects, object super,
and cli_registry. These cover both users of the shared terminus/receiver code
and the reused property/key/selection branches. Syntax owners are unchanged,
so no new shared compiler-consumer claim is needed. Registry/reference equality
is checked by cli_registry; COMMANDS and agent guidance describe the same scope.

- Final explicit affected-file run:
  `vrun-917f5b18-12f1-4266-95a9-c22f66850090`, all 21 named files passed,
  zero skips. This includes the 18-test focused suite and registry/reference
  generation equality.

- Final harness: `vrun-1623a455-3830-4ace-a055-c4b70f7a3791`, explicitly
  `tools/value-flow-oracle.test.mjs`: 24 executed/passed, zero skips.
- Registered format: `vrun-2fccf275-785c-44de-9f27-fab946fd728a`, passed.
- Registered lint: `vrun-8aa5b980-4f32-409f-be2f-6f47de387798`, full target
  set passed. Rust build/test/lint executions were serialized.

## Limits and remaining gates

This is the existing flow-insensitive inclusion analysis: calls share receiver
slots; possible branches join; external effects make the whole answer partial.
Empty known reads exclude implicit undefined rather than enumerating it. No
new exception or precision claim is introduced. No performance campaign ran.
RegExp runtime, ArraySetLength and V4–V8 remain separate. Full V3/C-V0/C-N1/F
and final resource gates remain open. Engine format/lint and the sole blocking
review are final gates; no review outcome is claimed here.

## Scoped SHA-256

Hashes cover the final scoped source, tests, fixtures and guidance; this evidence
file excludes itself. Existing V3ac acceptance annotations and corpus observation
files outside the V3ad scope are preserved.

| File | SHA-256 |
| --- | --- |
| `COMMANDS.md` | `a97444249556da620f655a35233474c76f41540e96d3baf3a91a64b46449bdfa` |
| `SHARED_AGENTS_BLOCK.md` | `36433f7718a4231c9af404cdd7ecbaa81f75dcc50ca38d4a9936b8715eecddc4` |
| `docs/cli-reference.md` | `1b75a234b5ad62cb52d5c7ec5902888317de3e9b707b8ebd25764693f01ab08b` |
| `docs/flow-design.md` | `1206ca884f9d4a9538134255f6286166ff1774b3b7ea438cc48182a90f3fdb6e` |
| `docs/flow-plan.md` | `3324513a7f873ff17c27265a45fa8a8f77981032784938b682e478f9877ead4b` |
| `docs/value-flow-v3-completion.md` | `dd3ea5770467ff3733b56a040fcd0b2d39aaa26544f6f02756e7d0e8f0c3fdf0` |
| `docs/value-flow.md` | `82c120532853d47dc8e82ab7d7c90356ffeb5143df5f06fe00ed7963f1aceec6` |
| `fixtures/value-flow/object-super/expected.json` | `129bc40cd3927e1e1a390fa177b6668419db43b0eb89660e958fe69c8c114c11` |
| `fixtures/value-flow/object-super/main.ts` | `cf4010e85a92bc298273049522f0d6519367ef67c72b3ce37c002ef3fc479d18` |
| `fixtures/value-flow/object-super/observations.json` | `8401fba79547683dbeaccdabcea33b2474c30f8d23f462c6578808b54b28b2b0` |
| `fixtures/value-flow/object-super/tsconfig.json` | `180b7ac5a303d05de45bb5be48f59e015551a27cf13423b3e8e17b116d9bd8a3` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `2dbaf07be823d36951389830ef0ea5a882350574b86fbb062af575506a732a4d` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `9f548357c7e73c3764fb016c26e66466ee2d6b172427b667aae3f13bd530467b` |
| `src/cli/registry.rs` | `2a31ad80fc2fbcd9ace7e5cdf257946f7a624a8d89edfec86d329ddc48f1cc0d` |
| `src/project/semantic/value_flow/facts.rs` | `338a689c442daa2028dcf023d5b974ef3879e4446dd9570773ee29196ae6ae1c` |
| `src/project/semantic/value_flow/graph.rs` | `658927cb3c708bf2f16984ee3f096c04b8180c5719132f980566e6bd521092f7` |
| `tests/cli_registry.rs` | `d3402244f2c07cb0869408860374b09cbdd21a17c1c961304d10eae0357bc0b3` |
| `tests/value_flow_accessors.rs` | `cd368236cb13733f8ef22366312420bd8b2949fdf3f7d7673f5bd031bc61928a` |
| `tests/value_flow_object_super.rs` | `580989ffe03ed58549d102005b0b2f4d22cbca66593255639db4a7c86443b6e3` |
| `tests/value_flow_receivers.rs` | `ae3bffb0a35ce1818d5e080629ab9de203f1df560f0956169b82eb4a34fa03e9` |
| `tools/value-flow-oracle.test.mjs` | `7b3a13e754b6fa5a88803355adbd107905b4b3b70a954a4c3da41cb8fc0de6f7` |


## Blocking review correction: published help

The reviewer found two obsolete object-super deferrals in the operation's
published help despite its new support paragraph. Both were removed from the
registry, preserving deferred async/generators, decorators and non-well-known
symbol keys. The same case-insensitive scan removed obsolete object-super
staging prose from COMMANDS, SHARED_AGENTS_BLOCK, the plugin skill and the
value-flow guide. Runtime semantics are unchanged.

A new `tests/cli_registry.rs` test invokes `--value-flow --help`, requires the
support statement, rejects object-super deferral sentences and requires the
remaining boundaries. Red `vrun-ada300bd-58b0-4226-80a8-1dd6d0f57dfd` failed on
the actual contradictory published sentence while registry/reference equality
passed. The existing reference generator ran via a temporary single-test driver
through registered validation `vrun-f806f279-8b6d-4cde-b6fb-8fb2e839d8b7`; the
driver was then removed. No permanent generation workflow was added.

Correction validation:

- Green: `vrun-eb0a76a9-9337-4abe-b2a0-afa33e9d4b55`, explicitly
  `tests/cli_registry.rs`, passed (including published help and regenerated
  reference equality).
- Format: `vrun-b02c4ffc-f0dd-4499-b213-a20403739090`, passed.
- Lint: `vrun-cba7eb91-49c1-4c2a-8fa1-8b6f57137268`, full target set passed.

The scoped table above now contains 21 current hashes, including the new help
regression test. Prior runtime and oracle
receipts remain evidence for unchanged runtime code; they are not fresh runs
of this documentation correction. Engine gates and blocking re-review remain
pending; no review success is claimed.

## Owner acceptance

V3ad owner acceptance (2026-10-30 UTC): run
`run-63d7c5fa-a751-4aad-9a5e-276a33ae9c1e` accepted candidate 2, tree
`664f0ad882270e73064868204fa472655eb4d68c`, after engine format/lint and blocking Astra xhigh
rereview passed without findings or advice. The owner verified all 21 scoped
hashes and the evidence against that tree. The 18 focused tests, 21-file
checkpoint and 24-test oracle passed with zero skips on unchanged runtime code;
the final help/guidance correction separately passed its focused registry test,
format and lint. Full V3/C-V0/C-N1/F and final resource gates remain open.

Hashes preserve the accepted submission snapshot; owner status and next-
increment prose postdate that review.
