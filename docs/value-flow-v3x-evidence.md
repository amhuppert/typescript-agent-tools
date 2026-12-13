# V3x: compound and update write-back

Implemented above accepted V3w tree `489e7473f4230e545cb661cfb435d35ce5400e9a`.
Engine format/lint and the sole independent blocking review remain final gates;
this report does not claim review acceptance. Accumulated work is preserved;
no commit, merge, release, additional agent or performance campaign occurred.

## Owners and bounded representation

`value_flow/facts.rs` handles Assignment Operators and Update Expressions at
one common extraction point: GetValue, V3w conversion requests, then PutValue
through lexical binding edges or the existing pending property-store owner.
Ordinary/logical assignment uses that same point. No solver, traversal,
conversion dispatcher, inferred-type dispatch or operator-specific store was
added. The checker's `checkReferenceExpression` syntax decision moved intact to
`syntax/assignment.rs`; both checker and runtime extraction use it, including
`skipOuterExpressions` and optional-chain rejection. Private targets remain
explicit boundaries. Operand facts are still collected for unsupported targets.

Compound and prefix expressions share their stored computed origin. Postfix
has two computed origins at the operator span: the expression's converted-old
numeric result and the stored new value, distinguished publicly by the latter's
`role: write_back`. Neither encodes a numeric value. Hook returns and raw
operands do not supply operator results or setter arguments. Binding/field
reads legitimately retain original and stored candidates in this flow-insensitive
graph. A canonical write-only target set prevents erased wrappers around `=`
from introducing getter reads; the narrower source `accessKind` is unchanged.

Property reads/stores retain the established super receiver, inherited read
alternatives, setter cutoff, dynamic/symbol key, auto-accessor backing and
external-store operations. V3w key-conversion deduplication already keys the
physical evaluation, so read/store share one hint while separate evaluations
remain distinct. No graph/solver changes were needed.

## Behavior proof

`tests/value_flow_updates.rs` has 13 behavior tests, with parameterized cases:

- All 12 compound tokens, including exponentiation and unsigned shift, and
  all four prefix/postfix increment/decrement forms. Final setter payloads
  and expression results must be computed; supported cases have no
  `unsupported_semantic_form` boundary.
- Lexical/data references and parentheses, assertions, non-null and satisfies
  wrappers; separate operand payloads and hook-return exclusion; primitive
  no-conversion controls and ordinary/logical assignment controls.
- Instance/static super with actual receiver payloads; generated auto-accessors;
  late mixed data/accessor/class receivers; inherited and own conversion hooks.
- Known text/symbol and widened dynamic keys, dynamic setters, one hint per
  evaluated key, distinct hints for separate evaluations, external targets,
  private/pattern/invalid optional boundaries with retained operand evaluation.
- Sources and Sinks with nonempty witnesses and deterministic repeat answers;
  representative library/direct/service JSON equality for payloads, stores,
  postfix results and sinks.

The authored `fixtures/value-flow/updates` fixture executes only in the oracle,
through pinned TypeScript **7.0.2** emission. Its own assertions check `**=`
(4 → 16), postfix increment (returns 4, stores 5), prefix decrement (returns
and stores 3), lexical postfix decrement and primitive prefix increment.
Three getter/conversion/setter payload observations are all explained by the
actual authored allocation: **3 by origin, 0 by unknown**. Static assertions
require computed origins, not constant-number inference.

The existing registry reference writer ran through a temporary registered test
root, then that root was removed; the normal registry drift check is unchanged.
This was generation scaffolding, with no behavior to test first. The command
guide and external agent surfaces document admitted write-back and remaining
boundaries; the source plugin version is 0.1.17. No generated Codex package was
edited manually.

## Red/green and scoped receipts

All commands used registered validation. Rust builds/tests/lint were serialized.
Receipt copies are under `.cc/temp/v3x/`; durable receipts are retrievable with
`cctl validate status RUN_ID`.

| Check | Receipt | Result |
| --- | --- | --- |
| Initial updates red | `vrun-662dbd3e-5e0e-4b8b-8e11-a88caddcc34d` | Failed on missing final computed setter payload for `+=` |
| Initial updates green | `vrun-1e7395c5-bd7c-4108-857c-d760cec478b4` | Passed operator matrix |
| Wrapped plain-assignment red | `vrun-bd3b738d-9086-41bb-9f5f-8b9691e23cb8` | Failed on unwanted getter payload through `as` |
| Optional-reference red | `vrun-3ef0ad78-5a8e-4bdb-b53c-358265cde3be` | Failed on computed write-back to invalid optional target |
| Final focused `tests/value_flow_updates.rs` | `vrun-8948df4d-9476-4823-b632-80b6ecb8579e` | 13 passed, zero skips |
| Explicit 20-file regression checkpoint | `vrun-8549f17e-17d8-41c4-ba60-366be38f1fef` | Passed, 20 matched roots, zero skips |
| Registered lint | `vrun-f5e3028c-8258-43f3-b9bf-72878bfb27ff` | Passed |
| Registered format | `vrun-f451b1d5-588c-430b-987d-237761f8fa5d` | Passed |
| Existing reference generation | `vrun-40ce2224-d9fc-4be5-ac60-7af055f6d5a9` | Passed; temporary root removed |
| Explicit `tools/value-flow-oracle.test.mjs` | `vrun-ff054292-8a94-4e7a-9e6d-8341b0c16a11` | 18 passed, zero skips |

The first regression checkpoint found only the V3w test that still classified
four newly admitted write-back forms as deferred. Those cases now belong to the
updates matrix; its destructuring/iteration deferral cases remain. The oracle's
missing-binary negative control was adjusted to expect the new test's extra
child skip; the actual registered run has zero skips. A provisional external
store assertion was corrected to honor existing `(reason, location)` unknown
deduplication: conversion and store at one operator can share that identity,
so the contract does not promise which diagnostic message wins the tie.

Final regression scope: `value_flow_conversions`, `value_flow_basics`,
`value_flow_heap`, `value_flow_accessors`, `value_flow_auto_accessors`,
`value_flow_classes`, `value_flow_class_initializers`, `value_flow_inheritance`,
`value_flow_dynamic_keys`, `value_flow_computed_members`, `value_flow_symbols`,
`value_flow_unknown_stores`, `value_flow_receivers`, `value_flow_selection`,
`value_flow_accessor_selection`, `value_flow_computed_selection`,
`type_expression_operators`, `type_assignment_continuation`,
`type_flow_logical_targets`, and `cli_registry` (each an explicit `tests/*.rs`
file). The checker tests cover consumers of the shared reference classifier.

## Limits

No numeric execution or constant-value inference occurs in product analysis.
Conversions conservatively invoke all candidate hooks; flow/context/order and
unknown-effect limits remain those of V3w. Destructuring, private names,
disposal, async and other staged protocols remain deferred. Full V3/C-V0/C-N1/F
and final resource/footprint gates remain open. No performance claim is made.

## Submission SHA-256

Scoped inputs after checks (this self-describing report excluded):

```text
e030597bbb781212dc10f52a3012fee29b5c73cf820b1ffdda71e2068fee3c1d  src/project/semantic/value_flow/facts.rs
298e8fac6eda61aad855e908c8c8185584a86c0b63af0df5961dcc8f717a6416  src/syntax/assignment.rs
271e79c2f0e2afaf67c95c2e86c49f87e8d10a7104c9f44e407a562e13d4ed41  src/syntax.rs
ac886955bbbdec35b3dc00707169ac94dbae437522914cb342b814d001237090  src/project/semantic/source/variables.rs
02ee7414bc2534ab2aed9d7c45490a6539fa41310c5e8dac86c84e498ac8f2e8  src/cli/registry.rs
f2f1c902aeb2f010e80cb71b11e38b474cb65d5cfc224ceeb5c041895265da29  tests/value_flow_updates.rs
ff8dd545e7317e7bfd34b5a7786bf71ce1b114ff23a16d30fa6ebd497f72e0aa  tests/value_flow_conversions.rs
3acbd6bfdce39a6e067a0e2614ca49ee1d6a33e1b8ab1d719f31e83a1cd57140  tools/value-flow-oracle.test.mjs
ec7487e2f00a06ae3ff39132ca53239d9f0d68d8a5a165d9c711c7f7798827f2  fixtures/value-flow/updates/main.ts
832cce1b8775765cf2643f5bbb2183e3d2f99bcfdff8d1d476c4f3f78d049ed7  fixtures/value-flow/updates/tsconfig.json
715a3badcd106babc3b88cba8cfdad274973b95f7eb2d7f79a71a4993709d543  fixtures/value-flow/updates/observations.json
ce6d3365f4798654bcbe4fc00f61337c22158ee87515cb1dc20b797bc231aae6  fixtures/value-flow/updates/expected.json
8c7a9436a46514c888dee87268f0412afb5403e5245b6671e1168b6c1fc1912c  docs/value-flow.md
75f0011eb5918e3847ab85ad6f6e2579558cb34daae7f333e0e2453465857238  docs/flow-plan.md
d72bf3eb79458c9ed33fda069c16f6a427d8b357b98dce836dca9454921d3a43  docs/flow-design.md
caa41c00265b3b32009227697d30b9f69e90955653ac7fb101f099084456cebc  SHARED_AGENTS_BLOCK.md
b263183e7ce43e2450c559b2406d58bdb2783f8ec650ea6083b5fb2c0f8ea023  plugins/tsparse/skills/tsparse/SKILL.md
946dd60f2dcde341a6ced1786e5841ebf30274e1ee9e97fe67b0c01fad08eba9  plugins/tsparse/.claude-plugin/plugin.json
76947efbd5ba1d40aa9bf5302f67ce968bd5a5231d188f2542919b7cf2c36547  COMMANDS.md
3395f63e9db46f0ba1f96c9c4038ccccc748abb659c2aed4ae099f7e0e5af7aa  docs/cli-reference.md
```

## Owner acceptance

V3x owner acceptance (2026-10-30 UTC): run
`run-6a410510-c445-4598-9bef-dddbc5e3164a` accepted candidate 1, tree
`317a4c74c6ec76cd6a6d2cb0d95db08b6da970ae`. Engine format/lint and blocking
Astra xhigh review passed with no findings or advice. The owner verified all
20 scoped hashes and the evidence against that tree. The final 13 focused
tests, 20 regression roots and 18 oracle tests passed with zero skips.
Full V3/C-V0/C-N1/F and final resource gates remain open.

Hashes preserve the accepted submission snapshot; owner acceptance and next-
increment plan/design prose postdate that review.
