# N8c-consumers: whole failures and deliberate no-demand paths

Status (2026-10-27): **bounded product proof passes, uncommitted; round-one
Opus 5.5 xhigh review passed, as reported by the owner**. No product contract mismatch was found.
The first behavioral baseline and final focused run both pass all 56 tests:
eight profiles, four failure surfaces and three no-demand comparisons per
profile. Production is unchanged; no compiler was executed.

The selected [N8c-consumers plan](flow-plan.md#n8c-consumers-whole-failures-at-semantic-consumer-boundaries)
and this run's consumer-proof charter authorize this increment. They supersede
the historical proposal-only restriction for this scoped work. `AGENTS.md`
owns whole-failure preservation. The current [F design](flow-design.md) and
accepted N0–N8/P implementation govern narrowing; the historical
`flow_required` guidance in references/constructs belongs to N9 and was not
used to override that implementation.

## Policy, ownership and limits

This proof assumes `ENVELOPE.md`'s trusted local agent-operated CLI/service,
request-local checker and separate worktrees. It adds no runtime mechanism.
Under the Ousterhout information-hiding/error-policy lens, semantic acquisition
belongs to existing evaluator owners and gap admission belongs to `Gaps`.
The proof asks those public operations directly; it introduces no alternate
failure classifier or workaround at a consumer.

The normative failure comes from `Model::get` in
`src/project/semantic/model.rs`: inspecting `Type::EvolvingArray` structurally
fails with `an operation inspected an evolving array type, which has no structure`.
`semantic::internal` supplies `Internal/internal_failure`, no path/position,
no exact location, no secondary causes and no omitted count. Whole-failure
observation does not bind an arbitrary selected consumer. The final public
`AnalysisError::Semantic` and its entire serialized object are asserted:

```json
{"kind":"Internal","reason":"internal_failure","message":"an operation inspected an evolving array type, which has no structure","path":null,"position":null}
```

The test checks the typed kind, reason, message, absent path/position, empty
causes and absent omitted count before comparing serialization. Private
`exact_location` is not accessible through the integration-test API; its
absence is source-proven in `internal`, not a separately inspected runtime
field. Serialization must contain no extra fields. A selected success,
partial result, coverage gap or graph leaf cannot satisfy these assertions.

The source routes are:

- **Independent Q4 dependency:** declaration-name selection of `dependency`
  initialized by `switchTypeof()`. `getReturnTypeOfSignature` uses
  `return_body_type_completion` when no return annotation is present;
  `evaluation/returns.rs` ports `getReturnTypeFromBody` and
  `checkAndAggregateReturnExpressionTypes`, checking actual return expressions.
  This can demand the original return read without selecting the callee token.
- **Member seed:** `reference_search::search` selects before `member_search`.
  `selection/references.rs::at` acquires `reference_symbol_at_site` for the
  selected `length` member. Reporting only the healthy file cannot rescue an
  acquisition failure at the demanding selection.
- **Member candidate:** a separate fresh request selects the healthy `length`
  and reports only the demanding candidate's file. `Work::Container` schedules
  ordinary eligible candidates; `SearchState::candidate` asks
  `reference_symbol_at_site`. Its ledger delegates failures to `Gaps::record`,
  which propagates Internal whole instead of recording a gap. The healthy
  selection is independently exercised by the complete reference control.
- **Construction spread:** `semantic/constructs.rs::search` selects the
  interface, applies searched-file filters and the literal universe, then asks
  `construction_at`. An explicit `Holder` context matches the target.
  `evaluation/constructs.rs::provided_by_literal` uses `Written` only if
  `written_keys` succeeds; a spread instead demands the checked literal type.
  Search errors pass through the same `Gaps::record` owner.

**Runtime-proven:** each separate final public request has the required whole
error, or the complete equality required below. **Source-proven/predicted:**
the acquisition and propagation routes above. Equal messages do not identify
an internal caller, prove the exact failure phase, or establish the relation
weak-target runtime stack. In particular the two reference requests are
separate selectors and tests, not one error counted twice. No distinct earlier
return-inference policy failure was observed. No unexpected short-circuit or
non-reachability remained to explain, and no intentionally failing proof was
removed from the suite.

## Adapters, selectors and unchanged input closure

[`tests/flow_switch_consumers.rs`](../tests/flow_switch_consumers.rs) is the
single new integration file. Its seven string adapters are written only into
disposable fixtures. Each fixture copies the existing `switchTrue` golden's
source/config input inventory with `fs::copy` and byte-equality assertions,
as the accepted delivery test does. That inventory includes the three switch
source files, nested selected profile, referenced flow-family profile, its
inherited tsconfig where applicable, and globals. The new root config is:

```json
{"extends":"./flow-switch-boundary/<profile>.json","include":["adapters/*.ts"]}
```

The inherited `files` and options are retained; only the new caller files are
added by `include`. No source/config options are flattened or guessed. The
same config, root, searched file names, imports, declaration and relevant
locations remain for each metamorphic pair. Original seed bodies never change.
The exact adapter sources follow; imports use only existing ordinary functions
and the local interface.

`adapters/dependency.ts`:

```ts
import { switchTypeof } from '../flow-switch-boundary/seeds';
const dependency = switchTypeof();
```

`adapters/member-demand.ts`:

```ts
import { switchTypeof } from '../flow-switch-boundary/seeds';
const demanding = switchTypeof()./*#length*/length;
```

`adapters/member-healthy.ts`:

```ts
import { annotatedTypeof } from '../flow-switch-boundary/controls';
const healthy = annotatedTypeof()./*#length*/length;
```

`adapters/holder.ts`:

```ts
export interface /*#holder*/Holder { value: unknown; spare?: boolean }
```

`adapters/spread.ts`:

```ts
import { Holder } from './holder';
import { switchTypeof } from '../flow-switch-boundary/seeds';
const spread: Holder = /*#literal*/{value: 0, ...switchTypeof()};
```

`adapters/named.ts`:

```ts
import { Holder } from './holder';
import { switchTypeof } from '../flow-switch-boundary/seeds';
const named: Holder = /*#literal*/{value: switchTypeof()};
```

`adapters/healthy.ts`:

```ts
import { Holder } from './holder';
const healthy: Holder = /*#literal*/{value: 0};
```

Selectors derive positions from unique markers, validate the following token,
and count UTF-16 columns. The public query paths are absolute fixture paths;
result paths are compared without normalization or removal.

| Surface | Public selector | Reporting filter / examined literal |
| --- | --- | --- |
| Q4 dependency | `TypeQuery::Name`, `dependency` in `adapters/dependency.ts` | None; call result via declaration |
| Member seed | `ReferenceQuery::At`, `adapters/member-demand.ts` 2:45 (`length`) | `adapters/member-healthy.ts` |
| Member candidate | `ReferenceQuery::At`, `adapters/member-healthy.ts` 2:46 (`length`) | `adapters/member-demand.ts` |
| Construction spread | `TypeQuery::At`, `adapters/holder.ts` 1:29 (`Holder`) | `adapters/spread.ts`; literal starts 3:36 |
| Reference filter | Healthy member at 2:46 | `adapters/member-healthy.ts` |
| Construction filter | Same Holder at 1:29 | `adapters/healthy.ts`; literal starts 2:37 |
| Named keys | Same Holder at 1:29 | `adapters/named.ts`; literal starts 3:35 |

The original dependency's existing return read is `seeds.ts` 14:29. The other
two delivery controls (`typeofLocations` branch/post) add no adapter family
here. No new switch branch, stress case or missing native-matrix cell is added.

## Surface-by-profile results

`I` means the exact whole error above; `C=` means Complete, no gaps and exact
equality of the complete final results before/after the specified change.
Expected policy and actual outcome agree in every cell.

| Profile | Q4 dependency | Member seed | Member candidate | Construction spread | Reference filter | Construction filter | Named keys |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tsconfig | I | I | I | I | C= | C= | C= |
| exact | I | I | I | I | C= | C= | C= |
| unchecked | I | I | I | I | C= | C= | C= |
| nocheck | I | I | I | I | C= | C= | C= |
| legacy | I | I | I | I | C= | C= | C= |
| uninitialized | I | I | I | I | C= | C= | C= |
| catchany | I | I | I | I | C= | C= | C= |
| unset | I | I | I | I | C= | C= | C= |

There are 32 failure assertions and 24 metamorphic pairs (48 successful public
requests), 80 requests total per focused run. Each profile/surface is its own
Rust test, so one failure would not prevent measuring other cells.

## No-demand comparisons

Every comparison loads fresh immutable snapshots from the same disposable
root and repeats the identical request. Only the specified irrelevant use is
removed, with equal-length spaces preserving positions; filenames, config and
all other bytes stay fixed. Both typed results and entire serialized documents
must be equal, retaining groups, declarations, occurrences, target, summaries,
filters, sites, alternatives, lacks, coverage and selection.

- **Reference file filter:** replace only the ordinary `const demanding = …;`
  line with spaces, leaving its import. The healthy result must be a selected,
  Complete member search with Complete coverage, no gaps, no unsearched-member
  advisory, exactly one group with the `Array.length` declaration at
  `flow-families/globals.d.ts` 31:5–31:11, and exactly one use occurrence
  spanning the healthy `length` marker. Source shows disallowed non-traversal
  candidates are skipped before checking. Imports/exports can still be necessary traversal; this establishes
  no general exemption from dependencies in filtered files.
- **Construction file filter:** replace only the spread declaration line with
  spaces, leaving imports. The request examines the healthy named literal in
  its separate file. File filtering happens before literal acquisition.
- **Named keys:** replace only `switchTypeof()` in the named literal with
  `0` and padding. The entire literal span is unchanged. An explicit, simple
  `Holder` context and wholly named members allow written-key presence without
  typing that initializer. This no-demand conclusion is **source-proven**:
  the non-union `Holder` context skips contextual discrimination, and
  `written_keys` succeeds so `provided_by_literal` returns `Provided::Written`
  without checking the literal's type. The switch record source-predicts the
  failing demand in flow evaluation of the return expression, which call-return
  inference would check. Runtime equality confirms the final product outcome;
  equality alone would also hold if an initializer were typed into a value
  whose structure was never inspected. It does not independently prove an
  acquisition trace or the weak-target caller.

Both construction controls require a selected Complete result, Complete
coverage with no gaps, `target_keys`, exactly one literal/examined/site, one
target alternative and one construction. The only lack is the declared
optional string key `spare`, `presence: absent`; the site's start is the
marker-derived literal start. Full equality also pins the target and every
remaining field; no source-derived presence assertion is a guessed type golden.

These are **product policy/metamorphic assertions**, not new compiler parity
or native type/group goldens. Unchanged `tests/flow_consumers.rs` independently
compares complete native-backed reference and construction inventories across
all eleven profiles and passed in the compatibility batch. This test consumes
the object-facts golden only for its input inventory, never to invent a new
successful type expectation. The 91-request manifest remains SHA-256
`a363ad703e6ef0656b3a633165d8f3c9ad7816e19f3fbd65d4cc748f0716c444`.

## Terminal validation and receipts

No artificial RED was introduced for this proof-only change. `baseline` passed
all 56 assertions on the first attempt, with no compile/setup/selector mistake.
The first format check failed solely on new-test wrapping; its emitted hunks
were applied. The final focused test, five serial compatibility files, format
and lint all pass. There is no retained contract RED or product repair.

All receipts are under `.cc/temp/n8c-consumers/receipts/<name>/`:
`receipt.json` records exact argv, cwd, UTC start/end and client exit;
`stdout.txt`/`stderr.txt` retain the terminal CC verdict; `before.json` and
`after.json` bind repository inputs, test sources, CLI binary and relevant
integration executables. Each directory retains the focused test source that
existed for that check. Raw test output is retained through the registered
runner's normal unlink, without rerunning tests. Times below are UTC on
2026-10-27; full precision is in each receipt.

| Receipt | UTC start–end | Terminal run | Verdict |
| --- | --- | --- | --- |
| `baseline` | 07:39:57–07:40:03 | `vrun-607a862f-ec74-425b-b5a1-9eaaaecbed7d` | PASS |
| `format` | 07:40:31–07:40:33 | `vrun-3e18eda3-85df-4acd-a82e-6ba6a434779b` | FAIL (new-test formatting) |
| `final` | 07:40:51–07:40:54 | `vrun-8a1859b0-5e37-4265-ad9c-16df012d2526` | PASS |
| `compatibility-flow_consumers` | 07:41:12–07:41:13 | `vrun-ae5921b9-ade7-4b17-b5d5-ee466847cacf` | PASS |
| `compatibility-type_flow_object_facts` | 07:41:19–07:41:21 | `vrun-02e74707-c97e-4773-a0a2-8204c399e294` | PASS |
| `compatibility-flow_switch_delivery` | 07:41:27–07:41:32 | `vrun-1454c693-6c29-45d5-b859-9d4b73dfa180` | PASS |
| `compatibility-member_references` | 07:41:39–07:41:41 | `vrun-eef799e8-8bf6-4323-a37c-9832ac6ea3c4` | PASS |
| `compatibility-constructs` | 07:41:48–07:41:50 | `vrun-e5657ef1-5da9-4e79-8ca3-864e30eb1d16` | PASS |
| `format-final` | 07:41:56–07:41:58 | `vrun-68e91717-4fb8-4a2c-9c21-5658a0b67f7a` | PASS |
| `lint-final` | 07:42:05–07:42:07 | `vrun-7735b36d-b3c4-423b-ae35-ca99fe906579` | PASS |

Exact registered argv (each compatibility file was a separate serial call):

```sh
cctl validate run test --queue-if-busy --require-match -- tests/flow_switch_consumers.rs
cctl validate run test --queue-if-busy --require-match -- tests/flow_consumers.rs
cctl validate run test --queue-if-busy --require-match -- tests/type_flow_object_facts.rs
cctl validate run test --queue-if-busy --require-match -- tests/flow_switch_delivery.rs
cctl validate run test --queue-if-busy --require-match -- tests/member_references.rs
cctl validate run test --queue-if-busy --require-match -- tests/constructs.rs
cctl validate run format --queue-if-busy
cctl validate run lint --queue-if-busy
```

All test verdicts report one matched file and zero skips. No other target/build
overlapped validation. Lint's registered scope falls back to full; the full
Rust test suite was not rerun. P5b's
`vrun-607567e8-fbc0-4037-84eb-9b18c473df03` and accepted N8c-delivery evidence
retain their original scope. No compiler, oracle harness, failure replay,
draft switch oracle, `.cc/temp/n8c1` script or missing native-matrix experiment
was executed. The receipt helper invokes only the listed registered checks.

The existing delivery compatibility test started eleven private services and
completed its established stop/status/drop assertions. Its raw runner receipt
lists all PIDs, configurations and runtimes; `service-cleanup.json` records a
subsequent UTC process/path check: all eleven PIDs exited, all their fixture and
runtime directories were absent, and no worktree `target/debug/tsparse` process
remained. The new consumer test itself starts no service or child process.

## Preservation, invariant checks and distribution

`initial.json` inventories 93,286 pre-existing non-ignored repository and
historical `.cc/temp` files, excluding this new receipt tree, against HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`. `closing.json` and
`preservation.json` compare every initial byte. Only the requested plan status
and switch-record cross-reference change; this test and evidence document are
new. Production, prior tests, source/config fixtures, goldens, native tools,
hooks, distribution files and historical evidence/receipts are unchanged.
Ignored compiler caches outside `.cc/temp` are outside this inventory.

`validation-summary.json` shows no source/test/input changes during any check.
Only the new test executable was built/rebuilt for the baseline and final
focused runs; their after-hashes bind the executable actually tested. The
production CLI binary stayed unchanged. `adapter-source.json` retains the
exact seven adapter texts, their hashes and derived selector coordinates.
The preservation audit also checks consumed golden input/source hashes against
current files. This is a point-in-time hash check, not the deferred shared
Rust golden-binding/inventory infrastructure improvement.

Concrete invariant checks are recorded in `preservation.json`:

| Invariant | Check |
| --- | --- |
| product-only | Exact validation argv restricted to the six named product test files and format/lint; new file has no process/compiler/oracle launch, editing apply or blocked script reference. |
| whole-failure | 32 independent public assertions require the typed Internal failure and exact serialized object; no alternate-error predicate, partial or gap acceptance. |
| demand-semantics | 24 complete-result pairs, nonempty selected member inventory, exact named-literal coverage/lacks assertions and equal-length replacements confined to adapters. |
| honest-proof | Baseline/final raw output records all 56 tests; formatting failure stays a formatting failure; source routes and runtime observations are separately labeled. No ignored/failing proof remains. |
| preservation | Initial versus closing hashes, unchanged HEAD and golden request hash, per-check manifests and unchanged distribution assets. |

The distribution audit inspected `plugins/tsparse/skills/tsparse/SKILL.md`,
plugin metadata, `SHARED_AGENTS_BLOCK.md`, `COMMANDS.md` and
`docs/cli-reference.md`. This change adds no CLI operation, flag, selector rule,
output cap, failure/exit vocabulary, service behavior or editing contract.
No registry regeneration, generated Codex package edit or version bump is
warranted. Deferred N9 narrowing/`flow_required` guidance remains untouched.

SHA-256 bindings of the original reviewed candidate (follow-up hashes below):

| File | SHA-256 |
| --- | --- |
| `tests/flow_switch_consumers.rs` | `3f53ca5f9751f34fd81d9c475b67975007269a466316e86f45dc60e404b3932c` |
| `target/debug/tsparse` | `14449cf1cbf3536c0d1b97d726964cec12a9645f7d61cb14c33e147c0407e228` |
| `target/debug/deps/flow_switch_consumers-a0531561015acbc0` | `9b65c97a367329bd2b33ea5330ed636aa0c987a79b02bf236d878d6d1c57918e` |
| `src/project/semantic/model.rs` | `df51933406c8b28abd396302a4030c28d4f55a7771dea858a5fd440486455359` |
| `src/project/semantic/mod.rs` | `d021fb637a45b66eec21910528ab5f1f73bbbb87a0c07d1635e7a5fd0d62067d` |
| `src/project/semantic/reference_search.rs` | `2ea24a3b4d9c598966e8188be02a6298ad2f654ad02d470fe7aac38732334b50` |
| `src/project/semantic/gaps.rs` | `25e8d668393e3fd023a9fd71df31b95183b05944268c8ebe2d494dfbb23c50b4` |
| `src/project/semantic/constructs.rs` | `5d10a1cd804972fb4fba0892a0fe004d54bdd01f29521399d64092390f713df0` |
| `src/project/semantic/evaluation/constructs.rs` | `f35f771c9267f3ea5d8bd6d96006539cf370c1f888506cd77828974e128ab602` |
| `src/project/semantic/evaluation/returns.rs` | `e6c77baceef67fd2eba19d592a68fe521873c942d6cbcf6397dd0a9256940ef2` |
| `fixtures/types/flow-object-facts/expected.json` | `8ff99fbf78f3e044f838210229994da21a6e927ba77d1dd73450dd037359c9fe` |

## Concrete N8c closeout disposition

1. **Actual product defects from this increment: none found.** Retain all 56
   passing tests. The owner reports that Opus 5.5 xhigh review passed. The
   closeout owner can record the selected consumer proof as satisfied within
   its bounded scope; optional follow-up changes and validation are below. No production correction is indicated.
2. **Weak-target runtime attribution remains an advisory/evidence limit.**
   The source-based explanation is retained. These exact whole errors do not
   establish which internal structural caller ran or its exact phase. The N8c
   closeout owner must explicitly accept that limit or scope separate authorized
   attribution work; instrumentation is this charter's non-goal.
3. **Native evidence remains separately blocked and unaccepted.** The N8c
   evidence owner retains the incomplete historical matrix (171 missing cells),
   failure-transport reproducibility/provenance, fourteen other historical
   failure observations and native compatibility/review obligations. This
   increment neither executes nor admits that work. The historical provider
   block grants no permission to retry it through another route.
4. **Before N9:** record this reviewed bounded product result and explicitly
   disposition the remaining N8c obligations above under the existing plan;
   confirm the other pre-N9 dependencies with their owners. Do not infer broad
   N8c completion from this result. Presentation/admission/fidelity, binder,
   service/test hash/inventory/serializer infrastructure advisories keep their
   separate scopes; N9 vocabulary/distribution work, C-N1 and Part V are not
   performed here. Accepted earlier P/N8d work is not reopened.

The charter's production-repairs, runtime-instrumentation, compiler-experiments
and later-phase non-goals govern those exclusions. All accumulated F work
remains uncommitted. No merge, code publication or detached process occurred;
only requested evidence documents are published through Command Center.
Broader N8c and capability F remain open.


## Round-one optional advice dispositions

The owner reports that Opus 5.5 xhigh review passed on the original candidate.
This follow-up addresses all four optional advisories. It changes only the
new consumer test and its three documentation surfaces; no independent
re-review of these revisions is claimed. No production behavior changed, so
no artificial RED was introduced. The strengthened reference assertions passed
before the construction-test refactor; all 56 tests passed afterward.

- **run-2826edb1-d04d-43df-b148-38681bff21a4.consumer-proof:round:1:reviewer-1:1 — addressed.**
  The plan now says, “No distinct earlier return-inference policy failure was
  observed.” It makes no inference about the failure phase from equal messages.
- **run-2826edb1-d04d-43df-b148-38681bff21a4.consumer-proof:round:1:reviewer-1:2 — addressed.**
  The named-key explanation labels the no-demand conclusion as source-proven:
  the non-union Holder skips contextual discrimination, and written keys select
  `Provided::Written`. The switch record source-predicts the failing flow demand
  during return inference. Runtime equality establishes the final outcome;
  equality alone cannot distinguish skipped typing from an uninspected result.
- **run-2826edb1-d04d-43df-b148-38681bff21a4.consumer-proof:round:1:reviewer-1:3 — addressed.**
  The healthy reference control now requires exactly one group, exactly one
  `length` declaration at the unchanged globals fixture's Array.length token
  (31:5–31:11), and exactly one healthy-marker occurrence with its complete
  span and `Use` role. These expectations pin the selected source declaration;
  they are not a new native type/group golden. Full metamorphic equality remains.
- **run-2826edb1-d04d-43df-b148-38681bff21a4.consumer-proof:round:1:reviewer-1:4 — addressed.**
  Separate `construction_filter` and `named_keys` callers now own their explicit
  edits and identical-query comparisons. Both use `assert_named_construction`
  for the shared complete-result assertions; the boolean dispatch is removed.

All follow-up receipts are new `receipts/review-*` directories under
`.cc/temp/n8c-consumers/`. Each retains exact argv, UTC start/end, terminal
response, before/after input/test/binary hashes and the tested source snapshot.
The initial follow-up format check found one new assertion's wrapping; its
emitted change was applied before the final focused, format and lint passes.
Times below are UTC on 2026-10-27.

| Receipt | UTC start–end | Run | Result |
| --- | --- | --- | --- |
| `review-baseline` | 08:00:35–08:00:40 | `vrun-6b6f1337-be94-4d63-bf5f-7c948ad639db` | PASS |
| `review-format` | 08:01:40–08:01:43 | `vrun-07e9a070-f2cd-4c89-9e64-5a1f34660560` | FAIL: formatting only |
| `review-focused` | 08:02:07–08:02:10 | `vrun-72f1160c-a3b3-408c-94d6-ffdae378ea0f` | PASS |
| `review-format-final` | 08:02:18–08:02:20 | `vrun-c7786afc-3b97-4b2d-8a41-110a419b6c6c` | PASS |
| `review-lint` | 08:02:28–08:02:31 | `vrun-2e40c715-5c02-4bdc-b4f6-7b538c36ee4a` | PASS |

The baseline and final focused checks each ran the same single-file command
listed above and passed all 56 tests with zero skips. Format and lint used
the same registered argv as the original checks. The accepted five-file
compatibility batch and full Rust evidence were not repeated: this follow-up
changes assertions, comments and test organization only, with unchanged
adapters, requests, production and fixtures. No compiler or service was
started by the new focused test. Distribution contracts and N9 guidance remain
unchanged. The original candidate's hash table and all original receipts
remain historical evidence; the final follow-up bindings are:

- `tests/flow_switch_consumers.rs`: `df7e202b7d4a325923c1b278398f769eed4fa3716de454c15e98bfff5db524f4`.
- `target/debug/deps/flow_switch_consumers-a0531561015acbc0`: `4505fbf8d94a124136cbc00cf82670a94be2fee3733f418da03ad19c3af38da9`.
- `target/debug/tsparse`: `14449cf1cbf3536c0d1b97d726964cec12a9645f7d61cb14c33e147c0407e228`.

`review-follow-up/preservation.json` records the before/after comparison,
unchanged original receipts, prior-asset inventory, adapter/whole-error test
checks and invariant checks. Only the new test and three intended documents
changed. The selected consumer proof passed review; weak-target runtime
attribution and the blocked native evidence still require their distinct
closeout dispositions before N9. The charter's production-repair, compiler-
experiment, instrumentation and later-phase non-goals remain in force.
No broader N8c/F completion, commit or code publication is claimed.
