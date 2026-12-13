# V3k: own object getter reads and setter writes

Implemented and uncommitted above accepted V3j tree
`f458a386e0471f49cb9c6184473cdb68c233bf8e`. Active Alignment and the frozen
`v3k-handoff.md` govern. The local CLI/service parses hostile sources without
executing them; all value-flow state is request-local. Only the explicitly
authored oracle fixtures execute in disposable copies.

Current status: accepted after independent Astra review of candidate 2 and
passing engine format/lint checks. See the owner acceptance note below for the
snapshot and byte verification. The first lint failure and subsequent repair
remain historical evidence. No commit, merge or release. Full V3, C-V0,
V4–V8/D, C-N1, final performance/footprint and BackendModelInfo obligations
remain open.

## Ownership and result

- `facts.rs` shares object callable admission with getter/method return
  selection. Accessors retain their whole syntax identity and ordinary
  function receiver, parameter, default, return and nested-function facts.
  Getter arity is zero; setters have one non-rest, non-optional identifier
  parameter, excluding the erased TypeScript `this` parameter. The checker's
  separate GetSetAccessorValueParameter operation is unchanged.
- Pending property operations distinguish literal definition from runtime
  access. Exact names still come from Source's existing key owners. A
  getter/setter pair is admitted; colliding data/accessor definitions reaching
  facts are located deferred effects, without selecting a winner. Existing
  binder duplicate-member failures remain failures. This preserves Alignment's
  whole-failure invariant where it governs the handoff's staged-case wording.
- `Graph::define` owns distinct data and accessor callable storage. Descriptor
  slots join `storage_of` and existing exported-object traversal; reads never
  expose those callable slots as property data. Defining a member never calls
  a setter or registers an invocation.
- The property solver creates ordinary calls for own getter reads and setter
  writes. Getter values reach reads through `getter`; setter inputs pass
  `setter` then ordinary `argument` witnesses. Receiver edges start at the
  actual access receiver slot, preserving source and sink witnesses and the
  existing context-insensitive receiver unions. Setter result slots are
  private; assignment keeps its existing RHS identity. Getter-only writes
  create no data field; setter-only reads add no origin (implicit undefined).
- Shared `register_call` installs callee and receiver watchers and dispatches
  values already present. Initial and implicit calls use it. The latter are
  deduplicated by property operation and receiver allocation; dispatch keeps
  its existing call/function pair deduplication and request controls.
- Getter `--returns` reaches its own function return slot. Access-expression
  roots already came from Source's actual access node (dot name or closing
  `]`), so no shared syntax or checker change was necessary. Library, direct
  CLI and service agree in JSON, text, witnesses and exits. Setter returns
  remain refused; accessor declaration field roots remain deferred, including
  computed-name brackets and catalog names. Computed-key interiors retain
  expression selection.

Ousterhout application: extend the existing definition, ownership and call
operations, keeping descriptor storage and call registration complete at their
owners. A getter-only evaluator would duplicate dispatch and miss callbacks;
a general descriptor replacement/prototype engine would exceed this slice's
own-key, collision-free boundary. No new flag, output schema, service lifecycle,
checker dispatch or per-generation cache was added. Escaped containers retain
the existing broad effect envelope; this is not V5 escape refinement.

## Proof

Nine authored behavior tests in `tests/value_flow_accessors.rs` cover payload
reads, actual receivers and setter effects; assignment and discarded setter
returns; getter-only/setter-only descriptors; ordinary methods named get/set;
aliases and distinct same-key literals; default setter parameters; returned
ordinary functions and nested lexical arrows; later and recursive accesses;
unused definitions, uncalled/called exports and returned containers' accessor
reachability; escaped containers and built-in terminus uncertainty; exact keys,
invalid parameter shapes, class/super/proto boundaries, unrepresentable names,
collisions; getter returns, deferred declarations and final library/direct/service
answers. Existing receiver and heap tests now distinguish admitted own accessors
from deferred class accessors; the earlier expectations and failed receipts
remain historical evidence.

RED: `vrun-28f9460b-948d-4041-9a8f-d08a1870d416` failed on the missing complete
accessor execution behavior. Getter-return RED:
`vrun-dbada51f-b4bf-4efc-b5d7-ea77c98930b4` reached the old deferred declaration
root instead of the getter's return. First eight-test GREEN:
`vrun-ff45e7b3-e39f-4863-a9b8-70c8aa6ad5a1`; after the collision-pass refactor,
`vrun-5fa5b85d-e947-4a58-8502-d0d65a9001ab` also passed. Final nine-test proof is
listed below. The initial setup import error (`vrun-cb70b105-bf04-4c1d-b97e-57cac5c16444`)
is not RED evidence. Intermediate test-authoring corrections covered parameter
catalog exclusion, closing-bracket anchors, duplicate binding refusals and
JSON refusal channels; they did not weaken product behavior or failure handling.

The new `fixtures/value-flow/accessors` fixture has two registered payload
allocations and ten observed slots: nine payload observations and one implicit
undefined. Static expectations and runtime observations were authored before
product execution. Inclusion intentionally merges the before/after getter and
arrow reads, while the runtime observations retain execution order. The oracle
uses the pinned TypeScript 7.0.2 emitter and Node; its complete eleven-fixture
projection has 93 registered allocations, 134 slots and 147 static cases.
The first run (`vrun-e4dea7ca-8d68-4b16-ad72-8ffb4d7017c9`) failed because observation
anchors need complete source lines. Splitting the three local-binding lines
fixed instrumentation without changing any expected relationship. Final run
`vrun-2cd5bf45-d834-488a-9e89-7b8530e6a4d1` passed all 11 harness tests with
**zero skips**. All prior fixtures remain unchanged.

Registered Rust checks ran serially, each explicitly scoped to the single file
listed. Every final receipt passed with zero skips:

| Target | Final receipt |
| --- | --- |
| `tests/value_flow_accessors.rs` | `vrun-b44c383b-ec6c-4316-9063-d60ff40ab9c6` |
| `tests/value_flow_receivers.rs` | `vrun-7bc32753-28a3-4846-b551-35b7e93e0f6f` |
| `tests/value_flow_heap.rs` | `vrun-aca3de7d-492c-42f0-9693-192cc60312f7` |
| `tests/value_flow_selection.rs` | `vrun-2f1016ae-73b7-4f76-8f29-437f157d98f5` |
| `tests/value_flow_computed_selection.rs` | `vrun-b38c4886-9dce-4746-b8a6-9d8c787de072` |
| `tests/value_flow_tagged_templates.rs` | `vrun-deee5467-3fa4-4f0d-a8d7-28d351bb8145` |
| `tests/value_flow_basics.rs` | `vrun-129b177d-b7e0-4d36-b973-2fc5da1266c8` |
| `tests/value_flow_cli.rs` | `vrun-8aaa2752-636e-4045-b657-79abc003b7a3` |
| `tests/value_flow_arrays.rs` | `vrun-a60b4f05-47d0-466f-bf76-cebb277200eb` |
| `tests/value_flow_rest_parameters.rs` | `vrun-d244fa65-7788-4102-ba4c-2312a4ee894e` |
| `tests/value_flow_spread_arguments.rs` | `vrun-93b50c85-a483-48ef-bcc5-102483f548da` |
| `tests/value_flow_unknown_stores.rs` | `vrun-845d927b-72c2-402e-859e-c1b49b48e0ca` |
| `src/lib.rs` | `vrun-8fbf1129-5edc-4234-bff5-3ed91a8db09a` |
| `tests/cli_registry.rs` | `vrun-7b73edf8-5fdc-4e68-9874-4f23b33c2978` |

Receiver/heap compatibility first exposed the old all-accessors-deferred
expectations (`vrun-fd6094a3-4833-4af4-99dc-86cc1b5abb32`,
`vrun-002a3a86-e592-4d62-a0d5-b27131101403`). Their final tests retain deferred
class/container coverage and prove the newly admitted own cases. No broad suite,
corpus/performance campaign or milestone certification was run. Shared
syntax/source/checker owners were not changed, so no additional type-checker
suite was required by this slice.

## Distribution, invariants and review boundary

Current registry help, generated CLI reference, command guide, portable agent
block, plugin skill (manifest **0.1.7**), value-flow/validation guidance and
plan/design status describe V3k. The ignored `write_reference` generator ran
only to write the reference; registered `cli_registry.rs` supplies validation.
`COMMANDS.md` is maintained separately, as the generator only writes the CLI
reference. The generated Codex package remains owned by the pre-commit hook
and was not hand-edited. Documentation/config edits have no separate behavior
RED; the functional changes have the RED/GREEN evidence above.

Concrete invariant checks: the implementation diff against accepted V3j adds
no Evaluator use, lossy identity conversion, `.ok()`/`unwrap_or*` failure
suppression or semantic cache. Existing optional-map/default handling remains
unchanged. Exact keys still flow through Source and key failures other than
UnrepresentableIdentity propagate whole. The solver retains Control checks and
finite operation/receiver and call/function deduplication; recursive tests
terminate. `git diff --check` passes. No files outside the paths changed for
this slice were reset, staged or committed; accumulated work and historical
measurements were preserved. Accepted-tree comparison also observes the
pre-existing V3j owner-acceptance note and materialized historical LFS files;
these were not rewritten by this increment.

The engine alone supplies independent Astra review and format/lint checks.
Hashes below identify the implementation/test/fixture bytes validated above
and current guidance at handoff, **not reviewed or accepted bytes**. The
final oracle pass preceded the added export test and final guidance updates;
the final Rust checks cover all implementation and test bytes below. No claim extends to
accessor declaration field roots, class construction/accessors, super, dynamic
keys, descriptor replacement/collisions, prototype mutation, boxed/global/free
this, async/generators, V4–V8/D, caching or performance certification. These
remain the frozen charter's non-goals and the explicit remaining obligations.

## Initial handoff SHA-256

| Path | SHA-256 |
| --- | --- |
| `src/project/semantic/value_flow.rs` | `4b1090c6c77fab6467964b26d75bf5297a17e7a1760011590b1cc98d91ad162e` |
| `src/project/semantic/value_flow/facts.rs` | `316091126887430db7dad0870326149ad27f1c697dcbeb23225106e283240684` |
| `src/project/semantic/value_flow/graph.rs` | `667f0618f4e85eb4d3423e24c6e3ac04ded6db93b2fc9ec6f33c8bf725088e0f` |
| `src/project/semantic/value_flow/solve.rs` | `8405eba6ed4ebdbbe563ea10338d4d419d01e627f3c7323633610cc340291102` |
| `src/cli/registry.rs` | `c09de612bb6bd7c64a1345576fa7ea7bd78f0a60ed9c9546d112a96fbf7e2675` |
| `tests/value_flow_accessors.rs` | `e3602d7250f0e0460e6446af3a0976ee6c549aae80e9dd61108f88bfc9962163` |
| `tests/value_flow_receivers.rs` | `4fb42e454d638f0b0be1165c461585c5a54935219108250cd7f048168a9a2f93` |
| `tests/value_flow_heap.rs` | `598941c1586ae630f38c126bf057d92de396b8698dbb48d18d433c743c9bf90e` |
| `tools/value-flow-oracle.mjs` | `58596aad533d313fd8133ccc84c5d9f4dbb307a6f985cd5739fa0f00b58c5fd2` |
| `tools/value-flow-oracle.test.mjs` | `0d1922706ecd92200134e2249e6d3f2a904aad1166d3974ebde37df611f22653` |
| `fixtures/value-flow/accessors/README.md` | `574aa49b77a91b4aa7029b896fe8cb851e6ac37e1d53d29eec1187dbf568a132` |
| `fixtures/value-flow/accessors/expected.json` | `373521db1a5700d9051254c78fe1fffdb2729b6ff215cf507b3166e7a59d168e` |
| `fixtures/value-flow/accessors/main.ts` | `59c84e7814ed32e434159c08f1918e105e2bd267b0db2a146c4334ce498fe6fe` |
| `fixtures/value-flow/accessors/observations.json` | `6d92cb6a4d9e03af984ec0ca4c4258a5a26ac9b42bfcecd522dae73ec0e54abb` |
| `fixtures/value-flow/accessors/tsconfig.json` | `8bc945404eaf9a68780cacd508229b8cd02cb4f605be2294c7dfce6143062612` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `cffbf5eff142d6ae4b1d5b729980d0db5bd870df61cc0ec4a33e21c684c0fdcb` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `eff0d86fd66ce88701c6d2bed65979bbdee59b7dfcd9b6bb294fd1362f556440` |
| `SHARED_AGENTS_BLOCK.md` | `699f4e60e450b4562344108ae793d27d4f0e622d13e8327ce551e235df1bc89a` |
| `COMMANDS.md` | `cb32b633c64c5a05ad5573af0e4f5bac8b07b7715d17d20c2933e1d944539815` |
| `docs/cli-reference.md` | `8fcb6841a393216a9ece1bce3143df61bb03a1c6befb761495a07b6d6a021996` |
| `docs/value-flow.md` | `3f1adee04d10cc56bc749772118f40f68cafa0695b8d67848ca60c0305cc811d` |
| `docs/validation.md` | `048429374c9394b21637a36deb865869e137de42ee467d961e24f34b4ce5969c` |
| `docs/flow-design.md` | `1ec93a9d15de40f040af486aaeb0b4c7dfb1db04d1d4db76700452d4fcdf4382` |
| `docs/flow-plan.md` | `dc12ea989721ef6c70a9bd4651debcf5a8168778173e07e222f904f416c4b393` |

## Lint-blocker follow-up, 2026-10-29

The engine rejected the initial candidate for Clippy `manual_strip` at
`tests/value_flow_accessors.rs:247`: the test checked `starts_with('[')` and
then used `&name[1..]`. The test now binds `strip_prefix('[')` and passes that
suffix to the existing selector helper. Assertions and behavior are unchanged;
this mechanical test cleanup requires no new behavior RED. The supplied lint
failure remains the failed acceptance evidence. Vendored deprecation warnings
were not the blocking error and vendor files were not changed.

Validation on the corrected bytes:

| Check | Receipt | Result |
| --- | --- | --- |
| Registered `test -- tests/value_flow_accessors.rs` | `vrun-f7105a2a-e516-415c-b2c6-3ec813460eb6` | Passed, zero skips |
| Registered `format` | `vrun-e657e8ff-37b7-4c90-911d-984cb2143bcd` | Passed |
| Registered `lint` (full) | `vrun-db4a6538-e621-44b5-808d-399a90bac0de` | Passed |

Current SHA-256 for `tests/value_flow_accessors.rs`:
`6e3c80097c19892d4394338feda9ef2ef937696b0a9df55e7b006d3b9e83884b`. This supersedes only that test's initial handoff hash above.
A comparison against all 24 initial hashes confirms the other 23 files are
unchanged, including every production owner, oracle fixture, guidance file and
plugin manifest. `git diff --check` passes. Thus the cleanup changes no exact
identity, uncertainty, failure/resource policy, dispatch or cache behavior.
No additional agent/reviewer, lane, commit, merge or release was created;
accumulated work and historical measurements remain intact. Independent engine
Astra re-review is still pending. All frozen non-goals and remaining V3/C-N1/F
obligations above remain in force.

## Owner acceptance, 2026-10-29

Run `run-14eca786-a91c-48b9-bb78-d27814621e73`, context `object-accessors`,
accepted candidate 2 tree `116886b09cefa69f75f69340de43b37ae7c270fc` at
2026-10-29T07:49:30.054Z. Round 2 passed format and lint; the independent
blocking Astra reviewer passed with no findings or advisories. Round 1's
lint failure is preserved above; its reviewer did not run.

The owner checked all 24 file hashes above, applying the explicitly superseding
accessor-test hash, against both the accepted tree and current bytes: all match.
No production, test, fixture or distribution change followed review. This note
and the plan/design acceptance status are later owner documentation edits.
The earlier pending-review statements describe their historical handoff, not
the current verdict. Review acceptance covers V3k's bounded execution claim;
it does not close the remaining accessor selection or wider Capability F work.
