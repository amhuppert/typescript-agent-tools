# N9: retire the obsolete narrowing refusal

Status: bounded N9 implemented and locally validated, 2026-10-27, uncommitted above
`1d203535f29620e7c2c131ac127fafcad05e519f`. This record covers vocabulary,
corpus-verdict policy and guidance only. Capability F is not complete.

## Scope and ownership

The [owner disposition before N9](flow-plan.md#owner-disposition-before-n9-2026-10-27)
governs readiness over older N8c prerequisite prose. N0–N8b, N8d2 and the
recorded P/N8c product proofs are accepted within their scopes. The unmeasured
weak-target caller/phase remains an attribution limit. Matching failure messages
are not runtime attribution. The incomplete native-failure matrix, transport
reproducibility and partial oracle assets remain blocked and unaccepted; final F
closeout owns their disposition. Separate presentation/admission/fidelity,
binder, service and test-infrastructure advisories remain with their owners.

The Ousterhout decision fits `ENVELOPE.md`: this is one operator's local tool;
client/service builds must match. Delete unused vocabulary at its shared owner
rather than introducing a compatibility bridge or another failure decision.
`SemanticFailureReason` remains the closed serde snake_case vocabulary;
`gaps::reason_name` remains exhaustive. No evaluator, fallback, demand schedule,
identity rule, resource policy, service lifecycle or delivery code changes.

## Live inventory and behavioral proof

The before-policy inventory found exactly these executable references:

- `src/analysis.rs`: the `FlowRequired` enum variant.
- `src/project/semantic/gaps.rs`: its exhaustive spelling arm.
- `src/cli/references.rs`: a synthetic formatting example and expected text.
- `tools/native-corpus-comparison.mjs`: the allowed-gap policy, plus its test.

There was no live producer and no `reads.rs::flow_required` helper. After the
change, the only executable-tree mentions are the comparator's negative root
and secondary-cause tests. Fixture/design/evidence mentions describe historical
baselines or the retirement. Frozen observations and prior expected data remain
unchanged.

The test changed first. Both rejection cases failed with **Missing expected
exception**, while the four independent control groups passed. Then the policy
changed from flow-or-JSX to JSX only; all six groups passed without changing the
RED test bytes. An allowed JSX root with allowed JSX causes remains positive.
Wrong exit, omitted causes, non-candidate locations and disallowed recovery
causes now use JSX roots so their safeguards remain independently exercised.
Complete declaration/occurrence range equality, ordered normalization, outcome
checks and whole-query error rejection are unchanged. This is a product corpus
verdict contract, not a TypeScript golden or a C-N1 corpus measurement.

The Rust formatting example now uses `JsxTypingRequired` and a consistent
message; its located and unlocated causes and omitted-count assertions remain.
Compilation is inventory/compatibility evidence, not the behavioral RED.
Already implemented narrowing is proved by the accepted N8/P final-query tests,
rerun by the full Rust gate; no artificial narrowing RED was added. Help and
prose changes have no new behavior to pin, so test-first was skipped for them.

## Remaining failure policy

Only `flow_required` was removed. The other seven unsupported and eleven
invalid/recovery reasons remain in the shared enum, as listed in the current
[reason table](types-design.md#response-examples-and-closed-failures). That table
also restores its previously omitted, already existing `tuple_complexity_limit`
entry; no new reason was added. The five resource/internal reasons remain
unchanged. In particular, `Internal`/`internal_failure` remains a whole failure,
never success, a coverage gap or a replacement refusal. The corpus comparator
permits only `jsx_typing_required` at both root and every secondary cause; its
policy is narrower than the product's gap vocabulary.

## Guidance and distribution

Updated the plugin skill, shared agent block (including the operation summary),
curated `COMMANDS.md`, registry-owned Type help and generated CLI reference.
Use-site `--type --at` follows compiler control-flow narrowing; declaration
selection asks the declaration's type. Member receivers and construction
dependencies share that implemented behavior. Genuine unsupported and
invalid/recovery dependencies and whole resource/internal failures stay explicit.
Checker narrowing does not implement interprocedural runtime value relationships:
`--value-flow`/Part V remains unimplemented.

Updated `types.md`, `types-design.md`, `references.md`, `constructs.md`,
`constructs-design.md`, the native-filter-origins README, and the current F
plan/design status. The related options guide also had one stale excluded-
refinement sentence. The T design now labels its old implementation-baseline
flow admission as historical, updates the current Flow row/reason table/example,
and keeps compiler observations intact. Q5's old flow-gap measurements are
explicitly pre-F; current gap sources no longer include narrowing itself.
The fixture README identifies N2's exact migrations against existing `tsconfig`,
`loose` and `exact` goldens, including normal/expanded and forward/reverse requests.
No-demand paths and bounded display versus identity distinctions are preserved.

The reference was generated only by the documented `write_reference` exception,
then checked through the registered registry test. `COMMANDS.md` was curated
separately because the generator does not write it. No directly affected
standalone distribution harness test was found in the live `tools/*.test.mjs`
inventory; no instruction-text mirror test or changed-scope harness run was added.
The manifest remains **0.1.4**: operation scope/version selection belongs to D,
and no separate phase-N release is selected. The generated Codex package stays
untouched because its pre-commit packaging hook owns regeneration; no commit or
hook ran. Flags, selectors, caps, exits, output channels and service lifecycle
are unchanged, so their implementation and unrelated tests remain untouched.

## Validation receipts

The isolated full Rust suite passed on final production bytes, including every
migration-table Rust target and the accepted N8/P final-query tests. The focused
binary/registry check, format and lint also passed. Exact argv, UTC start/end,
terminal logs and before/after input, test, production and binary SHA-256 hashes
are stored separately per attempt in `.cc/temp/n9-retirement/`. The original
assertion RED is retained independently from GREEN. The full suite reports
three platform skips: non-Unicode saved-plan paths, working directories and
included filenames. The focused binary/registry run reports the saved-plan
case only; neither run counts these as exercised proof.

Service teardown used the existing exact-owner cleanup: PID 12510 belonged to
the full suite's private child configuration and runtime. Scoped stop returned
“no service” after its metadata had been removed; executable/configuration
identity was rechecked before SIGTERM, and exit was confirmed. `service-stop`
and `service-stop-orphan` retain separate timestamped receipts. The unrelated
time-tracker service was left alone. This preserves the existing lifecycle
advisory; it does not repair or certify service teardown.


| Receipt | UTC start → end | Terminal verdict | Run |
| --- | --- | --- | --- |
| comparator-red | 2026-10-27T08:19:32 → 2026-10-27T08:19:34 | RED: 2 assertion failures; 4 controls pass | `vrun-34b3dd91-e271-43e2-bf11-d96a580545ae` |
| comparator-green | 2026-10-27T08:19:54 → 2026-10-27T08:19:56 | PASS | `vrun-6e89dbc5-1b43-45cf-9b63-c707dfa42b94` |
| reference-generator | 2026-10-27T08:21:31 → 2026-10-27T08:23:40 | PASS | documented generator exception |
| binary-registry | 2026-10-27T08:23:54 → 2026-10-27T08:24:19 | PASS | `vrun-518c69e4-6219-494c-a724-25a0d31cc808` |
| rust-full | 2026-10-27T08:24:23 → 2026-10-27T08:32:32 | PASS | `vrun-a14d266c-3c57-4d96-a3ed-57d808c8d48e` |
| format | 2026-10-27T08:32:38 → 2026-10-27T08:32:41 | PASS | `vrun-67f62b89-b247-4535-aca2-e58fb63fda2e` |
| lint | 2026-10-27T08:33:36 → 2026-10-27T08:35:24 | PASS | `vrun-ad7306d6-e7ae-4469-9c2a-cfef38e11c1f` |

Each receipt basename has separate `.json` and `.log` files. The JSON retains
exact argv and per-file SHA-256 before/after. The generator, focused Rust, full
Rust and lint ran serially, with no concurrent build of this worktree's target.
The full-suite input/test/production/binary hash maps are identical before and
after; they also match the final lint receipt. Final binary SHA-256:
`63863c5ba69db3dec67aa045ee888ef6b90eb2675ca6a358f0e1379d9be31f58`.

## Preservation and handoff

`before.json` inventories 93,426 files, including earlier uncommitted source,
fixtures/compiler hooks/goldens, historical evidence and pre-existing `.cc/temp`
assets. `before.diff` and `before.status` retain the initial tracked patch and
worktree inventory. The preservation audit found 93,407 unchanged files,
19 explicitly owned changed files, no missing files and no unexpected changes;
the only new repository file is this record. This includes byte preservation of
all prior expectations, compiler tools/hooks, blocked partial assets, unrelated
production/tests and historical evidence outside the owned documentation.
`invariants.json` additionally proves the RED/GREEN test bytes are identical,
the policy changed only after RED, and the enum, spelling map and comparator
have exactly the intended deletions. The final audit refreshes these hashes after the status edits.
`preserved-groups.json` separately fingerprints the protected source, tests,
fixtures, tools, historical docs, generated Codex package and prior temp assets.

No TypeScript compiler execution, oracle capture, blocked script, missing-matrix experiment,
instrumentation, corpus journey or performance measurement was run for N9.
C-N1 is the next checkpoint and owns fresh corpus correctness/performance using
the unchanged exact native-range comparison. This record makes no broader native
parity, release, advisory repair or F-completion claim.


## Round-one review advice

Round-one review passed, as reported by the owner. All four optional advisories
are addressed in this documentation-only follow-up; no new review of these
refinements is claimed. Advisory IDs share the prefix
`run-c7f75806-71ec-49d6-9e57-bfb76ab84e84.retire-flow-reason:round:1:reviewer-1:`.

| Advisory suffix | Disposition | Revision |
| --- | --- | --- |
| `1` | addressed | The constructs design now says narrowing adds no demand on paths that deliberately skip typing. This preserves the consumer evidence's specific source-proven paths without claiming an acquisition trace or demand-free narrowing generally. |
| `2` | addressed | The historical T introduction now supersedes only admission restrictions and flow refusals. It explicitly retains the depth-2000 error boundary, OutputLimit precedence, Shared caching schedule and function-end reachability operations. |
| `3` | addressed | Shared agent guidance, the plugin skill, COMMANDS and the types guide now state that interprocedural runtime value relationships are not implemented, without advertising a nonexistent flag or an internal plan label. The internal F design and plan retain Part V terminology. |
| `4` | addressed | The fixture README names the saved profiles `tsconfig`, `loose` and `exact`, matching the test and golden filenames. No expectation data changes. |

Verification uses a focused prose review, exact replacement checks, `git diff
--check` and before/after hashes under `.cc/temp/n9-retirement/review-followup/`.
Production, tests, comparator, fixtures/goldens except this README, generated
CLI/Codex surfaces, binary and previous N9 receipts remain unchanged. The earlier
Rust and engine results remain the production proof; no behavior tests or engine
checks were rerun for these prose-only changes. Test-first is inapplicable here.
The charter's distribution and bounded-acceptance invariants continue to govern;
C-N1, blocked native evidence, separate advisories and Part V remain open.
