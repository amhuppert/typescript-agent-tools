# Capability F V3g evidence: ordinary rest-parameter arrays

V3g implements [plan task V3g](flow-plan.md#v3g-ordinary-rest-parameter-arrays):
a trailing rest parameter holds its own allocated array, and extra call
arguments flow through that array's elements. It adds no flag, selector or
schema member; the `--value-flow` help gained one sentence.

Status, 2026-10-29: implemented and uncommitted above accepted V3f tree
`e41e60b9df405e17540beecb80f928373ed7fecc` (HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`). The working baseline was
tree `0847871560cbb125cfb3ee1b75b8a6e889dff8d6`: V3f plus the owner's V3g
notes in `flow-design.md`, `flow-plan.md` and the V3f evidence. The bytes
below passed focused registered checks. Candidate 1 passed the engine's
blocking review (round 1); three of its four optional advice items were
applied and passed focused registered checks, not re-reviewed, and one was
declined. No manual review was added. Nothing was committed, merged or
released.
The rest of V3, C-V0, V4–V8/D, C-N1 and Capability F remain open.

## Model

ECMA-262 FunctionDeclarationInstantiation binds a trailing rest parameter
to a new array of the arguments after the fixed parameters, even when there
are none.

- `value_flow/facts.rs` makes the admitted parameter's own slot one
  `rest` origin per function, of kind `Allocation::Array`, located at the
  parameter, and creates its elements slot there. The binding receives
  only that origin, through a `rest` step at the parameter. No argument is
  sent to the binding.
- `value_flow/graph.rs::Function` is the one owner of where arguments go:
  `fixed` parameters by runtime position (an erased `this` has none) and the
  `rest` elements. `target(position)` serves dispatch, which keeps each
  argument's one-based call position in its `argument` step; `targets()`
  serves the uncalled-export entry (`argument`, no index) and escape
  (`escape`), whose reasons and locations are unchanged. The fields are
  private, so no consumer can read the parameters while bypassing the
  distinction.
- Admission is the rest arm of TypeScript `checkGrammarParameterList`
  (`facts.rs::valid_rest`): the rest parameter is last, with no trailing
  comma, `?` or initializer, and its name is an identifier. Rejected forms
  keep a located `unsupported_semantic_form` effect, now worded "a rest
  parameter TypeScript rejects (not last, followed by a comma, optional or
  initialized) is deferred". Their argument position stays taken by the
  parameter's own slot, as a pattern's is, so later parameters keep their
  positions, but no argument reaches the binding (review advice 1: TS emit
  erases `?`, so such a binding would hold an array at runtime, never the
  payload). Patterns keep their pattern effect. The trailing-comma question is the new shared owner
  `syntax::has_trailing_comma` (NodeList `HasTrailingComma`, recovered by
  the shared scanner because the parser publishes no list metadata);
  `Source::diagnostic_binding_trailing_comma` now delegates to it unchanged.
- `Facts::allocation` is the one step that makes an origin whose lookup is
  modeled (origin plus allocation kind), for object literals, array
  literals and rest arrays (review advice 2).
- Array storage, lookup, the terminus tables, export reachability, escape,
  `search.rs`, `src/value_flow.rs` and the CLI renderer are unchanged.

The pinned TypeScript 7.0.2 compiler, on scratch files with `--strict`,
reported TS1014 (not last), TS1013 (trailing comma), TS1047 (`?`; also
TS2370) and TS1048 (initializer). It reported nothing for a valid rest, a
rest pattern, `this` followed by a rest, or an arrow. Its emit erases `?`.
This was a throwaway probe, not a registered check.

## Proof

`tests/value_flow_rest_parameters.rs`. Expected answers come from
FunctionDeclarationInstantiation and Part V, written before the product ran:

| Test | Covers |
| --- | --- |
| `fixed_arguments_bind_their_parameters_and_extra_arguments_enter_the_rest_elements` | `split(head, ...tail)` with `split(a, b, c)` and `split(a)`: `tail[0]` gets `b`/`c` through `argument 2`/`argument 3`, then `elements_load`, never `a`. `items = tail`, and both call values, are only the `rest` origin (`rest` step, then `return`). `a`'s sinks are `head`/`first`, not the elements. `b`'s and `c`'s sinks are the elements (`owner.kind: "rest"`) and `item`. `--at tail` has the role `parameter`; its sinks are the return, `items`, `all` and `none`, never the element read |
| `calls_share_their_functions_rest_array_and_two_functions_never_share_one` | two calls share one origin, and its elements hold both payloads; a same-named `...xs` in another function is a separate origin with separate sinks |
| `declarations_expressions_and_arrows_each_allocate_their_own_rest_array` | declaration, anonymous and named function expressions, arrow |
| `an_erased_this_takes_no_argument_and_defaults_and_overloads_keep_their_contract` | after `this: unknown`, the second argument is the first extra (`argument 2`); a default plus an argument for a fixed parameter; a zero-argument call; overload implementation binding |
| `rest_arrays_flow_through_aliases_returns_reassignment_and_nested_containers` | an alias store, the binding reassigned to `[n]`, `wrap(wrap(m))` (the array is its own element: one origin for both calls), a returned array nested in another |
| `functions_held_in_or_dispatched_through_rest_arrays_use_ordinary_calls` | a callback as an extra argument, called through `handlers[0]`; a rest function called through an array element with two extras |
| `rest_arrays_keep_array_keys_length_and_built_in_reads` | `"0"` and `1.5` reach the elements; `extra` and `"01"` are named fields with `owner.kind: "rest"`; `length` is computed; `map` is a local `external_code` read; an absent key adds nothing |
| `uncalled_exports_supply_external_elements_and_keep_their_rest_array` | an exported declaration and an exported arrow: the container stays complete; `rest[0]` and the fixed parameter are partial with exactly the entry unknown and witness `argument` (no index), then `elements_load`, `initialize` |
| `escaped_functions_supply_external_elements_and_keep_their_rest_array` | a called function returned by an uncalled export: the container is complete; `args[0]` keeps its in-project payload and has the escape unknown with witness `escape`, then `elements_load`, `initialize` |
| `functions_without_rest_ignore_extras_and_unsupported_rest_forms_stay_deferred` | without a rest, an extra argument binds nothing (complete, no sink); `/* , */` after a rest is not a trailing comma (admitted); a rest pattern, a spread call, TS1014, TS1013, TS1048 and TS1047 forms, an async function and a method stay partial at their site, with no `rest` origin and no payload in the binding; a parameter after a TS1014 rest keeps argument 2 |
| `the_rest_parameters_fixture_answers_its_frozen_projection` | the authored fixture's 17 static rows |
| `rest_relationships_reach_the_library_direct_cli_and_service_with_one_document_and_text` | complete sinks and sources and a partial export: exits 0/0/0/1, service bytes equal `--direct`, JSON equals `Project::value_flow`, text `destination …:3:30 elements of rest …:3:30`, `via argument 2`, `origin …:3:30 rest`, `via rest`, the entry unknown; the elements row has no key, name or role, and its step has `index: 2` |

Each program is isolated, with no deferred effect except the one under test.

RED `vrun-625f0360-e153-43b9-901c-8672d174eac9`: 11 of 12 failed on the
missing behavior. Bindings held the payloads themselves (`one` answered `p`
and `q`, not the array), extra arguments were dropped, and the old rest
effect made every answer partial. The boundary-control test passed, as it
should. Two variants were added after RED and before GREEN, once the
trailing-comma arm was found: the TS1013 control and its `/* , */`
counterpart. GREEN `vrun-3dfd6a17-c14d-4ac6-a417-54de3f674ee2` passed on the
first implementation. For review advice 1, the no-payload and position
assertions failed first (`vrun-bed59777-48db-48db-af89-c5b4abf81612`: the
TS1014 binding listed `{tag: "a"}`) and passed after the change
(`vrun-e3c19cd2-63a2-4755-915b-a6504e0b5890`).

## Runtime fixture

`fixtures/value-flow/rest-parameters` runs under
`tools/value-flow-oracle.mjs`. Its static rows were derived by hand before
any run. It has 15 registered payloads, 16 observed slots, 17 tags (all
satisfied by origin) and 2 untagged `undefined` observations, from calls that
pass no extra. The 17 static rows include the static-only container row
`all`. The rest arrays are never observed. Cross-call and cross-index
overapproximation is stated in its README: for example, `extra` reports
`second` and `third`, while one run observes `third` and `undefined`. The
oracle test's frozen summary moved from 6 fixtures, 53 allocations, 71
slots and 78 static cases to 7, 68, 87 and 95. The rows of the other
fixtures are unchanged; the test's arrays were only extended.

## Receipts (final bytes)

| Check | Run | Result |
| --- | --- | --- |
| test: rest parameters, arrays, heap, basics, unknown stores, selection, computed selection, value-flow CLI, CLI registry, `type_parameter_names` (the trailing-comma delegate), `src/lib.rs` | `vrun-e05ab3f8-8f0c-4d4d-8bd0-83aad9a1cce2` | 11 roots passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` | `vrun-d9aca1b0-2d0e-44c9-8cf6-e50d97a80839` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-335b88d8-880f-45dd-8af9-c7d9531a5358` | passed |
| lint (Clippy, all targets) | `vrun-e9a8dc98-33a2-4233-a08c-b4ad1fa35fc1` | passed |

Reviewed candidate 1 passed the same set: tests
`vrun-19063633-9709-4516-967f-0dac886405ba`, oracle
`vrun-4873603b-fab0-4849-8697-770ae2a5a68b`, format
`vrun-7c4956ca-f2f9-44b9-9021-0da2eef1daf1`, lint
`vrun-312adc57-ac9a-441b-a27c-5685daa07211`.

Earlier passes, before candidate 1's `target`/`targets` rename and help sentence:
focused tests `vrun-3356e7e4-7cca-4626-8bc2-fe4a62280ced` and the oracle
`vrun-8fcf9664-53f9-4675-b992-f9edb481d8ba`. Rust checks ran one at a time.
`docs/cli-reference.md` was regenerated with `cargo test --test cli_registry
-- --ignored write_reference`; only the `--value-flow` paragraph changed, and
`COMMANDS.md`, which lists summaries, is unchanged.

Checked bytes (SHA-256, first 16 hex digits):

```text
b7c46ac3ad8694b1 src/project/semantic/value_flow/facts.rs
96c27f6f353f93b6 src/project/semantic/value_flow/graph.rs
efb3b3d103444f84 src/project/semantic/value_flow/solve.rs
7a7fa617e5ff499c src/syntax.rs
2f597b5c37c164f4 src/project/semantic/source/native_display.rs
ace7235acb1adaf3 src/cli/registry.rs
41a61aab29bf465b docs/cli-reference.md
94c236144ffe4a7c tests/value_flow_rest_parameters.rs
02bbc451040f9c7a fixtures/value-flow/rest-parameters/main.ts
2419980b59b5fe08 fixtures/value-flow/rest-parameters/expected.json
fe4cd1255c5300ee fixtures/value-flow/rest-parameters/observations.json
c3b974fb1b5c7a34 fixtures/value-flow/rest-parameters/tsconfig.json
5e24f35a484f0354 tools/value-flow-oracle.mjs
78c0475270f61562 tools/value-flow-oracle.test.mjs
```

Against the baseline, production changed `facts.rs` +54/−18,
`graph.rs` +30/−1, `solve.rs` +17/−10, `syntax.rs` +13, `native_display.rs`
+4/−9 and one help sentence in `registry.rs`. A scan of the added lines found
no `Evaluator`, cache or generation state, no `.ok()`, `unwrap_or*` or lossy
conversion, and no new wildcard arm. Stop and resource failures propagate
through `resource_failure`.

Guidance updated, not covered by a check:

- `docs/value-flow.md`: new section, deferred list, oracle list
- `docs/flow-design.md` and `docs/flow-plan.md`: current V3g status
- `plugins/tsparse/skills/tsparse/SKILL.md`: rest paragraph, deferred list,
  the slice name V1–V3g
- `SHARED_AGENTS_BLOCK.md`: the line-31 claim that arrays are deferred is
  corrected; elements and rest arrays are described; the summary line is
  updated
- the fixture README

The Codex package copy is regenerated at commit, so it is stale until then.
The plugin version is unchanged.

## Review (round 1)

The engine's blocking reviewer passed candidate 1 with four optional items:

| Advice | Disposition |
| --- | --- |
| 1. Rejected rest forms still send a positional argument into the binding | addressed: the fallback arm keeps the position with the parameter's own slot; RED/GREEN above |
| 2. Array-kind origin creation is duplicated | addressed: `Facts::allocation`, used by all three allocating rows |
| 3. The help sentence omits that rejected rest forms are deferred | addressed: one clause in the registry details; `docs/cli-reference.md` regenerated |
| 4. The TS1013 control and its `/* , */` counterpart were never seen failing | declined: disclosed above; seeing them fail would need a deliberate regression, and both assert the admission rule's final answer. |

The bytes after these changes were checked, not re-reviewed.

## Limits

- Context- and index-insensitive. Each function has one array, and its
  elements merge the extras of every call at every index. Call/return pairing
  stays V6 work.
- The rest origin is located at the whole parameter, annotation included
  (`...tail: object[]`).
- Still deferred: spread arguments and spread calls, rest patterns
  (object or array), iteration of rest arrays (`for … of`, `[...tail]`),
  async and generator functions, methods, constructors and accessors, the
  implicit `arguments` object, and V5 escape precision. A rest parameter in a
  method gets no rest origin; the method is already a deferred form.
- Not run: the full suite, the corpus, timing and footprint campaigns (none
  due). Only the authored fixture was executed; no input project was.

## Owner acceptance

Candidate 2 was accepted at tree
`e5a5023fe553de0e6f385ab884450c9f95fee6e8` on
2026-10-29T03:37:22.032Z. Candidate 1 passed blocking review; three
advisory changes passed checks without re-review, and one item was declined.
The owner verified all fourteen published checked-file hashes and equality
to the accepted tree. This note postdates those checks. No commit, merge or
release occurred. V3h next extends calls with array/rest spread arguments;
it does not certify full V3, C-N1 or Capability F.
