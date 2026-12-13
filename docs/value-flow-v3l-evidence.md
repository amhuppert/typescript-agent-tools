# V3l: accessor declaration read-value roots

Current status, 2026-10-29: accepted after round-2 independent blocking Astra
review and passing engine format/lint checks. The guidance correction below
resolved the first review's blocker. See owner acceptance for the final snapshot
and byte verification; the initial handoff statements remain historical evidence.

## Authority and baseline

Active `.cc/session-alignment/charter.md` and `flow-acceptance-policy.md` govern.
The frozen contract is
`.cc/run-docs/run-d675deb3-9134-458b-a596-5ecdcbe25eec.accessor-declaration-roots/v3l-handoff.md`.
Its representation freedom permits borrowing an existing solved slot with
property metadata; its no-invocation and uncertainty rules govern that choice.

All 24 V3k artifact paths were compared with accepted tree
`116886b09cefa69f75f69340de43b37ae7c270fc` before editing. Only the plan/design
owner status edits identified in the handoff differed. HEAD remains
`1d203535f29620e7c2c131ac127fafcad05e519f`; prerequisites remain uncommitted.
The initial 6,903-file hash inventory is `.cc/temp/v3l/baseline-hashes.json`.

## Implementation and behavioral proof

`Facts::properties` records every admitted definition's opaque allocation/key
identity after the existing complete key/collision decision. Both names of a
pair therefore identify the same property. The selector's accessor admission
still delegates to `ordinary_object_callable`; syntax anchors and catalog
selection retain their existing owners.

`Graph::property_root` hides data versus accessor storage. A data definition
uses its existing field. A getter uses its solved return slot with owning-field
metadata, preserving solved receiver values, effects and existing paths without
new edges or calls. A setter-only property gets an empty internal runtime root
inside the effect envelope. Missing or multiple examined getter bodies are
internal failures, not successful empty fallbacks. Metadata construction shares
`owned_site` with runtime storage. No solver or search change is needed.

The new `tests/value_flow_accessor_selection.rs` has 11 behavior tests. Expected
origins/destinations are authored from the frozen contract and ECMA-262
OrdinaryGet, whose runtime transfer was independently exercised by the V3k
pinned-emitter fixture. These inline programs are static-only. They assert:

- Paired getter/setter declarations expose getter origins and real read/consumer
  destinations, excluding unrelated setter input and descriptor callables.
- Actual setter storage feeding a getter retains setter/argument/store/load/
  return paths; aliases agree and distinct allocations stay distinct.
- Getter-only, setter-only and empty getters; unused getter `this` remains empty;
  object versus primitive returns retain receiver witness filtering.
- Exact identifier/escaped/quoted/numeric/computed keys, computed interiors,
  catalog pair deduplication, ambiguity, file narrowing and computed-name absence.
- Exported getter external entry, global external/deferred effects on empty
  roots, and built-in uncertainty at actual reads without inventing a prototype
  read at declaration selection.
- Unsupported admission/key/collision/class anchors remain located unknowns.
  The existing accessor suite retains whole-load collision failures.
- Library/project request, direct CLI and service results agree, including field
  identities, witnesses, both directions, text/JSON channels, complete/partial
  exits, getter returns, setter refusal and missing computed catalog names.

Older selection/accessor/receiver tests now express the delivered accessor
contract; their remaining staged forms, data/method roots and refusals stay
covered. Public API commentary, CLI registry/reference, COMMANDS, portable agent
block and plugin skill explain readable-value selection and separate setter
input. The source plugin manifest is 0.1.8; the generated Codex package is untouched.
The reference's changed details were regenerated from registry text using its
renderer’s prose conversion, and the registered full-reference drift test passed.

The existing oracle gained three static-only source rows: `box.item`, the paired
setter's `main.ts:7:7` anchor, and `setterOnly.item`. No runtime source,
instrumentation or observation changed. The oracle retains 11 fixtures, 93
registered allocations, 134 observed slots and 130 observed tags; it now checks
150 static cases, including 16 static-only cases. Dynamic observations remain
lower bounds and do not certify declaration selection or whole-project precision.

## Registered validation

Every Rust test invocation was scoped to one explicit file; Rust builds/tests
were serialized. The harness ran only its explicit existing file, never the
broad changed selector. All successful test rows below report zero skips.

| Check | Receipt | Result |
| --- | --- | --- |
| Initial accessor-selection RED | `vrun-e2706dd4-a22a-42a0-b1fc-38068d159954` | Expected behavior failures: expression root and missing getter origins |
| First core GREEN | `vrun-4f5cc49f-cdaa-4bac-b9b0-8f14c1966d53` | Passed |
| Final `tests/value_flow_accessor_selection.rs` | `vrun-4b63ecc1-aa39-4995-aee8-5bfc42fc534c` | Passed, 11 tests |
| `tests/value_flow_accessors.rs` | `vrun-d72bfb09-a5ec-4ed7-9884-506b8c90bfd0` | Passed |
| `tests/value_flow_selection.rs` | `vrun-35421cae-b7c0-41d4-944a-d10d55c38486` | Passed |
| `tests/value_flow_computed_selection.rs` | `vrun-1ad7c399-e15c-42ab-8906-9da906f18d4a` | Passed |
| `tests/value_flow_receivers.rs` | `vrun-323c7fa7-12ea-4872-9454-e25b2e61c946` | Passed |
| `tests/cli_registry.rs` | `vrun-5d2108a4-04b4-472d-881e-9db0bdfc3d6c` | Passed |
| `tools/value-flow-oracle.test.mjs` | `vrun-06df3169-a5e1-43f5-8b9c-16b0ce20a5f5` | 11 executed/passed, zero skips |
| Final registered format | `vrun-9a1d15d1-da6b-431e-9fdf-f5895c9497f7` | Passed |
| Registered lint (full) | `vrun-cf26b1db-d29a-4844-a5fd-922f53fc5099` | Passed |

Earlier failed reports remain durable: the first projection's extra return sink
(`vrun-afd57cd5-4d5f-4fcb-a518-180539b947a7`); a test anchor on a unary operator
rather than its literal (`vrun-1c20bc7d-b01c-4adf-b519-b5e083c27f34`); a test's
incorrect String API (`vrun-aa499084-75da-47e5-b8cc-a3261ece35e7`); stale deferred
expectations in selection (`vrun-8895fb41-6322-4802-8874-b6c2bcad64b1`) and receiver
(`vrun-8dffbff9-4d8c-4f30-84b3-d9945f0b0b84`) regressions; and initial formatting
(`vrun-33f14ca3-82dd-4627-9d78-fd2bd009b74c`). The initial RED is a behavior failure;
none of the setup/format corrections is claimed as behavioral RED evidence.

## Invariants and remaining obligations

The final preservation audit retains every initial file, changes exactly the
21 intended existing paths listed below, and adds this report and the focused
test. It verifies unchanged HEAD and an empty staged diff. Historical V3k and
acceptance-policy bytes are unchanged. `git diff --check` passes.

The V3l production diff has no Evaluator coupling, cache, lossy name conversion,
failure suppression or call registration. Hash checks confirm unchanged shared
Source/key/catalog owners, solve/search and resource-control owners. New scans
check request control and propagate failures. The engine audit identifies this
implementer and the sole configured blocking reviewer as `gpt-6-astra` xhigh;
no extra agent/reviewer, lane, commit, merge or release was created.

Per the frozen charter's non-goals, this slice does not build class accessors,
dynamic-key execution, descriptor replacement, prototype mutation, other runtime
families, precision/cache work or corpus/performance campaigns. Full V3, C-V0,
V4–V8/D, C-N1 and Capability F remain incomplete, including final performance,
settled footprint and BackendModelInfo obligations under active Alignment.

## Scoped handoff SHA-256

These hashes identify checked implementation, tests, fixture expectations,
distribution guidance and current plan/design bytes. They do not assert engine
review coverage. This evidence file is excluded from its own hash list.

| Path | SHA-256 |
| --- | --- |
| `COMMANDS.md` | `fb8c71a096cfcee0ceb14160da62a4f233565445e26b931b449807f1dac92fa3` |
| `SHARED_AGENTS_BLOCK.md` | `c791ea3d4f2c765af0c8f18823ba9aad1826ef9e3151ee8f9ed5ec40dbfbefde` |
| `docs/cli-reference.md` | `b018d2389a3f93eb8c790b240275bc9c2e6208b3b3026a946434a4c760046e2d` |
| `docs/flow-design.md` | `8851e2a4e424cccde48a0df5e312c0845c527c4b479311818a4edc7c62fa8833` |
| `docs/flow-plan.md` | `dd6f50e45be6017776c8e8d3304d0ebeef9d4d5300bd3dc902364c9a845e4d6e` |
| `docs/validation.md` | `5dd96a615dda07929588457a32a68b0afeec8cfdb0c720374650907d0d384bf5` |
| `docs/value-flow.md` | `c8b2621add0ce8842fcaa5ede937c3856d41effcd5be3b8ac5de3912b6fc2377` |
| `fixtures/value-flow/accessors/README.md` | `36d342b3c3012d9475459ef27c763061e34c675e0c0faeb7131740e655d7d33a` |
| `fixtures/value-flow/accessors/expected.json` | `314479ec89a314a04308d05280505bb0dea3e3bb30f54499b75991b5bb1d824c` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `aa51396cf0a04cfe4b441ef069a807d856ab627e1d91bfe465ecb99fd2bd8346` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `1dd4f8495a02f62a5d5afa740ec53d701537501d57f0600f26e65fa61fa02311` |
| `src/cli/registry.rs` | `acd849d097a1d2de0d0394e502f63d1ca2fbea75de316f8704f1cd3308493707` |
| `src/project/semantic/value_flow.rs` | `20b65bae07c0a00015ecf96c26b2ff88528caaf20505bf569faf1182daa07721` |
| `src/project/semantic/value_flow/facts.rs` | `27147c28998993c78ad6d373eaaed564c3938279800adf4ca37a45714b608668` |
| `src/project/semantic/value_flow/graph.rs` | `5822408df4c012962faba467f82374aeba624dd9e33b5cc6e85ee17bf29e70f6` |
| `src/value_flow.rs` | `281cbeca7b6e5fa0751afd2db19cfc49eca4a429f7e153ddfbf6c49951ed5480` |
| `tests/value_flow_accessor_selection.rs` | `e91fb5b63a094915d1601867e6b191a9dd1060de580274e60daff25996ad003b` |
| `tests/value_flow_accessors.rs` | `3a248fe19c94c8499c87287737d9d218dc1a11a0af061ecdd31d3062035e5931` |
| `tests/value_flow_computed_selection.rs` | `8af13d2c09638285f17881da5866bd0eb9cb73c6644fede749984df47dbc1122` |
| `tests/value_flow_receivers.rs` | `e6aa214c46250a8745af5574cafa008a82dab6ee88d88a9093c35ac3a06bc68b` |
| `tests/value_flow_selection.rs` | `fa2a1a97a663d480c84857d8529011329e67f28272ff0012878f9722b5680714` |
| `tools/value-flow-oracle.test.mjs` | `1c69ddca791d5994d4fac3b24dd57cdc0a5556a64f81ae76adfbc46351de13b4` |

## First engine review and guidance correction, 2026-10-29

The independent blocking Astra review of candidate 1, tree
`33fd76d6f4acc71561d684b6d57eb23ec3a1da6d`, found one ac-5 blocker:
three current guidance passages still described accessor declaration selection
as deferred. It otherwise found the implementation sound within V3l, confirmed
the validation receipts and all 22 handoff hashes, and found no authority,
semantics or astra-only violation. This was not candidate acceptance; the
original pending-review wording and hashes above describe the initial handoff.

Corrected `COMMANDS.md`, `docs/value-flow.md` and `SHARED_AGENTS_BLOCK.md` to
qualify the deferred family as **class accessors**. The computed-name guidance
now explicitly states that admitted object accessors select the property's
readable value at the same anchors. This follows the frozen handoff's Selection
contract; class accessors remain a charter non-goal. Historical evidence and
measurements were preserved. Also accepted the optional link advice: the
accessor-rules link now targets the explicit, version-independent
`own-object-accessors` anchor.

This revision changes only those three guidance files and this appended report.
It has no executable behavior, so test-first and repeated Rust/oracle validation
were unnecessary. Targeted text checks verified each corrected passage and the
link's exact destination; a scan of all five current distribution surfaces found
no matching stale accessor deferral. `git diff --check` passes. Hash comparison
confirms the other 19 handoff artifacts, including all production, tests,
fixtures, registry and plugin files, are byte-identical to reviewed candidate 1.
A complete revision inventory also verifies preservation of accumulated work,
unchanged HEAD and no staged changes. No new agent, reviewer, lane or commit was
created. Semantic/resource behavior is unchanged because no executable file
changed. The remaining Capability F obligations above remain open.

These three hashes supersede only their initial handoff entries. The corrected
guidance is checked but awaits engine re-review; no new acceptance is claimed.

| Path | SHA-256 |
| --- | --- |
| `COMMANDS.md` | `95dea9d04c1c53f576ba277afd2e79b561a2502461daaf751a5d65fbe5cb3942` |
| `SHARED_AGENTS_BLOCK.md` | `2e907334a2b61cef9722194c61e9efbf9b1fcbad6095a0531583c356a1205691` |
| `docs/value-flow.md` | `5734416e61b795794f4f37a67ac75ff43b4949c699366971a39b4a0f3bc11d88` |

## Owner acceptance, 2026-10-29

Run `run-d675deb3-9134-458b-a596-5ecdcbe25eec`, context
`accessor-declaration-roots`, accepted candidate 2 tree
`72d578bb73b91394e914f17e8f999d64bcc9bbb4` at
2026-10-29T08:34:38.678Z. Round 2 passed format and lint and independent
blocking Astra review with no remaining findings or advice. The first review's
stale guidance finding and its correction are preserved above.

All 22 latest hashes, including the three superseding guidance entries, match
both the accepted tree and current bytes. No product, test, fixture or guidance
change followed that review. This acceptance note and plan/design status updates
postdate it. The verdict covers only V3l's accessor declaration read-value
selection, not the remaining runtime families or Capability F completion.
