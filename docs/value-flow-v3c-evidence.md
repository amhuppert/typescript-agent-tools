# Capability F V3c evidence: direct object-member declaration roots

V3c is the bounded selection slice of
[plan task V3](flow-plan.md#v3c-direct-object-member-declaration-roots). A
direct object-literal data-member declaration now selects the field V3b
already solves, Part V's `(origin, key)` slot, through the library, the direct
CLI and the service. It adds no transfer rule, schema member, catalog entry or
selector syntax.

Status, 2026-10-28: **passed blocking review round 1; advice changes
validated, not re-reviewed.** Implemented and uncommitted above
`1d203535f29620e7c2c131ac127fafcad05e519f`, on accepted V3b (tree
`1554f7a82204bd0a697553cf41fddb085d97a05f`). Round 1 passed with five
optional advice items; four were applied ([advice](#review-advice-round-1))
and the focused registered checks below passed on the resulting bytes, which
no reviewer has seen. Nothing was committed, merged or released. Computed declaration roots, the rest of
V3, C-V0, V4–V8 and D remain open, as do C-N1 and Capability F.

Owner acceptance record: run `run-1d437760-1bef-4c8d-a49e-78e124b192e5`,
context `member-declaration-roots`, accepted candidate 2 at
`2026-10-28T23:40:02.953Z`, tree
`d82fab265b83610cfd058ceab512eec378bdf127`. The full audit is
`.cc/temp/cctl-artifacts/value-flow-v3c-audit.json`; the review and acceptance
extract is `.cc/temp/value-flow-v3c-owner-acceptance.json`. The owner checked
that the current root, facts, Source and Q4 selection files match that tree.
This status note postdates acceptance and extends no validation claim.

## Scope delivered

| Selection | Root | Owner of the decision |
| --- | --- | --- |
| `--at` a direct member name: identifier (escaped too), quoted, numeric (`item`, `a`, `"key"`, `1.50`, `0x10`) | the literal's own field under the runtime key (`"a"`, `"1.5"`, `"16"`) | `Source::select` (`property_value_selection`), runtime key from `runtime_property_key_syntax` |
| `--at` a shorthand name (`v` in `{v}`, `x` in `{x}`) | that literal's field, not the binding the token also reads | `Source::select`: new `ShorthandProperty` role |
| `--name` a member the catalog lists (`box.item`, `o.16`) | as `--at`; catalog ambiguity, deduplication and FILE narrowing unchanged | `Project::declaration_name_sites` |
| duplicate own keys of one literal | one field, one candidate (one binder symbol) | `Graph::field` |
| member defining no field: `__proto__` (identifier, quoted, shorthand), bigint name, a name with no exact spelling, a destructuring pattern's member | located deferred selection, `partial`, root `expression` | facts record no association |
| method, accessor, class field | unchanged located deferred selection | `SelectedSyntax::Member` |
| computed name `[k]`, `["k"]` | unchanged expression selection | Q4's expression question |
| type member, `--returns` on a data member (also one holding a function) | unchanged `UnsupportedTarget` refusals | unchanged |

Mechanism: `Facts::properties` records, for each literal member whose key is
spelled exactly, the field `Graph::field(literal, key)` it defines, keyed by
the member's name token. A literal's slot is its own allocation origin, so
this is the node the solver addresses for that member's store and for every
alias store and read; the root is that field itself, so it stays inside the
effect envelope as every runtime slot does. The selection owner
(`value_flow.rs`) replaces its `deferred` flag with a `Slot` (value, field,
deferred) and roots a field selection at that node, or at the existing
located deferred unknown when the member defines none. Q4 maps the new
shorthand role to its unchanged pending failure. The text header names a
field root as results do: `value-flow sources of field "item" of
object_literal app.ts:3:13 (app.ts:3:13): …`.

## Proof

Expectations in `tests/value_flow_selection.rs` were derived before any
product run from ECMA-262 PropertyDefinitionEvaluation, `[[Set]]`/`[[Get]]`
through aliases and ToPropertyKey; the programs are static-only (the oracle
does not execute them).

| Test | Covers |
| --- | --- |
| `a_member_declaration_selects_its_field_with_alias_stores_and_reads` | the handoff example, `--at` and `--name`, both directions: sources `a` and the alias-stored `b`; sinks the read, not `other = a` |
| `a_shorthand_selects_its_own_field_and_its_lexical_uses_select_the_binding` | two `{x}` literals stay distinct; lexical `x` still selects the binding; `--name one.x` is not found (no catalog entry); Q4's pending answer at the shorthand is unchanged |
| `exact_member_names_select_the_field_their_runtime_key_names` | escaped identifier, quoted, quoted escape, decimal and hex names, each with a differently spelled alias store; escaped shorthand |
| `duplicate_keys_share_a_field_and_distinct_owners_keep_the_catalog_contract` | `{k: p, "k": q}` one field by `--name` and both positions; mixed shorthand and quoted `{k, "k": q}` one field at both positions and by `--name` (the quoted entry); same-key siblings; ambiguity (2 and 3 candidates); FILE narrowing |
| `computed_member_names_keep_their_expression_selection` | `["lit"]` and `[k]` keep expression/lexical roots; the dynamic key stays an effect |
| `a_built_in_member_spelling_adds_no_terminus_to_its_own_field` | `{toString: v}` field root is complete; the read stays `partial` (V3b) |
| `type_members_and_data_member_returns_stay_refused` | interface, type literal and annotation members; `--returns` on `{run: () => 1}`, shorthand `{f}`, `--name o.run` |
| `unsupported_member_forms_stay_located_deferred_selections` | 11 forms, both directions: partial, no results, the selection's own unknown |
| `member_roots_reach_both_cli_paths_with_field_identity_and_unchanged_exits` | service = `--direct` bytes; JSON equals the library for outcome/root/results/coverage; text header; complete 0, partial 1 (stdout), refused 1 (stderr; JSON `error`), ambiguous 1 |

RED: `vrun-d9b13186-653c-4a56-b17c-fd35486697c5`, 8 of 9 tests failed on the
member roots being `expression` with the deferred unknown (the refusal test
passed: an existing boundary). Two test-authoring slips in that run were
corrected before implementation: a `"lit"` expression root reports its own
kind `literal`, and the `get g`/`set s` contexts matched the keyword's letter.
GREEN: `vrun-b75a7b25-411e-4540-8c84-e6ee772f9c6b`. The escaped-shorthand and
`{__proto__}` shorthand rows were added after GREEN and passed on first run.

Migrated, because V3c supersedes their deferred-root expectation:
`tests/value_flow_heap.rs` `object_member_declaration_roots_stay_a_located_deferred_selection`
became `object_member_declaration_roots_select_their_field` (complete, root
`field` "item", the stored literal); `tests/value_flow_basics.rs`
`deferred_member_roots_and_type_alias_imports_cannot_look_complete` now
selects a method member, which is still deferred.

## Receipts (2026-10-28)

Reviewed candidate (round 1):

| Check | Run | Result |
| --- | --- | --- |
| test: selection, basics, heap, value-flow CLI, CLI registry, and Q4/shared-selector targets `type_query`, `type_object_literals`, `contextual_jsx_gaps`, `type_alias_selection`, `type_parameter_selection`, `type_constructor_selection`, `reference_selection` | `vrun-0febf520-bfb1-48cc-a8e9-29e2b3308b35` (23:18Z) | 12 files passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs`, binary `tsparse 0.1.0 (build 18e2d44dc42bae30-bbd7)` | `vrun-78a6cdfa-593c-40b2-9df6-0ece9edc9aa4` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-e9a2e184-aaa2-4ca6-b857-8d72a637a50c` | passed |
| lint (Clippy, all targets) | `vrun-261b5884-6501-4a08-814d-401d107278b1` | passed |

Advice changes (final bytes; `source.rs` and `selection.rs` are unchanged
since the Q4 targets above, so those were not rerun):

| Check | Run | Result |
| --- | --- | --- |
| test: selection, basics, heap, value-flow CLI, CLI registry | `vrun-ddde91a8-f0ea-418c-927e-043667831bd5` | 5 files passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs`, binary `tsparse 0.1.0 (build 18e2d591036aaa58-16712)` built from the final `src` bytes | `vrun-23585725-c865-4f55-8a92-917bc53cb652` (23:38Z) | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-3347dbf0-b622-4ac4-9305-4754c2c870d9` | passed |
| lint (Clippy, all targets) | `vrun-9a7bfac5-05b8-4542-84c3-159e386d5d2a` | passed |

`docs/cli-reference.md` was regenerated with `cargo test --test cli_registry
-- --ignored write_reference`; against the V3b tree only the value-flow
details line differs. No full Rust suite, corpus or performance run: none is
due for a selection-only change (handoff, *Evidence proportional to
selection*).

Checked bytes (SHA-256, first 16 hex digits):

```text
357c68436b23387e src/project/semantic/value_flow.rs
e4a4587c2a61cce6 src/project/semantic/value_flow/facts.rs
bd5f807f13614515 src/project/semantic/source.rs
df5a6701d46d53b2 src/project/semantic/selection.rs
64e339523996a7e2 src/cli/value_flow.rs
bd2e7ee67722c6f5 src/cli/registry.rs
4688f24fdffa91c0 tests/value_flow_selection.rs
b9151e8e90820b2b tests/value_flow_heap.rs
9f9346894771e589 tests/value_flow_basics.rs
0c1d37b8cdc68e23 docs/cli-reference.md
```

Guidance updated, not covered by a check: `docs/value-flow.md`,
`docs/constructs.md` (stale Part V sentence), `docs/flow-design.md`,
`docs/flow-plan.md`, `plugins/tsparse/skills/tsparse/SKILL.md`,
`SHARED_AGENTS_BLOCK.md`, `COMMANDS.md` and this file. The plugin version is
unchanged (no release).

Invariant checks on the added production lines (102, against the V3b tree):
no `Evaluator`, cache or generation state; no `.ok()`, lossy conversion or
wildcard arm. The only `unwrap_or_default` calls render an absent optional
name or owner in the CLI text, moved verbatim from the existing result line.

## Limits and remaining obligations

- Not re-reviewed: the advice changes below passed checks only.
- Computed declaration roots (`[k]: v`, `["k"]: v` as a declaration),
  methods/accessors, class fields and the rest of the V3 transfer inventory
  remain open, as do C-V0, V4–V8 and D, the final performance, footprint and
  BackendModelInfo obligations, C-N1 and Capability F.
- A `{__proto__}` shorthand defines an own data property in ECMA-262; the
  facts owner still defers every `__proto__` member, so its selection stays
  deferred.
- Member roots are static-only: the dynamic oracle observes bindings, not
  fields, and was rerun only as a regression check.

## Review advice (round 1)

| Advice | Disposition |
| --- | --- |
| 1. Evidence misdescribed the duplicate fixture; mixed shorthand/quoted duplicate untested | addressed: wording fixed; `{k, "k": q}` selected at both positions and by `--name mixed.k` gives one field (passed on first run) |
| 2. Say shorthand has no catalog entry | addressed: skill, shared block, `COMMANDS.md`, `docs/value-flow.md`; `--name one.x` asserted not found |
| 3. `Facts::members` comment omits literal computed names | addressed: the comment says they are recorded at the computed name's span, unread by any selection yet |
| 4. Latent lexical fallback for a shorthand reaching the `Declaration` arm or `bound` | addressed: a shorthand declaration selects `Slot::Field` and `bound` accepts `ShorthandProperty`; both are unreachable today, so no behavior test can pin them |
| 5. Header repeats the owner location | declined: every root header keeps one `(FILE:LINE:COLUMN)` slot for the root's location, which for a field is its owner's, matching field result lines; showing the member position would need a new result member, outside V3c's unchanged schema |
