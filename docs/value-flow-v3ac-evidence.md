# V3ac: delete results and effects

Above accepted V3ab tree `5609283517ef1dc9a09bba4767a373503a140c97`.
Accumulated uncommitted work is preserved; no commit, merge or release.

Delete produces a computed origin. Its reference target creates no Get/Set,
getter/setter call, payload transfer or storage removal. Bases, computed keys,
V3w key conversion and inner/non-reference reads retain their normal effects.
The syntax operation reuses `skipOuterExpressions(All)` (including erased
instantiations), independently of assignment-reference optional restrictions
and the checker's source-diagnostic delete questions. Empty receiver boundaries
share the private-access callable/initialization entry owner. Finalization
repeats after escape propagation; it does not execute or construct declarations.

Known object/array/function/class and primitive bases retain storage candidates,
including non-configurable own names. No boolean is inferred. Optional chains
join possible branches, so possible key effects remain even where a concrete
execution short-circuits. Nonoptional nullish, binding-reference, super and
private deletes retain located boundaries. Unknown/opaque receivers use the
existing broad external escape envelope for possible Proxy deleteProperty
behavior. No new public selection, output shape, flag or exit code is added;
generated CLI references remain unchanged.

## Initial proof and receipts (superseded by review corrections below)

- Initial red `vrun-3da58094-0583-4838-9478-64351e78fc69`: final Sources result
  lacked the computed origin (0 rather than 1), not a setup failure.
- Instantiation red `vrun-8025335c-46de-48ed-95d5-3c474bd1d635`:
  `delete (box.item<any>)` incorrectly transferred the getter receiver's payload.
- Getter avoidance assertions use `this.payload`: uncalled-body collection alone
  can propagate a global assignment, which is not proof of getter invocation.
- Final focused test: `vrun-79f3205d-ee5c-4387-81fa-ed2ff6bf09c9`,
  10 tests passed, zero skips.
- Affected regression test: `vrun-601ea65b-1330-4488-a8c3-58c1c9209d46`,
  21 explicit files passed, zero skips: value-flow updates, heap, dynamic keys,
  symbols, computed members, conversions, accessors, auto-accessors, private,
  selection/computed-selection/accessor-selection, primitives, receivers,
  class initializers; compiler expression operators, assignment continuation,
  logical targets, optional reads/calls; CLI registry/reference contract.
- Explicit oracle harness: `vrun-21759de4-791a-49fc-b753-f493faf0df02`,
  23 tests passed, zero skips. Delete fixture: 4 observed payload tags,
  4 by actual origin, 0 by unknown; pinned runtime controls passed.
- Registered format: `vrun-e72e2b91-b64e-4f74-8e9a-c6d82b651d6a`, passed.
- Earlier oracle attempts corrected the fixture's V3w partial expectation,
  missing-tool negative-control count, and the TS7 always-strict premise;
  no production change followed the passing 21-file regression build.

`tests/value_flow_delete.rs` covers named/computed/symbol/dynamic keys,
parentheses/assertions/non-null/satisfies/instantiation wrappers, optional
references, comma/conditional/call operands, base/key/hook and inner-getter
transfers, target getter/setter avoidance, nullish/primitive/external bases,
super/private/binding boundaries, non-configurable built-in names, late values,
retained storage, Sources/Sinks, stable witnesses, declaration/initializer entry
and library/direct/service parity.

`fixtures/value-flow/delete` tags only the original payload. All four observed
effect slots were credited to its actual origin, never broad unknowns.
The fixture retains V3w built-in conversion uncertainty as partial; it declares
no unknown that could excuse a missing payload origin.
The explicit `tools/value-flow-oracle.test.mjs` test also compiles a small authored
fixture with pinned TypeScript 7.0.2 and observes booleans, getter/setter counts,
base/key/conversion counts, optional short circuit and null/super throws in Node.
Pinned TS7 always emits strict code (`alwaysStrict: false` is removed, TS5108).
Non-configurable array/string length deletes throw TypeError in that output;
an authored sloppy Function control in the harness returns false.
These are harness observations; product code never executes input.

## Limits and review

The graph remains flow-insensitive and the V1 effect envelope remains broad.
Object-literal super execution, RegExp runtime, ArraySetLength and V4–V8 stay
separate. Full V3/C-V0/C-N1/F and final resource/performance gates remain open.
No performance campaign was run. Engine format/lint and the sole blocking
review remain final gates; no review outcome is claimed here.

## Final scoped SHA-256

These hashes bind the latest review correction. Earlier receipts above describe
historical candidates; the current validation receipts are recorded below.
This document is bound by the engine candidate rather than a self-hash.

| File | SHA-256 |
| --- | --- |
| `src/syntax.rs` | `e330d079dfa8fa26f9a74a6bb53de48f771e382082250a56dc3d0b416af9c9a2` |
| `src/syntax/optional.rs` | `c4d720cf5384ca22fcae771451d7d9abf16ebce266efd2642e076ce3a0a7a881` |
| `src/syntax/assignment.rs` | `412fd0d34b112e419720a72676b7152535c8c672df9637b9df1075ff665e65af` |
| `src/project/semantic/value_flow/facts.rs` | `ca594c476f9c472b1fff01e23af87a69ff849d5a44ea8da3b79bdd3c6dfda695` |
| `src/project/semantic/value_flow/graph.rs` | `611f1b1ecdef9cecd0e9d89477843bf53f54b531e69c8da33da8ff6411ba1caf` |
| `src/project/semantic/value_flow/solve.rs` | `0868c80acb3c07b7bf38cb557b25871561362f86eafee5a60bd86535f54aefe0` |
| `tests/value_flow_delete.rs` | `149ea1617fa8564cc568bced66d590117fb66ae2114aa481687a944287fbce37` |
| `tools/value-flow-oracle.test.mjs` | `69fdabf9ca6fd7a673cc9478affdbef902af4182d208845d855f4b2416128ddc` |
| `fixtures/value-flow/delete/README.md` | `bec993d9b94f7c4c83be9e4028ca21f0fd0245cc8210f093f464bec732ebb1cb` |
| `fixtures/value-flow/delete/expected.json` | `0f6c86a8480dfd9ae5913372c20af9220b03a8ae4b48420b8808ad7cc6e689e1` |
| `fixtures/value-flow/delete/main.ts` | `1fbbe844dd4cb73f10b15efa5ea5ba47819cf9b1bf08f9ff15f396c6472ff660` |
| `fixtures/value-flow/delete/observations.json` | `e69930c48329771f7023116cdcb7c6e2e9605789d6ae071ec938178057ce39d4` |
| `fixtures/value-flow/delete/tsconfig.json` | `180b7ac5a303d05de45bb5be48f59e015551a27cf13423b3e8e17b116d9bd8a3` |
| `docs/flow-plan.md` | `56523f6feb335d85c7231b4cb182a4daed1afa699b544f230e6730f6e822e360` |
| `docs/flow-design.md` | `d5d5ad0e37244ed8ce44f13bc2a4010e376e65c987fff286e78a904df8564e69` |
| `docs/value-flow-v3-completion.md` | `36f1f0ce41fe39f3d22f8f054372ab80d8988a4c2aa1078fcc9bbefd969c5e24` |
| `docs/value-flow.md` | `d8cdc46680e2878119e109dbca0486f79cf071e7367c924c0bce2e3351283049` |
| `SHARED_AGENTS_BLOCK.md` | `cc6eee47901d3b2007445066fce75db289e4e62bbe047e9249de6db3494a05a3` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `c5daaa46026392de7d15e611ee6b24bdec032171b05be4df3a8c1f9ee40265c7` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `198b0cffcbbe970b15d2a10128c3c645ece312bc54040703d0dfc4f57f8832cd` |

## Acceptance lint correction

The acceptance check found `clippy::items_after_test_module`: `runtime_entry`
followed the facts test module. Moved the unchanged helper before `#[cfg(test)]`.
At that lint-only correction, reversing the relocation reproduced the prior facts SHA-256
`720b402a2985f67b4e4de9dd8bb02c7bf61236e068257dc7936063813ed7ecbf` exactly.
That correction changed no behavior or test expectation; test-first was skipped for the
mechanical move. Vendored dependency deprecation warnings were not the failure.
Registered format `vrun-1df8991e-4149-4d82-8d1f-9d2e9b2c9350` passed.
Registered full lint `vrun-493f352c-4e58-46fe-b712-6411c0ded854` passed
(`lint: ok`). The corrected candidate is resubmitted for blocking review;
no review outcome is claimed.

## Optional-chain and positive-effect review corrections (prior candidate)

The new final-result reproduction failed in registered test
`vrun-6ff4f182-1571-457c-a5f8-15fce6830f4f`: `delete obj?.p.q` with `p: null`
reported complete instead of retaining its located nullish boundary.
`IsOptionalChainRoot` now distinguishes an access's own guard from membership;
`optional_chain_guards` retains the receivers of earlier guards within the same
chain. Nullish root loads/calls short-circuit without Get/EvaluateCall; an unguarded deletion
continuation keeps its boundary when all prior guards may continue. Parentheses
end a chain, and NonNull chain nodes preserve it. Empty slots still require the
existing entry owner; late candidates and the broad effect envelope remain
conservative. Named/computed continuations, erased wrappers, implicit undefined,
multiple guards and genuine short circuits have final-result tests and
library/direct/service parity. Pinned runtime controls test the same distinction.

Positive getter cases now transfer `this.payload`; call/base/key cases transfer
an actual parameter. Each operand case has only its relevant producer. Tests
assert getter or invocation/argument witnesses and a paired omitted-evaluation
control with no payload relationship. The oracle's inner getter also requires
its actual receiver; its omitted-read variant must fail both native origin
projection and runtime observation checks. No unknown can excuse the payload.
Current validation receipts follow.

The optional-call-base control also reproduced a false effect/boundary before
its fix (`vrun-3bd4a923-f8b2-429e-a98f-921ec1647d5c`). Guarded nullish
callees now skip dispatch; a non-null callable returning null/undefined still
leaves an unguarded continuation with a located boundary. The oracle omission
control proved absent native origins as well as absent runtime payloads; its
first harness assertion used `runtime` instead of the runner's actual `coverage`
category, corrected without weakening the required native origin failure.

- Final focused correction: `vrun-88e20f60-ab47-4a3b-9624-b59a13be4be6`,
  12 tests passed, zero skips.
- Final affected regressions: `vrun-5a94ad0e-3850-4750-b5b1-b1a4cdf7de21`,
  22 explicit files passed, zero skips (the original 21-file set above plus
  `tests/type_optional_joins.rs`).
- Final oracle: `vrun-1336a1c8-dd7c-453b-9edc-ef2e29281768`, 23 tests
  passed with zero skips. The positive fixture credits all 4 observations to
  actual origins (0 by unknown); the omitted getter loses the required native
  origin and runtime payload. Pinned optional-chain/call controls passed.
- Final format: `vrun-52f22bb0-ea0c-4ce0-b549-065128f20af0`, passed.
- Final full lint: `vrun-6d027993-d73d-4936-89b9-3e2711a56b96`, passed
  (`lint: ok`). Blocking engine re-review remains pending.

## Intermediate-read review correction

Red `vrun-5c26f42b-0dcf-427d-b75c-8a2b988d5e99` reproduced a complete
final result for `obj = {}; delete obj?.p.q?.r`, missing the required `.q`
boundary. Required authored reads now join deletion references in one nullish
finalizer; each carries its own entry and earlier guards from the existing
syntax owners. A later guard cannot suppress an earlier read. Runtime-key
receiver finalization reuses the same entry/guard decision: the expanded test
first exposed a false boundary for `delete obj?.p?.[key].r`
(`vrun-b6ce570d-8781-4950-986f-fa2eda65df30`). Key conversion and conservative
key effects keep their existing owner.

Final-result coverage separates named, literal-key and variable-key reads,
missing/null/void bases, erased wrappers, and valid short circuits. Both cases
have library/direct/service parity; uncalled function and unused class roots
retain entry ownership. The pinned TypeScript 7.0.2 runtime cases observe the
throwing/short-circuit distinction without product execution or boolean inference.
The first 13-case green was `vrun-7ea3d93d-feb0-40a5-96a3-f18e535f670d`;
the added entry proof passed all 14 tests in
`vrun-74eee96a-764f-41b8-8799-a97e4c939682` (zero skips).
Final scoped receipts follow; previous-candidate receipts above are historical.

- Final focused plus affected regressions: `vrun-dcca860d-2bc5-47c7-bbfe-6dad1142f6ce`,
  23 explicit files passed, zero skips: the 14-test delete file and the prior
  22-file affected set (assignment/update, key/conversion, accessor/private,
  selection/initialization, optional compiler consumers and CLI registry).
- Final explicit oracle: `vrun-6641915f-c07d-4ab9-98a6-4731a892e87b`,
  23 executed/passed, zero skips, including the added pinned intermediate-read
  and variable-key short-circuit observations and existing payload omission controls.
- Final format: `vrun-b25a4667-b633-49db-9afc-3183606fbbee`, passed.
- Final full lint: `vrun-dd7613ec-814d-4664-92dc-b8ee0dc6a464`, passed
  (`lint: ok`). All 20 scoped hashes and 13 frozen validation inputs match.

This candidate is ready for the sole blocking engine re-review; no outcome is
claimed. Full V3/C-V0/C-N1/F and final resource gates remain open. No performance
campaign, commit, merge or release occurred.

## Owner acceptance

V3ac owner acceptance (2026-10-30 UTC): run
`run-2b6459f4-045e-415f-8751-edb1d7793d0e` accepted candidate 4, tree
`695c1ed1793ba155a42cbc1e89c734733ae2e8a0`. Engine format/lint and final blocking Astra xhigh
review passed without findings or advice. The owner verified all 20 scoped
hashes and the evidence against that tree. Fourteen focused tests, 22 affected
regression files and 23 oracle tests passed with zero skips. Required
intermediate-read boundaries and valid optional short circuits are covered.
Full V3/C-V0/C-N1/F and final resource gates remain open.

Hashes preserve the accepted submission snapshot; later owner status and
next-increment plan prose postdate that review.
