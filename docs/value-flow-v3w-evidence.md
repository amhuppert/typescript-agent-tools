# V3w: implicit conversion calls

Implemented above accepted V3v tree `fb3b1703e7af12b8bc5bed5888f1506d64730408`.
Accumulated uncommitted work is preserved. No commit, merge or release.
The first blocking review found three problems; corrections are described below.
Engine format/lint and the sole independent blocking rereview remain final
gates; this evidence does not claim their success or owner acceptance.

## Engineering result

One conversion request and solver operation serve untagged substitutions,
non-mutating arithmetic/bitwise/shift/relational operators, unary `+`/`-`/`~`,
conditional loose equality, admitted runtime property keys and the `in` LHS.
Each non-primitive candidate gets filtered ordinary property lookups and calls
of Symbol.toPrimitive, valueOf and toString. Receiver identity follows that
candidate, including inherited/getter hooks and late candidates. All three
calls are conservative; only toPrimitive gets an argument, one shared computed
hint per conversion site. Returns do not feed operator results or key identity.

Shared primitive classification excludes RegExp and unknowns. Known null/undefined values are retained only as gate metadata (`void` keeps
its public computed origin); empty slots continue to represent implicit undefined.
No undefined origin, inferred type, Evaluator dependency or input execution was
added. Opposite-slot arrivals enable equality gates in either direction. The
existing V1 effect envelope also supplies unknown alternatives; the solver
materializes a representative unknown receiver for ordinary external calls at
the conversion site. Partial coverage therefore does not assert that a hook
runs. Existing unresolved global reads remain external rather than becoming
newly recognized intrinsics.

Singleton string/number/symbol eligibility and dynamic widening are unchanged.
Key operand effects, getters, unknown-key storage, prototype setter writes,
opaque lookup and built-in termini remain. Unused class keys convert, while
field declaration projection constructs nothing. Compound assignment,
increment/decrement write-back, computed destructuring and other protocols
retain their staged effects.

## First-review corrections

- **ac-2:** `nullish_origins` records both literal null and the known undefined
  result of `void`. Origin identity carries this metadata through aliases and
  returns without adding an undefined origin or changing the public computed
  result. Both equality directions, late object/null/void alternatives, later
  primitive/external enabling values and evaluation of the void operand are
  covered. Direct/service tests also pin complete answers for the quiet controls.
- **ac-1/ac-3:** the shared conversion-registration owner deduplicates the same
  operand evaluation, opposite gate and location. `||=`, `&&=` and `??=` keep
  separate property load/store operations but share their key conversion and
  computed hint. Final Sources assertions require one hint, retain getter and
  setter payloads, and require two distinct hints for two physical evaluations.
- **ac-4:** removed the stale deferred-template claim from the registry and the
  public command guide. The existing reference writer was executed using a
  temporary registered test target (generator scaffolding, no new behavior),
  then that target was removed. The normal registry drift check runs unchanged.
  Primitive-only templates are also covered through library/direct/service.

Both behavior reproductions failed for the reported assertions in
`vrun-b60083c2-142f-455a-904b-f808e29ae935`; the first green run was
`vrun-2f097bc9-c002-462c-b743-9c3f9c8a43ab`. The reference writer passed in
`vrun-a017d43d-f737-4981-a421-970385d8ceea`.

## Red/green evidence

- Initial payload Sources/Sinks reproduction failed on missing dispatch, not
  setup: `vrun-3d0e44f0-7816-4752-8a8a-eec87ff0c348`.
- Expanded tests exposed an external opposite represented only by the effect
  envelope (`vrun-ccebad04-ee2b-42b7-a3e1-b4604adb25d1`) and missing conversion-site
  uncertainty (`vrun-5b5daa80-17b8-4623-9638-a0bb2fe5f9a5`). Both are covered.
- Distinct late objects exposed receiver cross-contamination:
  `vrun-d5db0d4b-e7a3-4da3-a66d-8dea7a96a6b9` reported both payload origins in
  each distinct hook. Candidate-filtered ordinary calls passed in
  `vrun-89111cd5-04e1-45d4-b55e-00313fcc7c66`; the final suite also pins one
  computed hint when candidates share a hook.

All checks below used registered commands, with Rust build/test work serialized.
TDD iterations explicitly named `tests/value_flow_conversions.rs`.

| Final check | Receipt | Result |
| --- | --- | --- |
| `test -- tests/value_flow_conversions.rs` | `vrun-0dcea25e-15ac-4f51-904c-aef0bd59c973` | 18 focused tests pass; zero skips |
| `test` with the 16 explicit roots below | `vrun-0b5b6910-b7cd-4a16-935b-83a5da932567` | All roots pass; zero skips; registry/reference drift check included |
| `harness-test -- tools/value-flow-oracle.test.mjs` | `vrun-ea918b9c-82de-4a29-84a1-d4e05086c463` | 17 executed, 17 passed, zero skips |
| `format` | `vrun-67cded23-1b40-42f0-8a90-d68044dcf3d7` | Pass |

Explicit regression roots (all under `tests/`, with `.rs`):
`value_flow_conversions`, `value_flow_dynamic_keys`, `value_flow_computed_members`,
`value_flow_computed_selection`, `value_flow_tagged_templates`, `value_flow_basics`,
`value_flow_receivers`, `value_flow_symbols`, `value_flow_instanceof`,
`value_flow_heap`, `value_flow_unknown_stores`, `value_flow_class_initializers`,
`value_flow_auto_accessors`, `value_flow_inheritance`, `value_flow_accessors`,
`cli_registry`. Legacy deferred-conversion assertions were updated to ordinary
external-call boundaries; unrelated unsupported effects remain asserted.

The focused suite includes library/direct/service JSON and text parity,
Sources/Sinks payloads, distinct bodies/receivers/hints, late alternatives,
equality gating and controls, every selected operator family, templates/tags,
primitive/symbol/RegExp/opaque cases, dynamic keys, class roots and staged forms.
The authored `fixtures/value-flow/conversions` fixture runs through the pinned
7.0.2 native emitter and Node, crediting all six observed payload tags to actual
allocation origins (`byOrigin = 6`, `byUnknown = 0`). It pins TS1166/TS2367 while
executing the emitted JavaScript, including an unused class's computed key.
Runtime observations follow actual early stopping; static all-three dispatch is
the reviewed overapproximation, not a claim about runtime order.

Guidance, plugin scope/version, registry and public references are synchronized.
No corpus/performance campaign was run. Full V3, C-V0, C-N1, Capability F and
final resource/footprint gates remain open. Existing broad effects, call/context
precision limits and deferred protocols are unchanged.

## Submission SHA-256

These are the scoped changed inputs after the final checks, excluding this
self-describing evidence file. Receipts are also saved under `.cc/temp/v3w/`.

```text
fcd144856032db445745af7be8c33f8f7a97ed426f0d9603d9c70967ed0b017d  src/project/semantic/value_flow/facts.rs
9793449d6762b0c3f01fc78668395adadb4a7145c0bd43e3c2ac107221443d7b  src/project/semantic/value_flow/graph.rs
abcb89c5f21a863efb165763d9a9ed66144f06965dc36fb25ba5d01584fc59b1  src/project/semantic/value_flow/solve.rs
41cfb8e1164b65bf9606fa9991d9e9d3aef54019d36b973e611434163ef557d3  src/cli/registry.rs
39d82a11e1ebd6e9b070512a4750e8bc2b901ebec72c7434f3e68eebf1ddf7aa  tests/value_flow_conversions.rs
46fe9d54510ead5b3d0cb27ff8f12f14f0bde1c13b18c34036321110bba8d5da  tests/value_flow_dynamic_keys.rs
beb1d8f44a4a5b9aa6aa0feebf71920ae3deaaf6e632cd52ebcbc7cb80fe042b  tests/value_flow_computed_members.rs
d7be4a0e0f332cfb57565f34711b2176641ee789f1047441793f9d36c174d49f  tests/value_flow_tagged_templates.rs
c833b78b1ec9dec16ce04d91ac68ad4fdbe1abe633f7cc6c6d682b79ef4937e7  tools/value-flow-oracle.test.mjs
5ea5d8b6305e21ce58f77c93ff790a58bf41a44fa09eaa01078c96d29f2b4c07  fixtures/value-flow/conversions/main.ts
c6ba1e6510b221d99f76dd00885cebcb96e8681217ee1e09a40ddf75b13e5f20  fixtures/value-flow/conversions/expected.json
6cf5d7e390a2c71778d4f45ca683b15bfce50dba9e408c71bba7446771b77dd9  fixtures/value-flow/conversions/observations.json
832cce1b8775765cf2643f5bbb2183e3d2f99bcfdff8d1d476c4f3f78d049ed7  fixtures/value-flow/conversions/tsconfig.json
ce3e82fafc69be6b74a5a2ea26b3355d2d418e17583ee8146169272f4095f8ca  docs/value-flow.md
dbf87d23bed2c96c80b22fa928e420c55e054eb1a602072589cef19281888e6f  SHARED_AGENTS_BLOCK.md
e1a18708efb7dd5ab36d1d577f0a66c077e256cb8258b037d867d7387c4c5c4e  plugins/tsparse/skills/tsparse/SKILL.md
955642e6d52c053a3ef83102a33813c482130247961476cd2241c03c47fc5baa  plugins/tsparse/.claude-plugin/plugin.json
6f6f9885af3afed18bc4d1149b766dbdfd07f09a460158931f4357e14ba92497  COMMANDS.md
4888c99f407340275c429d3cae7b2e88302f5d4aeaef21ef51c9e55718b48fa5  docs/cli-reference.md
a9c24f914204411e70e3443bd7470266b9351d346acd3f60b03c862c4b9fed6b  docs/flow-plan.md
8c049315f7e9fcd2ebe30032470ad7fb76f551f2677593c7d39b74b5e3ddf1d1  docs/flow-design.md
```

## Owner acceptance

V3w owner acceptance (2026-10-30 UTC): run
`run-46878b28-0252-435a-b510-4992238f345a` accepted candidate 2, tree
`489e7473f4230e545cb661cfb435d35ce5400e9a`. Engine format/lint and blocking
Astra xhigh rereview passed with no findings or advice. The owner verified all
21 scoped hashes and the evidence against that tree. The final 18 focused
tests, 16 regression roots and 17 oracle tests passed with zero skips.
Full V3/C-V0/C-N1/F and final resource gates remain open.

Hashes preserve the accepted submission snapshot; owner acceptance and next-
increment plan/design prose postdate that review.
