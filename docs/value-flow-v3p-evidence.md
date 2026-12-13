# V3p: base-class fields, parameter properties and static initialization

## Claim and authority

This is implementation and validation evidence above accepted V3o tree
`478b928f66f43203dbff2977605c880185434fe5`, under the frozen
`run-664c8913-0fa5-4380-ae69-bebce419dcce.class-initialization/v3p-handoff.md`
and active Alignment. HEAD remains
`1d203535f29620e7c2c131ac127fafcad05e519f`; nothing is committed, merged or
released. The original run stopped before recording a candidate or review.
The continuation below prepares these same implementation and test bytes for
the engine's single independent blocking Astra reviewer. This document does not
claim its verdict or owner acceptance. There are no advisory or post-review bytes yet.

## Continuation verification — 2026-10-29

Run `run-664c8913-0fa5-4380-ae69-bebce419dcce` was cancelled after
implementation and scoped validation, before candidate capture or independent
review. Authorized continuation `run-1bfb2a89-d760-4ef0-a39c-f985918871ab`
retains that history and uses accepted V3o tree
`478b928f66f43203dbff2977605c880185434fe5` as its review baseline, not HEAD.

All 36 scoped SHA-256 rows below were independently rechecked against the
current worktree and match. All 15 final validation receipts were read through
`cctl validate status`: each records a passing verdict and exit 0 in this
worktree, with the recorded scopes. The 12 Rust receipts and oracle receipt
have one named path each. Server-memory output is now unavailable; preserved
`.cc/temp/v3p-final-checks/*.log` output names those same receipts and confirms
one matched file per check, with the oracle at 11 executed, 11 passed, zero
skips. Saved `v3p-format-final.log` and `v3p-lint-final.log` likewise match their
passing receipts. These logs supplement the durable receipts and existing
hashes; no new test execution or provenance mechanism is claimed.

This continuation changes only this evidence document. Production, tests,
fixtures and public/agent guidance remain unchanged, so the matching scoped
passing evidence is reused. This prose-only status correction has no behavior
to test first. Current candidate format/lint and independent blocking Astra
review remain engine gates after submission. No candidate or review was
recorded when this verification was performed; no review pass, finding
resolution or owner acceptance is claimed. Any blocking finding must return
through single-file behavior-level RED/GREEN and affected regressions before
resubmission. V3q and all previously listed milestone/performance obligations
remain outside this continuation.

Submission task status: the engine returned the first submission because t2
was still open, before candidate capture or review. A subsequent audit again
reported zero candidates, zero review rounds and no recorded findings. The
scoped final evidence is complete and there are currently no issued blocking
findings to resolve, so t2 is closed for submission to the engine gates. This
administrative task completion is not independent-review completion. Any
blocking finding issued by the forthcoming review requires reopening t2 and
applying the reproduction/fix/validation procedure above.

## Blocking review F1 correction — 2026-10-29

Engine candidate 1 / round 1 of continuation
`run-1bfb2a89-d760-4ef0-a39c-f985918871ab.agent` received a blocking Astra
xhigh review with one finding, F1 (ac-6), and no advice. The reviewer found no
blocking code/design defect, but stale summaries still deferred admitted class
initialization and named the slice V1–V3n. Current candidate checks passed:
format `vrun-b788506c-60c9-4763-9f26-7a89fd259605` and lint
`vrun-1ef09205-f9aa-4721-9768-7d1c7b7a1132`.

Corrected the plugin's partial-answer and remaining-work summaries, its slice
label, and the public value-flow deferral summary and title. These now describe
bounded V3p fields, parameter properties and static blocks, while retaining
unsupported initializer effects and the frozen deferrals. Only these two
guidance files and this evidence document changed. Documentation-only correction:
no behavior RED or executable regression rerun is needed; all implementation,
test and fixture hashes remain unchanged and their passing receipts apply.
A scoped text review checked the corrected summaries against the existing V3p
sections. Generated Codex packaging remains untouched.

The submission hash table below now names the corrected guidance bytes, which
await independent rereview; it does not claim a passing review. For historical
candidate-1 review coverage, the prior guidance hashes were:

- `docs/value-flow.md`: `72c1045c9aacd45683a14ef7253c05fe71c03c6b220a8b18734c0fce643b7ebb`.
- `plugins/tsparse/skills/tsparse/SKILL.md`: `51eb713d3fb0cc32a6394d71d89b7de4161c30d4ef61aa4f1b578c7f9af51d75`.

All other 34 rows are unchanged. F1 is addressed for resubmission; the engine's
next candidate/check/review records own acceptance of this correction. Full V3,
C-N1, Capability F and final performance/footprint obligations remain open.

## Shared owners and bounded behavior

- `Facts::file` retains one construction receiver per admitted class. Explicit
  and implicit constructor entry and instance initializers use it; static
  initializers/blocks use the class origin. `GetThisContainer`, `IsStatic` and
  `IsParameterPropertyDeclaration` stay in the existing syntax owner. Lexical
  arrows capture those receivers; ordinary nested functions keep their own.
  Class-expression inner names and static-block locals retain binder identities.
- `field_action` ports `classfields.go::transformPublicFieldInitializer`,
  `transformPropertyWorker` and `transformConstructorBody` using retained
  effective options. Native fields define storage; downlevel define emit omits
  uninitialized static fields but defines uninitialized instance fields; set emit
  omits uninitialized ordinary fields. Optional/definite markers do not erase
  runtime definitions. The existing erasure owner removes declare/abstract
  syntax, including its key and initializer evaluation.
- Parameter properties use the lexical parameter/default value. Native emit's
  empty definition plus assignment remains distinct from the downlevel
  value-bearing definition/assignment (`tstransforms/runtimesyntax.go` class
  and constructor operations). TypeScript accessibility/readonly keys are public
  runtime names; invalid patterns/rest stay explicit.
- Receiver-aware definitions use `Graph::define`, installed before a new
  instance is exposed and watched for subsequent receiver arrivals. Their edges
  accept late values. Assignments use the existing property operations, with
  actual descriptor lookup before the built-in `__proto__` setter. Definitions
  bypass setters. Exact name/length and __proto__ operations retain their distinct
  semantics and built-in read uncertainty. Collisions remain explicit effects.
- `Facts::members` and `Graph::property_root` project existing class or owning
  instance storage. The shared Source selector already retained the needed
  declaration identities, so no new token scanner or Source fork was needed.
  Aggregates exclude replacement return objects, retain real destination owners
  and keys, and create no initialization or construction. Empty aggregates retain
  the existing effect envelope through selection edges only. Parameter uses stay
  lexical; field `--returns` stays refused, including arrow-valued fields.
- Static blocks add no function origin. Unsupported initializers and statements
  retain effects. Export/escape traversal remains shared; unconstructed exported
  classes retain external receiver uncertainty. No per-generation state, checker
  value dispatch, application execution or execution-order precision is added.

The pinned source commit was reverified as
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`; the whole relevant transformer
operations were read. The oracle validates the native compiler's `Version 7.0.2`
and emits each authored fixture with its own config before Node observes it.

## RED/GREEN and production proof

`tests/value_flow_class_initializers.rs` began with registered single-file RED
`vrun-5de1c946-1cab-4491-b3bd-8c3bc15fcdf9`: the instance-field read had no
payload origin and fields/static blocks were deferred. Receipt
`vrun-87453170-52a8-4b1b-a017-ca6e9b5ef138` passed that case and reproduced
missing parameter-property values and declaration field roots. Compiler/setup
errors during iteration are not claimed as behavior RED evidence.

The focused suite now has 15 cases. It covers explicit/implicit construction,
multiple new sites and replacements, lexical/static/ordinary receivers, field
callbacks, defaults and late transfers, exact numeric/quoted/case-sensitive keys,
true/false/unset field options on both sides of ES2022, ordinary/optional/definite
uninitialized fields, erased versus initialized declarations, special keys,
invalid/staged names and members, external receivers and field returns refusal.
Roots are exercised through library Sources/Sinks and direct/service JSON parity,
including computed brackets and parameter declaration/use distinctions. Assertions
check actual origins, owner/key destinations and witnesses, not just exit success.

A later scoped check reproduced an empty-owner field root incorrectly dropping
an initializer's existing effect (`vrun-5ba05c19-3718-471c-82f3-a63843a856c8`).
The first attempted __proto__ field/method fixture was correctly refused by the
loader as a duplicate; it was not made admissible. A valid constructor-store/data
method fixture then reproduced a native internal failure at the inherited data
branch (`vrun-3d9070f9-3ac1-4573-8874-7f44b6250a1d`). Both regressions pass after
extending the shared lookup/projection operations. The original whole-failure
boundary remains intact.

The focused regression files migrate only obsolete deferral controls: fields,
parameter properties and static blocks in the class/receiver suites; a class
field selection becomes an auto-accessor control; the heap suite's older static
getter deferral becomes a still-deferred static auto-accessor. Its static getter
was already admitted by V3o. Existing unknown-store, accessor, construction and
selection expectations otherwise remain intact.

## Authored emitted-runtime observations

Three small fixtures (`class-init-native`, `class-init-define`, `class-init-set`)
use the existing oracle unchanged except for fixture registration. Their tagged
literal payloads prove field definitions bypassing setters versus assignment
invoking them, definite-field emission, parameter defaults, arrow captures and
static-block transfers. Empty native static name storage differs observably
from downlevel omission. The exact __proto__ field/setter pair distinguishes
its definition and assignment actions. No generated instance instrumentation
was added. Empty values are observed as undefined; generated instance identities
and erased declaration boundaries have separate static expectations.

The harness still runs all negative controls and admits only declared emit
diagnostics (TS2318 for the noLib fixtures). The final aggregate is 17 fixtures,
105 registered allocations, 188 observed slots, 173 observed tags (172 matched
by their own origin, one by its pre-existing declared unknown), 23 untagged values
and no unregistered objects. It checks 218 static cases: 168 observed with tags,
20 only untagged and 30 static-only. The three new fixtures contribute six tagged
allocations, 30 observed slots and 39 static cases. The product executes no input.

## Invariant checks and limits

- Authority: HEAD and the empty staged diff were checked; all 31 historical V3o
  evidence hashes were verified against the accepted tree. Historical evidence
  and measurements were not rewritten. Source selection, syntax, option, service, CLI
  request and resource-limit owners were compared byte-for-byte with that tree
  and remain unchanged. The four runtime/projection files and help registry are
  the scoped production changes listed below. Existing accumulated uncommitted work is retained.
- Semantics: a scoped search of the value-flow owners found no `Evaluator`,
  lossy-name conversion, replacement-character decoder, `.ok()` failure masking
  or cache pattern. Keys still use the shared exact-name owner. Added initialization
  work and aggregate projection poll `Control`; failures propagate with `?`
  through registration/dispatch rather than becoming unknowns or absence.
- Astra only: the engine audit for this run resolves both its sole implementer
  and sole blocking reviewer to `gpt-6-astra`. No additional agent, reviewer,
  lane or commit was created by this implementation.

Public help, the source plugin (0.1.12), the portable AGENTS block and current
plan/design/guidance are updated. The existing ignored `write_reference`
generator writes `docs/cli-reference.md`; it was invoked only for generation,
then its normal registered drift test ran. `COMMANDS.md` is maintained in place
because this repository's generator does not write that file. Generated Codex
packaging is untouched. Pure guidance/generator edits need no behavior RED.

Auto-accessors, ECMAScript private names, dynamic/symbol keys, inheritance/super,
decorators, async/generators, general descriptor mutation, execution-order
precision, cache work and corpus/performance campaigns remain the charter's
non-goals. Full V3, C-V0, V4–V8/D, C-N1, Capability F and final performance/footprint
obligations remain open under active Alignment. These results establish no
whole-project performance or milestone-completion claim.

## Final registered receipts

Every Rust iteration and regression run names one explicit test file. Builds/tests
were serialized. These final receipts cover the final implementation/test bytes
below. The one ignored registry test is its deliberate documentation writer, run
separately for generation. The harness executed all 11 tests with zero skips.

| Check | Explicit scope | Receipt | Result |
| --- | --- | --- | --- |
| test | `tests/value_flow_class_initializers.rs` | `vrun-f7b69e92-9614-4926-8cc0-f788cd00b0d9` | PASS (15 cases) |
| test | `tests/value_flow_classes.rs` | `vrun-d070cc00-2e26-4276-a260-84ce2565f9c9` | PASS |
| test | `tests/value_flow_construction.rs` | `vrun-864d22eb-9af5-41cc-8463-14ab660d66f4` | PASS |
| test | `tests/value_flow_receivers.rs` | `vrun-dd8382fc-ac6d-4935-9d18-332a58507313` | PASS |
| test | `tests/value_flow_heap.rs` | `vrun-fa42f83f-aeea-420d-b451-1609e8389d2b` | PASS |
| test | `tests/value_flow_accessors.rs` | `vrun-8513f4bd-5f00-4b6f-af98-863df1e6143d` | PASS |
| test | `tests/value_flow_accessor_selection.rs` | `vrun-477b6952-68aa-44de-82e8-e4cd8ce7bb18` | PASS |
| test | `tests/value_flow_selection.rs` | `vrun-7bc2ddd1-39a4-4c93-b650-c7e07eac0fb0` | PASS |
| test | `tests/value_flow_computed_selection.rs` | `vrun-c9348b9b-f750-47ea-ab10-a72b782916fb` | PASS |
| test | `tests/value_flow_unknown_stores.rs` | `vrun-8f6dc714-7419-4d0d-bf1f-ffc127f79f75` | PASS |
| test | `tests/value_flow_function_objects.rs` | `vrun-41a094bf-9d6f-4ec9-ad2e-8b439ee83258` | PASS |
| test | `tests/cli_registry.rs` | `vrun-3acb2a46-4c06-4296-ad10-4a3838ad401e` | PASS |
| harness-test | `tools/value-flow-oracle.test.mjs` | `vrun-3d1a04fe-dcb2-4e06-bdc1-7a310f26c91d` | PASS (11/11; zero skips) |
| format | `registered changed scope` | `vrun-b46d7c50-45a9-4d3f-ba4f-104e7746a8d4` | PASS |
| lint | `full` | `vrun-2e6a9c14-2afa-4fbe-b677-a263fd8db252` | PASS |

## Scoped submission hashes

SHA-256 of the final submission: tested implementation/tests/fixture inputs and
current guidance. Prose accompanies the candidate for review; it is not executable
proof. The evidence
file excludes itself; its publication and the engine candidate bind it. None of
these hashes yet claims independent review coverage; the engine's later candidate
and review records own that association. No advice bytes exist for V3p.

| File | SHA-256 |
| --- | --- |
| `src/project/semantic/value_flow.rs` | `44c3e93efdd8805cb97fb8c2cb170a11dee8716191eecbdfd43cf590937ae1b3` |
| `src/project/semantic/value_flow/facts.rs` | `736c105bf02403d2c1dc4432f0c1daa9acc167adb946719977e95d4209a8bbd3` |
| `src/project/semantic/value_flow/graph.rs` | `f218b337da265bf5c6440ccf6df4d09f5d4146c2a4bbcb8cca8e2cc094843723` |
| `src/project/semantic/value_flow/solve.rs` | `c9750a6cf08eb005524ff7a1a9c9750d4e4edd674480d62353df72086a8ef670` |
| `src/cli/registry.rs` | `5b979b2508e61a808bdaa8a8d05366f02002bba8dfe89fd33184b057c77dcbc0` |
| `tests/value_flow_class_initializers.rs` | `04fcbc633c01387c68a4facd17a974681a76205b44a062b8a85d14cd0c62bf2c` |
| `tests/value_flow_classes.rs` | `c950b7390529160efebe7050edf10e977d64602856f028ad1fb6f1b149428490` |
| `tests/value_flow_receivers.rs` | `b0332612f2b349cc2b2b0e8a248f422153de7620a347dd4c9cb53f1bd55fa5d4` |
| `tests/value_flow_heap.rs` | `c1bc358718e7e3a5f5a4ac4e39ae4a24fcde6a87bd56abd638e1a704ae57976e` |
| `tests/value_flow_selection.rs` | `555a33cb5969587563c43f93d240e77ed15fdd42badd587cb066f2fdfd4e6792` |
| `tools/value-flow-oracle.mjs` | `a4b3ef74d9f103c6d5a027ac198da01fcc4cf4292cccc38c6375688db6b2de60` |
| `tools/value-flow-oracle.test.mjs` | `59cd3394e1984c09d88d13bc80f7a2380449bfe07238176b398f9792d1822704` |
| `docs/value-flow.md` | `4e70294d106c2d29c0228105386b963eaf65484b5c20a60726d4dffc7939face` |
| `docs/flow-plan.md` | `d7647a3b70e642216238d7b5c888cf46c46f427345bfb64cce285cac9fb236a2` |
| `docs/flow-design.md` | `8cefe64dc8dd7a05ed295e2a8bfa2c7d1d0a796d9a0d3f086fbefd36ada94fa9` |
| `docs/validation.md` | `45f09f614c7d5adb313bd5625a01d8226bf7f467950f5da1d24813499ea79c05` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `6dcaf3f51b47a75d21b653d32acfc48fbc7d089b67389a1e204efe277c67e8ce` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `9312531a760d84bc34270c955bf0229c514c31fc490ab434740abbfc24ee8256` |
| `SHARED_AGENTS_BLOCK.md` | `89ea86f621ec897230bf78c0842c28ad5a977cffc51c518b0614132758a54eec` |
| `COMMANDS.md` | `773a56943f2a2907c0cd0d39112504a9c0546800d52d7c3e27f375bd5d4715a7` |
| `docs/cli-reference.md` | `37cb3db08be3d59344750b5349dc3d0d79c1f0810c5c0d1b7f6b390bb397106c` |
| `fixtures/value-flow/class-init-native/README.md` | `2f10d6c3d8613070316d4caa3379c6910b7a03213775d015fb4046e95f3b3de8` |
| `fixtures/value-flow/class-init-native/expected.json` | `732a6b49b213680241ee45ff3b9810c5a70c9607a020dc90ab3c3b6ce6126c31` |
| `fixtures/value-flow/class-init-native/main.ts` | `ca1a9134580c4db8e940fc117375c3c949f92f779f8db769fc56148d5fd26dbe` |
| `fixtures/value-flow/class-init-native/observations.json` | `2c24d3c6d6246c5a7d108a28160d612b58fdc3841f92c72a650ab349ac18be1b` |
| `fixtures/value-flow/class-init-native/tsconfig.json` | `d064d7a7c67073c198937a8a1789cfe85277ea861035f91a015e232601d7da1c` |
| `fixtures/value-flow/class-init-define/README.md` | `7f7aff57219e54b1090412263cef38c9bc7be772ea1a8bd7eaff8f657f05b728` |
| `fixtures/value-flow/class-init-define/expected.json` | `5fcbec1239a9f089cad5123f5485da71e1c1e01e38e478b2ac9d288c6a28bf62` |
| `fixtures/value-flow/class-init-define/main.ts` | `ca1a9134580c4db8e940fc117375c3c949f92f779f8db769fc56148d5fd26dbe` |
| `fixtures/value-flow/class-init-define/observations.json` | `e065b18c2b377f64fbb77d95e20f0113bf71554b2fb4fc064ddbcefdd8ba374b` |
| `fixtures/value-flow/class-init-define/tsconfig.json` | `5e1d7358248ccaab6eaf01004ba6a4b780074e09db0386d3e8074dccbaee0f1d` |
| `fixtures/value-flow/class-init-set/README.md` | `c90919759ff988590f3dbd9b9a8f53ab9b60be166cafae2a7acc3eb136a36d9c` |
| `fixtures/value-flow/class-init-set/expected.json` | `583370203dd6f0507cd4ad159d001a3e595953d4996f335a6b8a668e212b63fc` |
| `fixtures/value-flow/class-init-set/main.ts` | `ca1a9134580c4db8e940fc117375c3c949f92f779f8db769fc56148d5fd26dbe` |
| `fixtures/value-flow/class-init-set/observations.json` | `34117aebe3f638bc5c2253dfcff24b6c074af8c1da841d18ced655ae4b888346` |
| `fixtures/value-flow/class-init-set/tsconfig.json` | `58a13ecfc8fd4aabee708a3ac617f074c0de16278bd1dfaca4337a126aede746` |

## Owner acceptance — 2026-10-29

Continuation run `run-1bfb2a89-d760-4ef0-a39c-f985918871ab` accepted candidate 2,
tree `26c1afed395e8d9176793ced8dcf8c6d870689e3`. Round 1 found stale public/agent
guidance (F1), with no blocking code/design defect; round 2 passed after that
guidance correction. Candidate 2 has passing engine format/lint and a completed
full review by the independent blocking Astra xhigh reviewer, with no remaining
findings or advice. There are no checks-only advisory revisions.

The owner verified all 36 listed hashes and this evidence file against current
files and the accepted candidate before making this acceptance note and updating
the plan/design status. Those prose updates postdate review; the hash table remains
the accepted submission snapshot. Production/tests/fixtures are unchanged. The
accepted result's wording that rereview was pending describes submission time;
the engine's round-2 record owns the subsequent passing verdict.

V3p's bounded initialization claim is accepted. Full V3, C-V0, C-N1, Capability F
and final performance/footprint obligations remain open.
