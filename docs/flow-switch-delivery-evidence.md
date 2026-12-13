# N8c-delivery: existing whole failures through Q4 and CLI/service

Status (2026-10-27): **bounded product proof passes, uncommitted**. The focused
integration test preserves all ten existing whole failures in three Q4 modes,
with exact direct/service text and JSON delivery, strict file-output controls,
and fourteen accepted positive controls. There is no production repair or
compiler execution. Capability F and broader N8c remain in progress. The
configured Opus 5.5 xhigh review passed, as reported by the owner. The
round-one optional advice dispositions and bounded follow-up are recorded below;
no independent re-review of these revisions is claimed.

This follows the selected [N8c-delivery plan](flow-plan.md#n8c-delivery-existing-whole-failures-through-q4-and-cliservice)
after accepted [P5b](enum-summary-continuation-implementation.md). The earlier
proposal-only charter is historical; the current failure-delivery-proof charter
and later implementation authorization govern this increment. Its
`bounded-product-proof`, `failure-policy`, `honest-evidence` and `preserve-work`
invariants govern the checks below.

## Ownership and error boundary

The Ousterhout review assumes [ENVELOPE.md](../ENVELOPE.md): a trusted local
agent-operated CLI, one service per configuration/build, and request-local
checking. The detector owns the failure's meaning; the common delivery
boundary owns its representation. No extra fallback, retry or error policy
is justified by this evidence.

- `src/project/semantic/model.rs::Model::get` rejects structural inspection of
  `EvolvingArray` with `an operation inspected an evolving array type, which has no structure`.
  This source-defined message is the test expectation, not a copied probe.
- `semantic::internal` constructs `Internal/internal_failure`, absent path,
  position and internal exact location, empty causes, and no omitted count.
  `semantic::observe_recovery` returns whole-operation failures before binding
  a selected consumer. `analysis.rs::SemanticError` serializes path/position
  as null, omits empty `causes` and absent `omittedCauses`, and skips private
  provenance. Its `Display`/`write_location` adds no prefix without a path.
- `semantic::type_of_here` establishes the root before presentation; expanded
  presentation is requested only after root acquisition. These controls prove
  an early whole failure under expansion requests. Root acquisition is the
  source-predicted phase, not a phase measured by these assertions: a whole
  failure from presentation could produce the same output. This is **not proof
  of graph child-label execution**, unsupported-child recovery or graph rollback.
- `cli/query.rs::delivery` passes the original configuration spelling to
  `delivery::failure`, which delegates to `failure_with`. The latter owns the
  CLI error envelope and preserves
  the error's location/cause fields; `failure_code` maps Internal to exit 2.
  `delivery::try_deliver` sends JSON to stdout or `-o` and text diagnostics to
  stderr without opening `-o`. `cli/types.rs::answer` and `text` render
  successful selected results; they do not repair acquisition failures.
- `service::Status` retains PID and generation; the existing
  `tests/support/service.rs` helper uses a private runtime and the identical
  `tsconfig.json` spelling for query, status and stop. No lifecycle owner changed.

This separation matches Ousterhout's information hiding and error aggregation:
shared failure meaning is preserved through the common CLI delivery boundary.
The public error schema nevertheless has two producers: the derived
`SemanticError` serializer and the hand-built object in `failure_with`. Adding
a public field requires coordinating both, including their conditional cause
fields. The test pins both to the same expected object. This maintenance cost
is retained for the delivery owner; no production refactor belongs in this proof. Matching
the message does **not** identify the runtime caller of `Model::get`; the
weak-target path remains a source-based explanation under the N8c closeout owner.

## Durable coverage

[`tests/flow_switch_delivery.rs`](../tests/flow_switch_delivery.rs) contains one
serial matrix test. The ten cells are exactly the existing controls in
`tests/type_flow_object_facts.rs`:

| Profiles | Selected input | Cells |
| --- | --- | --- |
| tsconfig, exact, unchecked, nocheck, legacy, uninitialized, catchany, unset | seeds.ts 14:29 (`switchTypeof`) | 8 |
| tsconfig | boundaries.ts 20:82 (`typeofBranch`) | 1 |
| tsconfig | boundaries.ts 21:27 (`typeofPost`) | 1 |

Each cell runs expansion off, `expand = true` at depth 0, and at depth 2:
**30 final `Project::type_of` assertions** and **120 CLI queries** (30 × text/JSON
× direct/service). Library assertions require the Semantic enum, kind/reason,
exact message, null location and no causes. Equality of the entire serialized
public error also excludes extra fields. Each CLI pair compares exit code,
stdout and stderr byte for byte; independent policy assertions require exit 2,
JSON stdout with empty stderr, and message-only text stderr with empty stdout.
The entire JSON document is source-derived, including the original
`"project":"tsconfig.json"` spelling. It contains no root or partial graph.

For strict `seeds.ts:14:29`, each route separately runs three file-output cases:
JSON `-o` writes the same error bytes and leaves both console streams empty;
text `-o` neither creates an absent file nor replaces a sentinel. All six
output destinations are inside the disposable fixture.

The fourteen distinct positive controls consume actual records in
`fixtures/types/flow-object-facts/expected.json` (TypeScript Go 7.0.2):

| Profile | switchTrue | switchTypeof |
| --- | --- | --- |
| tsconfig | `(string \| number)[]` | — |
| exact | `(string \| number)[]` | — |
| unchecked | `(string \| number)[]` | — |
| nocheck | `(string \| number)[]` | — |
| legacy | `(string \| number)[]` | — |
| uninitialized | `(string \| number)[]` | — |
| catchany | `(string \| number)[]` | — |
| unset | `(string \| number)[]` | — |
| loose | `any[]` | `any[]` |
| implicit | `never[]` | `never[]` |
| nullable | `(string \| number)[]` | `(string \| number)[]` |

All assert `Found`, no issues, golden summary, exact golden kind and range at
both library and JSON delivery boundaries, plus normal text output and exit 0.
The ranges are seeds.ts 7:27–7:30 and 14:29–14:32, respectively. No success
expectation is derived from product output. The 91-request manifest remains
`a363ad703e6ef0656b3a633165d8f3c9ad7816e19f3fbd65d4cc748f0716c444`;
no oracle or golden was regenerated.

For each profile, the test copies the accepted golden's exact input inventory:
three switch source files, nested switch config, referenced family profile,
its tsconfig where extended, and shared globals. `fs::copy` plus byte equality
preserves each input. A new root `tsconfig.json` only extends the copied nested
profile. Family-relative paths and inherited `files` remain intact; no guessed
option flattening or source editing occurs. The deliberate golden location
remapping is only `seeds.ts` → `flow-switch-boundary/seeds.ts` relative to the
wrapper root; positions and kinds stay unchanged. Library requests use absolute
fixture paths, as the existing final-query tests do.

There is one private service at a time, eleven sequential profile fixtures per
passing run. Each profile's healthy `switchTrue` request brackets all its
failures/file-output requests. PID and generation 1 must stay equal after each
failure mode and the final healthy request. The positive-only profiles also
retain their process through `switchTypeof`. This establishes usability of the
same process, not merely equal output after a restart. No refresh/edit matrix
is added; N8b owns that proof.

## Actual baseline and terminal receipts

No artificial RED was introduced. Two initial assertions exposed test defects:

1. `baseline`: the library request used a relative path and received
   `OutsideProject` before the failure matrix. The existing library precedent
   uses absolute fixture paths. This is a setup failure, not semantic evidence.
2. `baseline-corrected`: the test incorrectly expected the error envelope's
   `project` to be canonical. `cli/query.rs::delivery` and
   `delivery::failure_with` preserve the supplied config spelling. The failure
   kind/message/location/channels and direct/service equality had passed before
   that assertion. Correcting the test's envelope expectation follows source,
   not a product rebaseline. No approved contract mismatch was found.

Exact test snapshots for both attempts and the corrected passing baseline are
retained beside their receipts; reconstructed snapshots were verified against
pre-run SHA-256 manifests. `baseline-contract` is the first complete behavioral
baseline: PASS. The initial format check then reported only this new file's
formatting. Its emitted changes were applied; a later comment correction names
`query::delivery` accurately. Final focused, format and lint checks pass on the
final test bytes. No intentionally failing proof remains in `tests/`.

All receipts live under `.cc/temp/n8c-delivery/receipts/<name>/`. Each has the
exact argument vector, worktree, UTC start/end and client exit in `receipt.json`,
terminal CC response in `stdout.txt`/`stderr.txt`, and before/after SHA-256
manifests. CC terminal verdicts, rather than client exit alone, determine the
results below. Times are UTC on 2026-10-27; receipts retain full precision.

| Receipt | UTC start–end | Terminal run | Result |
| --- | --- | --- | --- |
| `baseline` | 06:53:09–06:53:16 | `vrun-ab143113-914a-4fe3-a48e-f6283bab56f6` | FAIL: test path setup |
| `baseline-corrected` | 06:53:28–06:53:30 | `vrun-e30dedb5-f08e-46d1-a1e2-529aa1cc7833` | FAIL: test envelope expectation |
| `baseline-contract` | 06:54:05–06:54:11 | `vrun-d8712fce-5f39-49c3-ae2b-d495920dce34` | PASS |
| `format` | 06:54:48–06:54:50 | `vrun-0014f018-4b45-47b2-92cb-0fe78f451496` | FAIL: new-test formatting |
| `compatibility-object-facts` | 06:55:14–06:55:16 | `vrun-32074e17-8504-40f1-9a60-8c2ee4947872` | PASS |
| `compatibility-flow-cli` | 06:55:47–06:55:49 | `vrun-35638497-8099-49bc-aacc-261911788686` | PASS |
| `compatibility-type-cli` | 06:56:15–06:56:17 | `vrun-17e0ba71-6c95-4026-9399-c1c79e830476` | PASS |
| `compatibility-cli-failures` | 06:56:38–06:56:39 | `vrun-cc8c42b2-23f1-451d-867d-aaed5b3f8eb7` | PASS |
| `format-final` | 06:57:09–06:57:11 | `vrun-351b8f3f-9e76-4ee1-b99d-eb56be3bd444` | PASS |
| `lint` | 06:57:21–06:57:24 | `vrun-9da00ad0-1781-48a3-85c3-73eb18be68ac` | PASS |
| `final` | 06:58:13–06:58:19 | `vrun-0d958e52-acab-4453-8fb9-256b055e4733` | PASS |
| `format-final-comment` | 06:58:39–06:58:41 | `vrun-cd383dc4-9621-4968-96b7-1cc11755e7cd` | PASS |
| `lint-final-comment` | 06:59:15–06:59:17 | `vrun-46f6888c-62f4-4c57-81e7-295bb667dc35` | PASS |

The exact registered commands were:

```sh
cctl validate run test --queue-if-busy --require-match -- tests/flow_switch_delivery.rs
cctl validate run test --queue-if-busy --require-match -- tests/type_flow_object_facts.rs
cctl validate run test --queue-if-busy --require-match -- tests/flow_cli.rs
cctl validate run test --queue-if-busy --require-match -- tests/type_cli.rs
cctl validate run test --queue-if-busy --require-match -- tests/cli_failures.rs
cctl validate run format --queue-if-busy
cctl validate run lint --queue-if-busy
```

Each test file was run serially, with no concurrent worktree build. All passing
Rust runs report zero skips and one matched file. Lint uses its registered full
fallback; the full Rust suite was **not** repeated. Accepted P5b's isolated
`vrun-607567e8-fbc0-4037-84eb-9b18c473df03` remains its own full-suite evidence.
No compiler oracle/harness, native-failure request, missing-matrix experiment,
`.cc/temp/n8c1` script or draft transport replay was executed.

## Service cleanup and checked bytes

The final registered runner's raw output is retained in
`receipts/final/runner-0.txt`; `runner-sources.json` identifies its temporary
runner output. The receipt wrapper opened only the current matching runner log
and retained it through the runner's normal unlink, without another test run.
It records all eleven final PIDs and their private runtime/config paths:

| Profile | PID | Final state |
| --- | --- | --- |
| tsconfig | 97849 | generation 1 stable; stopped; runtime and fixture removed |
| exact | 97924 | generation 1 stable; stopped; runtime and fixture removed |
| unchecked | 97957 | generation 1 stable; stopped; runtime and fixture removed |
| nocheck | 97990 | generation 1 stable; stopped; runtime and fixture removed |
| legacy | 98023 | generation 1 stable; stopped; runtime and fixture removed |
| uninitialized | 98056 | generation 1 stable; stopped; runtime and fixture removed |
| catchany | 98089 | generation 1 stable; stopped; runtime and fixture removed |
| unset | 98122 | generation 1 stable; stopped; runtime and fixture removed |
| loose | 98155 | generation 1 stable; stopped; runtime and fixture removed |
| implicit | 98174 | generation 1 stable; stopped; runtime and fixture removed |
| nullable | 98193 | generation 1 stable; stopped; runtime and fixture removed |

`service-cleanup.json` additionally records a timestamped read-only process and
path check: every final PID has exited, every recorded runtime/fixture is absent,
and no process using this worktree's `target/debug/tsparse` remains. The earlier
setup-failure runtime is also absent. The first setup attempt failed before
starting a service; the second unwound through the existing `Service::drop`.
The passing baseline asserts the same eleven explicit stop/status/drop checks.
Compatibility tests retain their existing private-runtime cleanup. No broad
cleanup, lifecycle implementation change or signal to another service occurred.

The initial inventory binds HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f` and the tracked/untracked non-ignored repository files plus then-existing
historical `.cc/temp` files, excluding this new receipt directory. Ignored
compiler caches outside `.cc/temp` are not part of that inventory. The closing
inventory and `preservation.json` compare every initial byte. Only the selected
plan/status and switch closeout cross-reference are intentionally revised;
the focused test and this evidence record are new. Production Rust, existing
tests, source/config/golden/tool assets, distribution files and historical
receipts remain unchanged. Per-validation manifests also show checked source/test inputs
unchanged during each command. The binary stays unchanged throughout.

Original reviewed-candidate SHA-256 bindings (follow-up test hash below):

| File | SHA-256 |
| --- | --- |
| `tests/flow_switch_delivery.rs` | `b5a15a01a56afe5f647a4d8665d7435ec98b363bb05bfa2dce536cb13ab399c0` |
| `target/debug/tsparse` | `14449cf1cbf3536c0d1b97d726964cec12a9645f7d61cb14c33e147c0407e228` |
| `src/project/semantic/model.rs` | `df51933406c8b28abd396302a4030c28d4f55a7771dea858a5fd440486455359` |
| `src/project/semantic/mod.rs` | `d021fb637a45b66eec21910528ab5f1f73bbbb87a0c07d1635e7a5fd0d62067d` |
| `src/analysis.rs` | `084c52c33c42430ed98518e9862867a7274c68ed6e2a7bde6dd708ff9c0acc3e` |
| `src/cli/query.rs` | `a5e5f402b6ac2347f7abacd5b2420894700e0e617f0069f27d9fb4bd116e7236` |
| `src/cli/delivery.rs` | `adece1908bd4bae185f16a74f70f19cb4c9e24d6209e164a5706430ced6f5e7f` |
| `src/cli/types.rs` | `52f40ec80caf106d91cef041eceffa8933644eb9703ff5bfe88bbed937f67d79` |
| `tests/support/service.rs` | `54e84b702f7319e93b38ab70da816b78a1081cecb97f50bf4c0b0db2bf60eccb` |
| `fixtures/types/flow-object-facts/expected.json` | `8ff99fbf78f3e044f838210229994da21a6e927ba77d1dd73450dd037359c9fe` |

The original final receipt also hashes the compiled integration-test executable before
and after its build; the final hash identifies the test that ran. This differs
from asserting that no test build occurred. The source/test/binary manifests,
terminal receipts and cleanup checks are the binding evidence; a status-only
receipt supplies no timing.

## Invariants, distribution and remaining owners

`preservation.json` records concrete checks for each invariant: commands are
restricted to the named product tests and format/lint; the new test contains no
compiler launch, production instrumentation or native-failure replay; its
failure matrix matches the ten existing controls; positive rows are the fourteen
accepted names; exact whole-error assertions and all matrix counts remain;
pre-existing source/assets/history hashes match. This is evidence for the
bounded scope, not broader compiler conformance.

The agent distribution audit read `plugins/tsparse/skills/tsparse/SKILL.md`,
`SHARED_AGENTS_BLOCK.md`, `COMMANDS.md`, `docs/cli-reference.md` and plugin
metadata. This increment adds no operation, flag, selector, output cap,
failure/exit code, service behavior or editing contract. Therefore no registry
regeneration, plugin version bump, generated Codex package edit or unrelated
guidance churn is warranted. Known `flow_required` retirement and its surfaces
remain N9's responsibility.

The next remaining owner is the **N8c closeout/consumer owner** for Q3/Q5
reachability and the separate weak-target runtime-attribution obligation.
The N8c evidence owner retains the provider-blocked native matrix, missing
cells, unaccepted transport proof and other historical failure observations;
this proof adds no evidence for the fourteen other historical failure cells.
No message check resolves those obligations. Presentation advisories,
optionality/property reread fidelity, binder and test-service advisories, N9,
C-N1, phase V and final gates retain their separate owners. No accepted P5b
work was reopened. No commit, merge or publication of code occurred; only this
run's requested evidence documents are published through Command Center.

**Bounded verdict: PASS for N8c-delivery's selected controls; no product
mismatch found. Broader N8c and capability F are not complete.**


## Round-one optional advice dispositions

The owner reports that the work passed Opus 5.5 xhigh review. This follow-up
changes only the new delivery test and its three documentation surfaces. It
clarifies proof limits and ties the positive text expectation to the renderer's
input; both selected positions already equal their golden location starts.
There is no new product behavior to reproduce, so no artificial RED or compiler
experiment was introduced. The focused product test, format and lint were rerun;
the already-passing compatibility batch and P5b full suite were not repeated.

- **run-192baac9-2eaf-4688-9a90-15ca1dc0c0b0.failure-delivery-proof:round:1:reviewer-1:1 — addressed.**
  The test header and ownership discussion now call root acquisition
  source-predicted, not measured. A whole failure from presentation could be
  observationally identical. No runtime caller or graph-child execution is claimed.
- **run-192baac9-2eaf-4688-9a90-15ca1dc0c0b0.failure-delivery-proof:round:1:reviewer-1:2 — addressed.**
  The positive text expectation reads the golden `location.start.line/column`,
  matching `cli/types.rs::text`. The selector still uses the golden `at` point.
- **run-192baac9-2eaf-4688-9a90-15ca1dc0c0b0.failure-delivery-proof:round:1:reviewer-1:3 — deferred.**
  A durable SHA-256 input binding belongs in shared test infrastructure. This
  repository has no Rust SHA-256 dependency/helper; adding a dependency, a
  platform-specific external command or a local hash implementation for this
  optional follow-up would add unnecessary scope. A later test-infrastructure
  increment should provide a shared hash assertion and bind every consumed
  golden's inputs and source hash. The present follow-up statically checks all
  fourteen records' `inputs[].sha256` and `sourceHash`; all match. This receipt
  does not remove the durable test gap or prove future fixture/golden alignment.
- **run-192baac9-2eaf-4688-9a90-15ca1dc0c0b0.failure-delivery-proof:round:1:reviewer-1:4 — deferred.**
  Prefer a shared typed cell inventory in a later test-infrastructure change
  that migrates both consumers together. This follow-up preserves the accepted
  earlier test. Parsing its Rust source inside the new test would instead add
  formatting-sensitive coupling. The two current lists were checked again and
  agree exactly on ten cells; that is not a durable drift guard.
- **run-192baac9-2eaf-4688-9a90-15ca1dc0c0b0.failure-delivery-proof:round:1:reviewer-1:5 — deferred.**
  The ownership discussion now explicitly records the two public-error schema
  producers and their coordinated maintenance cost. The delivery owner should
  assess a shared serializer separately; production refactoring is excluded by
  the charter's production-changes non-goal. Both producers remain pinned to
  the same expected public object by this proof.
- **run-192baac9-2eaf-4688-9a90-15ca1dc0c0b0.failure-delivery-proof:round:1:reviewer-1:6 — addressed.**
  The test comment and ownership trace now name the actual call chain:
  `query::delivery` → `delivery::failure` → `failure_with`. The doubled blank
  line before the switch closeout section was removed.

Follow-up terminal receipts retain exact command vectors, UTC start/end,
before/after hashes and full terminal responses under `receipts/review-*`.
Times below are UTC on 2026-10-27.

| Receipt | UTC start–end | Run | Result |
| --- | --- | --- | --- |
| `review-focused` | 07:15:29–07:15:36 | `vrun-b33e65a7-3479-4b99-9af3-4f6768945005` | PASS |
| `review-format` | 07:15:51–07:15:53 | `vrun-e3f79f0b-81fa-40d7-8051-cb135b86535e` | PASS |
| `review-lint` | 07:16:13–07:16:15 | `vrun-f8dc00fc-8504-462c-8dd6-3a8c6c682060` | PASS |

The focused run reports one matched file and zero skips. Its raw runner output
records all eleven private services, with unchanged PID/generation and explicit
stop/status/drop checks; `review-follow-up/cleanup.json` confirms their PIDs
exited and their runtimes/fixtures were removed. `static-checks.json` records
the fourteen golden hash checks and exact matrix agreement. `preservation.json`
compares the follow-up's before/after inventory: production, prior tests,
fixtures, compiler/tool assets, distribution surfaces, binary and all original
N8c-delivery receipts are unchanged. Only the new test and the three intended
documents changed; new follow-up receipts are separate. No distribution update,
commit, full Rust rerun or native replay was needed. The review passed on the
original candidate; no independent review of these optional revisions is claimed.

Follow-up test SHA-256: `96d67fe14c072120fbad933f5a943140b8a9e73fc1c335ed134b9ec4d020612c`.
The original reviewed-candidate hash table above remains historical evidence.
The bounded delivery verdict remains PASS; N8c consumer/evidence obligations
and capability F remain open.
