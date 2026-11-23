# Capability F V3i evidence: ordinary tagged-template calls

## Owner acceptance, 2026-10-29

The Astra continuation `run-a86b9511-20aa-418b-9c9b-4fe83d55c343` accepted
candidate 2 tree `b43e3c4d78d32c35fdfd5a8b0f482695ae9719e9` at
2026-10-29T05:52:20.728Z. Its second full independent review passed with no
findings or advisories, after F1's guidance correction; engine format and lint
also passed. The owner checked all nineteen latest file hashes below against
the current files and accepted snapshot. Earlier pending-review statements
describe their submission time. The unavailable Claude review is not a pass.

This acceptance note and updated current plan/design status postdate that
snapshot. Nothing was committed, merged or released; V3, C-V0, C-N1 and
Capability F remain incomplete. The owner receipt is
`.cc/temp/value-flow-v3i-astra-owner-acceptance.json`; the full audit is
`.cc/temp/cctl-artifacts/value-flow-v3i-astra-audit.json`.

V3i implements [plan task V3i](flow-plan.md#v3i-ordinary-tagged-template-calls):
a tagged template calls every ordinary function its tag may hold, with its
site's strings array as argument 1 and its substitutions, unconverted, as
arguments 2 onward; the call's value is the tag's return. It adds no flag,
selector, schema member, exit code or request control; the `--value-flow`
help gained three sentences and its deferred list names untagged templates
with substitutions.

Status, 2026-10-29: implemented and uncommitted above accepted V3h tree
`7b1bf0919ab8c57cb83cb15f4c4eab2c47c17dcd` (HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`). The working baseline was that
tree plus the owner's V3i notes in `flow-design.md`, `flow-plan.md` and the
V3h evidence. Registered RED/GREEN, focused registered checks and the oracle
passed on the original bytes below. The earlier Claude reviewer exhausted
its usage limit without a verdict, and the owner cancelled that run. Its
submitted tree `44857df01bb0bae6ad635826709d9453d4165320` is **unaccepted**.
The Astra continuation reconciled those bytes and receipts. Astra round 1
reviewed the complete V3i delta at tree
`756957ec11bd94a9646a6f4ddd7ef2597758def7` and found one blocker, F1:
spread guidance omitted the template arrays. No implementation blocker was
found. The guidance is corrected below; re-review is pending. No manual
review was added. See [continuation](#astra-continuation-and-review-handoff)
and [F1 response](#astra-round-1-f1-spread-guidance).
Nothing was committed, merged or released. The rest of V3, C-V0, V4–V8/D,
C-N1 and Capability F remain open.

## Model

ECMA-262 EvaluateCall of a tagged template evaluates the tag, then
ArgumentListEvaluation: GetTemplateObject's array, then each substitution's
value. One owner per decision:

- `value_flow/facts.rs`, the `TaggedTemplateExpression` row, lowers the
  call into the existing `Call` (callee the tag's slot, value the
  expression's slot, location the whole tagged template). Argument 1 is the
  template node's own slot, made the `template_strings` allocation
  (`Facts::allocation`, `Allocation::Array`); a second node at the same span
  is the `template_raw` allocation. `Graph::field(strings, "raw")` holds the
  raw array through a `field_store` step at the template. Each piece's slot
  becomes a `computed` origin stored in both arrays' `Graph::elements`
  through `elements_store` at the piece; a no-substitution template's one
  piece is a fresh node, because the template's slot is the array. The
  cooked store is skipped where the piece cooks to `undefined`.
  Substitutions are ordinary arguments, so `Call::positions` gives them
  `Exact(1..)`, witness `index` 2 onward. A parent-aware guard (`tagged`)
  makes the template, its head, spans and span literals add nothing of their
  own; a substitution, including a nested template, keeps its own row.
- `syntax::template_parts` owns a template's pieces and substitutions
  (TemplateStrings, SubstitutionEvaluation). The checker's
  `tagged_template_substitutions` (`getEffectiveCallArguments`) and
  `template_expression_recipe` (`checkTemplateExpression`) now route through
  it; the recipe keeps its failure for a non-`TemplateExpression` root.
- `syntax::template_cooked` ports TypeScript `createTemplateCooked`: it reads
  the parser's `templateFlags` for `CONTAINS_INVALID_ESCAPE`, the only
  `TokenFlagsIsInvalid` bit a template token carries. Nothing is rescanned or
  decoded.
- `syntax::is_tagged_template_chain` ports `checkGrammarTaggedTemplateChain`
  (TS1358: a `questionDotToken` or the optional-chain flag). JavaScript
  cannot parse such a template, so, like the rest forms TypeScript rejects
  (V3g), it is a located `unsupported_semantic_form` effect with no call.
- `solve.rs`, `graph.rs`, search, `src/value_flow.rs`, the renderer and the
  service are unchanged: dispatch, `Function::targets`, array lookup,
  terminus reads, `length`, spread iteration and escape already accept any
  `Allocation::Array` origin and any site kind.

## Proof

`tests/value_flow_tagged_templates.rs`. Expected answers come from
EvaluateCall, ArgumentListEvaluation, GetTemplateObject,
FunctionDeclarationInstantiation, TypeScript's `createTemplateCooked` and
`checkGrammarTaggedTemplateChain` (read in the pinned typescript-go 7.0.2
checkout) and Part V, written before the product ran.

| Test | Covers |
| --- | --- |
| `each_site_has_one_strings_array_holding_its_own_raw_array_whatever_runs_it` | one site run twice through `make` gives one `template_strings` origin; another site with the same text a different one; exact witnesses through `argument 1`, two returns and `initialize`; `.raw` is that site's `template_raw` (`field_store "raw"`, `field_load "raw"`); `[0]` and `.raw[0]` the one `computed` piece; `length` computed; `.raw.raw` and an absent key empty and complete; `join` and `raw.map` external reads |
| `strings_are_argument_one_and_substitutions_bind_fixed_and_rest_parameters_unchanged` | `fixed`: strings via `argument 1`, `a`/`b` via `argument 2`/`3`, the result is `b` through `return`, never the array; `--at` on the closing backtick selects that value; `rest`: substitutions are rest elements with indices 2 and 3, the binding holds its own `rest` array; `only` binds nothing past its parameter; exact sinks of `a` |
| `aliases_and_every_possible_tag_receive_the_call_and_return_their_own_results` | an alias and a reassigned binding reach both functions; each call's value is what the possible tags return (context-insensitive) |
| `spreading_strings_or_raw_passes_their_pieces_never_the_substitutions` | `take(...strings)` and `take(...strings.raw)` pass the pieces through `elements_store`, `spread`, `argument`; the substitution reaches only `value` |
| `an_invalid_escape_leaves_its_cooked_element_without_an_origin_and_keeps_its_raw_piece` | invalid `\unicode`, `\xyz`, `\1`, `\u{zz}` as the sole token, head, middle and tail, and a valid `\n`: cooked elements omit exactly the invalid pieces, raw elements hold all eleven |
| `tagged_structure_adds_no_conversion_while_untagged_templates_and_types_keep_their_rules` | complete program: substitutions arrive as objects, type arguments and a template literal type are erased, untagged `` `text` `` and a nested untagged `` `inner` `` substitution stay `literal` |
| `untagged_templates_external_tags_deferred_substitutions_and_escapes_stay_located` | exact unknown lists: an untagged template keeps its four node effects (this row also passed at RED, on the V3h behavior); a nested untagged template keeps its effects inside a tagged call; `${+a}` keeps its unary effect; external and non-function tags are external calls; a strings array returned by an uncalled export escapes |
| `a_tagged_template_in_an_optional_chain_stays_deferred_as_typescript_rejects_it` | `` keep?.`x` `` and `` o?.keep`x` `` are one located effect each, with no call; `` (o?.keep)`x` `` is an ordinary call |
| `tagged_relationships_reach_the_library_direct_cli_and_service_with_one_document_and_text` | `template_strings` (`via argument 1`), `template_raw` (`via field_store "raw"`, `via return`), sinks via `argument 2`, an invalid escape's cooked piece and both raw pieces (exit 0), an external tag (exit 1): service equals `--direct`, JSON equals `Project::value_flow`, the template location excludes the tag |
| `the_tagged_templates_fixture_answers_its_frozen_projection` | the authored fixture's 16 static rows |

RED `vrun-fa2761e9-5de2-4f04-928b-51a3f9869769`: all 9 tests then in the
file failed on the missing behavior (tagged templates were deferred, so
answers were empty and partial; the fixture test failed on its first row,
`leftValue`). GREEN `vrun-fd5dae56-6d35-4c08-9081-6029e8fad599` passed on
the first implementation. The optional-chain test was added next: RED
`vrun-be281eac-4ef4-47d7-aeac-d84cb9208dc2` (answered complete), GREEN
`vrun-abd185b0-88ca-4f13-8f73-b5126334568d`. Two additions passed when added
and were not seen failing: the closing-backtick `--at` assertion (the shared
selector already selected the call) and the invalid-escape service case
(`vrun-ba0f059b-7cb9-4163-858d-78dd6bfb08e1`). No existing boundary
assertion was weakened; no earlier test asserted tagged templates deferred.

## Runtime fixture

`fixtures/value-flow/tagged-templates` runs under `tools/value-flow-oracle.mjs`.
Its static rows were derived by hand before any run. The first oracle run
(`vrun-ffb6d375-0fda-4824-bfb2-ec3aadb24f37`) refused the fixture because the
binding `raw` appeared twice on its line; it was renamed `rawPiece` in the
source, both JSON files and the frozen lists, with no other change. The
pinned native compiler type-checks it with only TS2318. It has 5 registered
payloads, 11 observed slots and 8 tags, all satisfied by origin, plus 4
untagged kinds: `undefined` and `string` at `cooked` (the invalid site run
twice, then the valid one) and `string` at `rawPiece` and `spreadPiece`. The
template arrays are never observed; their 5 rows are static-only. The oracle
test's frozen summary moved from 8 fixtures, 83 allocations, 105 slots and
113 static cases to 9, 88, 116 and 129; other fixtures' rows are unchanged.

## Receipts (original implementation bytes)

| Check | Run | Result |
| --- | --- | --- |
| test: tagged templates, spread arguments, rest parameters, arrays, heap, basics, unknown stores, selection, computed selection, value-flow CLI, CLI registry, `src/lib.rs`, tagged calls, template expressions, template expression completion, template completion, constants, constant positions | `vrun-f15f2b2a-db6f-408d-9fdb-ef7006b1d19a` | 18 roots passed, 0 skipped |
| test: tagged templates, after the service case was added | `vrun-ba0f059b-7cb9-4163-858d-78dd6bfb08e1` | passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` | `vrun-167f3249-9ccc-449d-87e3-15edd131382c` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-82e0f0a2-892d-4f67-9b0e-c0da96468a08` | passed |
| lint (Clippy, all targets) | `vrun-b6bf4d44-0673-475f-ae64-aa5f4c07bcd0` | passed |

The 18-root run and the oracle preceded the service case, which changed only
the test file. The oracle used `target/debug/tsparse` rebuilt from the final
source. Rust checks ran one at a time. `docs/cli-reference.md` was
regenerated with `cargo test --test cli_registry -- --ignored
write_reference`; against V3h only the `--value-flow` paragraph changed.

Originally checked bytes (SHA-256, first 16 hex digits; F1 updates below):

```text
69ae619c8ae1349d src/project/semantic/value_flow/facts.rs
ef2574168be7879a src/syntax.rs
c10d607dec7f01cb src/syntax/optional.rs
30c029a9583d368b src/project/semantic/source/calls.rs
0a6c94efe5f5e3c7 src/project/semantic/source/templates.rs
bf5849cf8bf72a7e src/cli/registry.rs
5f618cd99cd262c2 docs/cli-reference.md
a6b35184c7c3e9c7 tests/value_flow_tagged_templates.rs
07473f5d87d8bbf7 fixtures/value-flow/tagged-templates/main.ts
2322507e8bd4fab5 fixtures/value-flow/tagged-templates/expected.json
c58581b3f969110c fixtures/value-flow/tagged-templates/observations.json
c3b974fb1b5c7a34 fixtures/value-flow/tagged-templates/tsconfig.json
e4bc8f40b20a9236 tools/value-flow-oracle.mjs
b838b39a9b1ac4f0 tools/value-flow-oracle.test.mjs
```

Against the V3h tree, production changed `facts.rs` +117/−1, `syntax.rs`
+49/−1, `syntax/optional.rs` +10, `source/calls.rs` +7/−18,
`source/templates.rs` +15/−15 and one help paragraph in `registry.rs`. A
scan of the added production lines found no `Evaluator`, cache or
generation state, no `.ok()`, `unwrap_or*`, `unwrap`/`expect` or lossy
conversion. Its two wildcard arms classify syntax: the guard's non-template
kinds (`None`) and `template_parts`' non-template node, which is an error.
Each missing slot, piece flag or template part is an internal error, and
resource stops propagate through the existing checks.

Guidance updated, not covered by a check: `docs/value-flow.md` (new section,
intro, title V1–V3i, oracle list), `docs/flow-design.md` and
`docs/flow-plan.md` (current V3i status),
`plugins/tsparse/skills/tsparse/SKILL.md` (new paragraph, deferred list,
slice name), `SHARED_AGENTS_BLOCK.md` (summary line, sentence, deferred
list), `COMMANDS.md` (sentence, oracle fixture list), the fixture README and
this file. The Codex package copy is regenerated at commit, so it is stale
until then. The plugin version was unchanged at the original submission;
the F1 response below updates it under `plugins/AGENTS.md`.

## Limits

- Context-insensitive, like every call: a tag called at several sites
  merges their arrays in its parameter and returns (V6 owns pairing). The
  elements are index-insensitive, and the length of either array is not
  tracked, so `strings[0]` reports every piece of every site the parameter
  may hold.
- Piece text is not modeled: a piece is a `computed` primitive at its token,
  and raw and cooked share it; an invalid escape's cooked element is
  implicit `undefined`, which has no origin.
- The arrays are frozen at runtime, but writes to them are modeled like any
  array's: an overapproximation, not a writable-descriptor claim.
- Methods and `this` (a tag such as `o.m` receives no receiver), async and
  generator tags, constructors, untagged template conversions and the other
  V3/V4 families stay deferred, as before.
- Not run: the full suite, the corpus, timing and footprint campaigns (none
  due). Only the authored fixtures were executed; no input project was.

## Astra continuation and review handoff

The interrupted run was `run-4d2907eb-c1de-44e5-8078-5c09708b653e`.
Its durable audit records candidate 1 at tree
`44857df01bb0bae6ad635826709d9453d4165320`, passed engine format/lint,
one **unavailable** blocking reviewer (weekly usage limit), and zero
acceptances. An empty findings list from that unavailable seat is not a
review verdict. The original audit and historical results are retained.

Continuation run `run-a86b9511-20aa-418b-9c9b-4fe83d55c343` uses
`gpt-6-astra` at xhigh for both implementation and independent blocking
review. Its engine checks are format and lint. The review must cover the
**complete V3i delta from accepted V3h**, not just these status edits:
the submitted tree changes 23 paths, including the owner's preceding V3i
selection notes and V3h acceptance record. At the first continuation handoff,
review was pending; the engine subsequently captured and reviewed candidate
1 as recorded below.

Reconciliation on 2026-10-29, before the continuation's documentation edits:

- All 6,889 non-ignored files matched the submitted tree, including modes
  and path inventory. Three historical corpus files are Git LFS payloads:
  their SHA-256 and size matched the tree's pointers, and their canonical
  Git blob hashes matched. No corpus content was changed or rerun.
- All fourteen checked-file SHA-256 prefixes above matched current bytes
  and the submitted tree. The accompanying reconciliation artifact records
  their full hashes. Production, tests, fixtures, CLI and agent guidance
  remain the previously checked candidate.
- Durable validation receipts confirm the initial nine-test behavior RED,
  its GREEN, the optional-chain RED/GREEN, all eighteen focused Rust roots,
  the later service assertion, the 11/11 oracle with zero skips, and
  format/lint. The first oracle's ambiguous `raw` anchor failure is retained.
  The two additions not observed failing remain disclosed above. Reading
  these receipts is not a new test run; no passed suite was rerun here.
- Before review, only this evidence file and the current status/selection text in
  `flow-design.md` and `flow-plan.md` change in the continuation. These are
  documentation changes, so no new behavior-level RED/GREEN is applicable.
  The older Opus selection remains historical; the user's Astra-only
  continuation supersedes it for remaining Capability F work.

Invariant checks: HEAD remains `1d203535f29620e7c2c131ac127fafcad05e519f`;
Alignment, acceptance policy and earlier evidence are byte-preserved.
The full V3i production diff contains no Evaluator dispatch, cache or
generation state, lossy name conversion, `.ok()`, `unwrap_or*`, `unwrap` or
`expect`. Solver, graph, search, renderer and service match V3h. Shared
template traversal and escape/optional-chain owners remain the only new
decisions; their call sites still propagate errors. The run definition
confirms both seats are Astra and has no lane or human approval gate.

The Ousterhout scope is the existing local CLI/service and request-local
analysis of hostile source data. This continuation retains the existing
Call/array owners and shared syntax projection; it adds no abstraction or
parallel solver. The optional-chain admission remains a specific review
point: TS1358 forms are deferred, while parenthesized ordinary tags remain
supported. This reconciliation is not an independent semantic review.

Audit artifacts (also recoverable through the named run/validation ids):
`.cc/temp/cctl-artifacts/value-flow-v3i-interrupted-full-audit.json`,
`.cc/temp/cctl-artifacts/value-flow-v3i-astra-definition.json`, and
`.cc/temp/value-flow-v3i-reconciliation.json`. The latter is published with
this evidence for the engine review. Remaining V3, C-V0, V4–V8/D, C-N1,
BackendModelInfo timing and final performance/footprint obligations are
unchanged; nothing was committed, merged or released.

## Astra round 1: F1 spread guidance

Astra's first completed independent review covered the full V3i delta from
V3h at candidate 1, tree `756957ec11bd94a9646a6f4ddd7ef2597758def7`.
Engine format/lint passed. The blocking verdict was **fail**, solely for
F1/ac-6: help and repeated guidance described call-spread operands as array
literals or rest arrays, excluding the supported `template_strings` and
`template_raw` arrays. The reviewer found no implementation blocker and
confirmed the TS1358 admission, existing proof and invariants. It ran no
validation commands. The durable record is
`.cc/temp/cctl-artifacts/value-flow-v3i-astra-round1-audit.json`.

F1 is addressed in the registry help, regenerated CLI reference,
`COMMANDS.md`, `SHARED_AGENTS_BLOCK.md`, the plugin skill and the spread
section of `docs/value-flow.md`: all four modeled array origins yield their
elements through the existing spread rule. The shared operation summary and
guide introduction now include spreads from modeled arrays. The plugin
manifest advances from 0.1.4 to 0.1.5 as `plugins/AGENTS.md` requires; the
generated Codex package remains untouched. No semantics, fixture, test,
selector, exit/failure behavior or request control changed. Existing
tagged-template spread proof is retained; this help/documentation correction
does not require a new behavior RED/GREEN. Re-review remains pending.

Validation: regenerated `docs/cli-reference.md` with
`cargo test --test cli_registry -- --ignored write_reference` (generator
passed), then ran registered `test` explicitly scoped to
`tests/cli_registry.rs`: `vrun-7669921e-98a6-4bb5-ba61-0b0e68c3a5d7`
passed, one root, zero skips. This checks the help/registry contract and
exact generated-reference match. `COMMANDS.md` is maintained separately;
the generator writes only the CLI reference. A source comparison confirms
that the sole registry/reference change is the spread operand list. A
whitespace-normalized scan found no stale literal/rest-only spread boundary
in the six current user-facing surfaces. No value-flow or oracle suite was
rerun for this documentation correction; engine checks and re-review follow.

F1 bytes (SHA-256, first 16 hex digits):

```text
f8465c0d8c952df1 src/cli/registry.rs
e1d5030f51f2eac2 docs/cli-reference.md
066f20129ce88529 COMMANDS.md
ce7847c25b74250f SHARED_AGENTS_BLOCK.md
ae2b872059a5d65c plugins/tsparse/skills/tsparse/SKILL.md
e919a8b0876dee17 plugins/tsparse/.claude-plugin/plugin.json
60ae0db428b1201b docs/value-flow.md
```

The first two supersede their entries in the original checked-byte table.
The other twelve original hashes still match; their recorded behavior and
oracle receipts carry forward. The new full-hash artifact,
`.cc/temp/value-flow-v3i-f1-reconciliation.json`, records the ten changed
files relative to reviewed candidate 1 (the seven above and the three
status/evidence documents), preserving the earlier reconciliation artifact.
Only registry prose changed under `src/`; semantic code, tests, fixtures,
generated Codex package, Alignment and acceptance policy are preserved.
HEAD and the Astra seat selection remain unchanged. No new scope, lane,
commit, merge or release is introduced; C-N1 and Capability F remain open.
