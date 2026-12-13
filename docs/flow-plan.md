# Capability F: implementation plan

## Current status

**2026-12-13 · Validated locally on Linux, unreleased.** [D](#d-completion)
closed on `4f62216`. The [final report](flow-final-validation.md) records
the receipts, per-request decisions and limits. Earlier directions and
verdicts below are historical.

- **N.** Use-site narrowing passed the [member policy](flow-acceptance-policy.md)
  and [Linux checkpoint](flow-corpus-checkpoint-linux.md#the-restated-gate),
  including BackendModelInfo and settled RSS.
  [N-gen](#n-gen-2026-12-03-annotated-generator-signatures) closed the
  generator annotation refusal. After the [pre-D investigation](flow-pre-d-investigation.md)
  the user chose the [P1a fix](#p1a-generic-instantiation-of-keyof-unions-2026-12-12)
  and deferred P1b's missing secondary diagnostics. The [historical N8c
  native failures](#owner-disposition-before-n9-2026-10-27) remain unverified.
- **V.** The six value-flow requests met the direct and warm limits with
  quiet starts and cooldowns. The [loaded misses](value-flow-t30-9-evidence.md#warm-service)
  stand. Production retains FIFO after [T30-10](value-flow-t30-10-evidence.md).
  [C-V1](value-flow-c-v1-evidence.md) predates
  [O1's fixes and accepted imprecisions](#o1-lost-flow-obligations-closed-accepted-ones-recorded)
  and [further array summaries](value-flow-summaries-v4h3-evidence.md).
  The [model assumptions](flow-design.md#examined-universe) still apply.

## Historical direction, approved 2026-10-28

Prioritize the remaining functionality and resume Phase V with V1's library/CLI
vertical slice. The [acceptance policy amendment](flow-acceptance-policy.md),
activated in Alignment charter version 2, governs all remaining F checkpoints:
warm member-reference ceilings are 7,000 ms for annotated-member and
contextual-member, and 4,000 ms for jsx-member. Direct member limits remain
1.5× the corresponding C-N0 observations; cold initialization is separate.
All non-member requirements and the 2,471,798,784-byte settled-footprint ceiling
are unchanged. The BackendModelInfo construction-search timing breach remains
an unresolved final-validation obligation and does not block development.
Per-generation semantic caching remains deferred. No commit, merge or release
is authorized.

C-N1 and Capability F remain incomplete. Earlier failed verdicts, stop
statements and thresholds below are the chronological record of prior policy;
they do not override this amendment or authorize rewriting historical evidence.
The remaining V2–V8 and D obligations stay assigned to their existing increments.

## Implementation and checkpoint history

Status: reviewed 2026-10-25 at revision `1d20353`. It sequences the
[F design](flow-design.md) using the [evidence](flow-design-evidence.md).
Tasks N0–N7 are done and uncommitted (each has a status line below), N3
including its review follow-up, N5 as its compiler proof (N5a) and
implementation (N5b), and N7 as N7a and N7b; checkpoint C-N0 is recorded.
N8 is split into N8a (semantic consumers) and N8b (CLI/service refresh).
N8a's public-query proof is done, uncommitted, with a green baseline and no
production change. Both Fable review rounds and engine format/lint passed;
optional review refinements and their validation are recorded in the evidence.
N8b's compiler, CLI/service and remaining consumer-read proofs are complete,
uncommitted, with green integration baselines and no production change;
its round-one engine format/lint and Fable xhigh review passed. All three
optional review items are addressed; the refinement single-file check and
six-file batch passed with zero skips (evidence, N8b review round 1).
P0's bounded display-reduction proof/design passed Opus review. P1a extracts
the diagnostic preparation owner, with validation/review status in the evidence;
P1b now implements public-summary reduction and its exact P0 migrations;
[dedicated evidence](flow-p1b-evidence.md) records the candidate, passing
12-file Rust/three-file oracle batches and final full Rust gate (three
filesystem-platform skips).
Its round-one blocking Opus 5.5 xhigh review passed; advisory dispositions and
validation of subsequent edits are recorded in the dedicated evidence.
N8c1 remains unaccepted after its provider-blocked run was cancelled. The
[switch evidence record](flow-switch-boundary.md) audits saved observations
separately from the now implemented, verified and uncommitted **N8c-facts**
ordinary correction: 91 positive requests and ten product-only whole-failure
controls, with the explicit compatibility batches and full Rust passing. Its
formatting acceptance finding is fixed; registered format and the single
regression rerun passed. Round-two Opus 5.5 xhigh review passed. The optional
advice follow-up adds only an ownership comment, with registered format and
full Rust passing again; dispositions are recorded in the switch evidence.
Blocked experiments are not resumed or certified.
N8d2 now implements the bounded identifier-tail correction, with explicit
resolved attachment absence, final-query RED/GREEN and serial compatibility
proof in the [implementation record](flow-identifier-tail-implementation.md).
Round-one review passed; the documentation-only advice dispositions and named
follow-up owners are recorded there. Capability F remains incomplete.
P2b, P3b, P4b and P5b now implement the bounded diagnostic, property,
signature and enum-summary continuation corrections. Their dedicated
implementation records below retain validation, review and fidelity limits.
**N8c-delivery now passes its bounded product proof**, uncommitted: the ten
existing failures in three Q4 modes, direct/service delivery, file output and
fourteen positive controls. The [dedicated record](flow-switch-delivery-evidence.md)
retains the actual baseline, receipts and limits. Round-one review passed;
optional advice dispositions and follow-up validation are recorded there.
**N8c-consumers also passes its bounded product proof**, uncommitted: 56 tests
cover acquired whole failures and deliberate filter/key-only no-demand paths
across eight profiles. Opus 5.5 xhigh review passed with no blocking findings;
all four optional advisories were addressed, and the final focused check,
format and lint passed. The [consumer record](flow-switch-consumer-evidence.md)
distinguishes measured outcomes from source-based explanations.
The owner disposition below accepts these product gates for N9 while retaining
the unmeasured internal caller and blocked native work as explicit evidence
limits. **Bounded N9 is implemented and validated, uncommitted**. C-N1 has now
completed its bounded measurement with a **failed checkpoint**: member reason/range
failures and five warm-service timing breaches; Q5 and settled memory are blocked.
[Checkpoint evidence](flow-corpus-checkpoint.md) returns the gate to the owner;
phase V is stopped. The [retirement record](flow-retirement-evidence.md)
records comparator assertion RED/GREEN, binary/registry and isolated full Rust
passes (three filesystem skips), format/lint and preservation. F remains incomplete.
**C-N1a is implemented and validated, uncommitted (2026-10-27)**; the owner
reports round-one blocking Opus 5.5 xhigh review passed. Its optional advice
dispositions and remaining proof limits are recorded in the evidence.
The [async annotation evidence](flow-async-annotation-evidence.md) records the
native operation, both minimized corpus dependencies, genuine public assertion
RED/unchanged-expectation GREEN, explicit compatibility batches and final
isolated full Rust (three filesystem-platform skips), format and lint.
Contextual JSX classification, member-query performance and a later C-N1 attempt
remain separate; the failed C-N1 verdict and Part V stop are unchanged.
**C-N1b is implemented (2026-10-27); the owner reports round-one blocking
Opus 5.5 xhigh review passed.** The evidence records all four optional advice
dispositions and the subsequent documentation-only refinements; no fresh review
of those refinements is claimed.
The source-owned Pending recipe now retains its typed reason through evaluation.
The minimized corpus-shaped member prelude, type and construction queries have
final assertion RED and identical-expectation GREEN; 16 dedicated tests include
exact direct/service JSON/text delivery. The explicit native/Rust compatibility
batches, isolated full Rust (three established filesystem-platform skips), format
and lint pass. [Evidence and receipts](flow-contextual-jsx-evidence.md) record the
bounded parent matrix, public reachability limits, source hashes and preservation
checks. No new corpus attempt occurred: C-N1 remains FAILED and Part V stopped.
Member-specific performance diagnosis is the next owner-selected work; the later
labeled C-N1 attempt must still satisfy every original gate.
**C-N1c diagnostic is complete (2026-10-27); regression attribution remains
inconclusive. The owner reports round-one Opus 5.5 xhigh review passed; all six
optional advisories are addressed in documentation.** The fixed 17 requests
reproduced all historical bytes/exits on one stable service. Sampling locates member-call
prelude work; [evidence](flow-member-performance-diagnosis.md) recommends a bounded
request-local acquisition census. No production changed and no corpus gate passed.
C-N1 remains FAILED, Q5/settled footprint blocked and Part V stopped.
**C-N1d census complete (2026-10-27); historical causation remains inconclusive.**
All 26 current-source baseline/instrumented requests preserve complete outputs
and exits; all 13 request-local traces reconcile and repeat exactly by case.
At the counted call-resolution owner, each distinct root enters absent once;
repeated entries hit existing cache states. Temporary source edits are exactly restored. The
[evidence](flow-member-acquisition-census.md) records declaration-scan and rescan
work and recommends a bounded lookup-identity census at the existing declaration
owner, paired with containing call roots. The owner reports round-one Opus 5.5
xhigh review passed. Three documentation advisories are addressed; actual-build
compiler identity capture is deferred to the next authorized build. No
optimization is selected or fresh review of the clarification revisions claimed.
C-N1 remains FAILED, Q5/settled footprint blocked and Part V stopped.
**C-N1e complete:** the temporary exact-key declaration candidate index preserved
all 26 raw outputs/exits/signals and passed both explicit six-file compatibility
batches. Warm Q3 wall time improved 0.65–7.25% (4.09% across six requests), with
5,122,320 accounted representation bytes (including inferred header growth). The [experiment report](flow-declaration-index-experiment.md)
recommends **inconclusive / retain the scan**: modest, uneven gains in one ordered
matrix do not select a permanent optimization. Source/test hooks are restored;
restored release build, corpus/process preservation and final format/lint are
recorded in the report. The owner reports round-one Opus 5.5 xhigh review passed;
four optional advisories are addressed and baseline layout measurement is deferred.
The report clarifies unrun lib tests, shared candidate consumers, historical
timing context, inferred header accounting and cached-image relocation. C-N1
remains FAILED, Q5/settled footprint blocked and Part V stopped.
The evidence for C-N0 and N0–N4 is archived in
[flow-n0-n4-evidence.md](flow-n0-n4-evidence.md).

Historical reviewer selection (user update, 2026-10-26): **Opus 5.5 at xhigh**
was selected for P0 and subsequent adversarial reviews. Earlier Fable review
findings and receipts remain historical evidence.

Current selection (user update, 2026-10-29): Claude reached its usage limit
during V3i's blocking review without producing a verdict. Use **Astra at
xhigh** for remaining Capability F implementation and independent validation
seats. This supersedes the provider selection above and in older task text;
it preserves their contracts and historical results. The frozen V3i Astra
continuation and its [evidence](value-flow-v3i-evidence.md#astra-continuation-and-review-handoff)
govern the current continuation. No commit, merge or release is authorized.

## Rules for every task

- **Red, green, refactor.** Write the behavior-level test first, at the
  `Project` result (`Project::type_of`, `Project::references`,
  `Project::constructs`, `Project::value_flow`) or the CLI, never at a private
  helper. Run it and confirm it fails *for the missing behavior* (the assertion
  on the expected TypeScript or value answer), not on an import or setup
  error. Make it pass with the minimum code, then refactor with tests green.
- **One file in the loop.** During red/green, run only the single test file:
  `cctl validate run test --queue-if-busy --require-match -- tests/<file>.rs`,
  or `cctl validate run harness-test --queue-if-busy --require-match --
  tools/<file>.test.mjs`. Never `cargo test` directly. The one exception is
  the documented reference generator,
  `cargo test --test cli_registry -- --ignored write_reference`, run only when
  no other build of this worktree's `target/` is active, and followed by the
  registered `tests/cli_registry.rs` run.
- **Checkpoints use explicit batches.** Each task lists its batch. Do not use a
  changed-scope harness run after editing `SHARED_AGENTS_BLOCK.md`,
  `COMMANDS.md` or `ENVELOPE.md`: it selects all ~353 harness files and can
  exceed an hour on a fresh worktree. Rust test runs must not overlap another
  build of `target/` (build-stamp and service tests race).
- **Expected answers come from the pinned compilers.** Every new or migrated
  expectation cites a committed golden produced by a `tools/type-*-oracle.test.mjs`
  run of TypeScript 7.0.2, or, for value relationships, a hand-reviewed
  expectation that the dynamic oracle (task V2) has checked for soundness. Never
  take an expectation from this tool's output, and never write a test that
  accepts either the old or the new behavior.
- **Migration discipline.** A test that expects `flow_required` keeps its
  current assertion until the first task after which the product produces its
  exact TypeScript answer; that task changes the assertion to that answer and
  nothing else. Task N9 deletes the reason, which makes any remaining
  expectation a compile error.
- **Probes are throwaway.** Exploratory compiler or product probes live under
  `.cc/temp/`, are labeled throwaway in any document that cites them, and
  never stand in for a committed oracle test.
- **Wrappers come from the run's worktree.** A registered run takes
  `CommandCenter.json` and the wrapper it names from the worktree it runs in
  (receipt `origins`; corrected in HK, 2026-12-03, after an earlier belief
  that they came from canonical main), so edits to `scripts/validate/*` and
  the registration take effect there at once, as `tools/*.mjs` edits do.
- **Final gates** (before merge): `format`, `lint`, the full `test` and
  `harness-test` (in the explicit batches of task D), and `semantic`.

## Prerequisites

| ID | Prerequisite | How |
| --- | --- | --- |
| P1 | Pinned compilers | Canonical `.cache/compiler-oracles` (filled automatically by the registered wrappers) and the Go source at `.cache/typescript-go-7.0.2`, commit `2bd066d…` (verified by `pinnedGoSource`). |
| P2 | Frozen Command Center corpus for checkpoints | Copy, without modifying the source, the isolated snapshot recorded in `fixtures/types/command-center/aa484f4-2026-10-12/snapshot-provenance.json` (currently under the `…-f03075` worktree's `.cc/temp/command-center-aa484f4-corpus`) to this worktree's `.cc/temp/command-center-aa484f4-corpus` with a copy-on-write clone that preserves symlinks (`cp -cR` on macOS). `tools/native-corpus-journeys.mjs` verifies the copy's revision and tracked cleanliness and fails otherwise, but its input-hash check (`verifyCapturedInputs`) hashes the captures' absolute paths under the *original* snapshot prefix, so it does not prove the copy's bytes: verify the copy independently against the original, the commit, the dependency inventory and every captured input remapped to the new prefix, and bracket each checkpoint's measurements with that check (evidence, C-N0). If that worktree is gone, regenerate the snapshot from what the provenance records: an independent `git clone --no-hardlinks` of `sourceRoot` (`/Users/alex/github/command-center`) detached at `aa484f422f00dfb64967d2008fac3c4f9a92538e`, plus a copy-on-write copy of the recorded dependency tree and generated inputs, checked against the recorded inventory hashes. |
| P3 | A release binary for measurements | The registered `benchmark-build` or `native-corpus-journeys` build; measurements record the binary hash. |

## Phase N: TypeScript-compatible use-site refinement

### N0. Compiler goldens for every F family

*Thesis: the pinned compiler's answers exist, per option profile, before any
production change.*

- **Owns:** `fixtures/types/flow-families/` (new: `cases/*.ts`, `globals.d.ts`,
  `tsconfig.json` strict, `loose.json`, `exact.json`, `unchecked.json`,
  `nocheck.json`, `legacy.json` with `target: ES2021` and
  `useDefineForClassFields: false`, and `expected-<profile>.json`);
  `tools/type-flow-families-oracle.test.mjs` (new).
- **Cases** (one marker per read, `/*#name*/`; each case in its own function
  or file, so its read's flow path crosses no other case's guards and a red run
  fails on its own missing branch, not an unrelated refusal): the evidence probe-1 rows;
  the masked divergences (`containsref`; the function-expression continuation
  of `containsMatchingReference` for `const`, `using` and `await using`
  declarations, with `var` and `let` controls that must *not* continue;
  `nonnull` under strict and loose; `forin` including its optional-chain form;
  the auto default branch); unrelated reads
  after `instanceof`, `in`, predicate and assertion conditions (evidence
  probe 1b); `[Symbol.hasInstance]`, private `#x in`, `in` with a missing
  global `Record` (a `noLib` case), `in` on a union with optional and
  index-signature members; `is`/`this is`/`asserts`/`asserts is` with matching,
  non-matching, optional-chain and discriminant arguments, and the `any` with
  `Object`/`Function` exception; inferred predicates (`filter`, `find`, a
  predicate through a boolean alias, `{}` and unconstrained `T`); evolving
  arrays (push, unshift, element assignment with numeric and non-numeric
  keys, `length`, joins, loops, `for … of`, finalization at a condition) and
  auto `let` in branches, loops and closures; `getFlowTypeInConstructor` and
  static blocks (nullable-only assignments, private names, `declare`);
  property used-before-assignment; definite assignment of captured and
  uncaptured `let`; flow depth 1,999/2,000/2,001 on a narrowing chain.
- **Proof:** for each profile, `typeOracle` summary and `errorType`, plus the
  hook's `referenceFlow` row (`sameDeclared`, `sameInitial`) and diagnostic
  codes, frozen to `expected-<profile>.json`, as
  `tools/type-native-flow-continuation-oracle.test.mjs` does. Do not combine
  `inspectFlowNodes` or `inspectReachability` with the always-on `flow.go`
  patches (evidence, oracle pitfall).
- **Also:** for every migrated test listed in N2–N7 whose fixture lacks a
  golden for the migrated marker, add the marker to that fixture's existing
  oracle test, so each migration cites a fresh compiler answer.
- **Validation:** `cctl validate run harness-test --queue-if-busy --require-match -- tools/type-flow-families-oracle.test.mjs`,
  then each touched existing oracle test file, one per run.
- **Done when:** every case has a frozen answer in every profile, and the
  goldens are committed.
- **Status (2026-10-25):** goldens frozen and verified (evidence, "N0"). The
  fixture also has `no-record/`, `jsx/` and generated `depth/` projects and
  five more profiles (`implicit`, `nullable`, `uninitialized`, `catchany`,
  `unset`) for the design's option rows; later tasks select rows by case file
  (`cases/parity.ts` is N1's `parity` tag). `fixtures/types/presentation-jsx/`
  is the control for N2's `type_presentation.rs` replacement dependency.

### Checkpoint C-N0: baseline on the corpus (before N2)

Run the registered `cctl validate run native-corpus-journeys` and record its
report. With the P3 binary, measure directly on the frozen corpus: the four
recorded `--constructs` targets (`ApiError`, `BackendModelInfo`,
`PortableMcpConfig`, `SpecRevision`: time, peak RSS, sites, gaps by reason),
the three corpus `--references` journeys (gaps by reason, established
occurrences) and the five `--type` roots (time). Append the numbers, binary
hash and host load to the evidence document under "Implementation
measurements".

### N1. Close the silent skips

*Thesis: every flow arm follows its compiler function or refuses explicitly;
the reads TypeScript leaves at their declared type already return it.*

- **Depends on:** N0.
- **Owns:** `src/project/semantic/evaluation/reads.rs` (`Node::Assignment`
  arm: `containsMatchingReference` with its function-expression continuation
  through `syntax::is_var_const_like_flags`; new
  `containsMatchingReference`/`getReferenceRoot` beside
  `is_or_contains_matching_reference_completion`; the non-null-parent rule in
  `read_flow_completion`), and the doc-comment names of the inline ports in
  `reads.rs`, `reads/switches.rs`, `reads/equality.rs` and
  `source/assignments.rs` (including `getTypeOfDestructuredSpreadExpression`).
  The unreachable arm's `convertAutoToAny` is observable only with auto types,
  so it is ported in N5 with its red test; N1's checklist records it as
  pending there.
- **Red:** `tests/type_flow_parity.rs` (new) reads the N0 goldens tagged
  `parity`. Before the change: `containsref` and `nonnull` fail with
  `flow_required` while TypeScript answers their declared types.
- **Green:** port the branches above. With the gate still present these reads
  now return their declared types, which the gate admits.
- **Refactor:** record a per-arm parity checklist (each arm of
  `read_flow_inner_completion`, each `narrow_*` function, each switch and
  equality branch) against its `flow.go` function and line, with the N0 marker
  that covers it, appended to the evidence document. Any arm found to skip a
  branch either gets that branch here or, if it belongs to a later family,
  an explicit `flow_required` refusal at the branch. The exception is
  `for … in`: its correct answer is a changed type the gate would refuse, so
  N2 ports it with its red test, and N1 records it as pending there.
- **Validation:** `tests/type_flow_parity.rs`; then the batch
  `tests/type_basic_flow.rs tests/type_reads.rs tests/type_loop_cache.rs tests/type_switch_flow.rs tests/type_flow_identity.rs tests/type_flow_limits.rs`.
- **Done when:** the checklist covers every arm and the batch passes unchanged.
- **Status (2026-10-25):** done, uncommitted (evidence, "N1"). The audit
  also corrected three ported arms (the `hasOwnProperty` false branch, the
  switch optional-chain containment's demand order, the exhaustive-switch
  cache after an interruption) with reproductions in `cases/parity.ts` and
  `jsx/cases.tsx`. `getReferenceRoot` moved to N5: its only compiler caller
  is `isEvolvingArrayOperationTarget`. The implementation review showed that
  the ported non-null rule turned the unported `for … in` branch's nullable
  antecedent into an admitted declared type (`nonnullForin`: TypeScript
  `never`), so the branch now refuses explicitly (`for_in_non_null_target_completion`)
  in every profile until N2 ports it, instead of answering from its antecedent.

### N2. Remove the admission gate

*Thesis: a completed read is exactly `getFlowTypeOfReferenceEx`'s result;
unported families still refuse.*

- **Depends on:** N1.
- **Owns:** `reads.rs` (delete the gate at `:1235-1263`, the `admitted`,
  `literal_base_admission`, `regular_expression` fields of `ReadState`, and the
  `for … in` branch of `getTypeAtFlowAssignment`), `reads/reference.rs`
  (collapse `flow_type_of_reference_with_admission_completion` into
  `flow_type_of_reference_completion`; drop `admitted` from
  `FlowReferenceQuestion`), `reads/invocations.rs` (`admitted_literal_base`),
  and every caller that passes `admitted`: `access.rs`, `this.rs`,
  `variables.rs`, `indexed_access.rs`, `type_checks/classes.rs`,
  `reads/before_use.rs`, `reads/narrowed.rs`, `signatures/predicates.rs`.
- **Red:** migrate, per the table below, each test whose answer the gate alone
  withheld; the `tests/type_flow_parity.rs` rows for `forin`,
  `forinOptionalChain`, `nonnullForin` (N1's explicit refusal is the
  reproduction) and `widenedlet`.
- **Green:** delete the gate and port `for … in` in place of N1's refusal: a
  recursive antecedent read, `finalizeEvolvingArrayType` and
  `getNonNullableTypeIfNeeded`, keeping `for_in_non_null_target_completion`
  as the branch test.
- **Special migrations:**
  - `tests/type_flow_parity.rs` (N1): every row whose answer is a changed type
    is asserted as the gate's refusal and each `FOR_IN_READS` row (`forin`,
    `forinOptionalChain`, `nonnullForin`) as the for-in refusal in every
    profile; each becomes its TypeScript answer and `FOR_IN_READS` is deleted.
    The `widenedlet`, `nonnullNever`, `containsrefUnreachable` and
    `continueConst*` rows are already there, and the `depthContinuation1998`
    gate row of `the_expando_continuation_is_one_recursive_invocation` becomes
    its `string`.
  - `tests/type_presentation.rs`: its partial-child fixtures need a different
    deliberately unsupported dependency (a JSX attribute in a `.tsx` file or a
    generator body); replace `FLOW_MESSAGE` and the wire JSON's `reason`
    accordingly. The test's subject is partial presentation, not flow.
  - `tests/type_mixed_alias_variables.rs`: drop the generic-message assertion
    with the rows that now succeed.
  - `tests/type_flow_identity.rs` (`binaryIdentity`): the expected answer comes
    from the hook with a non-colliding `symbolIDPrefix`, under the documented
    identity difference; add that request to its oracle test in N0.
  - `tests/type_switch_properties.rs` (`:242`, `:282`): remove the trailing
    FlowRequired cause; the primary `UnresolvedSymbol` failure stays.
  - `tests/type_elaboration.rs`: `compoundReadonly` becomes
    `InvalidSemantic`/`error_type`, as its golden's `errorType: true` says.
  - `tests/constructs.rs`, `tests/constructs_cli.rs`: the two `flow.ts` gaps
    become sites; the CLI header becomes `coverage partial (3 gaps: 2
    unsupported_semantic_form, 1 overload_recovery)`, taken from the
    `expected-tsconfig.json` construction rows.
- **Validation:** each migrated file alone during red/green; then the batch of
  every file in the N2 rows of the table.
- **Done when:** the gate and its plumbing are gone and every N2 row asserts
  its TypeScript answer. That includes N1's `for … in` refusal: it is replaced
  by the port, and `forin`, `forinOptionalChain` and `nonnullForin` assert
  their compiler answers in every profile (the `loose` and `nullable` ones,
  which the refusal withholds, are the declared types). Every
  `tests/type_flow_parity.rs` row now asserted only as a refusal by message
  and line asserts its exact TypeScript answer instead.
- **Status (2026-10-25):** done, uncommitted (evidence, "N2"). The gate and
  its plumbing are gone (`ReadState.admitted`, `literal_base_admission` and
  `regular_expression`, `FlowReferenceQuestion.admitted`,
  `ReadInvocations.admitted_literal_base`, the expression cache's
  `regular_reference`, and the `access_reference_flow_completion` and
  `flow_type_of_reference_with_admission_completion` wrappers), and
  `for … in` is ported (`ReadWork::ForIn`). Every parity row, every
  `cases/definite.ts` row and every `depth/` row (1,999/2,000/2,001 guards,
  both 4,000 chains, the continuation) asserts its golden in all eleven
  profiles. Two deviations from the table
  below, both from the red runs: four files scheduled for N3 and N7 became
  exact here and were migrated (their reads cross only gate-only consumers);
  and the seven long `type_switch_properties.rs` rows needed an untruncated
  compiler display, added to their oracle as `untruncatedSummary`.

### N3. Predicate narrowing

*Thesis: declared, inferred and assertion predicates narrow as TypeScript does.*

- **Depends on:** N2.
- **Owns:** `reads/predicate_narrowing.rs` (new: `narrowTypeByTypePredicate`,
  `getNarrowedType`, `getNarrowedTypeWorker`, the request-local `narrowedTypes`
  map in `ReadCache`); `reads.rs` (`Node::Call`/`ReadWork::Assertion` and
  `narrow_call_condition_completion` call it instead of refusing).
- **Red:** `tests/type_flow_predicates.rs` (new) over the N0 predicate rows in
  every profile; migration of the `crossPredicateCall` row of
  `tests/type_alias_conditions.rs`. (`tests/type_predicate_eligibility.rs`
  became exact in N2: inferring a body predicate needs no
  `narrowTypeByTypePredicate`. It stays in the batch as a regression check.)
- **Validation:** the new file; then the batch with
  `tests/type_predicate_eligibility.rs tests/type_alias_conditions.rs tests/type_reads.rs`.
- **Done when:** no predicate path refuses.
- **Status (2026-10-25):** done, uncommitted (evidence, "N3"). Both refusals
  are gone; `reads/predicate_narrowing.rs` owns `narrowTypeByTypePredicate`,
  `getNarrowedType` (with the union-keyed `narrowedTypes` cache) and
  `getNarrowedTypeWorker`, including its `checkDerived` branches for N4; the
  existing `getTypePredicateArgument` owner gained its `this` branch, and
  `IsNullableType` has one owner. Every row of `cases/predicates.ts`,
  `inferred.ts` and the predicate rows of `unrelated.ts`, `recovery.ts` and
  `consumers.ts` assert their goldens in all eleven profiles, with two
  located exceptions: `assertsAnyObject` needs `narrowTypeByInstanceof` (N4),
  and `predicateKeyPropertyUnknownKey` has TypeScript's narrowed type but not
  its display, because the product's summary omits `typeToTypeNode`'s
  `getReducedType` (a presentation defect outside F, recorded with pinned
  counterexamples). `crossPredicateCall` asserts `number`. The review
  follow-up (evidence, N3 "Review follow-up") added
  `predicateUnknownReferenceFalse`, `predicateRepeated` (a within-request
  `getNarrowedType` cache hit) and `recoveryPredicateTypeRepeated`, and
  renamed `predicateUnknownFalse` to `predicateUnionFalse`. The goldens were
  recaptured from the pinned compiler; their only changes are those rows,
  that rename and two input hashes. The oracle, this task's test file and
  batch, format and lint pass on the current bytes; no production code
  changed. `recoveryPredicateTypeRepeated` reaches no cache hit: its first
  narrowing returns the declared type and the branch label stops. A row that
  pins a recovered hit (preferably `isMissingType(value) &&
  isMissingType(value)`), and two inaccurate case-file comments, wait for the
  next refresh that touches those case files. That is more likely the
  presentation follow-up or a later family than N4 (evidence, N3 "Review of
  the follow-up").

### N4. `instanceof` and `in`

*Thesis: `instanceof`, `in` and private `#x in` narrow exactly, and reads that
only cross such conditions are no longer refused.*

- **Depends on:** N3 (`getNarrowedType`).
- **Owns:** `reads/instanceof.rs` (new), `reads/in_keyword.rs` (new),
  `reads.rs` (`narrow_condition_completion` dispatch in the compiler's order),
  `access/private.rs` (`getSymbolForPrivateIdentifierExpression`),
  `globals.rs` (`getGlobalRecordSymbol`).
- **Red:** `tests/type_flow_instanceof_in.rs` (new) over the N0 rows, including
  the unrelated-guard reproductions of evidence probe 1b and the missing-`Record`
  control.
- **Also (from N1):** the `in` missing-type branch's false facts are
  `EQUndefined` (`TypeFacts::EQUAL_UNDEFINED`), the same facts N1 corrected in
  the `hasOwnProperty` branch; a `switch (true)` clause and an inlined alias
  condition reach the same dispatch.
- **Validation:** the new file; then the batch with
  `tests/type_expression_operators.rs tests/type_equality_flow.rs tests/type_flow_parity.rs`.
- **From N3:** call `narrowed_type_completion` with `check_derived: true`
  rather than a second narrowing path, and reuse the global `Object`/`Function`
  identity helper (`is_global_object_or_function_completion` in
  `reads/predicate_narrowing.rs`, made `pub(super)`) for
  `narrowTypeByInstanceof`'s `any` exception. `assertsAnyObject` and the
  `instanceof`/`in` rows that `tests/type_flow_predicates.rs` lists as N4's
  become exact here (evidence, N3 "What this proves and what remains").
- **Done when:** the early `instanceof`/`in` refusal is gone.
- **Status (2026-10-25):** done, uncommitted (evidence, "N4"). The refusal is
  gone; `reads/instanceof.rs` owns `narrowTypeByInstanceof` and
  `getInstanceType`, `reads/in_keyword.rs` the `in` arm,
  `narrowTypeByInKeyword`, `isTypePresencePossible` and
  `narrowTypeByPrivateIdentifierInInExpression`; both use N3's
  `getNarrowedType(checkDerived=true)`, and `instanceof` the existing binary
  `getEffectsSignature`. `getSymbolForPrivateIdentifierExpression` moved whole
  into `access/private.rs`, where the symbol-at-location recipe and the flow
  caller share it, and `globals.rs` gained `getGlobalRecordSymbol`. Every row
  of `cases/instanceof.ts`, `cases/in.ts` and `no-record/cases.ts`, and the N4
  rows of `unrelated.ts`, `recovery.ts`, `consumers.ts` and `predicates.ts`
  (`assertsAnyObject`), assert their goldens in all eleven profiles through
  `tests/type_flow_instanceof_in.rs` and `tests/type_flow_predicates.rs`; no
  N4 row has a later-family dependency or the presentation exception. The
  flow-families goldens were refreshed from the pinned compiler for eight
  `switch (true)` and alias route rows, which existing fixtures lacked, and
  that refresh also took N3's deferred recovered cache-hit row
  (`recoveryPredicateTypeCacheHit`) and the two comment corrections. Review
  round 1 found that `instanceofEmpty` returns before `getInstanceType` (the
  library's `Function` is not a function object), so five more rows, again
  captured from the pinned compiler, pin the empty object instance type and
  the false-branch exception for empty and non-object instance types.

### N5. Automatic types and evolving arrays

*Thesis: `let x;` and `let a = []` evolve exactly as TypeScript evolves them,
with `noImplicitAny` on and off.*

N5 is two increments: N5a pins the compiler answers that distinguish each
rule, and N5b ports the family against them. N5 is done when N5b's
completion condition holds.

#### N5a. Compiler proof

- **Depends on:** N4.
- **Owns:** `fixtures/types/flow-families/cases/evolving.ts` (appended rows)
  and the refreshed `expected-*.json` goldens; no production code and no Rust
  test.
- **Status (2026-10-26):** done, uncommitted (evidence, "N5a"). The 31 N0
  rows were mapped to the pinned operations; 39 rows were appended where no
  row distinguished a rule's wrong result (70 reads in the file, 302 per main
  profile). The rule-to-marker matrix, the per-profile expectations, the facts
  no `Project` query can observe and the N5b handoff are in the evidence. The
  draft `tests/type_flow_evolving.rs` is under `.cc/temp/n5a/`, outside the
  test tree.

#### N5b. Implementation

- **Depends on:** N5a, N2.
- **Owns:** `model.rs` (the evolving-array object type, interned by element
  `TypeId`, with its lazily completed final array type, request-local),
  `reads/evolving.rs` (new: `getEvolvingArrayType`,
  `getElementTypeOfEvolvingArrayType`, `isEvolvingArrayTypeList`,
  `addEvolvingArrayElementType`, `getFinalArrayType`, `createFinalArrayType`,
  `isEvolvingArrayOperationTarget`, `isEmptyArrayAssignment`), `reads.rs`
  (the `Node::Assignment` automatic branch, the `Node::ArrayMutation` arm,
  `flow_branch_union_completion`, `finalize_evolving_array_type`, the
  operation-target result in `read_flow_completion`, the `checkIdentifier`
  automatic tail, and the `Node::Unreachable` arm through the existing
  `members.rs` `convert_auto_to_any`), and `getReferenceRoot` beside
  `reference_candidate` (`getReferenceCandidate`), the existing wrapper
  traversal owner (moved from N1; `isEvolvingArrayOperationTarget` is its only
  caller). Existing owners are reused, not copied (evidence, N5a "Handoff").
  The unreachable arm's conversion is not observable through an identifier
  read (the automatic tail converts a still-automatic flow type to the same
  answer); N7's raw `this.p` reads (`flow_type_of_property_completion`) are
  where it becomes observable.
- **Red:** install `tests/type_flow_evolving.rs` from the N5a draft (all 70
  `cases/evolving.ts` rows, exact in every profile); in
  `tests/type_flow_predicates.rs`, `recoveryEvolving` and `recoveryAuto`
  replace `Elsewhere { task: "N5" }` with a per-profile expectation from their
  goldens (a located `UnresolvedSymbol` recovery failure in the nine
  `noImplicitAny` profiles, including `recoveryAuto`'s error-typed result, and
  exact `any[]`/`never[]` and `any` in `loose`/`implicit`), never one that
  accepts either answer; migrations of `automatic-read` (`tests/type_reads.rs`),
  `automatic-type`/`automatic-value` (`tests/type_query.rs`) and
  `automaticRead` (`tests/type_intrinsic_undefined.rs`), each replacing that
  test's current `flow_required` assertion with its golden answer, never added
  beside it. Each fails today on `flow_required` in its `noImplicitAny`
  profiles.
- **Validation:** each file alone during red/green; then the batch with those
  files, `tests/type_flow_parity.rs`, `tests/type_flow_instanceof_in.rs` and
  `tests/type_loop_cache.rs`.
- **Done when:** the five evolving/automatic refusals are gone (the
  `checkIdentifier` tail, the automatic assignment, `ArrayMutation`, the
  branch union and finalization), the unreachable arm converts, and every row
  above asserts its golden.
- **Status (2026-10-26):** done, uncommitted (evidence, "N5b"). The five
  refusals are gone and every row asserts its golden, except four `implicit`
  pairs inside a `push`/`unshift` call with no applicable overload, which
  assert the request prelude's located `OverloadRecovery` (their goldens
  carry TS2345; `tests/type_checking_prelude.rs` pins that prelude). Two
  appended `recovery.ts` rows and the oracle's `errorTypeNodes` pin the
  two-dependency order, and an appended `compoundEvolving` row (71 rows)
  pins a compound assignment's evolving antecedent. Deferred: an evolving
  antecedent that a switch narrower inspects, where TypeScript 7.0.2 itself
  panics (evidence, N5b). Owner ruling (2026-10-26): the fresh-request
  prelude and its failure semantics are preserved, and `PreludeOverload` is
  the fixed expectation for exactly those four `implicit` cells; every other
  cell keeps its pinned outcome.

### N6. The binder's `Pending` node

*Thesis: every non-top-level logical expression binds with its enclosing
targets; the graph has no `Pending` node.*

- **Depends on:** N2.
- **Owns:** `src/project/binding/flow.rs` (`bind_logical`, `Node`),
  `reads.rs` and `reads/reachability.rs` (delete the `Pending` arms).
- **Red:** `tests/type_flow_logical_targets.rs` (new): reads inside logical
  expressions under each parent `isTopLevelLogicalExpression` excludes — `if`,
  `while`, `do`, `for` and conditional-expression conditions, a logical parent,
  an optional chain's receiver, each through parentheses and `!` — with N0
  goldens. If one reaches `Pending`, it fails with `flow_required` and the
  missing parent binding is ported in this task.
- **Green:** when none reaches it, replace the branch with an internal
  invariant failure ("a non-top-level logical expression has enclosing
  targets") and delete `Node::Pending`.
- **Validation:** the new file; then `tests/type_flow_parity.rs tests/type_flow_continuation.rs`.
- **Status (2026-10-26):** done, uncommitted (evidence, "N6"). The baseline
  was green: all 26 `cases/logical.ts` rows matched their goldens in every
  profile before any production change, so no RED is claimed and no parent
  was ported. The source inventory shows each excluded parent role sets the
  pair before binding the child, for logical binary and logical assignment
  expressions alike. `bind_logical` now `expect`s the enclosing pair,
  `Node::Pending` and both interpreter arms are deleted, and the batch also
  ran `tests/type_optional_reads.rs`, `tests/type_optional_calls.rs`,
  `tests/type_capture_flow.rs` and `tests/type_flow_evolving.rs`. No
  golden, binding rule or failure vocabulary changed. Deferred (Fable review
  advice): a golden nesting a logical assignment under an excluded parent,
  an optional regression control for N8 or a corpus pass; N6 needs none,
  since the target rule does not inspect the operator.

### N7. Properties: before-use and constructor/static inference

*Thesis: `this.p` reads before assignment and unannotated properties assigned
in constructors and static blocks have TypeScript's types.*

- **Depends on:** N5 (auto types), N2.
- **Done when:** N7a and N7b are both complete and no property path refuses.

#### N7a. Property reads before assignment

This small increment completes the already-computed
`getFlowTypeOfAccessExpression` result in `access.rs`: after the diagnostic
prerequisites for a property used before assignment, return the declared
property type. It does not implement automatic property inference.

- **Owns:** the before-assignment refusal in `access.rs`.
- **Red:** new `tests/type_flow_properties.rs` uses all 26 `properties.ts`
  markers in source order (24 planned, plus the two N7a appended; see
  status; N7b appended ten more, so the file now has 36). Its ten before-use/control rows (`beforeUse` through
  `staticInitializerBeforeUse`, then `beforeUseNarrowed` and
  `beforeUseCompound`) assert their exact goldens in every profile; the
  sixteen preceding inference rows are explicitly owned by N7b, not accepted
  as either old or new answers.
- **Validation:** the new file alone during red/green; then it and
  `tests/type_before_use.rs`, `tests/type_class_expression_checks.rs`,
  `tests/type_class_heritage_checks.rs`, `tests/type_access_anchors.rs` and
  `tests/type_flow_evolving.rs`. The first three became exact in N2 and
  remain regression controls.
- **Done when:** the ten rows match the compiler, the access refusal is
  gone, and diagnostic dependencies retain their failure identity.
- **Status (2026-10-26):** done, uncommitted (evidence, "N7a"). The RED
  failed on `flow_required` in exactly `beforeUse` and `beforeUseBranch` in
  the eight profiles with both strict options; the branch now acquires the
  symbol display and returns the declared property type. A probe showed the
  eight rows could not tell the declared type from the flow type without
  `undefined`, and that the compound target's order was unpinned, so two rows
  were appended to `properties.ts`, captured and verified (`beforeUseNarrowed`,
  `beforeUseCompound`); the file now has 26 markers, ten of them N7a's.
  The Fable review's dispositions follow in the evidence.

#### N7b. Constructor and static-block inference

Plan this increment after N7a using the native operations and their actual
source/synthetic-reference owners, with compiler probes before filling gaps
in the fixture matrix.

- **Owns:** `variables.rs` (the `PropertyInference::AutomaticFlow` arm,
  now `Constructor`/`StaticBlocks` → `getFlowTypeInConstructor`/
  `getFlowTypeInStaticBlocks`, ported in `access.rs` beside
  `flow_type_of_property_completion`), source recipes in
  `source/variables.rs`, and synthetic `this` references in
  `reads/reference.rs` (including private names).
- **Red:** migrate the sixteen inference rows of
  `tests/type_flow_properties.rs` (`ctorBranches` through `staticDeclare`,
  each `Elsewhere { task: "N7b" }` after N7a) and the six `FlowRequired`
  markers of `tests/type_property_inference.rs` outside `implicit-any.json`
  (their answers are the ones `tools/type-native-property-inference-oracle.test.mjs`
  checks); migrate `recoveryConstructor` in `tests/type_flow_predicates.rs`
  (`Elsewhere { task: "N7" }`) to its fixed per-profile result: the located
  error-typed `MissingItem` recovery failure (TS2304, acquiring
  `recoveryConstructorItem`) in the nine `noImplicitAny` profiles and exact
  `any` in `loose` and `implicit`, never either answer in one profile. Add
  any missing rule-distinguishing compiler rows, including the inherited N5
  obligation to find an observable raw `this.p` proof of unreachable
  automatic conversion (do not claim an unchanged summary proves it).
- **Validation:** each changed test file alone during red/green; then their
  batch with N7a's before-use controls and the evolving/reference regressions
  affected by the actual implementation.
- **Done when:** the inference refusal is gone, all 36 current property rows
  (26 before N7b's ten controls) and the recovery/migration rows have pinned
  final-query outcomes, and the native synthetic-reference and recovery order
  obligations are covered.
- **Status (2026-10-26):** done, uncommitted (evidence, "N7b"). The REDs
  failed only on `flow_required`: twelve inference rows in the nine
  `noImplicitAny` profiles (the other four never reach a constructor or
  block), the six `type_property_inference.rs` markers, and
  `recoveryConstructor` in the nine profiles. The source recipe now carries
  the constructor or ordered static blocks, `access.rs` ports both
  operations over a created `this.name` access through
  `getFlowTypeOfProperty`, and every migrated row asserts its golden. Probes
  found that a static block's return flow runs back through earlier module
  code (the binder treats blocks as immediately invoked), that a private
  name matches by its `#` text, and that a computed name uses the binder's
  internal name; ten controls were appended to `properties.ts`, captured and
  verified (36 markers). One, a property read inside its own assignment,
  is the compiler's circular resolution (TS7022, `any`), which the product's
  established policy reports as the located `CircularType` failure; the
  harness's `CircularExcept` pins that per profile. The inherited raw `this.p` conversion has no
  distinguishing public query (evidence, N7b, with the source argument and a
  mutation that leaves every row green). The last `flow_required` producer
  is gone and its private helper was removed for lint; the public reason
  and its guidance stay for N9. The Fable review's dispositions follow in
  the evidence.

### N8. Consumers end to end

*Thesis: references, construction sites and the CLI/service see exact narrowed
types, and refresh after an edit changes them.*

- **Depends on:** N3–N7.
- **Owns:** tests only, plus any consumer defect they expose (fixed at its
  owner, with its own reproduction first).
- **Increment boundary:** N8a and N8b are separate one-context workflows.
  N8b's brief is written after N8a, using its actual results. These are
  integration controls: start with the public-query tests and record the
  baseline honestly. If N3–N7 already make a control pass, add its proof
  without inventing a behavior fix or a failing-first claim.

#### N8a. Semantic consumers

- **Proof:** `tests/flow_consumers.rs` (new), using the existing main
  `flow-families/expected-<profile>.json` goldens in all eleven profiles.
  `Project::references` at `drawCircle` must return the golden's exact
  origin/occurrence groups: its declaration and the three uses whose
  receivers narrow through `instanceof`, a predicate and a discriminant.
  Outcome and member coverage are `complete`, with no gaps.
- **Construction proof:** `Project::constructs` at `ConsumerOptions`, with
  the default target-key universe, must return the golden's target,
  alternatives, sites, contextual types and missing-property facts. The
  three narrowed callee/receiver literals are sites; the other examined
  literal is not. Counts are derived from the full golden inventory
  (currently 13 literals, 4 examined, 3 sites); coverage is complete.
- **Verified premises (2026-10-26):** all eleven main goldens retain
  `members` and `constructs` with these results and no demand failures.
  `tools/type-flow-families-oracle.test.mjs` checks the member hook against
  `memberOracle` and freezes construction facts. N7b verified the current
  goldens in `vrun-a5cbc618-b95c-4129-a78d-e7d5391f5e4e` (44/44).
  `src/project/mod.rs` routes these public operations through
  `semantic/mod.rs`'s fresh request-local evaluator to `reference_search.rs`
  and `constructs.rs`; `find_references` is lexical and is not this proof.
- **Validation:** first the new test file alone; then the explicit batch
  `tests/flow_consumers.rs tests/member_references.rs tests/constructs.rs tests/type_flow_predicates.rs`.
  Reuse the current frozen oracle evidence if inputs do not change. Any
  newly discovered behavior fix needs its own pinned reproduction and the
  affected owner's regression tests. Do not grow this increment into a new
  compiler-family capture or CLI/service change.
- **Status (2026-10-26):** consumer proof done, uncommitted (evidence,
  "N8a"). Both public-query tests passed on the existing N7b code in all
  eleven profiles: exact ordered member groups and construction records,
  complete/no-gap coverage, and inventory-derived counts. No production
  change or RED is claimed. The single-file baseline
  `vrun-0f57fd8b-a763-47d0-a74e-65e8f885958a` and the explicit four-file
  batch `vrun-365d63c4-de06-403c-9676-0d94e62cc576` passed with zero skips.
  All 112 recorded oracle inputs match N7b's verified hashes; review added
  transitive module coverage (118 files total), with the six added modules
  also equal to the initial N8a workspace snapshot and HEAD. Round-one
  Fable xhigh review and engine format/lint passed. Optional advice added
  shared test-only construction mapping, explicit member filter/unsearched
  assertions and a comment explaining aggregated oracle diagnostics. The
  final four-file refinement batch
  `vrun-2e89bbc5-4ef1-4b1c-a19d-44e2f0a2ca02` passed with zero skips; the
  evidence also records the corrected test-import compilation failure.
  Round-two Fable review and engine format/lint passed. Its sole optional
  advice added a doc comment explaining direct inclusion of the shared
  adapter; executable test code is unchanged. No full Rust run is claimed.
  The live `type_flow_predicates.rs` table has six exact consumer reads and
  three `Elsewhere { task: "N8" }` rows, contrary to the brief's nine-read
  premise. They remain unchanged: N8a proves the semantic operations,
  including the discriminant member use and narrowed callee construction;
  direct type-read coverage of those three rows is deferred to a later
  proof pass, not a condition of this bounded consumer increment.

#### N8b. CLI and service refresh

- **Compiler proof first:** add a small `fixtures/types/flow-cli/` fixture
  and `tools/type-flow-cli-oracle.test.mjs`. Its two source states have a
  `string | number` parameter read inside a `typeof value === "string"`
  guard, then the same read with that guard removed. Preserve the read's
  position with whitespace in the edited state. Verify the exact assembled
  temporary project in strict and loose profiles: `string` before removal,
  `string | number` after, and the latter unchanged after an unrelated
  included module changes. These are new proof inputs to be established by
  N8b, not claims of an existing golden. Use the same source/configuration
  assets in the Rust test; no production checker serves as the oracle.
- **Lifecycle proof:** `tests/flow_cli.rs` (new), through
  `support::service::Service::both`, using disposable fixture copies and a
  private service. `--type --at` has identical status/stdout/stderr bytes in
  service and direct mode at each state. Repeating an unchanged query
  preserves generation 1. Removing the guard publishes generation 2 and
  returns the declared type. Changing the unrelated included module
  publishes generation 3 while preserving the query answer; repeating that
  query does not publish another generation. No service restart substitutes
  for refresh. Cover JSON and text delivery of the found answer, exit 0.
- **Failure delivery:** reuse the unchanged `flow-families/jsx` fixture's
  `jsxNarrowed` and `jsxIndependent` rows in its strict profile. The first
  is a located `jsx_typing_required` failure, exit 1, in both entries; its
  JSON error goes to stdout and text diagnostic to stderr. The independent
  narrowed read still returns the golden's `string`, exit 0, before and
  after that refusal in the same service generation. Native's healthy
  `Element` result is evidence for the source, not an admitted product JSX
  answer. Preserve the existing refusal policy.
- **Close N8a's type-read deferral:** change only
  `receiverViaDiscriminant`, `drawViaDiscriminant` and `calleeNarrowed` from
  `Elsewhere { task: "N8" }` to `Exact` in `type_flow_predicates.rs` and
  verify their existing goldens across all eleven profiles. No recapture is
  needed if the existing oracle inputs remain unchanged.
- **Verified premises (2026-10-26):** `tests/support/service.rs` exposes
  byte comparison, service status and `generation`; its drop stops its
  private service. `ProjectSession::execute` validates before answering and
  `reload` increments generation only after successful publication.
  `src/cli/types.rs::answer` returns 0 for found; `delivery.rs::failure_code`
  returns 1 for unsupported semantics, and `failure_with` retains the
  semantic reason/path/position. `source.rs::expression` refuses the JSX
  element at its own span. The existing JSX and three deferred consumer
  rows are present in the verified eleven-profile goldens.
- **Validation:** new oracle test alone, then each changed Rust test file
  alone; final explicit batch
  `tests/flow_cli.rs tests/flow_consumers.rs tests/type_flow_predicates.rs tests/type_cli.rs tests/project_service.rs tests/reference_session.rs`.
  Baseline-green integration coverage requires no invented behavior fix.
  A real defect gets its own failing reproduction and owner-focused
  regression checks. Engine format/lint follow; no full Rust suite is
  claimed unless an actual shared production change warrants and receives
  it.
- **Still deferred:** N6's optional logical assignment under an excluded
  parent and N7b's optional nullable-only constructor with a consumed
  recovery are later compiler-proof controls, not requirements of N8b.
  N7a's expando refusal controls also retain their later owner.
- **Status (2026-10-26):** implementation proof complete, uncommitted
  (evidence, "N8b"). The new strict/loose lifecycle oracle passed 2/2 with
  zero skips (`vrun-7fa025ca-f1d5-440d-ac5c-5642bc18b09e`). Both Rust
  single-file baselines passed: `type_flow_predicates.rs`
  (`vrun-a8c8e37e-c1af-4d9c-8f33-2f8bb9643eed`) and `flow_cli.rs`
  (`vrun-884a793f-8289-4e6e-b9ca-01715e7f1eb9`). The explicit six-file
  batch passed (`vrun-7232affd-2832-4476-a00b-4c63f235744c`), zero skips.
  One service per strict/loose project observes 1→2→3 and unchanged reuse;
  both delivery formats and the located JSX refusal/healthy continuation
  are asserted. All nine consumer reads now use `Exact` in all eleven
  profiles. The existing oracle inputs match N8a's expanded 118-file
  manifest; no recapture or production fix was needed. Round-one engine
  format/lint and blocking Fable xhigh review passed. The three optional
  items were addressed: timestamped command receipts, a derived JSX span
  length and an expanded predicates manifest. The single-file refinement
  run `vrun-50e82781-e8d1-4679-aef8-61739a084d8c` and six-file batch
  `vrun-2245de43-8b13-4f63-9e1e-0824d0830e49` passed with zero skips.
  Full receipts and invariant checks are under
  `.cc/temp/n8b/receipts/`. Owner acceptance audit confirms the refined
  candidate's second-round format/lint checks also passed; the run succeeded
  as `run-52567673-57a1-470a-9707-59f6bfa7d568`. The second round had no new
  reviewer seat; the first-round Fable verdict and completed advisory
  dispositions stand (`.cc/temp/n8b-owner-audit.json`).

#### Next small workflows after N8b acceptance: presentation reduction

**P0 — settle display reduction's demand and recovery contract.** N3's first
fix was withdrawn because reduction acquired missing-global recovery while
formatting otherwise healthy primitive intersections under `noLib`. Resolve
that concrete premise before prescribing a production patch. This bounded
workflow changes compiler-proof scaffolding and documentation only, uses
Ousterhout and blocking Opus 5.5 xhigh review, and ends with a small P1 plan.

The owner has verified the existing policy: `docs/types-design.md`'s
"Invalidity follows data dependencies" rule and its presentation contract
require an encountered invalid recovery dependency to fail the whole type
query, even if the compiler continues to a healthy-looking display. P0 must
not introduce a display-only recovery filter. Compiler output and the
product's admission outcome are separate columns in its proof matrix.
This settles the policy; which native display operations acquire which
dependencies still needs direct evidence.

Verified implementation premises: `presentation.rs::summary` serves Q4
`present`, Q5 `bounded_summary`, recursive children, substitution bases and
graph labels. `summary_at` decides child precedence before formatting;
`summary_origin` currently re-enters `summary`. The existing
`evaluation/structure.rs::reduced_type_completion` owns `getReducedType`,
including cache installation and recovery sequencing; its admitting wrapper
is `reduced_type`. The existing `evaluation/native_display.rs::diagnostic_type_node`
already ports `typeToTypeNode`: it reduces before primitive/alias dispatch
unless `NO_TYPE_REDUCTION` is set and selects the union origin inside the
node. Q4 asks the same entry/origin question, despite its separate budgets.
P1 must extract that decision in this existing native-display owner and route
both renderers through it. Reduction mechanics stay in `structure.rs`, and
Q4 owns its retained display visits; narrowing does not change.

P0's bounded evidence set is N3 finding 1: the seven object-intersection
display rows in `tools/type-native-algebra-oracle.test.mjs`,
`predicateKeyPropertyUnknownKey`'s eleven-profile reduced/unreduced goldens,
and `intersectionConstrainedNarrow` plus the primitive empty intersections
that exposed missing-global acquisitions. Use fresh compiler questions and
a small separate fixture for no-library versus supplied-global controls;
do not recapture or edit the large flow-family corpus merely to run this
proof. Observe display-stage acquisitions explicitly rather than treating
a non-error root or an unrelated diagnostic as evidence. Existing oracle
hooks may need a small test-only observation extension; preserve their
default behavior and verify its affected consumers if extended.

The deliverable maps root/child/substitution/graph-label/union-origin display
sites to the actual native operation, preserves semantic identity and graph
structure independently of labels, states how bounds and partial children
interact with reduction, and chooses an implementation using the current
owners. Compare an owner-level display operation with per-call-site
reduction; reject changing narrowing or swallowing recovery. Record exact
expected outcomes, input hashes, command/time receipts and remaining proof
limits. Leave production Rust, existing Rust expectations and the public
failure vocabulary unchanged in P0.

**P0 candidate (2026-10-26).** Compiler proof and design are implemented,
with no production or existing Rust expectation changes. The chosen complete
presentation operation, native call-site map, recovery/bounds semantics and
source-only limits are in [type-presentation-reduction.md](type-presentation-reduction.md).
The predecessor's seven-test candidate and compatibility receipts predate the
initialized-Object regression. Its first Fable review failed one finding after
engine format/lint passed; the run was cancelled only to switch the blocking
reviewer to Opus 5.5 xhigh. The continuation resolves that finding and both
advisories. Final-byte validation is recorded in the evidence's P0 continuation
section. The first Opus review followed passed engine format/lint and found
incorrect satisfies admission plus the omitted diagnostic owner. Both are
addressed below and in the current design. The revised focused proof passed
9/9 in capture and ordinary modes (`vrun-3f455e28-1f7f-466d-bf58-af4240236b91`,
`vrun-961c789f-619a-436a-8bdd-eddc1075ff2d`); compatibility passed 11/11
(`vrun-9d9ce418-59b0-44c2-af59-77c5359ccdbf`), all with zero skips. Exact
receipts and the default no-artifact check are recorded in the evidence. Round-two engine format/lint and blocking Opus 5.5 xhigh review passed;
its three optional documentation refinements are recorded in the evidence.
Approval covers P0 proof/design only; P1 remains unimplemented.

P0 matrix: the seven native-algebra object rows are tested in both strict and
loose configurations. Exact strings, including semicolons and parentheses,
are fixed in the focused oracle and the design's
[outcome matrix](type-presentation-reduction.md#outcome-matrix). The normal /
reduction-disabled outcomes and intended product admissions are:

| Rows / profiles | Normal display | Reduction-disabled display | Product admission |
| --- | --- | --- | --- |
| `intersectionConflict` / strict, loose | `never` | `{ kind: "a"; a: number; } & { kind: "b"; b: string; }` | found `never` |
| `intersectionProductConflict` / strict, loose | `never` | `({ kind: "a"; a: number; } \| { kind: "b"; b: string; }) & { kind: "c"; c: boolean; }` | found `never` |
| `intersectionProductPartial` / strict, loose | `{ kind: "c"; d: string; } & { kind: "c"; c: boolean; }` | `({ kind: "a"; a: number; } \| { kind: "c"; d: string; }) & { kind: "c"; c: boolean; }` | found, reduced text |
| `intersectionConflictElement` / strict, loose | `never[]` | `({ kind: "a"; } & { kind: "b"; })[]` | found `never[]` |
| `intersectionConflictMember` / strict, loose | `string` | `string \| ({ kind: "a"; } & { kind: "b"; })` | found `string` |
| `intersectionConflictProperty` / strict, loose | `{ value: never; }` | `{ value: { kind: "a"; } & { kind: "b"; }; }` | found, reduced text |
| `intersectionOptionalConflict` / strict | `{ kind?: "a" \| undefined; } & { kind?: "b" \| undefined; }` | identical | found, unchanged |
| `intersectionOptionalConflict` / loose | `{ kind?: "a"; } & { kind?: "b"; }` | identical | found, unchanged |
| `predicateKeyPropertyUnknownKey` / tsconfig, loose, exact, unchecked, nocheck, legacy, implicit, nullable, uninitialized, catchany, unset | `never` | `Keyed & { kind: "zz"; extra: string; }` | found `never` in all eleven |
| `intersectionConstrainedNarrow` / strict, loose | `U & "ready"` | identical | invalid: display consumes missing String |
| `intersectionLiteralEmptyString` / strict, loose | `{} & string` | identical | invalid: display consumes missing String |
| `intersectionLiteralEmptyNumber` / strict, loose | `number & {}` | identical | invalid: display consumes missing Number |
| `intersectionLiteralEmptyBigint` / strict, loose | `{} & bigint` | identical | invalid: display resolves/consumes missing BigInt |
| `intersectionProduct` / strict, loose noLib control | `(A \| { gamma: boolean; }) & (B \| { delta: bigint; })` | identical | found; retained origin, no observed recovery before/during display |
| satisfies diagnostic / missing or wrong-kind globals | `1` plus TS1360 | identical | invalid: pre-display elaboration consumes failed Number |
| satisfies diagnostic / supplied globals | `1` plus TS1360 | identical | found; diagnostic alone is not recovery |

Separate compatible supplied-global controls yield the same primitive strings
and are found; wrong-kind/arity controls yield the same strings but are invalid.
The actual native recovery producer returns `emptyObjectType`; it need not
return `errorType`. String/Number resolve before display and are consumed
during display; BigInt lookup is lazy and missing BigInt is silent. The
satisfies control prints `1` plus TS1360 in all three configurations, but only
`supplied.json` is admitted. `tsconfig.json` and `wrong.json` consume failed
Number before display through elaborateError's construct/call suggestions
(`relater.go` 447–448, 481 → getSignaturesOfType → getReducedApparentType).
They are InvalidSemantic/ErrorType despite no display-stage consumption;
the supplied control demonstrates that the diagnostic alone is not failure.
A later missing annotation remains an independent recovery cause. This resolves N3's missing-global concern under the
existing owner ruling; no diagnostic filter or recovery exemption is introduced.
Source/configuration hashes, effective options, immutable native pin and each
request's complete phase traces are in `.cc/temp/p0/receipts/`.

**P1 — production delivery after accepted P0.** No P1 implementation or launch
occurred in P0. Owner audit confirms P0's Opus round-two approval and the
documentation refinement's round-three format/lint pass
(`.cc/temp/p0-opus-owner-audit.json`). Use Ousterhout design and blocking
Opus 5.5 xhigh review for each production increment.

**Delivery split (2026-10-26):** the newly identified diagnostic caller makes
the shared-owner extraction and the public-summary behavior change separate
validation steps. Preserve the combined P1 obligations below, but deliver them
in two small workflows, planning the second from the first's accepted code.

- **P1a, implemented and passed round-two/three Opus review:** extract the common `typeToTypeNode` entry/origin preparation
  in `evaluation/native_display.rs` and route the diagnostic serializer
  through it. Preserve its current reduction flags, admission boundary,
  byte/depth behavior and completion-cache contracts. Keep Q4/Q5 presentation
  and all existing product expectations unchanged. The extraction itself is
  a refactor, so begin with the single-file diagnostic-display baseline and
  do not invent a failing assertion. A discovered observable defect still
  requires a compiler-pinned behavior reproduction before its fix.
  The origin audit has a concrete non-composite producer: `model.rs`'s
  `union_sorted_ex` explicitly accepts `Type::Index` as an origin, and
  `evaluation/keyof.rs` creates that origin. Audit this path, use the origin
  inside the current native node, and verify the relevant diagnostic and
  keyof cases. Do not claim all origins are union/intersection types.
  If no final answer distinguishes the old extra entry, state the source
  argument and its limit; a baseline-green result is not RED evidence.
  Verify the diagnostic Rust files and corresponding compiler oracles,
  plus a serial full Rust gate for the shared native-display change. The
  operation is used by the real diagnostic caller in this increment; its
  second caller, Q4 presentation, belongs explicitly to P1b.
  Actual interface: `type_display_view_completion(ty, reduce, consumer)` returns
  `NativeResult<TypeDisplayView>` with `node()`, `metadata()` and `body()` at
  semantic-subsystem visibility. Diagnostic entry immediately admits it;
  primitive/alias dispatch uses the node, structural dispatch uses the body.
  Index origins are reachable; the removed extra entry has no additional
  effects for the audited admitted path. Five compiler-pinned preservation
  controls passed before extraction. The 10-file Rust batch and three-file
  compiler batch passed with zero skips; the full Rust checkpoint passed with
  three unrelated filesystem/platform skips. Round-one engine lint passed;
  its sole format blocker was corrected and verified by registered format
  and the diagnostic single-file check. Round-two engine format/lint and
  blocking Opus 5.5 xhigh review passed; round three also passed both engine
  checks and review. Its optional refinements change only
  documentation and a test comment; see the P1a evidence for dispositions.
- **P1b, implemented candidate after accepted P1a:** the retained scope below
  is implemented; see [P1b evidence](flow-p1b-evidence.md) for RED/green receipts,
  final gates and review disposition. Before adding Q4, make the prepared dispatch
  metadata origin-free so callers cannot independently recover summary_origin.
  Use that shared preparation for Q4 root/child
  summaries, Q5 bounded summaries and graph labels; implement the reduction,
  precedence, completion sequencing and partial-child behavior below. Own
  the single-file `type_intersections.rs` RED, exact expectation migrations,
  all remaining P1 behavioral regressions and distribution updates. The
  full Rust gate runs again for those new behavior changes. Do not start
  this work in P1a.

P1a owner acceptance audit confirms round-four Opus approval and the final
round-five format/lint pass (`.cc/temp/p1a-owner-audit.json`); round five had
no new reviewer. Its full Rust checkpoint was
`vrun-ec997360-74e7-42c1-ba6f-a888222146f0`, with three existing filesystem
platform skips. P1b starts from the actual `TypeDisplayView` operation in
`native_display.rs`, not the pre-extraction pseudocode in the combined steps
below. Restrict its dispatch metadata so the second renderer cannot select
`summary_origin` independently, and preserve the diagnostic caller's existing
admission boundary while Q4 adds its own complete-summary sequencing.

P1b's single validation thesis is the completed public display operation:
root and recursive reduction, precedence, graph labels, partial children and
Q5 must share it before this increment finishes. Its fixed migrations are
only those established by P0; additional changed outcomes require their own
compiler acquisition evidence. The separate diagnostic continuation and
unverified Index-origin instantiation concerns remain with their recorded
follow-up owners. The full Rust checkpoint runs on final production bytes;
the changed distribution files require explicit harness selections, never
the broad changed-scope harness.

At the P1 boundary, diagnostic early-admission continuation stayed a separately
tracked native-display follow-up; neither extraction nor public-summary work
claimed to resolve it. Its P2a/P2b disposition is recorded immediately below. The numbered
items below retain the combined P1 contract, with this delivery split governing
which workflow performs each item.

**P2a diagnostic continuation proof: complete, uncommitted; round-two Opus
review and format/lint passed.** The [dedicated evidence](diagnostic-continuation-evidence.md)
records four source templates in two families (eight native rows), complete
plain/observed hook equality, and a genuine `Project::type_of` RED in summary
and expansion modes. Missing String during diagnostic entry reduction stops
later `MissingLater` acquisitions and the access recovery from appearing in
the final ordered failure.
Review follow-up also identifies `index-failed-missing` as a second witness:
the earlier unresolved annotation does not absorb its two later acquired
causes. P2b must assert the full index cause sequence as well. The exact RED
is archived and removed; correct controls and explicit oracle/Rust checkpoints pass. No production Rust changed.

**P2b: implemented, validated, uncommitted; round-one review passed.**
The existing diagnostic node entry now composes preparation recovery through its
unchanged private body with `NativeCompletion::and_then`. Both witnesses failed
before the edit and the same 24 outcomes passed afterward. The
[implementation record](diagnostic-continuation-implementation.md) gives exact
RED/GREEN, all eight rows, one narrowly added same-evaluator reduction-cache
control, the nine-file Rust and fresh six-file ordinary batches, isolated full
Rust pass (three filesystem-platform skips), format/lint, and preservation and
cleanup receipts. It distinguishes source invariants from runtime coverage and
records the preliminary validation overlap; final required checks ran serially.
The same record now gives the optional round-one advice dispositions, including
the explicit diagnostic node-cache location policy. No caller workaround, repeated reduction, recovery exemption or serializer-wide
rewrite was introduced. Q4's other early admissions, generic instantiation,
later-cause wording, N8c closeout, binder/service/harness advisories, N9, C-N1 and
Part V retain their existing owners. F is not complete.
The historical combined P1 implementation steps below remain unchanged.

1. **Single-file public-query RED:** in `tests/type_intersections.rs`, use its
   unchanged native-algebra fixture and `Project::type_of` helper. Add strict
   and loose assertions for the seven object rows above, with summary-only,
   expansion depth 0 and depth 2 requests. The first assertion is
   `intersectionConflict` → found `never`; current code returns the unreduced
   object intersection. Run only
   `cctl validate run test --queue-if-busy --require-match -- tests/type_intersections.rs`
   and require that final-answer mismatch, not a setup/compiler failure.
   The found outcomes rely on the pinned source argument in the P0 design:
   intersection combined lookup skips Object/Function augmentation, and the
   distributed product constituents are object literals. The focused trace
   also asserts absence of augmentation for these rows; primitive-only trace
   absence was insufficient before the review fix.
   Pin actual graph kinds/edges independently of labels: the intersection
   root remains an intersection, the array remains an array, and the
   distributed semantic union retains its semantic constituents. Add the
   four primitive/constrained noLib invalid outcomes in the same file before
   implementation, with ErrorType and the named global secondary cause.
2. **Owner change:** refactor the private summary entry/body in
   `presentation.rs` as specified in the P0 design. The complete operation
   uses an invocation-local `NativeSequence`. First extract
   `type_display_view_completion` in `evaluation/native_display.rs`, with
   `pub(in crate::project::semantic)` visibility for the operation and required
   view/accessors so sibling `presentation.rs` can call it, from the
   existing `diagnostic_type_node` entry/origin decision, as specified in P0:
   one prepared node identity/metadata and one structural-body identity, with
   no fresh origin reduction. It uses `structure.rs::reduced_type_completion`
   for the mechanism. Route both the diagnostic serializer and Q4 through
   this preparation; remove independent `summary_origin` selection from both
   and from Q4 precedence. Diagnostic `NO_TYPE_REDUCTION` remains internal;
   Q4 always enables reduction. Preserve diagnostic admission at its existing
   boundary for this extraction. Its early-admission continuation debt is
   explicitly deferred to the native-diagnostic-display owner and
   `tests/type_diagnostic_display.rs`; do not claim this refactor fixes it.
   Keep root and child positions in the same operation,
   reduce before precedence, treat substitution bases as child visits and
   origins as in-node spelling. Move child demand plus formatting under the
   existing unsupported-child handler; invalid and whole failures still
   escape. Preserve original graph IDs/edges and label qualifiers. No
   narrowing, type-factory or general recovery-filter change is authorized.
3. **Exact migrations:** in `tests/type_intersections.rs`, change
   `intersectionConstrainedNarrow` in
   `constrained_parameter_intersections_and_union_products_use_the_native_operation`
   and the three `intersectionLiteralEmpty*` rows in
   `intersection_normalization_skips_unresolved_inventories_and_uses_the_exact_empty_literal_identity`
   from success to located InvalidSemantic/ErrorType for both configs. Keep
   their native output facts in the oracle, and add separate supplied-global
   success assertions using P0's fixture. In `tests/type_flow_predicates.rs`,
   change only `predicateKeyPropertyUnknownKey` from `Expect::Unreduced` to
   exact normal `never` across the eleven existing profiles. Do not recapture
   or alter the family inputs/goldens; do not “repair” noLib fixtures by adding
   globals. These are the evidence-backed existing migrations, not permission
   to bulk-update other failures from product output.
4. **Targeted behavior regressions:** the same public-query file covers
   missing/healthy/wrong-shape globals, alias-before-display recovery,
   the missing-versus-supplied Object augmentation control (healthy primitive
   wrappers but missing Object must still fail), independent recovery cause
   order, optional/nonliteral/private discriminant
   alternatives and retained union-origin spelling, including the existing
   noLib `intersectionProduct` (found in strict/loose, normal and disabled
   native displays identical). Pin the satisfies control as invalid for
   missing/wrong-kind Number and found only for supplied globals; assert the
   pre-display causal dependency rather than inferring admission from TS1360.
   Preserve `tests/type_diagnostic_display.rs` coverage of native diagnostic
   flags/budgets while routing through the shared preparation. Audit the
   non-union/non-intersection origin re-entry at `native_display.rs:698`:
   establish the producer invariant making it unreachable, or add a focused
   reproduction for a reachable origin. Shared preparation uses the origin
   in-node as native does; confirm the diagnostic behavior with this Rust
   file and the native-diagnostic-display oracle before claiming preservation.
   Extend
   `tests/type_presentation.rs` for reduced child precedence, the P0 `NoInfer` substitution-base
   spelling (`NoInfer<never>`), graph labels (including omitted-edge labels), a reduction failure
   in an otherwise established child, including repeated visits to the same
   TypeId in one summary and graph. Preserve the native computed marker after
   interruption: first visit is an unsupported placeholder; a later clean cache
   hit may print unreduced spelling, while the answer retains the first issue
   and remains Partial. Assert that outcome without clearing/re-walking the
   cache or inventing recovered completion. Also cover retention of issues/failures when
   the containing display clause rolls back. Use existing boundary fixtures
   for summary bytes/nesting and graph depth/node/byte limits; distinguish a
   child omitted before a visit from one whose reduction was encountered.
   Keep unsupported-child partials, invalid whole failures and resource
   failures distinct. Add a focused `tests/constructs.rs` public Q5 assertion
   that the same display operation is used for bounded summaries; preserve
   construction identity/enumeration. Use P0's reachable `substitution` and `origin` controls for those display
   routes. Ordinary conditional-flow substitutions retain the source-branch
   argument stated in P0; do not add a speculative semantic-family proof.
5. **Validation:** finish each file's RED/green loop through the registered
   command scoped to that file. Then run the explicit targeted Rust batch
   `tests/type_intersections.rs tests/type_presentation.rs tests/type_flow_predicates.rs tests/type_filter_origins.rs tests/type_no_infer_index.rs tests/type_conditional_types.rs tests/type_diagnostic_display.rs tests/constructs.rs`,
   the focused P0 oracle plus native-algebra and native-diagnostic-display
   oracles (the latter protects the shared diagnostic entry), and one full Rust
   `cctl validate run test --queue-if-busy --scope full` gate. Serialize all
   checks and retain receipts. Any additional failure needs its own native
   acquisition trace and behavior reproduction; do not suppress recovery or
   guess an expectation to make the full gate green. Engine format/lint and
   Opus 5.5 xhigh review follow the candidate.
6. **Distribution and finish:** update
   `plugins/tsparse/skills/tsparse/SKILL.md` and `SHARED_AGENTS_BLOCK.md` with the
   corrected reduced-display and encountered-recovery behavior for Q4/Q5.
   No new operation, flag, selector, cap, reason or exit code is introduced;
   `src/cli/registry.rs`, generated `COMMANDS.md`/`docs/cli-reference.md` and
   plugin scope/version need no content change for this correction. Verify
   their summaries stay accurate; never hand-edit the Codex package. Record
   all review advice as completed or explicitly deferred with an owner. Leave
   everything uncommitted and hand back the accepted increment plus the next
   small workflow plan; do not declare F complete.

### N8c. Evolving-array switch boundary

N8c1 run `run-59deccda-b9f6-473c-a4a6-cc81d5a490d0` was interrupted by a
provider cybersecurity safeguard and then cancelled by its owner. Its partial
fixture, oracle changes and `.cc/temp/n8c1/receipts/` observations remain
uncommitted and unaccepted. The documentation-only
[evidence and decision record](flow-switch-boundary.md) reads existing source
and saved data without replaying compiler-failure inputs or adding experiments.
Test-first and runtime checks do not apply to that documentation task; it
claims no new passes. Review is Opus 5.5 xhigh, within the same static scope.

**N8c1 evidence ownership remains open and blocked for failure experiments.**
The saved capture contains 115 cells, not a complete 26-marker/eleven-profile
matrix: 171 cells are absent. Only one draft failure-transport test has a saved
registered pass. The record distinguishes that pass from exploratory data,
corrects the historical `switchSelf` result and the hook-file delta attribution,
and inventories partial assets and provenance gaps. No accepted proof or new
failure predicate follows. The evidence owner retains durable assertions,
coverage, oracle compatibility and review obligations, including all thirteen
receipt files and the unproved reproducibility of the sole transport pass,
without authorization to retry or extend the blocked work. The failed and
passing transport attempts used identical tool/test/hook code; cache state was
not bracketed, and the failed run's config hashes changed during its window.

**Historical source recommendation (implemented by N8c-facts below):** the existing
`facts.rs::type_facts_completion` owner should preserve native object-mask and
flag-based short-circuit ordering before `Model::get` structural dispatch.
Source reading identifies facts as the first structural demand on all eleven
saved native-success/product-failure paths; preceding relation checks are
flag-based. Start from successful empty/default typeof cases; retain the
record's host-witness and nullable-object successes as ordinary coverage.
Sufficiency beyond the facts owner remains unverified, including non-strict
object-case union construction.
A separately authorized task must first establish durable successful-case
expectations and final-query REDs, then prove the correction and compatibility.
Because that shared-owner change is expected to move the failure point for existing native-
failure cells, the same increment must also include **product-only final-query
regressions** for `switchTypeof` in `tsconfig`, `exact`, `unchecked`, `nocheck`,
`legacy`, `uninitialized`, `catchany`, `unset`, and `typeofBranch`/`typeofPost`
in `tsconfig`. The facts owner, coordinating with the relation owner, must
prove all ten existing cells still yield whole `Internal/internal_failure`
results before and after the change, never a successful or partial answer.
These are failure-boundary regressions grounded in `AGENTS.md`'s “Failures
stay failures” and this plan's whole-failure contract, not TypeScript-answer
goldens derived from throwaway captures or product output. Committed native-
failure goldens remain the blocked N8c evidence owner's responsibility.
Source reading partitions the 24 saved native-failure cells completely: the
other fourteen reach the relation weak-target check before facts (twelve
self-switch comparability paths and two reverse string-subtype paths), as
enumerated in the record. A facts-only change leaves those earlier paths
unaffected; this claim does not cover missing cells or future relation changes.
Source reading predicts that the failure moves from facts to the weak-target
relation owner; prediction alone does not satisfy this obligation. These tests
exercise only the product on existing fixtures, with no native replay or corpus
extension. They are mandatory alongside success coverage; the increment cannot
be tested only on native-success cells. Broader blocked native proof and missing
matrix coverage remain separate. No tests ran in that documentation task.

**N8c-facts status (2026-10-26): implemented, verified, uncommitted.** The
[ordinary-correction evidence](flow-switch-boundary.md#n8c-facts-ordinary-correction)
records fresh capture and independent verification of exactly 91 positive
native requests, eleven genuine final-query REDs, and GREEN after the shared
facts owner moved its complete object decision ahead of structural inspection.
All 80 positive controls and the ten product-only whole-failure controls pass;
nullable union construction needs no other owner changed. The explicit 13-file
Rust and 3-file oracle batches and one isolated full Rust gate passed on the
final production bytes. The formatting acceptance finding was corrected
without production changes; registered format and all 102 regression tests
passed again on the formatted test file. Round-two Opus 5.5 xhigh review
passed; its optional ownership-comment advice is implemented and validated
with registered format and another isolated full Rust pass. Failure-location
proof stays with the N8c closeout owner; the correct no-demand reference
short-circuit needs no change. Existing inputs and partial transport work are
unchanged; no native-failure cells, missing cells or draft failure oracle were
run. The original N8c evidence work remains separate and unaccepted.

**N8c product closeout** retains final-query, consumer, failure-location/channel
and any necessary distribution proof. Native-failure cases retain the existing
whole `Internal/internal_failure` boundary: no invented type, tolerated
unsupported leaf or new refusal is proposed. The former N8c2 dependency on an
accepted N8c1 refusal design is superseded by this split between ordinary
success correction and still-unaccepted failure proof. Neither part changes
the depth-2000 tail, presentation continuation, generic instantiation,
`flow_required` vocabulary or Part V.

#### N8c-delivery. Existing whole failures through Q4 and CLI/service

**Implementation disposition (2026-10-27): bounded proof PASS, uncommitted.**
[Delivery evidence](flow-switch-delivery-evidence.md) records the complete
30-case failure/mode matrix, 120 direct/service text/JSON failure requests,
fourteen golden controls, six file-output checks and same-PID/generation health.
Two initial test defects and formatting were corrected; no product mismatch or
production change was found. Focused and serial compatibility tests, format and
lint pass; no full Rust rerun or compiler experiment. Opus 5.5 xhigh
round-one review passed; the dedicated record retains optional advice dispositions. Q3/Q5 reachability, runtime weak-target attribution and
blocked native evidence retain their N8c owners; F remains in progress.

Selected after P5b on 2026-10-27. This is a bounded product proof, with no
production change or compiler execution. It consumes the ten existing failure
controls in `tests/type_flow_object_facts.rs`, plus the accepted positive
`switchTrue` rows for all eleven profiles and the `switchTypeof` rows for
`loose`, `implicit` and `nullable` in
`fixtures/types/flow-object-facts/expected.json`.

The failure contract comes from the existing product policy, not a native
golden: whole `Internal/internal_failure`, exit 2, JSON error delivery and
text stderr delivery. `Model::get` supplies its existing message; `internal`
creates no path or position, and whole-failure observation does not add one.
The proof must trace and check those fields, rather than manufacture a source
location. No root, expanded summary or graph request may convert the failure
into a successful answer, partial result or unsupported leaf.

The owner adds a focused final-query/CLI integration test using disposable
copies of the unchanged source and configuration closure. It covers all ten
failures with expansion off, expansion at depth 0 and expansion at depth 2;
direct and service text/JSON delivery agree byte for byte. The fourteen
positive rows above check successful summaries and selected ranges against
their existing goldens. Healthy queries before and after failures prove that
the same service remains usable without a generation change. One strict
failure also covers JSON `-o` delivery and text `-o` non-creation/non-replacement.

Run the focused test first and retain its actual baseline: a passing baseline
does not need an invented RED. If a contract fails, preserve a genuine final
assertion failure, its unchanged expectation and source trace for a separately
planned correction; do not rewrite policy or repair production in this proof.
Then run the explicit compatibility batch of `tests/type_flow_object_facts.rs`,
`tests/flow_cli.rs`, `tests/type_cli.rs` and `tests/cli_failures.rs`, with engine
format/lint. A test-only proof does not require repeating the full Rust suite
that just passed for P5b. Record terminal receipts, checked-byte hashes and
cleanup of only the proof's private services in a dedicated delivery record.

The record and review must keep product delivery distinct from runtime
attribution of the weak-target call path, Q3/Q5 consumer reachability, the
fourteen other historical failure cells and the missing native matrix. Those
remain with N8c's respective consumer/source and blocked evidence owners.
No native-failure input, draft switch oracle or historical transport experiment
is run. The owner audits distribution guidance for accuracy but changes no
public contract. N9 remains responsible for failure-vocabulary retirement and
its agent surfaces; this proof alone does not finish N8c or capability F.

#### N8c-consumers. Whole failures at semantic consumer boundaries

**Status (2026-10-27): bounded product proof passes, uncommitted; round-one review passed.**
The [consumer evidence](flow-switch-consumer-evidence.md) records 56 passing
final-query tests: eight profiles × four exact whole-failure surfaces and three
complete-result no-demand comparisons. Both member requests remain distinct.
No distinct earlier return-inference policy failure was observed. No product
contract mismatch or production repair was found. The explicit five-file
compatibility batch and format/lint receipts are in that record.

**Next N8c disposition:** the owner reports that Opus 5.5 xhigh review passed.
The consumer record documents the optional advice follow-up; no independent
re-review of that follow-up is claimed. The N8c closeout owner can record the
selected product consumer obligation as satisfied within its bounded scope.
No correction is indicated by these results. Runtime attribution to the relation weak-target caller remains
an advisory/evidence limit requiring separate disposition; message identity
does not establish it. The provider-blocked native matrix, missing cells,
transport reproducibility and other historical failure observations remain
unaccepted with the N8c evidence owner. Before N9, the closeout owner must
explicitly disposition those remaining N8c obligations and the plan's other
pre-N9 dependencies; this pass is not broad N8c or F completion and grants no
permission to retry blocked native work. Presentation/admission/fidelity, binder,
test infrastructure, N9, C-N1 and Part V retain their separate scopes.

Selected after the accepted N8c-delivery proof on 2026-10-27. This product-only
proof covers member-reference selection, member-reference candidate search and
construction-site presence. It adds small caller adapters around the existing
`switchTypeof` function; its source and the eight failing option profiles stay
unchanged. No compiler is run and no historical native-failure matrix is extended.

The adapters ask `switchTypeof().length`, select a healthy array `length` seed
while searching that candidate, and construct an explicitly declared `Holder`
through `{value: 0, ...switchTypeof()}`. A corresponding Q4 query on a
declaration initialized by that call checks the shared dependency's disposition. The expected failure, when
that dependency is acquired, is the existing whole `Internal/internal_failure`,
with its source-defined message and unbound location. Candidate and literal
boundaries must not turn it into a tolerated gap or a partial answer.

The proof also covers operations that should not acquire the failing value:
reference and construction file filters excluding the demanding adapter, and
a `Holder` literal with ordinary named members whose initializer calls the
same function. `provided_by_literal`/`written_keys` deliberately answers the
latter from keys without typing the initializer. These controls test the
documented product demand/filter contract, not new compiler type goldens;
compare complete final results against the matching project with only the
irrelevant caller removed, and retain the accepted native-backed N8a consumer
suite as the semantic compatibility gate. Do not weaken these controls by
asserting only that any successful result exists.

The implementer traces each adapter's public entry and dependency, records its
actual baseline, and distinguishes acquired whole failures from proved
short-circuits. If a source-predicted route is not reached or a contract fails,
preserve the precise final-query evidence and bound the follow-up; do not
change production or rebaseline to the observed result. This proof does not
instrument or establish the internal weak-target caller. That attribution
remains a separately identified evidence limit rather than a conclusion drawn
from error text.

Use one focused Rust integration file, disposable fixtures and the exact
existing source/config closure. Run its registered single-file baseline and
final check, then the explicit compatibility batch `tests/flow_consumers.rs`,
`tests/type_flow_object_facts.rs`, `tests/flow_switch_delivery.rs`,
`tests/member_references.rs` and `tests/constructs.rs`; format/lint are engine
checks. No full Rust rerun or duplicate CLI/service delivery matrix is needed
for this test-only proof. Publish a dedicated consumer record with terminal
receipts, source/test hashes, preservation and a concrete N8c closeout
disposition for the owner to assess before N9. Native-failure experiments,
production repairs, optional presentation/binder/test-infrastructure work,
vocabulary retirement and Part V remain outside this increment.

### N8d. Identifier completion after the native flow limit

**N8d1 evidence (2026-10-26): public mismatch confirmed, uncommitted; round-one review passed.**
The [dedicated evidence](flow-identifier-tail-evidence.md) records 32 bounded
strict/loose source/profile cases, ordinary TS2563 recovery, and same-request
first-limit versus already-disabled flow entries. A registered final-query RED
shows the index cause missing after the initializer and receiver causes at
2000/2001 guards, with expansion both off and on. Its complete temporary test
and receipt are preserved under `.cc/temp/n8d1`. At that evidence-only handoff,
the temporary test was removed from `tests/` and production Rust was unchanged;
those archived receipts remain immutable.

**N8d2 (2026-10-26): implemented, verified, uncommitted.** The
[implementation record](flow-identifier-tail-implementation.md) records the
promoted 64-call regression's genuine eight-cause RED and GREEN, 32 additional
native-backed attachment calls, explicit compatibility checks and full Rust
gate. Identifier completion now consumes the existing flow-reference owner's
completion and runs its unchanged tail. `FlowAttachment` separates lookup from
resolved optional attachment; disabled recovery precedes lookup or declared
fallback. Existing captured, created and explicit-flow callers retain their
meanings. Whole `InvalidSemantic/error_type` admission, initializer primary and
receiver-then-index cause order are preserved. The valid flow-operation early-out,
thresholds, budgets and public vocabulary are unchanged.

The original 32-row oracle now writes to a task-independent test-owned path;
its archived N8d1 evidence is untouched. The output-path advisory is addressed;
**P diagnostic/display** retains the separate already-disabled wording advisory.
N8d2's round-one review passed, as reported by the run owner. Its optional advice
corrects the disabledAbsentTarget evidence classification and qualifies alias
attachment coverage. Stronger alias discrimination and the unverified automatic-
declaration absent-versus-unreachable question are assigned to the existing
binding/flow.rs bindChildren compiler-proof owner. The observed private service
leak is assigned to the test-service/harness lifecycle owner; cleanup receipts
are preserved. These follow-ups do not reopen N8d2's accepted scope.
N8d2 settles the selected depth-2000 tail disposition; it
does not certify every identifier input or resume N8c's unfinished native-failure
experiments. Before N9, the evolving-switch compiler-panic/product disposition
still belongs to N8c closeout. N9 still owns failure-vocabulary retirement and
agent distribution.
C-N1 still measures identifier-operation-target and constructor/static
inference costs as well as its existing corpus journeys. Part V and final
gates remain open. Optional N6 nested logical-assignment, N7b nullable-only
constructor recovery and N7a expando refusal controls remain deferred to
their respective compiler-proof follow-ups.

### Owner disposition before N9 (2026-10-27)

The N8c facts, delivery and consumer increments satisfy the bounded product
obligations assigned to them. The facts correction has native-backed successful
answers and product-only whole-failure regressions; delivery covers their Q4
modes, channels, output files and service continuity; consumers cover independent
dependency acquisition, member selection/search and spread construction, plus
the deliberate no-demand paths. The consumer audit confirms a passing blocking
Opus 5.5 xhigh review with no findings and four optional advisories, followed by
passing format/lint checks after the documented refinements.

The owner accepts the **unmeasured weak-target caller as an attribution limit**,
not a remaining behavior defect or a prerequisite to deleting unused vocabulary.
The source explanation is retained without claiming a runtime stack or failure
phase. This dispositions the earlier request for precise internal attribution;
the required final whole-failure boundary has now been demonstrated at the
public consumers and delivery surfaces. No instrumentation is scheduled.

The incomplete native-failure matrix, fourteen other saved failure observations,
transport reproducibility and partial oracle changes remain **blocked and
unaccepted**. They are neither rerun nor promoted into conformance evidence.
N9 does not depend on them: it removes an unused reason and preserves every
existing whole-failure boundary. This is not broad N8c native-parity acceptance.
Final F closeout must retain this limit and explicitly disposition the unaccepted
assets; the historical record is not erased by later passing product tests.

The other N9 dependencies are satisfied by the recorded N0–N8b implementations
and proofs, N8d2, and P0/P1a/P1b's display decision (including the native-backed
`predicateKeyPropertyUnknownKey` migration in all eleven profiles). P2b–P5b's
bounded continuation corrections are also accepted. Their separate admission,
fidelity, binder, service and test-infrastructure advisories remain visible;
none is silently treated as a proved defect or a new mandatory N9 increment.
No live production producer of `FlowRequired` remains in the current inventory.

### N9. Retire `flow_required`

**Status (2026-10-27): implemented, verified, uncommitted.** The unused shared
variant, exhaustive spelling arm and corpus allowance are removed. Maintained
guidance and generated help now describe implemented use-site narrowing. The
[dedicated evidence](flow-retirement-evidence.md) retains the genuine comparator
RED/GREEN, final Rust/engine receipts, preservation audit and exact-owner test
service cleanup. No evaluator, expected-data or whole-failure policy change was
made. C-N1 is next; blocked native assets, separate advisories and Part V remain
open under the owner disposition above. Round-one review passed, as reported
by the owner; all four optional documentation advisories are addressed in the
[retirement evidence](flow-retirement-evidence.md#round-one-review-advice).
No release or F completion is claimed.

*Thesis: the closed reason vocabulary no longer contains it, and every surface
says so.*

- **Depends on:** N3–N8, and a decision by the type-presentation owner on
  `typeToTypeNode`'s `getReducedType` in product summaries (evidence, N3
  finding 1), made in a separate bounded presentation follow-up that the
  owner schedules before N9, so that the guidance this task writes describes
  the final display of narrowed reads (`predicateKeyPropertyUnknownKey`).
  These prerequisites are dispositioned immediately above. This task does not
  certify the blocked native-failure work or all of capability F.
- **Owns:** `src/analysis.rs` (`SemanticFailureReason::FlowRequired`),
  `semantic/gaps.rs` (`reason_name`),
  `src/cli/references.rs` (its synthetic gap-format test uses another reason),
  `tools/native-corpus-comparison.mjs` and its test (allowed gap reasons),
  `fixtures/types/native-filter-origins/README.md`.
  The earlier `reads.rs::flow_required` helper is already absent; verify the
  live inventory instead of recreating it. No evaluator change is planned.
- **Red:** change the corpus comparison test first to reject `flow_required`
  both as a top-level gap and as a secondary cause of an otherwise allowed JSX
  gap. Retain JSX positive controls and the independent exit/range/cause checks.
  Then remove the allowance and vocabulary. Compiler errors after deleting the
  enum variant are an inventory aid, not a behavioral RED.
- **Validation:** focused `tools/native-corpus-comparison.test.mjs` RED/GREEN;
  `src/main.rs` and `tests/cli_registry.rs`; then one isolated full Rust suite,
  covering every migration-table file and the accepted N8/P suites. Engine
  format/lint and any directly affected distribution harness checks also pass.
  No native capture or corpus measurement is part of N9; C-N1 owns the latter.
- **Distribution (same change, as `AGENTS.md` requires for a retired failure
  reason):** `plugins/tsparse/skills/tsparse/SKILL.md` (narrowing is no longer
  a gap source; `--type --at` answers narrowed reads), `SHARED_AGENTS_BLOCK.md`,
  `docs/types.md`, `docs/types-design.md` (supersede the historical flow exclusion
  and current reason table/example, linking the F design),
  `docs/references.md` (the "unsupported-flow/JSX gaps"
  sentence), `docs/constructs.md` and `docs/constructs-design.md` (gap
  sources). Describe use-site narrowing in the registry-owned type help, update
  the curated `COMMANDS.md` consistently, and regenerate `docs/cli-reference.md`
  with `write_reference` (that generator writes only the latter). Do not hand-edit
  the generated reference or Codex package. Historical plans/evidence keep their old
  observations, explicitly labeled as superseded where needed. Remaining
  excluded dependencies and whole failures stay explicit; value-flow is still
  unimplemented. The plugin is currently `0.1.4`. There is no separate phase-N
  merge/release planned, so retain that version here; final distribution/version
  selection belongs to D unless the owner later selects a separate phase-N
  release. No commit, merge or publication is authorized by this task.

### Checkpoint C-N1: corpus after N9

**On the Linux machine (2026-12-02): PASS under the restated settled-memory gate.**
The user restated the gate there as 1.05 × C-N0's settled RSS measured on that
machine, **5,071,266,816 bytes**. C-N1c's head (4,871,028,736) and N-trim's final
source (2,153,058,304) both pass it; every other gate passed in C-N1c. See
[N-trim](#n-trim-2026-12-02-memory-given-back-after-constructs-reference-searches-and-loads)
and [the Linux record](flow-corpus-checkpoint-linux.md#n-trim-memory-given-back-after-construction-searches-reference-searches-and-loads-2026-12-02).
The Mac history below is unchanged.

**Measured 2026-10-27: checkpoint FAIL; bounded evidence task complete,
uncommitted.** See [flow-corpus-checkpoint.md](flow-corpus-checkpoint.md).
The independent original/local/remapped-input brackets pass. Registered
`vrun-2e028135-b79b-4b7d-99fe-f0922e2ed3ca` completed with 10/16 journeys passing
per path: all five type roots preserve their native/C-N0 summaries, while all
member samples fail the unchanged JSX-only reason policy. JSX-member also lacks
one occurrence after only permitted omissions. All direct/service and round
answers match, but five warm member timings exceed 1.5× (1.795951650–5.466088555×).
Q5 and its 60-second footprint gate are blocked by the failed registered replay.
The private service stopped and exited; protected production/tests/tools and
prior evidence remain unchanged. The owner must select bounded follow-up for
pending signature checks, contextual JSX reason classification and performance
attribution; no repair or favorable-sample rerun occurred. **Part V remains
stopped.** The owner reports the blocking Opus 5.5 xhigh review passed. Both
optional advisories are addressed in the checkpoint record: the in-run timing
contrast and additive receipt provenance labels. This accepts the failed-checkpoint
evidence, not phase advancement; no fresh review of these prose refinements is
claimed. The selected procedure and limits below remain unchanged.

Repeat C-N0 with the same binary build procedure. Gates:

The following records the original gate. Future checkpoints apply the
[2026-10-28 amendment](flow-acceptance-policy.md) to warm member-reference
timings and development sequencing; all other requirements remain in force.

- `native-corpus-journeys` passes; member journeys have no `flow_required`
  gaps, and their established occurrences equal the native groups minus only
  the remaining JSX locations.
- Every `--type` root's summary is unchanged.
- No query regresses by more than 1.5× its C-N0 time, and the service's
  post-query footprint is within 5% of C-N0. A regression past either bound
  stops the phase: investigate and record the cause before continuing.
- `--constructs` gaps by reason are recorded; `flow_required` is absent.

**Selected 2026-10-27 after bounded N9 acceptance.** The owner verified N9's
accepted result and audit: blocking Opus 5.5 xhigh review passed with no findings,
four optional documentation advisories were addressed, and the engine's final
format/lint round passed. The comparator has genuine root/cause rejection
RED/GREEN, and full Rust `vrun-a14d266c-3c57-4d96-a3ed-57d808c8d48e` passed
with the three recorded filesystem skips. No N9 production changes followed
that gate. [N9 evidence](flow-retirement-evidence.md) owns its receipts.

This is a measurement/verification increment, not another implementation.
Use the raw C-N0 reports and unchanged scratch tools under `.cc/temp/c-n0/`,
whose procedures and limits are recorded in
[the baseline](flow-n0-n4-evidence.md#c-n0-corpus-baseline-before-any-production-f-change-p1p3).
Both recorded corpus directories and the baseline reports currently exist;
their identities must still pass the verifier before use. Bracket the run
with its independent original/local/remapped-input verification. Keep every
C-N0 artifact immutable; use new `c-n1-*` labels and archive new receipts under
`.cc/temp/c-n1/`.

Run registered `native-corpus-journeys` once with defaults, serially with all
other builds. It performs the same source-bound release build and two rounds
of each direct/service journey. Preserve both reports, build inputs, exact
stdout/stderr/exits, host load and teardown evidence before another attempt.
Its current comparator permits only JSX gaps and their JSX causes. Do not
relax it, recapture native expectations or change the corpus to obtain a pass.
If the registered journey or identity gate fails, retain the failure and
report the blocked downstream measurements; do not bypass Q5's requirement
that the registered direct replay passed.

When those prerequisites pass, run the existing four-target Q5 scratch
measurement with a fresh label, using the same binary, defaults, fixed roots,
two direct rounds and two warm-service rounds. Check its recorded
`identicalToRound1` and `identicalToDirect` values explicitly: the scratch tool
records them without asserting them. Inspect both primary and secondary
reason counts for the retired reason, truncation and omitted causes. Q5's old
counts are measured product outcomes, not native expectation goldens.

Compare each timed sample with its corresponding unrounded C-N0 sample,
direct and warm service separately. The first Q3 service request includes
startup; report that cold sample separately and use its second round for the
warm comparison. Report every ratio, not just an aggregate. The settled-memory
limit is **2,471,798,784 bytes** (1.05 × 2,354,094,080); compare the 60-second
`phys_footprint` sample after the same Q5 sequence, retaining the 0/10/30-second
samples and after-query RSS as supporting evidence. RSS is not the footprint
gate. State toolchain/host/load differences and the baseline's limited sampling.

A correctness failure, resource failure, unexplained repeat/direct-service
inequality or threshold breach stops progression to V. Finish the bounded
record and inspect the relevant source/output enough to identify a concrete
follow-up; do not repair production, move thresholds, overwrite the baseline or
repeat measurements until they pass. A separately labeled confirmation is
appropriate only for a specific recorded measurement fault, preserving the
first result. A workflow can complete this evidence task with a failed or
blocked checkpoint; that is not permission to continue the feature past it.

Publish `docs/flow-corpus-checkpoint.md` with identity and source/binary hashes,
the correctness/performance table, precise gate verdicts, receipts, service
cleanup and any necessary bounded follow-up. Keep production, maintained tools,
fixtures/goldens and prior evidence unchanged. No compiler experiment, blocked
native work, full Rust rerun, commit, merge or release is part of this checkpoint.
The reviewer remains Opus 5.5 xhigh. Capability F and all separately recorded
evidence/advisory limits remain open.

### C-N1a. Complete ordinary async return-annotation checks

**Current status, 2026-10-27: implemented and validated, uncommitted.**
The existing signature path now completes ordinary async explicit annotations
through the checked global, exact reference identity, awaited and diagnostic
display owners. Both minimized member witnesses have complete native-backed
groups with no invented occurrences. The final dedicated Rust assertions pass
unchanged after a genuine RED against hash-identical pre-correction production;
33 type rows cover three Q4 modes. Named harness/Rust compatibility, final full
Rust (the three established filesystem skips), format and lint pass. See
[the evidence and timestamped receipts](flow-async-annotation-evidence.md).
The owner reports round-one blocking Opus 5.5 xhigh review passed. The
documentation-only follow-up names remaining identity copies and defers two
optional branch rows; no fresh review of that prose is claimed.
C-N1 remains failed; JSX classification, warm-member timing,
Q5/settled footprint and Part V remain separate gates.

The selection contract follows, with its original scope and proof obligations.

**Selected 2026-10-27 after inspection of C-N1's accepted result and review.**
The checkpoint evidence is accepted as a failed gate. Its Opus 5.5 xhigh review
passed without findings; the two optional documentation advisories are recorded
in that report. Its frozen corpus, reports, timing thresholds and failed verdict
remain unchanged.

The two annotated/contextual member gaps reach async non-generator signatures:
`src/lib/subscriptions/active-wait-dispatch.ts:173:5–176:6` is an explicitly
annotated object method, and
`src/lib/workflows/conversation/actor-implementations.ts:1509:7–1521:8` is an
explicitly annotated nested arrow. Both are dependencies of the reported roots,
not necessarily the selected reference occurrences. The source owner
`evaluation/type_checks/signatures.rs::check_signature_declaration_completion`
at selection refused both after checking the annotation's source children.

The pinned compiler's `checkAsyncFunctionReturnType` is the bounded operation
ported in this increment. It acquires the annotation type; an actual error type stops that check.
Otherwise it asks `getGlobalPromiseTypeChecked`. With an available global target,
a different reference target enters the diagnostic branch, including its
`getAwaitedTypeNoAlias` and `TypeToString` demands, then returns. Other completed
paths call `checkAwaitedType` without an alias. A diagnostic by itself is not an
invented semantic failure. Actual acquired recovery and outer errors retain the
existing completion contract and native order.

- **Ownership:** extend the signature-check owner and reuse the existing checked
  global, Promise/awaited, native type-identity and diagnostic-display owners.
  Search for each native function and equivalent decisions before adding code.
  Keep the async annotation question distinct from inferred return construction
  and generator annotation/body checks. Public callers need no new setup.
- **Proof first:** add dedicated ordinary compiler fixtures/oracle and final
  public-query tests before changing production. Include minimized versions of
  both corpus dependency shapes. Derive branch cases from the pinned rule:
  actual annotation error; global Promise target versus alias/reference identity
  and nonmatching return types; missing/invalid global recovery; checked awaited
  success/recovery; diagnostic-display dependencies; and no-demand controls.
  Cover option states that change those outcomes, including noCheck when relevant.
  Preserve exact inputs and native results; final query assertions must fail for
  the pending behavior before the correction and pass afterward unchanged.
- **Final outcome:** use `Project::type_of` and `Project::references` to prove
  successful summaries/member groups and precise failures, cause order and
  multiplicity. A nominal annotation alone is not proof that its source check
  ran. The repaired minimal member cases must exercise the signature dependency
  that the corpus gaps exposed. Do not claim full-corpus correctness from them.
- **Validation:** use single-file registered RED/GREEN runs, then the dedicated
  oracle plus the existing async-return, checked-Promise and promised-recovery
  suites; run the corresponding Rust compatibility batch with flow consumers
  and signature-summary continuation. Finish with isolated full Rust, format
  and lint on stable bytes, preserving timestamped and hashed receipts.
- **Handoff:** publish `docs/flow-async-annotation-evidence.md` with the owner map,
  native branch matrix, RED/GREEN evidence, minimal-corpus linkage and remaining
  limits. Update this current status without rewriting historical checkpoint
  evidence. Review with Opus 5.5 xhigh. Changes remain uncommitted.

This increment does not implement generator inference or annotation checks,
reclassify contextual JSX, optimize member searches, rerun the real-corpus
checkpoint, recapture old goldens, alter the comparator or its budgets, or start
Part V. After C-N1a, the owner will select contextual JSX classification and a
member-specific performance diagnosis from the actual code and evidence then
present. A later labeled C-N1 attempt must still satisfy all original gates,
including the currently blocked Q5 and settled-memory measurements.

### C-N1b. Preserve contextual JSX failure classification

**Selected 2026-10-27 after C-N1a completed and passed review.** C-N1a's
minimized async dependencies are fixed; they do not certify the full corpus.
C-N1 attempt-01 and its timing failures remain historical failed evidence.

The remaining JSX member witness is
`src/features/session-workflow/components/inspector/TasksSection.tsx:309:38–309:56`.
Its contextual dependency has range `207:11–418:14` and message
`native contextual JSX acquisition requires excluded JSX typing`, but the
reported reason is `unsupported_semantic_form`. The checkpoint's JSX-only
omission policy correctly rejects that classification. The input contains
nested JSX and callback context: the simple attribute-role refusal already
reports `jsx_typing_required` and is not a reproduction of this defect.

`source/narrowing.rs::reference_context` owns the pinned `getContextualType`
parent dispatch. Its `ContextRecipe::Pending` currently carries a location and
message; `evaluation/contextual.rs::contextual_type_completion` supplies the
generic reason for every such recipe. Give the existing recipe a typed reason,
chosen alongside its message by the source owner, and forward that reason in
the evaluator. The five JSX parent kinds use the existing `JsxTypingRequired`;
yield, decorator and import-attribute pending contexts retain
`UnsupportedSemanticForm`. Preserve InWith and active-context precedence,
acquisition order, parent ranges, messages, outer-error behavior and existing
gap admission. No new failure reason or JSX implementation is introduced.

- **Ownership:** search native names, all recipe producers/consumers and other
  JSX failure sites. Keep the distinct expression-result and attribute-role
  questions in their existing owners; do not move a refusal ahead of the
  request prelude or classify by message text in downstream consumers.
- **Public proof:** create a dedicated ordinary compiler fixture/oracle and
  `tests/contextual_jsx_gaps.rs`. Minimize the actual corpus dependency path
  and assert complete `Project::references` groups, gaps and ordered causes,
  with a genuine wrong-reason assertion RED before the production correction
  and identical-expectation GREEN afterward. Native evidence establishes
  actual member relationships and locations; the documented JSX deferral
  establishes the product's deliberate exclusion. A gap is not a reference.
- **Variant coverage:** inventory the five JSX parent kinds and the three
  non-JSX pending kinds against the pinned rule. Prove each publicly reachable
  distinction through final query outcomes. Where an earlier supported or
  deferred operation prevents a chosen path from reaching this recipe, state
  that limit with source-order evidence and an appropriate public control;
  do not invent an acquisition trace from a helper assertion. Cover a direct
  `Project::type_of` contextual failure, the shared Q5 context/gap consumer,
  and healthy/no-demand controls where those routes are publicly reachable.
  Select option states from native behavior instead of multiplying unrelated
  profiles. The relevant forwarding/no-context guards stay unchanged.
- **Delivery:** exercise a minimized contextual member case through direct and
  service CLI JSON/text requests in disposable files, asserting the complete
  partial result, reason and existing exit/channel behavior. This is a small
  delivery proof, not another corpus or performance measurement.
- **Validation:** run registered single-file RED/GREEN, the dedicated oracle,
  and explicit existing JSX-member, JSX-partial and contextual-recovery oracle
  compatibility tests plus the unchanged corpus-comparator policy test. Run
  focused Rust compatibility and isolated full Rust, format and lint against
  final source/test bytes. Preserve terminal receipts with UTC ordering and
  hashes; identify actual skips and clean up only task-owned services.
- **Guidance:** update the maintained plugin skill, `SHARED_AGENTS_BLOCK.md`,
  `COMMANDS.md` and registry-derived CLI reference to describe this existing
  reason consistently, following the repository's CLI/agent-writing rules.
  Preserve the JSX deferral, partial-result caveats and whole-failure policy.
  Do not edit the generated Codex package by hand or increase the plugin
  version for an unchanged scope.
- **Handoff:** publish `docs/flow-contextual-jsx-evidence.md` and current plan
  status with the owner map, native parent/option matrix, corpus linkage,
  RED/GREEN and delivery/validation receipts, preservation audit and limits.
  Use blocking Opus 5.5 xhigh review. Changes remain uncommitted.

This increment does not implement JSX, yield, decorator or import-attribute
typing; change the comparator or its allowed omissions; recapture old goldens;
optimize member queries; rerun C-N1 or Q5/memory; resume blocked native work;
or begin Part V. After it succeeds, the owner will plan the member-specific
performance diagnosis. A later labeled C-N1 attempt must satisfy every
original correctness, timing and settled-footprint gate.

The final D ownership audit also retains two concrete C-N1a follow-ups:
the iterable-default-elision reference identity in `evaluation/native_display.rs`
and built-in iterator recognition in `evaluation/iteration.rs`. Resolve the
same-question copies through their native owners before claiming ownership
closure, keeping `isReferenceToType` distinct from `isReferenceToSomeType`.
These are outside C-N1b; the two optional intrinsic-error/quiet-await proof
extensions remain separately documented evidence limits.

### C-N1c. Diagnose member-query cost without changing the product

**Current result (2026-10-27): diagnostic complete; historical regression cause
inconclusive.** [The diagnosis](flow-member-performance-diagnosis.md) records the
exact preserved binary, before/after original/local/remapped identity, 4 direct +
1 initialization + 8 warm + 4 sampled requests, full byte/exit equality and one
stable generation. Scoped service shutdown and process exit succeeded. Dominant
connected sampled paths run through member-candidate call preludes; sampling
cannot distinguish necessary new demands from redundant acquisition or establish
C-N0→C-N1 causation. The proposed next increment is an owner-selected request-local
acquisition census, not an optimization or checkpoint rerun. Current implementation
and all old evidence remain intact; original correctness, 1.5× time and
2,471,798,784-byte settled-footprint gates are unchanged. Registered format/lint
and the passed round-one Opus 5.5 xhigh workflow review are tracked in the
diagnosis, including the six documentation-only advisory dispositions.

**Selected 2026-10-27 after C-N1b completed and passed review.** The two
correctness corrections have minimized public proof, but no replacement corpus
checkpoint. This increment investigates the five historical warm-member timing
breaches and selects an evidence-backed next step; it makes no production change.

At selection, `target/release/tsparse` still has the exact C-N1 binary SHA-256
`960af041beae11b8416f569a8421a1865061a3ee4d006c82b13a8218e3204fa8`.
Its build-input manifest and failed raw outputs are preserved in
`.cc/temp/c-n1/attempt-01/journeys`. Preserve an executable copy under the new
`.cc/temp/c-n1c` directory before measurement. This binary predates C-N1a/b;
its old generic/async gaps are expected diagnostic observations, not failures
of the newly corrected source. Do not rebuild it or substitute a debug binary.

Two source facts bound the hypotheses. Each semantic request constructs its
own `Evaluator` in `semantic/mod.rs`; a warm service reuses the loaded project,
not a prior semantic answer. `ProjectSession::answer_if_current` prepares the
answer while `Observations::unchanged_with` validates filesystem observations
on up to eight workers. Loading dominates direct-query elapsed time, so a
smaller direct percentage increase does not alone establish a service defect.
Neither fact establishes the measured cost's cause.

- **Identity and preservation:** bracket the diagnostic with the existing
  original/local corpus and remapped-input verification, writing only new
  receipts. Verify the preserved executable and its historical source manifest.
  Identify current source files changed since that manifest before using
  current line numbers to explain sampled functions. Preserve all old evidence,
  native captures, current source/tests/guidance and accumulated uncommitted work.
- **Fixed workload:** use exactly the three captured Q3 requests
  (`annotated-member`, `contextual-member`, `jsx-member`) and the Q4
  `annotated-member` control, copying their original argv and configuration
  spelling. Run one unprofiled direct round; start one private service with an
  untimed annotated-member request, then two unprofiled warm rounds of the four
  requests. Record every result, timing and host observation. Keep service PID,
  generation, build and limits stable; compare full query bytes/exit channels
  to the immutable C-N1 outputs and between repeated/direct/service requests.
- **Sampling:** on that same service, run one separately labeled sampled
  request for each of those four cases using the installed macOS sampler.
  Track sampler and request lifetimes in one foreground controller, retaining
  raw stacks, exact argv and timestamps. Distinguish active semantic workers,
  filesystem validation, allocation/disposal and idle/waiting threads. Explain
  the sampling window and attribution limits; profiled elapsed times are not
  acceptance timings. No instrumentation patch or new build is authorized.
- **Bounded diagnosis:** the fixed schedule has four direct, one service
  initialization, eight warm and four sampled query invocations. Do not add
  rounds for a favorable result. If an explicit collection fault prevents a
  profile, preserve it and permit at most one labeled replacement for that
  affected case; output/identity drift instead stops the experiment. An
  unavailable sampler or inconclusive stacks is a recorded evidence limit,
  not a reason to expand into instrumentation or compiler experiments.
- **Interpretation:** distinguish measured dominant stacks from source-based
  hypotheses and historical before/after attribution. There is no verified
  C-N0 executable for a contemporaneous A/B comparison. Do not attribute a
  regression solely to an expensive current function or host load, subtract
  unrelated elapsed samples to invent phase costs, or claim fewer semantic
  demands are correct without native proof. Recommend a bounded owner-specific
  optimization or additional diagnostic only when the evidence warrants it.
- **Handoff:** publish `docs/flow-member-performance-diagnosis.md` and current
  plan status with identity/provenance, every observation, profiles, ranked
  hypotheses, source mapping, limits, preservation and exact process cleanup.
  Review with Opus 5.5 xhigh and run the registered format/lint checks. There
  is no behavior change to pin with a new RED test or full-suite rerun.

The diagnostic can finish with an honest inconclusive result; that does not
pass a performance gate. It does not run the registered corpus acceptance
journeys, update their current reports, alter thresholds, measure Q5/settled
footprint, change production/test/CLI behavior, resume blocked N8c work, begin
Part V, commit or release. A later selected repair needs its own behavior proof,
and a separately labeled C-N1 attempt must still pass every original gate.

### C-N1d. Count request-local member acquisitions

**Current status: census complete; attribution inconclusive.** The fixed
26-request matrix preserves every corresponding/repeated raw output, exit and
signal, with stable per-image services and scoped cleanup. Thirteen complete
traces have zero drops/saturation/unmapped operation identities and identical
per-case distributions across paths/rounds. The 12 temporary source files and
all 986 build-input hashes are restored exactly; registered restored-build and
format/lint receipts, full patch, source archives, counting definitions and
preservation audits are in the [census evidence](flow-member-acquisition-census.md).
The owner reports round-one Opus 5.5 xhigh review passed; the evidence records
three addressed documentation advisories and one deferred compiler-provenance
improvement. No product optimization, acceptance result or fresh review of the
clarification revisions is claimed. The selected experiment contract follows.

**Selected 2026-10-27 after C-N1c completed and passed review.** C-N1c located
substantial semantic work under member-candidate call preludes. Its profiles
cannot distinguish distinct demands from repeated acquisition of the same
identity. This increment answers that bounded question on the current source,
including C-N1a/b. It does not optimize the product or rerun the acceptance
checkpoint.

Use temporary observation-only instrumentation at the existing owners, retained
as a reproducible scratch patch under `.cc/temp/c-n1d` and removed before
completion. Preserve exact pre-instrumentation source bytes, all accumulated
uncommitted work and all historical evidence. Build an uninstrumented current
release executable, the corresponding instrumented executable, and finally the
restored current release through registered `storage-benchmark-build`. Bind each
to source/toolchain manifests, build receipts and executable hashes; the two
experimental images intentionally have different compiled service identities.
Do not reconstruct C-N0 or replace the preserved C-N1c executable.

The census records request-local call roots and the candidate/selected-site
context in which they are demanded. At `resolved_signature_completion`, count
resolved and failed hits, absent and resolving entries, deferred completions,
and active-loop restoration/removal. Observe existing values and branches;
never acquire additional semantic information for a trace, change cache policy,
or move admission. Correlate source capture misses and file identities,
`declaration_symbol_matching` lookup/scan work, and token/anchor rescans with
those demands. Separate outer declaration scans from the nested parameter-role
scan, and lexer rescans from their enclosing token-span and capture operations.
Nested counts are not disjoint work. Exact operation keys must use existing
identities; a missing identity or incomplete trace is an explicit limit.

Use the same four cases as C-N1c: Q3 annotated-member, contextual-member and
jsx-member, and Q4 annotated-member. For each executable run one direct round,
then one private service initialization and two warm rounds: thirteen requests
per executable, twenty-six in total. Preserve the original arguments, local
frozen corpus and configuration spelling, ordinary limits and complete query
stdout/stderr/exit/signal. Each service must keep one PID/build/generation, and
finish before the other build's service starts. Counter output goes to separate
scratch files, never the query channels. Compare all corresponding current
baseline/instrumented query results and repeated/direct/service results byte
for byte. Historical C-N1 differences caused by C-N1a/b are documented, not used
as a substitute for this same-source comparison. Stop runtime collection on
source/input identity, output or service drift; keep the evidence and restore
the source even on failure.

Bracket original/local/remapped corpus identities using the existing immutable
baseline. Do not write into either corpus or overwrite any earlier receipts or
`native-corpus-*.json` report. Foreground controllers await all child work, and
scoped service shutdown verifies exit. Record UTC intervals, host observations,
all instrumentation limits and dropped records. Counter collection and its
elapsed times do not establish performance or memory acceptance. Restrict the
collector to semantic request work; loading and freshness-validation activity
must not be silently mixed into the census. No statistical profiler, compiler
oracle, extra corpus case or favorable timing retry is needed.

Publish `docs/flow-member-acquisition-census.md`, the scratch patch and analysis,
and current plan status. Report the measured distribution of distinct versus
repeated identities and observed cache states, correlation with candidate and
source work, and what remains uncertain. A hot operation or repeated resolving
entry is not proof of redundant work. Recommend one bounded owner-specific next
step only if justified; any optimization remains a later increment with its own
native/public correctness and performance proof. This observation-only spike
adds no product behavior, so its proof is complete output preservation and exact
restoration, rather than a new permanent behavior test. Run registered
format/lint after restoration and use Opus 5.5 xhigh review.

C-N1 remains FAILED; Q5 and settled footprint remain blocked and Part V stopped.
The original correctness, 1.5× time and 2,471,798,784-byte settled-footprint gates
remain unchanged. No persistent tracing API/cache, permanent source/test/tool
change, new CLI contract, blocked N8c experiment, commit, merge or release is
part of this increment.

### C-N1e. Compare a declaration candidate index with the scan

**Completed 2026-10-27; recommendation inconclusive, keep the scan.** See
[the experiment report](flow-declaration-index-experiment.md) for the exact
prototype/diagnostic patches, source/compiler/image provenance, both compatibility
batches, every paired timing and host observation, 26-request raw equality,
5,122,320-byte structural storage accounting, exact restoration and cleanup.
No permanent index is selected. The unchanged original acceptance gates and
production proof obligations below still apply. The owner reports round-one
Opus 5.5 xhigh review passed; the report records all five optional dispositions.
Before any adoption, run baseline/candidate `src/lib.rs` (`--lib`) tests to exercise
the changed test-only anchor path, route other exact-kind/span candidate lookups
through the same owner while preserving distinct policies, and measure both
SharedFacts layouts before claiming an observed header-size delta. This bounded
run did not measure the broader routing's possible benefit. No fresh review of
the advice revisions is claimed.

**Selected 2026-10-27 after C-N1d completed and passed review.** The existing
call cache handles all repeated entries observed in that matrix. Declaration
lookup performs 142.8 million outer predicates for annotated/contextual Q3 and
54.5 million for JSX Q3. Source inspection supplies the missing algorithmic
premise: the production caller of `declaration_symbol_matching` compares an
exact `(native_kind, native_span)` key. Its other caller is the test-only anchor
question. An index can narrow candidates even for unique queries, so another
lookup-key frequency census is not required before this experiment. This is an
owner decision about the next experiment, not a claim that repeated predicates
or the historical regression's cause have been established.

Compare the unchanged scan with one temporary compact, immutable, per-file
candidate index. Prefer sorted declaration IDs referring to the existing
`SharedFacts::decls`, built when collected facts freeze, with an exact-key range
lookup. Retain every declaration at the key, in original declaration order.
`SiteMap` deliberately collapses duplicate sites and must not be reused as if
it were a multimap. The index contains file-local declaration IDs, not resolved
symbols, query answers or project identities; it travels with the immutable
file facts through loading, retention and refresh. Keep the existing native
symbol owner responsible for alias/module precedence, function/constructor-type
and parameter-property roles, ambiguity, missing headers and failure ordering.
Do not cache semantic results or change the call checker, source capture,
lexer, service freshness, resource limits or CLI contract. The test-only anchor
question may keep its scan while sharing the same role-selection policy.

This is a reversible feasibility experiment. Save all source bytes and the
complete prototype patch under `.cc/temp/c-n1e`; restore all temporary changes
before delivery, including any temporary test/shadow hooks. Compare the scan
and prototype using existing native-backed public tests for declaration/type
identity and member references, and a scoped refresh test. Record exact native
fixture provenance and coverage limits; do not invent a failing semantic test
for behavior intentionally preserved. Test-first is skipped for this throwaway
spike. Production adoption, new native proofs and any missing final-outcome
regressions belong to the next increment if the experiment warrants it.

Build baseline, prototype and restored release images with registered
`storage-benchmark-build`. Verify all 986 baseline build inputs against C-N1d
before starting, then bind each new image to its own manifests and receipts.
Capture compiler version, path and hash from the observed build environment,
including overrides, and state any observation limit; the previous compiler
identity gap must not silently become an asserted fact. Preserve every old
executable, native capture, corpus and report. The C-N1d source archive provides
recovery evidence, not permission to reset accumulated work.

Use the same fixed four-case matrix as C-N1d, on each image: four direct queries,
one private service initialization and two warm rounds (26 queries total).
The three Q3 cases are annotated-member, contextual-member and jsx-member; the
Q4 control is annotated-member. Keep exact argv/configuration, ordinary limits
and full byte/exit/signal comparisons. Record every timing with a foreground
controller, host observations and stable per-image service identity. Stop on
output, input or service drift. No instrumentation belongs in the timed query
path and no favorable retries are added. Bracket original/local/remapped corpus
identities against the immutable baseline; all new receipts use c-n1e paths.

Report index construction time only if directly measured, actual retained
index entries/capacity and bytes from the implemented representation, and
load/direct-query effects visible in this experiment. Account for every newly
retained allocation; do not equate requested allocation bytes with physical
footprint or claim the final memory gate passed. Compare all paired warm and
direct timings without hiding a regression or claiming historical causality.
A smaller candidate set is not itself proof of useful end-to-end benefit.
Recommend adoption only if the measured benefit merits the added storage and
complexity; otherwise retain the negative result and leave the scan alone.

Publish `docs/flow-declaration-index-experiment.md`, the reproducible scratch
patch/evidence and current plan status. Verify exact restoration, successful
registered restored release build, format/lint and scoped process cleanup.
Use Opus 5.5 xhigh review. The original C-N1 correctness, 1.5× time and
2,471,798,784-byte settled-footprint gates remain open. Q5/footprint acceptance
and Part V remain stopped. No permanent optimization, compiler experiment,
blocked N8c work, acceptance rerun, commit, merge or release is included.

### C-N1f. Identify type-relation and variance work

**Stopped/inconclusive 2026-10-27; owner reports round-one review passed.**
[The census report](flow-relation-demand-census.md) records saved-profile
reanalysis, thirteen completed baseline requests, and the first instrumented
request's SemanticDeadline at 60,254.537 ms with a truncated 35,913,098-byte
trace. Collection stopped under the selected contract: fourteen total attempts,
zero complete instrumented observations, twelve instrumented slots unrun;
no retry or raised limit. Corresponding stdout differs, so compatibility and
first-use/repeated-demand distributions are not established. No optimization
or further experiment is selected. All four temporary source edits are restored
and all 986 original build-input hashes match; restored release build and final
checks are recorded in the report. C-N1 remains FAILED, Q5/footprint blocked,
and Part V stopped. All three optional review advisories are addressed through
documentation and archived-evidence checks: the watchdog interrupted unbuffered
observer delivery after semantic work returned Ok; recheck classification copied
the native predicate; and the trace's complete:true field was a constant.
No new observation or retry ran. The original bounded contract follows unchanged.

**Selected 2026-10-27 after C-N1e completed and passed review.** Keep the
declaration scan. Its temporary replacement produced a small, uncertain gain;
it did not address the remaining JSX member-query timing gap. Do not start
another declaration-index experiment or token-span cache on that evidence.
The existing C-N1c profile contains substantial nested relation and variance
work inside call preparation. C-N1d counted call-cache behavior, but did not
count relation keys, relation-cache decisions or variance identities. This
increment distinguishes first-use comparisons from repeated work at those
existing owners; it does not select an optimization.

First verify the relevant ancestry in the saved C-N1c call graphs. Exclude the
report's separate recursive-total and top-of-stack sections when aggregating
tree branches. Count a matching operation only once along an ancestry path,
and label overlapping groups and truncated stacks. These historical samples
locate work; they do not establish current exclusive time or cache misses.

Use temporary request-local observation in `evaluation/relations.rs`, with the
existing candidate/call scope boundaries where needed. Observe both installed
relation-cache lookup sites (`raw_type_related_completion` and
`recursive_relation_completion`), the shared store and Maybe commit/discard
decisions, and `variances_worker_completion`'s native-symbol cache. Retain exact
relation kind/key identity, including generic key parts and intersection state;
fingerprints alone cannot establish equality. Distinguish absent entries,
returned hits, failed comparisons deliberately rechecked for diagnostics,
Maybe assumptions, overflow and dependency failure. Distinguish provisional
recursive variance hits from completed values/failures using observed lifecycle
events, not an assumption that every empty variance list is provisional.

Correlate these observations with the current candidate, containing call and
active variance computation using identities already available to those owners.
Record original source/target IDs separately from normalized cache keys when
already present. Different IDs are not proof of equivalent semantic questions.
Do not acquire extra types, symbols, recipes or displays to label a trace.
Use aggregate counters and compact identity tables rather than an unbounded
event log. Count overflow, omitted records and incomplete scopes explicitly.
Any timing collected within instrumentation is diagnostic and includes its
overhead; it cannot establish acceptance or an optimization's benefit.

Use the established four-case matrix, thirteen queries per baseline and
instrumented image: one direct round, annotated-member service initialization,
then two warm rounds. Preserve ordinary limits, exact arguments, complete raw
outcomes, stable per-image services, and original/local/remapped corpus identity.
All corresponding and repeated outcomes must match. Stop collection on drift,
resource termination or incomplete instrumentation; preserve an inconclusive
result rather than raising limits or adding retries. Use only new
`.cc/temp/c-n1f` paths. Baseline image reuse is allowed only with verified source
and archived build/compiler provenance; instrumented and restored release builds
use registered `storage-benchmark-build`. All validation uses `cctl validate`.

Publish `docs/flow-relation-demand-census.md` with the reproduction patch, exact
counting/lifecycle definitions, complete distributions, output comparisons,
build and corpus provenance, limitations, and a justified next-step disposition.
Reconcile totals and separate nested work from disjoint work. State whether
observed repeated work is required by the existing native policy or remains
unexplained; do not infer a missing cache from a hot function. A recommendation
may be one bounded owner-specific experiment, or no supported optimization.
Permanent changes are limited to this report and the current C-N1f plan status.
Restore every temporary source change, verify the original build-input hashes,
finish a registered restored build, and verify scoped process cleanup. This
observation-only increment has no new product behavior requiring a semantic
RED. Finish with format/lint and Opus 5.5 xhigh review.

C-N1 remains FAILED, Q5/settled-footprint acceptance remains blocked, and Part V
remains stopped. The original correctness, 1.5× time and 2,471,798,784-byte
footprint gates stand. No permanent optimization, altered acquisition/cache/
failure policy, compiler experiment, blocked N8c retry, acceptance rerun,
commit, merge or release is included.

### C-N1g. Deliver a complete bounded relation census

**Current result: collection complete; no optimization selected.** 26 requests attempted; 13 complete instrumented observations accepted; 0 slots skipped. All temporary source changes are exactly restored; the registered restored release build and final format/lint passed. Evidence and limits: [buffered delivery report](flow-relation-census-delivery.md). Blocking Opus 5.5 xhigh round-one review passed; four optional advisories are dispositioned in the report (two addressed, two declined). C-N1 remains FAILED; Q5/settled-footprint acceptance remains blocked and Part V stopped.

**Selected 2026-10-27 after C-N1f completed and passed review.** C-N1f stays
stopped/inconclusive. Its accepted evidence establishes that semantic work
returned before unbuffered trace serialization exhausted the process deadline;
it does not establish relation-demand distributions. This separate increment
repairs that temporary observer and makes one fixed collection attempt. It
does not raise limits or adopt an optimization.

Reuse C-N1f's exact identities, bounded aggregation, candidate/call/variance
scopes and accounting definitions. Record absent, returned-hit and reporting
recheck events at the native owner's actual branches instead of copying its
predicate. Preserve native acquisitions, cache policy, recovery and public
outcomes. Do not widen the observation question or repeat historical profiling.

Write scratch traces through a fixed-size buffered writer to unique incomplete
paths, explicitly handle serialization/flush/publication failures, and publish
the final trace only after the entire write succeeds. Remove the hard-coded
`complete:true` claim. A published trace is accepted only with full parsing,
request/image correspondence, complete counter reconciliation and matching
public output. Missing, partial, failed or resource-limited observations stop
collection. Synchronous delivery may remain on the semantic worker under the
unchanged ordinary deadline; describe that placement accurately. Coarse
collection/preparation/write timing may separate observer phases, but does not
measure exclusive native work or a performance improvement. No asynchronous
writer or product service change is needed.

Use the same four-case workload and thirteen requests per image, baseline
first then instrumented, at most twenty-six requests total. Before each image's
schedule, allow one fixed sixty-second settling interval after any build has
finished; record host conditions without waiting for a favorable load. There
are no retries or substitute cases. Keep default 60,000 ms/6,144 MiB limits,
stable scoped services and complete raw outcomes. Compare every corresponding
and repeated/direct/service result. Retain successful earlier observations if
a later request stops, but state the incomplete matrix and never generalize it
into acceptance or a complete workload census.

All new artifacts go under `.cc/temp/c-n1g`; preserve C-N1f and every earlier
attempt unchanged. Verify source/compiler/build/corpus identities, use only
registered builds/checks, restore every temporary edit, and verify exact
process cleanup. Baseline reuse is permitted only when C-N1f's restored image
and all its source/build/compiler provenance match the current inputs. Publish
`docs/flow-relation-census-delivery.md` and update only this section's current
status. The report records delivery correctness, complete available counts,
overhead and coverage limits, restoration, and at most one evidence-supported
next step. An honest stopped/inconclusive result is acceptable. Observation-only
work needs no invented semantic RED; restored-build and public-output checks,
format/lint and Opus 5.5 xhigh review finish the increment.

C-N1 remains FAILED; Q5/settled-footprint acceptance and Part V remain blocked
or stopped. Original correctness, 1.5× time and 2,471,798,784-byte footprint gates
stand. Permanent instrumentation or optimization, native-policy changes, fresh
compiler/profiler experiments, blocked N8c work, acceptance reruns, commits,
merges and releases remain out of scope.

### C-N1h. Repeat the corpus checkpoint after the correctness fixes

**Measured 2026-10-27: attempt-02 checkpoint FAIL; bounded measurement complete,
uncommitted.** See [flow-corpus-checkpoint-attempt-02.md](flow-corpus-checkpoint-attempt-02.md).
Registered `vrun-4f257f85-2d14-4f9f-8fbc-5806e187bcb9` passes 16/16 direct and
16/16 service journeys. All exact member comparisons, five Q4 summaries and
paired/repeated public outcomes pass after C-N1a/b. All five warm member samples
still breach 1.5×. Q5 was eligible and completed the original fixed sequence;
its independent equality and no-flow gates are PASS, with 1 timing
breach. The 60-second physical footprint is 2304061440 bytes
(PASS against 2,471,798,784). Three independent corpus brackets pass;
prior evidence and accumulated work are preserved, and both private services
have verified cleanup. The registered build was source-bound; its unchanged
image retains C-N1g mapped compiler provenance, with fresh capture-process
PATH/hash/version checks and the no-fresh-compilation observation disclosed.
Attempt-01 remains historically failed; C-N1a–g records/advisories are unchanged.
No repair, optimization, rerun, commit or phase advancement occurred. The selected review passed; all three optional advisories were addressed
with disclosure, an audit addendum and grammar corrections. Return the complete
failed gate ledger to the owner for any separately authorized next increment.
Checkpoint acceptance is not claimed. **Capability F remains incomplete; Part V stays stopped.**

Use new receipts under `.cc/temp/c-n1/attempt-02/` and publish
`docs/flow-corpus-checkpoint-attempt-02.md`. Preserve C-N0, attempt-01 and
C-N1a–g byte-for-byte. Before the registered runner replaces its three generated
slots (`.cc/temp/native-corpus-current.json`,
`.cc/temp/native-corpus-service-current.json` and
`.cc/temp/native-corpus-build-inputs.json`), copy and hash their old bytes into
attempt-02 and verify the attempt-01 archives. Only these generated slots may
be replaced; no historical receipt or report is a scratch destination.

Verify original/local/remapped corpus identities before use and after each
executed stage. Adapt copies of the existing C-N0 scratch tools solely for new
output locations and complete evidence retention; keep their immutable baseline
reads, native comparisons, fixed workload, request sequence and limits intact.
Archive and hash every executable controller revision before using it. Capture
the observed compiler path/hash/version, source/build inputs, actual canonical
wrapper hashes, build receipt, binary identity and host conditions. (HK,
2026-12-03: `cctl validate` executes the wrapper of the worktree the run
targets, as the receipt's `origins.executablePath` records.)

Run registered `native-corpus-journeys` once, serially with other builds, at
default limits. Preserve its terminal result, both reports and build inputs
even if it fails. Retain all exact native comparisons, five Q4 summary checks,
round/direct-service equalities and only the existing permitted JSX omissions.
Do not modify the comparator, captures, corpus, production or maintained tools.

Run the existing four-target Q5 sequence only when the registered journeys,
direct replay and independent identities pass and their binary/source binding
still holds. Otherwise report Q5 and its settled-memory measurement as blocked.
A timing breach still fails the checkpoint and stops Part V, but does not
replace this correctness prerequisite or prevent completing the eligible Q5
measurement. Preserve the four declaration roots, two direct rounds, lexical
service initialization, two warm rounds and 0/10/30/60-second footprint sequence.
Explicitly assess every recorded equality; the old scratch tool does not assert
them. Record primary/secondary gap reasons and absence of `flow_required`.
Q5's old counts remain product observations, not native goldens.

Compare every corresponding unrounded C-N0 timing, with the original cold
startup distinction and **1.5×** direct/warm limit. Compare the 60-second
`phys_footprint` to **2,471,798,784 bytes**; retain earlier samples and RSS as
supporting data. Report all failures, missing samples and host/sampling limits.
Keep a failed result; no favorable retries, raised budgets or private repairs.
An honest failed/blocked attempt is a complete evidence deliverable, not phase
advancement. Identify at most one bounded next action from the results.

Verify exact private-service cleanup and preservation of accumulated work.
Permanent edits are limited to the new report and this section's current status.
Use Opus 5.5 xhigh review. Measurement-only work needs no invented semantic RED
or full Rust rerun. No compiler/profiler experiment, blocked N8c work, production
optimization, Part V implementation, commit, merge or release is included.
Capability F remains incomplete; Part V stays stopped unless all original
checkpoint gates are measured and satisfied and the owner accepts the result.

### C-N1i. Compare source-bound before/after member profiles

**Current status, 2026-10-27: STOPPED / INCONCLUSIVE before collection.**
The reconstructed registered build passed, then the scratch collector failed
to locate Cargo's package build-output directory. The journal restored all
current bytes/modes and all four modules; the single required restored-current
registered build and final format/lint passed. Both source-bound images and
failure/recovery receipts are archived. **0/34 queries, 0/8 profiles, zero
private services; all slots skipped.** No replacement collection or optimization
was attempted. See [the stopped diagnostic report](flow-member-before-after-profile.md).
The before/after attribution objective remains unresolved. Round-one review's
blocking report chronology error is corrected: the corpus before bracket ran
after reconstruction/restoration and before the current build, overlapping
neither. Optional documentation advice is addressed; re-review is pending.
No build or measurement was rerun for this correction. Both failed checkpoints,
attempt-02's six timing breaches, Capability F's incomplete status and the
Part V stop remain binding.


**Selected 2026-10-27 after attempt-02 passed evidence review.** Attempt-02
passes corpus correctness, Q5 equality/reason checks and settled footprint;
five warm member samples and one direct Q5 sample still fail the original
timing bound. All three optional review advisories were addressed without
another measurement. The failed checkpoint remains binding; Part V is stopped.

The owner verified a new premise: all **982** C-N0 recorded build inputs match
Git objects at `1d203535f29620e7c2c131ac127fafcad05e519f`. Current inputs comprise
those paths plus four new narrowing modules; 47 shared files differ.
`Cargo.toml`, `Cargo.lock`, `build.rs`, `.cargo/config.toml` and the registered
reference benchmark also match that revision. The original C-N0 executable is
not available, but these identities permit a **reconstructed source-equivalent
diagnostic image**, distinct from the historical executable and acceptance
baseline. Earlier profiles lacked this before/after comparison.

Make one bounded comparison of current and reconstructed C-N0 images on the
existing three member cases and annotated-member Q4 control. This investigates
the persistent warm-member cost; it does not erase or separately investigate
the isolated Q5 direct breach. Preserve the original C-N0 timings and both
failed checkpoint attempts. No optimization, revised threshold or new
acceptance attempt is selected.

Before temporarily changing any source, archive the current executable, all
current build inputs and exact file bytes/modes, and prepare a verified
restoration script and journal. Reconstruct only differing recorded source
paths from the verified commit and temporarily move the four extra source
modules into the new scratch archive. Never reset the branch/index or touch
historical evidence. Require the reconstructed input set and hashes to equal
C-N0 exactly. Build through registered `storage-benchmark-build`, preserve the
resulting image and its actual build/compiler provenance, then restore all
current bytes and finish a registered restored build **before querying either
image**. Any failure triggers restoration and an honest stopped result.

Use only `.cc/temp/c-n1i/` for new receipts, source/image archives and controllers.
Verify original/local/remapped corpus identity and each image's own expected
public output: reconstructed C-N0 against immutable C-N0, current against
attempt-02. The different member coverage between images is intentional and
must be reported, not forced equal or called an optimization. Within each image
all repeated/direct/service stdout, stderr, exit and signal results must match.

Current image first, reconstructed C-N0 second: each executes four direct
queries, one annotated-member service initialization, two warm four-case
rounds, then one separately sampled request per case: **17 per image, at most
34 requests**. Keep default product limits and exact corpus arguments. Use a
fixed 60-second settling interval before each image's schedule; record host
conditions without waiting for favorable load. For sampled requests, start a
10-second, 1-ms `sample` capture 100 ms before the query. These four queries
are profiling observations, separate from uninstrumented timing. Keep idle
tails, incomplete/truncated stacks and absent short-lived workers visible;
no replacement samples or retries. Each image has its own identified private
service, stopped and verified before the next image.

Compare uninstrumented timings as diagnostic observations, never a replacement
for C-N0 gates. Reconcile profile trees, isolate the semantic worker from
waiting threads, distinguish inclusive/overlapping branches from exclusive
leaves, and exclude the report's duplicated summary sections. Map prominent
differences to the correct archived source revision and visible native demand
or early-refusal paths. Samples and source differences do not alone establish
redundancy, exact phase time or a single historical cause. Recommend at most
one supported next action, or explicitly state that attribution remains
inconclusive; do not implement a speculative cache or skip native work.

Publish `docs/flow-member-before-after-profile.md` and only this section's
current status. Snapshot every executed script revision before execution;
retain source/build/compiler/corpus/outcome/profile/cleanup receipts. Verify
exact restoration and preservation, final registered format/lint and Opus 5.5
xhigh review. This throwaway diagnostic has no new behavior requiring semantic
RED/GREEN. No TypeScript compiler capture, blocked N8c work, permanent code or
policy change, Q5 expansion, Part V, commit, merge or release is included.

### C-N1j. Collect profiles from the verified archived images

**Current result: collection complete; no safe optimization established.**
The reuse-only C-N1j diagnostic completed 34/34 own-image-exact requests and
eight fixed samplers, with no retry or skipped slot. Both private services exited,
all controller children settled, and all three corpus brackets passed. All eight
call graphs reconcile; Q4 semantic workers were absent from both samples.
Warm diagnostic ratios are 1.37–1.52× for annotated/contextual members and
4.33–5.23× for JSX, with workload and host differences limiting causality.
[Comparison and receipts](flow-member-profile-comparison.md) retain those limits,
source/image preservation and the passed Opus 5.5 xhigh review reported by the
owner. All four optional round-one advisories are addressed through corrected
chronology, exact compiler-stream bindings, stronger historical parser checks
and explicit Q4 control limits. No fresh review of those revisions is claimed.
No optimization or acceptance rerun occurred. Both C-N1 acceptance attempts remain
FAIL, attempt-02's six timing breaches bind, Capability F remains incomplete,
and Part V remains stopped.

**Selection context (2026-10-27).** C-N1i stopped before all 34
queries because its provenance collector confused the executable target
`tsparse` with Cargo package `typescript-parser`. Both registered builds
passed, exact current-source restoration passed, and recovery archived both
images with source maps, actual package build output and compiler observations.
The accepted result and round-two blocking review for
`run-228d4f0c-4861-4de9-a71f-6fad989bdf82.before-after-profile` establish that
the stopped disposition passed review; the report's earlier pending-review
wording is historical. None of its measurement obligations were achieved.

The selected alternative is **reuse of the two archived images**, without a
new build or another source reconstruction. Owner verification found both
executable hashes, embedded build IDs, all 982/986 archived input hashes and
all 986 live current inputs intact. The reconstructed image is
`6f9e14080cf16023d305e61b5cf1147f7761923d452927601d55fbb9c6a11bcb`
(build `18e284d66b993830-7766`, registered
`vrun-ef72c632-6c6b-41d9-b82d-70915bf904dc`). The current image is
`e563edca25bdbbe85d02e30fee65c48f7005d4998de080637826e5e487d42155`
(build `18e2855f094b12c8-a0e3`, registered
`vrun-d51635ce-0905-45f1-97fd-c035e3636746`). Both are in
`.cc/temp/c-n1i/images/`; their corresponding source archives and build receipts
remain immutable. The current release executable matches the current image.

Post-failure provenance is sufficient for this **diagnostic**: the successful
registered builds, exact input sets, archived compiler mappings and package
output tied to image bytes establish usable source-bound artifacts. Rebuilding
would add source replacement and build cost without repairing the missing
historical observations. Keep those limits explicit: parsed build-environment
observations lack raw streams, one preliminary strings stream was not retained,
and the reconstructed image is not the unavailable historical C-N0 executable.
No new evidence may be described as retrospectively repairing those receipts,
replacing the acceptance baseline or proving historical causation.

Use only `.cc/temp/c-n1j/` for new scripts, image copies and receipts. Reverify
the archived identities, source maps, build results and embedded IDs before
copying the executables with their modes into the new directory. Record a new
reuse-admission receipt pointing to the original evidence and its limitations;
do not fabricate C-N1i's missing successful `builds-complete.json`. No build,
source mutation or repair of the old collector is needed. Stop on provenance
or input drift without rebuilding. Preserve all earlier evidence and the live
source, index and release image.

Read and adapt C-N1i's prepared-but-unexecuted controller, verifier and analyzer;
they are unproved code. Offline preflight must check the complete schedule,
expected-output/argument equality, new output-path isolation and current versus
reconstructed identity selection without running a semantic query or sampler.
Check the analyzer against a saved historical profile with independently
reconciled counts. Correct offline helper defects before starting measurement,
retaining failed receipts and every executed revision. Keep new helpers small;
do not build a reusable measurement framework. No synthetic product RED is
needed for this throwaway diagnostic, which changes no delivered behavior.

Then collect the unchanged four-case matrix: annotated, contextual and JSX
member queries, plus annotated Q4 control. Current first, reconstructed second;
per image: four direct requests, one annotated service initialization, two
warm rounds of four requests, then four separately sampled requests. That is
17 per image, **at most 34 semantic requests and eight samplers**. Preserve
exact archived arguments, default 60-second/6144-MiB product limits, the local
corpus and configuration spelling, and a separate private service per image.
Use a fixed 60-second settle before each image schedule, never a favorable-load
wait. Start each fixed ten-second, one-ms sample 100 ms before its query; await
both children. Administrative identity/cleanup operations are separately
recorded and do not count as semantic requests. Only the declared lightweight
host observations and identity operations accompany measurement. Run no
build, validation, source hashing or unrelated analysis beside timed requests.

Before the first image, between cleaned-up images and after the second,
independently verify original/local/remapped corpus identity. Compare every
public outcome with that image's own immutable archived output: current with
attempt-02, reconstructed with C-N0. Require repeated and direct/service
stdout, stderr, exit and signal equality within an image. Across-image member
coverage intentionally differs; retain it as a workload difference. The Q4
control stays exact across images. After collection starts, any output,
identity, collection or resource failure stops dependent collection with no
retry or substitute slot. Cleanup always runs. Missing evidence remains
explicit; offline analysis repairs cannot authorize fresh measurements.

Publish `docs/flow-member-profile-comparison.md` and only this section's current
status. Reconcile sample call graphs without duplicated totals, separate
semantic workers from waiting threads, distinguish inclusive overlap from
exclusive leaves, and disclose missing ancestry and idle/truncated windows.
Map prominent changes to the correct archived source revision. Compare
uninstrumented times separately from sampled requests and initialization;
neither ratios nor sample counts establish exact phase costs or a sole cause.
Recommend at most one supported next action, or no safe optimization. Each
private service must be identified, stopped and confirmed exited; all child
processes finish and only owned runtime directories are removed.

Finish preservation checks, registered format/lint and Opus 5.5 xhigh review.
Both failed C-N1 acceptance verdicts and attempt-02's six timing breaches remain
binding. No optimization, new build, acceptance rerun, Q5 profiling, TypeScript
capture, blocked N8c work, Part V, commit, merge or release is included.

### C-N1k. Keep one location for each deferred property question

**Implemented and verified, uncommitted (2026-10-28 UTC).** The duplicate
property-demand location is removed through the common owner. The identical
before/after focused batches, isolated full Rust suite, format and lint passed;
all 28 fixed diagnostic requests retained exact current-baseline outputs, and
all owned services exited. [The C-N1k report](flow-property-demand-location.md)
records source/image preservation, raw timings, apparent regressions and host
limits. The removed copy is source-proven; no speedup or physical-footprint
claim is made. Both C-N1 acceptance verdicts remain FAIL, the six original
1.5x timing breaches remain binding, and Part V stays stopped. The selection
contract below is retained as the pre-edit plan and baseline premises.

Verified premises in the current source:

- `Evaluator::register_property_symbol_demand` in `property_symbols.rs`
  checks the existing `(PropertySymbolId, writing)` cache, then clones the
  same `Location` into both `TypeDemandState.location` and
  `DemandRecipe::PropertySymbolValue.consumer` on a miss.
- `Location.file` is an owned `String`. The two clones therefore retain
  separate path storage for each nonempty path. The existing demand arena
  and property-demand map already own the question and its first consumer.
- `demand_completion` dispatches property recipes before the wrapper's
  `TypeState` cache. It clones the recipe consumer before entering the
  actual read/write owner. Generic instantiation also reads the common
  demand location; no code mutates the location of a published demand.
- The C-N1j current JSX profile includes allocations and copying below
  `register_property_symbol_demand`. This observation selects a relevant
  path, but does not measure the duplicate's exclusive cost or establish
  historical regression causation. C-N1j's source-bound current image and
  exact public outputs are available for comparison.

Use the existing `TypeDemandState.location` as the only stored location for
property demands. Remove the redundant recipe field and its construction
copy; obtain the same first consumer from the common location before calling
the unchanged raw-read/write completion. Preserve the existing invariant
failure for an unresolved demand without a source. Keep property dispatch
before wrapper-cache admission, every existing cache key and installation
rule, consumer choice, ordered recovery and failure location. Do not turn
the demand wrapper into another property-value cache. This is a representation
refactor, not a TypeScript rule change. No synthetic behavior RED or test
asserting a private field layout is required. Other recipe families have
different source uses and are outside this increment.

Production scope is `src/project/semantic/evaluation.rs` and
`src/project/semantic/evaluation/property_symbols.rs`. Inventory all
`PropertySymbolValue` construction/dispatch and common-location readers before
editing. Retain prior uncommitted work above `1d20353`, exact baseline files
and the patch in new `.cc/temp/c-n1k/` evidence. Run the same explicit native-
backed public compatibility batch before and after the change:
`type_property_summary_continuation`, `type_property_lookups`,
`type_property_clone`, `type_recovery_continuation`,
`type_composite_properties`, and `flow_switch_consumers` under `tests/`.
Record the covered read/write, created/instantiated, recovery and error-location
paths and any limits. Existing expectations remain unchanged. Add a public
test only for a demonstrated coverage gap, using retained pinned-compiler
evidence; do not begin new oracle captures. Finish with the isolated registered
full Rust suite, format and lint. No other build runs alongside Rust tests.

After compatibility passes, obtain the candidate through registered
`storage-benchmark-build`; archive its executable, source inputs, embedded
build ID and actual Cargo package `typescript-parser` build evidence. Reuse
the exact C-N1i/C-N1j **current** baseline image
`e563edca25bdbbe85d02e30fee65c48f7005d4998de080637826e5e487d42155`
(build `18e2855f094b12c8-a0e3`), retaining its documented provenance limits.
Verify that all initial live build inputs match that image's source map.
The reconstructed historical image is not used. Stop on unexplained drift.

Use the same annotated, contextual and JSX member queries and annotated Q4
control, exact corpus/config/arguments and default limits as C-N1j. Freeze
and check the new controller and schedule offline before queries. Collect
four direct requests per image, baseline then candidate, followed by four
separate service blocks in baseline/candidate/candidate/baseline order. Each
block has one annotated initialization followed by one warm round of the
four cases, a fixed 30-second pre-block settle, and its own private runtime.
Stop that service and confirm exit before the next block. This is **at most
28 semantic requests**, no samplers or observer builds. Administrative
identity and cleanup calls are separate. Compare every outcome byte-for-byte
to the archived current baseline stdout/stderr/exit/signal, including expected
partial results, across images and direct/service paths. On collection or
output failure, stop dependent collection without retries and clean up;
missing measurements stay unmet.

Adapt the proven corpus verifier into the new scratch directory and verify
original/local/remapped inputs before and after collection. Use separate
receipt directories and retain the executed helper revisions, exact image
identities, UTC/monotonic windows and lightweight host observations. No task
build, test, hashing or analysis overlaps timed queries. Join every child and
confirm actual exit of only task-owned services before removing their runtime
directories. Keep historical evidence immutable. Recheck all non-scope
sources and corpus inputs at closeout.

Publish `docs/flow-property-demand-location.md` and this section's current
status. Distinguish the source-proven removed path copy from unmeasured
allocation counts, arena layout and physical footprint. Report each direct,
initialization and warm result separately, including reversed-order effects;
do not infer a speedup from a noisy aggregate. A small, tested removal of
duplicate ownership can stand without a timing-win claim. Any observed
regression or incomplete collection returns to the owner explicitly; it
cannot be hidden by retries or additional optimizations. Blocking review
uses Opus 5.5 xhigh and the repository/Ousterhout rules.

Both failed C-N1 acceptance verdicts remain binding. Attempt-02 passed
correctness, Q5 outcomes and settled footprint, but its six timing breaches
remain open. No acceptance rerun, threshold change, persistent semantic
cache, declaration index, other allocation refactor, CLI/distribution change,
TypeScript capture, blocked N8c experiment, Part V advancement, commit, merge
or release is included.

### C-N1l. Reassess the member-query design against implementation evidence

**Assessment published, review only; round-one blocking review passed.**
[The C-N1l checkpoint](flow-member-design-checkpoint.md) retains request-local
semantic ownership and the native acquisition/failure contract. Representation
profitability and performance fit remain unresolved; no next implementation or
experiment is selected. The report compares scoped alternatives and supports an
explicit owner decision to retain the current scope/gates or separately reopen
scope/acceptance. Production/tests, index and enumerated source/input/history
bytes and modes are preserved by the bounded C-N1l manifests. No product checks
or runtime measurements ran. Both C-N1 verdicts remain FAIL, all six attempt-02
timing breaches remain binding, Capability F is incomplete and Part V stopped.
The accepted C-N1k refactor remains intact and claims simpler storage only.
All five optional advisories are addressed by documentation/audit corrections;
no fresh review of those corrections or new product validation is claimed.

**Owner disposition after acceptance:** retain the existing scope, fresh-request
contract and performance gates. The accepted review establishes no specific
cost reduction sufficient to justify a next optimization, so no follow-up run
is selected. Performance closure remains blocked, with F incomplete and Part V
stopped. Reopening per-generation semantic reuse or changing acceptance requires
a separate scope decision; neither is adopted. This owner status addition
postdates the checkpoint's final document hashes and is not part of its review.

The next increment is a design checkpoint using the post-implementation-review
and Ousterhout skills. Repeated diagnostics have established substantial
demanded call/relation work but no dominant redundant acquisition. C-N1e's
declaration-index experiment was inconclusive and restored. C-N1g found few
repeated exact relation keys alongside working caches. C-N1j compared different
workloads with incomplete sampling ancestry and host/order effects. These
results warrant reconsidering the consequential design choices before another
small optimization or measurement run. They do not prove that no useful
optimization exists or that the current timing contract is unattainable.

Review the implemented Q3 member-query path, bounded to these decisions:

1. The lifetime of the evaluator, source captures, native identities and
   caches: one semantic worker/evaluator serves a request and its candidates,
   then releases its state. Separate immutable structural facts from mutable
   checker facts, failure evidence and request controls.
2. Candidate acquisition and enclosing-call preparation: selection/filtering,
   prelude ordering, relation demand, cache installation/replay and whole versus
   recoverable failures. Identify work the current public contract requires
   before proposing any faster path.
3. Representation and lookup ownership on those paths: structured member and
   symbol tables, property headers/keys and source/declaration attachment.
   Evaluate algorithms and representation before isolated copy removal. Trace
   relevant producers, consumers and tests; do not audit the entire checker.
4. The connection between the original performance contract, expanded semantic
   coverage and the retained measurements. Distinguish observed workload
   differences from unproved historical causes or unavoidable-cost claims.
   The current gates remain binding even if a different contract is recommended.

Start with `semantic/mod.rs`, `reference_search.rs`,
`evaluation/reference_symbols.rs`, `calls.rs`, `relations.rs`, `structure.rs`,
`symbol_tables.rs`, `property_symbols.rs`, `source.rs` and their directly
relevant callers/tests. Use the exact current source and the existing C-N1c
through C-N1k evidence. C-N1j profiles precede the two-file C-N1k refactor:
their call-path relevance is usable, but they are not a new profile of current
bytes. The owner has also inspected raw-member lookup and property-key paths;
their visible inclusive groups are only a small fraction of the existing
profiles and cannot alone justify another indexing experiment. Recheck any
useful hypothesis against authoritative raw evidence and its limitations.

Publish `docs/flow-member-design-checkpoint.md`, led by the design verdict.
Reassess each decision explicitly as retain, revise or unresolved, separating
design fit, implementation fit and necessary cleanup. A material finding
needs inspectable source locations, a concrete workload/change consequence,
the ownership or algorithmic mechanism, a credible alternative to retaining
the current approach, transition cost and behavior/proof obligations. Group
symptoms with the same remedy. Prefer at most three consequential findings
and select at most one next increment; do not manufacture findings to fill a
quota or prescribe another unbounded census.

The selected next action must identify verified premises and any missing
evidence, expected benefit without invented speedup estimates, a bounded
implementation or experiment, compatibility proof and an explicit stop rule.
If no useful change is substantiated, say so and identify the concrete owner
decision needed to proceed, with alternatives and consequences. A proposal
to change acceptance thresholds or the explicit deferral of a per-generation
semantic cache remains a proposal requiring a separate scope decision; this
review cannot adopt it. Neither sunk implementation effort nor the age of a
plan establishes that its design should be retained.

This increment changes only the new review, this section's current status and
new `.cc/temp/c-n1l/` review evidence. Preserve production, tests, corpus,
images, index and all older evidence. Read-only source/receipt inspection and
offline analysis of saved artifacts are allowed. No new build, product test,
semantic query, sampler, instrumentation, oracle capture or experiment is
included. Test-first is inapplicable to this review-only deliverable. Use
blocking Opus 5.5 xhigh review of the assessment; do not rerun product checks
whose checked inputs remain unchanged. Both failed C-N1 verdicts, all six
attempt-02 timing breaches, Capability F's incomplete status and the Part V
stop remain binding. Do not implement recommendations, rebaseline, commit,
merge or release.

### C-N1 on the Linux machine (2026-12-02): blocked before any journey

**Rerun at `80ef074`; verdict BLOCKED; no gate was measured.** See
[flow-corpus-checkpoint-linux.md](flow-corpus-checkpoint-linux.md).
Registered `native-corpus-journeys` failed twice, both times for environmental
reasons:

- `vrun-b8a33ac3-1e98-48c9-98e4-35ec02370531`: git-lfs is not installed, so the
  three native captures were LFS pointer files.
- `vrun-d826dfcd-d4b7-4f74-a395-b29131268285`: by the owner's ruling, the
  captures were materialized from `0206134^`, with each hash and size verified,
  then restored. The runner then failed hashing captured inputs at their recorded
  macOS absolute paths (7,879 under the old corpus prefix, 89 under
  `typescript-darwin-x64-7.0.2`).

A read-only check found all 7,968 inputs byte-identical at the remapped Linux
paths, including all 89 default libraries in the linux-x64 package. By the
owner's ruling, no `/Users` symlinks were created.

The 2026-10-27 causes are changed in source (C-N1a, C-N1b) and passed on the Mac
in attempt-02, but are unmeasured here. The annotated-generator branch of
`check_signature_declaration_completion` is still pending. The BackendModelInfo
obligation remains at its recorded 1.617× (Mac).

Q5 is blocked. It also needs its collector rebuilt and an owner ruling on the Linux
settled-footprint measure. It runs with the V7 defaults and records the effective
limits. All non-member timing gates (Q4 and Q5, direct and warm) are blocked as
well.

The next fix run's first item is a replay input remap through recorded prefixes
that keeps every hash check exact (small). The remap resolves library inputs
through the existing `sources().packageDir` locator. The annotated-generator port
needs an async-only generator-return use in the iteration owner (medium).
No product, test, fixture or tool file changed. Nothing is committed or left
running.

### C-N1c on the Linux machine (2026-12-02): measured; fails on settled memory

**Runner remap landed; C-N1 measured; verdict FAIL on one gate.** See
[flow-corpus-checkpoint-linux.md, C-N1c](flow-corpus-checkpoint-linux.md#c-n1c-the-remap-c-n0-here-and-c-n1-measured-2026-12-02).

The runner fix: `verifyCapturedInputs` (`tools/type-corpus-capture.mjs`) maps the
capture's two recorded roots to this checkout:

- `physicalRoot` to `REPLAY_CORPUS`, which both replay runners now load;
- the `compiler.binary` package to `sources().packageDir`.

Every input must:

- have a well-formed UTF-16 name, or it fails as unsupported;
- lie under exactly one root, with no empty, `.` or `..` segment after it;
- exist and match its sha256.

Publication keeps the exact paths. Seven new tests each fail without the part of the fix
they pin. The isolated fixture in `tools/type-corpus-baseline.test.mjs` now copies the
module's new dependency, `vendor-typescript-libs.mjs`.

The measured runs below used the first version of the fix (`5d417ee1…`). The review's two
added rejections (`68a1ab98…`) pass for all 7,968 real inputs, so the runs were not
repeated. `harness-test` `vrun-95059977-effc-4a14-8a12-0ad4d4a7b188` (both test files,
20/20), `format` `vrun-89df4cfc-05c5-44af-be9b-f687edc028d1` and `lint`
`vrun-bae42d5f-3ac4-4796-b92c-29d721f779fa` pass.

By the owner's 2026-12-02 decisions:

- C-N0 was rebuilt from `1d20353` (`56a8f9cd…`) and measured here with today's runner,
  which drives it unchanged. Its answers reproduce every C-N0 count.
- Settled memory is judged as RSS.

Registered `native-corpus-journeys` `vrun-f9efec67-dc69-45e2-99d1-009c7405f71f` on head
`bcba3ba`, binary `38e0d50e…`:

- 16/16 journeys per path.
- Member gaps are JSX only; the five `--type` summaries are unchanged.
- Direct/service and round answers are byte-equal.
- Warm member times are 1,921–3,611 ms against the 7,000 / 7,000 / 4,000 ms ceilings
  (cold: 9,943 ms).
- Direct member and `--type` timings are 0.53–1.39× C-N0 here, and warm `--type`
  0.31–0.74×.

Q5 (head and C-N0 binary, alternated with the journeys):

- Every `identicalToRound1` and `identicalToDirect` is true and asserted.
- No `flow_required` remains at root or cause; gaps per target fall from 2,325–5,701 to
  788–1,392.
- All 16 timings are 0.65–1.32× C-N0 here. BackendModelInfo is 0.73 / 0.67× direct and
  1.26 / 1.16× warm, so the Mac's 1.617× breach is not reproduced against C-N0 measured
  here.

The processor throttled in every pass; each sample is marked in the record.

**Failed gate:** settled service RSS after Q5 is 4,871,028,736 bytes at 0–60 s, against
2,471,798,784 (1.97×). The C-N0 binary settles at 4,829,777,920 measured the same way.
Owner: `Answered::after` in `src/service/mod.rs` releases free C-allocator memory
(`allocator::release_free_memory`) after value flow only, so the arenas a construction
search frees stay resident. Q5 measured total RSS only, so the share that is free arena
memory is inferred from value flow's measurements, not measured. This is a tool policy,
not a TypeScript port. Smallest change to try, small: release after
`ProjectRequest::Constructs` too, and possibly once after a load, since the service is
about 330 MB over the ceiling right after loading. Its reclaim and its cost after
construction searches are unmeasured. A test of the ask, and a Q5 settled-RSS rerun,
would show whether it closes the gap.

Only the runner, its two harness test files and documents changed. Nothing is committed or left running.

**Restated gate (user, 2026-12-02).** C-N1's settled-footprint gate on this machine is
1.05 × C-N0's settled RSS measured here: 5,071,266,816 bytes. Under it, C-N1c's head
(4,871,028,736) passes, and C-N1 passes on this machine. See N-trim below.

### N-trim (2026-12-02): memory given back after constructs, reference searches and loads

**Done, uncommitted; revised after review rounds 1 to 4. Chosen by the user on
2026-12-02**, together with the restated gate above. See
[flow-corpus-checkpoint-linux.md, N-trim](flow-corpus-checkpoint-linux.md#n-trim-memory-given-back-after-construction-searches-reference-searches-and-loads-2026-12-02).

**Measured first.** A throwaway probe on the corpus service read RSS and `mallinfo2`,
and timed a trim, after each request. Memory comes from three passes; times come from
the two passes that ran on a quiet machine. What a trim gave back:

| After | Given back | Trim |
| --- | ---: | ---: |
| the load, at the answer | 188–219 MB | 32–35 ms |
| the load, once its background free ended (0.24 s; still running at the answer) | 98–111 MB more (299–317 MB in all) | 33 ms (about 0.07 s for both trims) |
| `--constructs` | 1.50–2.11 GB | 125–152 ms |
| a member `--references` | 0.40–0.61 GB | 71–91 ms |
| `--references --name` | 55 MB | 8 ms |
| `--type` | 58–102 MB | 7–14 ms |
| outline | 10–15 MB | 4–56 ms |

The single trim the service makes after a load, once the background free has ended,
was not timed on its own. Show and edit requests were not probed.

**The change.**
- **Owner.** `Answered::after` (`src/service/mod.rs`) now releases after value flow,
  `--constructs`, reference searches, and any request that loaded a new generation, the
  first or a refresh.
- **Thread.** The release stays on the `Releaser` thread, off the reply path and never
  deferred.
- **Wait.** `Releaser::settle`, on the serving thread, marks without waiting which
  background frees of load-only state had begun (`project::LoadsFreeing`, numbered frees
  owned with `Release::Background`). The ask carries the mark, and the release thread
  waits for those frees and no later one.
- **Review round 1.** The first candidate waited until no free was running, so
  overlapping refreshes could keep an earlier trim pending.
- **Review round 2.** The second candidate took its mark on the release thread, so a
  refresh beginning before the thread took the ask still delayed the release.
- **Review round 3.** The third candidate kept only the latest of the queued marks, so an
  intermediate refresh's pages waited for the last refresh's free. Its pending retry
  took a new mark. Now the release thread makes one release per distinct mark in order,
  and a pending ask keeps its mark until delivered.
- **Review round 4** (owner ruling `8e43b732`). A failed send to a restarted release
  thread now keeps the asks pending and returns the failure, instead of clearing them.
  The pending-mark test settles the refresh as `Release` and checks the refresh's own
  release. The queued-load test waits for the last refresh's release. Q5 and the overlap
  ran on the fourth candidate (`26e4c67e…`), accepted as is: the source since differs by
  `#[cfg(test)]` on `Releaser::ask` and by this fix, which acts only when a restarted
  thread ends at once.
- **Obligation (nonblocking, ruling `8e43b732`): a partial retry can repeat a trim.**
  - **When.** A replacement release thread takes and trims the first of two pending
    marks, then ends before the second send. `settle` keeps both pending, so the next
    connection retries both.
  - **Effect.** The undelivered release is kept, as required. The first mark's trim
    runs twice: one extra `malloc_trim` (0.1 s or less on the corpus) and no lost memory.
  - **To close.** Clear each mark once its send succeeds, keeping only the marks not
    delivered.
- **Surfaces.** The help of `--references-serve` (`src/cli/registry.rs`, and so
  `docs/cli-reference.md`), `COMMANDS.md`, `SHARED_AGENTS_BLOCK.md` and the skill say
  when the service gives memory back. Plugin 0.1.36.

**Tests.** Ten tests. Each was shown to fail by mutation runs (green runs
`vrun-3367e7df-6362-4bdd-8cce-db9e6ea6830c`, and on the final source
`vrun-603dd124-743c-4c0f-aba0-9cee93302c0f`; all in
[the record](flow-corpus-checkpoint-linux.md#3-tests)):
- the kinds test, against each trigger removed alone, including each reference arm, and
  against every request releasing;
- the restart test, against the retry removed;
- the pending-mark test, against a new mark on retry and against the refresh's mark not
  appended;
- the send-failure test, against a failed send ignored;
- the queued-loads test, against one release for the latest mark and against the final
  mark dropped;
- the worker test, against its wait removed and against the wait on the serving thread;
- the late-refresh test, against the mark taken by the release thread;
- the two `LoadsFreeing` tests.

**Q5 on the fourth candidate's release** (`26e4c67e…`; accepted for the final source by owner ruling `8e43b732`):
- Answers are byte-identical to C-N1c's.
- Settled RSS at 10, 30 and 60 s is 2,153,058,304 bytes, under the restated gate and the
  original 2,471,798,784. The 0 s sample, 4,236,435,456, was read while the release
  ran.
- All 16 timings are 0.64–0.80× C-N0 here, every sample throttled, on a quiet machine.
  The earlier candidates measured 0.63–1.37×, moving with the machine's load.

**Overlap cost.**
- **Fourth candidate's binary.** A query sent as a construction answer arrived took about 0.05–0.2 s
  longer: outline 104–112 ms against 52–70, `--type` 254–400 against 185–232.
- **Earlier candidates.** On busier machines, up to about 0.2 s.
- **Verdict.** That is the same order as the cost accepted for value flow, so it changes
  no decision.

Value-flow, solver, fact and semantic code are unchanged. C-V1's service figure is not
expected to change and was not remeasured. `native-corpus-journeys` was not rerun,
since Q5's answers are byte-identical. The annotated-generator item (diagnosis 2)
remains open, outside this increment.

### Migration table

| Test file | Category | Task |
| --- | --- | --- |
| `type_alias_conditions.rs` | alias conditions (13 rows); `crossPredicateCall` | N2; N3 |
| `type_composite_properties.rs`, `type_equality_flow.rs`, `type_expression_operators.rs`, `type_filter_origins.rs`, `type_flow_continuation.rs`, `type_identifier_completion.rs`, `type_mixed_alias_variables.rs`, `type_native_string_values.rs`, `type_optional_joins.rs`, `type_switch_flow.rs`, `type_switch_properties.rs`, `type_inference_lifecycle.rs`, `type_graph_inferred_constraint.rs` | condition narrowing | N2 |
| `type_access_anchors.rs`, `type_assignment_continuation.rs`, `type_basic_flow.rs`, `type_flow_identity.rs`, `type_loop_cache.rs`, `type_property_lookups.rs`, `type_qualified_access.rs` | assignment refinement | N2 |
| `type_capture_boundaries.rs`, `type_capture_flow.rs` | captured reads; definite assignment | N2 |
| `type_reads.rs` | conditions, assignments, definite assignment, asserts; `automatic-read` | N2; N5 |
| `type_query.rs` | narrowed reads, `ordinary-pending`; `automatic-*` | N2; N5 |
| `type_elaboration.rs` | definite assignment, error-type receiver | N2 |
| `type_presentation.rs` | partial-child fixtures | N2 (replacement dependency) |
| `constructs.rs`, `constructs_cli.rs` | Q5 gaps | N2 |
| `type_predicate_eligibility.rs` | inferred predicates | N2 (planned N3; exact once the gate was gone) |
| `type_intrinsic_undefined.rs` | automatic type | N5 |
| `type_before_use.rs`, `type_class_expression_checks.rs`, `type_class_heritage_checks.rs` | static-block and constructor initialization reads | N2 (planned N7; exact once the gate was gone) |
| `type_property_inference.rs` | automatic property inference | N7b |
| `src/cli/references.rs` (unit), `tools/native-corpus-comparison*.mjs`, `fixtures/types/native-filter-origins/README.md` | reason vocabulary | N9 |

A row whose answer, at its task, still depends on a later family (for
example a fixture whose read crosses an `instanceof` condition) keeps its
assertion and moves to that family's task; the red run identifies such rows.

## Phase V: value relationships

**Selected to resume, 2026-10-28:** V1 is the next bounded implementation
increment under the [approved acceptance amendment](flow-acceptance-policy.md).
The earlier C-N1 development stop is superseded; its failed evidence remains.

V may proceed in parallel with N after N0. It shares no semantic owner with
N; both edit `src/analysis.rs` (N9 deletes `FlowRequired`, V7 adds
`ValueFlowLimit`) and `SKILL.md` (N9, V8), which the tasks' order serializes. Every V
fixture is executed by the dynamic oracle from V2 onward, so the transfer
table is checked for soundness as it grows.

### V1. Vertical slice through the library and the CLI

Current V1 status, 2026-10-28: implemented and uncommitted; validated on its
final bytes by the named compatibility batch, the isolated full Rust gate,
format and lint. Its first blocking review found three false-complete answers:
an anonymous `export default function`, declaration-file bindings, and
`--returns` on bindings that hold functions. They are fixed with final-outcome
RED/GREEN. The second review confirmed them and found that the guide and
skill claimed function expressions and arrows were selectable for
`--returns`. Those surfaces now state the declaration-only behavior and the
call-site workaround, and the unreachable code is removed. The third review
found absolute paths in the JSON `selection` echo; the echo now names files
relative to the configuration's directory through the existing presentation
owner, verified by final-outcome RED/GREEN. Blocking Opus 5.5 xhigh review
round 4 passed with no findings and accepted candidate 4 at
`2026-10-28T17:56:06.290Z`; the owner receipt is recorded in the V1 evidence.
This current status update postdates that review and changes no product bytes.
The continuation after the first run's
interruption fixed an effect-envelope encoding that exceeded the request
deadline on files of about 100 lines, and migrated four operation-list
contract tests; [V1 evidence](value-flow-v1-evidence.md) records the
RED/GREEN, receipts and limits. V1's project-wide effect boundary is sound but
coarse: one deferred site makes every answer partial. V2 is the next bounded
obligation and must run these authored fixtures through its dynamic oracle;
V3–V8/D and C-N1 remain open. This status does not certify all of Phase V.

V1 uses independently hand-reviewed value expectations; the dynamic oracle is
added in V2 and must then check these fixtures. No dynamic-oracle certification
is claimed by V1. In the CLI tests, `--returns` on another operation is a usage
error (exit 2); a valid value-flow request selecting a non-callable runtime
target with `--returns` is `UnsupportedTarget` (exit 1), as the design specifies.
Update the plugin skill, shared agent block and manifest scope description with
the bounded operation in this increment, alongside the registry and user guide.
Final version selection remains D; the generated Codex package is not hand-edited.

*Thesis: `tsparse --value-flow` answers sources and sinks for bindings,
initializers, assignments and direct calls/returns, in JSON and text, and
reports every form it does not yet handle as an unknown, never silence.*

- **Owns:**
  - Library: `src/value_flow.rs` (new public request/answer types),
    `src/lib.rs`; `src/project/mod.rs` (`ProjectRequest::ValueFlow`,
    `ProjectResponse::ValueFlow`, `execute_unless` arm,
    `Project::value_flow`/`value_flow_unless`, `operands()` arm);
    `src/project/semantic/mod.rs` (`value_flow` on `worker` with
    `Source::new` and no `Evaluator`); `src/project/semantic/value_flow.rs`
    and `value_flow/{facts,graph,solve,search}.rs` (new);
    `src/project/semantic/source.rs` (one read-only accessor to a file's
    captured tree and parents, for `facts.rs`).
  - CLI, without display caps: `src/cli/registry.rs`
    (`FlagId::{ValueFlow, Sources, Sinks, Returns}`, `OperationId::ValueFlow`
    and `COUNT`, the `Operation` entry with summary, details, usage, examples
    for both `--at` forms and bare and dotted `--name`, exits 0/1/2, related
    operations, `doc: docs/value-flow.md`, `limits: &[]`, and therefore no
    `--limit` in its flags, usage or examples, which V8 adds with the lists;
    `SERVICE_ADMINISTRATION`), `src/cli/request.rs` (exactly one direction,
    `--returns` scope, the test helper's operation mapping), `src/cli/query.rs`
    (delivery arm), `src/cli/value_flow.rs` (new: JSON document and text form),
    `src/cli/mod.rs`, `docs/value-flow.md` (new user guide: the contract,
    including that implicit `undefined` is never listed, so a `complete`
    `--sources` answer is not every value a slot can hold, and that
    `coverage.unknowns` are sound uncertainty, unlike the `coverage.gaps` of
    `--references` and `--constructs`, which are failed analysis),
    `COMMANDS.md` and `docs/cli-reference.md` (regenerated).
- **Red:**
  - `tests/value_flow_basics.rs` (new) with `fixtures/value-flow/basics/`
    (`expected.json`, hand-reviewed): sources and sinks of a `const`, a
    reassigned `let`, an import of an exported binding, a parameter of a
    directly called function, a call result; selection by `--at` and
    `--name` (absent and ambiguous names give the same candidates as
    `--type --name`); refusals for a type alias, an interface member and a
    type position; an unhandled form reported as `unsupported_semantic_form`;
    `coverage.assumptions`. An identity wrapper with two callers asserts only
    soundness here (its own caller's origin is reported); its precision
    belongs to V6.
  - `tests/value_flow_cli.rs` (new): JSON and text shapes for both
    directions; usage errors for neither or both directions and `--returns`
    misuse (exit 2, document on stdout with `--json`); unselected and
    ambiguous selections (exit 1); a refused type target (exit 1).
- **Validation:** each new file; `src/main.rs`; regenerate the reference
  (rules above), then `tests/cli_registry.rs`.
- **Done when:** the operation is registered and its contract tests pass, and
  the closed-table rule holds for every form the slice does not handle.

### V2. The dynamic soundness oracle

Current V2 status, 2026-10-28: implemented and uncommitted. It passed its
blocking review (round 1, no blocking findings). The review's optional advice
was then addressed or assigned to later owners. Those post-review changes are
validated on their final bytes but were not themselves re-reviewed.
`tools/value-flow-oracle.mjs` executes the authored `basics`,
`calls` and `partial` fixtures through the pinned native emitter and Node and
compares the accepted V1 CLI's answers with both the runtime observations and
the hand-reviewed projections. No production byte changed. The
[V2 evidence](value-flow-v2-evidence.md) records the inventory, the observed
and static-only rows, the negative controls, receipts and limits. V3 is next,
followed by V4–V8 and D; the existing non-member final performance and
footprint obligations and the BackendModelInfo timing obligation remain open,
and neither C-N1 nor Capability F is complete.

Current V2 disposition, 2026-10-28: next bounded increment after accepted V1.
The harness owns the authored-fixture execution and comparison path; it adds
no production execution or semantic behavior. Keep the V1 `basics` sources,
configuration and `expected.json` unchanged. Add authored observation metadata
beside them, and materialize the slot comments, recorder import and whole-line
observations in disposable copies. The analysis copy removes exactly the
recorder import and observation lines; removing only the inserted slot comments
must then recover the original source bytes. This keeps the existing Rust
fixture consumers free of instrumentation and avoids a second maintained copy
of the program. The same mechanism serves later authored fixtures.

V2 executes the existing basics program and checks its observable top-level
slots, including both identity-wrapper results. Its one-line function body
need not be rewritten to observe its parameter: retain that static expectation,
and use a small additional authored multiline fixture for direct parameter and
return observations. Include a bounded partial fixture to exercise the
located-unknown alternative. Report runtime-observed and static-only cases
separately; inline Rust regression programs are not automatically executable
fixtures. Uninitialized and implicit-undefined cases remain static controls;
untagged observations cannot count as tagged-origin coverage.

The frozen expected-answer contract is the independently authored projection
already used by V1, not a dump of current JSON: exact origins where specified,
sound inclusion for the two-caller wrapper until V6, and the recorded sink,
return and assumption controls. New fixtures declare their own hand-reviewed
projections before comparison. Runtime observations are an independent lower
bound, never a replacement for these static expectations. For a partial case,
compare a fixture-specific located unknown and its witness from the selected
query; a partial flag or an arbitrary unknown alone is insufficient. V2 owns
negative controls for both comparison paths and for copy integrity. The first
registered oracle run counts as green only with zero skipped tests; a child
test of the reasoned missing-binary skip protocol must not skip that parent
proof. V3–V8/D and the existing final-performance obligations remain open.

*Thesis: executing authored fixtures with the pinned emitter checks that every
observed runtime origin is reported.*

- **Depends on:** V1.
- **Owns:** `tools/value-flow-oracle.mjs` and `tools/value-flow-oracle.test.mjs` (new).
- **Mechanism:** each `fixtures/value-flow/<area>/` fixture marks origins with
  a `tag` property, slots with a `/*@slot name*/` marker, and observations with
  lines ending `// @observe` that call `observe("name", value)`. The tool
  compiles the fixture with the pinned native `tsc` (the
  [evidence](flow-design-evidence.md#probe-2-a-dynamic-oracle-for-value-relationships)
  probe) and runs the emitted JavaScript under Node with a recorder. It then
  runs `tsparse --value-flow --direct --json --sources` at each named slot of
  an **analysis copy** from which the `// @observe` lines and the `observe`
  import are removed (an `observe` call would make its argument escape and
  change the analyzed program). Guards: the analysis copy differs from the
  executed source by exactly those lines (line delta equals the count of
  markers and the import, every removed line matches the marker pattern), and
  every `observe` argument is a bare identifier (a property read could run a
  getter, so it is refused).
  Assertions: every observed tag's origin is reported or an unknown lies on
  the path to the slot; a fixture marked `complete` is `complete`; and the
  result equals the frozen, hand-reviewed `expected.json`. Only authored
  fixtures are executed.
- **Binary and compilers:** the tool uses `process.env.TSPARSE ?? target/debug/tsparse`
  and, like `tools/navigation-flows.test.mjs` and `tools/editing-flows.test.mjs`,
  **skips with a reason** when the binary or a pinned compiler is missing (the
  harness wrapper does not build, and a changed-scope run selects every test
  naming `tsparse` after a `src/` change). The debug binary exists after a
  registered `test` run of any Rust integration test file in this worktree,
  so each V2–V6 task runs one before its oracle run. A V2–V6 oracle run counts
  as green only when the wrapper's summary line reports `0 skipped`; gate D
  runs the harness in strict mode (`HARNESS_REQUIRE_COMPILERS=1`), which fails
  on any skip.
- **Red:** the tool's own negative controls are rejected: an expected file
  missing an observed origin, a fixture whose observe argument is not a bare
  identifier, and an analysis copy with an extra removed line; a missing
  binary yields a skip with its reason, never a pass.
- **Validation:** `cctl validate run harness-test --queue-if-busy --require-match -- tools/value-flow-oracle.test.mjs`.

### V3. Calls, dispatch, fields and classes

Current V3 sequencing, 2026-10-28: V2 is accepted by the run engine; candidate
1 passed blocking review and candidate 2 contains validated advice changes
that were not re-reviewed. Its final registered harness run passed 8/8 with
zero skips. Before extending the heap fixture inventory, **V3a** closes its
recorded identity limitation: an object's copied or mutated `tag` must not
stand in for that object's allocation identity. This is a bounded harness
prerequisite, not completion of V3 or of its production functionality.

V3a registers each execution of the existing authored tagged object-literal
site with the recorder, using object identity (for example, a `WeakMap`) to
map each allocated object to its canonical source site. Tags remain readable
fixture labels only. The temporary execution copy may wrap precisely those
registered literal spans in a helper that returns its operand unchanged.
This explicitly extends V2's earlier line-only instrumentation contract:
removal must validate every generated wrapper and its site identifier, as
well as the existing import/observation lines, and must recover the canonical
source exactly after removing slot comments. No wrapper reaches the analyzed
program. Registration must not read or write the object's properties or
invoke accessors, and it must preserve evaluation count and lexical context.

An observed object not registered at an authored origin is an explicit
identity-coverage failure, including a copy carrying a known tag; it cannot
be downgraded to an untagged observation or excused by a partial answer.
Aliases retain identity, tag mutation does not change it, and different
instances allocated at the same source site map to that same site, as the
production contract specifies. The original V2 measurements remain valid
for their no-copy fixtures and are retained unchanged. V3a's independent
review also covers the V2 advice changes. Preserve canonical V1 source and
expected-answer bytes; update stale guide/test/skill status text without
claiming runtime certification of static-only cases.

After V3a, plan the next bounded production heap/call slice against the
accepted oracle and current facts/solver. The full V3 inventory below remains
owed. C-V0 runs after the completed V3 dynamic-constraint work, before V4;
the oracle prerequisite alone does not satisfy that checkpoint.

Current V3a status, 2026-10-28: implemented and uncommitted in the test
harness. Its submitted candidate passed blocking review round 1. Six of the
seven optional advice items were then addressed and one, `COMMANDS.md`, was
deferred. The post-advice changes are validated on their final bytes but not
re-reviewed. The recorder registers each object an authored
`{tag: "NAME"}` literal allocates, by identity, with its canonical site and its
ordinal there; tags are labels only. The checked analysis copy removes the
allocation wrappers with the import and observation lines and recovers the
canonical bytes. Re-applying the one insertion list must then reproduce the
execution copy exactly. An unregistered observed object is an `identity`
failure that nothing excuses. One authored fixture, `allocations`, adds repeated allocations
at one site. Every V2 analysis copy, expected answer and canonical V1 byte is
unchanged, and no production byte changed. The
[V3a evidence](value-flow-v3a-evidence.md) records the RED/GREEN, the
controls, receipts and limits. Spread, `new`, class, array and function origins
remain unregistered and are refused, not proven. The V3 production inventory
below and its next small vertical slice, C-V0, V4–V8/D, and the final
performance, footprint and BackendModelInfo obligations remain open; neither
C-N1 nor Capability F is complete.

#### V3b. Plain-object data fields

Current selection, 2026-10-28: V3a is accepted by the run engine (candidate
2, snapshot `4982a970c0fd8743751c1499121ba7965064ac27`). Candidate 1 passed
blocking review round 1; candidate 2's six optional advice changes passed
the final registered harness, 11/11 with zero skips, without a new review.
The next increment is production field transport through the existing
library, direct CLI and service. It does not complete V3.

Current V3b status, 2026-10-28: implemented and uncommitted. Blocking review
round 1 found a silently complete empty answer at a plain `=` property
target and an overstated boundary in the registry and shared block; both are
fixed with RED/GREEN. Candidate 2 passed blocking review round 2 with no
findings. Candidate 3 added a documentation-only advice clarification and
passed format/lint in a checks-only round, then was accepted at snapshot
`1554f7a82204bd0a697553cf41fddb085d97a05f`; that clarification was not
re-reviewed. `Project::value_flow`, the direct CLI and
the service answer object-literal data fields through members, shorthand,
`=`/logical stores and dot or literal-key reads, with the additive `key` and
`owner` site members and keyed `field_store`/`field_load` steps; the
`Object.prototype` terminus table and its `lib.esnext` guard; export
reachability through fields; and object escape as a located effect in the
envelope, which now includes solver-created fields. Two owner operations give
the runtime keys of literal and dot names. `tests/value_flow_heap.rs`, the
authored `heap-fields` fixture and the oracle record the RED/GREEN; one V1
assertion migrated (exported function field: `unsupported_semantic_form` to
the uncalled-export `external_code`). The
[V3b evidence](value-flow-v3b-evidence.md) records receipts, migrations and
deferrals. The remaining V3 inventory below, C-V0, V4–V8/D, and the final
performance, footprint and BackendModelInfo obligations remain open; neither
C-N1 nor Capability F is complete. The owner plans the next increment.

**Boundary.** Model plain object-literal data properties, including shorthand,
and reads/writes under syntax-known keys. Reuse the existing source owners'
exact `Text` decisions: property names (including their signed computed
numeric branch), dot access names, and literal element-access keys. Entity
keys and other computed expressions remain explicitly deferred even if a
later value-flow solution could prove a constant. Model ordinary `=` and
logical assignments to those fields, with the existing flow-insensitive
inclusion semantics; aliases, multiple receiver origins, late receiver/value
arrivals and recursive object links must share the same `(origin, key)` slot.
Compose with the existing ordinary call/return path. This adds no `this`,
method-declaration, class, constructor, accessor, array, spread, private/symbol
key, custom-prototype or dynamic-key semantics.

**Admission and boundaries.** A property operation on another origin kind
stays a located unknown; an unknown/external receiver never becomes an empty
successful lookup. Deferred effects retain the current conservative envelope.
An object-literal `__proto__` form stays deferred. A `__proto__` write is an
external setter/escape under the design, never an ordinary data store. Plain
object reads arrive with the complete `Object.prototype` terminus key set
(ECMA-262 edition recorded, Annex B included): a terminus key is an
`external_code` read even when an own field has that key. Missing ordinary
non-terminus keys are implicit undefined and contribute no origin. Add the
planned vendored-library guard for the `Object` interface over the lib.esnext
closure now; the other origin kinds and interface tables remain later V3 work.

Removing V1's terminal field unknown requires preserving its soundness duties.
Export reachability follows these data fields to ordinary function origins;
an otherwise uncalled exported callback remains externally callable. An object
escaping through an existing unknown boundary must not hide subsequent field
mutation or callbacks. The existing coarse located-effect envelope is allowed
for these escapes until V5; no precision improvement is required here. Newly
created field nodes participate in that envelope; post-solve selection views
remain distinct. Do not introduce a second escape or property-key policy.

**Public field representation.** Extend the existing site schema additively
with optional `key` (exact string) and `owner: {kind, location}`. A field's
`location` is its owning allocation's location; `owner` makes that allocation
explicit and `key` distinguishes fields at the same location. Emit these
members only for fields. Extend field-store/load witness steps with optional
`key`; their locations remain the actual store/read. Text displays the key
and owning origin. Resolve ties by key after location/kind/owner identity,
and preserve deterministic witnesses. Existing non-field documents retain
their shape. Object-member declaration roots remain a located deferred
selection in this increment; use existing binding/expression roots to reach
fields. Member-root selection belongs to a later bounded V3 increment.

**Proof.** Add `tests/value_flow_heap.rs` and an explicit-ES-module authored
fixture `fixtures/value-flow/heap-fields/`. Start with a final-answer RED for
`const value = {tag: "A"}; const box = {item: value}; const alias = box;
const read = alias.item;`: `read` must report the actual `value` allocation,
and `value`'s sinks must include that box's `item` field and the read binding.
Derive expectations from runtime rules before running the product; check
both directions, exact ownership/key and witness sites, two same-key objects
remaining separate, later stores, receiver alternatives, nested/recursive
links, shorthand, syntax key variants, quiet missing keys, terminus reads
including an own shadow, and external/deferred boundaries. Preserve callback
entry and escape soundness when the former terminal field unknown disappears.
The existing allocation oracle observes only registered tagged payloads in
this fixture; do not observe an unregistered container or widen instrumentation
to arbitrary syntax. Existing canonical fixtures and source projections stay
intact; migrate only explicitly superseded V1 deferred-field assertions, with
the old expectation and its replacement explained in the evidence.

Exercise the new answers through the library, direct JSON/text CLI and service
(identical JSON for the same request); check ordinary success and partial exit
semantics. Run focused registered checks during development, the full Rust
suite alone once on the final production bytes, then the explicit value-flow
harness with zero skips. Preserve timestamped receipts and before/after byte
manifests. No corpus/performance rerun in this increment: C-V0 still follows
the completed V3 dynamic-constraint inventory. Update the agent surfaces for
the added field semantics, including the previously deferred `COMMANDS.md`
V2-status correction. Keep historical reports unchanged. Publish V3b evidence
and submit the bounded increment for blocking review before planning the next
V3 slice. Internal solver decomposition remains an implementation choice.

#### V3c. Direct object-member declaration roots

Selected next, 2026-10-28, from accepted V3b. One claim: selecting a direct
object-literal data-member declaration reaches its solved `(origin, key)`
field through the library, CLI and service. Support direct identifier,
quoted and numeric property names, plus shorthand names at their declaration
positions; `--name` uses only entries already present in the catalog. Sources
include later alias stores and sinks follow field loads, preserving allocation
identity and existing witnesses. A shorthand declaration root takes precedence
over its lexical read identity. Reuse the field and exact-name owners; selecting
an initializer or reconstructing a key from a type would answer another question.

Computed-name expressions retain their existing expression selection; computed
declaration roots, methods/accessors, class fields and the remaining V3 transfer
inventory below stay open. No catalog expansion, new selector syntax, heap
transfer rule or schema is required. Existing refusals, located unknowns and
the coarse effect envelope stay intact, including for unsupported names and
`--returns` on data fields. A declaration selects its own field, not a prototype
lookup; a built-in spelling alone adds no new unknown to that root.

Proof is scoped to selection: behavior-level RED/GREEN for both directions,
name/position selection, identity and unsupported boundaries; direct/service
JSON and text coverage; focused value-flow and relevant shared-selector tests,
registry checks and the existing oracle. No automatic repeat of V3b's full Rust
suite or a corpus experiment; broaden checks only for shared-owner changes or
failures that justify them. Update the agent surfaces and stale Part V status
in `docs/constructs.md`. Keep a compact `docs/value-flow-v3c-evidence.md` with
checked-byte receipts and review limitations. C-V0 and all later obligations
remain open. The frozen run handoff records current code seams and the matrix.

Current V3c status, 2026-10-28: implemented and uncommitted; focused
registered checks passed. Blocking review round 1 passed; four of its five
optional advice items were applied and passed checks, not re-reviewed.
Candidate 2 was accepted at tree `d82fab265b83610cfd058ceab512eec378bdf127`.
`Project::value_flow`, the direct
CLI and the service root a direct data member or shorthand at its literal's
own field: `value_flow/facts.rs` records the field each member defines,
`Source::select` classifies a shorthand name as its own role (Q4 maps it to
its unchanged pending failure), and `value_flow.rs` selects that field, or a
located deferred unknown when the member defines none. The text header names
a field root's key and owner. `tests/value_flow_selection.rs` holds the
RED/GREEN; two superseded deferred-root assertions migrated (heap and basics).
The [V3c evidence](value-flow-v3c-evidence.md) records receipts and limits.
Computed declaration roots (V3d, below), the remaining V3 inventory, C-V0,
V4–V8/D, and the final performance, footprint and BackendModelInfo obligations
remained open at V3c; neither C-N1 nor Capability F is complete.

#### V3d. Computed object-member declaration anchors

Selected next, 2026-10-28, from accepted V3c. The field association already
records syntax-known computed names at their complete name span. Expose those
fields by `--at` on either bracket of a computed property name. The bracket
selects the member declaration; a position inside its expression keeps the
existing expression question. This avoids stealing expression anchors or
expanding the declaration catalog, which intentionally has no computed-name
entries. Source owns the exact syntax attachment and value-flow maps it to
the existing field. Q4's behavior at all these positions stays unchanged.

Support only V3b's existing exact runtime keys and own object-literal fields.
Unknown keys, unrepresentable names, `__proto__`, patterns and unimplemented
runtime member forms stay located unknowns; type-only members are refused.
Data-member `--returns` remains refused. Add no transfer semantics, name
entries, output fields or flags. Preserve source/sink identity and the effect
envelope through the library and both CLI paths. Test both brackets, inner
expression anchors, exact-key variants and negative forms with final-answer
RED/GREEN, then focused selection/Q4/CLI/registry checks and the existing
oracle. Update affected guidance and compact V3d evidence. No full corpus or
timing campaign is due. The remaining V3 transfer inventory, C-V0 and later
obligations remain open.

Current V3d status, 2026-10-28: implemented and uncommitted above V3c tree
`d82fab265b83610cfd058ceab512eec378bdf127`; focused registered checks passed.
Blocking review round 1 passed; its five optional advice items were applied
and passed checks, not re-reviewed. `Source::select` returns a new `ComputedName`
role (the whole name span and its owning member) at a computed name's `[` or
`]` only; `value_flow.rs` roots an object-literal data member at the field
`Facts::members` already records at that span, and every other member at its
located deferred unknown; Q4 maps the role to its unchanged absence before
acquiring a checking prelude. `tests/value_flow_computed_selection.rs` holds
the RED/GREEN; the V3c row helpers moved unchanged to
`tests/support/value_flow_rows.rs`. The [V3d evidence](value-flow-v3d-evidence.md)
records receipts and limits. The remaining V3 transfer inventory, C-V0,
V4–V8/D and the final performance, footprint and BackendModelInfo obligations
remain open; neither C-N1 nor Capability F is complete.

#### V3e. Array literals and element relationships

Selected next from accepted V3d tree
`f7070df0f3e180bf82988868b5592cdb6b8fbc8b` (candidate 1 reviewed; candidate 2's
advice changes checked without re-review). Implement Part V's array-literal
allocation and one index-insensitive elements slot per allocation. Initial
elements and known numeric-key stores feed it; known numeric-key reads load
it. Keep named own fields separate, classify keys through `numbers.rs`, and
route array lookup through its own built-in terminus. `length` reads produce
a computed value; writes remain a located deferred effect because conversion
can call code. Spreads, dynamic keys, iteration, patterns, rest and other V3
families remain deferred to their existing owners. Do not add a new selector.

The proof covers allocation separation, alias/late writes, nested arrays,
stored callbacks, exact key classes, built-in reads, array escape and export
reachability through elements, in both directions and through the library,
direct CLI and service. Add one authored dynamic-oracle fixture observing
payload objects through arrays; the oracle need not identify array containers.
Use focused registered Rust and oracle checks, including the Array/Object
terminus guard, with broader testing only if implementation impact warrants it.
Update the public elements-slot description and agent guidance. Preserve the
existing effect envelope and request controls; no performance campaign or
C-V0 certification is due for this slice. The frozen V3e handoff records the
current code seams and exact supported boundary. C-N1 and F remain incomplete.

Current V3e status, 2026-10-28: implemented and uncommitted above V3d tree
`f7070df0f3e180bf82988868b5592cdb6b8fbc8b`; focused registered checks passed.
Blocking review round 1 passed; five optional advice items were applied and
passed checks, and one (object-pattern allocation) was declined as outside
the slice. The run's review then passed the final bytes. Its prototype-store
soundness gap is selected for immediate correction in V3f below, including
the inherited object behavior. V3e is accepted at tree
`52afb404e3fd34f2af4e372ab7bedb128a95baea`; acceptance does not close that gap.
An array literal is an `array_literal` origin owning one elements slot; every
numeric name addresses it on an array, other keys are named fields, and reads
reach the `Array.prototype`/`Object.prototype` terminus, `length` reads are
computed and `length` writes deferred. The graph hides field versus elements
storage, the facts classify each key for both receiver kinds, and the solver
resolves by the arriving kind; escape and export reachability follow
elements. `tests/value_flow_arrays.rs` holds the RED/GREEN, the facts guard
now covers `Array`/`ReadonlyArray`, and `fixtures/value-flow/array-elements`
extends the oracle. The [V3e evidence](value-flow-v3e-evidence.md) records
receipts, review and limits. Spreads, iteration, patterns, rest, dynamic-key
solving, the remaining V3 inventory, C-V0, V4–V8/D and the final performance,
footprint and BackendModelInfo obligations remain open; neither C-N1 nor
Capability F is complete.

#### V3f. Effects of stores through unknown receivers

Selected after V3e review: correct the complete-but-empty answer for a
function or primitive written through a built-in prototype, then read from
another object or array. For example, `a.__proto__[0] = f` mutates
`Array.prototype`, so a later `b[0]` cannot be certified absent. Handle the
whole unknown-receiver store decision at its existing solver owner, including
aliases, constructor/prototype chains and deferred receiver forms; do not
special-case the spelling of the counterexample. Preserve known own-field
and elements stores. No new precision or prototype model is required: use the
existing conservative effect envelope, located at the store and independent
of which RHS origins have arrived. Keep value escape edges and reason classes.

This explicitly includes plain objects; the previous slice's scope freeze
does not waive correctness. Begin with a final-answer failing reproduction,
then prove source/sink uncertainty and direct/service parity with focused
registered tests and independent review. The dynamic oracle is a regression
check; no new oracle framework or corpus campaign is due. Record the original
failure and checked correction in compact V3f evidence. Other V3 families,
C-V0, V4–V8/D and all final obligations remain open.

Current V3f status, 2026-10-29: implemented and uncommitted above accepted
V3e tree `52afb404e3fd34f2af4e372ab7bedb128a95baea`; focused registered
checks passed. Blocking review round 1 passed; four optional advice items
(a pinned store message, a solver unit test, a rename and two deferred-receiver
tests) were applied and passed checks, not re-reviewed, and one older docs
wording item was deferred.
`solve.rs::access` makes every store through an unknown or deferred receiver
one located effect at the store per receiver reason, independent of the
stored value and its arrival; the existing escape edge, reason classes, read
unknowns and modeled transfers are unchanged. `Graph::effect` now returns its
node, so a deferred receiver's value escapes into its store effect.
`tests/value_flow_unknown_stores.rs` holds the RED/GREEN, and the
[V3f evidence](value-flow-v3f-evidence.md) records the counterexample,
receipts and limits. Other V3 families, C-V0, V4–V8/D and the final
performance, footprint and BackendModelInfo obligations remain open; neither
C-N1 nor Capability F is complete.

#### V3g. Ordinary rest-parameter arrays

Selected from accepted V3f tree
`e41e60b9df405e17540beecb80f928373ed7fecc`. Admit trailing identifier rest
parameters on the ordinary function declarations, expressions and arrows
already modeled. Allocate one `rest` origin per function at its rest parameter,
bind that array to the parameter, and send extra arguments to its existing
index-insensitive elements storage. Fixed parameters keep their positions;
an erased TypeScript `this` parameter consumes no runtime argument. Zero
extra arguments still creates an empty rest array. Multiple calls share the
function's origin under the existing context-insensitive abstraction.

Reuse array lookup, export traversal and escape handling. External entries
supply unknown arguments to the rest array's elements, not a fabricated
external array binding. Pattern rests, spreads, iteration, async/generator
functions and other V3 families remain deferred. Use one behavior-level
RED/GREEN file, representative library/direct/service cases and a small
authored oracle fixture observing payloads through the rest array. Update
all affected guidance, including the stale shared-block claim that arrays
are deferred. No new selectors, flags or performance campaign. C-V0,
V4–V8/D and final validation obligations remain open.

Current V3g status, 2026-10-29: implemented and uncommitted above accepted
V3f tree `e41e60b9df405e17540beecb80f928373ed7fecc`; focused registered
checks and the oracle (zero skips) passed. Blocking review round 1 passed;
three optional advice items (no argument into a rejected rest's binding, one
allocation step, a help clause) were applied and passed checks, not
re-reviewed, and one was declined. `graph.rs::Function` distinguishes fixed parameters from
the rest array's elements for dispatch, uncalled exports and escapes;
`facts.rs` allocates the `rest` origin for parameters TypeScript's
`checkGrammarParameterList` admits (TS1014, TS1013, TS1047 and TS1048 forms
stay deferred), through the new shared `syntax::has_trailing_comma`.
`tests/value_flow_rest_parameters.rs` holds the RED/GREEN,
`fixtures/value-flow/rest-parameters` extends the oracle, the registry
details, shared block (its stale arrays claim corrected), skill and
`docs/value-flow.md` describe the boundary, and the
[V3g evidence](value-flow-v3g-evidence.md) records receipts and limits.
Spreads, pattern rests, iteration, the remaining V3 inventory, C-V0,
V4–V8/D and the final performance, footprint and BackendModelInfo
obligations remain open; neither C-N1 nor Capability F is complete.

#### V3h. Array and rest-array spread arguments

Selected after accepted V3g tree
`e5a5023fe553de0e6f385ab884450c9f95fee6e8`. Trace ordinary calls with
spread operands holding modeled arrays or rest arrays, through the library,
direct CLI and service. Expand contents, never container identity. Before
the first spread, argument positions stay exact. A spread's contents and
each following ordinary argument reach every fixed parameter at or after
the count of preceding ordinary arguments, plus rest elements. Each spread
adds zero to that count; each ordinary argument adds one. Empty, multiple,
interleaved and forwarded spreads therefore use the same rule. Omit
argument witness indices when positions are uncertain; retain a located
`spread` witness for the expansion.

The argument-position operation belongs with the existing function target
owner; value-dependent iteration belongs in the solver, independently of
whether the callee or any parameter consumes its yields. Non-array,
external and deferred iterables stay located effects under the existing
envelope, including zero-parameter and unused-result calls. No type-based
dispatch, array-length inference or new request control. Strings, custom
iterators, array-literal spread, patterns and other iteration remain staged
for V4; the rest of V3 and C-V0 remain open.

Use one behavior-level RED/GREEN file, exact source/sink identities and
witnesses, representative library/direct/service cases and a small authored
payload fixture. Cover late-arriving operands/contents, multiple possible
callees, no-rest and zero-parameter calls, empty spreads, fixed suffixes,
and unsupported operands without unrelated effects masking the boundary.
Update the old V3g spread-deferred control to the newly supported outcome;
retain independent unsupported controls. Run focused registered checks and
the existing oracle, plus the engine's independent blocking review. Update
affected guidance and concise evidence. No corpus/performance campaign or
claim that C-N1, V3 or Capability F is complete.

Current V3h status, 2026-10-29: implemented and uncommitted above accepted
V3g tree `e5a5023fe553de0e6f385ab884450c9f95fee6e8`; focused registered
checks and the oracle (zero skips) passed. Blocking review round 1 passed;
its three optional advice items (guidance for operands with no examined
value, a help clause, a baseline failure run of the fixture test) were
applied and passed checks, not re-reviewed; no manual review was added. `graph.rs` adds `Position`
(`Exact`/`AtLeast`), `Call::positions` and `Function::targets(Position)`,
which replaces `target`/`targets` for dispatch, uncalled exports and
escapes; `facts.rs` admits a non-import `CallExpression`'s spreads as
`Iteration`s; `solve.rs::iterate` yields an arriving array's elements or
makes one located effect per iteration and reason. Argument steps keep
`index` only for exact positions. `tests/value_flow_spread_arguments.rs`
holds the RED/GREEN, the V3g spread-call control now expects the complete
answer, `fixtures/value-flow/spread-arguments` extends the oracle, and the
registry details, shared block, skill, `COMMANDS.md` and
`docs/value-flow.md` describe the boundary. The
[V3h evidence](value-flow-v3h-evidence.md) records receipts and limits.
Array-literal and `new` spreads, patterns, other iteration, the remaining V3
inventory, C-V0, V4–V8/D and the final performance, footprint and
BackendModelInfo obligations remain open; neither C-N1 nor Capability F is
complete.

#### V3i. Ordinary tagged-template calls

Selected after accepted V3h tree
`7b1bf0919ab8c57cb83cb15f4c4eab2c47c17dcd`. Dispatch tagged templates
through the existing ordinary-function call owner. Allocate one strings
array and one distinct raw array per template site, expose the raw array
through the strings array's own `raw` field, and pass strings as argument 1
and unchanged substitutions as arguments 2 onward. Use the design's
`template_strings` / `template_raw` identities at the template span; report
primitive string pieces as `computed` at their literal-token sites, sharing
that primitive abstraction between raw and valid cooked pieces. Invalid
escapes retain raw pieces but cooked `undefined` contributes no origin.

Reuse existing array storage, lookup, call-spread iteration and external
entry/escape rules. Tags return their actual function results; substitutions
are not implicitly stringified. Untagged substitution conversions, new
receiver/`this` behavior, methods, async/generators, constructors, precise
property descriptors and the rest of V3/V4 remain outside this increment.
The arrays are frozen at runtime; existing inclusion-based stores remain
conservative overapproximations, with no new writable-descriptor claim.

Prove identity and transfer through one behavior-level RED/GREEN file,
including substitution-free and multi-substitution forms, repeated versus
different template sites, aliases/multiple tags, fixed/rest parameters,
returned arrays, `.raw`, element reads, call spreads and external/built-in
unknowns. Preserve untagged-template behavior and template type erasure.
Use final library/direct/service results and a small authored payload
fixture. Exact primitive text reconstruction is unnecessary; reuse parser
escape flags and shared substitution traversal where it asks the same
question, never a second decoder or checker-driven runtime dispatch.
Run focused registered checks and independent blocking review, update the
affected agent surfaces and concise evidence. C-V0 and remaining final
validation obligations stay open; no new performance campaign is due.

Current V3i status, 2026-10-29: implemented and uncommitted above accepted
V3h tree `7b1bf0919ab8c57cb83cb15f4c4eab2c47c17dcd`; the registered
single-file RED/GREEN, focused registered checks and the oracle (zero skips)
passed. Claude exhausted its usage limit during blocking review without a
verdict; submitted tree `44857df01bb0bae6ad635826709d9453d4165320` is
unaccepted. The Astra continuation reconciled the whole tree and all fourteen
checked-file hashes without changing product/test bytes or rerunning passed
suites. Independent engine Astra round 1 review of the complete V3i delta
from V3h at `756957ec11bd94a9646a6f4ddd7ef2597758def7` found one
blocker, F1: spread guidance omitted the template arrays. The guidance is
corrected. Independent Astra full review round 2 passed with no findings or
advisories; engine format and lint checks passed. Candidate 2 tree
`b43e3c4d78d32c35fdfd5a8b0f482695ae9719e9` was accepted at
2026-10-29T05:52:20.728Z. The owner verified all nineteen latest checked-file
hashes against the current files and accepted tree. This status note
postdates the accepted snapshot.
No manual review was added. `facts.rs` lowers each
`TaggedTemplateExpression` into the
existing `Call` (argument 1 the template's own slot, made the
`template_strings` allocation; substitutions as exact positions 2 onward),
allocates the `template_raw` array under its `raw` field and stores each
piece's `computed` origin in both arrays' elements, the cooked store skipped
for an invalid escape; the template's structural nodes add no effect of
their own. `syntax::template_parts` now owns the pieces and substitutions
for the facts and the checker's `tagged_template_substitutions` and
`template_expression_recipe`; `syntax::template_cooked` ports
`createTemplateCooked`; `syntax::is_tagged_template_chain` ports
`checkGrammarTaggedTemplateChain`, whose TS1358 forms stay deferred. The
solver, search, renderer and service are unchanged.
`tests/value_flow_tagged_templates.rs` holds the RED/GREEN and
`fixtures/value-flow/tagged-templates` extends the oracle; the
[V3i evidence](value-flow-v3i-evidence.md) records receipts and limits.
Untagged template conversions, methods/`this`, constructors, the remaining
V3 inventory, C-V0, V4–V8/D and the final performance, footprint and
BackendModelInfo obligations remain open; neither C-N1 nor Capability F is
complete.

#### V3j. Object-literal methods and call receivers

Selected after accepted V3i tree
`b43e3c4d78d32c35fdfd5a8b0f482695ae9719e9`. The claim is that an ordinary
function called through a modeled object's or array's property receives that
receiver as `this`, and arrows inside the function retain its lexical `this`.
Object-literal ordinary methods join the existing function/call/field owners;
method declarations select their owning literal's field, and `--returns`
selects their own return slot. Existing catalog names and computed-name
bracket/interior distinctions remain authoritative.

Each non-arrow ordinary function has one `this` destination at its function
site. Member calls and member tags use their actual reference receiver;
parentheses and erased wrappers preserve it, while comma, assignment and
conditional values do not. Arrows have no dynamic receiver slot. Nested
ordinary functions establish their own slot; arrows capture the existing
enclosing non-arrow slot through the native this-container owner. Calls,
rest/spread arguments, return transfer, escaping functions and uncalled
exports share their existing owners, extended to account for `this`.

This bounded increment does not model the global object, strict/sloppy free
call differences, primitive boxing or top-level `this`. A reached `this` in
those staged cases retains a located unknown, never a guessed receiver or
silent empty answer. Merely supplying an unused unmodeled receiver is not
itself an arbitrary side effect. Class members, construction, accessors,
`super`, async/generators and dynamic-key dispatch remain staged with their
existing uncertainty. No call-site sensitivity or property-descriptor model
is introduced.

Prove the shared transfer in one focused behavior-level RED/GREEN file,
including aliases/rebinding, same-named unrelated methods, returned and nested
arrows, method return roots, both directions, member tags and optional calls.
Use final library/direct/service answers and one small authored runtime
fixture, with independent expectations. Run affected registered checks and
one independent Astra blocking review; update external agent surfaces and
concise evidence. C-V0 remains after full V3; C-N1, Capability F and final
performance/footprint obligations remain open. No commit, merge or release.
The frozen V3j handoff gives the exact boundary and verified owner inventory.

Implementation delivery, 2026-10-29: shared receiver entry, lexical capture,
ordinary object methods and field/return selectors are implemented above the
accepted V3i tree, without a commit. `tests/value_flow_receivers.rs` records
behavior-level RED/GREEN and direct/service agreement; the authored
`receivers` fixture has independent payload expectations. Focused validation
receipts and checked hashes are in [V3j evidence](value-flow-v3j-evidence.md).
Independent Astra review passed candidate 2 tree
`7e3d2c5759277eba66a944d637ea6d602db8e9af`. The final advice response only
clarified historical Git LFS evidence; candidate 3 tree
`f458a386e0471f49cb9c6184473cdb68c233bf8e` passed format/lint and was
accepted at 2026-10-29T06:56:51.122Z without a second review of that prose.
The owner verified all thirty listed files against both trees and current
bytes. This status note postdates acceptance.
This status does not complete full V3, C-V0, V4–V8/D, C-N1 or Capability F,
and makes no new performance or footprint claim.

#### V3k. Ordinary object-literal accessor execution

Selected after accepted V3j tree
`f458a386e0471f49cb9c6184473cdb68c233bf8e`. For admitted own object-literal
accessors at exact keys, a read invokes the getter with the actual receiver
and uses its return; a write invokes the setter with the receiver and assigned
value, without storing that value as a data property or using the setter's
return as the assignment result. Defining an accessor does not invoke it.
Getter-only and setter-only properties keep their distinct behavior. Reuse
ordinary function entry, receiver capture, return transfer and escape, including
getter-returned functions and nested lexical arrows.

Keep accessor callables separate from the data values a normal property read
can return. Accessor ownership participates in exported-object reachability.
Implicit calls use the same dispatch owner as explicit calls and remain live
when targets or receivers arrive later; recursive reads/writes must terminate
under the existing request limits. A getter `--returns` root exposes its return
slot; setter `--returns` stays refused. Ordinary access-expression roots work
through library/direct/service. Accessor declaration field roots remain deferred
and are an explicit remaining V3 selection obligation after this execution slice.

This increment admits ordinary examined object-literal getter/setter bodies at
exact keys, including a getter/setter pair. Class accessors, `super`, dynamic
keys, prototype mutation, descriptor replacement and duplicate/data-accessor
collisions remain explicit deferred cases. Existing exact-name, built-in terminus,
`__proto__`, staged receiver and broad effect rules remain in force. The frozen
handoff specifies parameter admission and read/write witnesses.

Use one behavior-level single-file RED/GREEN suite and one authored accessor
payload fixture. Prove receiver and value identity, side effects, getter-only
and setter-only cases, later arrivals/recursion, exports/escapes, getter return
roots and final library/direct/service answers. Run focused registered checks
and independent Astra blocking review; update affected guidance and concise
evidence. This slice does not certify V3, C-V0, C-N1 or Capability F and makes
no new performance claim. No commit, merge or release.

V3k implementation status, 2026-10-29: own object getter reads and setter writes
now use shared function facts and call registration; descriptor callable slots
remain separate from data storage and participate in exported reachability.
Getter `--returns` and ordinary access-expression results reach library, direct
CLI and service. Accessor declaration field roots were deferred at the V3k
handoff; V3l below implements that selection. Other frozen non-goals remain open. Focused tests and the authored payload oracle passed (zero skips), recorded
in [V3k evidence](value-flow-v3k-evidence.md). After the test-only lint repair,
engine format/lint and independent Astra review passed candidate 2 tree
`116886b09cefa69f75f69340de43b37ae7c270fc`, accepted at
2026-10-29T07:49:30.054Z with no findings or advice. The owner verified all
24 listed final file hashes against the accepted tree and current bytes;
this status update postdates acceptance. V3, C-V0, V4–V8/D, C-N1, final
performance/footprint and BackendModelInfo obligations remain open.
No commit, merge or release.


#### V3l. Accessor declaration read-value roots

Selected after accepted V3k tree
`116886b09cefa69f75f69340de43b37ae7c270fc`. Complete the accessor-name field
selection row for the already admitted, exact-key object-literal descriptors.
A declaration field root represents the property's readable value: sources
are the owning getter's return origins, and sinks are the destinations those
returned values reach through existing graph edges. Both names of a getter/setter
pair select the same property. A setter-only property's readable value is
implicit undefined, with no origin or destination unless existing uncertainty
is reached. A setter's input remains selectable at its parameter or assignment
expression; it is not the readable field value merely because the key matches.

Keep public field metadata keyed by owning allocation and exact key. Selection
is a projection of the solved graph: it creates no property invocation, supplies
no new receiver, and joins neither setter inputs nor descriptor function objects
into getter output. Getter `--returns` keeps its own return root and setter
`--returns` remains refused. The existing effect envelope, receiver witness
filtering, built-in terminus policy, failures and request controls still apply.

Use existing declaration catalog and Source anchors, including computed-name
brackets with expression selection inside them. No computed catalog names or
new flag. Aliases of one literal share the field; same keys on distinct literals
remain distinct. All V3k deferred runtime forms remain deferred. Prove source
and sink answers and exact metadata through library/direct/service, including
read/write separation, getter-only/setter-only and external uncertainty, with
focused registered RED/GREEN and independent Astra review. This selector slice
needs no new runtime execution mechanism or performance campaign. Full V3 and
all later obligations remain open.

Implementation handoff: the existing definition owner records every admitted
property identity, and the graph root owner presents its solved data/return slot
with exact field metadata. No runtime call is added. Focused library/direct/
service proof and static oracle rows are recorded in
[value-flow-v3l-evidence.md](value-flow-v3l-evidence.md). Scoped registered tests,
oracle, format and lint pass. Round-2 engine format/lint and independent Astra
review passed candidate 2 tree `72d578bb73b91394e914f17e8f999d64bcc9bbb4`,
accepted at 2026-10-29T08:34:38.678Z with no remaining findings or advice.
The owner verified all 22 latest scoped hashes against that tree and current
bytes. This status update postdates acceptance; wider Capability F obligations
remain open.


#### V3m. Ordinary function objects and their own prototypes

Accepted bounded increment, 2026-10-29; [V3m evidence](value-flow-v3m-evidence.md)
records focused validation, independent blocking Astra review and owner acceptance.
This status does not certify full V3, C-N1 or Capability F.

Selected after accepted V3l tree
`72d578bb73b91394e914f17e8f999d64bcc9bbb4`. Treat the already examined ordinary
function origins as objects with their own exact-key fields and the function
built-in lookup boundary. Calls continue to use their existing identities and
entry/return owner. Function receivers carry that same object identity; a
function held in another function's field can read its actual receiver's fields.

Ordinary function declarations/expressions own one distinct `prototype` origin
per producing function site. That object's own `constructor` field points back
to the function. Arrows and admitted object methods/accessors start without an
own prototype, but may acquire an ordinary data property under that name.
The prototype object's fields do not become the function's fields or its
internal inheritance chain. This slice does not construct instances or model
class/inherited lookup. Prototype origins report their owning function and site.

Function `name`/`length` reads are computed origins, not built-in calls. Reads
of Function.prototype keys retain external uncertainty even under a shadow;
unknown symbol keys stay deferred. Legacy `caller`/`arguments` reads remain
external, while writes to these or non-writable `name`/`length` are explicitly
deferred effects in this slice. Exact ordinary function/prototype stores retain
aliases, late arrivals and separate owners; direct function `prototype`
replacement uses the existing flow-insensitive field policy. Existing __proto__
mutation handling remains in force.

Extend the common property classification, allocation ownership, exported
storage traversal and receiver identity operations rather than a second solver.
Prove calls through function fields, prototype isolation and ownership cycles,
computed and external members, exports/escapes, and unchanged callable/selector
behavior with focused library/direct/service tests and a small authored payload
fixture using the existing oracle. The frozen handoff bounds the proof.
Full V3, C-V0, V4–V8/D, C-N1, final performance/footprint and BackendModelInfo
remain open. Candidate 1 tree `b7d29b02b0dffad302f162b1b96db0d6a84d785a`
passed independent blocking Astra review and engine format/lint. The only advice
was an accessor documentation-anchor move, applied with evidence prose in
candidate 2 tree `6749ec8c32a93e700768ec89ed53afe3e184469b`, accepted at
2026-10-29T09:19:47.786Z after format/lint. The owner verified all 24 scoped
hashes against the reviewed/accepted trees and current bytes; executable bytes
are unchanged since review. The anchor correction was checked, not independently
re-reviewed. This owner status update postdates acceptance. No commit, merge or release.

#### V3n. Ordinary function construction and instance lookup

Selected next after accepted V3m tree
`6749ec8c32a93e700768ec89ed53afe3e184469b`. Accepted bounded increment,
2026-10-29. [V3n evidence](value-flow-v3n-evidence.md) records validation and
independent blocking Astra review of candidate `4cc123b428f2d0ec32092207358c621b9233669e`.
Candidate `e516188ef80f0f2a5c24e7554373880c448f7fc2` added only the reviewed
advice's instance-only export test and evidence prose; its focused tests and
engine format/lint passed before acceptance at 2026-10-29T10:24:37.745Z.
The owner verified all 25 latest scoped hashes against accepted and current
bytes, and all original hashes against the reviewed tree. Production bytes are
unchanged since review; advisory test/prose changes were checked, not newly
independently reviewed. Owner status prose postdates those snapshots.
Extend the existing function/call/property owners with ordinary `new`:
constructibility comes from function creation, one instance belongs to each
construction site, arguments and the instance enter the constructor, and only
object-valued explicit returns also reach the expression. Keep the design's
flow-insensitive inclusion of the instance even when a constructor returns an
object. A `constructed` destination identifies the construction site.

The instance's internal prototype links come from the constructor's own
`prototype` values, including replacement and later arrivals; they are distinct
from an own property named `prototype`. Exact reads visit candidate prototype
chains and the existing built-in terminus. Inherited methods/getters/setters
receive the original instance; ordinary writes target its own storage unless an
accessor handles them. Common lookup, propagation, witness filtering and
export/escape traversal own these relationships and terminate on cycles.
Primitive prototype values use the ordinary Object.prototype fallback. Unknown
or unmodeled values retain explicit uncertainty. No class syntax, `super`,
general descriptor mutation, dynamic/symbol-key support or precision campaign
is added by this increment.

The frozen V3n handoff defines admission, identity, filtered-return and staged
boundaries. Prove focused library/direct/service sources and sinks plus authored
payload transfers through real construction with the existing oracle. Full V3,
C-V0, V4–V8/D, C-N1 and all final performance/footprint obligations remain open.

#### V3o. Base-class constructors and callable members

Accepted after V3n tree `e516188ef80f0f2a5c24e7554373880c448f7fc2`.
Run `run-f3242b53-d768-44bb-9fa4-aaae30e4e9bf` passed its first independent
blocking Astra review with no findings or advice. Reviewed and accepted tree
`478b928f66f43203dbff2977605c880185434fe5` has passing engine format/lint;
all 31 scoped hashes match the accepted and current files. No post-review
implementation changes occurred; this owner status update follows acceptance.
[V3o evidence](value-flow-v3o-evidence.md) records focused RED/GREEN, production
paths, authored payload observations and final-byte checks.
Model non-derived, undecorated class declarations/expressions as class origins
with distinct owned prototypes. Reuse ordinary construction entry for explicit
constructors and the implicit empty base constructor. Class objects are
constructible but cannot be called as ordinary functions. Instance methods and
accessors belong to the prototype, static ones to the class object; dynamic
receivers and arrow captures use the existing owners. Class/constructor
`--returns` roots denote corresponding new-expression results, while method and
accessor roots retain their existing rules.

This slice admits exact non-private callable members. Field initializers,
parameter-property stores, static blocks, auto-accessors, private/symbol/dynamic
keys, derived classes and decorators stay explicitly deferred; the next class
increment will add initialization using the construction receiver established
here. It does not certify full V3. Prove class identity, construction versus
call rejection, static/instance separation and declaration roots through
library/direct/service and one authored runtime payload fixture. The frozen
V3o handoff records verified premises, precise boundaries and relevant checks.

#### V3p. Base-class field and static initialization

Selected next from accepted V3o tree
`478b928f66f43203dbff2977605c880185434fe5`. Model ordinary exact public-key
instance/static fields, identifier parameter properties and static blocks in
the admitted base classes. Instance initialization and constructor entry share
the class construction receiver; static initialization uses the class origin.
Reuse the retained TypeScript options for define-versus-set behavior, including
the distinction between native fields and downlevel parameter-property emit.
Field declaration roots project existing owning-instance or static storage,
without constructing a class or confusing explicit replacement returns with
the instances whose fields were initialized.

The frozen V3p handoff records current owners, pinned emitter premises, staged
boundaries and a focused library/direct/service/runtime proof. This increment
adds the receiver-aware initialization and field-root operations where absent;
it does not assume that V3o already implements them. Auto-accessors, ECMAScript
private names, dynamic/symbol keys, inheritance/super, decorators, general
descriptor changes and execution-order precision remain later work. Full V3,
C-V0, V4–V8/D, C-N1 and final performance/footprint obligations remain open.

Accepted, uncommitted, for the frozen V3p contract. Continuation run
`run-1bfb2a89-d760-4ef0-a39c-f985918871ab` accepted candidate 2 tree
`26c1afed395e8d9176793ced8dcf8c6d870689e3` after correcting two stale guidance
passages. Production, tests and fixtures were unchanged. Engine format/lint and
blocking Astra xhigh review passed with no remaining findings or advice. The
owner verified all 36 scoped hashes and the evidence file against that candidate
before this status update. [V3p evidence](value-flow-v3p-evidence.md) records the
focused library/direct/service checks and three authored pinned-emitter modes.
This does not certify full V3, C-N1, Capability F or performance/footprint gates.

#### V3q. Class inheritance and super transfers

Accepted on 2026-10-29 in run `run-0a1e52e2-1f49-4ebe-81a1-ef7a0b33a874`,
candidate 2 tree `df735fdb9e21c1c20837f2a2bf4e917aa53e544c`. Both first-round
blockers (late inheritance-link watches and opaque replacement results) were
fixed with failing reproductions. Engine format/lint and independent blocking
Astra xhigh rereview passed, with no remaining findings or advice. The owner
verified all 36 scoped hashes and the evidence file against the accepted tree
before this prose update. [V3q evidence](value-flow-v3q-evidence.md) records
16 inheritance tests, affected regressions and the oracle's 11 passes/zero skips.
Full V3, C-V0, C-N1, Capability F and final performance/footprint gates remain open.

Selected from accepted V3p tree `26c1afed395e8d9176793ced8dcf8c6d870689e3`.
Extend admitted undecorated classes with value-resolved inheritance, implicit
argument forwarding and explicit `super(...)`, and exact public-key super
reads, writes and method/accessor calls. Separate the home object's lookup base
from the actual receiver. Reuse construction, initialization, prototype,
dispatch and escape owners; field roots must include actual subclass owners.
External bases retain the design's explicit external entry/escape behavior.

The bounded run contract selects class inheritance; object-literal super,
auto-accessors, private/dynamic/symbol keys, decorators, general descriptor or
prototype mutation, execution-order precision and later V phases remain deferred.
Prove the selected transfers through library/direct/service outcomes and small
authored runtime fixtures. Internal decomposition remains open. No corpus timing
campaign or milestone certification is part of V3q.

#### V3r. Public auto-accessor initialization and storage

V3r is accepted in run `run-c88ede1a-e1bd-46ad-ace6-1ae45b62a3a5`, candidate 2
tree `1e65870c770b849eed35fffd9c83537f829047ac`. Engine round 1 identified three
blockers: normalized-key descriptor collisions, late backing arrivals, and data
definitions replacing accessors on replacement receivers. Round 2 passed after
failing reproductions and corrections, with no remaining findings or advice;
engine format/lint passed. The owner verified all 58 scoped hashes and the
evidence file against the accepted tree before this status update.
[V3r evidence](value-flow-v3r-evidence.md) records 21 focused tests, nine regression
files and oracle 12/12 with zero skips. Full V3, C-V0, C-N1, Capability F and final
performance/footprint obligations remain open.

Selected from accepted V3q tree `df735fdb9e21c1c20837f2a2bf4e917aa53e544c`.
Admit exact public-key, undecorated instance/static auto-accessors in the existing
class profile. Model TypeScript 7.0.2's backing storage and generated accessor
transfers through existing initialization, property, inheritance and selection
owners. Keep backing identity separate from public property spelling and prove
receiver behavior from the pinned emitter, including static/inherited accesses.
Declaration roots expose existing values without generating execution.

Internal representation remains open. This slice does not add authored private
names, decorators, dynamic/symbol keys, general descriptor mutation or a broad
private-brand framework. Unsupported receiver/brand cases stay explicit. Focused
library/direct/service checks and small authored runtime fixtures support the
claim; full V3 and subsequent milestone/performance obligations remain open.

#### V3s. Property access with value-resolved and dynamic keys

Accepted in run `run-8e468b22-52b2-41ec-ba0d-9bfb6654a815`, candidate 2 tree
`e0f8cc6e122cd42dedd0531d78653af9fb05ac47`. The first-round implicit-prototype
read omission was fixed with a failing reproduction and shared exact/unknown-key
reads. Engine format/lint and independent blocking Astra xhigh rereview passed,
with no remaining findings or advice. The owner verified all 24 scoped hashes
and the evidence file against that candidate before this status update.
[V3s evidence](value-flow-v3s-evidence.md) records the 27 focused tests,
affected regressions and 13 oracle passes with zero skips.
Implement element-access reads/writes under runtime string/number keys, with
singleton entity keys and monotonic dynamic-key widening as Part V specifies.
Dynamic reads join public fields/elements along the lookup chain and retain
terminus uncertainty; writes feed distinct unknown-key storage and array elements,
including accessor effects through the established property owner. Known-key
reads consult unknown-key storage, including construction and heritage prototype
reads. Later key/receiver/field arrivals remain live.

This increment selects access expressions, including calls and class super;
computed member definitions, destructuring, symbol/private identities and implicit
object-to-key conversions remain later work with explicit effects. Reuse exact
spelling/numeric owners and keep hidden backing storage out of dynamic public
lookup. Sources/Sinks and witnesses must distinguish unknown-key storage from
any literal string key without inventing a wildcard property spelling.
Focused library/direct/service and authored runtime proof support this bounded
claim; full V3 and subsequent milestone/performance gates remain open.

#### V3t. Computed public member definitions

Accepted in run `run-ef41aa22-be90-49f0-8880-13d9c97b9213`, candidate 3 tree
`65eb0c6de0ed8b86670b21ac60aaa7666e5e1c31`. After lint and projection/guidance
corrections, engine round 4 passed format/lint and independent blocking Astra
xhigh review with no findings or advice. The unavailable reviewer was replaced
with a fresh Astra xhigh seat; that interruption was not an approval. The owner
verified all 38 scoped hashes and the evidence file against the accepted tree
before this status update. [V3t evidence](value-flow-v3t-evidence.md) records
27 focused tests, affected regressions and 14 oracle passes with zero skips.
Extend value-resolved string/number and dynamic-key handling to computed public
object/class members: data properties, methods/accessors, fields and public
auto-accessors in the admitted runtime profile. Definitions, initialization and
assignment retain their distinct operations. Late keys, values and receivers use
the existing property/descriptor and initialization owners; no second key policy.

Declaration roots project existing readable storage with the established
computed-bracket/interior selection rules. Unknown-key data and descriptor
callables remain distinct, and hidden backing never becomes public data. Existing
unsupported descriptor collisions retain located uncertainty. Symbols, authored
private keys, implicit object-to-key conversions, decorators, general descriptor
mutation and later V phases remain deferred. Focused library/direct/service and
authored runtime proof support the increment; milestone/performance gates stay open.

#### V3u. Well-known symbol values and property keys

V3u review corrections (2026-10-29): library provenance is paired with the
resolved declaration's global scope, excluding ambient-module and namespace
exports. Selecting the intrinsic receiver retains a local external-value unknown
without adding an ambient effect to the admitted property read. Public guidance
qualifies the remaining non-well-known symbol deferrals. The rereview passed;
see owner acceptance below.

V3u implementation status (2026-10-29): the working tree now admits the
ECMA-262 2026 well-known symbol inventory through the configured library's
lexical global Symbol binding. Source owns dot/literal-element key spelling;
the binder owns declaration identity and Program library provenance. Runtime
symbol values are request-local primitives with canonical names, located at the
library global declaration (the earliest retained declaration in program order).
Typed text/symbol keys flow through the existing property and watcher owners.
Public symbol fields and steps add `key_kind: "symbol"`; text-key documents and
V3s unknown-key fields retain their shape. Explicit built-in symbol-member calls,
including Function.prototype[Symbol.hasInstance], stay external. The implicit
instanceof exemption is implemented in V3v below, pending engine review. `Symbol.metadata` is a proposal-only
library entry and remains external. Other protocols/private names/later V work
remain staged. [V3u evidence](value-flow-v3u-evidence.md) records scoped checks
and limits.

V3u owner acceptance (2026-10-29): run
`run-09d922dd-8812-4596-b28a-fc8317306c69` accepted candidate 2, tree
`915b92eebdd0dab55eed0608f4b63885e82affe7`, after engine format/lint
and blocking Astra xhigh rereview passed with no findings or advice. The owner
verified all 22 scoped hashes and the evidence against that tree. The final
16-test symbol suite, nine-root regression/inventory check and 15-test oracle
passed with zero skips. Full V3, C-V0, C-N1, Capability F and final resource
gates remain open.

Selected from accepted V3t tree `65eb0c6de0ed8b86670b21ac60aaa7666e5e1c31`.
Recognize the reviewed contract's well-known symbol reads through the configured
library's actual global Symbol binding. Give each well-known symbol one identity,
distinct from all strings and from other symbols. Extend shared public key,
definition/access, initialization and projection operations to these keys,
including singleton aliases, widening and built-in terminus classification.

Keep symbol field/witness identities distinguishable in text and JSON with a
minimal additive discriminator; existing string-key documents retain their shape.
Inventory the standard symbols against the pinned library closure and record any
proposal-only boundary. Symbol construction/registry calls, authored private
names, implicit conversion/instanceof/iteration/disposal protocols and later V
phases are not selected here. Their effects stay explicit. Prove focused
library/direct/service and authored runtime relationships without a performance
campaign or full-milestone claim.

#### V3v. Implicit instanceof dispatch

Selected from accepted V3u tree `915b92eebdd0dab55eed0608f4b63885e82affe7`.
Implement the reviewed `InstanceofOperator` row through existing property lookup
and call dispatch: RHS values supply `[Symbol.hasInstance]`, the RHS is `this`,
and the LHS is argument zero. Keep the operator result `computed`; hook returns
are not its value. Suppress only the language-defined Function.prototype
hasInstance terminus for this implicit operation. Explicit reads/calls remain
external, and authored/unknown-key members, getters, late prototype values and
external RHS uncertainty remain observable. Ordinary classes/functions must not
escape their LHS merely for the built-in path. Other conversions and protocols
remain staged. Prove library Sources/Sinks, direct/service parity and small
pinned-emitter payload observations, with proportionate regression checks.


V3v first-review correction (2026-10-29): the blocking finding exposed an
own-definition cutoff that dropped an inherited hook before a later static
field executes. Shared OrdinaryGet lookup now retains inherited candidates
beside own definitions, including distinct data/getter alternatives. Only
OrdinarySet retains the cutoff. The implicit built-in exemption is unchanged.
A distinct-hook Sources/Sinks reproduction failed before the fix; the authored
emitter fixture observes the inherited payload before the own field exists.
See the updated V3v evidence for final receipts and owner acceptance.

V3v implementation status (2026-10-29): the InstanceofOperator row now uses
shared property and call operations, with only its implicit Function.prototype
terminus suppressed in the member-classification owner. The operator keeps a
separate computed origin. Authored alternatives, getters, unknown storage,
late bases, effects and external uncertainty remain on the existing paths.
Primitive/noncallable candidates keep existing uncertainty rather than gaining
runtime execution semantics. Scoped proof and limits are recorded in
[value-flow-v3v-evidence.md](value-flow-v3v-evidence.md).

V3v owner acceptance (2026-10-29): run
`run-51a167a7-39d6-42be-af93-d4d5cda4694a` accepted candidate 2, tree
`fb3b1703e7af12b8bc5bed5888f1506d64730408`. Engine format/lint and blocking
Astra xhigh rereview passed with no findings or advice. The owner verified all
28 scoped hashes and the evidence against that tree. Final proof comprises
14 focused tests, 20 regression roots and 16 oracle tests, all with zero skips.
The shared-read correction retains inherited candidates beside own definitions;
stores keep their cutoff. Full V3/C-V0/C-N1/F and final resource gates remain open.

#### V3w. Implicit conversions without write-back

Shared value-based dispatch and selected callers are implemented, including candidate-specific receivers and one computed hint per conversion site. First-review corrections retain known-undefined metadata through origin identity, share logical-assignment key conversions, and remove stale deferred-template guidance. Focused proof and acceptance are recorded in `docs/value-flow-v3w-evidence.md`.

V3w owner acceptance (2026-10-30 UTC): run
`run-46878b28-0252-435a-b510-4992238f345a` accepted candidate 2, tree
`489e7473f4230e545cb661cfb435d35ce5400e9a`. Engine format/lint and blocking
Astra xhigh rereview passed with no findings or advice. The owner verified all
21 scoped hashes and the evidence against that tree. The final 18 focused
tests, 16 regression roots and 17 oracle tests passed with zero skips.
Full V3/C-V0/C-N1/F and final resource gates remain open.

Selected from accepted V3v tree `fb3b1703e7af12b8bc5bed5888f1506d64730408`.
Implement the reviewed conversion-call row for untagged template substitutions,
non-mutating arithmetic/bitwise/shift/relational operators, unary `+`, `-`, `~`,
conditional loose equality conversions, and keys of admitted property accesses
and definitions plus the `in` left operand. For non-primitive candidates, reuse
ordinary lookup/calls for Symbol.toPrimitive (computed hint), valueOf and
toString. Keep operator results computed and key identity conservative; hook
returns do not refine keys. Primitive candidates invoke nothing. Built-in
termini and unknown candidates preserve external uncertainty/escape.
Compound assignments and increment/decrement write-back, destructuring and
other protocols remain staged. Prove late alternatives, equality gating,
receiver identity and actual payload transfers, with focused library/CLI/service
and pinned-emitter evidence. No performance campaign or milestone completion.

#### V3x. Compound assignments and increment/decrement

Implemented in the working tree; final engine gates remain pending. See
`docs/value-flow-v3x-evidence.md` for scoped receipts and limits.

Selected from accepted V3w tree `489e7473f4230e545cb661cfb435d35ce5400e9a`.
Extend shared conversion and assignment owners to arithmetic/bitwise/shift
compound assignments and prefix/postfix `++`/`--`. Read the old target value,
invoke the reviewed conversions, and write a computed value through the existing
binding/property store operation. The expression result is computed, including
the converted old numeric result of postfix; raw operand/hook-return identities
must not substitute for it. Preserve getter/setter, super receiver, key
conversion, unknown-key and external-store effects. One evaluated property key
has one conversion/hint identity across its read and write. Existing assignment
and logical-assignment behavior stays covered. Patterns, private names and other
staged protocols remain outside this increment. Prove final Sources/Sinks,
representative direct/service results and authored runtime observations.

#### V3y. Primitive property reads and wrapper termini

Selected from accepted V3x tree `317a4c74c6ec76cd6a6d2cb0d95db08b6da970ae`.
Implement the reviewed property-read/terminus contract for string, number,
boolean, bigint and symbol primitives and the conservative wrapper union of
computed origins. Reuse public key classification and ordinary external call
handling. String length and indexed values are computed; actual wrapper members
are external, absent exact properties contribute no origin, and dynamic keys
retain external uncertainty. Null/known-undefined, RegExp objects and primitive
writes retain explicit boundaries unless already admitted; no new wrapper heap
or constant-value evaluator is selected. Reconcile the relevant standard keys
with the pinned library inventory and prove exact-versus-dynamic, text-versus-
symbol and primitive-versus-object distinctions through final query results.
Implementation and scoped proof are recorded in [V3y evidence](value-flow-v3y-evidence.md);
independent engine review passed; see owner acceptance below. Full V3 and C-V0 remain open.

#### V3z. Completion inventory before C-V0

Audit the current implementation against V3's stated obligations and Part V,
using accepted V3y as the baseline. Record a compact current gap list with
code/test evidence and phase ownership. Distinguish V3 omissions from work
already assigned to V4–V8 and explicit contract deferrals. This does not change
the contract, declare V3 complete or run the C-V0 measurement campaign.
Select the next bounded work from this inventory; avoid expanding V3 merely
because later features share its owners.

Current inspection: [V3 completion inventory](value-flow-v3-completion.md).
Next, close the terminus census and remaining mixed-dispatch proof gap, then authored
private members/roots and the remaining delete/object-literal-super transfers in
bounded increments. The inventory separates existing boundaries and V4–V8 work,
and records the root/measurement prerequisites still needed before C-V0; it does
not accept new deferrals or certify V3 or any later gate.

#### V3aa. Remaining terminus census and mixed dispatch proof

Implementation evidence: [V3aa scoped receipts](value-flow-v3aa-evidence.md).
The Promise/RegExp census and mixed structural/declared dispatch proof are
complete in the candidate; engine format/lint and blocking review remain final
gates. No runtime transfer changed. RegExp execution stays unfinished V3,
Promise execution stays V4, and full V3/C-V0/C-N1/F and resource gates stay open.

Selected from reviewed inventory tree `042461c57ddc63a637a6564e1f64752de5c3735c`.
Close the explicit Promise/RegExp interface census using existing inventory
owners. Record standard prototype members, language-defined own members and
proposal-only distinctions; a staged runtime boundary must not count as an
implemented lookup. Promise runtime remains V4 and RegExp runtime remains
unfinished V3. Add final-query proof for interface-typed receivers combining
structural objects and declared class implementations (`pick(flag).write(item)`),
crediting existing class-factory proof rather than duplicating it. Repair only
behavioral failures established by that focused proof. This does not close V3,
change the reviewed runtime contract or start C-V0 measurement.

V3aa owner acceptance (2026-10-30 UTC): run
`run-d56756d5-2599-46d9-ba52-b4f4af3d4637` accepted candidate 1, tree
`d4f0edcd5afb3b50ec37ed1d9d6ba3ad72cabd80`, after engine format/lint and blocking Astra xhigh
review passed without findings or advice. The owner verified all ten scoped
hashes and the evidence against that tree. The library inventory, focused mixed
dispatch/parity test and 20-test oracle passed with zero skips. This closes the
census and mixed-dispatch proof gaps, not RegExp runtime or later-phase work.
Full V3/C-V0/C-N1/F and final resource gates remain open.

#### V3ab. Authored private members and declaration roots

Selected from accepted V3aa tree `d4f0edcd5afb3b50ec37ed1d9d6ba3ad72cabd80`.
Implement private fields, methods, accessors and auto-accessors with lexical
identity tied to the declaring class, for instance and static members. Reuse
existing class initialization, call and projection owners while respecting
private receiver/brand semantics. Same-spelled private names in distinct classes
and public string keys remain distinct. Public dynamic-key operations cannot
address private storage. Keep actual construction receivers, replacement objects,
late values and side-effect-free declaration roots. Private brand tests produce
computed results without converting the private name as a public key. Invalid or
unknown receivers retain explicit boundaries rather than fabricated payloads.
This adds no descriptor/prototype framework or change to broader V3/C-V0 gates.

Implementation and focused evidence: [V3ab receipts](value-flow-v3ab-evidence.md).
`tests/value_flow_private.rs` owns payload, lexical identity, member/receiver,
selection, invalid-form, dynamic-isolation and direct/service cases; the
private-members authored oracle exercises pinned native/downlevel emission.
Review corrections cover implicit-undefined private reads/writes after callable
entry or instance initialization, with uncalled declaration controls, and
reconcile the completion inventory. The follow-up correction distinguishes
class-definition evaluation (static initializers/blocks and computed names)
from callable-body and instance-initializer entry; re-review remains pending.
Shared syntax/binding lookup changes require the existing private-access,
private-name and private-in compiler consumer regressions. Engine format/lint
and sole blocking review remain final gates; no review outcome is claimed here.


V3ab owner acceptance (2026-10-30 UTC): run
`run-fcb867e9-f2df-45ff-849a-978e0b4be8d1` accepted candidate 3, tree
`5609283517ef1dc9a09bba4767a373503a140c97`. Engine format/lint and final blocking Astra xhigh
review passed with no findings or advice. The owner verified all 30 scoped
hashes and the evidence against that tree. Final proof includes 24 focused
tests, 18 regression roots and 22 oracle tests with zero skips. Private-member
implementation/review is complete within its stated abstraction; full V3,
C-V0/C-N1/F and final resource gates remain open.

#### V3ac. Delete expression results and effects

Selected from accepted V3ab tree `5609283517ef1dc9a09bba4767a373503a140c97`.
Implement the reviewed computed result for `delete`, retaining effects from
reference-base/key evaluation and required key conversion. Deleting a property
must not read that property or call its getter/setter; non-reference operands
still evaluate normally. Keep unsupported/invalid and external receiver cases
explicit. The flow-insensitive graph retains prior storage candidates rather
than deleting facts. Reuse syntax/reference owners and existing conversion/
external-effect operations, including wrapped and optional references. Prove
result identity, getter avoidance, operand effects and conservative storage via
library/direct/service and small pinned-emitter evidence. Other V3 gaps remain.

V3ac implementation receipt: `tests/value_flow_delete.rs` exercises computed
results, target getter/setter avoidance, erased and optional references,
non-reference operands, base/key/conversion and inner-getter effects, monotone
storage, invalid/external boundaries, declaration entry and public-path parity.
The authored `fixtures/value-flow/delete` and pinned-emitter harness distinguish
actual payload origins from computed results. See `value-flow-v3ac-evidence.md`
for scoped validation and review state. Object-literal super execution, RegExp
runtime, ArraySetLength, full V3/C-V0/C-N1/F and final resource gates stay open.

Review correction: optional-chain roots and earlier guard receivers now
separate genuine short circuit from unguarded nullish continuation. Positive
operand proof depends on receiver/parameter transfer, with getter/invocation
witnesses and omitted-evaluation controls. Required intermediate reads retain
their own entry/earlier-guard checks before a later optional deletion; see the
updated V3ac evidence.

V3ac owner acceptance (2026-10-30 UTC): run
`run-2b6459f4-045e-415f-8751-edb1d7793d0e` accepted candidate 4, tree
`695c1ed1793ba155a42cbc1e89c734733ae2e8a0`. Engine format/lint and final blocking Astra xhigh
review passed without findings or advice. The owner verified all 20 scoped
hashes and the evidence against that tree. Fourteen focused tests, 22 affected
regression files and 23 oracle tests passed with zero skips. Required
intermediate-read boundaries and valid optional short circuits are covered.
Full V3/C-V0/C-N1/F and final resource gates remain open.

#### V3ad. Object-literal super properties

Selected from accepted V3ac tree `695c1ed1793ba155a42cbc1e89c734733ae2e8a0`.
Admit super property reads, calls and writes in ordinary object-literal methods
and accessors, including lexical arrows. The home object's built-in prototype
terminus supplies lookup; the actual method/accessor this supplies call and
store receivers. Reuse class-super/property owners without reading the home
object's own fields as its base. Keep explicit prototype initializers/mutation,
invalid super forms and external uncertainty within their existing boundaries.
Prove moved methods, named/computed keys, ordinary/update stores and declaration
selection without widening into arbitrary prototype support. Other V3 gaps remain.

Implementation: shared super facts now admit object methods/accessors and reuse
the lookup-only terminus operation. Focused public-path and pinned-emitter proof
is recorded in [V3ad evidence](value-flow-v3ad-evidence.md). Engine format/lint
and blocking review remain final gates; full V3/C-V0/C-N1/F and final resource
gates are open. RegExp runtime, ArraySetLength and V4–V8 remain separate.

V3ad owner acceptance (2026-10-30 UTC): run
`run-63d7c5fa-a751-4aad-9a5e-276a33ae9c1e` accepted candidate 2, tree
`664f0ad882270e73064868204fa472655eb4d68c`, after engine format/lint and blocking Astra xhigh
rereview passed without findings or advice. The owner verified all 21 scoped
hashes and the evidence against that tree. The 18 focused tests, 21-file
checkpoint and 24-test oracle passed with zero skips on unchanged runtime code;
the final help/guidance correction separately passed its focused registry test,
format and lint. Full V3/C-V0/C-N1/F and final resource gates remain open.

#### V3ae. RegExp literal storage and prototype reads

Selected from accepted V3ad tree `664f0ad882270e73064868204fa472655eb4d68c`.
Complete RegExp literal object storage and the audited RegExp.prototype /
Object.prototype terminus contract. Preserve literal origin identity while
admitting ordinary authored fields, exact/symbol/dynamic reads and writes,
and writable own lastIndex initialized to a computed value. Built-in reads
and methods remain external; no regex execution, method summaries or intrinsic
RegExp constructor admission. Reuse object/class receiver, private initialization,
conversion and escape owners so RegExp replacement receivers retain payloads.
Keep special descriptor boundaries explicit. Promise runtime stays V4.

Implementation and scoped validation are recorded in
[value-flow-v3ae-evidence.md](value-flow-v3ae-evidence.md). The independently
audited table now owns production RegExp lookup. Engine format/lint and the sole Astra xhigh review passed for candidate 9,
tree `8a62d487e31ca599bac5947b7a0471c0c03c5eb9`; the owner verified all 25
scoped hashes. No regex evaluator or method summary is claimed. ArraySetLength and V4–V8 remain separate; V3/C-V0/C-N1/F and final
resource gates remain open.

#### V3af. Array-length conversion effects

Selected above accepted V3ae tree `8a62d487e31ca599bac5947b7a0471c0c03c5eb9`.
Close the ArraySetLength conversion obligation through the existing property
write and implicit-conversion owners. An admitted array-length write converts
its incoming value; authored hooks and their actual receiver/payload transfers
must be observed, including dynamic keys, super data stores, replacement
receivers and late candidates. Ordinary object fields named length are not
array-length writes. Keep computed length reads and monotone element storage;
no numeric evaluator, destructive element removal or general descriptor engine.
Preserve explicit boundaries for genuinely unsupported paths. Test final
Sources/Sinks and representative library/direct/service results, with pinned
TypeScript-emitted runtime evidence and negative controls. Update guidance and
the completion inventory accurately. Implementation, scoped proof and owner acceptance are recorded in
[V3af evidence](value-flow-v3af-evidence.md); exact source/final-candidate review
coverage is recorded below. This slice does not itself certify C-V0;
recheck the remaining inventory before selecting that measurement checkpoint.

*Thesis: arguments, receivers, returns, fields, prototypes, accessors and
constructors transfer values, and dispatch follows values, not types.*

- **Depends on:** V1, V2.
- **Owns:** `value_flow/facts.rs` (call, `new`, member, class and
  object-literal rows of the transfer table; the built-in terminus key table,
  with the edition it records), `value_flow/solve.rs` (dynamic dispatch,
  prototype lookup, terminus reads, accessors, unknown-key fields),
  `value_flow.rs` (`field` and `--returns` roots). Property reads arrive here
  with their terminus, so no read in this or a later state is silently empty.
- **Red:** `tests/value_flow_calls.rs` and `tests/value_flow_heap.rs` (new)
  with `fixtures/value-flow/{calls,heap}/`: rest and spread arguments,
  defaults, overloads (implementation binding), generics, optional calls,
  tagged templates; callbacks stored in fields and arrays; interface-typed
  receivers with structural and declared implementations; the
  `pick(flag).write(item)` example (both targets); parameter properties, field
  initializers including `x = () => this.y` (construction `this`), static
  members, static initializers and blocks, a static and an instance method
  with the same name (distinct slots), accessors, `super.m()` receiving the
  current `this`, `super` properties, implicit derived constructors, mixins (a
  function returning a class), `C.prototype.m = f`; a function or class merged
  with a namespace (`f.x` reads the namespace's export); a dynamic-key write
  read back through a literal key, and through an object spread; built-in
  members (`arr.push(v)` then `for … of arr`, `items.map(cb)`, `o.toString()`,
  an own `toString` that still reads the terminus, `arr.length` and
  `fn.name` as `computed`, an absent optional property as implicit
  `undefined`, a tag function calling `strings.reduce(cb)` and reading
  `strings.raw`, `f.prototype.m = g` on a function declaration); implicit
  calls (a class instance with `toString` in a template, with `valueOf` under
  `+`, `<` and `++`, under `==` with a string, with an external value and not under `== null`, as a
  computed key and as an `in` left operand, and with `[Symbol.toPrimitive]`);
  `instanceof` against a class with `static [Symbol.hasInstance]` (called) and
  against an ordinary class (no escape); well-known symbol keys
  (`[Symbol.iterator]()` defined and read back); `const K = "x"; o[K]`, and a
  `let` key that gains a second value (dynamic); `super.p = v` writing the
  instance; `obj.__proto__ = p` escaping `obj` and `p`; a property name with
  an unpaired surrogate (dynamic, with an `unrepresentable_identity`
  unknown); recursion and recursive data (`a = a.next`).
  A unit test in `value_flow/facts.rs` checks the terminus table against every
  member of the corresponding interfaces (`Object`, `Function`,
  `CallableFunction`, `NewableFunction`, `Array`, `Promise`, `String`,
  `Number`, `Boolean`, `BigInt`, `Symbol`, `RegExp`) in the vendored
  `vendor/typescript-7.0.2-lib/` `lib.esnext` closure: every declared member
  must be a terminus key or a language-defined own property (the design's
  second list), or the test fails.
- **Validation:** each new file; `cctl validate run test --queue-if-busy --require-match -- src/lib.rs` for the terminus unit test;
  `tools/value-flow-oracle.test.mjs`.

#### V3af owner acceptance and C-V0a preparation

V3af candidate 2 is accepted at tree
`afaac2b42f04502ee3d9cd2a6737ec55d9adc891`. Its production/tests are identical
to candidate 1, which passed full Astra xhigh review; candidate 2 corrects only
an evidence citation and passed format/lint. All 21 scoped hashes were verified.
See [V3af evidence](value-flow-v3af-evidence.md) for validation and coverage.

C-V0a has rechecked the [existing V3 inventory](value-flow-v3-completion.md):
no remaining V3 transfer blocker was found against accepted code and scoped
proof; no behavior suites were rerun. The [preparation](value-flow-c-v0-preparation.md)
and [six-root manifest](../fixtures/value-flow/command-center-c-v0/requests.json)
freeze runtime anchors, source hashes, directions and CLI requests for C-V0,
V7 and C-V1. The intended `SpecWorkflowCleanupPort.observe` parameter is the
implementation `target` in `workflow-cleanup-port.ts:24:15`; the interface
member remains type-only and refused. Corpus preservation passed; full runtime
selection is pending first measured execution. This documentation/manifest-only
preparation awaits the sole engine review and claims no performance result.
The next task is the measured/projected C-V0 gate below, not V4. Final C-N1/F,
BackendModelInfo and footprint obligations remain open.

C-V0a is accepted at tree `f35c3c2df1a01779271d5cdb4483d7032e9e399d`
with format and full Astra xhigh review. Six source-bound requests are frozen
in `fixtures/value-flow/command-center-c-v0/requests.json`; runtime selection
remains to be checked during execution. C-V0b executes the gate with an initial
release-request screen, then full capture/projection only if no decisive failure
is already established. See [capture preparation](value-flow-c-v0-preparation.md).
This ordering changes no threshold and permits no passing claim without all
required measurements/projections.

### C-V0b execution disposition (2026-11-01)

**Blocked/unestablished at CLI admission.** The source-bound registered release
build passed; all six unchanged frozen requests exited 2 with `usage.flag_scope`
because `--value-flow` does not accept their `--limit all`. No root was selected
and no measured/projected envelope result is established. See
[C-V0b evidence](value-flow-c-v0-evidence.md) for raw captures, hashes and
preservation. Reconcile the frozen request/CLI contract before another attempt;
V4 remains gated. A future timing/memory gate failure returns Phase V to design.
This is not a passing timing, semantic partial result or completed slow query.
C-N1/F, BackendModelInfo and final footprint obligations remain open. Sole
engine review is pending; no review success is claimed.

### Checkpoint C-V0: envelope gate after the first dynamic constraints

*Thesis: the whole-universe, request-local design can fit the envelope; this
is decided before the remaining owners are built.*

- **Runs after:** V3 (the first task with dispatch, field, prototype and
  terminus constraints, whose propagation is the solver's real cost; these
  owners are needed under the demand-driven alternative too), with P2 and P3.
- **Measure** (throwaway script under `.cc/temp/`, report and binary hash in
  the evidence document): run the V3 implementation over the frozen corpus,
  direct, for the root set fixed here and reused by V7 and C-V1 (the
  parameter of `SpecWorkflowCleanupPort.observe`,
  `createAgentGatewayHandlers --returns`, the callback parameter at the
  corpus `predicate-callback` anchor, a factory `deps` parameter, a class
  `--returns`, a module-level `const`). Record facts time, solve time, search
  time, peak RSS, and counts of origins, slots, constraints and propagated
  solution entries.
- **Projection** for the forms V4 and V5 add (async, modules, patterns,
  exceptions, unknowns), which the V3 build still reports as
  `unsupported_semantic_form`: count their sites in the corpus; projected
  entries = sites × the measured mean propagated entries per constraint of the
  closest measured class (copy for patterns and modules, field for spreads and
  destructuring, call for `await` and iteration); projected time and memory =
  the measured cost per propagated entry × (measured + projected entries).
- **Gate:** measured plus projected cost ≤ 30 s per direct query and ≤ 2 GiB
  of request memory above the loaded project's footprint. If it fails, stop
  phase V and return to design (the demand-driven alternative) before V4.
- **Amended 2026-11-10 (charter, "Capability F Part V: sequencing past the
  C-V0 gate"):** the failed C-V0 gate no longer blocks V4. First correct the
  three solver complexity defects with unchanged answers, then continue V4–V8
  in bounded, tested and reviewed increments. The 30 s and 2 GiB limits are
  unchanged and are judged at V7. Every value-flow increment includes a
  regression test that fails on worse-than-linear growth of solver work. The
  C-V0b–C-V0q measurements stay as historical evidence.

### V4. Async, modules, patterns and exceptions

*Thesis: `await`, module namespaces and dynamic imports, namespaces and enums,
destructuring, spreads, iteration and `throw`/`catch` follow the table.*

- **Depends on:** C-V0.
  Amended 2026-11-10 (charter): C-V0 no longer blocks V4. V4 follows the
  solver complexity correction below the C-V0q entry, and judgment of the
  limits moves to V7.

**Amended 2026-11-10 (located unknowns; charter decision "Capability F
Part V: uncertainty model", item (2) as replaced by owner answer
`db5b16db-5174-408a-b746-6672eb3a776b`).** V4 begins by moving the
implementation to the revised Part V contract ("External code, escape and
unknowns"). It then replaces the interim deferrals of its own families with
their transfer rows. Section and row numbers below refer to
[value-flow-uncertainty-design.md](value-flow-uncertainty-design.md): its
section 3 rows R1–R18 are the removed relations, its section 5 rows 1–39 the
families, and its section 9 lists the expected test changes. No V4 increment
starts until the revised Part V passes review; until then the implemented
model stays as it is.

Rules for every V4 and V5 increment:

- Red/green at `Project::value_flow` or the CLI, both directions, for each
  family moved. Unchanged cases keep exact answers.
- An increment's changed expectations are only those that section 9 assigns
  to its families, in the stated direction. Any other change is a regression
  to explain before acceptance.
- Each increment adds, in `value_flow/solve.rs` tests beside the existing
  `assert_linear` cases, the generated shapes listed for it (design
  section 6). Each shape asserts linear counted solver work (edges,
  inclusions, worklist steps, lookups, watch replays) at three sizes, and the
  stated answer at one size.
- One whole-request corpus diagnostic on the six C-V0 roots, with raised
  deadline and memory limits, recording unknown counts by reason. It is
  evidence, not a gate.
- Oracle: `tools/value-flow-oracle.test.mjs` for every touched fixture.

#### V4a. Located boundaries and the assumption (no envelope change)

V4a lands as two reviewed candidates:

- **V4a1** changes representation only, and every answer stays the same:
  - escape through chained hubs;
  - unknown markers keyed by reason (re-keying `unknown_read`'s
    `Filter::Origin` and `conversion_receivers`);
  - the search marker guard over unpaired reachability.

  Its red/green is the scaling shapes L10 and L11, plus the guard's
  `identity` case. Across the existing value-flow roots, the oracle and the
  1,350-request comparison of the solver complexity correction, outcomes,
  origins, destinations and unknown sites stay the same. Witness paths may
  change, because markers and hub links add hops that alter the first
  breadth-first witness; each changed path is listed and explained in the
  evidence.
- **V4a2** makes the relation changes below; the representation items of
  the list are V4a1's.

Status (2026-11-11), V4a1: [evidence](value-flow-v4a1-evidence.md).
Representation only, uncommitted, review pending.
- **Hubs.** Escape uses chained hubs for every exit, in two families per
  origin: boundaries and other exits (built-in member reads, top-level `this`,
  effects). Each pair is linked once per family, and outbound hubs are
  terminals. An escaped function is entered once per family through its own
  hubs.
- **Per-exit consequences** are kept by marks that spread along outbound
  links: registration as a boundary, and "an object escapes here".
- **Shared holders.** A slot holding several markers gets one retention hub,
  and a store through markers one store hub. The store hub admits its effect
  at the store. Values there are therefore held once, not once per marker.
  Every new outbound link carries the marks already on its source hub.
- **Markers.** `unknown_read` and `conversion_receivers` are keyed by reason
  (`Filter::Reason`).
- **Search.** It expands hub chains in place, once per (hub, filter) per
  search. For `--sources` it runs the marker guard over unpaired
  reachability, and it never reports a marker as a located unknown.

After four review rounds, the 1,350-request comparison and a 1,714-request
generated extension agree with the baseline outside `path` arrays. 15
requests change paths only; the evidence explains the four classes. The four
L10/L11 scaling shapes fail on the pre-change code in `vrun-21061088`. The
alias, traversed-chain and search-work shapes failed on the round-2 code in
`vrun-caae2f6d`. Owner answer
`38c122a8-c899-4399-93f5-f70b0cce4443` made two adjustments. They, and the
two-family scope, are obligations of later increments:

- L10 and L11 assert linear escape links and value inclusions. Their totals
  stay quadratic in R5's exposure replay, and the two built-in-read shapes'
  inclusions of boundary identities in R8. V4a2, which removes both, must
  assert linear total edges, inclusions and worklist steps for all four
  shapes. The alias shape's worklist steps are quadratic before V4a1 as
  well, and are not an escape term.
- Markers are keyed by (hub, reason), not one per reason per slot, because
  four relations need a located origin:
  - `Graph::include`'s retained-value edge (V4a2);
  - `unknown_store` into an unknown receiver (V4b, row 13);
  - `unknown_read`'s inherited candidate (V4a2, R8a);
  - `project_property` over unknown instance owners (no planned removal; it
    must be rewritten first).

  Re-keying to one marker per reason per slot follows once those uses are
  gone. It also removes a recorded cost of the (hub, reason) keys: a value
  held by *k* escaped objects that passes through *p* slots costs *p* × *k*
  inclusions and retention links, where the pre-change code is linear
  (`a_value_shared_by_many_escaped_routes_through_many_aliases_is_recorded`).
- The second hub family, its marks, `Graph::retains`, and the retention and
  store hubs exist only for three things:
  - the boundary-only back edge, which V4a2 removes with `boundaries`;
  - stores into unknown receivers (V4b, R13);
  - the envelope's per-exit effects (V4b).

  After both increments, one family serves every exit. Until then, "linked
  once however many sites" holds per family.

Status (2026-11-11), V4a2: [evidence](value-flow-v4a2-evidence.md).
Uncommitted, review pending. The relation changes of the Moves list are in:
`boundary_consumers` and its state, `external_exposures`, `exposed`,
`membership_tests`, `shared_bindings`, captures and capture exposure, and the
retained-value back edge with its retention hubs are deleted; R4, R16, R8a with
the escape replay, key escape, the keys slot, possible keys, the standard
`__proto__` getter, the iteration protocol lookup for spread arguments and
guaranteed presence are implemented; every result states the three
assumptions. The effect envelope is unchanged.
- **Section 9 is incomplete for R4.** R4's unknown exists in every script, also
  without external code, and most test and oracle fixtures were scripts by
  accident. Owner answer `00a6ced4-d941-4bb8-9de7-aee482438144`: tests whose
  subject is not script semantics became modules by a last line `export {};`,
  with unchanged expectation text; script tests change as section 9 states. The
  comparison ran on the original script programs: 62 requests are "R4 only"
  under the ruling's normalization. Owner answer
  `df5fe07c-20e2-416a-a0fb-88c73f7142f4` adds the "R4 consequence" class: the
  changed binary's answer on the program's module copy, run in place, is
  byte-identical to the baseline's after the assumptions normalization. 299
  requests are in it: 297 only gain unknowns, 2 also gain a destination, and
  none loses an origin or destination. Everything else is classified by its own
  family. The evidence lists the converted fixtures.
- **Red cases moved to V4b** (owner answer `df5fe07c`). They are obligations of
  `tests/value_flow_located_deferrals.rs`, because each form stays an envelope
  effect until V4b:
  - a prototype link from `{ __proto__: ext }` (R8a) and P28's
    `{ __proto__: proxy }` literal wait for row 15;
  - P17's `delete` key escape waits for row 12;
  - P30's inherited element under argument spread waits for row 14 (or 15).
- **Marker uses.** The retained-value edge in `Graph::include` and the
  inherited case of `unknown_read` are gone. Two uses remain, so markers stay
  keyed by (hub, reason) and the shared-alias shape stays recorded:
  - `Solver::unknown_store` (V4b, row 13);
  - `Graph::project_property`, not rewritten: a construction receiver can hold
    markers of other hubs (a base class's after `super()`, an escaped
    replacement receiver), whose exits the class's own outbound hub does not
    reach, and a receiver-slot edge changes witness ties. V4b, in the
    candidate that moves unknown stores and re-keys markers, rewrites it first
    or replaces it by a projection that reads markers by reason.

  Two `Graph::inward` uses also remain, heritage from an unknown base and a
  private read on an unknown receiver. They take the inbound hub only to keep
  witness paths, and the re-keying reads them from the operand slot under
  `Filter::Reason`, so they need no increment of their own (V4a1 evidence).
- **Linear totals.** The four L10 and L11 shapes assert linear total edges,
  inclusions and worklist steps; L1, L2, L3, L4, L7 and L8 are added. The alias
  shape still asserts no worklist steps (quadratic before V4a1 too).
- **Left for V4b:** the three envelope tests of
  `tests/value_flow_scoped_boundaries.rs` that section 9 replaces still pass
  unchanged, because they exercise the envelope; a value stored into an
  external receiver keeps its unknown at the store, as on the baseline, and
  also flows into the receiver, while a store into a deferred receiver stays an
  envelope effect (row 13); and an array or
  object reaching an `unsupported_semantic_form` unknown, including the new
  iteration deferral, still starts the envelope (R15).

- **Moves:** R4–R9 and R16, in the mode without effects, plus the
  relations whose removal needs them in every mode. Specifically:
  - delete `boundary_consumers` and its state, `external_exposures`,
    `exposed`, `membership_tests` and capture exposure in `external_entry`;
  - one unknown per script-global binding at its declaration;
  - per-use unknowns for bindings with no examined definition, without the
    slot exchange (family row 32);
  - R8a: lookups that visit an escaped origin or an unknown other than the
    receiver, with the escape change event in `solve/watches.rs`;
  - the standard `__proto__` getter as a read of prototype links, including
    a dynamic key that may be `__proto__` (family rows 14 and 35), which R8's
    removal requires (P25, P32);
  - key escape at a get, set or `in` whose lookup visits an unknown or
    escaped origin, and at a `delete` or definition on a possibly unknown
    receiver (row 36; P17, P28);
  - the keys slot of each origin in escape closure (row 37; P29);
  - the `OrdinarySet` cutoff narrowed to **guaranteed presence** (Part V;
    P37). This corrects the implemented V3v cutoff, and the store tests of
    `tests/value_flow_accessors.rs`, `tests/value_flow_inheritance.rs` and
    `tests/value_flow_auto_accessors.rs` with possible-only own definitions
    widen;
  - the **possible keys** operation (row 38; P34), with `computed` origins
    classed by producing operator, used by the `__proto__` branch, the
    protocol lookups' unknown-key counting, the keys slot and key escape;
  - the iteration protocol lookup in `Solver::iterate` for the implemented
    spread arguments, with the standard yields as a numeric read through the
    prototype chain (rows 6 and 8; P18, P30);
  - escape through chained hubs (design section 6: holder–held pairs,
    terminal outbound hubs), with escaped functions entered through their
    own hubs;
  - the search marker guard over unpaired reachability (`Internal` only
    when no located unknown of the marker's reason is reachable without
    call/return pairing);
  - unknown markers keyed by reason, which re-keys `unknown_read`'s
    `Filter::Origin` and `conversion_receivers`;
  - `coverage.assumptions` becomes `["closed_project",
    "unmodified_builtins", "source_semantics"]`, and the text header gains
    `unmodified built-ins, source semantics` (charter items 2 and 3).
- **Owns:** `value_flow/graph.rs`, `value_flow/solve.rs`,
  `value_flow/solve/watches.rs`, `value_flow/facts.rs` (shared bindings,
  undefined bindings), `value_flow.rs`, `cli/value_flow.rs`. Distribution
  surfaces (`SKILL.md`, `SHARED_AGENTS_BLOCK.md`) and `docs/value-flow.md`
  describe the new assumption and output in the same change.
- **Tests that change:**
  - `tests/value_flow_scoped_boundaries.rs`: the shared-prototype, array
    iteration and membership tests become assumption controls; retained
    callbacks move to their escape site; script bindings move to their
    declaration; `indexed_admission_histories…` and
    `a_late_global_effect…` are replaced by locality tests;
  - `tests/value_flow_unknown_stores.rs` (other objects' reads, by
    assumption);
  - `tests/value_flow_basics.rs::unexamined_global_reads_and_stores_expose_possible_accessor_effects`
    (moved: the script global's unknown is at its declaration);
  - `tests/value_flow_spread_arguments.rs`: an own `Symbol.iterator` on a
    spread array becomes a deferral;
  - assumption lists in `tests/value_flow_cli.rs`, `tests/value_flow_basics.rs`,
    `tests/value_flow_selection.rs` and `tests/value_flow_computed_selection.rs`;
  - oracle fixtures `scoped-boundary-stop` and `scoped-implicit-entry`, which
    become assumption controls with the retained callback at `retain(…)`;
  - `tools/value-flow-scoped-boundaries.test.mjs`, whose site moves to the
    declaration.
- **Red:** `tests/value_flow_located_boundaries.rs` (new). It covers the
  removed relations of design section 3 that V4a moves, both directions,
  together with the counterexamples:
  - P5 and a `{ __proto__: ext }` chain;
  - P17's symbol key at `in`, `delete` and get, and P28's keys reaching a
    Proxy prototype of a known literal;
  - P29's symbol key handed out by `Object.getOwnPropertySymbols`;
  - P18's own iterator under argument spread, and P30's inherited element
    under argument spread;
  - P25's `first.__proto__.k = v`, `inst.__proto__` and `Der.__proto__`, and
    P32's dynamic read `get(inst, "__proto__")`;
  - a marked root whose answer is `complete` under the guard (the
    `identity` case, V4a1);
  - P34's object keys whose `Symbol.toPrimitive` returns `"__proto__"`
    (prototype link) and `Symbol.iterator` (argument spread becomes a
    deferral), both with the hook defined after the store;
  - an index-filled array (`rows[i] = row` with a counter `i`) that still
    iterates to its own elements only;
  - P37's deleted own `__proto__` that re-enables the setter, and a deleted
    own field that re-enables an inherited setter (guaranteed presence),
    both directions;
  - P38's tagged-template piece `"__proto__"` used as a key.
- **Shapes:** L1 (on a file without deferred forms), L2, L3, L4, L7, L8,
  L10, L11.

#### V4b. Located deferrals and removal of the envelope

- **Moves:** every producer of `Graph::effect` to its section 5 row, then
  deletes the envelope (R1–R3, R10–R15, R17).
  - **Solver-side producers:** nullish references (row 9), deletions
    (row 12), uninitialized keys and receivers (row 10), unknown stores
    (row 13), heritage, descriptors,
    initialization and private failures (rows 28–31), external construction
    (row 24), `cross` on unsupported unknowns (R15), and the final
    `__proto__` setter and literal `__proto__` (rows 14 and 15: prototype-link
    stores, including P32's dynamic store `set(o, "__proto__", p)`).
  - **Facts-side producers:**
    - families at their final treatment: JSX lowered to its factory call
      (row 1),
      the identifier census (row 5), generators (row 16), decorators
      (row 17: the class domain), non-literal `import()` (row 18: the
      summary namespace), direct `eval` (row 19: the full environment),
      `arguments` (row 20), `new.target` (row 21, filled by escape and
      uncalled-export entry too), `import.meta` (row 22),
      side-effect imports (row 26), unrepresentable names (row 27), invalid
      forms (row 31);
    - families V4c–V4f model later, at their interim treatment: `await`,
      async functions, patterns, spreads, iteration, `throw`/`catch`,
      `using`, JSON modules and literal `import()` (rows 2–4, 6–8, 11, 23,
      25).
  - **Deletion:** remove `effects`, `promote_effect`, `admit_effect`,
    `enveloped`, `global_candidates`, the search join, `enveloped_calls`,
    `enveloped_conversions` and `global_escapes`. After V4b no construct
    makes an unrelated answer partial.

  The solver-side producers may land as a first candidate, with the envelope
  still active for the facts-side ones. Each facts-side family may then land
  as its own reviewed candidate: JSX, the eval hubs, the decorator domain,
  the summary namespace, and the interim deferrals. Each
  candidate moves only its family and changes only that family's
  expectations. The envelope is deleted only once no producer remains,
  in the last candidate.
- **Owns:** `value_flow/graph.rs`, `value_flow/solve.rs`,
  `value_flow/facts.rs`, `value_flow/search.rs`.
- **Red:** `tests/value_flow_located_deferrals.rs` (new). It holds V4b's
  locality cases and every interim expectation of the families that V4c–V4f
  make precise. Those increments change only that file's interim cases for
  their own families.
- **Tests that change (narrower unless noted):**
  - `tests/value_flow_basics.rs` (`deferred_forms_include_unused_effects…`,
    the JSON module test);
  - `tests/value_flow_heap.rs::proto_writes_are_external_setter_escapes_and_proto_literals_stay_deferred`
    (precise prototype links: `complete`);
  - `tests/value_flow_delete.rs` (the nullish and external-receiver tests of
    design section 9);
  - `tests/value_flow_spread_arguments.rs`, `tests/value_flow_tagged_templates.rs`,
    `tests/value_flow_heap.rs`, `tests/value_flow_accessor_selection.rs` and
    `tests/value_flow_class_initializers.rs` (the empty-root envelope tests);
  - `tests/value_flow_construction.rs` and `tests/value_flow_inheritance.rs`
    (external construction domain);
  - `tests/value_flow_private.rs` and `tests/value_flow_auto_accessors.rs`;
  - the deferred-unknown assertions of the remaining `tests/value_flow_*.rs`
    files in design section 9;
  - `tests/value_flow_scoped_boundaries.rs::deferred_forms_and_unresolved_capture_domains_retain_global_activation`,
    inverted to locality;
  - the `graph.rs` and `solve.rs` envelope unit tests, deleted.
- **Red also covers, in that file:**
  - a `complete` answer beside each deferred family in the same file;
  - `eval` writing an enclosing binding, and reading `this` through a method
    call, an unnamed extra argument, `new.target` and `super` (P21; both
    directions);
  - `arguments` and `new.target` destinations of an argument and of a
    derived class, and `new.target` of an escaped function constructed
    externally and of an uncalled exported class (P22);
  - a decorated field whose `addInitializer` receives each instance (P26),
    and a constructor parameter type serialized by `emitDecoratorMetadata`
    (P33);
  - a non-literal `import()` reaching a project export, a module exporting
    `then`, and reads of distinct export names that receive only their own
    module's export;
  - JSX in each state that `GetJSXTransformEnabled`,
    `ast.GetJSXImplicitImportBase` and `jsxtransforms/jsx.go` distinguish:
    - `react` with a project `jsxFactory` (P35), with `reactNamespace`, with
      an `@jsx` pragma, a fragment through `jsxFragmentFactory`, and a
      default fragment through `reactNamespace` with distinct `R.Fragment`
      and `React.Fragment` values (P40);
    - `react` with an `@jsxImportSource` pragma, and with a `jsxImportSource`
      option, both of which force the automatic runtime (P40);
    - `react-jsx` with a `jsxImportSource` resolving into the project (P36)
      and to `node_modules`; a key after a spread using the base's
      `createElement` with classic argument placement (P40); and a file
      with `@jsxRuntime classic` and `@jsx h` (P40);
    - `react-jsxdev`;
    - `jsx` unset, `preserve` and `react-native`, where the element stays
      an external construct;
  - a nullish read inside `try` whose `catch` reports only its own unknown;
  - `source_semantics` (rows 39 and 40): the same answers at ES2015,
    ES2021 and ESNext for an object spread (including P42's own
    `"__proto__"` key, which stays a field), object rest, a JSX spread
    attribute, an async function with an awaited own `then`, a private
    element and a `useDefineForClassFields` field. A module's own `Object`
    (P41, P47), `noEmitHelpers` (P43) and `importHelpers` change none of
    these answers, and each result lists `source_semantics`. No lowering is
    implemented. The existing ES2021 variants in
    `tests/value_flow_private.rs`, `tests/value_flow_auto_accessors.rs` and
    `tests/value_flow_class_initializers.rs` keep their native, `complete`
    expectations.
- **Shapes:** L1 with every deferred family present, L5, L9, L12, L13.

Status (2026-11-11), V4b-1: [evidence](value-flow-v4b1-evidence.md). The
solver-side producers, uncommitted, review pending. Owner answer `285f98bf`
settled the changes section 9 does not list: row 28 keeps every colliding
candidate (wider), `value_flow_array_length.rs` changes under row 28
(narrower, no origin or destination lost), and a re-keyed private read gains
its receiver's `--sinks` destinations; the evidence lists each expectation.
After review: a `null` or primitive prototype keeps the receiver's own stores
(empty chain, or Object.prototype kept), a store onto a collided key writes the
colliding field, and a class constructed through an external base is
`newTarget` at that `super(…)` in its own `--sinks`; every family is tested in
both directions, and the corpus differences are attributed (row 9 for the
removed lookup sites and iteration, checked causally). After the second
review: the standard getter yields a `null` prototype through a null-prototype
slot, and an implicit constructor's `super(…)` to an external base is located
at the class declaration, one unknown for all its constructions (linear,
asserted by `constructions_of_one_class_with_an_external_base_are_linear_work`).
After the third review: the null-prototype bookkeeping costs constant work per
owner registration, kind change and getter read (asserted by
`null_prototype_stores_and_reads_are_linear_work`). After the fourth review:
the null-prototype slot is its owner's storage, so a `null` prototype reaches
every escape site of its owner, also when it arrives after the escape; the
`null` values of a prototype slot reach the owners through one filtered
transfer (`Filter::Nulls`), so many `null` origins add no edge per origin and
owner (the same shape asserts the transfer and propagation work linear). The
`--value-flow` help text now states the moved rows. After the fifth review: a
search's filter intersection keeps the `null`s of `Nulls` with `Primitives` in
either order, so a `null` prototype the getter yields and a key passes keeps
its key exit. Left for a later
candidate: the forwarding dispatches of many constructions with distinct
arguments of one implicit-constructor class, which grow as on the baseline.
- **Moved:** nullish references and uninitialized receivers and super bases add
  no unknown, and an uninitialized key makes its operation dynamic (rows 9, 10);
  a `delete` on a possibly unknown receiver escapes its key's string and symbol
  values at the `delete`, and invalid `delete` forms are deferrals whose value
  is their unknown (row 12); a store into an unknown or unmodeled receiver
  escapes its value at the store only (row 13); the `__proto__` setter, a
  dynamic store whose key may spell it, and `{ __proto__: e }` store prototype
  links, with replay of the lookups that visited the receiver, and a home's
  links feed its `super` base (rows 14, 15); external construction hands out
  arguments, receiver and derived class at the site (row 24); colliding
  definitions keep every candidate and exchange one unknown with the colliding
  field, field initialization on an external receiver escapes at the
  initializer, private failures and rejected special writes are deferrals at
  the operation, and invalid heritage feeds the class's prototype links (rows
  28 to 31); an object reaching any unknown escapes by the ordinary rule (R15).
- **Markers** are one per reason (`Graph::marker`), so a slot holds at most one
  per reason. `Graph::inward`, `outward`, `marker_hub` and `marker_owner` are
  deleted: `unknown_store` no longer reads a marker's hub, `project_property`
  reads markers by reason (`Graph::marker_sites` for `--sinks`), heritage from
  an unknown base and a private read on an unknown receiver read the operand
  slot under `Filter::Reason`, and an accessor receiver selects a marker by
  reason. The shared-alias shape is asserted linear. The second hub family,
  the store hubs and the per-hub reason bits are deleted. The held marks
  (`HELD_ALLOCATION`, `HELD_FUNCTION`) remain: inside an active envelope the
  envelope's own escape effects need them, and a held function still
  registers its exit as a boundary. They go with the envelope.
- **Remaining producers of `Graph::effect`:** every facts-side deferral
  (V4b's later candidates), the solver's iteration of a value other than an
  array (row 8, interim) and runtime keys without an exact spelling (row 27);
  inside an active envelope, `Solver::object_escape` and the envelope's calls
  (R2) are its own effects and go with it.
- **Shapes:** the L1 variant with every family this candidate moves, asserted
  linear with the read `complete`; the shared-alias shape. L1 with the
  facts-side families, L5, L9, L12 and L13 remain for later candidates.

Status (2026-11-12), V4b-2: [evidence](value-flow-v4b2-evidence.md). The
facts-side producers other than JSX, decorators, direct `eval` and `import()`
of a module in the universe, uncommitted, review pending. The identifier census
assigns the catch-all's bare identifiers to row 4 (binding elements) and row 1
(JSX), and the unresolved identifiers to row 5 (`undefined`, `globalThis`,
unresolved names), row 22 (`import.meta`'s name) and row 25 (JSON values); JSX
tag names stay with row 1 (owner answer `048f5856`, ruling 2).
- **Moved:** rows 2, 3, 4, 6, 7, 8 (`for … of` and non-array iteration
  interim; `for … in` computed), 23 and 25 at their interim treatment in
  `tests/value_flow_located_deferrals.rs`; rows 5, 16, 20, 21, 22, 26, 27 and
  31 at their final treatment; row 11 for a literal `import()` resolving
  outside the universe or not at all (an `external_code` unknown at the call,
  ruling 1). Async functions and generators are not constructors; a
  generator's own `prototype` is a deferral at the function, and its explicit
  returns stay its selectable return slot, which escapes at each `return`.
  After the first review: a rest pattern's input is its rest array; a
  destructuring `for … in` or `for … of` head is a pattern deferral; invalid
  private accesses escape their receiver and `#x in o` its operand; a write
  to a name without a binding escapes at its site (row 5 by row 32); a
  rejected rest parameter property writes its deferral into its field; and
  `new.target` is fed from a construction's callee, an escape edge's source
  and an export's holder, so `--sinks` of the class or function reaches it.
  After the second review: the solver stores each function once, from its
  own origin, and every construction, escape or export holder slot gets a
  search-only edge (`Graph::report_edges`), so the cost is one entry per
  (slot, function) pair; every export holder counts; a generator's returns
  escape at their own `return` only, its return slot reaching them through
  the `--returns` selection; a rejected rest parameter property uses the
  admitted parameter property's emission (an empty own field first under
  native define semantics).
  After the third review: every `--sinks` view or projection of a slot copies
  its relations through `Graph::copy_outgoing`, search-only edges included,
  so a constructor's field selected at a computed name or projected beside
  unknown-key storage reaches its `new.target`.
- **Obligation of V4b's last candidate** (ruling 1): a literal `import()` of a
  module in the universe gets the module's namespace value, or the deferral
  with the module's exports escaping at the import through one hub per module,
  built with the summary namespace of row 18. Row 11's interim deferral is
  unsound for it. Smallest program: `a.ts`: `export function f(x: unknown) {
  return x; } f({ direct: 1 });`, `main.ts`: `const m = await import("./a");
  m.f({ through: 1 });`: under the plain deferral `m.f(…)` is an external call
  and `f`'s parameter answers `complete` with `{ direct: 1 }` only.
- **Obligation of V4b's last candidate:** the module forms the catch-all
  still meets, namespace imports (30 corpus sites) and `export =` or
  `export default` expressions (251), produce effects, so the envelope cannot
  be deleted while they remain. Unless V4d's rows land first, that candidate
  gives each a located treatment sound for its domain: a namespace import
  binds the module's namespace, or a deferral at the import into which the
  module's exports escape through the same per-module hub as an in-universe
  literal `import()`; an `export =` or `export default` expression's value
  reaches its importers' bindings or escapes at the export.
- **Remaining producers of `Graph::effect`:** JSX elements, attributes, text
  and tag names (row 1); decorated classes and their members, including their
  `super` and parameter properties (row 17); non-literal `import()` (row 18);
  a literal `import()` of a module in the universe (row 11, above); direct
  `eval` (row 19); namespace imports and `export =` or `export default`
  expressions (above); inside an active envelope, `Solver::object_escape` and
  the envelope's calls (R2).
- **Shapes:** the L1 variant with every family this candidate moves and L5's
  generator and async calls, asserted linear with their answers; one
  generator with many returns; many classes constructed through one site and
  escaping through one slot beside a `new.target` read (propagation edges
  examined asserted linear too). L5 with JSX and decorated classes, L9, L12
  and L13 remain for later candidates.

Status (2026-11-12), V4b-3: [evidence](value-flow-v4b3-evidence.md). JSX (row
1), uncommitted, review pending. Every element and fragment is the call
TypeScript's JSX transform emits for its file, and no JSX syntax, intrinsic
tag name included, reaches the catch-all.
- **Owner:** `program::jsx` decides whether a file's JSX is lowered and how
  (ports `GetJSXTransformEnabled`, `GetJSXImplicitImportBase`,
  `GetJSXRuntimeImport`, the checker's `getJsxFactoryEntity` and
  `getJsxFragmentFactoryEntity`, `ParseIsolatedEntityName`) and the call each
  element lowers to (`jsxtransforms/jsx.go`); program loading's implicit
  runtime import now routes through it. `pragmas::jsx_pragmas` also reads
  `@jsx` and `@jsxFrag`. Binding resolves the names the emit reads
  (`binding::jsx_names`): the classic factory's and fragment factory's heads
  at each element's scope, as a reference; the runtime's `jsx`, `jsxs`,
  `jsxDEV`, `Fragment`, and the base's `createElement`, as named imports. The
  base's resolution is retained without adding a program file
  (`jsx::Base`).
- **Moved:** a project factory or runtime is entered with the emitted
  arguments (P35, P36, P40), a key after a spread calls the base's
  `createElement` with classic placement, and an intrinsic tag is a string
  with its exact value; a factory outside the project makes the element an
  external call at the element; without the transform the element is an
  external construct there. Spread attributes take row 6's interim object
  spread. No answer outside JSX programs changes.
- **After the first review:** a `__proto__` attribute sets the props object's
  prototype (row 15, through `syntax::is_proto_setter_name`); the pragma scan
  ports `extractPragmas` exactly (a bare `@` no longer hides `@jsx`); the
  collector's intrinsic-name check calls the owner; a factory head of `this`,
  `super` or `null`/`true`/`false` means that word at the element (`super`
  through the `super` row's shared macro), and another reserved word is a
  deferral at the element; the corpus's +644 object-escape sites are listed:
  all are JSX spread attributes (row 6's interim deferral).
- **After the second review:** pragma names are lowercased by Go's simple
  mapping (`@jsxİmportSource` is `@jsximportsource`); a bare `super` factory
  is the `super(…)` base construction; `new.target…` and `import.meta…` heads
  read their meta-properties, so a fragment head of either keeps the factory
  call.
- **After the third review:** an `arguments` head is the enclosing function's
  arguments object (row 20); the other reserved-word heads stay a deferral
  bounded by their operands.
- **After the fourth review** (owner ruling `451c350d`): a bare `eval`,
  `import` or `return` factory, whose emitted call is a direct eval (decided
  by spelling, `syntax::spells_direct_eval`, shared with the source call
  row), a dynamic `import(…)` whatever the tag, or a `return`, keeps the
  project-wide `unsupported_semantic_form` effect at the element that every
  JSX element had before this candidate; candidate 4's failure for them is
  gone. **Obligation of V4b's last candidate:** such an element takes its
  construct's treatment with rows 18 and 19, and a `return` factory's local
  treatment is that its operands escape at the element and the enclosing
  function's return receives the element's unknown. **Obligation of V4f:** a
  `throw` factory's deferral at the element is sound only while every `catch`
  binding is its own unknown; when V4f routes thrown values to handlers, the
  element must become a throw site of its last argument.
- **Remaining producers of `Graph::effect`:** decorated classes and their
  members, including their `super` and parameter properties (row 17);
  non-literal `import()` (row 18); a literal `import()` of a module in the
  universe (row 11); direct `eval` (row 19); a JSX element whose factory is a
  bare `eval`, `import` or `return` (ruling `451c350d`); namespace imports and
  `export =` or `export default` expressions; a non-instantiated `namespace`
  declaration
  in a `.ts` file, which the catch-all also meets (found here; no corpus count
  taken); inside an active envelope, `Solver::object_escape` and the
  envelope's calls (R2).
- **Shapes:** L13 with L5's JSX elements (classic factory and external
  runtime beside unrelated reads), asserted linear with its answer. L5 with
  decorated classes, L9 and L12 remain for the last candidate.

Status (2026-11-13), V4b-4: [evidence](value-flow-v4b4-evidence.md). The last
facts-side producers. Uncommitted; three review rounds addressed. Owner answer `283b7741` settled the four `import(spec)` envelope
tests of `tests/value_flow_located_boundaries.rs` (kept, re-pointed to their
located answer under row 18, narrower) and gave enums and instantiated
namespaces an interim deferral beyond section 5, until V4d. Owner answer
`e1888e02` admitted the valid accessor shapes and gave the rejected ones row
31's member deferral.
- **Moved:** decorated classes are admitted, with one domain at the first
  decorator that the class binding receives, `emitDecoratorMetadata`'s
  serialized annotations included, and a decorated accessor's pair found by
  property name (`GetPropertyNameForPropertyNameNode`) (row 17); a direct
  `eval` is a deferral at the call with environment hubs per binder scope
  (`binding::environments`) and one hub pair per this-container for its
  `this`, arguments, `new.target` and home object (row 19); module namespace
  objects (`binding::module_namespaces`) serve namespace imports, `export *
  as` and `import = require`, a namespace reached through another included,
  and `export default`/`export =` expressions reach their importers (V4d's
  rows, implemented here); an awaited literal `import()` of a project module
  is its namespace; other uses, and modules exporting `then` or using
  `export =`, are a deferral at the import where the namespace escapes (row
  11); a non-literal `import()` resolves to the summary namespace and its own
  unknown (row 18), and modules exporting `then` or using `export =` escape
  instead of joining the summary (the `export =` exception: their namespace
  is module interop, outside `source_semantics`); the JSX factories `eval`,
  `import` and `return` take their constructs' treatment (ruling
  `451c350d`).
- **Interim and erasure treatments:** a non-instantiated namespace is erased
  through `module_instance_state`, a class index signature through
  `typeeraser.go`'s rule; enums (`const` ones and computed member names
  included) and instantiated or const-enum-only namespaces are a deferral at
  each declaration that their binding holds, into which their member values,
  exported members and a merged function or class escape; import attributes
  are a deferral that relates nothing.
- **Accessors (answer `e1888e02`):** `callable_shape` judges arity without
  an explicit `this` parameter and accepts a destructuring setter parameter,
  so those accessors are admitted (an admission correction: two answers of
  `value_flow_accessors.rs` and one of `value_flow_accessor_selection.rs`
  change from `partial` to `complete`, recorded in the evidence); a getter
  with parameters (TS1054) or a setter without exactly one (TS1049), with an
  optional (TS1051) or a rest (TS1053) one is a deferral at the member: one
  unknown exchanged with the (owner, key) field, as row 28's collisions, into
  which the accessor function escapes.
- **Found by the corpus diagnostic:** an anonymous `export default e` that
  no import reads has no indexed site, and the summary namespace failed the
  whole request (`Internal`); the export table now carries each target's
  declaration site, and the binding is made there.
- **Catch-all reachability (answer `e1888e02`):** the catch-all is
  unreachable for every kind the inventory found, valid or invalid: import
  attributes, enums and instantiated namespaces, computed enum member names,
  class index signatures, accessors with a `this` parameter or a pattern
  setter parameter, and the accessor shapes TypeScript rejects all have the
  treatments above. The final inventory (652 fixture, probe and generated
  projects, 601 of them answered; the three syntax sweeps; the six corpus
  roots) finds no catch-all site and no envelope. The 51 projects that answer
  no query are type-level programs, declaration-only inputs, or fail to load
  by design. No kind remains. The catch-all stays as code for the next
  candidate to delete; the inventory covers these inputs, not all syntax.
- **Corpus diagnostic** (release `be9276a6…`): no root starts the
  envelope. At the brief's 9400 MiB every root stops with
  `SemanticMemoryLimit` (75–79 s, peak about 9.86 GB), the first corpus run
  with escape linking active. At 14,000 MiB all six answer in 92–133 s with
  peaks of about 10.2 GB. Three are `complete` (observe-target,
  gateway-returns, factory-deps), and three `partial`: predicate-mode with 1
  `external_code` unknown, and class-returns and module-const with 220 each
  (217 `external_code`, 3 destructuring deferrals). V4b-3 had 737,614 unknowns
  on each root. class-returns and module-const each gain one destination,
  the `defaultGitClient` field of `src/lib/git/client.ts`'s namespace
  object, read through `await import("@/lib/git/client")` (row 11), and lose
  none. Not a measurement against the 30 s and 2 GiB limits.
- **Remaining producers of `Graph::effect`:** none outside the envelope's
  own code. The catch-all (`facts.rs`) still calls it, unreached; inside an
  envelope no producer starts, `Solver::object_escape` and the envelope's
  calls (R2) would.
- **Left for the next candidate (the deletion):** `Graph::effect`,
  `promote_effect`, `admit_effect`, `effects`, `effect_membership`,
  `global_candidates`, `enveloped` and the `effects.is_empty()` guards in
  `graph.rs`; the search join in `search.rs`; `enveloped_calls`,
  `enveloped_conversions`, `global_escapes`, `object_escape`,
  `escaped_objects`, the held marks' envelope branches and every
  `effects().is_empty()` branch in `solve.rs`; the catch-all's effect; and
  the envelope unit tests (`effect_admission_backfills_once_…`,
  `runtime_fields_and_elements_join_the_envelope_…`,
  `a_store_has_one_unknown_per_receiver_reason_…`) with the shapes'
  "no envelope" assertions.
- **Shapes:** L5 with decorated classes, L9 (distinct names linear; shared
  names O(*A* + *n*), the stated exception), L12 (environments, and the
  implicit bindings, quadratic before the container hubs) and L13 with the
  construct factories, each with its answer at one size.

Status (2026-11-13), V4b-5: [evidence](value-flow-v4b5-evidence.md). The
deletion; it closes V4b. Uncommitted; four review rounds addressed, with the
owner rulings 1 to 5 and the clarification of 2026-11-13 recorded below.
- **Deleted:** every item the V4b-4 entry lists. In `graph.rs`:
  `Graph::effect`, `promote_effect`, `admit_effect`, `effects`,
  `effect_membership`, `global_candidates`, `enveloped`, the
  `effects.is_empty()` guards and `Role::View`. In `search.rs`: the search
  join, in both searches. In `solve.rs`: `enveloped_calls`,
  `enveloped_conversions`, `global_escapes`, `object_escape`,
  `escaped_objects`, `allocation_sites`, `HELD_ALLOCATION` and every
  `effects().is_empty()` branch, each keeping the branch that ran without an
  effect. Also the catch-all's effect, the two `graph.rs` envelope unit
  tests, and the shapes' "no envelope" assertions. No code path relates every
  runtime slot to one unknown.
- **No generic deferral (owner ruling 4).** This replaces the generic
  deferral of rounds one to three, with the rule and written targets of
  ruling 1 and the round-two clarification, and it amends acceptance
  criterion 2. A generic deferral cannot be sound for syntax whose semantics
  the walker does not know: three review rounds each found a target it
  missed. After V4b every runtime form has a row, a model or a listed
  deferral. Syntax that reaches the walker without a row breaks that
  invariant and fails the request with `Internal` (exit 2), with the
  message "runtime syntax KIND at FILE:LINE:COLUMN has no value-flow row;
  every runtime form needs one". It reaches that failure from three places
  (`no_row!` in `facts.rs`): the final wildcard arm, the
  `PrivatePlacement::ClassMember` arm and the test-only branch.
  `syntax_without_a_row_fails_the_request_with_internal` forces
  `ParenthesizedExpression` for one project, through a test-only registry
  keyed by configuration (`FORCED_NO_ROW`, the remainder of
  `collect_unclassified`), and asserts the `Internal` failure and its message
  through `Project::value_flow`. The seam tests of the generic deferral are
  removed. A source program that reaches the failure is a missing row, to be
  given its own row and targets.

  **The `ClassMember` arm** has no source that reaches it. A private name
  reaches it as the name of a class member whose row did not admit it. A
  class field always passes `field_shape`. A class method or accessor
  reaches the walker only with a body, because `erasure` removes bodiless
  ones, and every one with a body is in `functions`: `callable_shape` gives
  `Ordinary` or `RejectedAccessor`, and every class is admitted. The
  placement sweep's private names at class field, static, method, accessor,
  auto-accessor, `declare`, optional and definite member sites found no site
  either.
- **Misplaced private identifiers** (reviewer-2's finding; owner ruling 1):
  V4b-4's inventory missed them, and they reached the catch-all, so they
  started the envelope on the baseline. They are row 31's invalid form.
  `syntax::private_placement` ports TypeScript's placement checks
  (`checkGrammarPrivateIdentifierExpression`,
  `checkGrammarObjectLiteralExpression` with `checkSignatureDeclaration`,
  `checkEnumMember`):
  - as an expression, the value is an unknown at the name;
  - as an element access's key (`o[#s]`, reviewer-2's round-two finding),
    the access is deferred at the name: its value is that unknown, its
    receiver and a stored value escape there, and a call through it is
    external. `property!` asks `private_placement` now, instead of treating
    every private-identifier key as a private name;
  - on an object-literal member (a property, method, getter or setter),
    the deferral is at the name: the member's value escapes, the object
    holds the unknown in its arbitrary-key storage, and no field is keyed by
    the name;
  - in a binding or assignment pattern, or as an enum member's name, the
    enclosing deferral covers it.

  Its answers differ from the baseline (ruling 1), as do the two families
  below (ruling 5); every other request is byte-identical.
- **Methods and accessors in destructuring targets (owner ruling 5).**
  Reviewer-2's round-four finding is the second producer the inventories
  missed. An object-literal method, getter or setter in a literal that
  `syntax::assignment_target` reports as a target never reached
  `functions`, because `object_member` excludes such literals. So it failed
  the request with `Internal`; on the baseline it started the envelope.
  TypeScript rejects it in `checkObjectLiteralDestructuringPropertyAssignment`
  ("Property assignment expected"), and `facts::target_member` names it. The
  member is a deferral:
  - its function is admitted, so its parameters, body and returns have their
    rows;
  - the function and a computed name's value escape into the unknown at the
    member;
  - it binds no name and defines no field;
  - the enclosing target's row is unchanged.

  Its test runs a method, a getter and a setter at each of the 11 target
  positions the reviewer listed, each beside an unrelated `complete` read.
- **JSDoc type syntax in TypeScript annotations** (found by the upstream
  inventory). `a: string?`, `?string`, `string!` and `!string` parse as
  JSDoc type kinds. `IsTypeNodeKind` includes them, but `IsPartOfTypeNode`,
  which erasure ported, does not, so three upstream units failed with
  "has no value-flow row". The existing erasure rule covers them, as
  `typeeraser.go` removes the whole annotation, so `facts::erasure` routes
  the five JSDoc type kinds there. A real-program test covers parameters and
  a decorated field under `emitDecoratorMetadata`.
- **Inventory (rulings 1, 4 and 5).** Three forms reached the code that is
  now the `Internal` failure during V4b-5:
  - misplaced private names (review round one);
  - methods and accessors in destructuring targets (review round four);
  - JSDoc type syntax in annotations (the upstream corpus).

  Each now has its rule. The inventories:
  - **Placement sweep:** a traced build of round two's code printed each
    catch-all site. Leaf and name kinds were placed where TypeScript accepts
    them and where it rejects them: 11 names (an identifier, a private name,
    string, numeric and bigint names, a computed name and contextual
    keywords) at 32 name sites, each at top level and in a class, and 67
    expression forms at 36 expression sites, each at top level, in a class
    method and in a function. It covers 7,940 programs, 7,363 of which
    answer.
  - **Fixtures and probes:** the 656 projects of V4b-4's inventory; 605
    answer, and 51 answer no query, as before.
  - **Control:** with a misplaced bare `#x` routed back to the catch-all,
    all 108 of its programs report a site, which shows the trace works.
  - **Upstream TypeScript corpus:** the 14,935 units of
    `tests/cases/conformance` and `tests/cases/compiler` at `1e4744d6…`,
    read only, one one-file project each. A refusal returns before facts
    collection, so the staged sweep (`upstream_sweep2.mjs`, review round
    five) asks each unit until one request collects facts: by name, then by
    an ambiguity's anchors, then by position, then beside an anchor file.
    All 11,657 units that load as one file had their facts collected. The
    3,278 load failures are 2,270 `UnresolvedImport`, 792 `Syntax`, 183
    `Binding` and 33 `Unsupported`; round five's 12 `UnsupportedTarget`
    were refusals of loaded units. One project per fixture then covers
    1,371 of the `UnresolvedImport` units: 954 of their 1,616 fixtures load,
    and one unit with a duplicate name is not written.
    In all, 13,028 units had their facts collected. On round four's binary,
    round five's name-only sweep found three units that hit the failure, all
    JSDoc type kinds. On the final binary no request of the staged sweep
    hits it, and none fails with another `Internal`, a panic or unparseable
    output.

  The inventories cover these inputs only. On the final binary no request
  of any comparison, and no corpus root, fails with `Internal`.
- **Tests:** owner ruling 2 keeps
  `a_store_has_one_unknown_per_receiver_reason_however_many_receivers_arrive`
  with its envelope assertion removed: what remains pins row 13's count, not
  envelope behavior, and no envelope text remains in it. The scoped-boundary
  and empty-root envelope tests were migrated by V4a2, V4b-1, V4b-2 and
  V4b-4. These envelope-era names are renamed:
  - the fixture `indexed-effect-admission/{scoped,global}`, now
    `indexed-replay/{without,with}-proto-store`, and its test;
  - `a_store_through_an_escaped_callbacks_parameter_admits_its_effect_at_the_store`;
  - the setter-only root test;
  - `no_family_moved_in_v4b_starts_the_envelope`.

  The vacuous "deferred beyond V1" assertion of
  `value_flow_tagged_templates.rs` is gone. The `source_semantics` matrix
  (rows 39 and 40) asserts its stated origins on every row, including the
  `__proto__` field of `source` that `proto --sinks` reports. Its answers are
  the same at ES2015, ES2021, ESNext, under a module's own `Object`, under
  `noEmitHelpers` and under `importHelpers`.
- **Shape:** L1 with every deferred family present, now with a real JSON
  module per site (row 25 executes; `jr0` reports its import's deferral),
  linear at three sizes, each unrelated read `complete`.
- **Answers:** all 3,144 requests of V4b-4's comparison are byte-identical
  in exit status, stdout and stderr. A second comparison covers 27,004
  requests over the 7,940 sweep programs and 11 private-name programs. The
  743 programs with a private name are asked about every binding they
  declare, and the others only about the unrelated `anchor` read. 24,528 are
  byte-identical. All 2,476 that differ belong to the 241 programs with a
  misplaced private identifier, ruling 1's only permitted change:
  - 2,468 lose the envelope's unknown for a located one or none;
  - 8 are the object-literal method, getter and setter, whose row-31
    unknown moves to the member deferral at the name. Reads of the object's
    other keys gain it, because the object now holds it under any key.

  On the final (round five) binary the 3,144 requests are identical again,
  and all 27,004 requests match round three's answers byte for byte; none
  fails with `Internal`.
  - **Target-member family** (ruling 5's second family, classified
    separately): 89 programs of eight member forms in the 11 target
    positions, plus the reviewer's smallest program, asked about every
    binding they declare. All 1,060 requests differ, every one from the
    envelope's unknown to a located answer, and none fails with `Internal`.
  - **Upstream units, baseline against final:** 14,927 of 14,935 are
    identical. All 8 that differ had the envelope's unknown on the
    baseline: five misplaced private names and three JSDoc annotations. No
    upstream unit holds a member in a destructuring target.
- **Codex package (ruling 3):** regenerated with `skill-sync plugin --from
  plugins/tsparse --to plugins/codex/tsparse --override`, not edited by hand
  and not staged. Neither `SKILL.md` mentions an effect envelope.
- **Corpus diagnostic** (final release `5d4928fd…`, round three
  `3f3fca64…`, against baseline `be9276a6…`, at 14,000 MiB): all six answers
  are byte-identical in every round, with peaks of about 10.2 GB. The final
  binary took 93–102 s per root at a load near 4, and no root fails with
  `Internal`. Round three ran each root on the
  baseline and the final binary back to back, under a load average of 3 to
  5 from other sessions. The final binary was faster on three roots and
  slower on three: five within 8 s, and observe-target 52 s slower with 1.5
  times the context switches. Retired instructions of the other five are
  within ±1.4%, and peaks were lower on five roots. The only quiet series is
  round one's (baseline 91–95 s, round-one binary 92–95 s). The deletion
  saves no measurable footprint. Not a measurement against the 30 s and
  2 GiB limits.
- **V4b is closed.** It leaves these obligations, gathered from its entries:
  - **V4c:** rows 2 and 3 (`await`, async functions) at their interim
    deferral in `tests/value_flow_located_deferrals.rs`. The matrix's
    awaited own `then` then becomes PromiseResolve's answer at every target
    (P42).
  - **V4d:** row 11's interim deferral for a literal `import()` that is not
    awaited directly, or whose module exports `then` or uses `export =`.
    Also row 25 (JSON modules), the enums and instantiated or
    const-enum-only namespaces that answer `283b7741` deferred beyond
    section 5, and row 40.
  - **V4e:** rows 4, 6, 8 and 23 (patterns, spreads including JSX spread
    attributes, iteration, `using`). The matrix's spread, rest and JSX spread
    answers become precise at every target, and an own `"__proto__"` key
    stays a field.
  - **V4f:** row 7 (`throw`, `catch`), rejection routing for V4c's rows, and
    V4b-3's `throw` JSX factory, whose element must become a throw site of
    its last argument.
  - **V5:** the end-to-end proof of the unknown table, and the decision
    whether the facts classification becomes exhaustive over `SyntaxKind`,
    so that a kind added to the generated schema fails to compile instead of
    reaching the `Internal` failure.
  - **V7:** corpus memory. Since escape linking became active in V4b-4, the
    six roots need more than 9,400 MiB (peak about 10.2 GB), and the 30 s
    and 2 GiB limits stay open. Also V4b-1's forwarding dispatches of many
    constructions with distinct arguments through one implicit-constructor
    class, which grow as on the baseline, and L9's shared-name cost
    O(*A* + *n*). The `finish_descriptors` quadratic finding stays open.

#### V4c. Async functions, `await` and resolution

- **Moves:** rows 2 and 3 to the Part V resolution row. **PromiseResolve**
  (`await`) is constructor-sensitive and does not consult an own `then`.
  **Thenable resolution** (async `return`) performs a watched full `then`
  read, getters invoked; an in-universe candidate or unknown makes a
  deferral at the site. Later `then` and `constructor` definitions replay.
  Rejection routing waits for V4f; until then thrown values keep V4b's
  interim escape at the `throw`.
- **Red:** `tests/value_flow_async_modules.rs` (new). It covers:
  - async functions and arrows;
  - `return g()` of another async call resolving through to `await f()`;
  - a non-async function returning an async call;
  - `await` of non-thenables and of an in-universe object with `then`;
  - P19's three cases: an own `then` under `await` (precise), the same under
    async `return` (a deferral), and an own `constructor` (a deferral);
  - P31's project `constructor` with a `Symbol.species` getter under async
    `return` (a deferral);
  - P39's escaped object on which external code may define `then`, under
    async `return` and under `await` (deferrals);
  - a `then` defined after the `await` in source order.
- **Targets:** under `source_semantics` the async rows hold at every
  target. A red case asserts the same answers at ES2015 and ESNext,
  including P42's own `then` under `await`, which stays the precise
  native-row answer.
- **Tests that change:** the interim async cases in
  `tests/value_flow_located_deferrals.rs`, now precise;
  `tests/value_flow_heap.rs::deferred_function_families_keep_effects_when_functions_travel_through_fields`.
- **Shapes:** a chain of *n* async functions each awaiting the next.

Status (2026-11-15), V4c: [evidence](value-flow-v4c-evidence.md).
Uncommitted; review rounds one and two found eight blocking problems, fixed
in code rounds two and three, and code round four took review round three's
advice (a misplaced private member counts as a spread copy does). Rows 2 and 3 have the Part V resolution row:
- **Model.** An async function's call yields its one `async_result`, whose
  resolution slot is its return slot: storage that escapes with the promise
  but that external code cannot write. `await` is PromiseResolve and an async
  `return` thenable resolution, with watched `then` and `constructor` reads
  per (site, value) whose receiver is the operand. A candidate other than
  the built-in, an unknown or an escaped object's field makes the site a
  deferral where that value escapes; an unknown operand reaches it under its
  reason. Otherwise a site is resolved once the solver is otherwise idle, so
  every candidate the program defines is found first. A promise is then
  standard only if its lookups reach nothing before `Promise.prototype`: an
  own definition holding only implicit undefined, or a prototype a
  `__proto__` store replaced with an object or `null`, also defers. A candidate that arrives later
  adds the deferral beside the resolution. Unknown-key stores count through
  possible keys, as for `Symbol.iterator`; the unknown-key content of row 6's
  interim spread copy, and of row 31's misplaced private member, counts in
  the `then` and `constructor` lookups only. A literal `import()`, `for await` and
  `await using` keep their rows; rejection routing waits for V4f.
- **Tests.** `tests/value_flow_async_modules.rs` (20 cases, both targets,
  both directions) failed on the pre-change code, and the review rounds'
  cases on the code they reviewed; the chain shape is linear at 64, 128 and 256. The
  plan's list missed three row-3 expectations in
  `tests/value_flow_basics.rs`, which changed in the stated direction; the
  two interim cases of `tests/value_flow_located_deferrals.rs` and the heap
  test changed as listed.
- **Oracle.** Fixtures `async-await` and `async-return` execute P19's
  distinction, an awaited thenable, P31, P39, a `then` getter, a replaced
  promise prototype and a spread copy: 14 tags, all credited.
- **Answers.** Of V4b-5's 3,144 comparison requests 14 differ, all row 3
  but one row-2 consequence; the 27,004 sweep requests are identical, and
  the 11 of 1,060 target-member requests that differ are row 3. None fails
  with `Internal`.
- **Corpus diagnostic** (code round four's release `7ab35e66…` against
  `b36f5cae…`, back to back per root, 14,000 MiB): all six answers are
  byte-identical, since no baseline answer reported an interim row 2 or 3
  unknown. The changed binary took 73.4 to 82.4 s per root (baseline 71.1
  to 77.0 s, under a load of 2.9 to 8.1), with 1.0 to 5.4% more
  instructions and peaks 93 to 133 MB higher. Not a measurement against the 30 s and 2 GiB limits.
- **Left for later:** V4f routes rejections (P23) and the escape of every
  async function's thrown slot. A value that escapes only through the
  promise it resolves still counts as escaped at its own `return` (the
  flow-insensitive P39 rule), which V7's corpus review may weigh.

#### V4d. Modules, namespaces, enums and JSON

- **Moves:** rows 11 (literal `import()`, whose namespace goes through
  thenable resolution, so a module exporting `then` is a deferral at the
  import, P20) and 25 (JSON modules) to their rows. Adds namespace objects, re-exports, `export default`, `export =`,
  `import x = require()`, `import x = N.y`, merged namespaces and enums with
  reverse mappings.
- **Module format** (row 40): the import/export row for every module
  format, under `source_semantics`. `require`, `exports` stores,
  `__esModule`, the interop helpers and the CommonJS form of `import()` are
  not modeled. Imports resolve as the binder resolves them under
  `esModuleInterop`. Under `resolveJsonModule` a JSON module's namespace and
  default imports are its `json_module` value.
- **Red:** in `tests/value_flow_async_modules.rs`: `import * as`,
  `import("lit")` and the cases above; JSON modules (including
  `data.items.map(cb)` on an imported JSON value, and
  `import * as data from "./d.json"` with a read of `data.items`). Each module
  case runs under ES-module output (`module: esnext`) and under CommonJS
  output (`module: commonjs` with and without `esModuleInterop`), and expects
  the same answer and the `source_semantics` assumption (P46). That covers
  `import * as` and default imports of an `export =` module, and
  `import x = require()`.
- **Tests that change:** `tests/value_flow_basics.rs::a_json_module_in_the_universe_is_explicit_deferred_uncertainty`
  (precise); the interim literal-import and JSON cases in
  `tests/value_flow_located_deferrals.rs`.
- **Shapes:** *M* modules re-exporting a chain; L9 again with literal imports.

Status (2026-11-16), V4d: [evidence](value-flow-v4d-evidence.md).
Uncommitted. Review rounds one to ten found five, five, three, three,
three, four, three, three, three and two blocking problems, fixed in code
rounds two to eleven (below); owner ruling 3 (`ruling:cb002757`) came with
round seven, owner ruling 5 (peer message `5c1b7ef6`, re-sent as
`de980d0f`) with round nine, and owner ruling 6 (`ruling:bc2abbc3`,
charter version 6, "Capability F Part V: review bound") with round ten;
round
four's came with owner ruling 1 (`ruling:9d34a07c`). Owner ruling 2
(peer message `716b6d35`, from code round six on) decides which checks a
fix round repeats: format, lint, the touched test files, every
`tests/value_flow_*.rs` root, the library root, the whole suite after a
binder change, the strict 3,144-request comparison, the generated matrix
and the runtime oracle run on every candidate, once after its last source
edit; the upstream inventory, the sweep-program comparison and the
six-root corpus diagnostic do not, and their last results stand. They
last ran on code round five's final bytes (release `3ae6aa93…`, debug
`42fdfdea…`); no release build and no baseline run was repeated in code
rounds six to eight. Rows 11, 25 and 40 and the namespace and enum rows replace
their interim deferrals:
- **Model.** A literal `import()` in the universe is an `async_result` at
  the call; its resolution (`Resolve::Import`) is thenable resolution of the
  namespace, a JSON module's value, or an `export =` module's namespace and
  value. A namespace exporting `then` is a deferral at the import (P20);
  module namespaces reject writes, so only a `then` export counts. Outside
  the universe the call is `external_code`. A JSON file is one
  `json_module` origin whose reads, under any key, yield it and its
  unknown-key field, which every store reaches (P39). Its imports, a
  re-export (`ExportTarget::Json`) and `import()` give that value, and a
  re-exported property is a read of it; a `__proto__` store links its
  prototype, as the ordinary rows do. An enum or instantiated namespace is
  one object per binding, or the function or class it merges with. Its
  members are stores into each declaration's `N || (N = {})`, and every
  export's binding is stored into its field and loaded back from it. Enum numeric keys read the reverse mappings, `computed`.
  What a name denotes is the binder's decision alone
  (`Bindings::value_denotation`): a binding, a field of one enum's,
  class's or namespace's object (`Resolution::Field` carries an enum member
  or a class static through every alias, import and export; the emit's
  `GetReferencedExportContainer` qualifies a namespace's exported variable
  or alias), or a JSON value. The three module formats answer alike
  (row 40).
- **Review round one** (code round two):
  - an alias of a namespace function or class (`import a = N.f`) missed a
    store from outside replacing it, and an exported `import =` alias read
    inside its namespace missed one into its field (`N.a`); every export
    is now loaded back from its field;
  - a re-exported JSON property lost the value's stores and escapes
    (`ExportTarget::Json` now says whether it names a property, read as
    the value and its unknown-key field);
  - a JSON value's `__proto__` store set no prototype; `json_access` now
    runs the standard setter, watches and visits the linked prototypes,
    and a resolution finds their `then`;
  - `IsSyntacticallyString` had a second owner in value flow; the
    checker's evaluator and value flow now ask
    `ConstantExpression::syntactically_string` and `numeric_unary`
    (`Source::syntactic_constant`).

  The round-one binary gives the four unsound answers `complete`; each case
  is in `tests/value_flow_async_modules.rs`, and the three that Node runs
  are in the oracle.
- **Review round two** (code round three):
  - an exported `import a = X.y` in a namespace now stores `X.y`'s value
    into its field (`N.a = X.y`), so an enum member, a JSON export or an
    external package's function is there; it stored nothing when the
    binder gave the alias no binding;
  - an alias with no binding is read through the alias of that name in the
    nearest namespace body or source file (`alias_of`, replaced in code
    round four), no longer the
    first of that spelling in the file;
  - the standard `__proto__` setter runs on the actual receiver when a JSON
    value is only on its chain;
  - a JSON property imported by name or re-exported is an ordinary
    property read of the value, prototype included (`json_read`).

  The round-two binary reproduces each (`red-review-round2.txt`).
- **Review round three** (code round four): an alias with no binding is
  read through the alias the binder's lexical lookup selected
  (`ref_aliases`, `Bindings::reference_alias`), no longer a syntax walk,
  and before an enclosing enum's members, so an alias read inside another
  enum's initializer reads its own target. The binder now ports
  `getSymbol`'s rule that an alias counts only if its target has the
  lookup's meaning: another declaration of a merged namespace does not see
  an exported alias of an enum member, nor does its own declaration
  (TS2304; the emit reads the outer or an undeclared name). The round-three binary reproduces the enum cases
  (`red-review-round3.txt`).
- **Review round four and owner ruling 1** (code round five). Three
  findings shared one cause: `facts.rs` derived a name's container or
  target from syntax (the nearest enclosing enum; only `import =` aliases;
  one declaration of a merged namespace), and the binder's `getSymbol`
  port covered only enum-member targets. A nested enum read its own
  `Inner.A` for an outer enum's `A`; an `export import cfg = barrel.cfg`
  (a JSON value) shadowed an outer `cfg` in every declaration of its
  namespace; an ES-imported enum-member alias inside an enum initializer
  read nothing. Fixed through the owner: the binder ports `getSymbol`'s
  target-flag rule for every target kind (`target_flags`: a field's own
  flags, a property for a value, all flags for an unresolved target) and
  the emit's qualification (`Resolver::export_container`, from
  `GetReferencedExportContainer`), and records each lexical reference's
  `ValueDenotation`; `facts.rs` reads only that (`name_value!`) and lost
  its enclosing-enum walk, alias filter, import table and syntactic JSON
  lookup. The module-indicator owner (`ast::external_module`,
  `isAnExternalModuleIndicatorNode`) now counts `export import x = N.y`,
  whose file had been a script, so an import of its alias failed to
  resolve. A generated matrix of 1,106 programs at three formats
  (`.cc/scripts-v4d/matrix.mjs`) proves it: the round-four binary has 135
  `complete` answers missing an origin Node observes and 288 partial ones
  missing one; the final binary has none of either. The corpus diagnostic
  then found that the first build failed `import { once } from
  "node:events"` with `Internal`: the binder names the static's owner, a
  class only a declaration file declares, which has no binding. Such an
  owner's object is external, so the read is an external read at the
  name (`owner_binding`), as a read of the class is.
- **Review round five** (code round six). The binder had followed every
  alias to its final target, but `import x = A.b` is the emit's snapshot
  `var x = A.b`: `import b = N.a` of an `export import a = E.A`, read
  after a store into `N.a`, missed the store (also for a JSON value and
  inside another namespace), and a namespace import or literal `import()`
  of a module's `export import x = E.A` read an external unknown, because
  module-namespace construction dropped field targets. The generated
  matrix also skipped the reverse direction for number and JSON origins.
  Fixed through the owner: export lookups carry the alias that supplied
  them (`ExportLookup::via`), a reference records the alias its lookup
  selected, and `Linker::value_alias` follows ES imports, exports and
  re-exports to the first `import x = A.b` (or `export default A.b`,
  `export = A.b`) alias, whose variable (`ValueDenotation::Alias`), or
  namespace field when a namespace exports it, a read reads; module
  namespaces take the same denotation (`ExportTarget::Denoted`). The
  facts give each such alias one variable defined by the emit's read of
  `A.b`; a qualified `export default A.b`, which escaped into a deferral
  at the export, is now that variable. Selecting an alias's own name
  answers for that variable or the JSON module's value, where it gave an
  empty `complete` answer (also on the baseline). The review's optional
  case is modeled: a call of a name the emit qualifies (`f()` inside `N`,
  emitted `N.f()`) passes `N` as `this`. The matrix asks the reverse
  direction of every observed origin (a number literal itself, a JSON
  value from the barrel's name for it), adds an `import =` chain through
  an exported alias, a namespace import, a default import of `export
  default S.y`, and a store into the read field before the alias reads
  it: 2,170 programs, 6,510 records, none `complete` or partial missing an
  observed origin, 6,036 reverse asks with none skipped. Round five's
  binary fails the review's programs and the new oracle slots
  (`red-review-round5.txt`, `oracle-r6-red-round5.json`). Tests: three
  new cases (40 in all); oracle: 32 tags (30 by origin, 2 by the declared
  deferral), 33 static rows; V4c's strict comparator is byte-identical.
- **Review round six** (code round seven). Four findings, one cause each:
  selection read only two of the binder's denotations, so selecting an
  exported namespace alias (`N.x`, `N.a`), an enum member's own name
  (`E.A`) or a named JSON import (`item`) answered `complete` with nothing
  or the bare JSON origin; it now reads every denotation as reads do
  (sources from the name's read, prepared before solving, sinks from the
  field's storage on every object the owner holds), and the binder
  records enum member names with their enum. Two re-exports of one
  snapshot alias joined by `export *` cleared the snapshot (JSON) or were
  ambiguous (an enum member); `resolution::snapshot_alias` is now the one
  owner `value_alias` and the star merge share, and routes to one field
  are one export. A tagged template of a qualified name now passes the
  qualifying object as `this`, as calls do. The matrix asks every alias's
  and enum member's own name in both directions against what execution
  records there, and adds the star routes; round five's binary fails its
  name checks and round six's 252 of the 714 star-route records. (A
  namespace declaration's own name, a located deferral of selection
  then, now answers as a read: code round eight.) Three new test cases (43 in all); oracle 33 tags (31 by origin) and
  34 static rows; the matrix has 2,408 programs, 7,224 records, none
  missing an observed origin, every alias and enum member name asked in
  both directions, 6,741 reverse asks; V4c's strict comparator is
  byte-identical.
- **Review round seven and owner ruling 3** (code round eight; ruling
  `cb002757`). Three findings, one defect: selecting a name answered
  `complete` with nothing while a read of it had results, because
  selection mapped each denotation kind to a root of its own and fell back
  to an unconnected slot: a named JSON import's sinks (rooted at the
  property's storage, which holds only stores, while a read yields the
  JSON value itself), a quoted enum member name (denotations covered
  identifier names only), and a named or re-exported JSON import inside an
  object literal (the baseline answered it; round seven did not). Fixed
  through one function: `Facts::read_denoted` makes the read every use of
  a name makes and returns where it draws from (`Draws`: slots it receives
  as they are, fields it loads); selection calls it for the selected name
  before solving and answers sources at that read and sinks from its
  draws. Selection's mapping by denotation kind is gone, and a selected
  name with no binding, denotation or connected slot is refused
  (`UnsupportedTarget`), never `complete` with nothing. Enum member
  denotations come from the member declarations, whose key
  `declaration_key` owns for identifier, string and numeric names. A
  token the selector leaves unclassified but the binder links to symbols,
  such as a namespace's own name, answers as a read of them. The
  consistency sweep of ruling 3 (`.cc/scripts-v4d/sweep.mjs`) compares
  every declaration name the binder links to a read with that read, at
  `--at` and `--name`; each matrix JSON case now has its own JSON file.
  Results: 44 test cases; the matrix's 2,408 programs and 7,224 records
  have none missing an observed origin and no failed name check (6,741
  reverse asks); the sweep finds 0 failures over the 24 test programs,
  the three V4d oracle fixtures and the review's programs (355
  declarations with a read, 293 also by `--name`) and over 38 of the
  matrix's 61 chunk projects at ES-module output (6,469 declarations,
  5,468 also by `--name`). Round seven's binary fails the review's
  programs (`red-review-round7.txt`) and 7 sweep declarations. Owner
  ruling 4 (peer message `06364479`) stopped the matrix sweep at those 38
  chunks and ruled the coverage sufficient for ruling 3 point 4: the
  matrix already shows the three module formats agree, so the remaining
  ES-module chunks and the CommonJS chunks were not swept; no verification
  job runs longer than about fifteen minutes without the owner's leave.
  `tests/value_flow_delete.rs` now expects the refusal for a deleted
  access's name, which no fact connects (ruling 3 point 3).
- **Review round eight** (code round nine). Three selection defects:
  sinks of a field started from its own storage, not from everything a
  read yields (an enum member a prototype supplies lost its construction);
  sinks of a read that draws a listed deferral lost the unknown (`length`
  of a JSON string answered `complete` with nothing); and the member of an
  access through an `import =` alias (`En.Num`) took the denotation of
  the access's first token, the alias. Selection now reads a denotation
  only when it selects exactly one name token, starts sinks from the
  selected read's values and every load of the key from the owner's
  objects, and reaches any unknown the read draws. Listed (ruling 3 point
  5): selecting the own name of a declaration merged in from an ambient
  namespace answers its unexamined binding (partial, external), while its
  reads give the namespace's field; V5's selection rows remove it. One new
  test case (45 in all). On the final bytes: the matrix at CommonJS with
  `esModuleInterop` (ruling 4 bounds each job to about fifteen minutes, so
  one format, three site batches): 2,408 programs, none missing an
  observed origin, no name-check failure; the sweep over the test
  programs, fixtures and the review programs of rounds seven and eight:
  401 declarations, one failure, the listed ambient member. Binder code
  did not change, so the value-flow roots and the library root ran instead
  of the whole suite (ruling 3 point 6).
- **Review round nine and owner ruling 5** (code round ten; peer message
  `5c1b7ef6`). Ruling 5 replaces ruling 3 point 1 and narrows its point 4;
  the root table of `docs/flow-design.md` Part V governs. (1) A member
  declaration's name (an enum member in any name form; a namespace's
  exported declaration or exported `import =` alias) selects the field of
  that key on its enum or namespace object, as an object-literal member's
  name does (V3c): sources are what is stored there, sinks the solver's
  edges out of it to every load that can read it; no synthetic read, no
  view copying values or edges, no prototype lookup. A value a read finds
  only because the program deleted the member or rewrote the owner's
  prototype is not the declaration's: the review's two findings on
  inherited enum-member values (round nine's and its successor's) are
  withdrawn on that ground. (2) A binding's name (a variable, parameter,
  import, `import =` alias, JSON named import) selects the binding;
  `read_denoted` stays for a binding with no slot of its own. (3) A
  property-access name, an element access's `]` and a call's `)` select
  that expression's value, decided from the token's syntax by the
  selection owner before any denotation lookup. (4) A selected name whose
  read is a listed deferral reports that unknown in both directions. (5)
  The sweep compares a member's declaration with a direct read
  `Owner.member`, only in programs that neither delete a property nor
  rewrite a prototype. The finding: a `]` or `)` whose expression starts
  with a denoted name (`X["A"]`, `En["b-c"]`, `KA.m()`, `table.run()`,
  `data.name.toUpperCase()`, the `enums-namespaces` fixture's
  `makeAlias()`) answered what that name denotes, because selection
  decided it was a name by comparing the selected span with the smallest
  node, which at a closing token is the expression itself. Now
  `Source::select`'s row decides: a declaration, alias or unclassified
  name token, or an expression the selector chose whose node is an
  identifier, is a name; every other expression is its own value. A
  member declaration's name roots at `Facts::declared_members`, filled
  where the emit's member store (`E["A"] = …`, `N.x = …`) resolves its
  key, through the existing `property_root`; round nine's sinks view
  (the read's values and every load of the key) is gone. One new test
  checks each row of the table in both directions, root kind included
  (45 test functions, as before), replacing round nine's prototype case. The sweep also asks
  every `)` and `]` that may close a call, `new` or element access and
  fails a `variable` or `field` root, and skips shorthand properties and
  numeric keys as reads. On the final bytes: the matrix at CommonJS with
  `esModuleInterop` in four site batches of under fifteen minutes each,
  2,408 programs, none missing an observed origin, no name-check failure,
  every record equal to round nine's; the sweep over the test programs,
  fixtures and review programs, 454 declarations with a read and 157
  closing tokens, one failure, the listed ambient member (round nine's
  binary fails 13 closing tokens and four members); the oracle 33 tags,
  all credited; V4c's strict comparator byte-identical. Binder and parser
  code did not change, so the value-flow roots and the library root ran
  instead of the whole suite (ruling 3 point 6).
- **Review round ten and owner ruling 6** (code round eleven;
  `ruling:bc2abbc3`). Ruling 6 bounds the final review: a finding blocks
  only if it is a round-ten finding left unfixed, a regression from the
  pre-V4d baseline (a selection or read outside V4d's families whose
  answer changed, or an answer that lost results or unknowns no row of
  this increment explains), or a false document statement; any other
  counterexample is recorded under V4g. Its work: tokens that had a row
  before V4d take their pre-V4d path again; a name or member whose owner
  is external reports its `external_code` unknown in both directions; a
  binding's sinks start at its uses' actual read nodes; a baseline
  differential over tokens; V4g. The two findings and the fix:
  - `--sinks` at a name or read whose owner is external answered
    `complete` with nothing (`import { once } from "node:events"` of an
    `export =` class's static; a `declare enum` member, also by
    `--name`). An identifier read is again an expression row (the binding
    it resolves to, else its own value), as before V4d, so `once` reaches
    `viaPackage` and `viaHolder`: partial, with the external field read at
    the name, which is row 5's answer for `K.s` of a declaration file's
    class on the baseline too. An ambient name keeps the external fallback
    in both directions. The import's own name reaches where its reads go
    and reports the unknown its read has at the name.
  - Sinks of a named JSON import lost the constructor a rewritten
    prototype supplies: they projected storage. A binding with no slot of
    its own now roots its sinks at the read nodes of its uses
    (`Facts::match_selected_read`: the same field of the same owner, the
    same alias variable or JSON value, for an unidentified value the same
    occurrence targets) and at the namespace field of each export whose
    denotation is the binding's (`export { cfg }` of a JSON import, where
    its importers read it), which hold what the solver computed; it
    reaches `new picked()` and the importer's `out`. `Draws` is gone. The
    matrix found the re-export case on a first candidate (its JSON
    barrels' sinks), fixed before the final run.

  The differential also found the deleted-access selections (`delete
  box.item`) that code round eight had turned into refusals: the
  baseline answered them `complete` with nothing, outside V4d's families,
  so only a name selection is refused now and
  `tests/value_flow_delete.rs` is back to its baseline bytes. Tests: two
  new (`a_name_whose_owner_is_external_reports_its_unknown_in_both_directions`,
  `a_named_json_import_reaches_where_its_reads_go`), sinks added to
  `a_member_of_an_unexamined_declarations_object_is_an_external_read_at_the_name`,
  47 test functions (code round ten had 45, not the 46 its entry said).
  The baseline differential over tokens (`.cc/scripts-v4d/token-differential.mjs`):
  the 2,275 programs the 37 earlier `tests/value_flow_*.rs` files build
  (dumped by `TSPARSE_DUMP_FIXTURES`) and the 54 `fixtures/value-flow`
  projects, every twelfth identifier, `]` and `)` token of each program
  with sources under 16 KiB: 4,609 tokens of 2,329 programs, 9,218
  requests; the baseline side ran once (11.8 min) and its records are
  kept. On the final binary 9,135 answers are identical and 83 differ, all
  in programs with a V4d family; none differs elsewhere. By the
  baseline's answer: 58 were partial with an interim enum, namespace,
  JSON, `import()` or `import =` deferral and now give the row's answer
  (54 `complete`; a destination the baseline reached only through the
  interim unknown is gone); 6 were partial with `external_code` unknowns
  an interim row caused elsewhere in the program; 18 were `complete` with
  nothing (a JSON import's name, a routed `import =` alias import, an enum
  member's name, a literal `import()`'s `)`) and are corrections that now
  give origins and destinations; 1 was `complete` with a result and is
  rooted at the `async_result` (the evidence lists each). The direction check (sources
  report an unknown at the token or root while sinks are `complete` with
  nothing) fails 20 tokens, all with the baseline's identical answer:
  expressions whose value goes nowhere, listed under V4g. On the final
  bytes: the matrix (five site batches, each under two minutes), 2,408
  programs, none missing an observed origin, no name-check or sink
  failure, every record equal to round ten's; the sweep with the
  direction check, 469 declarations with a read, two failures, both the
  listed ambient member; the oracle 33 tags, all credited; V4c's strict
  comparator byte-identical. Binder and parser code did not change, so
  the value-flow roots and the library root ran instead of the whole
  suite.
- **Tests.** `tests/value_flow_async_modules.rs` gained 14 cases at three
  formats, both directions. Eight failed on the pre-change code; the
  namespace-import and `export default` cases were already V4b-4's rows.
  Changed expectations: the plan's two places, plus the `export =` import
  and five enum and namespace cases in
  `tests/value_flow_located_deferrals.rs`, and `jr0` of the L1 shape in
  `solve.rs`, which the plan missed. All went from an interim deferral to
  their row. Both shapes are linear at 64, 128 and 256 (and so on the
  baseline). Code round five adds three cases (37 in all): every reference
  site the ruling names, answering as Node observes at three formats; an
  alias of a missing enum member as a located deferral; and a static of a
  class only a declaration file declares, imported by name, as an external
  read; round three's
  `viaImported` now reads `Source.M` (7), as the module-indicator fix
  makes its file a module. `tests/parser_regressions.rs` gains
  `export import x = N.y` and `export import x = require(…)` as module
  indicators.
- **Oracle.** `modules-import`, `json-modules` and `enums-namespaces`: 32
  tags, all credited (30 by origin, 2 by the declared deferral), and 33
  static rows (round one 19 tags, baseline 4). The oracle gained JSON
  `data` files. Code round five's five slots fail on the round-four
  binary, code round six's three on round five's.
- **Answers.** V4c's 3,144 comparator requests and the 1,060 target-member
  requests are identical. Of 19,780 sweep requests, 269 differ, all interim
  rows 11 and enum; the records of code rounds two to five are
  byte-identical to round one's. The upstream inventory reaches no
  `Internal`, and its counts are unchanged.
- **Corpus diagnostic** (final release `3ae6aa93…` against `7ab35e66…`,
  back to back per root, 14,000 MiB): all six answers are byte-identical,
  as on code rounds one to four, since no baseline answer reported an
  interim row 11, row 25, enum or namespace unknown. Code round five's
  first build failed observe-target with `Internal` (the `node:events`
  case above), fixed before this run. Each run took 99 to 116 s under
  loads of 3.8 to 7.0 from another session, with instructions within
  +0.7% to +1.1% and peaks within 110 MB. Not a measurement against the
  30 s and 2 GiB limits.
- **Left for later:**
  - V4e: `for … of`, array spread and patterns over a JSON value keep row
    8's and row 4's interim deferrals;
  - V4f: rejection of an `import()` (the module's top-level thrown slot);
  - out of scope here: a non-literal `import()` keeps row 18 (JSON modules
    are not in its summary, and an `export =` module escapes at its value);
  - limit: value flow does not run the checker's enum evaluation, so a folded
    constant's reverse mapping is a runtime store, which is wider but sound
    (`reverse_mappings`); a function's or class's own references inside its
    namespace also see stores into its field, a sound superset;
  - located deferrals where the binder cannot decide (owner ruling 1,
    point 3), each an `unsupported_semantic_form` at the name. TypeScript
    rejects every program that reaches one, so no increment of Phase V
    removes them; V5's unknown table lists them:
    - an import (with no `import =` alias on its chain) of a library
      interface's member, such as a named import of `length` from a JSON
      module whose value is a string (`ValueDenotation::Undecided` from
      `ValueTarget::Member`);
    - such an import of a property of another value, or of a member an
      `export =` enum or namespace lacks (`Undecided` from
      `Resolution::NotReference`; TS2339, TS2614);
    - a JSON value nested more than one key deep that a denotation names
      (`json_value_read`); since an `import =` alias reads its emitted
      `A.b`, no program in the tests, the oracle or the matrix reaches it.

    An `import x = E.B` of a member `E` lacks is no longer one: it reads
    the emit's `E.B`, which holds nothing (Node: `undefined`).
  - listed form of selection (ruling 3 point 5): the own name of a
    declaration merged into a namespace from an ambient declaration
    answers its unexamined binding (partial, external at the name) while
    its reads give the namespace's field. V5's selection rows remove it.

  No interim enum or namespace deferral remains; a selected name otherwise
  answers by the root table (owner ruling 5, code round ten).

#### V4e. Patterns, spreads, iteration and disposal

- **Moves:** rows 4, 6, 8 and 23 to their rows, each iteration under the
  protocol lookup (P18): object and array patterns with defaults and rests in declarations,
  parameters and assignments; array and object spreads; `for … of` over
  arrays, rest arrays and strings; `for await` over an array of async results
  and over a non-array; `using` and `await using` with in-universe
  `[Symbol.dispose]`/`[Symbol.asyncDispose]`, and `await using` of an object
  with only `[Symbol.dispose]` (the fallback).
- **Red:** `tests/value_flow_patterns.rs` (new) with those fixtures, and
  own and inherited `Symbol.iterator`/`Symbol.asyncIterator` overrides,
  including ones defined after the iteration in source order. It also covers
  P39's escaped JSON array, whose iteration yields the external unknown, and
  an escaped array, whose iteration is a deferral. Object rest and `using`
  give the same answers at a lowering target (ES2015) as at ESNext
  (`source_semantics`).
- **Tests that change:**
  `tests/value_flow_spread_arguments.rs::other_iteration_and_spread_forms_stay_located_deferred_effects`
  and the interim pattern, spread, iteration and `using` cases in
  `tests/value_flow_located_deferrals.rs` (precise).
- **Shapes:** a flat 40,000-element array destructured once; *n* nested
  patterns.

Status (2026-11-22), V4e-1: [evidence](value-flow-v4e1-evidence.md).
Uncommitted. The owner split V4e into three runs by area: V4e-1 object
patterns, object rest and object spread; V4e-2 array patterns, array rest,
array spread, `for … of`, `for await`, `for … in` and the iteration protocol;
V4e-3 `using` and `await using`.
- **Moved.** Object patterns in declarations, parameters and assignments are
  reads of their keys on the matched value, getters invoked; a default
  applies only where the read may be `undefined`. Object rest is a new `rest`
  object of the other own properties, and object spread (a JSX spread
  attribute included) copies own properties as own data, so an own
  `"__proto__"` key stays a field (P42). ES2015 and ESNext answer alike.
- **Left to V4e-2 and V4f.** An array pattern, also one nested in an object
  pattern (that element keeps row 4's interim deferral, at the array
  pattern), array rest and spread, and the patterns of `for … of`,
  `for … in` and `catch` heads keep their interim deferrals. `using` is
  V4e-3's.
- **Tests.** `tests/value_flow_patterns.rs` (9 cases); nine changed
  expectations and one added assertion, all from the interim deferral to the
  row's answer (the evidence classifies each); the oracle fixture
  `object-patterns`; the nested-pattern shape, linear at depths 32, 64 and
  128.
- **Owner answer `97fef2e6`** (amends acceptance criterion 8). The corpus
  diagnostic on one root, `module-const`, ends in `SemanticDeadline` at
  600 s with a 13.7 GB peak and 2.31 T instructions, against V4d's accepted
  bytes' 211 s, 8.3 GB and 426 G; the other roots were not run. Cause: the
  solver carries each unknown site as its own value outside the escape
  hubs, contrary to design section 6's one marker per reason per slot, and
  pattern reads now carry those unknowns past row 4's former deferral. The
  recorded shape `external_results_read_through_a_destructuring_helper_are_recorded`
  reproduces it (inclusions grow as *n*²). No claim on the 30 s or 2 GiB
  limits.
- **Obligation.** Before V4e-2, a run that makes every slot carry at most
  one unknown marker per reason and asserts that shape linear; then a corpus
  diagnostic of V4e-1's rows on that run's bytes.
- **Review round 1.** A spread or rest of a JSON value now carries any
  string key and the value's stored fields, so awaiting it after a `then`
  store is the deferral at the `await`; the surfaces that still called
  object destructuring and object spread deferred now say array
  destructuring; the P39 case asserts both directions. Advice taken: the
  self-spreading accumulator (`acc = { ...acc, kI: … }`, copy work about
  *n*³ with no unknown) is a recorded shape, which V7's representation and
  budget work must bound; the marker run does not.

Status (2026-11-23), corpus diagnostic of V4e-1's rows on the marker run's
first candidate ([evidence](value-flow-markers-evidence.md)): `module-const` again ends
in `SemanticDeadline` at 600 s (2.68 T instructions, 11.5 GB peak), so the
other roots were not run. Unknowns no longer drive it: no slot but an
unknown's own node held a located unknown (candidate 1; later candidates
hold none at all), and marker entries are 2.9 M of
45 M values. Spread and rest copies are 1.0% of its worklist ticks and 21%
of its edges. The remaining cost is real-origin entries and the lookups
they drive (V7). No claim on the 30 s or 2 GiB limits.

Status (2026-11-23), corpus diagnostic of V4e-1's rows after the owner part
of a property access runs once per owner
([evidence](value-flow-owner-sharing-evidence.md)): `module-const` still
ends in `SemanticDeadline` at 600 s (2.72 T instructions, 12.4 GB peak), so
the other roots were not run. No claim on the 30 s or 2 GiB limits.

Status (2026-11-27), V4e-2: [evidence](value-flow-v4e2-evidence.md).
Uncommitted. Array patterns (declarations, parameters, assignments, nested,
`for … of` heads), array rest, array-literal spread and `for … of` (not
`for await`) read their operand through the iteration spread arguments use,
in place of their interim deferrals; elements stay index-insensitive. A
default applies unless every iterated array literal always defines its
position. `for await`, the patterns of `for … in` and `catch` heads, a JSX
child spread and every non-array operand (strings, project iterators,
generators, external values) keep today's treatment. Falls out, tested:
iteration of a JSON value and of an escaped array.
- **Tests.** `tests/value_flow_array_patterns.rs` (13 cases, twelve red on
  the pre-change source, one guard); eight existing tests move from the interim
  deferral to the modeled flow (listed in the evidence); two scaling shapes
  linear at 32, 64 and 128; the oracle fixture `array-patterns`.
- **Answers (final candidate, review rounds 2 and 3).** Strict set 3,144 of 3,144
  byte-identical; token sample 23 of 9,962 differ, all in programs with a
  modeled form and all from its deferral to the modeled flow, the same
  bytes as the first candidate's; a new sample of this increment's programs
  (576 requests) adds 217 of that kind and 10 corrections (a rest binding's
  sinks no longer reach an element read through the old unknown; an array
  pattern's member target answers what is assigned). No slot fills through
  these forms; no request is `Internal`. A script parsing every program with
  tsparse's JSON AST shows no request outside the family differs.
- **Cost (`module-const`, first candidate).** 325.3 G instructions (pre-change
  313.5 G), 53.9 s user, 9.3 s sys, 5,996 MB peak (6,042 MB), 3,373 full
  slots (2,365); the recorded answer. Round-0 final candidate: 326.6 G,
  6,015 MB, 3,373 full slots, the recorded answer; its 127 s wall time was
  taken under swap and three orphaned test processes, not on a quiet
  machine.
  The other roots are the run owner's.
- **Review round 1** (five blocking findings, all fixed): a member target
  of a destructuring assignment now answers its selection (array and object
  patterns, `for … of` heads); a literal's guaranteed prefix survives a
  later spread or hole; an `undefined` element or key binds its default
  instead (`Filter::Defined`); the surfaces no longer call array
  destructuring deferred; a `using` loop head keeps its deferral. Recorded
  for later: arrays built with `push` stay partial (an external call),
  which limits real-code yield more than tuples.
- **Review round 2** (four blocking findings, all fixed): the member-target
  routing and the `undefined` filter apply only under an array pattern or a
  `for … of` head, so plain object patterns answer as before (recorded for a
  later increment: their member target's selection holds nothing, and an
  `undefined` key binds beside its default); an array pattern's member
  target is written only (no load, no getter call); a deferred iteration,
  not any unknown yield, decides a default at a guaranteed position; the
  default check is linear and counted.
- **Review round 3** (one blocking finding, fixed): a defaulted object key
  whose target is an array pattern (`{ ids: [id] = [7] }`) no longer passes
  an `undefined` into that pattern; a deferred iteration is marked once,
  whatever its reason. Round-3 candidate: the same answer records as round
  2's; `module-const` 324.3 G, 53.9 s user, 8.9 s sys, 47.0 s wall,
  6,035 MB, 3,373 full slots, the recorded answer.
- **Review round 4** (owner ruling `876e78d2`, 2026-11-27: two attempts to
  close round 4; review bounded from here). Fixed: one rule in one place,
  an array pattern never iterates a known `undefined` (GetIterator throws,
  row 9), so a default in front of one (a parameter, an element, a key)
  is iterated alone (`function first([id] = [7])` called with `void 0`);
  it replaces round 3's object-key case and sits in `Solver::iterate`
  (`Iteration::pattern`). Final candidate: every answer record
  equals round 3's; strict 3,144 identical; `module-const` 325.8 G,
  63.5 s user, 11.2 s sys, 56.5 s wall under swap, 6,033 MB, 3,373 full
  slots, the recorded answer. Fixed: the shared agents block's
  list of located-unknown forms.
- **Review round 5** (the ruling's second attempt; two blocking findings,
  both fixed): `--sinks` of an ambient value now crosses a defaulted
  element (the search drops a `Defined` edge only where the root's every
  value is a known `undefined`); round 4's rule applies only to an array
  pattern with a default in front (`Iteration::defaulted`), so `[id] = xs!`
  over `undefined` keeps its located warning. Advice taken: an inner
  element default behind a defaulted parameter does not count the
  replaced `undefined`. Final candidate: every answer record equals round 4's;
  strict 3,144 identical; `module-const` 329.7 G, 72.0 s user, 13.3 s sys,
  69.9 s wall with swap nearly full (not a quiet machine), 5,993 MB, 3,373
  full slots, the recorded answer.
- **Review round 6** (owner ruling `32c931ef`, 2026-11-28): both findings
  are on programs that are not ordinary code in the charter's sense, so
  they are recorded as obligations below and no source changed; from here
  a counterexample blocks only if a newly modeled form loses a real flow,
  or answers `complete` without following one, in a shape the reviewer
  names in the corpus's production code.
- **Obligations (review rounds 4 and 6, owner rulings `876e78d2` and
  `32c931ef`).**
  - A default nested inside a defaulted object pattern, whose outer
    default already defines the inner position, still lists the inner
    default as a possible source (an extra source; nothing missed):
    `type Layout = { widths?: number[] }; const settings: { layout: Layout | undefined } = { layout: void 0 }; const { layout: { widths: [width] = [320] } = { widths: [640] } } = settings;`
    answers `width` with `320` beside `640`.
  - (Review round 6, owner ruling `32c931ef`.) A `--sinks` query rooted at
    a binding whose slot is empty, or holds only `undefined`, is pruned or
    not pruned on a defaulted element by the root's own values (the search's
    `Defined` rule, review round 5). Ambient and cleared:
    `export {}; declare let token: string | undefined; const [selected = "fallback"] = [token]; const result = selected; token = void 0;`
    — `--sinks --name token` omits `selected` and `result`, which a host
    value reaches before the clear. Uninitialized local:
    `export {}; let token: string | undefined; const [selected = "fallback"] = [token]; const result = selected;`
    — `--sinks --name token` reports `selected` and `result`, which only
    `"fallback"` reaches.
  - (Review round 6, owner ruling `32c931ef`.) A parameter default that
    itself evaluates to `undefined` behind a non-null assertion:
    `export {}; function cachedIds(): number[] | undefined { return void 0; } function first([id]: number[] = cachedIds()!) { return id; } const result = first();`
    — JavaScript throws at `[id]`; `--sources --name result` answers
    `complete` with no origin, where the iteration rule gave
    `unsupported_semantic_form` at `[id]`: the iteration is marked
    defaulted as a whole, so it skips the default's own `undefined` too.
  - V4e-1's plain object patterns, kept byte-identical here: a member
    target's selection in `({ k: o.p } = v)` holds nothing, and
    `{ k = d } = { k: void 0 }` binds both the `undefined` and `d`. A
    separate small increment.
- **Mixed tuples, counted (not modeled).** 104 of the corpus project's
  2,043 array patterns iterate a fixed-length (2 to 8) array literal of the
  project, 81 only such literals; 31 of 1,329 outside test files. Examples
  in the evidence. Whether positional tuples are worth modeling is the
  user's decision.

Status (2026-11-28), V4e-2 accepted, commit `963eecb`. Owner checks on the
accepted bytes (tree `358a3509…`): all six corpus roots keep the answers
recorded after V7b, in 321 to 327 G instructions, 47 to 50 s and 5.86 to
6.15 GB peak, inside the interim ceilings of charter version 13; the token
differential differs in 23 of 9,962 requests (17 and 6 in the two samples),
the count the run reported; the upstream sweep is unchanged; the complete
Rust suite passes (`vrun-7d2f14fe`). Recorded answers stay
`.cc/temp/v7b/corpus-answers/accepted-*.json`.

#### Order and scope of the remaining V4 and V5 work (2026-11-23)

Charter version 8 ("Scope of new work", "Pragmatic correctness") and
version 9 ("Adopted simplifying assumptions", 1 to 6) change the order of
the remaining increments and what they cover. Where this entry and the task
texts of V4e, V4f, V4g and V5 disagree, this entry governs.

**Order.**

1. V4p (new, below): rebuild the solver's property access on the adopted
   assumptions and remove the watch-and-replay machinery. No other increment
   starts before the corpus root `module-const` answers again.
2. V4e-2, V4f and V5, each cut as in the table; then V6 to V8 as planned.

**Cuts.** They follow a census of the corpus's production code (3,035
files; text searches with the hits inspected; counts in
[the handoff](capability-f-handoff.md)).

| Increment | Kept | Deferred to the later breadth session |
| --- | --- | --- |
| V4e-2 | array patterns, array rest and array spread over arrays and rest arrays; `for … of` over arrays (2,020 loops; 881 array patterns) | project definitions of `Symbol.iterator` and `Symbol.asyncIterator` (4 uses); `for … in` (none); `for await` (18 loops) beyond an array of async results |
| V4e-3 | nothing | `using` and `await using` (none) |
| V4f | `throw` and `catch` across functions (1,913 and 1,556); rejection through `await` and async `return`; an unawaited rejection; a field initializer's throw; a module top-level throw | `using` scopes as handlers (P24) |
| V4g | nothing | every recorded obligation. Each still needs closing or the user's acceptance before D (charter, "review bound") |
| V5 | the rows for constructs the corpus uses | the rows for `eval`, `new.target`, `__proto__`, in-universe thenables (assumption 5), an overridden `toString` (assumption 6) and iteration through a project iterator |

A deferred construct keeps its current treatment until the breadth session:
its interim located deferral, or the request failure for syntax without a
row.

#### V4h. Summaries for built-in collection methods (charter version 14)

*Thesis: a call to a built-in method of an array, `Map` or `Set` that the
project created carries values as the method does, and is no longer an
`external_code` boundary.*

- **Order (user, 2026-11-28):** V4h-1 array methods, V4h-2 `Map` and `Set`,
  then V4f.
- **Basis:** a census of the corpus's production code (3,040 files):
  `.map(` 2,863, `.push(` 2,145, `.filter(` 1,239, `.find(` 633, `.slice(`
  524, `.some(`/`.every(` 508, `.flatMap(`/`.flat(` 280, `.forEach(` 115;
  `Map`/`Set` `.get(` 1,512, `.has(` 795, `.set(` 678, `.add(` 360,
  `.values(`/`.keys(`/`.entries(` 752, `new Set` 805, `new Map` 635.
- **Rule for both:** a summary applies only to a receiver the project
  created, under `unmodified_builtins`; any other receiver keeps today's
  located unknown; a method the corpus does not call keeps today's
  treatment. Each increment measures the six roots against the interim
  ceilings.
- **Status of V4h-1 (2026-11-28, uncommitted, final candidate `c4` after
  review round 1).** One
  owner, `value_flow/solve/array_methods.rs`, maps a receiver kind (an array
  the project created: `array_literal`, array `rest`, `array_method_result`)
  and a method name to its ECMA-262 summary: `push`, `map`, `filter`,
  `find`, `forEach`, `some`, `every`, `flatMap`, `slice`, `flat()`,
  `includes`, `indexOf`, `join`. `concat` is not implemented: the census
  on `module-const` found no project-array receiver for it (its corpus
  calls are `Buffer.concat`). Outside the list with more project-array
  calls than `flat` (2): `sort` 163, `at` 21, `shift` 20, `entries` 20,
  `splice` 19, `pop` 19, `reduce` 19, `findIndex` 14, `reverse` 14,
  `unshift` 7, `findLast` 5, `findLastIndex` 3; the mutating ones are left
  for the run owner's decision. A summarized method call has its own callee
  slot, and once solved the read's slot takes every relation leaving it, so
  the read's `--sinks` are unchanged for every receiver (review round 1's
  finding: on `c2` they had turned `complete` for non-array receivers); an
  array receiver's lookup applies the summary and its terminus reaches only
  the read's slot, while every other receiver's terminus makes the call
  external as before; callbacks are one ordinary `Call` record per method
  call. Against the pre-change binary: strict 3,144 of 3,144 identical; the
  token sample (the V4h-1 programs now at every token) differs in 601
  newly summarized requests, no full slot, no correction, none outside the
  family of programs calling a summarized name, none `Internal`.
  `module-const` answers as recorded in 365.6 to 366.4 G instructions
  (pre-change 321 to 326 G) and 6,344 to 6,601 MB peak, +501 to +636 MB over
  paired pre-change runs (`c2` ranged +398 to +796 MB: the 700 MB stop line
  is close); the cost is the values that now flow on (+25% value
  inclusions, +17.6% edges, full slots 3,373 to 6,144). Three advice items
  of review round 1 are recorded in the evidence (a primitive `thisArg`, an
  empty array's callback, an ambient scalar through `flat()`). The other
  five roots are the run owner's. Record:
  [V4h-1 evidence](value-flow-array-methods-evidence.md).

Status (2026-11-28), V4h-1 accepted, commit `1115218`. Owner checks on the
accepted bytes (tree `60f3ab44…`): all six corpus roots keep the answers
recorded after V7b, in 365 to 369 G instructions and 55 to 57 s at a load
average of 2.3 to 2.9, with peaks of 6,236 to 6,576 MB. That is inside the
interim time ceilings (400 G, 60 s) and at the memory ceiling: growth over
the freed base of about 1.72 GB is 4.5 to 4.86 GB against 4,832 MB. The
token differential differs in one of 9,962 requests, the upstream sweep is
unchanged and the complete Rust suite passes (`vrun-6c7283b1`). V4h-2 does
not start before the margin is restored.

**V4h-2 status (2026-11-29, uncommitted candidate).** The production census
found 618 library-global Map constructions and 787 Set constructions.
Construction, collection storage, direct iteration, Map iterators and
receiver-qualified method summaries are implemented. Both collections'
`forEach` and the Set iterator methods retain their external boundary under
the run owner's census ruling. Both the core and final candidate passed the corrected footprint and
live-edge census limits. The final run used 361.89–362.28 G instructions,
22.85 MB more adjusted census storage and 42.53 MB more mean footprint.
The 3,144 strict requests matched byte-for-byte. Across the historical
token samples, 15 answers changed through newly modeled collections.
The runtime oracle passed all 33 tests. [V4h-2 evidence](value-flow-collections-evidence.md)

Status (2026-11-29), V4h-2 accepted, commit `a1c1401`. Run
`run-172621e0-ed3d-4e69-9fe3-f70a8fd08ae1`, the first with a GPT-6.2 Astra
high implementer: one full review round, both reviewers passing, then an
advice response. Owner checks on the accepted bytes (tree `508ddd03…`): all
six corpus roots keep the answers recorded after V7b, in 364 to 366 G
instructions and 54 to 58 s at a load average of 2.5 to 4, with peaks of
5,995 to 6,238 MB, so growth over the freed base of about 1.72 GB is 4.3 to
4.5 GB against 4,832 MB. A first pass under another session's load (load
average 3.5 to 8.7) read 364 to 374 G and one root at 64 s; the rerun on
the quieter machine is the one judged. The 9,962 earlier token requests are
byte-identical to V7i's records, the upstream sweep is unchanged and the
complete Rust suite passes (`vrun-fb53685b`).

Owner rulings in the run, recorded word for word in the evidence: the
memory stop line counts an append-only vector by the bytes its length uses
(the edge vector doubled its capacity to 33.55 M entries with 16.9 M in
use, which is not resident), with a footprint line beside it; and the
census list governs, so `forEach` on both collections and `keys`, `values`
and `entries` on a `Set` stay external. Left for later, from the evidence:
positions in entry pairs (the shape of
`src/lib/workflow-graph/lane-lifecycle.ts:204` turns `partial` because a
key sits beside a `Set` value), an empty `Map`'s extra pair, `Array.from`
of a `Set` (20 production sites), and the edge vector's 940 MB reservation
for 473 MB in use.

#### V4p. Property access under the adopted assumptions

*Thesis: a property operation is resolved once for each receiver into
ordinary edges, and nothing runs again because an object changed later.*

- **Depends on:** the six adopted assumptions (charter version 9).
- **Owner spike (2026-11-23).** With a throwaway switch that makes a public
  change replay no lookup, `module-const` answers on the key-walk bytes:
  380 s, 1.01 T instructions, 14.3 GB peak, with V4d's 33 results and the
  three destructured variables V4e-1 adds (V4d's bytes: 426 G, 8.3 GB).
  Replaying only every-name watchers ends in `SemanticMemoryLimit` at
  2.53 T instructions. The switch is not a fix: a dynamic read misses the
  names its owner gains later, and a lookup that ran before a syntactic
  accessor was recorded misses it. Record:
  `.cc/temp/perf-investigation/replay-spike-notes.md`.
- **V4p-1. A public change replays no lookup.** What ordinary code needed
  from a replay is supplied without running a lookup again: syntactic
  members are on their owner before a lookup can visit it, and a dynamic
  read, spread or rest learns a later name of its owner without being
  run again. Measured on `module-const`, then on the six roots.
- **Status of V4p-1 (2026-11-24, uncommitted, candidate 7 after review
  round 6; owner ruling 3 closes the finishing pass's review).** A public change of an object runs no lookup again; a dynamic
  load reads its owner's field union, and the union and copies follow own
  properties only; a private lookup that finds no definition waits for one;
  and a class's `name` and `length` read both the computed value and the
  field; late key bits of promises and iterators and late special-write
  names of a dynamic walk are completed without a replay. `module-const`
  answers on candidate 4's release bytes: 146 s, 711 G instructions,
  11.57 GB peak (candidate 1: 236 s, 774 G, 11.57 GB), the spike's answer
  exactly (36 results, 220 unknowns). Against the
  pre-change bytes, 5 of the 3,144 strict requests and 36 of the 9,962
  token requests differ, each on a program with a computed-key accessor
  installed while solving, a later data definition over an accessor, or a
  store whose own-data cutoff changed after it ran. The other five roots
  are the run owner's. Record:
  [V4p-1 evidence](value-flow-property-replay-evidence.md).
  **Removed under the charter's removal rule, not an adopted assumption:**
  accessors declared under a computed key resolved while solving. The
  corpus's `src` has none, and keeping them needs the lookup replays V4p-1
  removes; a read that ran first can answer `complete` with no result
  ([design note](flow-design.md#examined-universe)). Candidate 3 (review
  round 2) supplies late key bits of promises and iterators (ledger row
  L10) and late special-write names of a dynamic walk (L2) without a
  replay; candidate 4 (review round 3) completes the key bits after lookups
  and arrivals drain, as the replay did, so an escaped promise keeps its
  deferral reasons. Owner ruling 1 (2026-11-24) keeps need 3's copy rule as
  a correction ("a read reserves no name", ledger row L19), widens how
  acceptance criterion 4 is read to admit corrections, and bounds the review
  from round 4: further counterexamples are listed here as obligations for
  V4p-2. Owner ruling 2 (2026-11-24) grants two attempts on round 4's two
  findings; candidate 5 closed the second, and candidate 6 the first. **Obligations for V4p-2:**
  1. *Deferral-reason order* (review round 4, present since candidate 1).
     When two deferral reasons reach one (`await` site, object) pair,
     `Solver::defer_resolution` keeps only the first reason's escape, and
     V4p-1 can change which arrives first. Smallest program:
     `export {}; let k: string = "f0"; k = "f1"; async function later(x: any) { return x; } const v0: any = { f2: { lit: 0 }, h(a: any) { return [this, a]; } }; const { f0: v4, ...v3 } = v0; const v11 = v0.h({ arg: 1 }); async function lateStores() { const t0 = await later(v0); const t1 = await later(v3); (t1 as any)[k] = { lit: 8 }; }`.
     `v3 --sinks`: the unknown at 4:32 is `external_code` on the pre-change
     bytes and `unsupported_semantic_form` on the candidate; `k --sinks` and
     `v0 --sinks` lose `external_code` at 4:32 and keep
     `unsupported_semantic_form`; `t0` and `t1 --sources` report both
     reasons there on both. Removing any one ingredient removes it, and four
     natural variants and the corpus sample show none.
  2. *A dynamic store into a RegExp that a later read of a special name
     reaches* (review advice after candidate 7; since candidate 3's
     finishing pass). `export {}; declare const input: string; const re: any = /x/g; const payload = { onRe: 1 }; re[input] = payload; const flags = re.flags;`
     `payload --sinks` and `re --sinks` are `complete` on the pre-change
     bytes and `partial` on the candidate: the walk completion gives the
     store a `flags` child (the getter-only accessor's deferral at 5:1) and
     with it `external_code` at 5:1 and 6:15; `flags --sources` gains both
     at 5:1. With a key of two literals both binaries report the deferral.
     Only a RegExp showed it; functions, classes and arrays with a late
     special-name read showed none. Decide in V4p-2, which replaces the
     walks, whether an unknown key reaches a getter-only built-in accessor.
  3. *Pin the class-walk test's setup* (review advice after candidate 7).
     `a_class_walk_does_not_examine_again_the_names_its_reads_reserved`
     asserts at least two recorded names, which the class's `prototype`
     entry can satisfy alone; if the test is kept, assert `name` and
     `length` among them explicitly.
- **V4p-1 accepted (2026-11-24), commit `d7e7067`.** Run
  `run-a61f82f1-6592-42fe-9b3e-7d44cb6f55e0`, eight candidates, a bounded
  review after three failed rounds, three owner rulings. Owner checks on the
  accepted bytes (release `22c03228…`):
  - **All six corpus roots answer:** 716 to 725 G instructions, 137 to
    142 s wall, 129 to 130 s user, 11.5 to 11.6 GB peak each.
    `observe-target`, `gateway-returns`, `predicate-mode` and `factory-deps`
    equal V4d's recorded answers. `class-returns` and `module-const` differ
    as the evidence describes for `module-const`: three destructured
    variables more, and 7 unknowns fewer and 15 more at uses of
    `deps.gitClient`. Reduced answers:
    `.cc/temp/v4p1/corpus-answers/accepted-*.json`.
  - **Token differential:** the reviewed candidates' result, request by
    request (9,152 of 9,218 and 744 of 744 byte-identical; 36 differing,
    30 in paths only, no `Internal`).
  - **Upstream sweep:** unchanged (11,657 units, no `Internal`).

  No claim on the 30 s or 2 GiB limits.
- **V4p-2: no separate design; removals follow measurement (owner,
  2026-11-25).** A design run
  (`run-54898c23-f066-4956-94c8-cae91caa5d67`) was cancelled without
  acceptance after six review rounds and 57 blocking findings. Its first
  four rounds failed on a new static model of chains and constructors that
  the design had added; cut to six plain removals, it failed two more on
  how each removal meets conversions, `import()` and RegExp names in the
  code. A paper design of solver semantics does not converge under
  adversarial review; a removal is to be proposed, measured and reviewed as
  code, one at a time. The draft, with every counterexample, is kept
  locally in `.cc/temp/v4p2-design/`.

  Its measurement stands (counter build on `f96e33a`, `module-const`,
  timers on, busy machine: 670 G instructions, solve 231 s):

  | Lookups queued by | Queued | Ran | Time |
  | --- | ---: | ---: | ---: |
  | a receiver's arrival | 4.07 M | 3.69 M | 34.6 s |
  | a chain walk inside a lookup | 5.23 M | 1.36 M | 18.7 s |
  | a prototype candidate's arrival | 1.85 M | 0.47 M | 8.7 s |
  | an escape | 0.35 M | 0.34 M | 3.4 s |
  | a relink (`__proto__` store) | 0.09 M | 0.08 M | 1.4 s |
  | a runtime key | 0.04 M | 0.04 M | 1.5 s |
  | a resolution probe | 0.06 M | 0.06 M | 1.1 s |

  - Conversion hooks cost 1.7 s and about 17 MB; resolution probes 1.1 s
    and 15 MB; key bits and late walk names under 0.2 s and 15 MB; `delete`
    nothing measurable. Removing them (the draft's 2b to 2e) buys no time,
    so they wait: assumptions 4 to 6 permit their removal but do not
    require it.
  - 784 object literals and 143 arrays have a prototype link slot, 727 of
    them with several candidates (up to 530). The corpus writes no
    `__proto__`: the slots come from dynamic stores whose key might spell
    it. Under assumption 3 such a store links no prototype (the draft's
    2a). How much of the 27 s of chain walks and candidate lookups that
    removes was not measured; measure it before briefing it.
  - The watch tables (`looked_up`, owner parts, watcher sets, walks) hold
    about 0.77 GB. Removing them needs the static-chain model, which is not
    adopted.
  - All 175 `extends` clauses of the corpus name a class, and no `new` site
    constructs more than one class.
  - Deferred by the owner: whether a named read stops at an overriding
    member, so that `new Derived().greet()` reports only the override. It
    can miss a value after a `delete`; today's answer, both results, stays.
  - The three obligations recorded above stay open.

#### V4f. Exceptions

**Implementation status (2026-11-30).** V4f routes explicit throws, dispatched
calls and awaited rejections through the enclosing protected block or the
execution owner. It includes constructor initializers, async return adoption,
catch-entry uncertainty and external or host exits. After review, observed
project promises retain their rejection at await and adoption, and a generator
body’s throws reach the call’s iteration deferral. Async generators also have
the host rejection exit. The scope table above
governs disposal, asynchronous iteration and dynamic-import rejection.
The early `module-const` run cleared all three stop lines, and the first
release candidate cleared both memory lines. The owner excluded the two throttled
instruction pairs. After validation the machine was above the permitted load,
so counting pairs for the reviewed source are missing. Build a release from
that source for its quiet pairs and the owner’s six-root pass, which decides
the ceilings before any commit. All 45 value-flow roots, the runtime oracle
and the classified strict and token comparisons passed. The ruling and receipts are in [the V4f evidence](value-flow-exceptions-evidence.md).

**Owner status (2026-11-30): reviewed, committed as a checkpoint (`840aaa4`),
not accepted against the ceilings.** Run
`run-d4a4769b-d6af-4121-b4b4-3d9285c6b1c9`, two review rounds. Owner checks
on the reviewed bytes (tree `3181a811…`, release `4e92e6ae…`): all six
corpus roots keep their recorded answers, one of 9,962 earlier token
requests differs as expected (a thrown object's sinks complete at its
`catch`), the upstream sweep is unchanged and the complete Rust suite passes
(`vrun-e3ca5e0c`). Cost, on alternating `module-const` pairs against the
V4h-2 binary on a slow machine: 393.5 and 397.7 G against 362.6 and 369.8 G,
and peaks of 6,954 and 7,033 MB against 5,894 and 6,116 MB; at near-normal
speed 390.7 G, 62.9 s and 6,720 MB, about 5.0 GB of growth against
4,832 MB.

The cause, from the owner's census of the reviewed source:

- Edges 16.91 M before V4f, 18.28 M on the first candidate, 24.47 M as
  reviewed; values in thrown slots 383 k then 1.81 M; `watches.owner_parts`,
  `held_escapes` and `direct_escapes` doubled.
- The rejection edges are not the cost: 40,831 pairs of an `await` or async
  `return` and an async result exist, and 26,365 of 28,535 such sites see
  one result.
- 436 escape hubs have 1,000 or more outgoing edges, 3.58 M together. The
  largest are instances of project error classes (`throw new
  PersistenceError(…)` in `src/lib/state-store`), each with about 19,480:
  8,956 to other hubs and 10,519 to unknowns. A thrown object that travels
  up the call graph is linked to every exit it passes (async functions,
  uncalled exports, files, escaped functions): objects times exits. The
  first candidate had 81 such hubs at 5,045; review round 1's fix, which
  routes the rejection of every async result, lets the hot thrown slots
  reach the rest.
- Bounding the async results followed per `await` at 8 removes 5,634 pairs
  and 2.9 M edges and leaves 3.3 M above the first candidate.

Next: a cost correction as its own reviewed increment (V4f-c), which keeps
the routing and changes how a thrown value's leaving the project is
represented. Scripts and runs: `.cc/temp/perf-investigation/v4f-spike-*.py`,
`v4f-review-census`, `v4f-spike-cap8`, `v4f-fanout` (local).

**V4f-c first-candidate status (2026-11-30).** The shared thrown exit reduced
the solved graph from 24.47 M to 18.38 M edges and the line-421 error’s hub
from 19,475 outgoing edges to 1,595. Two qualifying alternating pairs
exceeded the V4f-c limits by 7.180 G instructions and 384.426 MB peak on
their means. The solved census exceeded its limit by 98.305 MB. The owner froze the first
candidate at this gate. The [exit census and release
receipts](value-flow-exceptions-evidence.md#v4f-c-first-candidate-november-30)
record those measurements.

**V4f-c frozen-source investigation (2026-11-30).** Solving accounted for
17.483 G of the 18.608 G marker-build increase. Compact property records
brought peak and census below baseline and left instructions 8.324 G over
the stop line. Decided-only rejection cleared all three cost limits and
lost a runtime-reachable payload. The owner then measured all six roots with compact records. [Measurements and answer witnesses](value-flow-exceptions-evidence.md#frozen-source-cost-investigation-november-30)

**V4f-c finish ruling (2026-11-30).** On its own, the frozen candidate
(`166ec5f0…`) measured +19.180 G instructions, +298.305 MB solved census
and +534.426 MB peak against stop lines of +12 G, +200 MB and +150 MB.
The owner accepts it against the charter ceilings only together with the
compact records. All six roots on those bytes (`0300508d…`) preserved their
answers within 384.0 G, 59.8 s and 4.3 GB growth. The next reviewed
increment owns the compact layout and defined failures for index or state
overflow. The 3,144 strict requests matched byte for byte. The token sets
changed only external exit or storage unknowns in 32 requests. All 1,037 corpus catch
bindings kept their known origins, and the 24 exception oracle observations
passed by origin. [Ruling and validation](value-flow-exceptions-evidence.md#v4f-c-acceptance-boundary)

**Owner status (2026-11-30): V4f-c reviewed and committed as a checkpoint
(`480fdf6`).** Run `run-c901be9d-241b-47b4-b0c5-f7416813cf54`, one full
review round, both reviewers passing. V4f (`840aaa4`), V4f-c and the compact
property-lookup records (V7j, next) are accepted together, on the owner's
checks of the final bytes: release build, six roots on a quiet machine,
token differential, upstream sweep and the complete Rust suite. Until then
neither checkpoint counts as accepted. After them the interim time ceiling
has under 1 s left on every root; an increment that adds solver time needs
time work first or the user's decision.

- **Moves:** row 7 to the Part V `throw` row. That brings in:
  - per-function thrown slots and their handler owners, so initializers
    reach the `new` site (P27);
  - rejection routing at `await` and at async `return`;
  - the escape of every async function's thrown slot.
  Disposal scopes retain the deferral at their first declaration. Async
  iteration and dynamic-import rejection retain their previous treatment.
- **Red:** `tests/value_flow_exceptions.rs` (new). It covers:
  - `throw`/`catch` across functions;
  - a throw inside a callback escaped to an external call, which escapes at
    that call;
  - rejection through `await` and through `return p` in a relay (P23);
  - an unawaited rejection reported at the async function (P23);
  - the existing located disposal deferral for `using` and `await using`;
  - a field initializer's throw reaching the `new` site (P27);
  - a `catch` that receives only the throws its `try` can reach;
  - a module top-level throw.
- **Tests that change:** the interim `throw` and `catch` cases in
  `tests/value_flow_located_deferrals.rs`.
- **Shapes:** L6.
- **Validation (V4a–V4f):** each new or changed file, explicit single-file
  runs; `tools/value-flow-oracle.test.mjs`; the six-root corpus diagnostic.

#### V4g. Selection roots

Selection obligations that V4d's review recorded without blocking (owner
ruling 6, `ruling:bc2abbc3`, point 4). Each answer below is sound, partial
or a field's own answer, but not the answer a selection of the name could
give. V4g decides them; none is a V4d acceptance criterion.

- **Withdrawn by owner ruling 5** (a value a read finds only because the
  program deleted a member or rewrote its owner's prototype is not the
  member declaration's):
  - review round nine: selecting `A` for sinks omits the construction a
    prototype-supplied constructor reaches:

    ```ts
    function zero() { return 0; }
    function C() {}
    enum E { A = zero() }
    delete (E as any).A;
    (E as any).__proto__ = { A: C };
    const picked = E.A;
    new (picked as any)();
    export {};
    ```

    `--at` the `A` of `A = zero()` (or `--name E.A`) `--sinks` answers E's
    field `A` and `picked`, not `new (picked as any)()`; selecting `picked`
    reaches it.
  - the same through another receiver, `const child = { __proto__: E };
    const picked = (child as any).A;` in place of `const picked = E.A;`.
- **The own name of a declaration merged in from an ambient namespace**
  (listed under ruling 3 point 5):

  ```ts
  declare namespace H { let hook: unknown; }
  namespace H { export const other = 1; }
  (H as any).hook = { tag: "stored" };
  const viaHook = H.hook;
  export {};
  ```

  `--at` the `hook` of `let hook` answers `partial` with `external_code` at
  the name in both directions, while `--sources` at `H.hook` gives the
  stored object: the ambient declaration emits nothing, so selection keeps
  the external fallback.
- **Direction check, shared with the pre-V4d baseline** (owner ruling 6,
  point 1; 20 tokens of the token differential, every answer identical to
  the baseline's, so V4d keeps them): `--sources` reports an
  `external_code` unknown at the expression while `--sinks` is `complete`
  with nothing, because the expression's value goes nowhere:
  - an intrinsic read used as a key,
    `const box = { [Symbol.iterator]: 1 }; export {};` at `Symbol`;
  - a call statement of an external function,
    `declare function outside(): any; outside(); export {};` at its `)`.

  Such an answer is sound (nothing reads the value) but cannot say so
  apart from an unknown elsewhere; V4g decides whether sinks report the
  expression's own unknown.

### V5. External boundary and unsupported forms

*Thesis: every escape, external entry and uncalled export is a located
unknown, and no result claims completeness across them.*

**V5 status (2026-11-30).** The corpus-scope proof passed with 32 final-answer cases and a library test combining L1–L13 in one project at three sizes. Four isolated one-line mutations made the corresponding reason assertions fail. The review added exact span checks, checks for spurious concrete paths, external construction at the declaration of a subclass with an implicit constructor, trap keys, uncalled returns, catch entry without an examined throw, async-generator exits, iteration patterns and spreads, literal imports and component JSX. It corrected the summary escape of a non-awaited dynamic import and the external iterator lookup of an escaped project array. The second review showed that an escaped promise’s resolution reports the escape in `--sinks` only. It also pinned per-use external reads, one exit across an async throw chain, explicit `super(message)` arguments and receivers, and `yield*` delegation. The call-argument spread, multi-child fragment and separate JSX key cases also pin their own boundary sites. The two pre-change corpus answers each reach 220 external sites and eight full slots. The table corrections, differing selector directions, validation receipts and cost measurements are in [V5 evidence](value-flow-unknowns-evidence.md).

Status (2026-11-30), V5 accepted, commit `95df3c8`. Run
`run-761e426d-4e15-40ff-b0a6-3f661ac43013`, four review rounds. No
production code changed (the solver file changes only in its test module),
so the owner's corpus, token and sweep checks were not repeated: the run's
strict (3,144) and token (13,622) comparisons are byte-identical to
`deaeb3f`, and its format, lint, library, 46 value-flow roots and runtime
oracle pass. The complete Rust suite next runs with V6's owner checks.

- **Depends on:** V4.
- **Owns:** `value_flow/solve.rs` (escape propagation, export reachability),
  `value_flow/facts.rs` (unknown classification), `value_flow/search.rs`
  (unknown collection).

**Amended 2026-11-10 (located unknowns).** V4a and V4b already move every
family to its local treatment. V5 is the end-to-end proof of the revised
unknown table. Its red file asserts each table row's **site and reported
direction**, and that the selected flow reaches nothing else. The
`__proto__` getter, setter and literal are final in V4a and V4b, not here.

- **Red:** `tests/value_flow_unknowns.rs` (new) with
  `fixtures/value-flow/unknowns/`. It covers each row of the revised unknown
  table:
  - library calls such as `items.map(cb)` and `JSON.parse`, lib globals and
    unresolved imports;
  - escape-induced field writes, including an escaped object whose field is
    read many statements later beside unrelated external calls;
  - escaped functions' parameters, and a callback retained at one call and
    invoked at another, reported at its escape site only;
  - an uncalled exported handler `export async function GET(req)`;
  - an exported class never constructed inside the project (constructor and
    method parameters);
  - an exported object of handler methods and an exported array of handlers;
  - stores into external values (`req.user = user` on an external request,
    `globalThis.cache = map`, `process.env.KEY = v`, `module.exports = f`),
    and a store into a built-in through a received value, which reports the
    stored value at the store and nothing at other objects' reads;
  - classes extending external bases (an `EventEmitter` subclass's handler
    parameter, an `Error` subclass's overridden `toString`, a missed read
    through the external base);
  - a lookup through an escaped class prototype on a second, never-passed
    instance;
  - a script-global binding replaced by another script;
  - an export also called inside the project (complete, with all three
    assumptions: `closed_project`, `unmodified_builtins` and
    `source_semantics`);
  - `catch`; external and in-universe thenables at `await` and at an async
    `return`; non-array iteration;
  - generators, decorators, `eval`, `arguments`, `new.target`,
    `import.meta`, `__proto__`, non-literal `import()`, and JSX in a `.tsx`
    file;
  - the "types are not identity" example;
  - a complete result whose absence is a definitive no-path;
  - the generated `o.a` example of Part V (L1), `complete`.
- **Tests that change:** none beyond the new file; a change elsewhere is a
  regression to explain.
- **Shapes:** L1–L13 together in one generated project, asserted linear.
- **Validation:** the new file; `tools/value-flow-oracle.test.mjs`; the
  six-root corpus diagnostic, with the unknown distribution by reason that
  C-V1 later extends.

### V6. Call/return pairing

Implemented in the witness search for ordinary project calls, methods,
constructors and modeled array callbacks. The strict comparison removed nine
results. The token samples removed 19 results and changed one kept witness.
The final paired measurements on module-const, class-returns and observe-target
ranged from −0.67 G to +0.66 G instructions against the accepted release.
All six corpus answers retained their results and unknowns. Predicate-mode
awaits the owner’s quiet measurement. The [matching evidence](value-flow-matching-evidence.md)
records the individual comparisons and rulings on thrown exits and quiet runs.

Status (2026-11-30), V6 accepted, commit `290a6f3`. Run
`run-31847eed-6185-40cc-bc94-5d7c17a68216`, one full review round, both
reviewers passing. Owner checks on the accepted bytes (tree `d74ef677…`):
all six corpus roots keep the answers recorded after V7b, in 382 to 387 G
instructions (ceiling 400 G) and 60.5 to 63.4 s at a processor limit of 100
and a load of 2.7 to 2.9 (ceiling 65 s), with peaks of 5,882 to 6,092 MB,
which is 4.2 to 4.4 GB of growth (ceiling 4,832 MB). `predicate-mode` reads
382 G, which closes the open measurement. The token differential differs
from V7j's records in 13 of 9,962 requests: 19 results removed, one kept
witness changed, nothing gained, as the run classified. The upstream sweep
is unchanged. **The complete Rust suite was not run on V5's and V6's
bytes**: work paused here for a move to another machine, and the suite is
the first step there (it last passed on V7j, `vrun-03319d77`).

*Thesis: a path that enters a function through a call returns only to that
call.*

- **Depends on:** V5.
- **Owns:** `value_flow/search.rs` (two modes, summaries, local/global
  classification), `value_flow/facts.rs` (captured-binding and arrow `this`
  facts).
- **Red:** `tests/value_flow_matching.rs` (new): the wrapper example reports
  only its own caller's origins; nested wrappers; recursion through a summary;
  a path through a field or captured binding returns to every caller (sound
  loss of context); dispatch through a parameter (`F(cb)`) still combines
  callers, as the design states; backward mirror cases. Tighten the V1
  wrapper row in `tests/value_flow_basics.rs` to the paired answer in the same
  task.
- **Validation:** the new file; `tests/value_flow_basics.rs`;
  `tools/value-flow-oracle.test.mjs`.

### V7. Measurement, representation and budget

*Thesis: the finished implementation fits the envelope, and the budget is set
from evidence.*

- **Depends on:** V6, P2, P3.
- **Measure** the C-V0 root set with the complete implementation, both
  directions, direct mode: phase times (facts, solve, search), counts
  (origins, slots, edges, solution entries), peak RSS, outcome and unknown
  counts. Throwaway script under `.cc/temp/`; report and binary hash in the
  evidence document.
- **Gate:** each query ≤ 30 s direct, and request peak memory ≤ 2 GiB above the
  loaded project's footprint. If either fails with the plain representation
  (sorted `u32` sets with difference propagation), apply cycle collapsing in
  the solver once and re-measure. If it still fails, stop phase V and return to
  design; do not ship a narrowed universe.
- **Budget rule:** `Limits` gains `value_flow_entries` and `value_flow_edges`;
  each default is the smallest power of two at least 4× the maximum measured
  over the root set, provided the implied worst case (4 bytes per entry, 16
  per edge, plus the measured overhead) stays ≤ 2 GiB; otherwise the gate has
  failed.
- **Red/green:** `src/project/semantic/resources_tests/value_flow.rs` (new) with
  small test limits through `worker_with_limits`: just under, at and over each
  limit (`ValueFlowLimit` with counts at over; a flat 40,000-element array
  literal and a long assignment chain stay under realistic limits).
  `src/analysis.rs` gains `SemanticErrorKind::ValueFlowLimit` /
  `value_flow_limit`; `cli::delivery::failure_code` maps it to 1.
- **Validation:** `cctl validate run test --queue-if-busy --require-match -- src/project/semantic/resources_tests/value_flow.rs`.

*Amended by the user on 2026-11-30: the budget rule, the two `Limits`
fields and `ValueFlowLimit` above are dropped, and the process watchdog is
the only value-flow budget. The bullets above are kept as history; the
status entry "V7 closed" at the end of this section records the decisions
and what was delivered.*

#### Representation landed ahead of V7 (2026-11-14)

Three representation changes landed after V4b, so that later increments can
run the corpus diagnostic on a 16 GiB machine. None changes an answer or a
counted-work figure ([evidence](value-flow-representation-evidence.md)):

- **Edges own no text.** An edge is 32 bytes (it was 232). It holds 32-bit
  endpoints, an interned step handle and its filter. Producers describe a
  step with borrowed places and keys, or name the graph record that holds
  its location and key, so an existing step allocates nothing. Search makes
  the public `Step` only for a reported path.
- **Duplicate-edge index.** One entry per node pair, and later parallel
  edges are chained through the edges, so a pair with one edge allocates
  nothing.
- **Hasher.** Value-flow containers with integer keys use the crate's FxHash
  (`FastMap`/`FastSet`).

Every comparison request of V4b-5 is byte-identical, and so are all six
corpus answers. On the six roots, peak footprint fell from about 10.2 GB to
about 8.2 GB, wall time by 29–34% and retired instructions by 29–30%. These
are desktop diagnostics, not gate measurements.

V7 still owns:
- its measurement and gate;
- the `Limits` fields and the budget rule;
- the plain-representation decision (sorted `u32` value sets with difference
  propagation) and cycle collapsing;
- the node layout and the width of ids outside edges;
- attributing the remaining peak by phase;
- the leftovers the evidence lists: text hashing in step and node interning,
  location-keyed table lookups, whole-chain walks on duplicate edges,
  value-set clones per new edge, 8-byte adjacency ids and the 16-byte
  filter.

#### One unknown marker per reason (2026-11-23)

Design section 6's solution-entry bound now holds
([evidence](value-flow-markers-evidence.md), round 4). A slot holds its
modeled origins plus at most one unknown marker per reason. A located
unknown is a node, never a value: its own node holds its marker too, so no
solver table built from arriving values names one. Search recovers the sites
with one backward walk over edges whose sources hold the marker, which also
serves hub chains, selection projections and the marker guard. The
destructuring-helper shape is asserted linear.

Owner decisions:
- Answer `b574756f`, amended by ruling `43bb32f2` point 2: a built-in
  conversion hook's "any string" is keyed by the hook's own lookup site
  (`Solver::builtin`), and the hook call is entered when it was before
  markers.
- Ruling `43bb32f2` point 1: where the old code compared two unknowns, both
  branches apply, for `super` reads and stores.
- Ruling `e3cbfeb6`, replacing answer `ba104be7`'s message rule: every
  unknown at a location and reason reports the winner of a fixed message
  precedence (`MESSAGE_PRECEDENCE`, owner `Graph::offer_message`), whichever
  rule offers first. On the 752 recorded observations where messages
  compete, it differs from the pre-change message in 72, and no order
  differs in none.

Permitted differences from the pre-change binary:
- A built-in stored on the key is an ordinary unknown hook (any key). It
  changes no measured answer, because the key escapes at the hook call.
- A chain candidate equal to the receiver's marker applies both branches
  (ruling `43bb32f2` point 1, extended by ruling `848e89e6`). An answer may
  gain everything the added transfer reaches: located unknowns, results and
  destinations, and change from `complete` to `partial`. It never loses one.
  This occurs in 81 of review round 2's `super` requests; 11 `--sinks`
  requests gain destinations, listed in the evidence.
- Messages are precedence winners: 36 strict requests (36 messages) and
  35 of the token differential's (36 messages), each listed in the
  evidence. Ruling `848e89e6` keeps the order; no claim is made that it is
  the best by any measure.

No comparison request differs in outcome, results, or unknowns by reason
and location except under the second item, and none fails with `Internal`.

Obligations recorded under the review bound (ruling `848e89e6`), for V7:
- The doc comment on `MESSAGE_PRECEDENCE` (`graph.rs`) says the order has
  the fewest message differences on the strict and token sets. Ruling
  `848e89e6` claims nothing about it being the best. The comment should
  state the measured 72 of 752 observations instead; rewording it is a
  source change, left out of round 5 so that candidate 4's checks stand.
- `review-replay.mjs` cuts a layer-1-differing request's outputs at
  3,000 characters. That cut four of review round 2's records (`nested_A`
  `--sinks` at 3:83, 3:89, 3:109 and 3:115), which the evidence compares
  from the reviewer's whole records instead. The next replay should keep
  whole outputs. Done in HK (2026-12-03): the script keeps them whole.

V7 still owns everything listed above, the self-spreading accumulator
(copy work about *n*³ with no unknown), and the real-origin solution and
lookup cost that keeps `module-const` past 600 s.

#### The owner part of a property access runs once per owner (2026-11-23)

A solver complexity correction with unchanged answers
([evidence](value-flow-owner-sharing-evidence.md)). The part of a property
access that names only the operation and the owner it visits now runs once
per (operation, owner) and owner state (`Watches::owner_part`). That covers
reads of the owner's field, unknown-key field and built-in member, a JSON
value's reads, and an escaped owner's key escape and R8a edges. The owner
part runs again when a replay of the pair forgets it. Whatever needs the
receiver still runs once per (operation, receiver, owner). The link to an
initialized backing runs once per operation, backing receiver and
declaration (`Watches::backing`), so a backing fixed to a class is linked
once for all its derived classes; it is never forgotten, because an
initialized backing slot never changes. Every strict and token-differential
request equals the pre-change binary in all three layers, and edge creation
order is unchanged. On `module-const`, link calls inside the exact accesses
started by dynamic lookups fell from 62.8 M to 17.8 M at the same worklist
tick, but the root still ends at the 600 s deadline.

Left for V7, with the cost above:
- the receiver part of each started exact access (`first`, watch
  registration);
- the dynamic key iteration;
- the replay schedule, which replays every-name watchers once per queued
  public change of their owner.

#### A dynamic lookup walks an owner's keys once per operation and owner (2026-11-23)

A solver complexity correction with unchanged answers
([evidence](value-flow-dynamic-walk-evidence.md)). A dynamic-key load or
store keeps one walk per (operation, owner) (`Watches::take_walk`). The
walk holds each key's child, and which children's accesses have a receiver
part: an accessor, the owner's arbitrary-key descriptor for a load, or a
key a store does not skip on every receiver.

A fresh walk runs every child. A later receiver runs only:
- the children with a receiver part;
- the children of the names a replay marked as changed.

A replay marks each walk once, however many receivers the operation has
(`Watches::forget_and_mark`). A name the owner gains joins the walk at the
next visit, found at the end of `Graph::public_order` in constant time. Its
child runs then if it has a receiver part, and otherwise at the replay of
its own named public change. On an escaped owner the first own and the
first inherited visit each run every child, for R8a's owner parts. A change
of every key resets that.

So a receiver that needs nothing per key does no per-key work. The
operation's own parts still run once per (operation, receiver, owner):
`first`, its watch, its prototype walk, its arbitrary-key descriptor calls
and R8a's transfer. `__proto__` and a store's keys of the receiver's kind
are decided at each visit.

Every strict and token-differential request equals the pre-change binary
in all three layers. The 15 fingerprint programs give the same graph in the
same order with sharing as with every key walked on every visit. Two
existing shapes' worklist steps fell from quadratic to linear, and they now
assert them.

On `module-const`, the counters before the change found:
- 141 M child accesses from dynamic lookups after minute 8;
- 0.1% of them first for their (operation, owner, key);
- none adding an edge or a call while its owner part did not run;
- no key with a descriptor.

The first candidate's release binary still ends in `SemanticDeadline` at
900 s (3.39 T instructions, 12.5 GB peak). In its counter window from 127 s
to 282 s:
- a dynamic run visits 1.7 keys, against 87 before;
- processing popped exact and dynamic lookups took 73% of wall time;
- 99.8% of the dynamic runs repeat a lookup that already ran;
- each public change pushes 15.8 lookups.

Left for V7, with the cost above: the replay schedule.

Review advice recorded for V7 (owner ruling 1 of the key-walk run; not
blocking):
- `a_change_on_a_shared_prototype_after_its_receivers_reaches_every_read`
  (owner-sharing run) builds its late key by awaiting one async function
  three times. Every call of one async function shares its result, so the
  key may arrive in the same round as the receivers, and the test may not
  be late. The key-walk run's late tests now use three distinct async
  functions and assert a visit that finds a new name; that test's read is
  exact, so it needs its own check.

#### Solver-core cost 1: per-arrival overhead and value sets (V7a, 2026-11-24)

The first solver-core increment. Every answer is unchanged
([evidence](value-flow-solver-core-evidence.md)). A counter run on
`module-const` supported the reading of the V4p-1 profile:
- 38.6% of the 73.7 M arrivals reached a slot with nothing registered;
- the 28 M arrivals at a slot with outgoing edges copied its edge list,
  357 M ids in all;
- dropping the graph took 11 s.

Two changes are kept, each measured on `module-const` before the next:
- **An arrival costs what is registered on its slot.** `Marks` records which
  per-slot tables hold work for a slot, including the `super` lookup bases,
  which every solver reader takes from that one table.
  Only `SlotTable`'s changing operations set it, so every registration path
  marks its slot, and each table checks its own mark. An arrival reads only
  the marked tables and copies no edge list: lists only grow, so it reads
  them by index. −11.1% instructions.
- **Value sets.** `ValueSet` replaces `BTreeSet<Id>`, in the same ascending
  order. It keeps up to 3 values in place, up to 256 in a sorted vector and
  more in a B-tree, as 32-bit ids. −4.0% instructions and −1.28 GB peak.

Teardown was measured and reverted. Skipping the free on the direct CLI path
needs a switch in the library's public session API, through which a library
caller would keep one graph per request. Freeing still takes 7 to 8 s at
exit (11 s before the value sets).

On `module-const`, changes 1 and 2 took 614.6 G instructions against the
pre-change binary's 720.0 G, with a 10.38 GB peak against 11.62 GB. The
final bytes took 618.4 G (−14.1%) and a 10.37 GB peak, with the same
answer. The strict 3,144-request set and the
9,962-request token sample are byte-identical, and so is every counted-work
line of the existing scaling shapes, the ignored one included. No
distribution surface changes. No claim on the 30 s or 2 GiB limits.

Owner ruling 2 (2026-11-24): the registration tests of DefaultReceivers,
DefaultValues, BuiltinHooks and KeyHooks compare the solved graphs of two
solves, because no answer was found to depend on their arrival work. That
search is input for V4p-2, which removes the conversion and key hooks.

Left for later V7 increments, with the counts in the evidence:
- 68% of values sit in the 34 K slots that hold more than 1,024;
- unfiltered cycles join up to 21.8 M values, the largest group 1.24 M
  slots; single-source chains add 7.8 M;
- teardown at exit;
- value-set clones per new edge and per snapshot;
- node layout and adjacency width;
- a variable assigned *n* times costs about *n*² (third review), before and
  after this increment; no scaling test names it;
- inline the mark check of `initialize` (fourth review): an `#[inline]`
  guard over an out-of-line body keeps the check in one place for all
  three callers and lets an arrival at an unmarked slot skip the call
  again. The reviewer estimates about 27 instructions per arrival, +0.5%
  to +2.3% on three programs and about 2 G of `module-const`'s 618 G.
  Owner ruling 3 left this for the next solver-core increment.

**V7a accepted (2026-11-24), commit `f96e33a`.** Run
`run-ecfff39d-9ad7-4b87-ac25-35d02a8754dd`, five candidates, bounded review
after four failed rounds. Owner checks on the accepted bytes (release
`6d442bbd…`): all six corpus roots give the answers recorded after V4p-1
(`.cc/temp/v4p1/corpus-answers/accepted-*.json`), at a 10.4 GB peak; the two
roots measured while the machine was quiet took 623 and 636 G instructions.
The token differential is byte-identical to the pre-change records, and the
upstream sweep is unchanged (11,657 units, no `Internal`).

**Owner spike (2026-11-24): a cap on value-set size.** With values beyond
256 per slot dropped, all six roots give their recorded answers in 323 to
331 G instructions, about 62 s and 8.5 GB each; at 1,024 `module-const`
takes 476 G, and at 64 it loses one unknown. A design that leaves one
located unknown in a slot that fills up changes answers on ordinary code,
so it waits for the user's sign-off. Record:
`.cc/temp/perf-investigation/value-cap-spike-notes.md`.

#### Solver-core cost 2: the value-set limit (V7b, 2026-11-25)

Adopted assumption 7 (signed off 2026-11-24), implemented with a located
unknown ([evidence](value-flow-value-cap-evidence.md);
[design](flow-design.md#examined-universe)):
- A slot counts its values other than markers against `VALUE_LIMIT` = 256,
  whose one owner is `Graph::admits`.
- The value that would exceed it makes the slot full: one
  `too_many_values` unknown at the slot's location, whose marker the slot
  holds. The values it holds stay, and markers are always taken.
- A value that arrives at a full slot is not stored. It reaches the slot's
  unknown through `Solver::reach`, the code a value reaching an exit
  unknown already took, under the new reason: an object that escaped only
  there is not external, and its class's methods are entered with the
  unknown.
- An operation that meets the marker (a call, read, store, call spread,
  iteration, `await`, field initializer) relays to the full slots behind
  its operands, which an answer names instead of the operation.
- Any walk through a full slot names it. A path carries the root's values
  still alive past the full slots it crossed: results must hold one, and
  `--sinks` stops where none is left. A view of a full slot names it. A
  query never fills a slot.

**Measured before the implementation.** A throwaway build of the honest
treatment at 256 took 337.6 G instructions on `module-const`, 5.1% more
than the silent drop's 321 G, with the recorded answer: 2,365 slots filled
and 1.35 M arrivals were turned away. Limits 128, 512 and 1,024 took
346.6 G, 392.7 G and 476.9 G. 256 is the cheapest; that build named fewer
full slots than the final rule does.

**Reviews.** Round 1 (seven blocking findings on candidate 1): witnesses
that crossed the cap, operations that named themselves or external code,
views of full slots answering `complete`, unchecked equality under and at
the limit, a scaling test that allowed replay. Round 2 (eight on
candidate 2): a query filling a slot, a getter, a merged callee, a mixed
argument, a marker stopped with a refused value, a false Proxy trap on a
key, an `await` that named itself, and search cost that turned 0.4 s into
a 60 s deadline. Round 3 (six on candidate 3): methods of turned-away
class instances never entered, because candidate 3 no longer exposed their
prototype; a value kept by one full slot and refused by the next still
listed past both; a false Proxy trap on a computed `delete`; a computed
field initializer naming itself; and two contradictory corpus counts in the
evidence. Each was fixed with a test that failed on the candidate before.

**Review round 4 (2026-11-25), owner ruling 1** (`d824ef58`): two
attempts to close the round, the review bounded from here. Fixed: the
witness search kept one state per exact set of the root's values still
alive, exponential in a chain of branching full slots; it now keeps, per
node, filter and reasons, the union of the values alive on the paths that
reached it (candidate 5). The second attempt (candidate 6) fixed the one
blocking finding on candidate 5: past a full slot, `--sources` carried
every value the slot held, so a one-value root could gather hundreds at a
shared binding; it now carries only the root's values the walk's
restriction admits. The rest is recorded below as obligations.

**Results, candidate 6** (candidate 4's, with the two search changes). See the
evidence's "The corpus root" and
"Comparisons" for the numbers:
- `module-const` keeps every recorded result and unknown and adds
  `too_many_values` unknowns, full slots the selected flow crosses or that
  a relay on it stands for.
- The strict set and the token sample are byte-identical to the pre-change
  binary: none of their programs fills a slot.
- Requests on programs that fill a slot give the same bytes run to run.
  The review's class programs take about five times the pre-change
  instructions, 1.0 s to 2.4 s each (`bisect2`'s two requests 2.2 s and
  2.4 s), and the mixed program about twice; the
  escape treatment of turned-away instances and their classes costs it.
- Answers under and at the limit are byte-identical to the pre-change
  binary's on checked-in fixtures.
- Thirteen scaling shapes that funnel every receiver into one slot run
  below the limit; their lines at 64 and 128 equal V7a's. One shape's
  counts change at 256, where a slot fills. New counted tests show
  constant solver work beyond a full slot, linear search work through full
  slots and relays, and linear work for the third V7a review's assigned
  variable, which was quadratic.
- The new reason is on every agent surface.
- No claim on the 30 s or 2 GiB limits.

Left for the owner: the other five corpus roots, compared with the
recorded answers. Each may gain `too_many_values` unknowns for full slots
its walk crosses or its relays stand for.

Left for later:
- **A relay none of whose operands holds the marker** is reported at its
  operation; the operands are the slots where the operation met the
  marker, which a lookup through a prototype chain deeper than the
  receiver's own link does not record.
- **Programs that fill slots cost two to five times the pre-change
  instructions** on the review's shapes, in the solver's escape treatment of
  turned-away instances and their classes.

Obligations from review round 4 (owner ruling 1, point 3; not fixed in
V7b). Each over-reports or mislabels on a rare shape; none answers
`complete` where a full slot cut the selected flow:
- **A witness can report an unknown that only a turned-away root value
  reaches on its path** (review 4, finding 1): an extra unknown, no missed
  flow. Program: `pass(v)` keeps 256 plain objects with a data field `tag`,
  `x` among them; `mixed` holds `x` and a late `y` whose `tag` getter calls
  an external `inspect(this)`; `joined` is initialized with `y` and `x`,
  then `joined = pass(mixed)`, and `joined.tag` is read. `--sinks mixed`
  reports `external_code` at `inspect(this)`, because the getter edge's
  filter is tested against the root, which holds `y`, not against the
  values still alive.
- **A class a full slot turned away, or a derived class one of whose
  instances was, makes `super(…)`, lookups and calls on it report
  `external_code`** (review 4, finding 2, and its advice): the solver's
  existing treatment of an escaped derived class, with the wrong reason.
  Programs: local `Base` and `class Child extends Base` whose constructor
  calls `super(p)`; `take(v)` receives 256 objects, then `Child`; `new
  Child(payload)`: `--sinks payload` names `external_code` at `super(p)`.
  And `class Base { id: object = { base: 1 }; }`, `class Derived extends
  Base { name(): object { const mine = this.id; return mine; } }`,
  `keep(x)` called with 255 objects, then `keep(new Derived())`, and
  `new Derived().name()`: `--sources` of the second call's result is
  `partial` with seven `external_code` unknowns beside `too_many_values` at
  `x`. Remedies the review proposed: let the prototype link escape outward
  only, or relay a `super(…)` through the marker as other calls are.
- **A dynamic `import()` summary a full slot kept loses the namespaces it
  stands for in `--sources` downstream** (review 3 and 4 advice):
  `await import(spec)` reaches an identity helper before it fills; the
  concrete namespaces are report-only origins the root does not hold, and
  the search drops them past the full slot.
- **A witness through a join can show a path that did not carry the
  reported value** (review 4, second attempt, advice): `a(mixed)` carries
  only `x` and `b(mixed)` only `y` to one binding; both arrivals queue
  before it is visited, so the search keeps the union `{x, y}` with the
  later path. If the binding feeds two full helpers, one keeping only `x`
  and the other only `y`, both destinations are found, but one witness
  crosses a helper that refused its value. Keeping, per value, the
  predecessor that carried it would let each witness explain its
  destination.

**V7b accepted (2026-11-26), commit `a5ab87a`.** Run
`run-60db485a-3dce-47a9-b34c-55b7d0b04c46`, seven candidates, bounded review
after four failed rounds. Owner checks on the accepted bytes (release
`80ff1f99…`): each of the six corpus roots takes 329 to 334 G instructions,
57 to 61 s and 8.6 to 8.75 GB peak. `observe-target`, `gateway-returns`,
`predicate-mode` and `factory-deps` give their recorded answers;
`class-returns` and `module-const` keep every result and unknown and gain
the same eight `too_many_values` unknowns (the `deps` parameter at
`shared/route-resolution.ts:194:3`, `projects/resolver.ts:90:1`,
`state-store/accessors.ts:87:3` and five test stubs). The token differential
is byte-identical to the pre-change records and the upstream sweep is
unchanged; no upstream unit fills a slot. Recorded answers from here on:
`.cc/temp/v7b/corpus-answers/accepted-*.json`.

**V7c (2026-11-26): where a request's memory is; freeing after the answer
withdrawn.** Evidence: `docs/value-flow-memory-evidence.md`. No source
change ships.

**Freeing after the answer: withdrawn by owner ruling 1**
(`ruling:6e361147-a5e2-4d81-a1ca-cae3b778db99`). The brief required the
change and also required dropping it unless one wall-time pair fell. On a
swapping machine that pair could not decide a five-second difference.

The candidate (`.cc/temp/v7c/c1.diff`) is not a measured slowdown:
- **The prescribed pair** rose from 121.2 s to 134.2 s, but its runs started
  51 minutes apart.
- **A back-to-back second pair** fell by 19.1 s.
- **The RSS timelines** show the 7 to 8 s free phase leaving the request.

The evidence records the candidate, its measurements, the review's four
faults and the conditions for a later attempt:
- the wait falls outside the next request's watchdog and deadline, for the
  service and the library session alike;
- one guarded value, installed before collection;
- release where the answer is handed over;
- a timing gate decided on a quiet machine or a back-to-back pair.

No agent surface changes.

**Memory census, one counter build** (estimates below are from counted,
requested bytes):
- **Requested heap (measured):** 3.72 GB at the end of fact collection and
  7.76 GB at the end of solving. The table sums exceed the footprint growth
  by 1.17 GB and 0.67 GB; that difference is unattributed.
- **Footprint by phase:** 2.06 GB at load, 4.25 GB after facts, 8.83 GB after
  solving and after the search, and 1.75 GB after the free.
- **Already over the limit after facts:** the request is 2,189 MB over the
  loaded project when fact collection ends.
- **By group:**
  - nodes: 1.63 GB;
  - edges and adjacency: 1.64 GB;
  - storage and names: 1.16 GB;
  - location-keyed message maps: 0.67 GB;
  - steps: 0.58 GB.
- **What layouts might save (estimate):** compact nodes with side tables,
  flat `u32` adjacency, location and message ids, and compact steps, about
  2.8 GB of the 7.76 GB. About 5 GB would remain at the end of solving.
- **What 2 GiB needs:** layout alone does not look able to reach it. Reaching
  it means building fewer facts, only for code the selected flow can reach.

**Receipts:**
- `git diff --stat HEAD -- src tests fixtures plugins SHARED_AGENTS_BLOCK.md
  COMMANDS.md` and `git diff --stat a5ab87a -- src tests fixtures` both
  print nothing.
- Format passed.

**V7d (2026-11-26): compact nodes, rare data in a side table.** Evidence:
`docs/value-flow-node-layout-evidence.md`. Step 1 of the V7c census's
suggestions, toward the 4.5 GiB ceiling. Four candidates. Candidate 4 is
final:
- candidate 3 fixed the first review's five blocking findings;
- candidate 4 fixed the second review's, under owner ruling 1 (2026-11-26).

**The layout** has one owner, `value_flow/nodes.rs`, behind the graph's
accessors:
- **A node is 28 bytes and owns no heap block:**
  - a file text handle and two line and column pairs, each coordinate one
    less than the project's position owner produced, in 32 bits. That covers
    1 to `u32::MAX + 1`, every position of the largest input capture accepts;
    nothing converts positions;
  - a 16-bit kind index and the report byte;
  - one byte packing the role and a record flag;
  - a full `u32` record index, which reaches the last node id.
- **The rare-data table** holds metadata and an unknown's reason and message.
  Every node text, kinds included, is stored once in one request-local
  table.
- **Owner ruling 1 accepts the 32-bit limits:** at most 2^32−1 distinct texts
  and 65,536 distinct kinds. Past them a request fails, as with the graph's
  other 32-bit limits, rather than answering from a truncated table. Neither
  is reachable in practice:
  - 2^32 texts need tens of GB, beyond the request memory limit;
  - kinds are a closed vocabulary of code literals, a few dozen.

  Two tests start each counter near its limit.
- **Callers use accessors:** `report`, `set_report`, `is_unknown` and
  `reason`; `node_unknown` builds the public record on demand. The node is
  private, and the one test that reads `graph.nodes[node].report` gets a
  report view, not the node.
- **Steps' storage is unchanged from `a5ab87a`.**
- **From tsz's thin node** (`tsz-parser/src/parser/node.rs:35`): its shape.
  Not taken: its `u32::MAX` no-data sentinel, which aliases a valid index,
  per-kind pools, or flags.

**Answers unchanged:**
- the strict 3,144 requests are byte-identical to `a5ab87a`'s binary on each
  candidate, and the token sample's 9,962 on candidate 1, with 0 `Internal`;
- the 373 count lines, every scaling shape included, equal V7c's on
  candidates 1, 3 and 4;
- `module-const` gives the recorded answer.

**Memory, one census run at the end of solving** (candidate 1, counting
build, solver kept alive, against V7c's run A):
- **Requested bytes:**
  - the node group (array, metadata and unknowns) fell from 1,632 MB to
    525 MB, saving 1,107,119,471 B;
  - the whole census saved 1,107,119,451 B, because candidate 1's step file
    table grew by 20 B. Candidate 3 restores that table;
  - every other row is unchanged.
- **Footprint growth over the loaded project:** 393 MB less after facts
  (1,796 MB) and 1,262 MB less after solving (5,511 MB).
  - The footprint saving is about 150 MB larger than the requested-byte
    saving. Where that comes from is not attributed; the old layout's small
    allocations are one possible source.
- **Against the ceiling:** after solving the request is still about 0.68 GB
  over 4.5 GiB (4.83 GB).

**Plain `module-const` run, final candidate:**
- 334.12 G instructions, 57.73 s user, 12.03 s sys and 7.48 GB peak;
- against the pre-change 331.09 G instructions, 56.92 s user, 10.75 s sys
  and 8.67 GB peak, measured on a quiet machine.
- The peak is 1.19 GB lower. No instruction change is claimed: the
  pre-change binary counted 331 to 354 G under different load.
- No wall-time or 30 s claim is made.

**Before the next layout step,** count rare records by field. The table is
285 MB by capacity, and an unknown uses only 8 of a record's 68 B.

**Scope.** No behavior, output or agent surface changes. Edges, adjacency,
message maps, steps and storage are unchanged.

**V7d accepted (2026-11-27).** Run
`run-a5590898-1553-404b-a093-5563c28a2889`, four candidates, one owner
ruling (32-bit text and 16-bit kind limits accepted). Owner checks on the
accepted bytes (release built from tree `ff096315…`): all six corpus roots
give the answers recorded after V7b, in 321 to 327 G instructions, 53 to
56 s and 7.43 to 7.56 GB peak; the token differential is byte-identical to
V7b's accepted records; the upstream sweep is unchanged.

**V7e (2026-11-26): compact location maps and steps.** Evidence:
`docs/value-flow-map-and-step-layout-evidence.md`. Steps 3 and 4 of the V7c
census's suggestions, toward the 4.5 GiB ceiling. One candidate. Its first
check run failed to compile the non-test library, and that source was never
compared; every receipt is for the fixed source.
- **Binary of record:** after review, the release build and the token
  differential were rerun through `profile-run.sh`, as the increment
  required. The first build had called Cargo, and the first token run Node,
  directly. Every answer receipt holds on both builds.
- **Test order:** six of the eight new unit tests were written first. The
  place-key and repeated-message graph tests followed the code they cover.
  Their sensitivity was shown afterwards: the repeated-message test fails on
  `HEAD`'s code (599 allocations), and the place-key test fails when the key
  ignores the file, the start or the end.
- **Check script:** the script that ran the checks masked `cctl` failures,
  so the verdicts come from the saved receipts.
- **Strict comparison:** `compare-pre.mjs` records a differing answer and
  exits zero, so the strict verdict rests on its recorded counts: 0
  differing and 0 `Internal`.
- **Token sample:** the verdict rests on `cmp` of each part's outputs, all
  identical, and on 0 `Internal`.
- **Owner ruling 1 (2026-11-27, `ae7ba752`):**
  - the demonstrations of the two late tests meet criterion 5's purpose;
  - from here on, criterion 5 reads "each new test is shown to fail without
    the behavior it pins";
  - `profile-run.sh` was required only for the corpus requests.

**The layouts,** each behind the graph's existing operations:
- **Location maps:** `messages` and `boundary_sites` key on the nodes'
  20-B `Place`: a file handle into V7d's one text table and two 32-bit
  points. They own no file name.
  - Each message slot is a handle into that same table, so a text is stored
    once.
  - Offer order and message precedence are unchanged.
- **Steps:**
  - parts of 32 B, down from 64 B;
  - an open-addressing index of 4-B handles, at most half full, which
    stores no copy of the parts. The same step gets the same handle, and a
    lookup allocates nothing.
  - Not 24 B, because a step's index and key are independent.
- **Unchanged:** the steps' file and key tables, and the rare-data record.
  Splitting unknown-only records would change an existing test's assertion.
  The census counted them for a later step: 1,191,484 of 3,166,286 records,
  an estimated 126 MB.

**Answers unchanged** against V7d's accepted binary:
- the strict 3,144 requests and the token sample's 9,962 are byte-identical,
  with 0 `Internal`; the token runs went through the wrapper;
- V7d's 377 count lines are equal, every scaling shape included;
- `module-const` gives the recorded answer.

**Memory, one census run at the end of solving** (counting build, against
V7d's census):
- **Requested bytes:** the location maps fell from 671 MB to 130 MB and steps
  from 580 MB to 173 MB. The census sum fell by 947,969,084 B, and every
  other row is unchanged.
- **Footprint growth over the loaded project:** 1,895 MB after facts and
  5,052 MB after solving.
- **Not under the ceiling:** after solving the request is 220 MB over
  4.5 GiB (4,832 MB), and 275 MB over measured from the freed base.
  - The loaded-project baseline was about 242 MB lower than in V7d's run,
    with load code unchanged and equal live bytes after freeing. Growth
    figures over the load phase move with it.
  - The footprint at the end of solving fell by 700 MB, less than the
    requested-byte saving. That difference is not attributed.

**Plain `module-const` runs, final candidate:**
- **Binary of record:** 322.11 G instructions, 85.82 s user, 15.95 s sys and
  6.80 GB peak, at load average 8 to 17 from other work on the machine.
- **First build of the same source, quieter machine:** 318.13 G, 53.00 s,
  8.97 s and 6.77 GB.
- **V7d's final run:** 334.12 G, 57.73 s, 12.03 s and 7.48 GB.
- The peak is 681 to 711 MB lower. No instruction or wall-time claim is made.

**Next:** about 0.22 GB of growth remains above the ceiling.
- **First, settle the loaded-project baseline:** its 242 MB movement exceeds
  that gap, so a later claim of meeting the ceiling needs growth over both
  baselines, from more than one run.
- **Candidates:**
  - the unknown-only record table above (an existing test's assertion would
    change);
  - the steps' second file table, small;
  - V7c's step 2, adjacency and edges, estimated at 0.75 GB.

**Scope.** No behavior, output or agent surface changes, so no distribution
surface changes. Edges, adjacency, storage, name maps, watches, value sets
and fact order are unchanged.

**V7e accepted (2026-11-27), commit `361a98d`.** Run
`run-ab8170de-9865-43d1-8f15-585a262f1c29`, one candidate source, one owner
ruling on process findings. Owner checks on the accepted bytes (tree
`f1c3c89d…`): all six corpus roots give the answers recorded after V7b, in
315 to 319 G instructions and 6.74 to 6.82 GB peak; the token differential
is byte-identical to V7b's accepted records; the upstream sweep is
unchanged.

**V7f (2026-11-27): compact edges and adjacency behind one owner.**
Evidence: `docs/value-flow-edge-layout-evidence.md`. Step 2 of the V7c
census's suggestions. One candidate source, compared against V7e's
accepted binary.

**The owner and the ordering rule:**
- **One owner:** `edges.rs` holds the edges, each node's lists and the
  duplicate-edge index.
- **One way in:** the solver, `Graph` and the search add edges with
  `Edges::add` and read lists only through a `Walk`. No caller indexes the
  storage.
- **The rule, from `HEAD`'s code:** each node's edges are visited in creation
  order in both directions. A walk misses an edge added during it, as the
  arrival loop's `0..len()` range and `copy_outgoing`'s clone did before.
  `a_walk_misses_edges_added_after_it_began` pins it.

**The layout:**
- **Lists linked through the edges:**
  - a node keeps 16 B of list ends, with no heap block;
  - an edge is 28 B, down from 32: 32-bit ends, step, a filter packed into
    32 bits, and three links.
- **An origin filter's id** must lie below `u32::MAX − 13`, a checked
  failure like `narrow`'s.
- **The duplicate-edge index** is unchanged in behavior and in counted work.

**The layout not chosen,** one flat 32-bit store per direction, was built and
measured:
- **Requested bytes:** 823.3 MB, against 822.1 MB.
- **Plain runs:** it tied on instructions (313.8 and 318.1 G) and peak
  footprint (5.97 and 6.02 GB).
- **Census:** its footprint read 113 to 197 MB lower at equal live bytes.
  That gap is not attributed, and plain runs did not show it.
- **Why linked:** smaller by requested bytes and with no block allocator.

**Answers unchanged:**
- the strict 3,144 and the token sample's 9,962 are byte-identical, with 0
  `Internal`;
- V7e's 378 count lines are equal;
- `module-const` gives the recorded answer.

**Memory, three census runs at the end of solving:**
- **Requested bytes:** edges, adjacency and the index fell from 1,635 MB to
  822 MB; the census sum from 5,705 MB to 4,891 MB.
- **Growth under 4.5 GiB (4,832 MB) on every run, from either baseline:**
  - over the load line: 3,555 to 4,149 MB, at least 683 MB under;
  - over the freed base: 4,383 to 4,417 MB, at least 415 MB under.
- **The load line still moves:** about 621 MB of live bytes is present at
  the load marker on two of the three runs, and was not identified.

**Plain `module-const` runs, two alternating pairs:**
- **Instructions:** 316.46 G against 319.63 G (−0.99%) and 314.45 G against
  320.17 G (−1.78%), within the 2% bound.
- **Peak footprint:** 5.99 to 6.00 GB, against 6.66 to 6.72 GB.
- No wall-time claim.

**Tests:**
- **Nine owner tests,** each shown to fail without its behavior: red on
  `todo!()` bodies, then under seven mutants. A counted scaling test shows
  that adding `n` edges to one node is linear.
- **Existing tests:** the old edge-size assertion now reads 28. Three tests
  read edges through `filter()` and walks, with their expected values
  unchanged.

**After review (owner ruling 1, `341afa7e`, 2026-11-27).** Only test-only
code in `edges.rs` changed (`c3.diff`). The release binary, answers and
memory figures stand. Format, lint and the library root pass, as do counted
work's 378 lines.
- **Existing tests:** assertions about the replaced layout may change, with
  expected values otherwise kept. The four listed above are those
  exceptions.
- **The scaling test** now counts every walk step inside the owner. An
  append that finds the tail by walking fails it, with quadratic work
  (1.0 M to 64.0 M for `n` = 1,000 to 8,000). The candidate counts 6n − 2.
- **The size test** fails on an edge grown by one field (32 against 28).
- **V7e's census binary, rerun fresh:**
  - 4,741 MB over the load line, 91 MB under the ceiling;
  - 5,072 MB over the freed base, 240 MB over;
  - the candidate's runs are 654 to 689 MB below it on the freed base.

  Neither baseline is steady to better than a few hundred MB.

**Scope.** No behavior, output or agent surface changes, so no distribution
surface changes. Collapsing, value sets, storage and name maps, watches,
side tables and fact order are unchanged.

**V7f accepted (2026-11-27), commit `b051b26`.** Run
`run-159e49ed-1919-4f32-b402-07143156e3ee`, one owner ruling. Owner checks
on the accepted bytes (tree `8d62e3c5…`): all six corpus roots give the
answers recorded after V7b, in 306 to 311 G instructions, 47 to 50 s and
5.87 to 6.06 GB peak; the token differential is byte-identical to V7b's
accepted records; the upstream sweep is unchanged. With V7d and V7e this
meets the 4.5 GiB ceiling of request growth (charter version 12): 4,383 to
4,417 MB over the freed base on three census runs.

**V7g (2026-11-27): fact collection's time measured; files parsed ahead.**
Evidence: `docs/value-flow-fact-time-evidence.md`. This is the first time
step toward the 30 s limit. Candidate 4 (`cand4.diff`) answers the third
review (candidates 2 and 3 answered the first two); it is compared against
V7f's accepted binary.

**Measured before the change** (three pre-change timer runs; the category
split is from the two sampled ones):
- **Fact collection:** 15.06 to 15.87 s, on one thread.
- **Parsing files again**, with the capture's tables: 3.51 to 3.80 s (23 to
  24%), timed.
- **Sampled, of fact collection** (two sampled runs of the instrumented
  timer build; frames classified by their own demangled path):
  - graph mutation (`&mut self` methods) 24%, graph reads under 1%;
  - walking syntax outside graph calls at most 22 to 23%, of which 13 to
    14% is `Facts`' own frames, which also hold maps and unclassified code;
  - `Graph::define_key` counted once, in graph mutation;
  - locations 14%, releasing trees 1.5%, project queries about 1%.
- **Spread:** the slowest 10% of files take about 51% of the loop.
- **Separable:** only parsing. The walk interleaves with about 390 graph
  calls, and cross-file maps allocate nodes on first use.

**The change:**
- **One owner of request-time parsing threads,** `analysis::ahead`
  (`Ahead`). It starts its workers through `spawn_parsing_thread`, decides
  their maximum (2) and lookahead (8 files past the consumer's), and joins
  every worker before the pass returns. The rule that leaves a processor to
  the consumer, `analysis::parsing_workers`, is shared with load's captures.
- **A worker keeps its whole outcome** (`Built`), failures included, and
  `Source::syntax` decides on the request's thread (`Built::adopt`):
  - a tree, or a failure, built at the request's current depth before any
    stop is the request's;
  - a depth stop is met as the request's own;
  - anything else the request builds itself.
- **A worker's control** has the request's limits from its depth, and stops
  with the request's supersession and with the pass's end.
- **A worker stops at its next check:**
  - it checks at every grammar entry and every node of a capture's tables;
  - before each of the tables' passes over the tree, and every 4,096 nodes;
  - and every 64 KiB of the parser's UTF-16 table.

  In a test, workers ended 2 to 36 ms after an earlier failure, during a
  714 ms build of a later file, mostly freeing it.
- **Owner ruling 2 (2026-11-27):** a worker may still do a bounded step
  without a check: finish its token, the `await` search, and allocating one
  capture's tables, plus freeing what it built. That meets ac-3's "workers
  have stopped when a request returns". The review is bounded from here.
- **Two shared owners changed** (their own section in the evidence):
  - the parser's UTF-16 table checks the request every 64 KiB;
  - `Ast::walk`, which every operation uses, takes steps that no longer
    depend on a node's width (only on the number of open AST ancestors),
    with the same order.

  49 test roots ran on candidate 4 and 306 did not. The run owner runs the
  complete Rust suite and the navigation checks on the accepted bytes; if
  they fail, the walk change comes out in a follow-up.
- **A worker's panic** is not reported by the panic hook; the consumer redoes
  the item, and its answer is the request's. Tests record the case;
  candidate 3's debug assertion on it, which made it `Internal` in debug
  builds, is removed.
- **Unchanged:** file and fact order, node ids and the solver.

**Answers unchanged:**
- the strict 3,144 and the token sample's 9,962 are byte-identical, with 0
  `Internal`;
- V7f's count lines are equal;
- every `module-const` run gives the recorded answer, in the same bytes.

**Three alternating pairs**, each of four runs: the shipped pre-change and
candidate binaries, and their marker builds (the sources plus two
timestamps around fact collection, printed once). By owner ruling 1
(2026-11-27), recorded in the evidence, the marker builds measure the phase
and the shipped binaries the request. Rerun on candidate 4:
- **Fact collection** (marker runs): 14.76–14.91 s fell to 12.37–12.52 s,
  by 2.39 to 2.49 s on each pair.
- **The request** (shipped): 2.31 to 3.77 s faster, the 3.77 s at a load
  average of 7.2; still 43 to 44 s.
- **CPU** (shipped): total user plus sys rose by 1.5 to 2.6 s.
- **Peak footprint** (shipped): −209, +50 and −9 MB.

**The candidate's timer run, one against the six pre-change timer runs:**
- **Fact collection:** 12.69 s.
- **Releasing trees** is 0.06 to 0.08 s slower, outside the pre-change
  spread.
- **`Facts::file`** is 0.25 s above the spread in this one run, against
  inside it for candidates 2 and 3; candidate 4's walk is one possible
  cause, unmeasured.
- **Candidate 1's timers** had overstated the slowdown.

**Tests:**
- **Library level:** 18, at the request, unit and control level. They pin:
  - order under a slow first file;
  - the failing file's identity, without a second parse;
  - the depth limit just under, at and over it, and a tree built at another
    depth;
  - supersession mid-parse and shutdown, with thread ends observed;
  - an earlier failure stopping a worker on a large later file;
  - a stopped request leaving a large tree's tables at once, the UTF-16
    table checking as it goes, and a walk step not depending on a node's
    width;
  - a panic only a worker meets leaving the answer unchanged;
  - quiet worker panics, a JSON module in the pass, and the lookahead bound.
- **Through the watchdog** (owner ruling 3, 2026-11-27): three deadlines
  inside fact collection, on a project whose files are parsed ahead
  throughout it, each fail the query with exactly the deadline document a
  request without workers gives, the failure kind `SemanticDeadline`
  included. Thread liveness at the deadline exit is not asserted. The test
  fails with the watchdog's deadline disabled, and with a wrong kind.
- **Mutants:** each new library test, and the watchdog test, fails under at
  least one of twenty-one mutants. The shutdown test fails only under the
  mutant that leaves the pass's end out of a worker's control (the
  evidence's table says which).

**For later** (evidence, "What the measurement suggests"):
- releasing trees built elsewhere, the one row of the collecting thread's
  own work outside the pre-change spread, with three candidate causes; plan
  for 8 cores;
- per-node locations built with the tree (about 2 s);
- small files whose time does not follow their size.

**Scope:** no output, flag or service behavior changes, so no distribution
surface changes.

**V7g accepted (2026-11-27), commit `6a77f71`.** Run
`run-b7d51742-c3db-45d7-b29a-83323e13f051`, three owner rulings. Owner
checks on the accepted bytes (tree `30d14d6f…`): all six corpus roots give
the answers recorded after V7b, in 311 to 316 G instructions, 43 to 46 s
and 5.81 to 6.10 GB peak; the token differential is byte-identical to
V7b's accepted records; the upstream sweep is unchanged; the complete Rust
suite (`vrun-2b060629`, three platform skips) and the semantic check
(`vrun-d5199fec`) pass, which covers the changes to `Ast::walk` and the
parser's UTF-16 table.

**V7h withdrawn by the owner (2026-11-27): the answer before the free.**
Run `run-8910d40f-3b8b-4995-b80e-fe6e9809f2df` was cancelled after two
failed review rounds; nothing ships. What it measured and why it stopped:

- **The gain is smaller than estimated.** On three alternating pairs of
  marker builds, time to the answer fell by 3.50, 1.78 and 0.92 s; the first
  pair was taken while swap grew, and the others and the plain pairs put it
  at about 1 to 2.4 s of 43 s. The 5 to 7 s estimate dated from V7c, when a
  request peaked at 8.7 GB; after V7d to V7f it peaks near 6 GB and the
  free takes about 2 s.
- **The cost is structural.** The binary is a separate crate from the
  library, so a form that hands back a request's data with its answer
  cannot be visible to the binary and hidden from library callers. Three
  candidates tried a hidden public function (callers could hold the data),
  a public CLI entry in the library (it leaked data and could close a host
  program's files), and proposed compiling the library's sources into the
  binary a second time. The candidate touched thirty files.
- **If it is taken up again:** a public `ProjectSession::execute_then`
  that calls a deliver callback with the answer while the data is held and
  frees before it returns needs no switch and no second compilation. A
  failure's partial state should go through the request's value only for
  bulk state and its pending lists.
- Draft evidence and diffs: `.cc/temp/v7h/` (local).

**V7i (2026-11-28): margin restored under the ceilings, answers unchanged.**
Evidence: `docs/value-flow-margin-evidence.md`. Uncommitted; pre-change
binary `v4h1-accepted-release-tsparse` (commit `1115218`).

- **Where V4h-1's memory went:** censuses at the end of solving on
  `module-const`, of V4e-2's accepted source (run after review) and of
  `HEAD`. V7f's census is earlier, so V7f to V4e-2 spans V7g and V4e-2
  together, which added 58 MB. V4h-1 added 376 MB of requested bytes:
  - 218 MB is one capacity doubling of the duplicate-edge index
    (13.9 M → 16.4 M pairs, past 2^24 hashbrown buckets of 13 B);
  - `turned_away`, `into_unknowns` and `solver.external` doubled
    (+76 MB);
  - value sets grew 28 MB;
  - nodes and steps did not grow.

  Growth over the freed base on `HEAD` was 4,705 MB, 127 MB under 4.5 GiB.
- **What shipped, in the census's order:**
  - the index, private to `Edges`: edge ids with a one-byte tag, at most
    three quarters full, 5 B a slot (436 → 168 MB). It was not among the
    scope's candidates, and is as local and larger;
  - side-table records by kind, 8 B for an unknown, 40 B for metadata and
    68 B otherwise (285 → 101 MB);
  - steps' file table replaced by a `Place` in the step (0.69 MB);
  - token positions recorded on the parse-ahead workers in the walk that
    already computes each node's token span, read by `Facts::file`.
  Requested bytes fall by 453,675,028 B, reconciled row by row; nothing was
  dropped.
- **Memory:** three candidate census runs read 4,127 to 4,456 MB of growth
  over the freed base, against two `HEAD` runs of 4,705 and 4,862 MB. The
  fall is 249 to 735 MB by pairing: one pairing is 1.0 MB short of the
  250 MB target, the other five are over it. Every candidate run is under
  the ceiling, by at least 376 MB.
- **Time:** fact collection falls on three marker pairs, from 12.85 to
  13.38 s to 10.81 to 10.99 s. Against marker builds of the memory changes
  alone it falls 2.07 to 2.18 s, so the fall is the locations'.
  Instructions of the plain request fall 2.1% and 2.0% (367.1 → 359.2 G,
  365.6 → 358.4 G), and peak footprint falls 603 to 672 MB.
- **Answers:** strict set and token sample byte-identical, counted solver
  work equal (410 lines, headers split), and the `module-const` answer the
  recorded one, in the same bytes on every run.
- **Review round 1:** the worker tests now cover every line break, a BOM,
  two-unit characters and last positions, on worker-built trees and under
  a request's control, with an answer comparison on that fixture. Only test
  code changed, so the measurements stand.
- **Scope:** no behavior, output or distribution surface changes.

Status (2026-11-29), V7i accepted, commit `d3d7115`. Run
`run-0a809ff6-c336-4132-ac85-687f5602cf4c`, one round of fixes. Owner checks
on the accepted bytes (tree `eed13ea8…`): all six corpus roots keep the
answers recorded after V7b, in 358 to 362 G instructions and 54 to 56 s at
a load average of 2.5 to 2.8, with peaks of 5,800 to 6,089 MB. Over the
freed base of about 1.72 GB that is 4.1 to 4.4 GB of growth against
4,832 MB, a margin of 460 to 750 MB; the instruction margin is 38 to 42 G.
The token differential is byte-identical to V4h-1's records (9,962
requests), the upstream sweep is unchanged and the complete Rust suite
passes (`vrun-54ab81c8`). V4h-1 cost 44 G and about 500 MB, so V4h-2 is
measured as soon as its core works and stops for the owner if it crosses
its stop lines.

**V7j (2026-11-30). Compact property-lookup records.** The candidate stores
a 12 B key and a 16 B record behind `Watches`. Its six new tests cover
layout, state identity, forgetting and checked representation limits.
On `module-const` the census row fell by 335.544 MB. Two qualifying
alternating pairs showed a 529.797 MB reduction in mean peak footprint.
Mean retired instructions met the target (candidate minus baseline, −0.172 G).
Its magnitude was smaller than the repeat-run differences of 0.488 G on
the candidate and 0.600 G on the baseline. No behavior, output or distribution surface changed.
The common V4f / V4f-c / V7j acceptance gate remains the owner's pass on
the final bytes. See the V7j section of `docs/value-flow-margin-evidence.md`.

Status (2026-11-30), V7j reviewed and committed (`deaeb3f`). Run
`run-7edb2b07-7ff3-4e55-98d9-aabf497b5f64`, one full review round, both
reviewers passing. Owner checks on the final bytes of V4f, V4f-c and V7j
(tree `0d22efbc…`, release `384f2814…`): all six corpus roots keep the
answers recorded after V7b, in 381 to 386 G instructions (ceiling 400 G)
with peaks of 5,846 to 6,039 MB, which is 4.1 to 4.3 GB of growth over the
freed base (ceiling 4,832 MB). The earlier token requests are byte-identical
to V4f's records, the upstream sweep is unchanged and the complete Rust
suite passes (`vrun-03319d77`). Wall time is at the 60 s interim ceiling:
five roots read 59.1 to 59.5 s; `observe-target` read 61.8 s on the first
run after the build and 60.0, 59.0 and 59.1 s on three reruns at a
processor limit of 100 and a load of 2.7 to 3.1. Whether that is inside the
ceiling, and how the ceiling is to be read with no margin left, is the
user's decision; until it is made the three commits (`840aaa4`, `480fdf6`,
`deaeb3f`) are reviewed checkpoints.

**Accepted (user decision 2026-11-30, charter version 15).** The interim
time limit is amended: 400 G instructions per root is the binding measure,
and wall time is 65 s on a quiet machine, read as the median of three runs.
V4f, V4f-c and V7j are accepted at 381 to 386 G instructions, 59 to 60 s
and 4.1 to 4.3 GB of request growth. The user chose this over keeping 60 s
with time work before any costlier increment, and over a cap of 32 values
on thrown slots and `catch` bindings.

**V7 closed (2026-11-30): the watchdog is the value-flow budget.** Evidence:
[value-flow-budget-evidence.md](value-flow-budget-evidence.md). The user
re-scoped V7 on 2026-11-30, after a Fable 5.2 consult, with four decisions
that amend this section and the design:

> 1. No value-flow count limits. `value_flow_entries`, `value_flow_edges`,
>    `SemanticErrorKind::ValueFlowLimit` and the reason `value_flow_limit`
>    are dropped from the plan and the design. The process watchdog in
>    `src/process_limits.rs` (`TSPARSE_MAX_MEMORY_MB`,
>    `TSPARSE_QUERY_TIMEOUT_MS`) is the only value-flow budget;
>    `src/resources.rs` keeps only request-local depth. The 256-value slot
>    bound and the 32-bit id bounds stay as they are.
> 2. Default `TSPARSE_MAX_MEMORY_MB`: 8192 MiB (from 6144), for all
>    operations.
> 3. Default `TSPARSE_QUERY_TIMEOUT_MS`: 120,000 ms (from 60,000), for all
>    operations, to be revisited when the 30 s work is done.
> 4. `ENVELOPE.md`: a 16 GiB machine runs one value-flow request at a time,
>    stated as an exception beside "Two services resident on a 16 GiB
>    machine".

Basis: on the Linux machine the six roots peak at 7,146 to 7,362 MB
resident and take medians of 58.3 to 61.2 s, so under the old defaults every
root failed on memory; at four times the corpus counts the watchdog fires
long before a count limit could, and near the corpus a count limit would
refuse a slightly larger project even after the memory variable is raised.

Delivered:
- The defaults, in their one owner, the `default_memory_mb!` and
  `default_timeout_ms!` macros in `src/process_limits.rs`, which help
  (`src/cli/registry.rs`) reads; `README.md`, `COMMANDS.md`,
  `docs/cli-reference.md` (regenerated), `docs/types.md`,
  `docs/references.md`, `docs/agent-cli-design.md`, `docs/constructs.md`,
  `docs/types-design.md`, the skill, `SHARED_AGENTS_BLOCK.md` and the test
  literals follow. The watchdog's comparisons are unchanged (memory fails
  above the threshold, time from the deadline on); the decision moved into
  `Limits::exceeded` so that a unit test calls it.
- Tests, each shown to fail without what it pins: the watchdog's decision
  just under, at and over each limit; a value-flow request over the memory
  threshold failing with the memory failure directly and through the
  service, whose next request answers; a flat 40,000-element array literal
  and a chain of 50,000 assignments answering `complete` under the defaults;
  and the existing doctor, status and help tests at 8192 and 120000.
- A census of `module-const` and `observe-target` (after review round 1,
  with the counting scans timed apart): about 6 s to load, 8 s of fact
  collection, 28 s of solving and under 0.2 s of search on a quiet machine;
  7.8 M nodes, 18.4 M edges and 26.3 M value-set entries after solving.
- All six roots on a release of the final source with no `TSPARSE_*`
  variable set keep the answers recorded after V7b, in 338.0 to 338.2 G
  instructions, 54.7 to 60.6 s (one pass) and peaks of 7,130 to 7,360 MB,
  within the restated limits (350 G, 65 s median of three, 7.9 GB). The gate
  did not fail, so cycle collapsing was not applied.
- `docs/flow-design.md` drops the count-limit row and `value_flow_limit`
  and names the watchdog as the budget; `docs/value-flow.md`, the skill and
  the shared block state the cost at corpus scale (about a minute and about
  7 GB) and the variables that raise the limits; `ENVELOPE.md` states the
  one-request exception.
- Review round 1 (owner ruling `8a2e9dd1`): the recovery test decodes both
  answers, the status test pins the defaults in text and JSON, the Codex
  package is regenerated with `skill-sync` and the plugin is 0.1.32, the
  design separates watchdog failures from supersession, the census timers
  exclude the counting scans, and `tools/reference-oracle.test.mjs`'s stub
  parser reads its stdin as the CLI does, so the runner no longer races it
  into `EPIPE` (2 of 40 runs failed before, 0 of 40 after).
- Review round 2: the harness wrapper's success line names the Node that
  ran the tests (`harness tests: … on Node v24.16.0`), which the summary
  reporter (`tools/test-summary-reporter.mjs`) reads from inside the test
  runner, so each harness receipt records its Node version.

**Obligation for V8, recorded by V7.** Through the service the client stops
waiting after 300 s (`CLIENT_WAIT`, `src/service/mod.rs`) and reports
`transport.timeout` (exit 2) when the answer takes longer than that, whatever
`TSPARSE_QUERY_TIMEOUT_MS` says. A raised deadline still helps a service
request that answers within 300 s: a service started with
`TSPARSE_QUERY_TIMEOUT_MS=600000` answers a 180-second request that the
120-second default would stop. Only a request that needs more than 300 s
must run with `--direct`. V7 does not change that wait; V8's service work
makes the client's wait follow the configured deadline.

No solver, fact, search or graph code changed. Next: the answer-preserving
increment for glibc's per-thread arenas, then V8.

**V7k status (2026-12-01): free arena memory given back after fact
collection.** Evidence:
[value-flow-arena-evidence.md](value-flow-arena-evidence.md). On Linux the
corpus roots peaked about 1.1 GB above the old Mac's footprint. Inside a
`module-const` request, probes in the request thread and in the background
thread that drops loading's state showed the cause: within 0.6 s of the
request starting, `tsparse-release` drops `retained::LoadOnly` (the linker's
working state and the files' collection recipes), which the loading thread
and the capture workers allocated, turning 549 MB of their arenas from in
use to free; with what loading had already left free there, 785 MB sits
free in arenas the request thread never allocates from, unchanged through
fact collection and solving, while the request's own arena grows. The
parse-ahead workers' trees, which the increment was scheduled to address,
leave under 70 MB. `malloc_trim(0)` after fact collection gave back 514 MB
resident. Measured on `module-const`: arena caps (`M_ARENA_MAX` 1, 2 and 4
alone, and 2 and 4 with the trim) against the trim alone. The owner chose
the trim alone (answer `b98a7e4a`): no arena cap, because the caps' extra
100 to 200 MB cost kernel instructions (2.2 to 3.0 G more with a cap of
2, 9.7 to 9.9 G with a cap of 1, which reached 347.5 G in total) and change
every operation.

Delivered: `src/allocator.rs`, the one owner of what the program asks of the
C allocator, whose `release_free_memory` calls `malloc_trim(0)` only under
Linux with glibc and does nothing elsewhere; `value_flow::search` calls it
once between `Facts::collect` and `solve`. Two tests, each shown to fail
without what it pins: in a process of its own, memory one thread allocates
and another frees is given back (270 → 27 MB resident); a value-flow
request on parse-ahead workers has called the owner once when the solver
starts (observed at the solver's entry) and once in all, and a request
failing during fact collection never does (it fails with the `solve` call
moved above the trim, or the trim removed). On a
release of the final source every root's full output is byte-identical to
V7's release, in 338.7 to 338.8 G instructions, with peaks of 6,609 to
6,734 MB against V7's 7,120 to 7,251 MB in the same session (391 to 607 MB
lower); an earlier pass on the same code gave 338.5 to 339.1 G and 6,483 to
6,668 MB, `SAME as recorded`. `module-const` in two alternating pairs
against V7's release peaks 625 and 573 MB lower at 0.1 and 0.3 G more
instructions, within V7's own spread. The trim takes 110 to 150 ms. The
service's resident memory 30 s after one value-flow request is 3,925 MB
(V7: 4,172 MB); the service saves less, by our reading of the code because
its reuse cache keeps facts the dropped recipes share. No solver, fact, search, graph or answer change.

**Obligation for V8 and C-V1, recorded by V7k.** The service's resident
memory after a value-flow request stays above the charter's settled-footprint
ceiling of 2,471,798,784 bytes (3,925 MB on `module-const`): the request
thread's own arena keeps the graph's freed memory. A trim after a served
request, off the reply path and measured for its per-request latency, is
V8's to add and C-V1's to measure.

### V8. Display caps, service and distribution of the operation

*Thesis: `--value-flow` is bounded, identical by service and direct, follows
edits, and every agent surface describes it.*

- **Depends on:** V7.
- **Obligation from V7 (2026-11-30):** the service client's wait
  (`CLIENT_WAIT`, 300 s, `src/service/mod.rs`) follows the configured
  `TSPARSE_QUERY_TIMEOUT_MS`, so a request through the service is not cut off
  by `transport.timeout` before its deadline; see the "V7 closed" entry.
- **Obligation from V7k (2026-12-01):** give the C allocator's free memory
  back after a served request (`crate::allocator::release_free_memory`), off
  the reply path, measured for its per-request latency, so that the
  service's resident memory after a value-flow request approaches the
  settled-footprint ceiling; C-V1 measures it. See the "V7k status" entry.
- **Owns:** `src/cli/registry.rs` (`List::{Results, Unknowns, Steps}` with
  defaults 200/50/16 and the operation's `limits`), `src/cli/value_flow.rs`
  (caps, `display`, the continuation command), the module doc of
  `src/service/mod.rs` (it still lists only references, outline and show),
  `docs/value-flow.md`, `COMMANDS.md` and `docs/cli-reference.md`
  (regenerated); distribution in the same change: `plugins/tsparse/skills/tsparse/SKILL.md`
  (value-flow workflow, reading `complete`/`partial`/unknowns and
  `closed_project`, that implicit `undefined` is not listed, that unknowns
  are not the gaps of other queries, its cost class), `SHARED_AGENTS_BLOCK.md`
  (one line for `--value-flow`).
- **Red:** extend `tests/value_flow_cli.rs`: display caps with `display` and
  the continuation command; a partial answer (exit 1); `Service::both` byte
  identity; a refresh journey (remove a caller, re-query, the origin
  disappears and the generation advances). `tests/project_service.rs` gains
  value-flow (and `--type`) parity.
- **Validation:** `tests/value_flow_cli.rs`; `src/main.rs`; regenerate the
  reference (rules above), then `tests/cli_registry.rs`; `tests/project_service.rs`.

**V8a status (2026-12-01): display caps and agent surfaces.** V8 is split:
V8a (this entry) bounds what `--value-flow` prints and describes it on every
agent surface; V8b keeps the service half (byte identity through the
service, the refresh journey, the client's wait following the deadline, and
giving memory back after a served request, the two obligations above).

Delivered: the registry's `List::{Results, Unknowns, Steps}` with
`RESULTS` 200, `UNKNOWNS` 50 and `STEPS` 16 (`src/cli/registry.rs`), and
`--value-flow`'s `limits` `[RESULTS, UNKNOWNS, STEPS, CANDIDATES]`, so it
takes `--limit N|all` and help, `docs/cli-reference.md` and the `display`
names come from the one registry. The ambiguous selection's candidates take
the shared candidate cap (50), as in every other selecting operation; before
V8a they were printed uncapped, with a blank line between them. The cut is
`cli::delivery`'s `Display` and `Cap`, the owner every capped operation uses:
`src/cli/value_flow.rs` asks each list's cap what to show and how to say
what it withheld, and cuts nothing on its own. A cut keeps the first items in
the answer's order (results and unknowns by location, then kind; a path's
steps from its start) and leaves the outcome, `coverage`, the header's
counts and the exit code as the whole answer's. Text marks a cut path with
`  … N more steps` and ends with the shared cut lines (steps across the
paths shown, then unknowns, then results), each giving the request with
`--limit all` and without `--direct`; JSON adds the shared `display` member
and `omitted_steps` on a cut path. `-o` without `--limit` writes everything,
as for every capped operation. No result filters, no solver, fact, search,
graph or watchdog change.

Tests (`tests/value_flow_cli.rs`, `tests/display_caps.rs`), each list under,
at and over the default the operation publishes in its help, in text and
JSON, through the service and `--direct`, with the printed command and
`display.next.argv` followed to the whole answer; `--limit N` on several
lists at once, `--limit all`, `-o` with and without `--limit`; invalid
values as usage errors; and a cut answer keeping its outcome, coverage,
header and exit code (partial exits 1 cut or not, in text, JSON and `-o`).
Each was shown to fail on a mutant of what it pins: `--limit` not accepted,
the header counting what is shown, a cut partial answer exiting 0, JSON
without `display`, paths not cut, no `omitted_steps`, no steps cut line,
uncapped candidates. Tests that compare whole answers read from stdout now
ask for `--limit all`: the oracle (`tools/value-flow-oracle.mjs`, which also
fails on a cut answer), the 50,000-link chain in `tests/process_limits.rs`
(its one path has over 16 steps), the recorded answers of
`tests/value_flow_value_limit.rs` and the 120-statement program in
`tests/value_flow_cli.rs`. `tools/value-flow-matching-diff.py` replays V6's
saved outputs with a scratch binary and is unchanged.

Corpus (release `556d1e34…` of the final source after review round 1; the
first candidate's `20538f0e…` gave the same sizes and answers; the limits
`post-accept-corpus.sh` uses, 600,000 ms and 14,000 MiB, `--direct`): the
reduction reads `results` and `coverage.unknowns` from the JSON on stdout,
which the caps now cut (`module-const` and `class-returns` have 228
unknowns), so it must run with `--limit all`; so run, all six roots are
`SAME as recorded` in `.cc/temp/v7b/corpus-answers`, in 43.7 to 44.6 s and
6.4 to 6.5 GB each. `module-const` with the default caps prints 259 lines
and 21,888 bytes of text against 777 lines and 75,976 bytes uncapped, and
46,152 bytes of JSON against 146,827 (`display`: 50 of 228 unknowns; its
36 results and longest path of 10 steps are under their caps); the capped
answer's outcome, coverage and header equal the uncapped one's.

Agent surfaces: the skill (reading an answer: `complete`/`partial`,
unknowns against other queries' gaps, `closed_project`, implicit
`undefined`, order, caps and the continuation command, cost; the Display
Caps list), plugin 0.1.33 and its Codex package regenerated with
`skill-sync`, `SHARED_AGENTS_BLOCK.md`, `COMMANDS.md`, the regenerated
`docs/cli-reference.md`, `docs/value-flow.md` and the design's Interface.
V7's budget, defaults and 300 s client-wait text is kept.

Review round 1 (2026-12-01). Ruling (owner, question `f2b9e57c`): a
continuation names no transport, for value flow as for every capped
operation, so service and direct output stay byte-identical (V8b proves it
for value flow); it runs through the service like any request without
`--direct`, and a `--direct` request is continued by adding `--direct` to the
printed command, which `docs/value-flow.md`, `docs/navigation.md`, the skill,
`SHARED_AGENTS_BLOCK.md` and `COMMANDS.md` now say. No code change for that
finding. Fixed: value flow's help no longer says "Display caps remain
deferred" (`src/cli/registry.rs`, reference regenerated), and the shared
block no longer says caps are deferred or that it has no `--limit`; the
skill, `COMMANDS.md` and the shared block say that a cut `complete` answer
counts every result in its header while printing fewer, and name each
unknown reason, `too_many_values` as an in-project analysis limit, not
external code; `COMMANDS.md`'s cap defaults are a table generated from the
registry between markers, which `write_reference` rewrites and
`the_commands_caps_are_generated_from_the_registry` checks, with no default
stated by hand elsewhere in it. Advice taken: a JSON cut serializes only the
items shown; one `--limit 3` answer cuts all three lists and both
continuations are followed; the skill's sequencing rules and exit-1 summary
name value flow's exceptions. New pins, each shown to fail on a mutant: the
cap table drifting or a default written by hand (`COMMANDS.md`), the help
calling caps deferred (`an_operation_with_display_caps_does_not_deny_them`),
and the cut lines out of order.

Validation on the final candidate (after review round 1): format
`vrun-985b7a37-6dbe-4b2a-a4f5-6c608cc5a62b`, lint
`vrun-66775023-34b4-4594-b9d5-beb25287590c`; Rust roots
`tests/value_flow_cli.rs`, `tests/display_caps.rs`, `tests/cli_registry.rs`
and `src/main.rs` (`vrun-ef91fad6-9904-4c13-bcb0-642de4f1c85f`); harness
`tools/value-flow-oracle.test.mjs` with
`tools/value-flow-scoped-boundaries.test.mjs`, 40 of 40
(`vrun-053cbca1-c32b-410f-853c-6cf8039c7ffb`), and
`tools/navigation-flows.test.mjs` with `tools/editing-flows.test.mjs`, 11 of
11 (`vrun-7a8a7694-a7ae-4770-8ad8-8b8538abb117`); the complete Rust suite,
alone (`vrun-03c7c122-549c-4d72-878b-23509ab734f2`). The first candidate's
roots `tests/process_limits.rs` and `tests/value_flow_value_limit.rs` passed
in `vrun-971a4bbc-8217-4f4c-a537-5844a62afbd1`. Not committed. Next: V8b.

**V8b status (2026-12-01, after review round 4 and owner ruling `51227961`):
value flow through the service, refresh, the client's wait and memory after a
served request.** This closes both obligations above (V7's and V7k's).

**Owner ruling `51227961` (user decision, 2026-12-01;
`.cc/temp/perf-investigation/v8b-answer-2.md`).** It governs this and later
rounds.
- **Reverted.** The client-wait protocol rounds 1 to 3 built is gone, and
  the request/answer exchange is b5804cd's again. That covered the greeting,
  heartbeats, `Taken` and `Started`, the acknowledgement lock, chunked
  writes, the bounded queue and its descriptor limit, `transport.busy`, and
  the per-phase waits.
- **The client's wait.** The client waits max(300 s, its own
  `TSPARSE_QUERY_TIMEOUT_MS` + 15 s), with one owner.
- **Kept:** byte identity, the refresh journey, `--type` parity, and the
  immediate release thread.
- **Two gaps accepted.** A service started with other limits governs its own
  deadline while the client waits by its own (`--doctor` reports the
  difference). Time queued behind other requests on the same service counts
  against the client's wait.
- **Review bound.** Reviewers judge this simplification, its fixes and
  regressions from b5804cd. Another new counterexample is recorded here as
  an obligation and does not block.

**Owner ruling `01735c32` (option A).** Keep the release thread. A request
that runs during the ~0.1 s release after a value-flow answer may wait up to
about that long; no other caller waits.
- The cause is glibc: `malloc_trim` holds each arena's lock, and the next
  answering thread can be handed the arena being trimmed.
- The release stays immediate, never deferred, and never on the reply path.
- Rejected: releasing on the reply path inside value flow (out of scope),
  and isolating the arena by restructuring the session's answering threads
  (invasive, unmeasured).

Delivered:

- **Byte identity.** `tests/value_flow_cli.rs`
  (`every_form_of_a_value_flow_answer_is_the_same_bytes_through_the_service_and_direct`)
  checks one service against `--direct` with `Service::both`, in text and
  JSON, each with the default caps cutting a list and with `--limit all`.
  The cases are sinks with more results than their cap, sources with a path
  longer than its cap, `--returns`, a partial answer (exit 1) with more
  unknowns than their cap, an unsupported target, and a name nothing
  declares. It asserts each exit code and outcome, whether the answer was
  cut, and one generation. `tests/project_service.rs` adds four `--type` and
  four `--value-flow` queries to its every-operation parity list, and one of
  each to its `-o` and concurrent-client checks. It had none before.
- **Refresh journey.**
  `a_served_answer_follows_edits_that_remove_and_add_a_caller` runs through
  one service. A parameter's origin `a.ts:2:15` disappears when its only
  call is removed; the answer then turns partial, because the exported
  function is `external_code`, called only from outside the project. A new
  file's call brings in `b.ts:2:16` and the answer is complete again. Each
  answer, JSON and text, equals the direct answer on the edited project, and
  the generation reads 1, 2, 3.
- **The client's wait (V7's obligation, as ruled).** The one owner is `Wait`
  in `src/service/mod.rs`, which replaces `CLIENT_WAIT`.
  - A query waits 300 s or, when longer, its own environment's
    `TSPARSE_QUERY_TIMEOUT_MS` (read through `Environment` and
    `Limits::deadline`, the watchdog's owner) plus 15 s, chosen in `query`,
    which `execute` calls.
  - Status and stop wait 300 s.
  - The wait is never cut short. It is one wait for the whole answer,
    counted from when the request is sent, waited in socket timeouts of at
    most `Wait::LONGEST` (2^32 − 1 s, about 136 years) each (`Patient`).
    Once it has run out, what has arrived is read without blocking, and an
    answer still incomplete then is `transport.timeout`. Once an answer is
    decoded, the check that nothing follows it waits, within the same wait,
    for the connection to close, as at b5804cd (`decoded`). If the wait runs
    out first, the decoded answer stands, and bytes after it are still
    refused. XNU holds a socket timeout in 64-bit nanoseconds, where the
    largest deadline plus the margin would wrap to about 15 s.
  - The rest of the exchange is b5804cd's.
- **Memory after a served request (V7k's obligation).** After a value-flow
  answer has been written and the connection closed, or the write has
  failed, `serve_connection` asks the release thread (`tsparse-trim`) to
  call `allocator::release_free_memory` (`Answered`).
  - The serving thread takes the next connection at once.
  - The release thread starts after the service takes the lease and before
    it binds the socket (`Endpoint::listen`). A second service of a project
    already served starts nothing and exits 0, as at b5804cd, and a failure
    to start the thread is a recorded startup failure.
  - Only value flow triggers it, chosen from measurement.
  - A release is made only on the release thread (`Releaser`); the serving
    thread never makes it itself. A thread that has ended is started again
    when next asked. If none can start, the failure is reported on the
    service's standard error, where `serve` delivers its own failures
    (`delivery::fail(Route::TEXT, ..)`, as `main.rs` does for a failed
    `--references-serve`). The release is then retried after the next served
    connection, whatever it asked for.
  - The allocator owner is public, with a process-wide count of its calls
    (`allocator::released`).
- **Documents.**
  - The service's module doc lists every operation it answers.
  - The design's "The client's wait" states the rule and the two accepted
    gaps; "Memory after a served request" states ruling A with its
    measurements and cause.
  - `docs/value-flow.md`, `docs/references.md`, `ENVELOPE.md`, `COMMANDS.md`
    (whose stale "remains open" sentence is gone), the skill and
    `SHARED_AGENTS_BLOCK.md` say the same briefly.
  - `docs/navigation.md`, `src/cli/failure.rs` and the CLI reference are
    b5804cd's again.
  - The plugin is 0.1.34, with its Codex package regenerated with
    `skill-sync`.

**Tests.** Each was shown to fail on a mutant of what it pins.
- In `src/service/mod.rs`:
  - `a_client_waits_the_floor_or_its_deadline_and_margin`: the rule just
    under, at and over 285 s, where 300 s and the deadline plus 15 s meet;
    the default deadline; a raised one (600 s waits 615 s); status and stop;
    and the largest deadline.
  - `a_client_reads_an_answer_within_its_wait_and_not_after_it`: through the
    seam of a 1 s floor and a 200 ms margin. Under a 500 ms deadline an
    answer at 700 ms is read and one at 1300 ms is `transport.timeout`.
    Under a 1500 ms deadline the service's deadline failure at 1400 ms, past
    the floor, is read, and one at 2100 ms is not.
  - `a_query_waits_as_its_environment_asks`. It takes the production path
    (`query`) with the 1 s and 200 ms seam and an environment of 1500 ms,
    then of 500 ms, against a service on the endpoint's socket that answers
    1400 ms after the request: the answer is read under the 1500 ms
    deadline, and is a `transport.timeout` under the 500 ms one.
  - `a_service_whose_project_is_served_starts_nothing`. With the lease held,
    `listen` returns without starting the release thread; with it free, a
    release thread that cannot start is a startup failure.
  - `the_release_thread_gives_memory_back_when_asked`. This and the
    release-order test take one lock, so that no other test's value flow
    moves the process-wide count while one counts.
  - `the_release_is_asked_for_only_once_the_caller_has_its_answer`. When
    `release` is called on the serving thread, the caller's connection
    already holds the whole answer and its end. There is no release after an
    outline, and there is one after a value-flow answer whose caller left.
- A request whose service deadline fires reports the watchdog's failure, not
  `transport.timeout`: the existing `tests/process_limits.rs` service tests.
- **Mutants:**
  - a fixed 300 s wait, and a release thread that does nothing:
    `vrun-8a910fc3-8414-4810-8243-1c2552418a6b`;
  - the release on the reply path:
    `vrun-575d7a12-e496-4e5b-9a5c-4c497b29b460`;
  - a release only after a delivered answer:
    `vrun-12e200c1-b672-4eed-9272-8673bf8c5f3d`;
  - after review round 5: every query waiting the floor, the wait uncapped,
    and the release thread started before the lease:
    `vrun-4c9ac587-3f09-4cab-a19a-b92193e0e72d`; the release thread doing
    nothing, now with the count tests serialized:
    `vrun-f08cd847-55d8-4585-b5bd-eee91ed884c0`;
  - from earlier rounds, unchanged pins: another `--type` request
    (`vrun-917127fc-265a-4912-ad8e-e4f1d7c0caf8`), the other value-flow
    direction (`vrun-70704d10-1c02-4339-9a62-f412bb20d178`), and a repeated
    request answered with its first answer
    (`vrun-1fba7b31-28c9-41b2-b241-a2f89495db15`).

**Review history.** Rounds 1 to 3 hardened a client-wait protocol, and
round 4 found further gaps in it. Ruling `51227961` replaced it with the rule
above.
- Round 5 fixed:
  - the largest deadline wrapping macOS's socket timeout;
  - a wait test that bypassed the production choice of wait;
  - the release thread starting before the lease check, which made a second
    foreground service report a startup failure;
  - a release-thread test another test's value flow could satisfy;
  - `ENVELOPE.md` omitting the differing-limits gap.
  - Advice taken: the 107 ms and 115 ms outlines are attributed to their
    builds in `docs/value-flow.md`.
- Round 10 (owner ruling `2fb410b9`: the partial-reply test only, no
  product change).
  - **The fix.** `an_answer_incomplete_when_the_wait_runs_out_is_a_timeout`
    now asserts that the read past the deadline returns within a quarter of
    the 1 s wait. It also asserts that no blocking timeout is installed on
    the socket, which keeps its unset read timeout. The prefix stays
    preloaded and the suffix held back until the read returns.
  - **Shown both ways.** The test passes on the current code
    (`vrun-380bd08e-1cb3-4573-aeb2-d060348fae6a`, `src/main.rs`). It fails
    with a reader that starts another 1 s wait after the deadline
    (`vrun-ad412fe0-232a-4f88-954e-b80ec2af43aa`: "the expired read took
    1.007258395s").
  - **Not taken.** The review's optional advice, a lower bound in the
    open-connection test, is left: the ruling allows the partial-reply test
    only.
  - **The complete suite was not repeated.** The product code is the one
    `vrun-93ff834a-beb7-435a-a6eb-f5435d891d00` ran on: only this test
    changed since.
- Round 9 (owner ruling `e0c6d274`: this fix only) fixed:
  - **A complete watchdog failure lost at expiry.** The decoder's check for
    trailing data on a connection the service had not closed yet ended as
    `transport.timeout`. Now a check that runs out of the wait keeps the
    decoded answer. The check still waits within the wait for the
    connection to close, as at b5804cd. A first version stopped waiting
    altogether; the complete suite then caught `--references-status` racing
    a service still exiting after its memory failure, in
    `tests/process_limits.rs`.
  - Tests:
    - `a_whole_answer_on_an_open_connection_is_the_answer`. With a 1 s wait
      seam, the service writes its failure at 300 ms and closes at 2 s; the
      client returns the failure when its wait runs out. Trailing bytes
      after the answer are still refused.
    - The partial-reply test is now deterministic, as the review advised.
      The prefix, or the whole answer on an open connection, is in the
      socket before the expired read, and the rest is sent only after that
      read returns.
  - Mutants and the tests they failed:
    - the timeout winning over the decoded answer:
      `vrun-f99f5162-c900-48c5-99d1-8af22a65512e`;
    - trailing bytes accepted: `vrun-1c6b8d6f-908b-48a4-b3ba-ce91aedb04df`.
- Round 8, under ruling `43f740af`, fixed:
  - **A partial reply renewing the wait.** Each read used to start a new
    wait, so a reply incomplete at expiry could still be accepted when its
    rest arrived. The wait is now one deadline for the whole answer (see
    above). Test: `an_answer_incomplete_when_the_wait_runs_out_is_a_timeout`.
    The client reads only at 1.1 s, after its 1 s wait; half an answer that
    arrived at 700 ms, with its rest at 1.3 s, is a timeout, and a whole one
    is read.
  - **A retry test that bypassed the next served request.** The
    disconnected-worker test now serves an outline through
    `serve_connection` with the service's own `settle_reporting`, and the
    pending release is made then.
  - Mutants and the tests they failed:
    - the wait renewed after an expired read found part of the answer:
      `vrun-8a83b88c-c3f6-4cec-856d-141e66dd7875`;
    - `serve_connection` calling the release only after value flow:
      `vrun-6071e0ed-8d5d-453f-b9e9-9c15c9d4f1e3`.
- Round 7 (owner ruling `43f740af`: exactly the three findings, the
  smallest change each) fixed:
  - **A watchdog failure discarded on resume.** A read whose wait has run
    out still reads, without blocking, what has already arrived, and only a
    read that would block is `transport.timeout`, as b5804cd's single read
    did. Test: `an_answer_that_arrived_is_read_after_the_wait_has_run_out`,
    through the seam of a zero wait.
  - **The socket test.** `a_read_waits_its_whole_wait_in_pieces` now checks
    the timeout the socket last held, at most a piece, so a reader that
    installs one uncapped timeout fails it. The macOS reason is in its
    comment.
  - **A lost release after a failed restart.** `Releaser::ask` returns the
    spawn failure; the serving loop reports it on standard error and the
    release stays pending until the next served connection. Test: the
    disconnected-worker test, with a start that fails once.
  - Mutants and the tests they failed:
    - the expiry checked before reading, and one uncapped native timeout:
      `vrun-951d7d33-5bd3-448a-9231-1e9986672c4c`;
    - the spawn failure discarded:
      `vrun-4c064a1e-f867-4c2e-8aa6-3d0ba2d6bfd1`;
    - no retry: `vrun-3b7e9a28-c038-4465-8900-80559268be73`.
- Round 6 fixed:
  - Round 5's cap, which cut a wait above 2^32 − 1 s short of the ruled
    deadline plus 15 s. The whole wait is now waited in capped pieces.
  - The release worker's fallback onto the asking thread, which let a test
    pass without the worker and would have put the release on the serving
    thread. The worker is now restarted instead.
  - Tests:
    - `a_read_waits_its_whole_wait_in_pieces`;
    - `a_release_is_made_on_the_release_thread_even_after_it_ended`, which
      records the name of the thread that released;
    - the boundary test, which now expects the full 4,294,967,315 s for a
      4,294,967,300,000 ms deadline;
    - the seam tests, which now wait in 150 ms pieces.
  - Mutants and the tests they failed:
    - the cap restored, and a timeout taken as final after one piece:
      `vrun-b8546341-c5f4-497c-9e4e-8d58145e7164`;
    - the inline fallback restored:
      `vrun-c28449d7-1543-4f0c-b290-e36f9c6a9b75`;
    - a worker that does nothing:
      `vrun-42b6634d-dec7-472a-9c26-ea919d1e2830`.
- Gaps that remain, by that ruling, and are not obligations: a client whose
  deadline is shorter than its service's, and time queued.
- Round-4 counterexamples that the reverted code no longer contains: the
  acknowledgement lock, the queue's descriptor binding, the chunked writes,
  and a send-timeout refusal.
- Round 4's finding about a service failing to start after its socket is
  published: the release thread now starts before binding. The accept
  thread's start after binding is b5804cd's and unchanged.

**Measurement** (`docs/value-flow-arena-evidence.md#after-a-served-request`;
`module-const`, 600,000 ms and 14,000 MiB; decimal MB). The probe runs were
on round-2 and round-3 builds, whose release thread is the one kept. A
release of the final, reverted source confirms them (below).
- **Cold, single request, V7k's method.**
  - Resident from 5 s to 30 s after the answer: 2,151 to 2,185 MB with the
    release, 287 to 321 MB under the 2,471,798,784-byte ceiling; 3,921 to
    3,949 MB without it (V7k 3,925 MB).
  - User-mode instructions over the service's life: 323.1 to 323.3 G either
    way. Kernel-mode: 17.0 to 17.4 G against 16.5 G.
  - The release took 106 to 137 ms.
- **Latency.**
  - Value-flow wall time unchanged.
  - Outlines after the release, or with none: 44 to 74 ms either way.
  - An outline sent as the value-flow answer arrived ran during the release
    and took 107 to 155 ms, against 46 to 50 ms without a release.
- **What remains.** 1,951 MB live (1,692 MB of ordinary blocks and 259 MB in
  two `mmap` blocks), the same before and after value flow: the published
  generation and the reuse cache, whose split was not measured. On top:
  about 13 MB of file-backed mappings and about 201 MB of partly used arena
  pages, glibc bookkeeping and stacks.
- **Every request or value flow only.** Releasing after every request gave
  the same settled figure after value flow. After a warm outline it gave
  back 7 to 21 MB, which the next one faulted back in. Its one gain was
  279 MB after the cold load, which a release after a reload would capture
  (not done).

- **Final, reverted source** (release `fe7a8841…`, run once, before round
  5's changes, which touch only the client's wait cap and the order of the
  service's start): a byte-identical answer.
  - 2,178 MB settled by V7k's method.
  - 323.18 G user-mode and 17.42 G kernel-mode instructions.
  - The outline during the release took 115 ms; those after it took 47 and
    48 ms.

No solver, fact, search or graph code changed.

Validation after review round 10 (a test-only change): format
`vrun-1932af7e-0af6-431f-8f6b-21f284b3cb87`, lint
`vrun-ffdc872f-a806-4884-a2c8-00c9232696d4`, the touched target `src/main.rs`
(`vrun-380bd08e-1cb3-4573-aeb2-d060348fae6a`). The complete suite stands from
round 9, on the same product code.

Validation on the final candidate (after review round 9):
- Format: `vrun-696d9bae-4ff6-4053-a6de-3f7ac33e6787`.
- Lint: `vrun-4f131345-49f0-4857-9277-6cdcac30c544`.
- Touched targets: `src/main.rs`, `tests/value_flow_cli.rs`,
  `tests/project_service.rs`, `tests/reference_service.rs`,
  `tests/service_startup.rs`, `tests/doctor.rs` and `tests/project_cli.rs`
  (`vrun-d6b4b663-e74d-4b1d-a029-431dbbb3ab76`), and `tests/process_limits.rs`
  alone (`vrun-5326278a-e0f4-4c18-9d3c-fc09e1ba69d7`).
- The complete Rust suite, alone:
  `vrun-93ff834a-beb7-435a-a6eb-f5435d891d00`. The first version's complete
  suite failed in `tests/process_limits.rs`
  (`vrun-a1c2884a-01bf-4036-8703-e0d4f6fb7293`; see round 9). The leftover
  `tests/project_cli.rs` services were stopped.
- After round 6, also: harness 46 of 46
  (`vrun-9510b9f7-8e77-40d0-a49c-b96bc33dbab3`) and `tests/process_limits.rs`
  alone (`vrun-169ccf23-22a9-4b96-bb4e-dc698db5f065`). Rounds 7 to 9
  changed neither the CLI's output nor the watchdog, so the harness was not
  repeated, as rulings `43f740af` and `e0c6d274` ask.

Not committed. Next: checkpoint C-V1.

### Checkpoint C-V1: corpus after V8

Through the service and directly, rerun the C-V0 roots. Record warm service
times, byte identity, outcomes, result counts and the unknown distribution by
reason and by external callee (the top 20), and separately the unknowns
caused by `instanceof` against library constructors (`Error`, `Date`,
`Promise`, DOM classes), the expected first summary candidate. This is the
evidence for any later built-in summaries; adding them is out of scope here. Hand-inspect two
results per direction against the corpus source and record the inspection.

**C-V1 status (2026-12-01): run on a release of `e8e8225`.** Evidence:
[value-flow-c-v1-evidence.md](value-flow-c-v1-evidence.md). Measurement
and inspection only; no product or test code changed.
- **Direct.** Every run of every root gives the recorded answer
  (`.cc/temp/v7b/corpus-answers/`): 32 profiled runs and 24 more under
  default limits in four output forms. Instructions 337.9 to 339.1 G
  (350 G binding) and peaks 6,596 to 6,742 MB (7.9 GB): inside on every
  run. Medians of three passes 43.6 to 44.1 s (65 s): inside for every
  root. Passes 2 and 3 were quiet; pass 1 was throttled for
  `factory-deps`, `class-returns` and `module-const`, which a median
  absorbs (owner ruling `cv1-answer-1.md`). From about 19:35 the laptop's
  platform clamped the processor to its 2.4 GHz base clock on every run
  (88 to 94 s, the same instructions) whatever the cool-down, so no third
  quiet pass was possible.
- **Service.** One service with default limits: cold 91.1 s and warm 79.4
  to 82.5 s (clamped machine). All 25 answers are byte-identical to direct
  (text and JSON, default caps and `--limit all`). It settles at
  2,389,630,976 bytes after the 25th answer, 82,167,808 bytes under the
  2,471,798,784-byte ceiling; it was stopped.
- **Unknowns.** The distribution equals V5's baseline (220
  `external_code`, 8 `too_many_values` per `module-const`, class and
  `class-returns` answer; one `external_code` in `predicate-mode`); no
  increment since changed it. Of each answer's 220 `external_code`
  unknowns, 214 have project code as the production default of the callee
  or read (the git client's `git` method and project functions held by
  dependency objects) and 6 are calls whose production default is a Node
  `fs` function; the messages do not establish why each is external.
  `predicate-mode`'s is
  `Array.prototype.filter` on an `Object.keys` result. No root has an
  unknown at an `instanceof`; a supplementary thrown error's sinks have
  139 against library constructors (138 `Error` family, 1 `DOMException`;
  130 in production code), of which at most 139 a library summary would
  remove.
- **Inspection.** Two `--sources` results of `observe-target` and two
  `--sinks` results of `module-const`: every printed step is what the code
  does; one origin (`null` behind a `=== null` guard) is the documented
  flow-insensitive approximation, not a real origin.
- **Obligations.** The evidence lists the recorded obligations of V4p,
  V7b, V4e-2, V4h-1, V4h-2, V4f, V7, V7k, V8a and V8b with their state,
  including what V4b's closing list, the "V7 still owns" list, V7a's
  "Left for later V7 increments" and the "Left for V7" entries assign to
  V4e, V4f and V7, and how the list was compiled; it closes none.

Not committed. Next: D, after the owner's list of open obligations to the
user.

### O1: lost-flow obligations closed, accepted ones recorded

**O1 status (2026-12-02).** The user chose this increment after C-V1: close
the recorded obligations that can lose a flow or answer `complete` wrongly
(shapes A to D below), and record the user's acceptance of the
over-approximating ones as pragmatic-correctness assumptions (the
design's "Known imprecisions accepted by the user").
- **Census** (`.cc/temp/command-center-aa484f4-corpus`: the 5,316 files its
  `tsconfig.json` includes as TypeScript 5.9.3's `parseJsonConfigFileContent`
  expands it, 5,310 `.ts` and `.tsx` and 6 `.d.ts`, each parsed with that
  TypeScript. Production is every file that is not a test: not `*.test.*`
  or `*.spec.*`, `__tests__/`, `test(s)/`, `__mocks__/`, `e2e/`, test-utils
  or `testing/` helpers, Storybook stories or `vitest*` setup files; 2,815
  production and 2,501 test files. Receipt and scripts:
  `.cc/temp/o1/census-receipt.txt`, `.cc/temp/o1/scripts/`; every site with
  its production or test tag: `.cc/temp/o1/census-sites.txt`. The question
  sent to the owner used an earlier file list, with 7 files the
  configuration excludes and without 4 it includes, and gave 2,041, 416,
  663 and 462 for the counts below; the four shape counts were the
  same):
  - **A** (V4e-2 3, a non-null-asserted default evaluating to `undefined`
    in front of an array pattern): 0. None of the 2,040 array binding
    patterns (415 parameters) has a default in front of it.
  - **B** (V4e-2 4, plain object patterns): a member target in an object
    destructuring assignment, 0 (16 such assignments, none with a member
    target); a defaulted key outside an array pattern or `for … of` head,
    572 (450 production). Its extra `undefined` needs a `void` expression
    to reach the key, the only known `undefined` the analysis has; the
    corpus's 84 `void`s whose value is used are all arrow bodies passed as
    callbacks.
  - **C** (V7b 3, a non-literal `import()` summary kept by a full slot): 0.
    All 659 `import()` calls (461 production) take a string literal.
  - **D** (V4b-3's `throw` JSX factory): 0. No `@jsx` pragma; the
    automatic runtime.
- **Owner answer `482574fa`** (word for word): "B: fix B1 and B2 together
  by removing the modeled switch in destructure! (facts.rs), one rule for
  array and object patterns, as you recommend; record that the accepted
  V4e-2 #2 sinks-pruning imprecision then also applies at defaulted object
  keys. A, C, D: yes. No product change for A, C or D. D is closed with its
  evidence (TS2874 in error-free code; never complete). A and C are
  proposed to the user as pragmatic-correctness assumptions; I am asking
  the user now. Continue with B while that is pending; I will tell you the
  user's answer, and the plan entry records A and C as 'proposed' until
  then."
- **Owner answer `23f0098b`** (word for word): "First, the user's answers
  on A and C (batch q_749fcfe1, 2026-12-02): both accepted as
  pragmatic-correctness assumptions. Record A and C as 'accepted by the
  user on 2026-12-02', not 'proposed', and list them with the other
  accepted imprecisions in the design. V7b's relay row: not an obligation;
  V7b recorded it as later work, and the table says so; its companion item
  (programs that fill slots cost two to five times the pre-change
  instructions) is left for the 30 s work. V7's follow-ups outside the
  plan: correct the stale docs/validation.md sentence here (documentation
  only: the registered harness-test has a 30-minute server limit,
  CommandCenter.json sets no timeoutMs for it), and record the rest of the
  row (the parse-ahead timing bound, the server limit itself, the leaked
  --references-serve test service, review-replay.mjs) as left for D."
- **Fixed: B.** `destructure!` in `facts.rs` lost its `modeled` switch:
  every object and array pattern follows one rule. A member target is
  written only through its own selected slot (`({ k: o.p } = v)` selected
  at `p` answers what is assigned), and a defaulted key drops a known
  `undefined` (`Filter::Defined`), so `const { k = d } = { k: void 0 }`
  binds only `d`. Accepted obligation V4e-2 2 (the search's `Defined`
  pruning) now applies at a defaulted object key too.
- **Accepted by the user on 2026-12-02: A and C** (batch `q_749fcfe1`,
  through owner answer `23f0098b`), as pragmatic-correctness assumptions,
  with these programs (answers of `e8e8225`, unchanged here). A:
  `export {}; function cachedIds(): number[] | undefined { return void 0; } function first([id]: number[] = cachedIds()!) { return id; } const result = first();`
  — `--sources --name result` is `complete`, 0 results; JavaScript throws
  at `[id]`. C: `export function pass<T>(v: T): T { return v; } export async function load(spec: string) { const ns = await import(spec); const kept = pass(ns); return kept; }`
  with 256 lines `pass({ n: i });` and a second module — `--sources --name
  kept` is `partial`, 0 results, naming `too_many_values` at `pass` and the
  import's `external_code`; the two module namespaces are missing (listed
  at 255 lines).
- **Closed with its evidence: D.** TypeScript 7.0.2 rejects every element
  of a `throw` factory (TS2874, "This JSX tag requires 'throw' to be in
  scope"), and no binding can be named `throw`, so error-free code cannot
  reach it. The emit `throw("div", null, payload);` throws its last
  argument; the tool's `Head::Invalid` deferral answers `partial` in both
  directions (`--sources` of the `catch` binding names the catch's
  `external_code`, `--sinks` of the argument the element's
  `unsupported_semantic_form`), never `complete`.
- **Tests.** `tests/value_flow_patterns.rs`: two new tests (member targets,
  selected at a property name and at an element access's `]`; undefined
  keys in a declaration, a parameter, an assignment, a
  shorthand, a nested pattern, and a key that may also hold an object),
  each asserting `--sources` and `--sinks`, each failing on the source
  without the fix. The oracle fixture `object-pattern-rule` passes, and
  fails seven static cases on a build without the fix. Two existing
  assertions in `tests/value_flow_array_patterns.rs` pinned the lost flow:
  the selection of `holder.plain` in `({ o: holder.plain } = { o: pv2 })`
  (was `complete`, no origin; now `pv2`) and `fromOnly` of
  `const { only = od } = { only: void 0 }` (was `od` and the `void 0`;
  now `od`). The oracle harness's count of tests that skip without a
  binary goes from 34 to 35 (the new fixture's test). Runs: without the
  fix `vrun-7d19f42f` and `vrun-e61ccfea` (failing as described); with it
  every `tests/value_flow_*.rs` target `vrun-8ab24ea4`, the two pattern
  targets after the `]` check was added `vrun-dde05dfb`, the two harness
  files run directly with `node --test` (not the registered
  `harness-test`; 41 of 41 run and pass, none skipped;
  `.cc/temp/o1/harness-direct.log`), format `vrun-85461552`,
  lint `vrun-0cb9fc7f` (both on the final source).
- **Answers against `e8e8225`.** Token samples (`--limit all`): V4d's 9,218
  requests byte-identical (its two tokens in the fixture V4p-1 deleted,
  `auto-accessors-replacement-define`, ran on a copy restored from
  `d7e7067^`); V4e-1's 744 differ in 2, both shape B1 (the member target
  `holder.slot` in `fixtures/value-flow/object-patterns/main.ts:31`, whose
  `--sources` now gives `mv` and `--sinks` the field and `fromMember`). No
  request is `Internal`.
- **Corpus roots** (release of the final source, `post-accept-corpus.sh`
  against `.cc/temp/v7b/corpus-answers`): all six give their recorded
  answers, in 337.96 to 338.35 G instructions (stop line 342 G, limit
  350 G) and 6,606 to 6,633 MB peak RSS (7.9 GB), 43.7 to 44.8 s wall each
  (load average 1.5 at the start, processor at 3.9 to 4.4 GHz, 78 to 81 °C;
  no other job ran). C-V1 measured 337.9 to 339.1 G on `e8e8225`. An
  earlier run of a build that differed only by a comment gave the same
  answers in 337.96 to 338.21 G.
- **Complete Rust suite** on the final source: `vrun-9e0fc2d8` (passes; three
  platform skips for case-insensitive file systems). The `--references-serve`
  test service it left was stopped, as were the services the CLI probes of
  this increment started.
- **Obligations of the C-V1 table, final state:**

| Increment | Obligation (C-V1 table) | Final state |
| --- | --- | --- |
| V4p | 1. Deferral-reason order at one (`await` site, object) pair | Accepted by the user on 2026-12-02 |
| | 2. A dynamic store into a RegExp makes a later `flags` read `partial` | Accepted by the user on 2026-12-02 |
| | 3. The class-walk test leaves `name` and `length` implicit | Accepted by the user on 2026-12-02 |
| V7b | 1. A witness can report an unknown only a turned-away value reaches | Accepted by the user on 2026-12-02 |
| | 2. A turned-away class reports `external_code` (wrong reason) | Accepted by the user on 2026-12-02 |
| | 3. A non-literal `import()` summary kept by a full slot loses its namespaces downstream (shape C) | Accepted by the user on 2026-12-02 (batch `q_749fcfe1`): 0 corpus sites, all 659 `import()` calls take a string literal |
| | 4. A witness through a join can show a path that did not carry the value | Accepted by the user on 2026-12-02 |
| | Later work, not obligations: a relay none of whose operands holds the marker is reported at its operation | Not an obligation: V7b recorded it as later work (owner answer `23f0098b`) |
| | Later work, not obligations: programs that fill slots cost two to five times the instructions | Left for the 30 s work |
| V4e-2 | 1. An inner default behind a defaulted object pattern is still listed | Accepted by the user on 2026-12-02 |
| | 2. `--sinks` pruning at a defaulted element by the root's own values | Accepted by the user on 2026-12-02; since O1 it also applies at a defaulted object key (owner answer `482574fa`) |
| | 3. A non-null-asserted default evaluating to `undefined` in front of an array pattern answers `complete` with no origin (shape A) | Accepted by the user on 2026-12-02 (batch `q_749fcfe1`): 0 corpus sites, no array pattern has a default in front |
| | 4. Plain object patterns: a member target's selection holds nothing; `{ k = d } = { k: void 0 }` binds `undefined` and `d` (shape B) | Fixed here |
| | Mixed positional tuples are not modeled | Accepted by the user on 2026-12-02 |
| V4e | Row 23, `using` and `await using` | Deferred to the breadth session (charter, "Scope of new work"); unchanged |
| V4h-1 | Array methods not summarized; three review advice items | Methods closed by V4h-3 (2026-12-02): every listed method the census finds on project arrays is summarized, `reduceRight` has no production call, `toSorted` (2) and `toReversed` (1) are below the least frequent listed method (`findLastIndex`, 3). The three advice items (a primitive `thisArg`, an empty array's callback, an ambient scalar through `flat()`) are unchanged: advice without a production case, not taken up by V4h-3 |
| V4h-2 | Entry-pair positions, an empty `Map`'s extra pair, `Array.from` of a `Set` | `Array.from` of a `Set` closed by V4h-3 (with `Map`, array and iterator arguments). Entry-pair positions measured by V4h-3: exactness for the `lane-lifecycle.ts:204` shape needs per-index storage for array literals and per-position yields from the iteration owner, a representation change, not a local rule; reported to the owner, not done (the accepted "mixed positional tuples" imprecision stands). An empty `Map`'s extra pair: unchanged (an extra source, over-approximating) |
| | The edge vector's 940 MB reservation for 473 MB in use | Left for the 30 s work |
| V4f | Deferred forms (`using` handlers, `for await` beyond an array, dynamic-import rejection, promise methods, generator protocol, destructuring catch heads, catches not narrowed by type) | Deferred to the breadth session; unchanged |
| | Row 7 and rejection routing | Closed before O1 (V4f, V4f-c) |
| | V4b-3's `throw` JSX factory (shape D) | Closed here with its evidence: TypeScript 7.0.2 rejects every such element (TS2874) and no binding can be named `throw`; the tool answers `partial` in both directions (owner answer `482574fa`) |
| V7 | Corpus memory | Closed before O1 (7.9 GB peak met) |
| | The 30 s final time limit | Left for the 30 s work |
| | V4b-1's forwarding dispatches through one implicit-constructor class | Left for the 30 s work |
| | L9's shared-name cost O(*A* + *n*) | Left for the 30 s work |
| | The `finish_descriptors` quadratic finding (ignored test) | Left for the 30 s work |
| | "V7 still owns": measurement and gate, `Limits`, representation, node layout, peak by phase, location-keyed maps | Closed before O1 (as C-V1 records) |
| | Text hashing in step and node interning | Left for the 30 s work |
| | Whole-chain walks on duplicate edges | Closed before O1 (kept by design) |
| | Value-set clones per new edge and per snapshot | Left for the 30 s work |
| | 68% of values in slots over 1,024 | Closed before O1 (V7b) |
| | Unfiltered cycles and single-source chains (cycle collapsing) | Left for the 30 s work |
| | Teardown at exit | Withdrawn before O1 |
| | Node layout and adjacency width | Closed before O1 (V7d, V7f) |
| | A variable assigned *n* times costs *n*² | Closed before O1 (V7b) |
| | Inline the mark check of `initialize` | Left for the 30 s work |
| | Replay schedule | Closed before O1 (V4p-1) |
| | The receiver part of each started exact access; the dynamic key iteration | Left for the 30 s work |
| | Review advice on a test no longer in the tree | Moot |
| | The service client's 300 s wait | Closed before O1 (V8b) |
| | Marker run 1: the `MESSAGE_PRECEDENCE` comment | Closed before O1 |
| | Marker run 2: `review-replay.mjs` cuts outputs at 3,000 characters (ruling `848e89e6`) | Done in [HK](#hk-2026-12-03-validation-and-tooling-housekeeping-before-d): `.cc/scripts-markers/review-replay.mjs` keeps a differing request's outputs whole (an untracked owner script) |
| | Marker run 3: the self-spreading accumulator is not bounded by a count | Left for the 30 s work |
| | Marker run 4: the real-origin solution and lookup cost of `module-const` | Closed before O1 (met) |
| | Follow-ups outside the plan: the stale sentence in `docs/validation.md` | Fixed here (documentation only): the registered `harness-test` has a 30-minute server limit; `CommandCenter.json` sets no `timeoutMs` (owner answer `23f0098b`) |
| | Follow-ups outside the plan: the parse-ahead timing test's bound, `harness-test`'s server limit itself, a test that leaves one `--references-serve` service per suite (seen after `vrun-92d380be` and `vrun-9e0fc2d8`, stopped) | Done in [HK](#hk-2026-12-03-validation-and-tooling-housekeeping-before-d): the test counts checks instead of time; `harness-test` has `timeoutMs` 3600000, which runs from a worktree that has it already get (server log `validation.runner.spawned`); `no_ancestor_directory_is_searched_for_a_configuration` stops its service |
| V7k | Release the allocator's free memory after a served request | Closed before O1 (V8b) |
| V8a, V8b | None recorded | — |

Not committed. Next: the summaries increment.

### V4h-3: the remaining corpus array methods and `Array.from`

**V4h-3 status (2026-12-02, uncommitted candidate).** The user chose one
summaries increment before D. Record:
[V4h-3 evidence](value-flow-summaries-v4h3-evidence.md).
- **Census** (a counter build on `module-const`, production as O1 decided
  it): on project arrays `sort` 291, `reduce` 44, `at` 31, `shift` 26,
  `entries` 25, `pop` 24, `splice` 19, `reverse` 18, `findIndex` 15,
  `unshift` 10, `findLast` 5, `findLastIndex` 3; `reduceRight` none. No
  unlisted array method is more frequent than `findLastIndex` (`toSorted`
  2, `toReversed` 1); external statics taking project values are
  (`Promise.all` 108, `JSON.stringify` 87, `Array.isArray` 68, …), out of
  scope. `Array.from` in production: a project `Set` 18, a `map_iterator`
  6, mixed with an unknown 4, an unknown 20, an array-like object 9.
- **Implemented** in the one owner, `solve/builtin_methods.rs`: the twelve
  methods (callback kinds `Each`, `Compare`, `Reduce`; argument storage from
  a position; `entries` an `array_iterator` of `entry_pair`s through V4h-2's
  iterator allocation), and `Array.from` of a project array, `Map`, `Set` or
  iterator through `Solver::iterate` and the call machinery, recognized in
  `facts.rs` through `library_global_at`; any other `items` value, or none,
  keeps today's external call. Removal is not modeled; the methods that
  remove or move elements mark the array `resized`, so a pattern default
  after them applies (found by the differential: `called.pop()` then
  `const [afterPop = cd] = called` had lost `cd` on the first candidate).
- **Positions in entry pairs:** measured; exactness for the
  `lane-lifecycle.ts:204` shape needs per-index storage for array literals
  and per-position yields from the iteration owner, a representation
  change; reported to the owner, not done.
- **Answers against the O1 binary** (`--limit all`, both binaries run on
  every sample; family: programs calling a V4h-3 name or `Array.from`):
  13,866 requests, 536 differ, every one newly modeled (479 by the
  classifier, 57 read by hand), 0 under the value cap, 0 corrections, 0
  outside the family, none `Internal`; the 11,876 requests outside the
  family are byte-identical.
- **Cost:** early, on `module-const` (first candidate, two alternating
  pairs): 340.97 to 341.15 G instructions against O1's 338.76 to 338.86 G
  (+0.7%, stop line 345 G), 6,637 to 6,754 MB peak (stop line 7.4 GB); value
  inclusions +1.8%, edges +0.9%, full slots 7,459 to 7,589. Final candidate,
  six roots once: every recorded answer, 340.60 to 340.84 G instructions,
  6,648 to 6,747 MB peak (limits 350 G, 7.9 GB). Wall time 90 to 93 s on a
  throttling machine on which the O1 binary also took 89 to 91 s (44 s at
  O1): judged by instructions.
- **Tests:** four behavior cases and a pattern-default case in
  `tests/value_flow_array_methods.rs`, two linear scaling tests and a
  slot-table test (`arrivals_do_array_from_work`) in `solve.rs`, the oracle
  fixture `array-summaries` (29 slots), each failing on the O1 tree; four
  existing tests now pin an unsummarized method where they pinned a
  summarized one (`value_flow_arrays`: `unshift` to `fill`;
  `value_flow_collections`: `Array.from(new Set())` to `Array.of`;
  `value_flow_array_methods` and `value_flow_unknowns`: `sort` to
  `toSorted`), and the help contract test names the V4h-3 terms.
- **Review round 1 (blocking, fixed):** `Array.from` with `mapFn` was
  tested only for a `Set` and an identity mapper, so a regression copying
  the yields into the result would pass; the tests and the oracle now give
  a `Map`, an array and an iterator a `mapFn` returning another object
  (shown to fail under that mutation). `--sinks` of the elements now pins
  the `findIndex` and `findLastIndex` predicates. `COMMANDS.md`'s
  hand-written `--value-flow` section was stale and the evidence misstated
  it; both are corrected. After these fixes format, lint, the touched roots,
  the library, every `tests/value_flow_*.rs` root, the two value-flow
  harness files (42 of 42) and the complete Rust suite (`vrun-845ded17`)
  pass; the product source is unchanged by round 1 (tests, fixture and
  documents only), so the token differential and corpus runs stand.

Not committed.

### HK (2026-12-03): validation and tooling housekeeping before D

**Done, uncommitted; revised after review rounds 1 and 2. Chosen by the user on
2026-12-03** so that D's final validation can run on the Linux machine. This
entry closes the items O1 left for D (the O1 table's marker run 2 row and
V7's follow-ups outside the plan). No product behavior changes.
- **Harness limit.** `CommandCenter.json` gives `harness-test`
  `"timeoutMs": 3600000` (the user's choice);
  `tools/type-flow-families-oracle.test.mjs` alone takes 1,179 to 1,825 s
  here. `test` keeps the global default, 30 minutes in this machine's
  Command Center configuration (`validation.defaultTimeoutMs` 1800000): the
  owner removed both commands' `timeoutMs` on 2026-10-25 (`dc29827`), O1
  already corrected the sentence that said both had 60 minutes, and a
  complete Rust suite takes minutes (396 to 419 s in `vrun-9aca25f4`,
  `vrun-ea00e15c` and `vrun-efafdd9e`). A registered run takes
  the registration and its wrapper from the worktree it runs in (receipt
  `origins`), not from the canonical checkout as the brief, this plan's
  ground rules and four documents said; those statements are corrected.
  Command Center's server log records each run's limit when it spawns it:
  3600000 for this worktree's `harness-test` runs (`vrun-c8d7ad6f`,
  `vrun-3db27ca0`), 1800000 for its `format` and `test` runs. The
  `timeoutMs` that `cctl validate status` shows is set only for a run that
  timed out (`run-view.ts` in Command Center's source).
- **Parse-ahead stop test.**
  `an_earlier_failure_stops_a_worker_building_a_large_later_file` no longer
  uses wall time. A test-only counter (`resources::watch`), which
  `Ahead`'s observer installs for each item a worker starts, counts that
  item's checks as they happen, and as late those made once the consumer
  has returned (`Observer::consumed`, set before any of the shutdown, so a
  shutdown that tells the workers late or never is seen). A rendezvous fixes
  the progress point: the large file's worker holds at its check number
  10, 40, 70 or 90% of a whole build's (14,623,496) until the consumer has
  returned, and the failing file's hook delivers the failure only once the
  worker holds there, so no scheduling lets the worker finish first or
  stop early (the late count after the hold can still rise with scheduling,
  below). The test requires the worker to have made at least the held
  number and fewer than a whole build's checks, and between 1 and a
  thousandth of a build's late (1 to 4 in six repeated runs, identical each
  time). Mutations, each restored, fail at 10%: the worker's control not
  watching `done` (13,161,148 late, the file finished), `Ahead::close`
  without `done.store(true)` (13,161,148), and `close` waiting 5 ms before
  it (134,449 late). The one thing scheduling can still do is preempt the
  consumer between `consumed` and `done` long enough for the waking worker to
  make 14,623 checks, about a millisecond of work. The time-based bound on
  dropping untaken results stays (microseconds against a 400 ms floor).
- **Leaked service.** `no_ancestor_directory_is_searched_for_a_configuration`
  (`tests/project_cli.rs`) started a service for the missing
  `child/tsconfig.json` that the fixture's drop does not reach. A guard
  (`Service::stops` in `tests/support/service.rs`), created before the
  first request, stops it on every path; on success the test also stops it
  and asserts its status is not running. Review round 2: the two other
  tests that start a service for another spelling,
  `files_outside_the_configuration_directory_are_named_through_it`
  (`app/tsconfig.json`) and `each_spelling_of_a_configuration_owns_its_own_service`
  (`link.json`), now create the same guard before their first request and
  keep their explicit stops and assertions; every other `--project` in the
  suite's service tests names the root `tsconfig.json` (absolute or
  relative), which the fixture stops. Alone, before the fix one
  `--references-serve --project /tmp/tsparse-references-*/child/tsconfig.json`
  remained after the test; after it, none. Forced assertion failures after
  the first served request, with that service running (child pid 1776473;
  `app/tsconfig.json` pid 2128833; `link.json` pid 2128847), left no
  process. After the complete suite run alone (`vrun-efafdd9e`), no
  `--references-serve` process remains, so no test leaves a service.
- **`review-replay.mjs`** (untracked, `.cc/scripts-markers/`) keeps a
  differing request's base and changed outputs whole; a stand-in binary
  printing 5,028 characters kept all of them.
- **Checks (round 3, one at a time, nothing else running):** format
  `vrun-f18e7cea`, lint `vrun-ebbe1c28`, the library and
  `tests/project_cli.rs` `vrun-01b940da`, and the complete Rust suite
  `vrun-efafdd9e` (396 s; 3 case-policy skips on this file system) pass;
  `tools/harness-wrapper.test.mjs` passed 18 of 18 in round 2
  (`vrun-3db27ca0`; no harness file changed since, and none reads the
  changed documents).

### T30-0 (2026-12-03): measuring the 30 s levers

**Done, uncommitted; study only, no product change; revised after review
rounds 1 to 4 under the owner's rulings.** This is the implementer-study
half of the design run the user chose on 2026-12-03. It measures the
levers of `.cc/temp/t30/fable-design-study.md` on a release of `0720f6c`
and records the evidence in `docs/value-flow-t30-study.md`. All 80
answers were `SAME as recorded`, and each root's answer bytes were
identical in every run.
- **Huge pages** (`glibc.malloc.hugetlb=1`): six complete alternating
  pairs gain **2.70–4.29 s** of wall time, inside the study's 2–5 s.
  - Before each run the runner waited for a package reading below 60 °C;
    the readings logged at launch were 59–64 °C.
  - Clocks within a pair differ by at most 1.9%.
  - 1,837–2,305 MB of the heap sits on 2 MB pages, and user cycles fall
    6.0%.
  - Peak RSS and user instructions are unchanged.
  - Command Center's server disables THP for every process it starts
    (`PR_SET_THP_DISABLE`), so the tunable does nothing there unless the
    flag is cleared. `hugetlb=2` has no reserved pages.
- **Profile** (LBR). The sampled instruction is the leaf; a sample whose
  instruction matches no frame of its stack is unattributed (1.05 s in
  solve, 0.37 s in facts). Phases match the census timers they are scaled
  by. Rules, sample counts and each lever's remaining uncertainty are in
  the document. The cool-run time each lever's code takes:
  - integer keys and `Place` nodes 6.26 s (range 6.24–6.34 s);
  - the opening probes (`solve.rs:2749–2793`, including
    `Solver::key_operand`) 1.56 s;
  - clones per new edge (`solve.rs:1099`, `graph.rs:3338` with the clone
    inlined into `Graph::link`, and the copy's drop at `:3342`) 0.37 s;
  - the fact walk 4.57 s, of which 4.09 s (range 4.07–4.27 s) is outside
    the keys samples;
  - catch-derived lookups 1.18–1.22 s, by a census provenance probe that
    keeps labels from fact collection: 1,058,169 of 5,206,911 access
    calls, the same count as V4f's probe.

  The 1.72 s of drops between search and the answer all lie before the
  answer is written, so no forecast credits them. Not in the study's
  list: `Edges::add` 5.41 s and `Graph::include` / `ValueSet::insert`
  3.82 s.
- **Cone census.** The closure has every owner of a slot, the dynamic keys
  and the grouped property operations. The hub roots' cones
  (`module-const`, `class-returns`) hold 80.4% of entries and 6,463 of
  7,589 full slots. Their closure over stored in-edges alone holds 65.9%
  and 6,208, and their seeds already contain a full slot. The kill rule
  for demand-driven facts is met, and the verdict does not depend on the
  cone's approximations. `observe-target` (983 nodes) and `factory-deps`
  (27) stay small.
- **Cycles** (unfiltered copy edges: filter `All` into a non-terminal,
  after solving and before root setup): 6,674 non-trivial SCCs with
  49,540 nodes and 8.2% of entries. In 22 of them a full slot's kept
  values are at risk; no collapsed solver was run.
- **Solution digest.** It covers nodes with their sites, unknown records
  and messages, edges with step contents, values, and all 28 Graph fields
  that search can reach by a static analysis. Every table and list is
  written with a tag and its length. Each root's two runs give the same
  digest. The digest differs between roots by design, so identity is
  proved root by root.
- **Revised reachable time.** Lower bounds are added to lower bounds and
  upper to upper; the free is credited 0 s, and catch is not added
  because it overlaps the probes and keys inside access.

  | Request | Measured bounds | Study estimates capped at the paths |
  | --- | --- | --- |
  | Direct (from 44.14–44.98 s) | 31.7–42.3 s | 32.9–37.4 s |
  | Direct, with a fact tape | 27.6–42.3 s | 28.9–34.4 s |
  | Warm through the service (from an estimated 37.9–39.2 s; not measured; today the service delivers after the same free) | 25.4–36.5 s | 26.7–31.7 s |
  | Warm, with a fact tape | 21.3–36.5 s | 22.7–28.7 s |

  Huge pages overlap the other levers. Under the stated stack
  treatments, the attribution's sensitivity raises any upper bound by at
  most 0.26 s; the unattributed samples total 1.05 s in solve and 0.37 s
  in facts. The decisions in the study's
  section 6 remain with the user.

### N-gen (2026-12-03): annotated generator signatures

**Done, uncommitted; revised after review rounds 1 and 2. Chosen by the user on
2026-12-03** ("fix it before D"). It closes diagnosis 2 of
[the Linux checkpoint record](flow-corpus-checkpoint-linux.md#2-annotated-generator-signatures-the-rest-of-2026-10-27-cause-1).
Type queries no longer refuse with "native async/generator signature
annotation checks are pending"; that message is gone from the source.

- **The check** (`type_checks/signatures.rs`). `check_signature_declaration_completion`
  (`checkSignatureDeclaration`) sends an explicit annotation on a valid
  generator to `check_generator_return_annotation_completion`:
  - It gets the annotation's type (`getTypeFromTypeNode`).
  - Native `voidType` reports TS2505 at the annotation and stops. The
    message has no argument, so the report acquires nothing. Queries record
    no compiler diagnostics: `docs/types-design.md` treats diagnostics as
    policy, and C-N1a's TS1064 is ported the same way. What this tool can
    port is the stop, and the stop is proven at the final query (below).
    Owner ruling `9570c947` (2026-12-03, after review round 2) keeps this
    stop-only port: a diagnostic record for one report would be a second
    mechanism, and whether the checker should record diagnostics at all is a
    separate design question outside N-gen, with no plan item for now.
  - Any other type goes to `check_generator_instantiation_assignability_completion`
    (`checkGeneratorInstantiationAssignabilityToReturnType`). It asks for the
    yield, return and next types one at a time, as native does, with the
    fallbacks Any, then the yield type, then Unknown. It builds the generator
    type and relates it to the annotation through
    `check_type_related_to_completion`, with the annotation as the error node.
- **The iteration owner** (`evaluation/iteration.rs`):
  - **`IterationResolver`** ports `IterationTypesResolver`. The sync and
    async resolvers own their global names (`Iterable`, `Iterator`,
    `IterableIterator`, `IteratorObject`, `Generator`, the builtin iterator
    list), the iterator symbol name and `resolveIterationType`
    (`resolve_iteration_type_completion`: the input for sync,
    `getAwaitedTypeEx` for async).
  - Every former `asynchronous` name choice and adoption now goes through it:
    the fast, slow and method paths, `getResolvedIterationTypes`, the checked
    `Iterable` and `IterableIterator` getters, the builtin list and
    `createGeneratorType`. Callers keep only their own fallback for nil:
    the original type in `getResolvedIterationTypes`, Any with recovery in
    method adoption, Unknown in `createGeneratorType`.
  - **Two uses.** `IterationUse::GeneratorReturnType` (sync only) and
    `AsyncGeneratorReturnType` (async only). With `allows_sync()`,
    `getIterationTypesOfIterableWorker` skips the sync protocol for a use
    without the sync flag. `cache_flags()` is `use & IterationUseCacheFlags`,
    so the async-only key is 2 and never sets the sync bit.
  - **Entry points.** `generator_function_return_iteration_type_completion`
    (`getIterationTypeOfGeneratorFunctionReturnType`, which returns nil for an
    explicit Any before the plural lookup) goes through
    `generator_function_return_iteration_types_completion`
    (`getIterationTypesOfGeneratorFunctionReturnType`): first the iterable
    lookup with the new use, then the iterator lookup.
  - **`create_generator_type_completion`** (`createGeneratorType`): the
    resolver's quiet Generator global, then its quiet IterableIterator
    global. When both are missing, it calls the checked getter
    (`globals.rs`, `getGlobalIterableIteratorTypeChecked` /
    `getGlobalAsyncIterableIteratorTypeChecked`) and returns
    `emptyObjectType`.
  - Under C-N1a's admission contract, that last case consumes the global's
    recovery, so the query fails with "global type 'IterableIterator'
    dependency consumed compiler recovery". No second owner of iteration
    types was added.
- **Diagnostic display** (`native_display.rs`). Native
  `typeReferenceToTypeNode` displays `t.symbol`, including a merged transient
  lib global such as `Promise`. The reference branch asked the narrower
  `bound_type_symbol`, which drops those symbols, and refused with "native
  reference diagnostic symbol is unavailable". It now asks
  `reference_symbol_of_type`, the existing owner of Type.symbol. The nominal
  branch asked the same question and is routed the same way; no current
  producer sets an object's nominal name, so no query reaches it. Before this
  fix, any failed relation whose elaboration displays a lib `Promise` refused,
  including an ordinary `(x: Promise<number> = g)` with `g: Promise<string>`.
- **Tests.**
  - `fixtures/types/native-generator-annotation` has 44 rows: 31 `lib`
    (es2018), 1 `loose-functions`, 2 `nocheck`, 2 `protocol`,
    1 `no-iterable`, 2 `no-generator`, 2 `none` and 3 `nolib`. Their outcomes
    are fresh pinned-compiler captures from
    `tools/type-native-generator-annotation-oracle.test.mjs`, which also
    checks that only the three rows with both generator globals missing reach
    the checked fallback.
  - `tests/type_generator_annotation.rs` has one test per (name, profile)
    row, each at three display depths, and a test that every compiler row
    has its test.
  - **Without the change** (all five production files at HEAD), all 44 row
    tests failed, each with the pending refusal (`vrun-57e3fc56`).
  - **Without only the display fix**, `sync-merged-global` fails
    (`vrun-a6402ced`), and so do the eight lib-`Promise` rows,
    namely `awaited-failure`, the three `async-promise-*` rows,
    `async-promise-annotation`, `async-function-variance` (strict),
    `async-bad-generator` and `async-yield-only`. Everything else passes there.
  - **Mutations.**
    - Without the sync gate, only `async-sync-thenable` fails: the sync
      fallback awaits a bad thenable and consumes anyType recovery
      (`vrun-2283dadb`).
    - Without the void early return, only the two `noLib` void rows fail: they
      fall into `createGeneratorType` and consume checked-global recovery
      (`vrun-dd131186`).
    - A final query cannot see a wrong async-only cache key, because no
      current use has cache key 3 (for-await keys include the for-of bit). The
      unit test `iteration::cache_key_tests` pins every use's flags to the
      native constants, and it failed when the sync bit was set
      (`vrun-2b7c8365`; `cache_flags` is unchanged since).
  - The explicit-`any` early return cannot be distinguished at the final
    query or by the oracle's codes: a generator with next type `unknown` or
    `any` is equally assignable to `any`. Only the source comparison
    establishes it. Likewise, the async `resolveIterationType` only changes a
    relation's diagnostic.
  - A class expression's generator methods were tried and dropped: their
    signature checks are deferred, and a type query does not reach them (the
    row passed without the change).
- **Existing expectations.** None changed: no test pinned either refusal.
- **C-N1 journeys.** They are not affected by the generator branch: none
  reaches an annotated generator, and attempt-02 passed 16/16 with the
  refusal in place. Existing uses keep their protocol order and cache keys.
  The display fix can only turn a refusal into an answer for a failed
  relation that displays a merged lib global. The owner reruns
  `native-corpus-journeys` after acceptance.
- **Validation.** All on the final source: format `vrun-bec439fe`, lint
  `vrun-996ed5d5`, the new test `vrun-94ceadd1` (before the
  `sync-merged-global` rename; the complete suite runs the final file), the
  oracle harness file `vrun-7591eb19` (1/1), `tools/type-flow-families-oracle.test.mjs`
  alone `vrun-3e30faa9` (44/44, run because the display fix can change any
  failed relation's display), `semantic` `vrun-c03326fa`, and the complete
  Rust suite `vrun-a72b4708` (3 skips that apply only on case-insensitive
  file systems).

### T30-1 (2026-12-03, revised 2026-12-04): huge pages for the service, and the solution digest as a tool

**Done, uncommitted; revised after review rounds 1 and 2 under the
owner's rulings `00488503`, `40e01c3f` and `3bdcb2ae`. Chosen by the user
on 2026-12-03:** the first of the order-preserving increments toward
value flow's 30 s gate, each proven identical, judged on a warm request
through the service. Evidence:
[`value-flow-t30-1-evidence.md`](value-flow-t30-1-evidence.md).

**Huge pages** (`src/allocator.rs`, Linux with glibc only; re-execution
dropped):
- **Every process** clears an inherited `PR_SET_THP_DISABLE` at start, in
  process. Command Center sets that flag on everything it starts.
- **The client that starts a project service** gives it
  `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`, but only when the caller set no
  `GLIBC_TUNABLES` and every entry of `environ` survives the standard
  library's rebuild (no name twice, no entry without `=`). Otherwise the
  caller's environment passes through unchanged, duplicates included.
  The spawn sets `TSPARSE_SERVICE_DIR` only for an endpoint in another
  directory.
- **A direct request, or a `--references-serve` a supervisor starts**,
  runs on small pages unless its caller sets the variable
  (`docs/value-flow.md`, the skill's cost note).
- **`--doctor`** reports what `/proc` shows of its own process (THP
  allowed, the `[heap]` mapping's advice, kB on huge pages) and, with
  `--project`, of a running service.
  - A service of this build with THP still disabled failed to clear its
    flag. That is a finding, whose remedy is the foreground
    `--references-serve`, which prints the errno.
  - A flag this process cannot clear, or a state that cannot be read, is
    a finding too.
- **macOS** is unchanged by construction.

**Solution digest** (`value_flow/graph/digest.rs`, under the feature
`solution-digest` and `cfg(test)`):
- **What it is.** T30-0's digest. Bundled lib files are hashed as `\0lib/`
  and the file name (no path holds a NUL), rewritten in the typed values
  before serializing, so two checkouts compare. Replacement packages and
  every other file keep their exact names.
- **The switch.** `TSPARSE_VALUE_FLOW_DIGEST` is honored only by a
  request the process answers itself (`--direct`); a service ignores it.
- **A failed write** (`write(2)` on descriptor 2, so `EBADF` counts as
  one) fails the request with a named `Io` failure.
- **Identity** is proved root by root: each line compared up to its
  elapsed seconds.

**Measurements** (2026-12-04, binaries built after the last source edit,
`final-source/` verified unchanged; interleaved with 20 s gates on
temperature and load, as ruled in `3bdcb2ae`). This round, 04:58–05:42,
ran in a quiet spell: load 0.75–1.62, 55–69 °C, clocks within 2.1% in
every pair. **The absolute timings remain for the owner's quiet-machine
checkpoint before the 30 s gate; the times below are indicative.**
- **Warm service**, head and final side by side, six roots twice each,
  each root head first once and final first once:
  - user instructions are equal;
  - dTLB load misses fall to 0.65–0.78 of head's, store misses to
    0.62–0.81 and page faults to 0.37–0.63;
  - the final service holds 237–302 MB on huge pages with THP allowed,
    head's holds 0 with THP disabled;
  - settled RSS is at most 2,377 MB (gate 5,071,266,816 bytes), and all 24
    answers are as recorded;
  - head took 38.11–39.07 s per warm request, and the final source
    34.79–35.54 s after its first (39.01 s).
- **Direct pairs** (`module-const`, `observe-target`; head against the
  final source with the tunable, A-B then B-A, plus the final source
  without it):
  - with the tunable they gain 4.03–4.97 s (T30-0: 2.70–4.29 s);
  - dTLB load misses fall from 257–259 M to 144–146 M, and 2,095–2,368 MB
    is on 2 MB pages;
  - without the variable they have head's counters and time (−0.29 and
    +0.69 s);
  - user instructions and peak RSS are unchanged, and the answers are
    byte-identical.
- **Six roots** on the final release give their recorded answers in
  339.51–340.11 G instructions and 6,533–6,736 MB peak (limits 350 G and
  7.9 GB).
- **Digests** are equal on head and the final source for all six roots,
  after solving and at the request end.
- **Small requests** are unchanged: outline 6.36 ms against 6.37 ms, and
  version 3.95 ms against 3.92 ms, as medians of 75 interleaved runs.

**Tests:**
- `tests/huge_pages.rs` checks:
  - a small request;
  - a service a client starts, with the caller's variable unset, set or
    empty;
  - a caller environment with a name twice, through `posix_spawn`, which
    reaches the service unchanged and in order;
  - a supervisor-started service with and without the variable;
  - the doctor's observed state.

  The start-up tests fail without the change, and the duplicates test
  fails with the old spawn.
- `tests/doctor.rs` expects the new clause and check.
- Unit tests cover the tunable decision, the `[heap]` mapping, the
  doctor's findings, and the digest's lib names: a quoted checkout path,
  project files named like the token, and two replacement packages.

**Review 4** (owner's directive, decision 1 of `run-b44acccb`; the
charter's review bound applies). Each listed item got the smallest change,
none on the allocator's measured path, and nothing was re-measured:
- **Text mode on a broken stderr.** The delivery owner writes text
  diagnostics without `eprintln!` (`cli::delivery::to_stderr`), so a
  failed digest write in text mode exits 2 instead of panicking. The
  fixture now covers text mode with `/dev/full` and with a read-only
  stderr (`verify-digest-fixes-r5.out`, on `after-digest-r5-tsparse`).
- **The service directory lookup.** A failed lookup is that failure
  (`transport.directory`), never a reason to set `TSPARSE_SERVICE_DIR` and
  rebuild the environment.
- **The doctor's foreground command** is rendered by `command_line::render`,
  so a configuration path with a space round-trips through a shell.
- **The evidence's after-first-request range** is computed from the
  receipt: 4.96–10.16 G kernel instructions, not 4.96–7.07 G.
- **Linux with glibc only.** The environment handling and its declarations
  (`ServiceTunables`, `service_tunables`) are compiled only there, and
  other platforms set `TSPARSE_SERVICE_DIR` as before. Clippy with
  `-D warnings` passes for `aarch64-apple-darwin`, with and without the
  digest feature.
- **The doctor names each declined reason:** the caller set
  `GLIBC_TUNABLES`, or the environment has a name twice or an entry
  without `=`.
- **`docs/value-flow.md`** qualifies the warm range as after a service's
  first request.

The measured binaries are the source `final-source/` records, and
`final-source-r5/` records the source after these fixes. No new
counterexample was found to record as an obligation.

**Checks** (the source after review 4, one at a time):
- format `vrun-1d3d92e6` and lint `vrun-4e6df5eb`;
- the touched targets: the library's allocator and digest tests, the
  binary's doctor tests, `tests/huge_pages.rs`, `tests/doctor.rs` and
  `tests/project_service.rs`;
- the complete Rust suite `vrun-04a3e269`, which passes with 3 skips that
  apply only on case-insensitive file systems.

The measured source passed the same checks: format `vrun-136fc166`, lint
`vrun-4fceec18`, suite `vrun-de9ad322`.

Nothing is committed, and nothing is left running.

### T30-2 (2026-12-12): integer keys and `Place`-built nodes on the solver's hot paths

**Done, uncommitted; revised after review rounds 1 to 3 under the
owner's directives. Written by `.cc/temp/t30-2/compose.py` from the final
round's receipts. Chosen by the user on 2026-12-03:** the second
order-preserving increment toward the 30 s gate, T30-0's lever "integer
keys and `Place`-built nodes" (6.26 s in path on `module-const`). Evidence:
[`value-flow-t30-2-evidence.md`](value-flow-t30-2-evidence.md).

**Owners:**
- **One key interner.** V7e's step key table (`Steps::keys`) becomes
  `graph::Keys`, extended in place rather than doubled:
  - `KeyId` is a dense `NonZeroU32` in first-interning order, so an
    absent key costs no extra room;
  - keys are equal only when exactly equal, so a symbol and the string of
    its label, or private names of two classes, never share a handle;
  - `get` returns the exact key for output and the digest;
  - its text index keeps SipHash (`src/hash.rs`) and is hashed once per
    key a caller names by text.
- **Record ids** (`graph::RecordIds`): each property's and
  initialization's key id, and each record's place, made at first use and
  read by index after. Records are never changed after they are pushed.
- **`Nodes`** stays the owner of text and places. It gains
  `intern_location`, and `push_owned`: a storage slot built from its
  owner's place and kind handle, with the record and text order that
  `push(owned_site(..))` gives.

**Tables, and whether order matters:**
- **`Graph::storage`** becomes `FastMap<(Id, Storage), Id>` with
  `Storage` holding `KeyId`s (`Copy`). It was a SipHash map of cloned
  `Key`s. It is never iterated, and `owned` keeps each owner's slots in
  creation order.
- **`Steps::keys`** now numbers storage and record keys too. No output
  reads a number: steps present their key, the digest hashes public steps,
  and step handles still count in first-interning order.
- **`RecordIds`** is new and only indexed.
- **`Watches::owner_parts`** was already integer-keyed and is unchanged.
- **`Key`'s B-tree tables** (definitions, descriptors, names), whose
  iteration order is key order, are unchanged.

**Solver paths:**
- `Graph::field` and `Graph::read_field` take a `StepKey`, which gains
  `Id(KeyId)`;
- `Solver::access` and `Solver::copy_key` name the operation's own key by
  its record for their field reads and steps, so those probes hash no key
  text. Text is still hashed or compared by:
  - `copy_key`'s `copy_reads` probe (`HashMap<(usize, Key), usize>`, with
    a key clone);
  - the `Key`-keyed B-tree probes (descriptor, own data, collision);
  - ordinary stores, which intern their borrowed key once for the slot and
    once for the step, as head hashed it twice;
  - every other caller holding a `&Key`, which hashes it once per call in
    `Keys`;
- `step_id` takes a node's place from the node, and a record's from
  `RecordIds`;
- `boundary_at` finds a record's boundary by the record's place.

**Review round 1 (finding `25e077ff`).** Round 1's `existing_storage`
required the key's handle (`Keys::find`) before classifying the key, so a
numeric key never interned lost an array's shared elements slot.
- **The case.** A legacy-define uninitialized declaration `"2"?: number;`
  on a class whose base constructor returns `[,,42]` projects only
  storage. Head answers the literal through `elements_store`; round 1
  answered nothing.
- **The fix.** `Graph::elements_key` is now the one owner of "this key
  addresses an array's elements". It reads the key, not its handle, and
  `data_storage` and `existing_storage` both use it, so only a field
  lookup needs `find`.
- **The other `Keys::find` sites** (`join_union`, `union_keys`) look up a
  field slot only, as head did, and a field slot exists only for an
  interned key.
- **The regression test**,
  `uninitialized_numeric_declaration_projects_array_replacement_elements`,
  asserts the final answer in both directions. It fails on round 1 and
  passes on head and on the final source.

**Review round 2: the guard order.** Round 2 fetched the key (by handle,
from `Keys`) before `elements_key`'s array guard. So the non-array reads
and copies of `read_field` and `copy_key` did a key-table index that round
1 skipped, and its digest runs read -0.000 to +0.187 G against round 1. Round 3, the
final source, passes the key as a closure that runs only after the guard
finds an array owner, so `data_storage` does round 1's work in round 1's
order, and the fix stays correct.
- **Round 3's cost.** Round 3's digest runs read -0.034 to +0.058 G per root against
  round 1's candidate (-0.034 G on `module-const`). That is within
  head's own run-to-run variation (-0.109 to +0.117 G), so the cost figures below,
  measured on round 1, stand for the final source.

**Identity** (the final source, round 3: `after-tsparse` `32a921b0b1737c295d1b36cd16ed0315c12dd5023c97848ad8d8481f9200b442`,
`after-digest-tsparse` `ad490868575eb7bedb12e0ac6ef1957ba632996a50e0463ca9b82cac5a323575`, source snapshot `final-source/`
with tracked diff `7ad042cd977af09a35699874514e8e0b1325a49c666a278363ccea39d45fb94c`; rounds 1 and 2 gave the same results):
- **Digests.** T30-1's solution digests are equal on head (`a589cc9`, the
  commit after `6c61a3a`) and the candidate for all six roots, after
  solving and at the request end, and equal to T30-1's own. The saved
  answers are byte-identical, compared in full.
- **Answers.** Round 3's saved answers reduce directly to the recorded
  answers on all six roots (`recorded-answers.py`), as round 1's corpus run
  did.
- **Token samples.** All 9,962 records are raw byte-identical to the
  owner's post-T30-1 records of the accepted head.
  - Against a head built in another checkout, 31 records differ only in
    the bundled library's file name, which names the build checkout, the
    effect T30-1's digest maps.
  - With that directory tokenized, every byte is equal.

**Cost** (round 1's candidate against head, interleaved; load 1 to 27 from other sessions, so wall is
indicative and the quiet-machine checkpoint decides the absolute figures):
- **Direct pairs** (both with `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`):
  - user instructions fall by 18.4–18.7 G on every root, from
    323.3–323.8 G to 304.8–305.1 G (−5.8%), and by 18.55 and 18.64 G on
    `module-const`;
  - peak RSS falls by 100–200 MiB;
  - where the clocks matched, user cycles fell 4%, and wall fell from
    42.55 to 38.67 s and from 42.89 to 39.95 s.
- **Warm service** (six roots twice, both services on huge pages; peaks
  179 MiB apart):
  - user instructions fall from 245.2–245.7 G to 226.5–226.9 G (−7.6%);
  - where the clocks matched, user cycles were 0.934–0.937 of head's, and
    wall fell from 35.51 to 32.61 s and from 42.18 to 39.72 s;
  - the services' peaks are 6,815 and 6,636 MiB, and settled RSS is
    unchanged;
  - all 24 answers are as recorded.
- **Remaining.** Much of T30-0's 6.26 s path remains:
  - the step index's memory-bound probes;
  - the `Key`-keyed B-tree tables (T30-0's step 4);
  - the text lookups listed under "Solver paths".

**Tests.** `keys_round_trip_exactly_apart_in_first_seen_order` pins the
interner's exact round trip, distinctness (keys with equal labels
included) and first-seen order. Each was shown to fail by a mutation that
removes it (`mutate-keys.py`). The existing value-flow tests are
unchanged and pass.

**Checks on the final source** (round 3, one at a time, `final-source/`
verified first):
- format `vrun-e9ea099c-ff6b-480d-85ed-d3b0670bb077` and lint `vrun-11e4797f-bd4d-4251-b52d-f811789de87c`: passed;
- the complete Rust suite (`cctl validate run test --scope full`)
  `vrun-a435f5c3-68f9-4db6-8306-4ebeaf33fe13`: passed, every target, all value-flow targets and the
  regression test included, with 3 skips that apply only on
  case-insensitive file systems;
- the oracle harness file `tools/value-flow-oracle.test.mjs`
  `vrun-228d6599-a4fd-47cb-b8b6-3c635f0b6dc5`: `harness tests: 37 total, 37 executed, 37 passed, 0 skipped on Node v24.16.0`.

Earlier runs checked earlier sources only: round 1's format, lint, harness
and suite passed, and round 2's suite and round 3's first suite attempt
were cancelled when their turns ended (evidence, section 6).

Nothing is committed, both measurement services are stopped, nothing is
left running, and `.cc/temp/t30-2/target` is deleted.

### T30-3 (2026-12-12): cheaper edge adds and value-set inserts, order kept

**Done, uncommitted. Written by `.cc/temp/t30-3/compose.py` from the
receipts. Chosen by the user on 2026-12-03:** the third order-preserving
increment toward the 30 s gate, on the two costs T30-0 found beyond its
levers (`Edges::add` 5.41 s, `Graph::include` / `ValueSet::insert`
3.82 s). Evidence: [`value-flow-t30-3-evidence.md`](value-flow-t30-3-evidence.md).

**Study** (LBR profile of head `835d069` on `module-const`, and a
census build of head):
- `Edges::add`, 5.27 s in solve: pair-index growth, probes and
  page faults dominate; the parallel-chain walk and the lists are small.
- include / insert, 4.68 s in solve: 81.8% of
  138 M inserts find the value held; the
  28,471 slots past 256 entries (values plus markers;
  7,589 of them full) had become B-trees, and up to
  25.4 M arrivals at the limit searched the same set
  twice (an upper bound: the census did not separate marker arrivals,
  which skip the search).

**Owner's answer** (`answer:beaeb763-da34-4910-8298-93a883c12871`, word for word):

> P1 and P2, as you recommend; not P3. Keep the conditions you stated: P1 leaves bytes per slot, load factor and growth points unchanged and nothing iterates the index; P2 keeps ascending iteration and the same events, with admits remaining the one owner of the cap. Prove identity by the six digests against the head (835d069), the recorded answers and the token samples, and measure cost as the brief says, including peak RSS for P2's vectors. Record this answer word for word in the evidence.

**Owner's second answer** (`answer:66bbb6b0-f9ea-430d-8550-485ebbdffc0e`, word for word), on
the probe finding below:

> Keep as measured. State the probe finding plainly in the evidence with its profiles, and name the two-array layout with creation-order growth as a follow-up in the plan entry (not an obligation). Run the final checks in the foreground (format, lint, complete suite, oracle) and write the evidence from receipts.

**The change:**
- **P1, `edges.rs` `Pairs`:** tag and edge id in one 5-byte slot array;
  growth frees the old table and places each pair at its first edge by
  walking the edges in creation order. Bytes per slot, the three-quarter
  load and the growth points are unchanged; nothing iterates the index.
- **P2, `value_set.rs` and `graph.rs`:** `SORTED` 256 → 512, so a full
  slot stays a sorted vector; `admits`, still the one owner of the cap,
  answers `Store`, `Held` or `Refuse`, and `include` skips the insert for
  `Held`.
- **Tests:** four new tests against plain references on random input
  (the pair index across growth, `ValueSet` against `BTreeSet`, a full
  slot's representation, arrivals against a model of the cap), each
  failing on at least one of ten seeded bugs (round 2 added the stored
  id's upper bytes, at ids past 16 and 24 bits, and the full-slot test's
  own failures). Existing tests unchanged.

**Identity** (`after-tsparse` `cdfab9745c70d1622ae7df186d0a5e47c7e503a9f23df228fe7ec188ffddc48c`, `after-digest-tsparse`
`9e46a42fbb18c193c3af117c2faff6365bb9f1ab7a0425ef4fd2202e4981cd67`, tracked diff `2a1953e8e7d0512e0367eb1f80317559940c014a17474664e4bb95fd2e7e8b89`):
- the solution digests equal head's on all six roots, after solving and at
  the request end, and T30-2's; saved answers byte-identical;
- all six roots give their recorded answers;
- the token samples (9,962 records) are byte-identical to head's
  with the build directory of the bundled library tokenized, and raw
  byte-identical to the owner's records of the accepted head.

**Cost** (quiet machine, interleaved against head):
- **Direct pairs** (both `glibc.malloc.hugetlb=1`): user instructions
  fall by 10.87–11.21 G on every root (ratio
  0.9633–0.9643), and on `module-const` by
  11.21 G and 11.08 G; user cycles
  0.946–0.996 and wall 0.934–0.979 of head's at matched clocks
  (0.79–2.76 s per request); peak RSS -83 to +52 MiB.
- **Warm service:** user instructions 226.6–226.9 G → 215.6–216.0 G;
  user cycles 0.951–0.994 and wall 0.943–0.999 of head's;
  peaks 6,645 and 6,621 MiB; all
  24 answers as recorded.
- Wall at matched clocks: 0.79–2.76 s less per direct request
  (median 1.09 s) and 0.93 s less on the mean warm
  request (31.78 → 30.85 s), below the proposals' 1.5–2.4 s estimate.

**The probe finding.** Back-to-back profiles show P1's growth falling
from 1.29, 1.00 s to 0.56, 0.57, 0.57, 0.55 s, but the index's
probe part rising from 1.25, 1.25 s to 1.55, 1.47, 1.49, 1.35 s:
a miss read only head's dense tag array, and reads the 5-byte slot table
now. A variant with head's two arrays and P1's growth probed in
1.26, 1.32 s, a gain within run-to-run noise of the whole
solve period.

**Follow-up (not an obligation):** the pair index's two-array layout
(head's tags and edge ids) with P1's creation-order growth.

**Checks** (foreground): on the final source (round 2, test code only),
format `vrun-8b1f8dbf-973f-4108-8388-4da5731acbab`, lint `vrun-5b9f5adb-697d-40bc-a10c-c34051fc025f` and the touched test targets
`vrun-95cdea50-9d42-44c6-966f-4fd53438e4c9`, which ran every target; on round 1's source, the same product source, format
`vrun-1fa36226-86af-4355-98f9-6f2ad8c632a9`, lint `vrun-f933fb08-cc65-49f9-8da1-859a016368dc`, the complete Rust suite `vrun-57169af1-3106-43f4-9d7d-5e98d101bcf8` and
`tools/value-flow-oracle.test.mjs` `vrun-cb1e7401-240c-4a18-9e08-37b034e11be8`: all passed.

**Round 2 (after review; owner's directive: tests and documents only):**
the pair-index test now stores ids past 16 and 24 bits through a
test-only id base; the full-slot test and the stored id's upper bytes
have seeded failures (ten mutations); the census figure of repeated
searches is stated as an upper bound, since it includes marker arrivals,
and slots past 256 entries are told apart from the 7,589 full slots. The
release builds of the final source have the measured binaries' code,
all but the build identity each build stamps (`compare-code.out`).

Nothing is committed, nothing is left running, and `.cc/temp/t30-3/target`
is deleted.

### T30-4 (2026-12-12) · Deliver value flow before freeing the request

[Evidence](value-flow-t30-4-evidence.md). On head, freeing the graph and
other facts took 4.75 s and 5.03 s after search in
the two warm marker runs. Solver destruction was a separate cost before
search. Machine load varied.

`ProjectSession::execute_then` delivers the validated answer before the
private attempt drops its solver and facts. The service ends the reply,
frees the state, then asks the V8b release thread to trim. A following
request queues outside its watchdog. Direct value flow flushes and exits.
Both socket tests failed with an early drop and pass with the new order.
A third test checks panic reporting and release.

All six recorded answers, service and direct bytes, both solution digests
per root and the 9,962 token records match the head. Mean time to answer
was 34.44 → 32.00 s warm and 41.92 → 40.20 s direct on this machine.
The candidate’s maximum settled RSS was 2,380,259,328 bytes.
The candidate exceeded 30 s in all 12 warm runs under this load.
The immediate type query took 2.274 s behind cleanup.

After review the delayed-drop tests share the allocator counter lock.
The documentation distinguishes RSS at client exit from settled RSS.
Three warm head runs had incomplete perf coverage, so the evidence uses
pre-launch CPU MHz snapshots for all pairs. The measured release code,
wall times and RSS readings are unchanged. Format, lint, the concurrent
service tests, the full Rust suite and the value-flow oracle passed on
the final source. The evidence lists both rounds of checks. No commit.

### T30-5 (2026-12-12) · Reduce repeated property checks

[Evidence](value-flow-t30-5-evidence.md). `Solver::access` now looks up
the written key operand when an allocation needs it. Direct accesses use
the existing nullish check. One property state table replaces six solver
maps and sets. An exact child keeps its own key and written parent when
that parent widens.

Direct total and user instructions fell on all six roots.
On `module-const` the reductions were 4.839 G total
and 4.721 G user. Peak and settled memory stayed within limits.
Mean warm time to the last byte went from **31.799 s to 31.173 s**.
The candidate answered sooner in 11 of 12 pairs. The head met 30 s in
0 of 12 trials and the candidate in **0 of 12**.
The quiet-machine decision is still open.

All six full answers and exit codes, both solution digests per root and
9,962 token records matched T30-4. The six focused tests initially detected
13 seeded defects. Format, lint, the complete Rust suite and the value-flow oracle
passed with three filesystem skips in Rust and none in the oracle.

After review, the widening test also checks that the parent and exact
child both follow a new prototype link. It detected a fourteenth defect
that skipped the child on relink. The library tests passed with zero skips,
and format and lint passed again. Only the test and documentation changed,
so the production measurements and identity checks stand.

### T30-6 (2026-12-12) · Index long parallel edge chains

[Evidence](value-flow-t30-6-evidence.md). In the T30-5 trace, receiver
transfers scanned 77,143,565 edge records, including 58,477,469 for caught
receivers. On the sixteenth distinct edge of an ordered pair, `Edges` now
indexes full step and filter keys for membership. Both ordered walks and
all replay decisions are unchanged.

Warm time to the last byte averaged **31.199 s on T30-5 and 30.850 s on
T30-6** (-0.349 s). The candidate finished sooner in 8 of 12 pairs.
Head met 30 s in 0 of 12 trials and the candidate in **0 of 12**.
On `module-const`, direct instructions fell by 1.121 G total
and 1.078 G user. Peak and settled RSS stayed within limits.
Two pairs per root on a shared machine leave the quiet-machine check
to the owner.

All six full answers and exits, both solution digests per root and 9,962
token records matched T30-5. Three new tests detected 12 seeded defects.
Format, lint, the full Rust suite and the value-flow oracle passed with
three filesystem skips in Rust and none in the oracle.

### T30-7 (2026-12-13) · Skip empty key escapes

[Evidence](value-flow-t30-7-evidence.md). The existing property state now
distinguishes evaluated keys from dot names. On `module-const` the solver
avoided 2,157,425 checks and 1,724,573 distinct records. Real trap
effects retained their order.

On `module-const`, direct instructions fell by 1.483 G total
and 1.546 G user. Warm time to last byte averaged **34.278 s
on P1a and 33.595 s on T30-7** (-0.682 s). The candidate finished
sooner in 9 of 12 pairs. P1a met 30 s in 0 of 12 trials and the
candidate in **1 of 12**. All memory and instruction gates passed.

Full answers, exits, both solution digests per root and 9,962 token
records matched. The full Rust suite passed with three filesystem skips.
All 37 oracle tests passed. The shared host limits timing conclusions.
Full lint passed after a loop-local allowance. The owner authorized reuse
of the measured results after reversal of that attribute reproduced the
measured source manifest.
Final timing and the independent upstream sweep remain with the owner.

### T30-8 (2026-12-13) · Preparing more facts on workers

[Feasibility study](value-flow-t30-8-evidence.md). Defer ordered replay.
On the faster serial `module-const` trace, collection took 7.981 s and
solve 22.761 s. The two existing workers already prepared 5,318 of
5,319 trees with positions. Moving erasure and delete discovery on a
scratch copy saved 0.323 s in collection in one pair and cost 0.451 s
in the other.

In a generous model, shifting 3.925 s to workers saved 1.759 s on
that trace after ordered application and waits. The original 3–4 s
saving remains unproven. The next experiment should measure cheaper
sorted-vector membership in `ValueSet` while preserving arrival order,
ascending iteration and cap decisions.

All nine answers and exits matched T30-7. Both scratch modes matched
both solution digests and counts. The accepted release took 28.952 and
76.950 s under changing load. The owner retains the final 30 s decision
for each warm request. No product or test changes.

### T30-9 (2026-12-13) · Membership in sorted value sets

[Evidence and receipts](value-flow-t30-9-evidence.md). On
`module-const`, 78,090,165 of 95,457,454 sorted inserts during solve
were duplicates. The owner selected a 16-ID window in `ValueSet`.
Smaller vectors keep Rust binary search. Only a missed insertion needs
the exact gap after the window check. The graph, cap, layout and order
stay unchanged. Grouping remained offline and cost more than it saved.

Direct user instructions fell on all six roots by 1.204 G on average.
Warm time through the last byte fell from 64.122 to 62.856 s on
average, with 10 of 12 pairs faster. On `module-const` the savings
were 1.818 and 1.636 s. Warm peak RSS rose in every pair by up to
64.4 MB. Settled RSS rose by up to 72.6 MB. Both releases met 30 s
in **0 of 12** full trials. Every trial recorded thermal throttling.
The owner retains final adoption and timing.

All answers, exits, both solution digests on all six roots and 9,962
token records matched. The reference test caught the five initial
seeded faults. Value-limit tests, the full Rust suite (three filesystem
skips), 37 oracle tests, format and lint passed.

After review, the reference test also checks that a lookup for an ID
one past `u32::MAX` fails when the set holds zero. It caught a sixth
seeded fault that truncated the ID to zero. The revised library tests
passed with no skips, and format and lint passed again. Owner Decision 1
retained the original full Rust suite, oracle results and release
timings because production code was unchanged.

### T30-10 (2026-12-13) · Pending arrival order

[Evidence](value-flow-t30-10-evidence.md) ·
[Scratch patch](../.cc/temp/t30-10/lifo.diff) ·
[Calculations](../.cc/temp/t30-10/tables.py) ·
[Receipts](../.cc/temp/t30-10/runs/)

Keep FIFO. Popping the newest pending pair first saved 0.52% of
direct user instructions on the first two roots and took longer
in all four direct pairs. Each build missed 30 s in all four warm
requests. The two LIFO wins coincided with a load shift. No further
warm trials and no product change.

The six roots kept every result. Two gained an overflow location
and changed four unknown witnesses each. Of 9,962 token comparisons,
31 changed only a library path and 55 changed otherwise. LIFO lost
a real source in a complete answer with zero full slots (token 48,
the documented V4p-1 computed accessor removal). It also lost a
prototype transfer in a partial answer. Neither change is waived.
Any future change in processing order needs a separate decision.

### Before D (2026-12-12) · Reproduction of the remaining N and P concerns

The [investigation and repair estimates](flow-pre-d-investigation.md)
update the earlier P1a and P1b advisories below. The accepted T30-6 release
returns an internal error on valid generic substitution through an Index
origin. The TS1337 variant drops the bad key earlier. On invalid programs,
public summaries lose later causes after computed parameter names, predicates,
constraints and defaults. Conditional infer and two earlier inference paths
also lose later causes. The reverse-mapped placeholder is reachable, with
no loss isolated at that admission. No production impact was established
in the focused frozen-corpus search.

All 91 recorded ordinary switch answers match and all 24 recorded whole
failures remain whole. Two warm runs of the existing transport test passed.
The [pre-N9 disposition](#owner-disposition-before-n9-2026-10-27) stands.
The historical failure archive is unavailable here and its evidence remains
unaccepted. No native matrix extension, product change, new limitation or
completion decision follows from this investigation.

### P1a generic instantiation of keyof unions (2026-12-12)

The user chose this repair before D and deferred the P1b diagnostic repairs.
The owner’s quiet-machine value-flow timing check remains open. The
[N8c evidence limit](flow-pre-d-investigation.md#existing-transport-check-only)
stands. The historical native failures remain unverified.

[Generic instantiation](../src/project/semantic/evaluation/generics.rs)
now follows TypeScript 7.0.2 `instantiateTypeWorker` (checker.go 22147–22166).
Only a union with a union or intersection origin takes its constituents from
that origin. A `keyof` union with an Index origin maps its own members and
retains its spelling when unchanged.

On `89d5f7a`, only `avalid`, `aplain` and `apure` failed with “composite
instantiation has no constituents” (`vrun-d153bd13-c5fd-4005-bb8c-d7b5084e09cb`).
The first two now return `keyof Opt<T>` and the third returns `keyof Opt`.
Temporarily ignoring all origins flattened `Named` in `acomp` and distributed
the intersection in `ainter`, failing exactly those controls
(`vrun-b72ec56a-15d8-457e-9ec8-523626392396`). The
[ten isolated cases](../fixtures/types/native-keyof-origin-identity/instantiation.json)
check the value target and complete summary against the compiler. Only
`ainvalid` has a program diagnostic (TS1337 at 1:43). Its query returns
`"id"` without issues.

| Passing check via `cctl validate run` | Run ID |
|---|---|
| `test --require-match -- tests/type_keyof_origin_identity.rs` | `vrun-8a9ebebb-75d3-44d1-a3cf-5e34eacacb42` |
| `harness-test --require-match -- tools/type-native-keyof-origin-identity-oracle.test.mjs` (11 passed) | `vrun-a8f5e13f-f733-4e62-a8e0-f1b4c84bcfa7` |
| `format --scope full` | `vrun-cdec8ee8-3539-44ca-b29c-2682431238e0` |
| `lint` | `vrun-eeb6cdd1-80f1-4c95-a688-db2e923ed572` |
| `semantic` | `vrun-a0261f24-35f6-49b0-8f80-48f0bf01d042` |
| `test --scope full` | `vrun-1fa2e58c-51f3-4b26-98ba-a4e86f09b4a3` |

The full Rust suite skipped three case-policy tests on this case-sensitive
filesystem. Focused Rust and the oracle skipped none. On both debug builds
(semantic and full Rust),
`python3 .cc/temp/perf-investigation/p1a-compare.py target/debug/tsparse`
matched all ten compiler answers and preserved the other 173 recorded
responses and exits. Logs and SHA-256 manifests are in `.cc/temp/p1a-fix/`.

## D. Completion

**Closed locally on Linux, 2026-12-13.** See the [final validation](flow-final-validation.md)
of `4f62216` for receipts and measurements. D depends on N9, C-N1, V8
and C-V1. The plugin candidate `0.2.0` is prepared
locally for Claude and Codex. The Rust CLI remains `0.1.0`. The pre-commit
hook regenerates `plugins/codex`. Never edit it by hand. No merge, push
or release is authorized.

For a fresh validation, run these full checks in order. Format defaults
to changed files if scope is omitted.

```sh
cctl validate run format --queue-if-busy --scope full
cctl validate run lint --queue-if-busy --scope full
cctl validate run test --queue-if-busy --scope full
```

Then run the [three explicit harness batches](validation.md#capability-f-validation)
with `harness-test-strict`, using the Rust test build. Finish with the
following full checks before assessing timings separately.

```sh
cctl validate run semantic --queue-if-busy --scope full
cctl validate run native-corpus-journeys --queue-if-busy --scope full
```

### P1a review follow-up outside the delivery split

**Reproduced and fixed before D (2026-12-12).** The
[investigation](flow-pre-d-investigation.md) confirmed Opus round-two
advisory 4 on valid template indexes. The
[repair and checks](#p1a-generic-instantiation-of-keyof-unions-2026-12-12)
cover origin selection in `instantiate_type_worker_completion` and the
separate TS1337 control.

### P1b review follow-up: remaining Q4 early admissions

Owner: the public presentation continuation owner in
`src/project/semantic/presentation.rs`, with final-query reproductions in
`tests/type_presentation.rs`. Round-one advisory 2 records four pre-existing
sites outside P1b's reduction change: union formatting through
`formatted_union_types_completion(...).admit()`, signature expansion through
`expanded_parameters_completion(...).admit()`, property display preparation
and completion, and `evaluation/enums.rs::enum_display_summary` through the
diagnostic serializer.
P3b now fixes the non-placeholder property preparation/mode path by retaining
its completion through the invocation-local summary sequence. Within property
display, only the separate placeholder branch retains its early admission; no
defect there is established, and changing it requires a separate proof increment.
P4b now fixes signature expansion, parameter display and return display through
that same invocation-local sequence. P5b now also completes the union-formatting
and enum-spelling operations through it, with exact cached-replay and later-child
RED/GREEN proof. Separate parameter-name/predicate/type-parameter admissions
remain continuation debt; not all Q4 acquisitions participate in the sequence.
See [the P5b implementation record](enum-summary-continuation-implementation.md)
for the bounded graph proof, compatibility gates and remaining limits.

The separate continuation must first pin native acquisition order and final
public failures for each reachable site, then route actual recovery values
through the complete-summary sequence without inventing values for outer
errors or changing unsupported-child identity. Enum display crosses the
native-display boundary and must coordinate with that diagnostic owner;
the existing diagnostic continuation is now repaired by P2b. No repair of
these other semantic owners was authorized by P1b.

**P3a selected next: property-summary continuation proof.** After accepted
P2b, the next bounded increment investigates only property display preparation
and completion in Q4. The current `property_parts` composes preparation and
mode selection, then admits recovery before rendering the resulting child or
signature clauses. This is a source premise, not yet a demonstrated public
mismatch. `complete_summary` already owns the final sequence admission;
property-row lower bounds, nonforcing name previews, placeholders and
unsupported-property identities remain intentional contracts.

P3a owns a dedicated pinned ordinary compiler matrix, final `Project::type_of`
evidence, and `docs/property-summary-continuation-evidence.md`. Exploration is
bounded to two template families and eight source templates, with relevant
option and repaired-dependency controls. It must distinguish property
preparation, mode selection, child rendering and later sibling rendering from
initial type acquisition and internal diagnostic rendering. Native full display
does not authorize Q4 to cross a product cap or force a placeholder read.
No production Rust change is part of this increment. A proposed P3b repair
requires an archived genuine public-query RED and a bounded design preserving
actual completion values, cause order, issue identity and display rollback.
If no candidate reaches that premise, the result is an explicit bounded
no-change disposition, not a fabricated bug or a claim of universal parity.

Union formatting, expanded parameters and enum display retain separate
follow-up ownership; generic Index-origin instantiation, diagnostic wording,
N8c closeout, binder and test-service advisories, N9, C-N1 and Part V also remain
open. P3a does not reopen accepted P2b or its historical validation receipts.


**P3a proof result (round-one review passed):** Six templates
in two families establish missing public child/sibling causes after recovered
property preparation or mode selection. Nine of eighteen `Project::type_of`
outcomes produce the archived assertion RED; three correct rows pass in all
three request modes. Production Rust is unchanged and the temporary failing
test is removed. The dedicated ordinary oracle, explicit three-oracle batch,
bounded three-file Rust checkpoint, format and lint pass. See
[property-summary-continuation-evidence.md](property-summary-continuation-evidence.md)
for exact phases, requests, RED receipts, proof limits and the bounded P3b design.
Next owner: public presentation continuation in `presentation.rs`; carry actual
completed property recovery through admitted children and siblings into the
existing final summary admission. P3b is recommended, not implemented. The
other Q4 and capability F follow-ups above remain separate.


P3a's optional review advice dispositions are recorded in the dedicated evidence. P3b must
cover Q4 root, Q5 bounded-summary and graph-label callers, audit existing
empty-cause assertions before expectation migration, and leave the unproved
placeholder admission unchanged pending a separate native/public reproduction.
These are implementation obligations, not new P3a runtime proof.

**P3b selected: preserve property recovery through the complete public summary.**
P3a's accepted revision 2 and round-one Opus review establish the six-row,
eighteen-query contract. First classify existing empty-cause assertions, then
promote the archived reproduction into the dedicated lasting test and confirm
its assertion RED before changing production. The existing property operation
must carry actual completed preparation/mode values and their ordered recovery
through entered children and later siblings to its invocation's existing final
admission. Keep outer errors, unsupported-leaf identities, lazy row admission,
display rollback and the separate placeholder branch unchanged.

The implementation owner is `presentation.rs`; Q4 root, Q5 bounded summaries
and graph labels use the same property operation but retain separate local
sequences. Establish a graph-label public reproduction with a successful root
summary before correcting that shared path; prove its native acquisitions and
retain a no-expansion control. Q5's existing library/CLI tests are compatibility
gates, not a new claim about all Q5 failure paths. Any existing expectation
migration requires its own native evidence and final-query RED.

P3b runs the dedicated ordinary oracle and the explicit property-name,
recovery-display and presentation-reduction oracle batch, focused Rust tests
(including Q5 and any files identified by the audit), one isolated full Rust
suite, and format/lint. Source-bound receipts and
`docs/property-summary-continuation-implementation.md` record the correction,
review dispositions and proof limits. This does not authorize repairs to the
other Q4 admissions, placeholder reachability, generic instantiation, N8c,
diagnostic wording, service/binder advisories, N9, C-N1 or Part V.


## P3b implementation status

P3b now carries completed property preparation/mode recovery through the
existing invocation-local public-summary sequence. The six-row root regression
and separate nominal-root/child-label reproduction passed after genuine
missing-cause REDs. Outer unsupported classification and the placeholder branch
remain unchanged; shared native read/name/mode operations and caps are untouched.
The [implementation record](property-summary-continuation-implementation.md)
records the pre-change cause audit, exact caller coverage, validation and review
status. No existing expectation migration was needed. Q5 validation is
compatibility coverage; new graph proof covers node labels at depths 1 and 2,
not omitted-edge labels. Other Q4 admissions and remaining F obligations retain
their separate owners; this uncommitted correction does not complete F.

## P4a selected: signature-summary continuation proof

After accepted P3b, investigate the remaining `ExpandedSignature` admission in
`presentation.rs::summary_parts`. Its shared native owner,
`signatures/expanded.rs::expanded_parameters_completion`, can return an actual
parameter list with recovery from the raw rest-symbol read, tuple arguments or
synthetic rest-array construction. Q4 currently admits that completion before
rendering parameters and the return type. This source premise is not yet a
proved public mismatch.

P4a is a bounded proof/design increment: at most two template families and
eight source templates, including repaired variants, with only option profiles
the selected rule distinguishes. It must locate recovery in the actual public
summary invocation, distinguish expansion from later parameter/name/return
acquisitions and diagnostics, and obtain final-query evidence before proposing
a correction. Trace downstream transitional admissions where they affect the
selected signature; changing just the first `.admit()` is not assumed to finish
the question. No production Rust changes are part of P4a.

The dedicated `docs/signature-summary-continuation-evidence.md` will record
native ordering, public outcomes, any archived assertion RED and a bounded
P4b recommendation, or an honest no-change/unproved-premise disposition. Current
signature inventory and graph parameter identity, optional/interior variadic
rules, product caps, unsupported identities and invocation-local sequence
ownership remain contracts. The corrected property path is baseline, not new
signature proof. Union/enum admissions, placeholder and method-family advisory
coverage, generic instantiation, diagnostic wording, N8c, binder/service work,
N9, C-N1 and Part V retain separate ownership.


### P4a proof disposition

P4a now establishes a public missing-cause mismatch in eight templates/two
families: 15 final-query assertion RED outcomes and nine correct controls.
The temporary RED is archived and removed; production Rust is unchanged.
[Signature evidence](signature-summary-continuation-evidence.md) pins expansion,
parameter-display and return-display admissions and proposes bounded P4b
completion through the existing summary sequence. Changing expansion alone
is insufficient. Synthetic fixed arguments do not replay prefix recovery;
original rest-symbol display does replay its actual cached recovery.
Graph-label/Q5 applicability is mapped, without claiming failed-root graph
execution. Separate late tuple-argument/synthetic-array, parameter-name,
predicate and unrelated-owner recovery premises remain unproved. Validation
and review disposition are recorded in the dedicated evidence; F remains open.


P4a passed round-one review according to the owner. Its advisory follow-up makes
P4b's shared-arm reach explicit for methods, accessors, constructs, this parameters
and non-rest overloads, and requires a pre-change cause audit across them.
P4b must add strict/non-strict optional and initialized parameter variants using
the actual ParameterDisplay predicate (strict, initialized and still required).
A source-order-discriminating secondary-cause witness is an optional P4b RED
extension; the eight-template P4a proof is unchanged. The separate method-family
property-mode/zero-clause advisory remains open. Exact dispositions and the
native diagnostic-cache observer exemption are in the signature evidence record.

### P4b selected: complete the evidenced signature-summary operation

Accepted P4a revision 2 fixes the repair contract: carry expansion, parameter
display and return display completions through the existing invocation-local
summary sequence. The owner remains `presentation.rs`. The actual raw rest
read must replay its recovery when parameter display reads it again; a fixed
synthetic tuple parameter must not inherit the expansion prefix's recovery.
Retain existing outer-error classification, final admission, graph inventory,
caps and rollback constraints. Do not convert unrelated summary-demand callers.

Before production changes, audit affected cause expectations and promote all
eight archived rows in three request modes, then confirm assertion RED. Add
pinned strict/non-strict optional and initialized parameter cases, including
the actual required-initialized `ParameterDisplay` branch, and a secondary-cause
order discriminator. Audit and validate the shared clause reach into methods,
accessors, constructors, this parameters and non-rest overloads without assuming
that property mode selection exposes every candidate signature. Establish a
separate graph child-label witness with a clean root; Q5 library/CLI checks
remain compatibility evidence. New expectations require native acquisition
proof and genuine final-query RED, not migration to observed product output.

P4b owns the correction, focused compiler/Rust checkpoints, one isolated full
Rust run, format/lint and
`docs/signature-summary-continuation-implementation.md`. Preserve the eight-row
P4a evidence and observer, adding only bounded proof/control assets. Update
current debt lists accurately when complete. Other union/enum, parameter-name,
predicate, placeholder and property-mode premises, generic instantiation, N8c,
diagnostic wording, service/binder, N9, C-N1 and Part V remain separate; source
branches without a demonstrated defect are not automatically repair work.


### P4b implementation disposition

The bounded presentation correction is implemented and its native-backed root,
shared-clause, option, acquisition-order and graph child-label regressions are
GREEN. A pre-change cause audit required no existing expectation migration.
Signature causes also survive complete-spelling rollback at the 512-byte boundary.
See [the implementation record](signature-summary-continuation-implementation.md)
for exact RED/GREEN, compatibility, isolated full-suite and review status.
The existing owner consumes real expansion/demand/return completions without
changing native evaluator/cache policy, graph parameter identities or caps.
Q5 remains compatibility; omitted-edge labels are not newly proved. P5b now
completes the separate bounded union/enum continuation. Parameter-name/predicate/
type-parameter, placeholder/property-mode, late argument/synthetic-array, generic
instantiation and other F owners remain separate. This does not mark F complete.

P4b passed Opus 5.5 xhigh review and the isolated full Rust suite. Its review
also identifies a separate fidelity limit in the required-initialized parameter
predicate: native `declaredParameterTypeContainsUndefined` rereads the annotation,
while the current predicate relies on union normalization. The accepted P4a/P4b
single-cause expectation is not proof of native read-count parity there. Likewise,
single-cause property rows retain the explicitly bounded P3b baseline. Any repair
of either decision needs its own native and final-query evidence.

### P5a selected: enum-related public-summary continuation proof

After accepted P4b, establish the public effect of the two remaining enum-related
admissions: union formatting in `presentation.rs::summary_body`, and enum display
through `evaluation/enums.rs::enum_display_summary`. These are distinct native
questions, sharing the same bounded proof strategy. `formatUnionTypes` can ask
`getBaseTypeOfEnumLikeType` for an enum member's parent declaration; native
`typeToTypeNode` also asks for that parent while spelling an enum member.
Their actual completions can already contain recovery, but acquisition may
precede presentation or use a different cached result. A source-level admission
does not establish a public mismatch.

P5a changes no production Rust. It uses at most two source-template families
and eight templates, including repaired controls, to distinguish initial enum
acquisition, parent/member cache reads, union coalescing, enum spelling and later
public child/sibling work. Use only compiler profiles relevant to the selected
rule. Preserve ordinary native flags, alias/origin dispatch, nominal enum identity
and product bounds; do not infer a Q4 obligation from a native-only traversal.
The existing diagnostic serializer and property/signature continuation paths
are the accepted baseline.

The dedicated `docs/enum-summary-continuation-evidence.md` will record the native
and final-query evidence for each site separately. A repair recommendation needs
a genuine archived public assertion RED and a complete owner-level continuation
contract. A bounded no-change or unproved-reachability disposition is an equally
valid result; it must not claim universal conformance. The workflow ends with
explicit ordinary oracle/Rust checkpoints, format/lint and Opus review, with
temporary failing tests removed. Parameter optionality/name/predicate/type-parameter,
placeholder/property-mode, generic instantiation, diagnostic wording, N8c,
binder/service, N9, C-N1 and Part V remain separate owners.

### P5a accepted disposition and bounded P5b handoff

P5a found public mismatches at both selected sites with two families/seven
source templates. The [dedicated evidence](enum-summary-continuation-evidence.md)
records fresh ordinary native phases, observer equivalence, exact final-query
assertion REDs in summary and expansion modes, and correct repaired controls.
Production Rust is unchanged; temporary failing tests are archived and removed.
Recommended P5b carries real union-formatting and diagnostic enum-display
completions through the existing summary sequence, retaining their separate
native owners. Root failure establishes no graph execution; Q5 continuation
reachability and separate fidelity owners remain open. The selected P5a text
above remains the historical work contract; validation/review certification is
recorded in the evidence. This does not mark capability F complete.

### P5b selected: retain enum-related summary completions

Accepted P5a revision 2 fixes the seven-template public contract. Implement the
two continuations in the existing public-summary owner: consume the actual union
formatting completion before visiting its returned constituents, and consume the
actual diagnostic enum spelling completion before continuing later public work.
The enum bridge must expose its completion instead of admitting it. Keep union
coalescing, enum spelling, cached parent/member recovery and final admission in
their existing distinct owners.

Before production changes, promote the archived seven-row assertion into the
lasting enum-summary test and confirm the six missing-cause RED outcomes. The
union row requires three total `MissingEnum` occurrences, then `MissingChild`
and `MissingTail`; spelling requires two `MissingEnum` occurrences, then
`MissingTail`. These include cached completion replays, not fresh initializer
executions. P5a attributes the union interruption using native phase evidence
and the verified cache policy; P5b will additionally isolate it with a native-backed
coalesced-union witness or a staged spelling-only correction followed by the
still-failing union assertion. Preserve the original proof and its receipts.

Audit affected cause expectations and outer-error classification before the
repair. Add a separately established graph child-label reproduction with a
successful nominal root and no-expansion/depth-zero controls; root failures
alone do not prove graph execution. Keep Q5 validation as compatibility unless
a separate public witness proves more. Existing caps, unsupported identities,
literal rollback and graph inventory remain unchanged.

P5b owns the focused native/Rust checkpoints, one isolated full Rust suite,
format/lint, Opus review and `docs/enum-summary-continuation-implementation.md`.
Unrelated presentation admissions and fidelity limits, N8c, binder/service,
N9, C-N1 and Part V remain separate. No new public operation or completion claim
for capability F is part of this increment.


### P5b implementation disposition

The two accepted summary operations now retain their actual completions through
the existing invocation-local sequence. All seven original rows and the separate
nominal-root graph child-label witness are GREEN after final-query assertion REDs.
The spelling-only stage independently isolates the union-formatting interruption;
no new coalescing discriminator or expected-output migration was needed.
[The implementation record](enum-summary-continuation-implementation.md) binds
native acquisitions, staged attribution, graph inventories, compatibility checks,
the isolated full Rust suite, format/lint, preservation and review status.
Native caches/coalescing/spelling, public limits and final admissions are unchanged.
Q5 remains compatibility and omitted-edge recovery remains unproved. All separately
owned fidelity/admission, N8c, binder/service, N9, C-N1 and Part V gates remain open;
this bounded correction does not complete capability F. The selected P5a/P5b
sections above retain the historical proof and implementation obligations.

### V3x implementation status

Compound and update operators now share reference stores and V3w conversions.
Postfix has separate computed old/new origins at one site; the stored new
origin carries role `write_back`. Key evaluation identity and property effects
remain with existing owners. Focused proof is recorded in
[value-flow-v3x-evidence.md](value-flow-v3x-evidence.md). Engine format/lint and
sole independent blocking review remain final gates; no review success is
claimed. Full V3/C-V0/C-N1/F and final resource gates remain open. No commit,
merge, release or performance campaign is included.

V3x owner acceptance (2026-10-30 UTC): run
`run-6a410510-c445-4598-9bef-dddbc5e3164a` accepted candidate 1, tree
`317a4c74c6ec76cd6a6d2cb0d95db08b6da970ae`. Engine format/lint and blocking
Astra xhigh review passed with no findings or advice. The owner verified all
20 scoped hashes and the evidence against that tree. The final 13 focused
tests, 20 regression roots and 18 oracle tests passed with zero skips.
Full V3/C-V0/C-N1/F and final resource gates remain open.

V3y owner acceptance (2026-10-30 UTC): run
`run-fb7b8e3b-5988-44b4-94cf-8ee6e08b421b` accepted candidate 1, tree
`08eec41dd02b12df4241dacc03f5ad7f923aba25`. The first reviewer was unavailable after
an archive queue failure; a fresh Astra xhigh seat completed the blocking review
with no findings or advice. The engine reused the candidate's passing format/lint
checks. The owner verified all 17 scoped hashes and the evidence against that
tree. Eleven focused tests, 24 regression roots and 19 oracle tests passed with
zero skips. Full V3/C-V0/C-N1/F and final resource gates remain open.

V3z owner verification (2026-10-30 UTC): run
`run-4645e86d-17c6-4f52-9135-979bf202850d` accepted candidate 2, tree
`042461c57ddc63a637a6564e1f64752de5c3735c`, after format and blocking Astra xhigh review passed.
The owner verified the inventory and plan against that tree. This is inspection
coverage, not a new production test or V3 acceptance. The review correction
removed a duplicate returned-class proof obligation.

Owner clarification: V3y's RegExp boundary is a staged implementation limit,
not authority to remove the original RegExp terminus/property requirement.
The pre-V3y table named RegExp.prototype; this was an unfinished V3 obligation
at that checkpoint. V3ae now implements literal storage and prototype lookup;
its final engine gates remain pending.
Promise runtime behavior stays assigned to V4. A census can classify both now,
but cannot certify either runtime implementation merely by listing its keys.

V3ae review correction separates resolved `super` data stores from prototype
lookup: moved methods and constructor replacements check the RegExp receiver’s
own descriptor, retaining direct getter-only rejection and external read
alternatives. Successful own-data creation also notifies dependent ordinary
stores without pruning alternative inherited setters. Candidate data stores,
explicit shadowing definitions and read-created slots remain distinct. Own-data
existence does not suppress deferred function-property writes; storage admission
must also permit the transfer. Final-query and pinned-emitter receipts are in
[value-flow-v3ae-evidence.md](value-flow-v3ae-evidence.md).

### C-V0c: retry corrected command admission

C-V0b produced only pre-load usage refusals; its reviewed blocked report is
accepted, not the performance gate. Owner correction removes only unsupported
`--limit all` from the six frozen requests. Reuse the verified existing release
build and capture approach in a new attempt directory. All roots and thresholds
stay fixed; V4 remains gated. See [C-V0 evidence](value-flow-c-v0-evidence.md).

### C-V0c execution disposition (2026-11-01)

**Failed staged envelope; return Phase V to design before V4.** After verifying
the owner-authorized argv-only repair and all 422 retained build-input hashes,
`observe-target` terminated in 60.887690636 seconds with `SemanticMemoryLimit`,
exit 1. It did not complete within 30 seconds; no selected root was returned.
This is resource exhaustion, not semantic partial success or an admission
refusal. Stop the remaining five roots and detailed instrumentation under the
staged rule. Request RSS growth, completed phase metrics and the V4/V5
projection remain unestablished; no memory-growth breach or pass is inferred.
See [C-V0c evidence](value-flow-c-v0c-evidence.md) and historic
[C-V0b admission evidence](value-flow-c-v0-evidence.md). The C-V0b report was
accepted at `1ebbaf76636ba4a11b7d04840a2ecf09e36daa12`; its earlier pending
review wording is historical. Production remains V3af. C-N1/F, BackendModelInfo,
V7/C-V1 and final footprint gates remain open. C-V0c candidate 1 was accepted
at `055a9715d47642b38a5b18a63034d1ed0e62abaf`; acceptance certifies the
failed-gate evidence, not C-V0 success.

### C-V0d: post-implementation design checkpoint

Accepted C-V0c evidence at tree `055a9715d47642b38a5b18a63034d1ed0e62abaf`
establishes failed staged C-V0: the first corrected request terminated after
60.887690636 seconds with SemanticMemoryLimit. V4 remains gated. Determine
whether loading, facts or solving dominates before choosing the remedy.
Use bounded diagnostic evidence and compare retaining the current approach
with targeted correction against demand-driven expansion; preserve the
whole-universe behavioral contract, exact identities and explicit failures.
Produce a reviewed recommendation and smallest next experiment, not a production
rewrite or new performance policy. The original failure and all six roots stay fixed.


C-V0d diagnostic and design deliverable:
[value-flow design checkpoint](value-flow-c-v0-design-checkpoint.md).
The same-request marked reproduction terminates inside `Facts::collect`,
before solving; allocation attribution and request RSS growth remain unknown.
It compares a targeted fact-storage correction with demand-driven expansion,
keeping current request-local semantic owners provisionally. The next proposed
increment is bounded fact-storage attribution on the unchanged observe-target,
not V4 or an optimization campaign. C-V0 remains failed; all six roots, limits,
C-N1/F, BackendModelInfo and final footprint obligations stay fixed/open.
C-V0d candidate 1 was accepted at
`6e4dc67d1fa35abadb0254ac704aaa0b69959fe4` with format and full sole Astra
xhigh review passed. Owner verification confirmed the delivered documents,
49 indexed artifacts and 422 unchanged original build inputs.

### C-V0e: bounded fact-storage attribution

Execute the checkpoint's smallest discrimination experiment on the unchanged
observe-target request: coarse, bounded summaries of retained syntax and
accumulated fact/graph storage, alongside same-process memory observations.
Distinguish measured process memory from layout/capacity/string estimates;
report unexplained growth rather than selecting a rewrite by elimination.
Preserve and restore exact source bytes. This is temporary diagnostic work,
not a production optimization or gate rerun. Recommend one evidence-supported
next increment; keep C-V0 failed, V4 gated and all frozen requests unchanged.


C-V0e diagnostic delivered: [bounded fact-storage evidence](value-flow-c-v0e-evidence.md).
One source-bound observe-target reproduction emitted 32 fact summaries; every
sampled post-release syntax population was zero. Graph nodes reached 4,834,038
before the normal memory failure, still before solving. The largest identified
representation category is the 448-byte inline node, not selected string payloads.
Recommend one compact node-provenance/report-metadata increment in Graph,
preserving eager coverage and all identities/failures; no production correction
is implemented or authorized by this report. Exact source restoration, corpus
preservation and format evidence are recorded there. Sole engine review and
owner acceptance remain pending. C-V0 remains failed, V4 gated, all six frozen
requests unchanged, and C-N1/F, BackendModelInfo and final footprint open.

### C-V0f: compact request-local node representation

C-V0e candidate 1 was accepted at
`396ec4004621269ee0f6b7bab438e1c229937ad8` with format and full sole Astra
xhigh review passed. All 43 diagnostic artifacts and 422 original build inputs
were verified. Its sampled node metadata is the largest identified retained
category; physical savings and gate fit remain unproven.

The bounded compact node-provenance/optional-metadata representation is
implemented inside Graph, uncommitted and accepted after sole engine Astra xhigh
review. [C-V0f evidence](value-flow-c-v0f-evidence.md) records the pre-code layout
decision, exact access/reconstruction boundary, all 33 value-flow integration
roots plus library tests, 26/26 runtime-oracle tests, direct/service parity,
694 byte-identical source/sink comparisons across 40 fixture families, and
registered lint/format passes. No semantic contract, slot/edge identity,
eager-universe coverage or solver scheduling was changed.

At the C-V0e 4,834,038-node boundary, total nominal node representation including
sparse metadata, strings and shared pools is 934,986,581 bytes, versus
3,758,096,384 for the old node vector alone: at least 75.12% lower nominal
storage. All 31 comparable graph boundaries match counts/capacities and show a
reduction. This is not a physical-memory benefit claim.

**Stop this increment: the unchanged uninstrumented observe-target still
fails**, exit 1 / SemanticMemoryLimit after 32.967607546 seconds, with normal
limits and the child reaped. No completed-query time or RSS-growth gate passes.
Temporary instrumentation was restored exactly; a fresh registered production
release and one frozen request were captured with before/after corpus proof.
There was no retry or chained optimization. This residual-failure experiment
was accepted at `ffdcbb8e06a5b179f9297b7be6d40ed13851a98b` with full sole
Astra xhigh review and format/lint passed; it is not a performance-success claim.
C-V0 remains failed, V4 gated, all six frozen roots preserved. C-N1/F,
BackendModelInfo, V7/C-V1, remaining-feature projection and final footprint
obligations remain open; no full campaign or broader redesign is selected.

### C-V0g: residual design decision after node compaction

The reviewed owner-local correction reduced nominal node storage but the
unchanged production request still fails. Its diagnostic completed collection
and entered solving before exhaustion. Stop further production optimization
until a separate bounded design checkpoint compares remaining eager-analysis
cost with request-local demand discovery, including sound incoming discovery,
late dispatch, external effects, deterministic identities and closure.

Use existing captures and actual code first. Propose the smallest discriminating
experiment and migration/acceptance obligations; do not implement another
compaction, a rewrite or persistent semantic reuse in this checkpoint. A sparse
closure or a credible fit to the envelope must be established, not assumed.
C-V0 remains failed and V4 remains gated.

C-V0g deliverable: [residual design decision](value-flow-c-v0-residual-design.md).
Retain accepted C-V0f. The next proposed bounded run is one residual census at
facts completion, solver startup and propagation, not another correction. The
file-expansion fallback now specifies universe-wide incoming discovery, mandatory
effect/export closure, registration and finalization barriers; its affordability
is unproved. No diagnostic ran in C-V0g. Candidate 1 was accepted with sole
Astra xhigh review and format passed; C-V0h below records the selected diagnostic.
C-V0 remains failed, V4 gated, and all six roots and later obligations remain fixed.

### C-V0h: bounded residual allocation diagnostic

C-V0g candidate 1 was accepted at
`f6681c1e79b0ef15e9d9c70f1f78b81a93141590` with format and full sole Astra
xhigh review passed. Execute its single discriminator: distinguish completed
fact storage, Solver startup indexes/generated work and propagation growth.
Use bounded temporary counters and process-memory observations on unchanged
observe-target; list accounting gaps instead of constructing an allocator
framework. Restore exact source bytes and stop with evidence and one next
decision, including if inconclusive. No production optimization or additional
campaign is included; C-V0 remains failed and V4 gated.

Completed: [C-V0h evidence](value-flow-c-v0h-evidence.md). One restored, source-bound
diagnostic image and one unchanged observe-target capture separated completed
facts, startup indexing/generated work and early propagation. Normal memory
failure censored propagation; scan-correlated physical growth is explicitly
perturbation. No sufficiently large removable eager cost or affordable demand
closure is established, so no implementation follows. Source/test/fixture and
historical bytes are preserved. Sole engine review and format remain pending;
this completes the bounded diagnostic only.

### C-V0i: file-level demand-discovery feasibility

C-V0h candidate 1 was accepted at
`2d88ad3f856ebe60007ec4bbcc54a5a1f05fa815` with format and full sole Astra
xhigh review passed. Its residual census does not justify another bounded eager
correction. Stop allocation profiling and test the reviewed coarse file-level
discovery alternative in a disposable prototype: complete-universe indexing,
mandatory global effects/exports and sound incoming relationship closure.

Use small adversarial equality controls, then the fixed observe-target corpus
to test whether any avoided fact/solution work survives the conservative closure
and upfront cost. No production scheduling change, new public switch, narrower
uncertainty or gate relaxation. Report rejection or unestablished viability
honestly; do not extend automatically to finer-grained discovery. V4 stays gated.

C-V0i experiment completed with **viability unestablished**; see
[value-flow-c-v0i-evidence.md](value-flow-c-v0i-evidence.md). Small canonical
fresh-solve controls passed 64 exact source/sink comparisons and six failure
comparisons, including genuine pure-file exclusion. The one frozen census
reached post-scan closure reporting, but the normal deadline interrupted its
large diagnostic record. Complete leading fields retain 5,160 selected and 165
excluded files; only 1,993 full rows survive, so full bucket/avoidance weights
and resource viability are unestablished. No structural all-universe rejection,
production demand engine, lazy registration, retry or finer-unit extension.
Temporary bytes were restored; accepted C-V0f production remains unchanged.
A separate owner decision would be needed for a summary-first census. Sole
Astra xhigh review accepted the bounded experiment with unestablished viability
and no outstanding blockers; registered full format passed. C-V0 remains failed
and V4 gated.

### C-V0j: complete the coarse-discovery summary

C-V0i candidate 1 was accepted at
`c651715659d9a91fdfbf935eb857b77e35708308` with format and full sole Astra
xhigh review passed. Discovery reached closure, but detailed Site serialization
left a censored report. Preserve that result as unestablished viability.

One reporting-only follow-up will keep discovery/closure semantics fixed and
emit compact complete aggregate and per-file weights before any optional detail.
Run the unchanged first request once with the same limits; use the result to
assess this coarse candidate, without refining closure or implementing a demand
engine. C-V0 remains failed and V4 gated.

C-V0j reporting repair and census content are complete; normal-limit capture
provenance is unestablished. See
[value-flow-c-v0j-evidence.md](value-flow-c-v0j-evidence.md). All 5,325 rows and
aggregates reconcile, with the same 5,160 selected/165 excluded files and
index as C-V0i. Exclusions contain only 2,381 of 7,347,040 isolated nodes
(0.0324%), zero edges, binding entries or template entries. Reject this coarse
candidate as the next production direction: it adds full scan/emission/index
cost while retaining every counted transfer/effect candidate. This does not
reject every demand algorithm or measure solved-constraint savings. The one
24.858819390 s census is complete, not a solved query or performance gate;
lifetime peak RSS is 2,706,427,904 bytes, with no request-delta baseline.
Exact saved production bytes are restored. C-V0i remains preserved as accepted
unestablished viability. No finer unit or new optimization automatically follows;
C-V0 remains failed, V4 gated and all wider obligations open. Full sole Astra xhigh review round 3 and format passed candidate 2 under
the limited owner ruling recorded in the evidence. Blocking review found that the capture inherited but
did not record/assert TSPARSE_MAX_MEMORY_MB or TSPARSE_QUERY_TIMEOUT_MS; no
contemporaneous evidence recovers those settings. Ac-3's normal-limit obligation
is not proven. Completion is limited to reporting repair and complete census
content with this provenance gap; the rejection recommendation uses nominal
fact weights, not a verified normal-limit result. No recapture is authorized.


### C-V0k: reviewed architecture and selected prerequisite

[Boundary prerequisite and next architecture decision](value-flow-c-v0-next-design.md)
passed full sole Astra xhigh review and format as candidate 1 tree
`d7d6cfe4136409d80ef9e24035863bd61b33b87b`. The owner selects C-V0l,
the bounded ordinary external-call boundary prerequisite extracted from V5,
as part of the C-V0 redesign. The document records the explicit sequencing
adjustment, end-to-end proof and stop condition. Remaining V5 stays after V4.
C-V0 remains failed and V4 gated; no scheduler or new measurement is selected.
Precision alone does not repair the measured facts-memory excess. C-V0j's
coarse candidate stays rejected and its normal-limit provenance unestablished.
All six measured/projected roots and remaining final obligations stay open.
These owner status notes postdate review.

### C-V0l: accepted scoped ordinary-call boundaries

The first sole review identified omitted script function bindings and lost
inherited lookup unknowns. Corrections use retained declaring scopes and a
shared exact/dynamic unknown-read operation. Focused, affected regression and
oracle/runtime checks pass; correction receipts are tracked in the evidence.
The existing CLI deadline is preserved; gates remain unchanged.

Owner answer `a6b6777d-73d4-4add-a619-c2fd802bf7e2` supersedes the premature
stop disposition. The shared-prototype runtime counterexample remains pinned.
The implementation closes ordinary boundaries through retained external state,
storage/entry/captures and shared-prototype property/iteration/membership
consumers, including late arrivals. Unclosed domains retain the original global
fallback and solver activation. Focused red/green, all value-flow integration
roots, library tests and bounded dynamic-oracle roots pass; sole Astra xhigh
engine review remains pending. See
[value-flow-c-v0l-evidence.md](value-flow-c-v0l-evidence.md) for admitted limits,
receipts, changed expectations and checked bytes. C-V0 remains failed, V4 gated,
and remaining V5 stays after V4. All six measured/projected C-V0 limits and final
footprint/C-N1/F obligations remain open. No scheduler, corpus measurement or
performance benefit is claimed.


### C-V0m: avoid unused syntax slots while retaining eager coverage

The blocking late-key review finding is corrected: recording any pending property
operation now consumes its computed/element key through the existing value owner.
Await/yield regression variants passed red/green without expanding expression
classification. Eager traversal, failures, operations, span ties and every
scoped/global fallback remain. Re-review by the sole Astra xhigh engine is pending.
The refreshed 802 exact baseline/final comparisons and five compiler/runtime
checks pass; final Rust/library, storage, format and lint receipts are recorded in
[value-flow-c-v0m-evidence.md](value-flow-c-v0m-evidence.md).

The sole source-bound uninstrumented release request on the **pre-review candidate**
hit the normal 60,000 ms deadline: 60.462 s child wall, 5,370,519,552-byte lifetime
peak RSS. It does not measure the revised production bytes. Its normal child limits,
corpus bindings and raw artifacts remain preserved; no second release build or
capture occurred. C-V0 remains failed; all six measured/projected ≤30 s / ≤2 GiB
request-delta obligations and final gates remain open. V4 stays gated. No scheduler,
further boundary refinement, public contract change or performance claim.


### C-V0n: localize the remaining first-root cost

C-V0m candidate 2 passed full sole Astra xhigh review; its evidence records
owner verification. One historical candidate-1 query hit SemanticDeadline.
Select one reversible, source-bound diagnostic of current accepted production:
phase timings, O(1) counters/current memory at phase boundaries, and one short
PID-bound stack sample. No exhaustive allocation census or retry loop. Restore
exact production bytes, preserve normal child limits and historical evidence,
and report an actionable source-supported bottleneck or the precise remaining
uncertainty. No optimization, scheduler, V4, gate waiver or full campaign is
authorized. C-V0 remains failed until its full measured/projected proof passes.

C-V0n diagnostic is complete; see [bounded evidence](value-flow-c-v0n-evidence.md).
The one request hit SemanticDeadline at 60.493 s: facts 33.520 s,
initialization 1.752 s, first propagation censored. One sample identifies
Graph effect-admission membership scanning as a source-supported next correction
candidate, with no quantified whole-request benefit. Exact production was
restored before runtime. No correction is implemented or authorized by this
result; sole Astra xhigh review is pending. All C-V0/V4 and final gates remain.


### C-V0o: indexed effect admission

C-V0n's accepted diagnostic identifies repeated linear membership in
Graph::promote_effect during Facts. Implement one membership index behind
the existing effect-admission owner, retaining the ordered effect vector,
backfill/new-boundary/promotion behavior and scoped/global semantics. Prove
final-output preservation and account for added storage; no frozen request
inside this correction. Measure only accepted final bytes in a later step.
C-V0 remains failed, V4 gated and every final obligation unchanged.

C-V0o implementation (2026-11-02): the Graph-owned lazy dense-ID bitset now
admits activation candidates, new global boundaries and promoted existing
boundaries through one private operation. The ordered vector, IDs, first-admission
order and scoped/global decisions remain unchanged. Final-answer preservation
and bounded fixture storage accounting are recorded in
[value-flow-c-v0o-evidence.md](value-flow-c-v0o-evidence.md). Sole Astra xhigh
engine review and format/lint finish the submission. This run performs no frozen
measurement; the owner will measure accepted final bytes later. C-V0 remains
failed, V4 gated, and all six measured plus projected ≤30 s direct / ≤2 GiB
request-delta, settled-footprint and C-N1/F obligations remain unchanged.


### C-V0p: measure accepted indexed effect admission

C-V0o candidate 1 passed full sole Astra xhigh review and engine checks. Build
its accepted final production bytes without instrumentation and capture the
unchanged first frozen request once, with explicit normal child limits and
source/build/corpus bindings. If still active after 30 seconds, at most one
short PID-bound stack sample may diagnose the already-long request; record
its perturbation. No instrumentation, other roots, retry or optimization.
Any failure stops this step. A favorable first root permits further gate work
but cannot certify all-six-root memory/projection requirements. V4 stays gated.

C-V0p measurement (2026-11-02): [evidence](value-flow-c-v0p-evidence.md) binds
one uninstrumented release to accepted C-V0o and records one unchanged first-root
request. It failed with SemanticDeadline at 60.707653537 s. The request was still
active at 30.006094183 s when the sole 1-s/10-ms sample began; final duration is
perturbed. Lifetime peak RSS is 5,199,114,240 bytes, not a request delta. The short
sample observes Graph::transfer during call dispatch, without whole-request
attribution or a selected fix. Corpus and existing histories are preserved.
C-V0 remains failed; all-six-root timing/projection and memory proof remain open.
V4 gated; remaining V5 and final footprint/C-N1/F obligations unchanged. No
further measurement or implementation follows this failed root.


### C-V0q: resolve and correct the sampled transfer cost

C-V0p's accepted first-root measurement still failed the deadline. Offline
analysis of its bound binary and recorded offsets may identify the expensive
operation inside Graph::transfer. Select at most one source-supported local
correction, with end-to-end preservation and bounded storage accounting.
No corpus capture, new sampling, scheduler or broader solver rewrite. If
attribution is insufficient, stop with that gap instead of a speculative fix.
C-V0 remains failed and V4 gated; all final obligations remain unchanged.

C-V0q offline disposition (2026-11-02): [evidence](value-flow-c-v0q-evidence.md)
validates the captured binary UUID/slide and maps recorded offsets to required
edge copying, adjacency pushes, unknown-destination checks and include replay.
The source snapshot clone is separately identifiable at +1974, but the printed
transfer stacks do not attribute cost to it. No concrete removable work is
supported, so implementation stopped and all production/build inputs remain
unchanged. No new measurement or correctness rerun is claimed; historical
captures and accepted proof remain intact. Sole Astra xhigh review is pending.
C-V0 remains failed, V4 gated, and all final obligations remain unchanged.

### Solver complexity correction (Part V sequencing step 1)

Status (2026-11-10): [evidence](value-flow-solver-complexity-evidence.md).
One solver owner, `solve/watches.rs`, now holds lookup watches. It removes the
exact-lookup scan per keyless change and the looked-up retain scan. A keyed
public change now replays only the watchers that can observe it. Replays of
other names are kept when their own state changed since the owner's last
replay, which keeps the replay schedule. `Graph::next_public_change` returns
each change together with those names. Three scaling tests failed on the
pre-change solver in registered run `vrun-d5442847` and pass in
`vrun-d6d71091`, with linear counted work. A 1,350-request comparison over all
44 fixture families was identical. The `observe-target` and `class-returns`
corpus answers were identical to the c-v0p release, as diagnostics only:
68.9 s and 72.8 s wall, about 8.5 GB peak footprint. No claim about the 30 s
or 2 GiB limits; uncommitted. First review found blocking items; the fixes
await re-review. V4 follows.

### Value-flow determinism (Part V)

Status (2026-11-11): [evidence](value-flow-determinism-evidence.md). Answers no
longer depend on hash iteration order. `finish_descriptors` created effects
in `HashSet` order, and that order picked which same-site message an answer
kept. The pending-write, pending-private and pending-backing sets,
`Graph::references` and the derived classes per base are now ordered. Ties in
the sort of unbound slots break by slot. The module denies
`clippy::iter_over_hash_type` and `clippy::disallowed_methods`; `clippy.toml`
lists hash iteration methods, explicit `into_iter`/`extend`/`from_iter` and
the std adaptors and consumers that take an `IntoIterator` argument (`chain`,
`zip`, `flatten`, `flat_map`, comparisons, `splice`). The package allows the
lint elsewhere, and each audited use is allowed in place with its reason.
Registered lint runs `vrun-775a7fdd` and `vrun-ef8e8cb1` rejected fourteen
probe forms. Generic `for` loops over `IntoIterator` parameters, formatting
and iterators returned from other modules remain outside the lint. A
final-answer test of 64 repeated library, service and direct requests failed
in `vrun-fa1456eb` and passes now; a repeated-solve graph fingerprint test
fails when any of four changed sites is reverted. The 1,350-request
comparison and both corpus answers are unchanged. Finding, not fixed:
`finish_descriptors` is quadratic on a chain of private stores (n+1 passes;
entries examined 8,320 / 33,024 / 131,584 at 64 / 128 / 256), predating this
increment. No claim about the 30 s or 2 GiB limits; uncommitted.
