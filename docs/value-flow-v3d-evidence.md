# Capability F V3d evidence: computed member declaration anchors

V3d is the bounded selection slice of
[plan task V3](flow-plan.md#v3d-computed-object-member-declaration-anchors).
`--at` on either bracket of a computed property name now selects its member
declaration; an object-literal data member with a literal key answers the
field V3b already solves, through the library, the direct CLI and the
service. Positions inside the brackets keep their expression question. It
adds no transfer rule, schema member, flag, catalog entry or Q4 question.

Status, 2026-10-28: **passed blocking review round 1; all five optional advice
items applied and validated, not re-reviewed.** Uncommitted above V3c's accepted tree
`d82fab265b83610cfd058ceab512eec378bdf127` (HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`). Nothing was committed, merged or
released. The rest of V3, C-V0, V4–V8 and D remain open, as do C-N1 and
Capability F.

## Scope delivered

| Selection | Root | Owner of the decision |
| --- | --- | --- |
| `[` or `]` of a literal-key data member: string, template without substitutions, numeric (`0x10`, `1.50`, `1e21`), signed (`-1`, `+2`, `-0`) | the literal's own field under the runtime key (`"16"`, `"1.5"`, `"1e+21"`, `"-1"`, `"2"`, `"0"`) | `Source::select`: new `ComputedName` role; key and field from `Facts::members` (`runtime_property_key_syntax`) |
| `{k: p, ["k"]: q}` | one field, the same as direct `k` and `--name dup.k` | `Graph::field` |
| `[` or `]` of a dynamic key (`[k]`, ``[`i${k}`]``, `[("k")]`, `[1n]`), `["\uD800"]`, `["__proto__"]`, method, accessor, class member, pattern member (assignment or binding) | located deferred selection, `partial`, root `expression` | facts record no field; `value_flow.rs` defers non-data members |
| inside the brackets (literal, binding, nested `o["k"]`'s `]`, `f()`'s `)`) | unchanged expression selection | Q4's expression question |
| interior trivia or comment, neighboring `{` and `:` | unchanged: not found | `Source::select` |
| type member's bracket; `--returns` on a computed data member | unchanged `UnsupportedTarget` refusals | erasure owner; `Returns` |
| `--name` of a computed member; `--type` at a bracket | unchanged: not found (no catalog entry; Q4 returns before its checking prelude) | catalog; `selection.rs::at` |

Mechanism: `Source::select` returns `ComputedName { name, declaration }` only
when the offset is the name's first byte or its last (`terminal`) byte; a
loaded project has no recovered tree, so these are its brackets. The facts
already key a computed member's field by the whole name span, so
`value_flow.rs` reuses `Slot::Field` for a `PropertyAssignment` owner and
`Slot::Deferred` otherwise. Q4 maps the role to `None` before
`enclosing_calls`, preserving its original absence.

## Proof

Expectations in `tests/value_flow_computed_selection.rs` were written before
the implementation from ECMA-262 PropertyDefinitionEvaluation (computed
member: own data property under ToPropertyKey), `[[Set]]`/`[[Get]]` through
aliases, and Node 24 key checks
(`Object.keys({[-0]:1,[+2]:1,[1e21]:1,[1n]:1,["__proto__"]:1})`); the
programs are static-only.

| Test | Covers |
| --- | --- |
| `either_bracket_selects_the_field_with_alias_stores_and_reads` | handoff example, both brackets, both directions: sources `a` and alias-stored `b`; sinks the read, not `other = a` |
| `each_admitted_key_class_selects_the_field_its_runtime_key_names` | 8 key classes × both brackets, each with a differently spelled alias store |
| `same_keys_share_a_field_and_distinct_allocations_keep_their_own` | direct/computed duplicate: `--name`, `k`, `[`, `]` equal; same key in two literals stays two fields |
| `a_computed_built_in_key_adds_no_terminus_to_its_own_field` | `["toString"]` field complete at both brackets, both directions |
| `only_the_brackets_themselves_select_the_member` | interior space and comment, `{`, `:` not found; brackets across trivia; nested `]` and inner `)` keep expressions; outer brackets deferred |
| `unsupported_computed_members_stay_located_deferred_selections` | 13 forms × both brackets × both directions: partial, no results, the selection's own unknown |
| `type_members_and_data_member_returns_stay_refused` | interface, type literal, annotation; `--returns` on `{["run"]: () => 1}` |
| `computed_names_stay_absent_from_the_catalog_and_from_q4_brackets` | `--name` not found; Q4 not found at both brackets; Q4 inner literal stays an expression `"item"` |
| `computed_roots_reach_both_cli_paths_with_field_identity_and_unchanged_exits` | service = `--direct` bytes; JSON = library at both brackets; text header and `via` lines; partial (field under a dynamic-key effect, and the deferred root) exit 1 on stdout; refused and not-found exit 1, JSON outcome |

RED `vrun-f5d8f48c-12b3-4eab-b73b-6c01c921ce49`: 8 of 9 failed because each
bracket answered `not_found`; the catalog/Q4 control passed, as an existing
boundary. GREEN `vrun-f531146b-a7c5-49a9-beaf-ac6443000a8a`, after two
test-authoring slips were fixed: two fixtures put a dynamic key beside a
field expected `complete`, which V1's effect envelope makes partial. A
recovered missing-`]` variant was dropped (and its production guard removed)
because a project with syntax errors does not load
(`vrun-ff7437f9-a23f-4964-aeec-e4ccf179493a`).

The V3c row helpers moved unchanged to `tests/support/value_flow_rows.rs`;
`tests/value_flow_selection.rs` imports them, with no assertion changed.

## Receipts (2026-10-28)

Reviewed candidate (round 1):

| Check | Run | Result |
| --- | --- | --- |
| test: computed selection, V3c selection, basics, heap, value-flow CLI, CLI registry, and Q4/shared-selector targets `type_query`, `type_object_literals`, `contextual_jsx_gaps`, `type_alias_selection`, `type_parameter_selection`, `type_constructor_selection`, `reference_selection` | `vrun-eff60d59-99a4-4996-bd84-67259550b195` | 13 files passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` | `vrun-95510954-015c-42aa-ae83-c6d4e688003b` | 11 total, 11 executed, 11 passed, 0 skipped (binary stamp not in the run summary) |
| format | `vrun-ce65279a-8c13-4161-94bc-b2a9931637d9` | passed |
| lint (Clippy, all targets) | `vrun-1957876b-a9c5-43ab-b74d-10dcc393247f` | passed |

Advice changes (final bytes):

| Check | Run | Result |
| --- | --- | --- |
| test: the same 13 files | `vrun-f9f504c6-ed21-42e0-a3a7-ddc0213cc629` | 13 files passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` | `vrun-727824cd-614a-46a8-bfce-8651a0942a6e` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-f7dbefe0-fc43-468a-bb94-e2ff23015764` | passed |
| lint (Clippy, all targets) | `vrun-54e44d2b-65b3-418d-9431-22527642d7d0` | passed |

`docs/cli-reference.md` was regenerated with `cargo test --test cli_registry
-- --ignored write_reference`. No full suite, corpus or timing run: none is
due for selection-only work (handoff, *Focused proof and delivery*).

Checked bytes after the advice changes (SHA-256, first 16 hex digits):

```text
7b139aa4a16852f1 src/project/semantic/source.rs
bd843a20fc40675c src/project/semantic/selection.rs
401ccb4f6d67d529 src/project/semantic/value_flow.rs
78a2c722ac90bbb9 src/project/semantic/value_flow/facts.rs
7caa957e9d475f2f src/cli/registry.rs
6162e4121d99cbb5 tests/value_flow_computed_selection.rs
6728bb8f233029eb tests/value_flow_selection.rs
855ac7d12e5e4500 tests/support/value_flow_rows.rs
e62514c4a5b06616 docs/cli-reference.md
```

Against the V3c tree, production changes are 38 added lines in
`source.rs`, `selection.rs`, `value_flow.rs`, `facts.rs` (comment) and
`registry.rs` (details text); `src/cli/value_flow.rs` is unchanged.
Invariant scan of those lines: no `Evaluator`, cache or generation state, no
`.ok()`, `unwrap_or*` or lossy conversion. The one wildcard arm classifies a
syntax kind (`_ => Slot::Deferred`), not a failure; errors propagate with
`?`. Q4 returns `Ok(None)` for the role both before its prelude and in its
main match, so it has no panic path.

Guidance updated, not covered by a check: `docs/value-flow.md`,
`docs/flow-design.md`, `docs/flow-plan.md`,
`plugins/tsparse/skills/tsparse/SKILL.md`, `SHARED_AGENTS_BLOCK.md`,
`COMMANDS.md` and this file. The Codex package copy is regenerated by the
pre-commit hook; no commit was made, so it is stale until then. Plugin version
unchanged (no release).

## Limits and remaining obligations

- Not re-reviewed: the advice changes below passed checks only.
- Per handoff, the facts owner's admission is reused, not corrected:
  `[1n]` (runtime key `"1"`) is dynamic under TypeScript's `isDynamicName`,
  and `["__proto__"]` (an own data property at runtime) is deferred with
  every `__proto__` member. Both stay located deferred selections.
- Computed roots are static-only: the dynamic oracle observes bindings, not
  fields, and ran only as a regression check.
- The remaining V3 transfer inventory (methods, accessors, classes,
  prototypes, dynamic keys), C-V0, V4–V8 and D, the final performance,
  footprint and BackendModelInfo obligations, C-N1 and Capability F remain
  open.

## Review advice (round 1)

| Advice | Disposition |
| --- | --- |
| 1. Help implies a literal BigInt key selects a field | addressed: registry details (and regenerated reference) say "string or number literal" and name BigInt `[1n]` as dynamic; skill, shared block and `COMMANDS.md` name it too |
| 2. Stale V3c computed-name test comment | addressed: it now points to the V3d bracket tests |
| 3. Grammar slip in the flow-design status note | addressed: "V3d now selects them at their brackets" |
| 4. Q4 `unreachable!` depends on a distant early return | addressed: the arm returns `Ok(None)`; the early return stays so the prelude is still not acquired |
| 5. Built-in-key test selects only `]` | addressed: both brackets, both directions |

## Owner acceptance

The run accepted candidate 2 at tree
`f7070df0f3e180bf82988868b5592cdb6b8fbc8b` on
2026-10-29T00:18:50.961Z, above unchanged HEAD `1d203535f29620e7c2c131ac127fafcad05e519f`.
Candidate 1 passed blocking review; candidate 2 passed checks after the five
advice changes and had no new review. The owner verified the current ten
production/test prerequisite files against that accepted tree. These acceptance
notes postdate the reviewed and checked bytes. No commit, merge or release occurred.
