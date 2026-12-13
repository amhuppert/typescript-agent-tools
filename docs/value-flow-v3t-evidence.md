# V3t: computed public member definitions

Implementation above accepted V3s tree `e0f8cc6e122cd42dedd0531d78653af9fb05ac47`.
No commit, merge or release. Independent blocking review belongs to the run
engine and is not claimed passed. Full V3, C-V0, C-N1, Capability F and final
performance/footprint gates remain open.

The existing Source/numeric spelling owners, V3s key watches and public-shape
watches now serve definitions as well as accesses. Definitions bypass inherited
setters; retained emit options still select legacy field assignments. Instance
fields/backing use actual construction receivers, including base replacements.
Descriptor callables never enter unknown data storage; backing identity remains
per declaration, even after key widening. Later descriptor/shape and backing
arrivals wake existing accesses. Incompatible definitions retain candidates and
explicit uncertainty. MakeConstructor's initial properties are replaceable
creation state, distinct from competing authored definitions. Numeric definitions
on array replacement receivers use the existing element storage, including spread
transfers. Nonconfigurable class/function properties and array length retain
explicit definition boundaries; dynamic definitions retain possible transfers.

Computed brackets project solved data, getter returns and backing, including
later aliases/unknown writes, with actual owners and known/unknown witnesses.
Selection adds no calls, initialization or construction. Interior expression
selection and method/getter versus setter/field return rules remain unchanged.
The shared IsProtoSetter syntax decision preserves only the noncomputed
prototype-initializer deferral. Unrepresentable names keep conservative storage
and located identity boundaries; other Source failures propagate unchanged.

## Scoped proof

`tests/value_flow_computed_members.rs` starts with the required final-answer
missing-transfer assertion. Red receipt `vrun-0526a78a-e3af-4bdb-a344-a0931459f0ed`
reported no payload origin for `{[key]: payload}`. Subsequent red/green rounds
covered fields, descriptors, roots, normalized collisions, special/unrepresentable
names, late backing, empty construction receivers, escape witnesses and static
nonconfigurable-key uncertainty. Array replacement numeric-field reproduction
`vrun-b6d6abf7-35c7-4341-9dd2-d6e10627a37f` failed on the missing payload;
`vrun-04c2db98-1f3f-4496-b769-c54ded62909a` then exposed the missing explicit
array-length boundary. No missing-import/setup failure served as a red.

The authored `computed-members` oracle fixture contains only small payload
programs. The pinned TypeScript emitter and Node execute disposable fixture
copies; product code never executes application input. Observations must be
explained by origins, with zero unknown credit. The library suite separately
labels unsupported object/external conversions, unrepresentable identities,
descriptor ordering and nonconfigurable-property boundaries. Symbols, authored private
names, decorators, object-literal super, patterns, general descriptor mutation
and later V phases remain staged, with their existing effects/failures.

Final scoped Rust checks (registered commands; serialized):

- `cctl validate run test --queue-if-busy --require-match -- tests/value_flow_computed_members.rs`: **passed**, 24 tests, zero skips; `vrun-eb265546-b3d0-48c5-a673-7d3c4b3538d9`.
- `cctl validate run test --queue-if-busy --require-match --` with the following 16 explicit files: **passed**, zero skips; `vrun-73b8559f-9420-4ea6-93dc-346a49a5212c`.

```text
tests/value_flow_dynamic_keys.rs tests/value_flow_heap.rs
tests/value_flow_accessors.rs tests/value_flow_accessor_selection.rs
tests/value_flow_auto_accessors.rs tests/value_flow_class_initializers.rs
tests/value_flow_inheritance.rs tests/value_flow_computed_selection.rs
tests/value_flow_selection.rs tests/value_flow_classes.rs
tests/value_flow_construction.rs tests/value_flow_function_objects.rs
tests/value_flow_cli.rs tests/cli_registry.rs
tests/value_flow_arrays.rs tests/value_flow_spread_arguments.rs
```

The regression scope follows the changed key/shape watches, definition and
backing storage, initialization, projection, array-element storage and text-root
owners. CLI registry tests verify the generated reference. Existing tests whose
sole assertion was computed-definition deferral now assert admitted results;
other staged cases retain their assertions. The replacement-definition oracle
expectation retains both descriptor candidates and its partial outcome.

`cctl validate run harness-test --queue-if-busy --require-match -- tools/value-flow-oracle.test.mjs`: **14/14 passed, zero skips**;
`vrun-91894040-a882-4f65-8d02-f2744b343ec1`. The new fixture accounts for all
12 observed tags by origin, with zero unknown credit. The older replacement
fixture now contributes one more origin-explained payload (its correction group
is 6 origins / 8 deliberately unknown observations); ordering remains partial.
The earlier harness failures were stale fixture-count and origin-credit assertions,
corrected alongside the retained-candidate expectation; no unsupported case was
removed or promoted to complete.

The first engine acceptance round blocked on Clippy's argument-count check for
`initialize_value`. The correction reuses the existing `Initialization` record
for both retained and runtime-key initialization, including optional dynamic
keys. It changes argument packaging only; no lint suppression or vendor edits.
The follow-up lint run reached the test target and exposed a redundant `format!`
call, replaced with an ordinary owned string.
Test-first was skipped for this behavior-preserving refactor; existing behavior
regressions verify it. The original scoped checks above preceded this correction.

Correction checks, run serially on the final code:

- `cctl validate run lint --queue-if-busy`: **passed** (full registered lint), `vrun-8b5eaf94-0ccb-48a5-820a-acaf696d9c21`.
- `cctl validate run test --queue-if-busy --require-match -- tests/value_flow_computed_members.rs tests/value_flow_class_initializers.rs tests/value_flow_auto_accessors.rs tests/value_flow_inheritance.rs tests/value_flow_construction.rs`: **passed**, five matched files, zero skips; `vrun-863f729e-6f1e-4717-9b6f-623723fff61f`.

The scoped hashes below have been refreshed for the correction.

Independent blocking review remains pending. No additional review agent or
milestone/performance campaign was run.

## Projection and guidance review correction

The next engine review found that runtime-key instance brackets named the
construction receiver slot as an owner and omitted concrete sinks without reads.
Two final-answer reproductions failed in
`vrun-98f19dcc-ff34-4d87-9e6d-8c428308c7d0`: an invented `this` owner and an empty
sink list. Exact and runtime-key instance declarations now share the existing
projection operation. Their aggregate root has no allocation owner; filtered
selection edges retain already-solved concrete storage destinations. No
initialization, storage creation, construction or accessor invocation is added.

The matrix covers both brackets, Sources/Sinks, fields/auto-accessors, singleton,
dynamic and widened keys, ordinary instances and base replacement objects,
concrete owner locations and known/unknown key metadata. Representative direct
and service results match the library. The focused suite now has **27 tests**,
all passed with zero skips in `vrun-ebe949ff-f0f7-48e4-a32b-5f11450d47f0` using
the required single-file command above.

Stale computed-definition deferrals were removed from the registry and the older
shared-agent/accessor skill passages. Noncomputed prototype initializers and
other staged forms remain explicit. `docs/cli-reference.md` was regenerated by
temporarily invoking its existing writer from the registered registry test
(`vrun-0f52be77-651d-4d1b-aaa4-ddb92162a5e0`); that invocation was removed before
normal drift validation. No test/generator policy change remains.

Final correction checks (registered commands, serialized):

- `cctl validate run test --queue-if-busy --require-match -- tests/value_flow_class_initializers.rs tests/value_flow_auto_accessors.rs tests/value_flow_inheritance.rs tests/value_flow_computed_selection.rs tests/value_flow_selection.rs tests/value_flow_accessor_selection.rs tests/value_flow_heap.rs tests/cli_registry.rs`: **passed**, eight matched files, zero skips; `vrun-824d258c-b83f-402b-8003-1e08bbfd9567`. The normal registry drift assertion was restored for this run.
- `cctl validate run lint --queue-if-busy`: **passed**, full registered lint; `vrun-767e4eb2-4a52-467a-a4ab-e763a76324c6`.
- `cctl validate run harness-test --queue-if-busy --require-match -- tools/value-flow-oracle.test.mjs`: **14/14 passed, zero skips**; `vrun-e5c55a14-111c-4101-bbb4-666a25485fb4`. The 12 V3t fixture observations remain explained by origins with zero unknown credit.


Engine re-review remains pending; neither finding is claimed independently
accepted. Full V3, C-V0, C-N1, Capability F and performance/footprint gates remain open.

## Scoped SHA-256

Hashes bind the final implementation, guidance, explicit regression files and
oracle inputs below. This evidence file excludes its own hash. Existing V3s
acceptance prose and all accumulated work are preserved. Generated Codex package
files are left to the repository hook.

| File | SHA-256 |
| --- | --- |
| `COMMANDS.md` | `aa3dca912c79fa1bd2e5961d86114934f95b21ff7d14a6f77940c655530f0fc5` |
| `SHARED_AGENTS_BLOCK.md` | `af8dd64905054b95272a55baee91c0e9a4d74efa6c8507c3e4f1f2375f12a855` |
| `docs/cli-reference.md` | `0e6ffb2db54802d8f2bf02174d7d2bae850077e15d51e81dfd6a85250bc7243f` |
| `docs/flow-design.md` | `e10d50332b50146b635b1343ec8213aa97f3a0df4a94b5c7e2cbed497b193f6a` |
| `docs/flow-plan.md` | `7ef5a159b1ef0b85b382ca0fab4e2692d8b9cd10cfc5b81f69bfcbed0dfb14d2` |
| `docs/value-flow.md` | `03233f99beb9bf8fdf8c9129a3d3783dcb8806d088f6f5e66d8162956e33fe41` |
| `fixtures/value-flow/auto-accessors-replacement-define/expected.json` | `78eefbcd68ba541ab4ec4dc2408047566311c3a1fac696a231b0bc6baf40473c` |
| `fixtures/value-flow/computed-members/expected.json` | `2448263c5d2391c57d49c543e45c0ccb7b7a7d71d2cafd4a4fd489231b70b2a3` |
| `fixtures/value-flow/computed-members/main.ts` | `482cfc50bf072dc815f8ddc7d6bad4e62c45bc8d2f34531f766167b8f53c2dd0` |
| `fixtures/value-flow/computed-members/observations.json` | `64780d4c04f06ccb188da1b700a7733698233e31ea73d71149672e2017a65c3c` |
| `fixtures/value-flow/computed-members/tsconfig.json` | `a50187ea0ddb53ede75dcc0089cbd75563527d3eccf521272642c50e01a827de` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `1ae9bc825a41d2b3c85d4d252dc87d48d0bb8437fb7e09f33809ebcea33e651b` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `4d43f08c7466adaac76be3daf06ed0455a66f9948742f1716b7d1bd50800ab4a` |
| `src/cli/registry.rs` | `543ec2ad63e5773e19fb096d561cf130545c47966d57375e940bc3da865f3881` |
| `src/cli/value_flow.rs` | `d62bbbd998fa841b1c305c42c161a94e89be989e9756ce96194d5396c54e8cdb` |
| `src/project/semantic/value_flow/facts.rs` | `060a185470a383fff3a8d5bc3a5b06f881f1363eb4f6aa5974fd298eb355a557` |
| `src/project/semantic/value_flow/graph.rs` | `7ff85ac61af1bf093c3e7673a36492d8bc1290ec204925e330f7650f81f2c4a5` |
| `src/project/semantic/value_flow/solve.rs` | `98228d9a21ed596cec9bd92ed75a9ca8dac32a353f4e7af4166ef798848bfe64` |
| `src/syntax.rs` | `ae87a2af12f7a9a2005ff75899d67533f5ebcc27aed574357dc971c6b4b788b9` |
| `tests/cli_registry.rs` | `34d2f74b19913a75ef273963fcce4cc34f01ee3f7e53f71ecab47793c4493ed0` |
| `tests/value_flow_accessor_selection.rs` | `081e27455199b6a234a3047a9682e9380a04c903750ebb3f5194899658d19bc5` |
| `tests/value_flow_accessors.rs` | `8952ce1576e9a5e52a83e19992dc080b27f6b65460a2e6ddcdc88516472e63bf` |
| `tests/value_flow_arrays.rs` | `7a4863c6c418794bf7906c769a19231dac486d6998627dd6d1c975d3104de0ab` |
| `tests/value_flow_auto_accessors.rs` | `f37abc023d043aa7b5f2b6aac0ad2d7170071eaf7d640e15a4878918f0dc7b4f` |
| `tests/value_flow_class_initializers.rs` | `5b19048fdfe2a8208e5ad1e5b94af38c7ab614b881416805cabf0976082cea47` |
| `tests/value_flow_classes.rs` | `858dfdc6e2555d0c1e5c11e61bca2d5e14559d00a788028492af6ab24e29ff12` |
| `tests/value_flow_cli.rs` | `7554acbb6195d8961494e39905cd8f076db7d7f2f3ce4a275a3af6cf86ab319c` |
| `tests/value_flow_computed_members.rs` | `22d43244fc9983c1dcbb35ea5606f8527460c1ab36c542ccd194ad79d4746de4` |
| `tests/value_flow_computed_selection.rs` | `f3901a0456f99a66e5ca2fd9588a5012f82d8b10e0501f154e5390c43fdb2352` |
| `tests/value_flow_construction.rs` | `a97752685ec2410bf388c830e8b85f3c9484a6cc5a63ef390ed91695f4ed0dad` |
| `tests/value_flow_dynamic_keys.rs` | `7d740dc5c52cda181fc5a1b61bed0e88aeb07db5c8746cd6b887a270edb4bcac` |
| `tests/value_flow_function_objects.rs` | `2ef04960c6c73edb1cfa99acb058049ef1be4ded435a6849d1453550476e9cbe` |
| `tests/value_flow_heap.rs` | `0b64e6e858d32022da717fc9edd291e496484970cc369a9604f17de40036e07d` |
| `tests/value_flow_inheritance.rs` | `d0e985df804272b78ec25087c451d65e49dcaeb8aaedd64706cb2afff79b1e96` |
| `tests/value_flow_selection.rs` | `3b245ff846bd5ba0b2dfadcbb22b93489021c637232da871e21088b303482d24` |
| `tests/value_flow_spread_arguments.rs` | `1a8ef8d228518fd438bd767bf61b43c261cd64a60e16dc49ce0623721be0c8a8` |
| `tools/value-flow-oracle.mjs` | `0ec31521aace40a7f1aa3bfd78ed5d9bd38165d7f5f70c48c4807a14b5010696` |
| `tools/value-flow-oracle.test.mjs` | `1b3271c82fb767df9e892c4083b2b47560f542123e820136bcc0cd25b8b5d4c0` |


## Owner acceptance — 2026-10-29

Run `run-ef41aa22-be90-49f0-8880-13d9c97b9213` accepted candidate 3 tree
`65eb0c6de0ed8b86670b21ac60aaa7666e5e1c31`. Engine round 4 passed format/lint
and the independent blocking Astra xhigh full review, with no remaining findings
or advice. The archive-queue interruption was recovered by replacing the
unavailable reviewer with a fresh Astra xhigh conversation; it was not a verdict.
No checks-only advisory revision followed the passing review.

The owner verified all 38 table hashes and this evidence file against current
files and candidate 3 before this note and the plan/design status update. These
prose-only edits postdate review and have no behavior to test first; the table
remains the accepted submission snapshot. Earlier pending-review wording records
submission time. Full V3, C-V0, C-N1, Capability F and final performance/footprint
gates remain open. No commit, merge or release.
