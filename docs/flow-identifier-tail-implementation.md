# N8d2: complete identifier tails after flow-limit recovery

Status: implemented and uncommitted above `1d20353`, 2026-10-26. Validation
receipts below bind this increment to the tested bytes. Round-one review passed,
as reported by the run owner. The optional advice dispositions below change only
documentation and follow-up ownership; no new runtime validation or engine-gate
result is claimed for this prose-only revision. Capability F remains incomplete.

The operating envelope is the local single-operator CLI and per-project service
in `ENVELOPE.md`. The governing sources are `AGENTS.md`, the N8d2 charter and the
accepted [N8d1 evidence](flow-identifier-tail-evidence.md). That evidence remains
historical proof of the original mismatch; its proof-only scope did not govern
this explicitly authorized production correction. No archived N8d1 receipt or
compiler hook was changed.

## Ownership and input contract

`reads/reference.rs::flow_type_of_reference_completion` remains the one owner
of `getFlowTypeOfReferenceEx`'s disabled-state and attachment decision. Its new
internal `FlowAttachment` input distinguishes:

- `Lookup`: read the captured or checker-created reference's own attachment via
  `reference_flow_node` / `flow_node_of_node`.
- `Resolved(Some(flow))`: use that explicit bound or created flow identity.
- `Resolved(None)`: attachment resolution is complete and absent; with analysis
  enabled, return the declared type without interpreting or looking up a flow.

Already-disabled analysis takes precedence over every input, returning recovered
native errorType before lookup or the declared-type fallback. The admitting
wrapper still admits the completion in exactly one place.

`check_identifier_completion` passes the already-selected optional attachment
from `value_reference_flow(file, anchor, in_type_query)` as `Resolved`. It reads
the shared completion into its existing `NativeSequence`, then completes its
unchanged non-null conversion, operation-target question, automatic/used-before-
assigned handling and compound-assignment conversion. Initial-type setup and
assignment-kind order are unchanged. There is no identifier absence early return
and no duplicate native-disabled decision.

Keeping a second disabled check and assigning a value instead of returning would
have repaired these cases but retained duplicated knowledge. Reusing the former
optional input unchanged would have silently converted resolved absence into a
lookup request. The sum type hides the decision in the existing complete
operation and makes the caller meanings visible without mode booleans or a new
helper callers must remember (Ousterhout information hiding and complete
operations). The separate `read_flow_inner_completion` errorType early-out is
unchanged, as are the interpreter, threshold 2000, budgets, reason vocabulary,
messages and admission policy.

## Live caller migration and compatibility selection

The search covered `FlowReferenceQuestion`, both `flow_type_of_reference` entry
points, `value_reference_flow` and `flow_node_of_node` before production edits.
Every existing construction retained its old meaning; only the identifier's
new route changes acquisition completeness.

| Caller | Previous meaning → explicit input | Selected public controls |
| --- | --- | --- |
| `reads.rs` identifier | resolved optional bound flow → `Resolved` | `type_flow_identifier_tail`, `type_flow_limits`, `type_identifier_completion`, `type_query`, `type_capture_flow`, `type_alias_conditions` |
| `access.rs` (two sites) | reference attachment → `Lookup` | `type_access`, `type_flow_properties`, `type_property_inference` |
| `indexed_access.rs` | captured access attachment → `Lookup` | `type_indexed_access`, `type_flow_identity`, `type_flow_evolving` |
| `reads/before_use.rs` | created static initialization reference attachment → `Lookup` | `type_before_use`, `type_flow_properties` |
| `reads/narrowed.rs` (two sites) | optional location-flow override; absent override looks up pattern/function attachment → `Some` maps to `Resolved(Some)`, `None` to `Lookup` | `type_identifier_completion` correlated binding/parameter reads |
| `type_checks/classes.rs` | created constructor reference attachment → `Lookup` | `type_class_expression_checks`, `type_flow_properties` |
| `signatures/predicates.rs` (two sites) | explicit created condition flow → `Resolved(Some)` | `type_flow_predicates` inferred predicates |
| `variables.rs` admitting wrapper | synthetic destructuring reference attachment → `Lookup` | `type_destructuring_dependencies` |
| `this.rs` admitting wrapper | captured `this` attachment → `Lookup` | `type_this_expressions`, `type_query` |

These 17 Rust files form the explicit compatibility batch. Other than input
construction and imports, the existing semantic consumers were not rewritten.

## Genuine RED and GREEN

The immutable N8d1 reproduction was promoted to
`tests/type_flow_identifier_tail.rs`. Its task-specific output writes were
removed; the test explicitly counts all 16 sources × two profiles × two
expansion modes and now asserts native healthy summaries as well as `Found` and
no issues. Source generation and original 32 source/profile rows are unchanged.

Before production edits, the registered single-file run failed only on the eight
missing final index causes: dependent × 2000/2001 × strict/loose × expansion
false/true. The exact RED source is archived as `receipts/red-source.rs`, with its
hash checked against the pre-run manifest. After the owner correction, the same
file and assertion passed, before formatting and attachment controls were added.

The original 32 healthy calls return `number`, `string | number`, or `string` as
the pinned native matrix specifies. All 32 limit calls remain whole
`InvalidSemantic/error_type` failures; expansion never produces a partial graph.
The initializer stays primary (`flow.ts:2004:18` at 2000 guards), the receiver
stays the first later cause (`2005:11`), and the dependent index now follows
(`2005:20`). Every cause has `error_type`; paths, primary positions, ordered cause
positions and absent omitted-causes metadata remain exact. The test checks both
2000 and 2001, as well as the healthy 1999 and flat-4000 controls.

One attempted GREEN failed to compile due to a duplicated import in the
mechanical migration. That import was removed; this failed attempt is retained
and is not counted as behavioral RED or GREEN.

## Native attachment controls

Pinned compiler: TypeScript 7.0.2, commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`.
`binder.go` assigns identifiers their current flow; `bindChildren` clears that
field when current flow is unreachable. The product's `binding/flow.rs::bind`
and `clear_unreachable_flow_field` port those same rules. `collect.rs` copies
`Capture::read` into each lexical reference; `value_reference_flow` returns that
captured optional attachment. Thus a read after `return` in the same function
is a supported resolved-absent identifier, including type-query and alias reads.
No blanket equivalence of the lexical and syntax lookup APIs is assumed.

The narrow `flow-identifier-attachments/cases.json` fixture and
`type-flow-identifier-attachments-oracle.test.mjs` add eight input-contract
controls, each in strict/loose mode. Every row compares fresh ordinary hook and
API queries, pins the exact native summary/errorType and diagnostic codes, and
saves complete generated inputs and results under
`.cc/temp/type-flow-identifier-attachments/`. No new compiler instrumentation,
transport experiments or checker priming is used.

| Control | Native result and public obligation |
| --- | --- |
| Attached local in a string guard | `string`, healthy |
| Same local after return | declared `string | number`, healthy |
| `typeof` operand after return | declared `string | number`, healthy value question |
| Imported alias after return | declared `string | number`, healthy |
| Imported alias `typeof` operand after return | declared `string | number`, healthy value question |
| Element-assignment receiver after return | `number`; ordinary index acquisition still completes |
| Same absent receiver with `MissingIndex` | native receiver remains `number`, TS2304 and acquired index errorType; product is whole located `InvalidSemantic/unresolved_symbol` at the index, no later causes |
| Reachable initializer reaches depth 2000 before absent receiver/index | native errorType, TS2563; product keeps initializer primary, then receiver and index causes; disabled state precedes resolved absence |

The promoted Rust file adds 32 final `Project::type_of` calls for these eight
controls, again expansion off/on, on top of the original 64-call regression.
Native expectations were verified before adding these assertions.
`disabledAbsentTarget` is a second case changed by this fix: the old identifier's
already-disabled return would have retained only `[receiver]` as later causes,
where the corrected tail acquires `[receiver, index]`. This conclusion follows
from the preserved pre-fix source; this added case had no separate RED run. Its
native expectation and post-fix final result were tested. The other added rows
are compatibility controls, without a separate RED claim.
An initial oracle setup attempt omitted the existing diagnostic-cache observation
switch required to expose acquisition rows. It was corrected without changing
compiler instrumentation or expected outcomes; both attempt receipts remain.

The attachedLocal/absentLocal/absentTypeQuery comparison distinguishes a
narrowing attachment from the declared-type fallback in the selected local
positions. absentAlias and absentAliasTypeQuery are compatibility checks only:
the imported mutable value is never narrowed, so their `string | number` answer
would be the same with or without an attachment. They do not independently
distinguish alias attachment states. A guarded attached/after-return alias pair
is deferred to the binder compiler-proof owner below.

Source reading establishes resolved absence after return, but these
non-automatic declaration results do not independently distinguish no flow node
from an attached unreachable flow node; both can produce the declared type.
Whether that distinction changes automatic-declaration TS7034/TS7005 diagnostics
is an unverified binder question, not a defect established by this increment.
These controls prove their final outcomes and the selected tail continuation,
not every identifier syntax, every binder state or arbitrary lookup equivalence.

## Oracle promotion and evidence preservation

The original dedicated oracle still asserts all 32 rows, observed/plain hook
acquisition equivalence, exact ordinary diagnostics and API summaries. Its only
change is the writable root:
`.cc/temp/n8d1/native-matrix` →
`.cc/temp/type-flow-identifier-tail/native-matrix`.
The live-consumer search found no other maintained reader of the old literal;
historical audit commands, frozen evidence and receipts were left intact. New
receipt consumers use the new path. Neither the opt-in marker implementation in
`tools/type-oracle.mjs` nor its earlier unrelated changes were modified.

## Validation receipts

All checks ran serially through registered `cctl` commands, with explicit files
for scoped runs. `.cc/temp/n8d2/receipts/` contains exact argv, UTC start/end,
terminal outputs and before/after SHA-256 manifests for every attempt. The
starting diff and file hashes preserve provenance above the earlier uncommitted
work; `increment.patch` isolates this change for review. Each run's before/after
input manifests agree.

| Receipt / scope | Run | Result |
| --- | --- | --- |
| `red`: Original 64-call reproduction | `vrun-e43937c8-66c7-4a9a-904e-31d6988e4610` | Expected RED: exactly eight missing index causes |
| `green`: First owner-fix attempt | `vrun-cffd049d-8beb-441e-af0f-49f1316ca5bc` | Compile failure: duplicate import; corrected |
| `green-fixed-import`: Same original single file | `vrun-f972d7e2-bad6-4733-bb60-3f7cdf0702e8` | GREEN; zero skips |
| `attachments-native`: New narrow ordinary oracle setup | `vrun-6f8b5488-cdc1-4d8f-ad14-7cf119089622` | Observation field unavailable; corrected request switch |
| `attachments-native-observed`: Eight ordinary attachment cases, strict/loose | `vrun-f3aeda47-95ce-4605-806a-fe8a3483beed` | Pass; one test, zero skips |
| `green-attachments`: Promoted Rust file with all 96 calls | `vrun-12652453-9d7e-4d19-a17f-3c349e1d25ec` | Pass; zero skips |
| `format`: Registered Rust format check on final Rust bytes | `vrun-0c50b3c8-b326-49bc-89b1-32acfabc3207` | Pass |
| `rust-compatibility`: Explicit 17-file Rust batch | `vrun-8c81bd85-af49-4a4f-a2bd-e5fd7d71ec7d` | Pass; zero skips |
| `oracle-relocated`: Relocated original 32-row ordinary oracle | `vrun-b7766f95-42f6-489a-9bef-adcecde697b4` | Pass; one test, zero skips |
| `oracle-compatibility`: Explicit three-file ordinary oracle batch | `vrun-1b554f01-d061-4766-b9c6-4a448621fcbd` | Pass; eight tests, zero skips |
| `rust-full`: Isolated full Rust suite | `vrun-b4b22be2-e557-433b-9f0c-642cbcba22ba` | Pass; three existing filesystem-platform skips |
| `lint`: Registered all-target Rust lint | `vrun-65e942e1-92a3-4e57-91b5-74cbeb2c5008` | Pass |

The dedicated original-file commands were
`cctl validate run test --queue-if-busy --require-match -- tests/type_flow_identifier_tail.rs`
for both RED and GREEN. Compatibility and oracle invocations list individual
files after `--`; the full gate is
`cctl validate run test --scope full --queue-if-busy`. The precise argument
arrays, start/end timestamps and full outputs (including failed attempts) are
in each named receipt's `.json` and `.out` files. Fresh ordinary compiler
inputs/results are archived under `receipts/ordinary-oracles/`, with a separate
SHA-256 inventory. These copies preserve N8d2's evidence across later test runs.
The three full-suite skips concern non-Unicode saved-plan paths, working
directories and included filenames, which this filesystem cannot create.

Final process inspection found one private reference-test service from the full
suite (PID 526), with its test runtime metadata already removed. A scoped
`--references-stop` returned “no service”; the exact executable/configuration
identity was then checked and that orphan was stopped with SIGTERM. Both cleanup
commands have timestamped, source-bound receipts (`service-stop` and
`service-stop-orphan`); a final process snapshot confirms it exited. This is
cleanup of the registered test's service, not a compiler-failure experiment or a
change to process handling.

## Invariant audit and remaining owners

`receipts/invariant-audit.json` and the saved caller/failure-owner inventories
record concrete checks against the starting candidate:

- **native-ownership:** exactly one disabled-state check, in the shared owner;
  byte comparison preserves identifier setup and everything from non-null
  conversion through the rest of `reads.rs`, including the valid flow-operation
  errorType early-out and interpreter.
- **attachment-meaning:** explicit `Resolved(read_flow.flow.map(Into::into))`;
  source-order assertion places disabled recovery before attachment dispatch and
  declared fallback. Source inspection identifies the absent inputs; public
  controls check their final outcomes, continued tail acquisition and disabled
  recovery. The attachment-state discrimination limits above remain explicit.
- **whole-failures:** admission/model/budget/message files retain their starting
  hashes; original and added final-query tests assert whole failure, exact
  reasons, primary locations, ordered causes and omission metadata.
- **behavior-proof:** the promoted RED source hash matches the pre-run manifest;
  the saved failure reports exactly eight cause omissions, followed by GREEN
  on the same file. Later formatting and compatibility additions retain all
  original rows and assertions.
- **bounded-change:** all 353 N8d1 historical files are byte-identical, including
  the archived reproduction; every other pre-existing file outside the named
  owner migration, oracle path and status documents is unchanged. The original
  oracle diff is exactly its writable path. All registered runs terminated,
  with stable input hashes and no overlapping validations. Final process
  inspection found no remaining validation/compiler/private-service processes.

Only documentation was finalized after the full Rust/lint gates; the final
production and test hashes still match those gates. No runtime check was
repeated for those prose-only edits.

External guidance was inspected against the actual result. This is acquisition
completeness under the existing whole-failure contract; no operation, flag,
selector, cap, public failure code, service behavior or editing contract changed.
`SHARED_AGENTS_BLOCK.md`, the plugin skill, generated Codex package, command
registry and references therefore retain their earlier bytes.

The old evidence's output-path advisory is addressed here. Its human-readable
later-cause wording advisory remains assigned to **P diagnostic/display**:
first reaching depth 2000 and encountering already-disabled analysis still share
the existing wording; this increment does not claim that advisory fixed.

Remaining capability F owners are unchanged:

- **N8c closeout:** blocked/unaccepted native-failure and transport proof,
  evolving-switch disposition and failure relocation/consumer/channel proof.
- **P:** remaining diagnostic/presentation and generic obligations, including
  later-cause wording and the recorded Q4 early-admission follow-ups.
- **N9:** retire `flow_required` and update distribution guidance at that time.
- **C-N1:** final corpus performance, including identifier target and
  constructor/static inference costs.
- **Part V and final gates:** conservative value-flow implementation and proof.
- Existing optional **N6**, **N7b** and **N7a** proof follow-ups remain with their
  respective owners (nested logical assignments, nullable-only constructor
  recovery, expando refusal).

These are charter non-goals, not missing pieces of the bounded tail correction.
No commits, merges or new workflows were created, and no shell jobs were detached.


## Round-one optional review advice

Round-one review passed, as reported by the run owner. All advisory ids below
have prefix
`run-69bf16d1-3d33-42d1-8761-d1619edcf13e.identifier-tail-fix:round:1:reviewer-1:`.
This follow-up changes this record and the concise plan/design status only.
Production, tests, fixtures, original validation receipts and N8d1 evidence
remain unchanged. Test-first and runtime reruns do not apply to these prose-only
changes. Preservation hashes and the documentation diff are saved separately in
`.cc/temp/n8d2/review-advice-round1/`.

| Advisory id suffix | Disposition | Action or follow-up owner |
| --- | --- | --- |
| `1` | **addressed** | Corrected the classification of disabledAbsentTarget: it is another case changed by the fix, with later causes changing from receiver alone to receiver then index. Preserved the distinction between source-derived pre-fix behavior and the separately executed original eight-case RED; no separate RED is claimed for this added case. |
| `2` | **deferred** | Owner: **binding/flow.rs bindChildren compiler-proof follow-up**, alongside advisory 4. Added an explicit limitation: the two alias rows test compatibility, not attachment discrimination. A future narrow ordinary TypeScript 7.0.2 control should compare the same imported mutable alias inside a typeof string guard and after return in that guard, for ordinary and typeof-operand reads in strict/loose profiles, then pin final Project outcomes. The accepted explicit-input contract does not depend on alias lookup equivalence, so no test expansion is included in this documentation follow-up. |
| `3` | **deferred** | Owner: **test-service/harness lifecycle**, starting at tests/support/service.rs::Service::drop and reference-service tests. Use the preserved full-suite and cleanup receipts to investigate teardown of child-configuration services. Add a lifecycle reproduction that starts the relevant service(s), drops the fixture and verifies process exit; stop and await every owned service before removing runtime metadata, then verify an isolated full suite leaves no private service. The observed orphan is assigned for correction; its root cause is not claimed proven. N8d2's orphan was already stopped. |
| `4` | **deferred** | Owner: **binding/flow.rs bindChildren compiler-proof follow-up**. This remains an unverified question. Compare ordinary pinned-compiler results and TS7034/TS7005 diagnostics for automatic declarations in reachable and unreachable positions, establishing absent versus unreachable attachment semantics from the compiler source. If a mismatch is established, start a separate final-outcome RED and correct the existing binder owner. Do not infer a binder defect or add a workaround in identifier completion from these non-automatic controls. |

These are optional follow-ups, not reopened N8d2 acceptance gates. The charter's
bounded identifier-tail mission governs this increment; test-service lifecycle
repair and a separate binder semantic investigation stay with those owners.
The existing capability F owners listed above, including P's later-cause wording
advisory, remain unchanged.
