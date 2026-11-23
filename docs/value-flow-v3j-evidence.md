# V3j: ordinary object methods and receiver captures

## Owner acceptance, 2026-10-29

Run `run-1a4f3c95-9f74-4a71-85d8-8fc15a0d8c19` accepted candidate 3 tree
`f458a386e0471f49cb9c6184473cdb68c233bf8e` at 2026-10-29T06:56:51.122Z.
The independent Astra pass covers candidate 2
`7e3d2c5759277eba66a944d637ea6d602db8e9af`; only this evidence document
changed afterward to address its Git LFS advice, with passing engine format
and lint checks and no new review. All thirty listed source/test/fixture/guidance
files match current bytes, the reviewed tree and the accepted tree. The owner
receipt is `.cc/temp/value-flow-v3j-owner-acceptance.json`.

This owner note and current plan/design status changes postdate acceptance.
No commit, merge or release was made. The remaining obligations below stand.

Implemented, uncommitted, above accepted V3i tree
`b43e3c4d78d32c35fdfd5a8b0f482695ae9719e9`. The engine's independent Astra
review passed for candidate 2, as recorded below; this is not milestone
acceptance. Active Alignment and the frozen
`v3j-handoff.md` govern. The local CLI/service envelope in `ENVELOPE.md`
applies: hostile source is parsed, never executed by the product, and the
graph lives for one request. No commit, merge, release, lane, additional
review, corpus measurement or performance claim was made.

The claim is that ordinary object methods use the existing function/field
identities, property-reference calls and tags bind their actual receiver, and
arrows retain their lexical non-arrow `this`. Method field/return roots work
through the library, direct CLI and service.

## Ownership and boundary

- `facts.rs` admits examined ordinary object methods through one predicate
  shared with selection. They receive whole-method function origins and use
  `Pending`/`Name::Member` for exact keyed field storage. Method names are not
  lexical reads or function-name bindings. Existing parameter/rest/return
  extraction also handles methods.
- `Function` owns the optional dynamic receiver destination alongside fixed
  and rest destinations. `Call` records the actual reference base separately
  from arguments. Dispatch, escaping functions and uncalled exports use those
  entries; the two external entry paths share one operation.
- `syntax::call_receiver` factors TypeScript `getThisArgumentOfCall` for the
  checker and runtime facts. The checker retains its separate `instanceof`,
  `new` and optional-chain questions. Native `GetThisContainer` supplies
  lexical ownership, including computed-name outer context and deferred
  class/member boundaries. There is no new ancestor walk or checker dispatch.
- Receiver edges preserve modeled object/array identities and unknowns.
  Other receivers get a located unknown at the call. The graph applies the
  identity restriction to propagation and witness search; source search has
  at most two states per slot, so mixed primitive/object receivers cannot
  report a primitive as boxed `this`. Sink witnesses still start at receiver
  bindings. A direct origin-to-`this` shortcut would have lost those paths.
- A free-call or top-level/deferred-container `this` is locally unknown.
  Supplying an unused unknown receiver is not an arbitrary effect. External
  calls, escapes and deferred operations retain V5's existing broad envelope.

Ousterhout application: extend the existing function/call/field owners rather
than introduce a method-only dispatch path. Rebinding and arrows require
receiver ownership to belong to functions, not declaring objects. The shared
syntax question removes duplicate wrapper/reference decisions. No new flag,
schema field, cache, service lifecycle or public formatting mechanism is added.

## Focused proof

`tests/value_flow_receivers.rs` has 14 behavior tests. Authored expectations
come from ECMA-262 EvaluateCall, OrdinaryCallBindThis,
FunctionDeclarationInstantiation, PropertyDefinitionEvaluation and lexical
environments, under the frozen staging contract. Coverage includes:

- Function-valued fields, distinct same-named methods, aliases/rebinding,
  shared receivers, recursion, fixed/rest/spread positions and erased `this`.
- Returned/nested arrows, defaults, nested ordinary functions, computed-name
  outer context, class fields/static blocks/accessors/async/generator stops.
- Parentheses and all erased wrapper families, dot/element/optional calls,
  comma/assignment/logical/conditional value calls, member tags and all four
  modeled array kinds; both receiver witness directions and mixed primitives.
- External entry/escape, staged free/top-level/boxed cases, deferred keys,
  exact-name failures, `__proto__`, `super` and setter return refusal.
- Method name/catalog/bracket fields and return roots, computed interiors,
  unrelated-field absence; complete and partial library/direct/service JSON
  equality and text witnesses, with exits 0/1 and normal channel delivery.

Initial registered single-file RED
`vrun-13c1f399-155e-4068-8d62-03d24e35cdaf` failed six assertions on missing
receiver sources/local unknowns, with working setup. Shared-transfer GREEN
was established in `vrun-13798e7e-0483-4abb-bd22-af378bfd642b`: seven receiver
tests passed while the two newly added method-root tests were RED on deferred
roots. The expanded 14-test suite passed at
`vrun-f696c918-cdb3-4275-8642-80b6d78f89bb`. During iteration, a parameter
query was corrected to use its existing `--at` contract, and a computed-name
interior expectation to the existing literal-expression root representation.

The authored `fixtures/value-flow/receivers` fixture observes only three
registered payload allocations, across eight slots. Runtime expectations and
static expectations were written before its first product/oracle execution.
The static solution deliberately merges `box.read`'s two receivers; runtime
observations distinguish their payloads. Rebound methods, independent methods,
returned nested arrows, ordinary fields, nested ordinary functions and member
tags are covered. No oracle redesign or generated expected answers.

Compatibility checks exposed only obsolete ordinary-method deferral controls
in five older test files. Those controls now use async/generator methods;
the new suite proves the admitted behavior. The rest-parameter control also
needed its expected whole-method span updated to include `async`. Earlier
failed receipts remain in Command Center, including
`vrun-6e8802bc-79ba-4f8f-b22e-bbe3a1f87f88`,
`vrun-567f861b-4446-4ad4-aaeb-b1350fd1cab3` and
`vrun-906e860d-337d-4080-8816-fdf1a2d1773f`.

## Final checks and submitted bytes

The final checks ran serially through registered commands with explicit file
paths (no directory or broad changed-suite selection):

| Evidence | Receipt and result |
| --- | --- |
| Final receiver suite, including object setter refusals | `vrun-8fa2e21f-4aad-47eb-914f-177253cc8f23`: 14 tests pass, wrapper reports 0 skipped |
| Receiver (before the final setter assertions), heap, member roots, computed roots, tags, spread, arrays, basics, unknown stores, CLI and registry | `vrun-567f861b-4446-4ad4-aaeb-b1350fd1cab3`: these 11 targets pass; overall run failed only the obsolete rest-method control described above |
| Corrected rest suite | `vrun-92b60b4f-8a1a-4077-8b51-1f6a9470dd5f`: pass, 0 skipped |
| `src/lib.rs`, final `cli_registry.rs`, `type_calls.rs`, `type_this.rs`, `type_this_expressions.rs`, `type_optional_calls.rs`, `type_tagged_calls.rs`, `type_call_arguments.rs` | `vrun-21efcd78-6206-4dcf-a2be-5d7c7b804461`: all 8 targets pass, 0 skipped |
| Explicit `tools/value-flow-oracle.test.mjs` | `vrun-550d7ff2-5d38-43a6-9a5e-f48a64b9d990`: 11 executed, 11 passed, **0 skipped** |
| Final registered format | `vrun-bcd3e8e8-99e1-412b-8a19-006dd08848d3`: pass |

The oracle checks 10 authored fixtures, 91 registered allocations, 124 slots,
121 observed tags (120 by origin, one by the pre-existing declared unknown),
11 untagged observations and zero unregistered objects. All 137 static cases
pass: 116 observed with tags, eight only untagged, 13 static-only. The first
oracle run (`vrun-498f193e-2999-4750-b6ea-5a4816cc9c54`) matched every fixture
expectation and structured total but failed the stale nine-fixture stdout
regex. That regex was updated to the same already-authored new totals; no
payload expectation or product code changed to satisfy the oracle.

The oracle's native emitter pin is TypeScript 7.0.2. Its built product was
`tsparse 0.1.0 (build 18e2ec2620303f80-c82a)`. `git diff --check` passes;
HEAD remains `1d203535f29620e7c2c131ac127fafcad05e519f`. `AGENTS.md`,
`ENVELOPE.md`, the acceptance policy, Cargo dependencies and the generated
Codex package are unchanged. No validations were left running.

The engine's acceptance lint check subsequently rejected manual prefix
stripping in the computed-method selector test (`clippy::manual_strip`). The
test now uses `strip_prefix('[')` instead of a separate `starts_with` guard
and `&name[1..]`. This preserves the selected text and assertions. Registered
checks ran sequentially after the repair:

| Evidence | Receipt and result |
| --- | --- |
| `tests/value_flow_receivers.rs` | `vrun-bd74192a-53c6-4813-916f-7d2e58f1abb1`: pass, 0 skipped |
| Format | `vrun-56d0986c-0614-4ad6-bce1-6244113d1108`: pass |
| Lint, full scope | `vrun-d0dff808-0e4a-40a3-9942-3b580303b55f`: pass |

Only the receiver test's hash changed among the 30 listed files. Production,
fixture and public guidance bytes still match the prior submission, so the
existing oracle evidence remains valid. No behavior test or oracle rerun was
needed for this mechanical cleanup. These checks preceded the engine's
round-two review recorded below.

These SHA-256 hashes identify the 30 submitted source/test/fixture/guidance
files changed or added by this slice. The evidence document is excluded from
its own hash list; its published CC document receipt identifies its bytes.
Source behavior was checked by the receipts above; later changes were the
explicit setter assertions, final help wording/registry regeneration and
oracle stdout assertion, each checked by its final targeted run, followed by
the lint repair checked above. All 30 files match the reviewed candidate below.

| File | SHA-256 |
| --- | --- |
| `COMMANDS.md` | `14d3637c79689e18918af68913e5a1f3d7c1e8dc6d7389faaabfe395c295d5a1` |
| `SHARED_AGENTS_BLOCK.md` | `7fd4ba9f649daf8fa70fa19c3db45f3838c1cf96878152aa482250500e71d6da` |
| `docs/cli-reference.md` | `c56a5f86ad2aa57dfbf3dba9f6cbe208e444534900bd126927042655a80dcaf1` |
| `docs/flow-design.md` | `171919d532895a0ec9da38b544053b46701c9ce7a96f4054a712b2244b39d8cf` |
| `docs/flow-plan.md` | `289f382ccf7621a6d04aa3fdcf541934fc565629e7093b9dd6f7989b810988e6` |
| `docs/validation.md` | `dab17352dd8309cf0f2711d3998482f5d9966798b7ec992e696cfddb4b6ca599` |
| `docs/value-flow.md` | `a4a0606e416df22db84db3ba5112303fc8614a2cbf15a038db423092fb87ff32` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `e6e31c93d8eabcf8f322bb458d11e430dc34917a395f0cc511211d89ae078e21` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `ac72249f833352760552a20963cd2e93a27ce4057cd921881db66f42db337d71` |
| `src/cli/registry.rs` | `5c25dfd5b60ac3bb2b369220ca973e9ea03072d993b3bbb134e4aa3fbb288d7a` |
| `src/project/semantic/source/calls.rs` | `41f14ff9bb92d22423b0be8e66e03d5f45d0651c417896f21e03db09027a543d` |
| `src/project/semantic/value_flow.rs` | `328a46e8e2d60c4cda0182e9d0792a3aaddce4bfaf0097002b7e9bee80f4ebb6` |
| `src/project/semantic/value_flow/facts.rs` | `75979dd62bd2232c8b4f9fa867d69dd7e97e5cab37544e6bfb8f7c644dad6d98` |
| `src/project/semantic/value_flow/graph.rs` | `126d5747e18691572d7fbe371fd5d5c2a6b684535b179c7d9cf65a00a2400e43` |
| `src/project/semantic/value_flow/search.rs` | `743e65404eebc9241e6b684e34f66ccb260500fb4c2b7917e501945ae7851126` |
| `src/project/semantic/value_flow/solve.rs` | `1dfabc17f9e453e59ae842c19d9e80ba259dac73ea5f0d1ec16516b050f122d0` |
| `src/syntax.rs` | `b9fbe135ca74e65c73b7057e5786ce69d63f7fd778cd41f47c7b2af1f673107a` |
| `tests/value_flow_basics.rs` | `daf2ee348d030fafbcde1fe37e1444b0473798d54de533f02a009c706bb64064` |
| `tests/value_flow_computed_selection.rs` | `ebddfba2daf9d6ad629a51c5ac9b0bf9a75ce5937e1be829641aba3d023058cc` |
| `tests/value_flow_heap.rs` | `7f5973efd89413d7527eadf98ac870811ab1b52360964fb83fd4dd2ae4d27bb6` |
| `tests/value_flow_selection.rs` | `86e822a23b4a635d10a24b767787746ee34de4ce1e8d7033d41f563af28a9f28` |
| `tests/value_flow_rest_parameters.rs` | `9a8ee9b2d00a48baf97a3c935dd3cba4e287c49b318806a8ec48a18c4af5b745` |
| `tests/value_flow_receivers.rs` | `522901f859e8d81b0128601cfc4b17f17d5759aa8b7273033b31734036c1102f` |
| `tools/value-flow-oracle.mjs` | `09385b38cd352595bfb6c4df3ba976210edacca5345dec1fdb09cf310669f2f5` |
| `tools/value-flow-oracle.test.mjs` | `6b091c10035f02bd77e8fdb4ab8eee554808e348df3da0eb03a190a2c19253b7` |
| `fixtures/value-flow/receivers/README.md` | `bbef8937de60119a933c27e4e83af4ef43e9bbcfefed684d471101196b61708b` |
| `fixtures/value-flow/receivers/expected.json` | `509e5ff8e21303a115c6471f3482f05a0a133b5a94092dceb77cd0cf507eb0aa` |
| `fixtures/value-flow/receivers/main.ts` | `a5bda7d62e4b4c98fff584f3faf9728b8135c855200e3f8d0806f427d3317bfe` |
| `fixtures/value-flow/receivers/observations.json` | `bf705a71eae5a93363c0baf1d16c0b1ba140b0ee0b1567105e17f4a2e58f6684` |
| `fixtures/value-flow/receivers/tsconfig.json` | `8bc945404eaf9a68780cacd508229b8cd02cb4f605be2294c7dfce6143062612` |

The engine's round-two independent Astra review found no blocking defects in
the full V3j delta from accepted V3i through candidate 2,
`7e3d2c5759277eba66a944d637ea6d602db8e9af`, against ac-1–ac-6 and the
authority, semantics and astra-only invariants. The reviewer confirmed the
cited receiver, compatibility, oracle, format and lint results through CC,
including the oracle's 11/11 passing tests with zero skips. Review ran no
validation commands and edited no source files. All 30 hash-listed files and
the evidence document matched that candidate before this advice response.
The response changes only this evidence document to clarify Git LFS history
and record review coverage; these documentation edits are not newly reviewed.

## Invariants and open obligations

The production delta was compared with the accepted V3i tree: no added
Evaluator dispatch, semantic cache, lossy identity conversion or `.ok()`;
no resource check was removed. The two added `unwrap_or*` uses operate on
optional slots/index entries, not fallible results: one creates an explicit
unknown for an absent modeled `this` container, one enumerates zero receiver
watchers. Syntax/source failures still propagate with `?`. Exact names stay
with the existing property owner. The focused tests and existing CLI tests
exercise identities, uncertainty and whole-failure delivery.

No accepted-tree file is missing. Accumulated work and historical evidence
were retained. The owner's post-acceptance V3i notes differ from the accepted
tree and were not edited by this slice. The three existing files under
`fixtures/types/command-center/aa484f4-2026-10-12/single-threaded-native/`—
`member-observations.json`, `no-truncation-observations.json` and
`type-observations.json`—match the SHA-256 hashes and byte sizes recorded in
the accepted V3i tree's Git LFS pointers. Their apparent differences are
pointer-versus-materialized-content differences, not changes to historical
measurements; this slice did not edit them. Active Alignment/acceptance policy
and `ENVELOPE.md` were read and not changed. No non-Astra implementer or
validator was delegated.

Public help/reference, `COMMANDS.md`, the portable agent block, plugin skill
(manifest 0.1.6), `docs/value-flow.md`, validation guidance and current
plan/design status describe this slice. The ignored reference generator ran
only to write the generated document; registry validation uses CC. The Codex
package remains owned by the pre-commit generator and was not hand-edited.

Per the run charter's non-goals and frozen handoff, class construction/methods,
accessors, `super`, async/generators, global/strict/sloppy free-call binding,
boxing, dynamic-key dispatch and descriptor precision remain staged. Full
V3, C-V0, V4–V8/D, C-N1 and Capability F remain incomplete. Alignment's final
performance, footprint and BackendModelInfo obligations remain open; historical
failed measurements are unchanged. Post-review edits are not automatically
reviewed.
