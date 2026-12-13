# Diagnostic rendering continuation: P2a evidence

Owner certification: run `run-69983c50-2d3a-4266-933b-d0c5356645af`
completed successfully. Its round-two Opus 5.5 xhigh review and format/lint
checks passed; the audit is saved as `.cc/temp/p2a-owner-audit.json`. The
pending-review statements below preserve the implementer's handoff chronology.
The final advisory requires a fresh explicit compatibility batch if P2b
changes the dedicated oracle or shared instrumentation; P2b will run that batch
in either case. Production correction remains the next increment.

## Scope and operating envelope

This proof increment runs above HEAD `1d20353` with the previously accepted,
uncommitted F implementation preserved. It changes no production Rust. The
explicit F instruction authorizes the work; the ticket's proposal-only text is
historical. The run charter and `AGENTS.md` govern failure preservation and
require an actual final-query difference before recommending a correction.

The operating envelope is the local, single-author CLI and serialized
per-project service described in `ENVELOPE.md`: independent worktrees, hostile
source bytes, request-local semantic state, no new network, persistence,
concurrency, retry or public API mechanism. This increment concerns diagnostic
rendering during a semantic query, not Q4's public summary budget.

## Owners and admission

| Operation | Native 7.0.2 owner | Product owner / caller |
| --- | --- | --- |
| Querying the selected declaration | `GetTypeOfSymbol`, initializer checking and `resolveCall` | `Project::type_of`, declaration/initializer demand and `calls.rs::resolve_call_completion` |
| Property/index incompatibility | `checkIndexConstraints` → `checkIndexConstraintForProperty` | `type_checks/indexes.rs::check_index_constraints_completion` and property completion |
| Missing member reporting | property access / nonexistent property reporting | `access.rs` and its report completion |
| Complete diagnostic type string | `TypeToString` → `typeToString` → `typeToStringEx`; exported `TypeToStringEx` delegates to the same private owner | `native_display.rs::raw_diagnostic_type_display_completion`; observed wrapper `diagnostic_type_display_completion` |
| Node entry before primitive/alias dispatch | `NodeBuilder.TypeToTypeNode` → `NodeBuilderImpl.typeToTypeNode` | `diagnostic_type_node` → `type_display_view_completion(...).admit()` |
| Reduction and its installed state | `getReducedType`, `getReducedUnionType`, composite properties and apparent globals | `structure.rs::reduced_type_completion`, existing global/property owners |
| Structural children / alias arguments | recursive `typeToTypeNode`, type lists and alias serialization | existing diagnostic child operations and `NativeCompletion` combinators |
| Serialized-node cache | `visitAndTransformType`, native symbol tracker | `native_display/cache.rs::diagnostic_visit` |
| Final oracle summary | harness `TypeToString(typ)` after `beforeSummary` | No diagnostic counterpart: Q4 has its own public renderer |

The raw display entry increments serialization level, creates a context, runs
the node operation, restores the level even on an outer error, then prints a
completed node. Native recursion stops at level 2. Approximate node-builder
length limits are 160 / 1,000,000; final printer limits are 320 / 2,000,000
bytes, depending on `noErrorTruncation`/flags. These are not Q4's 512-byte,
32-level product limits. `IgnoreErrors` is a native builder flag, not permission
to admit acquired invalid dependencies.

Preparation delegates reduction and then reads established metadata. Its view
contains the reduced node identity and a structural body selected from display
origin metadata. The origin is spelling information, never a new semantic
identity or another preparation visit. P1a deliberately retained immediate
admission before diagnostic primitive/alias dispatch. Recursive child/list,
property, signature, index, conditional and substitution operations already
propagate many completed recoveries. An outer error has no native value and
must interrupt; it cannot be converted into an invented node.

Reduction caches retain their native timing: an intersection installs its
clean computed marker before walking properties; an unchanged result leaves
that marker clean, and that invocation's recovery is not a new cached
acquisition. Union and changed-to-never results have their existing completion
rules. This increment must not repair continuation by rerunning reduction.

The diagnostic cache keys type, flags, internal flags and enclosing scope.
Nil-enclosing transforms install but do not read entries. Completed recovery is
cacheable unless native builder diagnostic/error state vetoes installation;
interrupted work is not. Entries hold source-free completions, length,
truncation and tracked symbols. Replay retains those boundaries. The observed
outer wrapper attaches the consumer to a copy after the cache boundary. Index
reporting sequences property display, key display and value display; callers
must not reconstruct child serialization to compensate for early admission.

## Bounded selection

Two families, four source templates, eight ordinary rows: `index` and
`missing-member`, each with a failed or repaired later property annotation,
each with missing or restored `String`. The first displayed property is
`{} & string`; the later property is `MissingLater` or `boolean`. All other
primitive/global interfaces come from a small dedicated declaration file.
Fixtures live in `fixtures/types/diagnostic-continuation`; the dedicated oracle
is `tools/type-diagnostic-continuation-oracle.test.mjs`.

The index family follows the established diagnostic-display control: a call
with an explicit object type argument whose `value` property conflicts with a
number index signature. Its selected declaration has native type `number`.
The missing-member family reports `receiver.absent` on the same two-field
object. Neither requires generic instantiation work beyond the existing
control's ordinary call/type-argument checking. These small strings do not
approach truncation; no `noErrorTruncation` matrix is justified. Strict is fixed;
loose is not assumed to establish a different acquisition order.

## Observation contract

The existing presentation-reduction observer records reduction/apparent-global
operations and acquisition offsets. The diagnostic cache observer records
serialization visits and symbol tracking. The typed acquisition observer
records actual type/symbol demands. Those streams alone do not bracket every
primitive node entry or complete diagnostic string.

The new opt-in `inspectDiagnosticContinuation` overlay brackets only
`typeToStringEx` and `typeToTypeNode`. It records entry/exit, existing flags,
serialization level, current-node positions and offsets into existing streams.
It does not call a semantic getter, allocate compiler IDs, alter a return,
branch or cache, add type/symbol demand, or alter process handling. Deferred
exit observation adds no compiler cleanup. Initialization lookups, internal
string/node intervals before `beforeSummary`, and final-summary intervals are
kept separate. Observation counters are not semantic identities.
The observer captures flags at entry and reuses them in its exit closure;
flags are invocation labels, not evidence of flag restoration. The oracle
therefore compares operation pairing and the serialization level read at
exit, not captured flags. It also pairs typed acquisition entry/exit records
and asserts that each row's first internal diagnostic string is nested inside
`getTypeOfSymbol(answer)`. In the missing-member family it additionally
asserts nesting inside `checkExpressionEx(receiver.absent)`, itself inside the
selected query. This makes the query-phase claim executable.

Each row uses fresh ordinary hook requests with and without the new observer,
and a fresh pinned API request. Equality after deleting only the new counter
and observation keys compares the complete returned hook record, including
old acquisitions/cache events, diagnostic codes, failures, options, input
hashes, summary and error status, before and after final summary. This is
bounded output/observation equivalence, not timing, allocation or universal
semantic equivalence. API diagnostics come from a separate checker and do not
prove the hook's acquisition order by themselves.

## Native results, phases and expected admission

The pinned Go source is commit `2bd066d87f5bafd315be9f40889d0a60b9e58e0b`,
tag `typescript/v7.0.2`. All eight rows returned ordinary pinned hook/API results. Every hook reports
one checker, baseline history and no `demandFailures`; the missing-member
rows nevertheless have native `errorType: true`, which is an ordinary type
result, not a process failure. The native `any` spelling never licenses a
successful product answer. Source/options/positions and input SHA-256 values
are stored in each immutable ordinary record.

| Family / later annotation | String | Native result | Before-summary diagnostic codes | Product contract |
| --- | --- | --- | --- | --- |
| index / missing | absent | `number`, non-error | 2318, 2411, 2304 | Invalid; second witness: earlier unresolved primary, one unresolved cause, String pair, then two later unresolved causes |
| index / missing | supplied | `number`, non-error | 2411, 2304 | Invalid: unresolved primary followed by three unresolved causes |
| index / repaired | absent | `number`, non-error | 2318, 2411 | Invalid: consumed String recovery |
| index / repaired | supplied | `number`, non-error | 2411 | Found `number`; diagnostic incompatibility alone is not an acquired error dependency |
| missing-member / missing | absent | `any`, error | 2318, 2304, 2339 | Invalid; retain all five ordered later causes below |
| missing-member / missing | supplied | `any`, error | 2304, 2339 | Invalid; two later annotation reads then absent-property recovery |
| missing-member / repaired | absent | `any`, error | 2318, 2339 | Invalid; String recovery then absent-property recovery |
| missing-member / repaired | supplied | `any`, error | 2339 | Invalid; absent-property recovery after the earlier non-value-symbol recovery |

Diagnostic codes above are the hook's accumulated set/order as returned; they
are not an acquisition timeline. The separate API diagnostic for the failed
missing-member row is `Property 'absent' does not exist on type '{ first: {} &
string; second: MissingLater; }'.` It identifies the concrete diagnostic but
only the typed hook acquisitions prove its dependencies.

### Distinguishing missing-member row

The exact source (`missing-member-failed.ts`) is:

```ts
declare const receiver: { first: {} & string; second: MissingLater };
const /*#query*/answer = receiver.absent;
```

Query `answer` at line 2, column 17; `strict: true`, `noLib: true`, files
`missing-member-failed.ts` and `globals.d.ts`. The restored-global variant adds
`string.d.ts`; the repaired source changes only `MissingLater` to `boolean`.
Positions below are 1-based product/API positions; native `pos`/`end` are
0-based byte offsets, and `pos` can include leading trivia. The fixture is
ASCII, so byte/UTF-16 offsets coincide. Typed acquisitions are zero-indexed;
presentation and boundary observation suffixes start at 1.

1. **Initialization:** presentation 13–15 resolves missing `String`, including
   fallback 14. Acquisition offset is zero, no current-node position. This
   creates the native empty-object fallback but alone does not invalidate
   the query.
2. **Earlier semantic recovery:** acquisition 9 returns `errorType` from
   `getTypeOfSymbol` on the anonymous type's non-value symbol during
   `typeHasStaticProperty`. It precedes diagnostic rendering. The product
   correctly retains this primary error; P2a does not replace it with String.
3. **Internal diagnostic:** boundary 1 enters `typeToStringEx` at native
   current-node range `[94,110)`, acquisition offset 10, presentation offset
   67; boundary 2 enters the root node. This is the actual property-access
   report, inside `getTypeOfSymbol(answer)` → `checkExpressionEx`.
4. **Recovered preparation:** boundary 3 enters the `first` property's node
   at presentation 69, acquisition offset 20. `getReducedType` of the
   intersection occupies presentation 70–87. Its nested `getApparentType`
   exit 83 consumes String (`inputFlags: 32`, `emptyObject: true`). Reduction
   exits with the same non-error intersection value. Boundaries 4–7 then
   serialize its two constituent children; boundary 8 completes that node
   at presentation 91. Thus recovery belongs to entry preparation, and
   native node serialization really continues after it.
5. **Distinct later dependency:** acquisition 20 enters `getTypeOfSymbol` for
   `second`; 21 enters its type annotation; 22 exits `getTypeFromTypeNode`
   with error at `[53,66)`, enclosing token `MissingLater` at `[54,66)`;
   23 exits the first `getTypeOfSymbol(second)` with error. Acquisitions 24–25
   repeat the property-symbol read. Both property reads occur after String
   consumption, inside the same diagnostic string. Boundary 12 closes the
   string at acquisition offset 26, presentation 93.
6. **Remaining semantic work:** access/expression and selected declaration
   complete at acquisitions 26–27. Native missing access produces its own
   error type after diagnostic reporting. The product's existing access
   completion owns that recovery; it is not a display-only invented value.
7. **Oracle summary:** `beforeSummary` has 28 acquisitions and 12 boundary
   events. Boundaries 13–16 then render final `any`, starting at presentation
   103 and ending at 105. They add zero typed acquisitions. The witness is
   wholly before this summary, not discovered by later oracle traversal.

Restoring String gives the same semantic order with `emptyObject: false` at
presentation 82, and the same later error exits 22, 23 and 25. Repairing the
annotation makes those later type reads non-error. Plain versus observed hook
records are equal after erasing only the new boundary keys on **every row**.
The existing primitive intersection observer proves an actual consumed
fallback; native diagnostic-code presence alone is never used for that claim.

### Second witness: index-failed-missing

The index annotation is already checked before diagnostic entry (failed exits
21, 24, 25), but that does not absorb later acquisitions of the same failure.
The internal diagnostic string spans acquisition offsets **42–50**. String
is consumed at offset **46**, then `getTypeOfSymbol(second)` returns error
completions at acquisitions **47 and 49** inside that string. These two later
reads are separate acquired completions even though they return an already
known unresolved annotation. `analysis.rs::append_causes` preserves their
order and multiplicity; it does not deduplicate them.

This row is a **second witness of the continuation defect**, not a correct
control. The initial evidence misclassified it by requiring a newly discovered
annotation. The contract requires preservation of all acquired causes, not
only the first discovery of a dependency. The existing native records and
final product outcomes already prove the omission; no new candidate or
capture is needed to establish it. No extra source family, alias/argument
case, loose profile, or truncation profile was explored.

## Final public-query proof

`Project::type_of` was called for all eight rows with summary-only,
expansion depth 0 and expansion depth 2 (24 outcomes per run). The temporary
integration test collected complete final answers, not private evaluator
results. Both RED runs fail an assertion about missing later evidence, with
successful setup and execution. The stronger RED checks primary kind, reason,
message, path, position and omission metadata before comparing the complete
expected ordered cause list. Its exact source, fixture/config bytes, terminal
JSON, extracted runner output, actual outcomes and hashes are archived under
`.cc/temp/p2a/receipts/red-exact/`. The earlier broad RED is retained separately
under `red/`; only the stronger RED has an archived executable digest.

For `missing-member-failed-missing`, the expected final failure is:

- Primary: `InvalidSemantic / ErrorType`, message `native getTypeOfSymbol
  consumed a non-value symbol`, path ending in `missing-member-failed.ts`,
  start **2:26** (the access expression; retained range ends at **2:41**).
- Cause 1: `ErrorType`, `global type 'String' dependency consumed compiler
  recovery`, `missing-member-failed.ts` **2:35–2:41**.
- Cause 2: `UnresolvedSymbol`, `Cannot find global type 'String'.`, no location.
- Causes 3 and 4: each `UnresolvedSymbol`, ``cannot find `MissingLater` ``,
  `missing-member-failed.ts` **1:55–1:67**. Two native property reads are
  separate acquired completions; the contract does not deduplicate them.
- Cause 5: `ErrorType`, `property and applicable index signature are absent`,
  `missing-member-failed.ts` **2:35–2:41**.
- `omitted_causes: None` (JSON omission / null in the oracle's expectation
  record), not an omitted suffix that could explain the absent entries.

The current product returns the same primary and only causes 1–2, with
`omitted_causes: None`, for all three request modes. The immediate admission in
`diagnostic_type_node` turns completed reduction recovery into an outer error;
the surrounding object/completion chain consequently cannot reach `second`,
and the access operation cannot finish its own recovered absent-property
result. This is a public causal-output defect, not a change from success to
failure. The source trace and controls localize it to diagnostic continuation;
no instrumentation was added to production.

The supplied-String, failed-annotation control returns causes 3–5 in order;
the supplied-String, repaired-annotation control returns just cause 5. Both
retain the same primary. The missing-String, repaired-annotation observation
also omits the later access recovery; it is recorded as another effect of the
same stop, not endorsed by a lasting test. The index outcomes also have the
expected invalid/found classifications, but `index-failed-missing` has a proven
cause omission despite its correct invalid classification.

For **`index-failed-missing`**, the expected final failure is:

- Primary: `InvalidSemantic / UnresolvedSymbol`, message
  ``cannot find `MissingLater` ``, path ending in `index-failed.ts`,
  start **2:73**, retained range ending at **2:85**.
- Cause 1: `UnresolvedSymbol`, ``cannot find `MissingLater` ``,
  `index-failed.ts` **2:73–2:85** (acquired before diagnostic rendering).
- Cause 2: `ErrorType`, `global type 'String' dependency consumed compiler
  recovery`, `index-failed.ts` **2:34–2:112**.
- Cause 3: `UnresolvedSymbol`, `Cannot find global type 'String'.`, no location.
- Causes 4 and 5: each `UnresolvedSymbol`, ``cannot find `MissingLater` ``,
  `index-failed.ts` **2:73–2:85**, from the later diagnostic reads 47 and 49.
- `omitted_causes: None`.

The archived `red-exact/ordinary-records/product-outcomes.txt` shows the same
primary and only causes 1–3 for summary-only, expansion depth 0 and depth 2.
In `index-failed-supplied`, the same primary is followed by **three**
`MissingLater` causes, with no omission: one earlier acquired cause and two
later diagnostic reads. Both configurations' full expected cause sequences
are now explicit in the oracle's `expectedProductAdmission` record. The
initial temporary test asserted the missing-member RED and recorded the index
outcomes without asserting them; this second witness is established by those
recorded final outcomes, the pinned acquisition order and the existing
non-deduplication contract. No fresh index assertion RED is claimed here.

The failing file was archived and removed from `tests/`. The lasting
`tests/type_diagnostic_continuation.rs` asserts only correct controls: the two
supplied-String missing-member outcomes, and the repaired index case with
missing/supplied String. It checks final failures and locations/causes or found
`number` across the three public request modes (12 controls). These are proof
controls for existing behavior, not a production fix or a characterization of
the defective output.

## Decision for the next bounded workflow

Select **P2b: keep completed preparation recovery through the whole existing
diagnostic node operation**. `type_display_view_completion` and reduction
already preserve the native value and recovery. The diagnostic node owner
should use that completion to perform its existing primitive/alias dispatch
and remaining serialization, returning a completion to its existing callers.
Names and exact decomposition remain implementation choices; this evidence
does not prescribe converting every serializer helper or replacing caches.

Compare two alternatives on this case:

- **Owner-level completion:** the node operation hides entry reduction and
  continuation as one operation. Existing recursive children automatically
  retain later property reads; callers receive a completed node plus ordered
  recovery. The raw string operation still restores context/serialization
  state before returning, and its observed wrapper remains the location
  boundary. This uses the existing completion abstraction and shared owner.
- **Caller workarounds:** access/index/relation reporters catch reduction
  failure, demand known later fields, or render again. They would need to know
  serializer dispatch, aliases, origin selection, native flags, truncation,
  cache history and which recovery had a native value. Rerendering can read the
  already-installed clean intersection marker and lose the original evidence.
  This duplicates decisions and creates order-sensitive caller protocols.

The first reduces concrete change amplification and caller knowledge
(Ousterhout: information hiding, complete operations, pull complexity into the
owner). A serializer-wide rewrite is neither justified nor required by this
bounded witness. Outer nonrecoverable errors still interrupt; no synthesized
node or successful recovery admission is authorized.

P2b obligations:

1. Restore the archived exact RED through `Project::type_of`, reconfirm it
   against its single registered test file, then repair only the diagnostic
   entry continuation. Preserve the prior primary, five causes in exact order,
   locations and omission metadata in summary/depth-0/depth-2 requests.
2. Keep the restored-global and repaired-dependency controls. Include
   `index-failed-missing` as the second witness: before fixing production,
   assert its unresolved primary followed by one `MissingLater` cause, the
   String consumed/unresolved pair, then two later `MissingLater` causes,
   with the exact locations and no omission, in summary/depth-0/depth-2
   requests. Its supplied-String control must retain the same primary and
   three `MissingLater` causes. Add an assertion for the repaired
   missing-String member case's later access recovery once fixed. These are
   already selected sources, not a new matrix. Use no recovery filter or
   cause deduplication.
3. Keep prepared-node versus structural-origin identity distinct, primitive
   and alias order, flags and recursive child visits intact. The evidence
   directly covers structural children, not alias-name/argument continuation;
   use source reasoning and existing alias controls, and add a narrowly
   justified alias control only if the chosen implementation affects it.
4. Preserve raw/observed and source-free cache boundaries, native installation
   vetoes and replay, intersection computed-marker timing, whole-failure
   precedence, and context restoration on both completed and outer-error paths.
   Do not move public Q4 admission or let its bounds govern diagnostics.
5. Run this dedicated oracle and the explicit diagnostic/reduction/cache
   compatibility files plus focused Rust display/control tests. Select any
   additional cleanup/cache regression from the actual code change; this
   proof's cold queries do not prove all warm cache histories. Finish required
   format/lint and Opus 5.5 xhigh review before claiming the correction.

N8d2 and its 96 accepted public controls stay closed. N8c failure/transport,
Q4's other early admissions, generic instantiation, diagnostic wording,
binder/test-service advisories, N9, C-N1 and Part V remain separate with their
existing owners in `flow-plan.md`. No evolving-switch oracle or historical
script was run. F is not complete.

## Validation and receipts

All commands were registered `cctl validate run` invocations, awaited serially.
Every test/harness invocation used explicit existing file paths and
`--require-match`; none used changed-scope selection or a directory argument.
No full Rust suite, raw cargo test, detached command or new workflow was run.
The registration calls their narrowed effective scope `changed`; this is not
the prohibited implicit changed-scope harness selection.

| Receipt directory | Run | Result |
| --- | --- | --- |
| `explore` | `vrun-9f294f22-aa23-4cd1-8a43-b8249c84e1b5` | Dedicated ordinary capture/equivalence: 1 test passed |
| `red` | `vrun-466155bb-a3f3-4ce1-a712-b736a0e989f5` | Genuine final-query missing-dependency assertion RED |
| `red-exact` | `vrun-9c5b54c2-7a9b-4cc4-a588-073d2c7cd8d7` | Genuine full-cause-list RED, three query modes |
| `dedicated` | `vrun-5b24430c-d7f1-4527-aca2-32160c9adfa8` | Final dedicated phase/acquisition oracle: 1 passed, zero skips |
| `compatibility` | `vrun-54dde4b9-7d8b-4f65-bdc5-0e54ab53d58b` | Six explicit oracle files: 24 passed, zero skips |
| `rust-checkpoint` | `vrun-589513ca-af7a-439b-a35f-2f880fe96a9f` | `tests/type_diagnostic_display.rs` and `tests/type_diagnostic_continuation.rs`: passed, zero skips |

The compatibility batch includes this dedicated oracle, the requested native
diagnostic-display, native-recovery-display and presentation-reduction
oracles, plus `type-native-diagnostic-acquisitions-oracle.test.mjs` and
`type-native-diagnostic-cache-oracle.test.mjs`. Those two additional ordinary
checks cover the existing typed acquisition and serialized cache observations
at the newly bracketed node/string boundaries. The extension is opt-in, and
old test requests/expectations remain unchanged. The P0 capture opt-in was not
created; no historical matrix or golden was recaptured.

The first registered format check found only formatting in the new correct
control test. Its suggested hunks were applied mechanically; the Rust
checkpoint used that formatted source. Format final status is recorded below.
Engine format/lint and Opus 5.5 xhigh review are the subsequent certification
gates, not accomplishments claimed by this implementation handoff.

Receipts are under `.cc/temp/p2a/receipts/`. Each `run.json` records exact argv,
UTC start/end, exit code, and before/after source SHA-256 maps; `terminal.txt`
retains the complete cctl response. Failed runs also have extracted complete
runner output. Registered passing wrappers emit bounded summaries rather than
per-test stdout; these are preserved without inventing fuller output. Native
records under each `ordinary-records/` directory are copies, never rewritten
by later runs. Writable outputs use `.cc/temp/diagnostic-continuation/`.

The decisive RED and final dedicated/batch/Rust inputs were unchanged during
each command. During the initial exploration only the new evidence document
was added; no compiler/test input changed. `red-exact/inputs/` preserves every
fixture/config byte and `type_diagnostic_continuation_red.rs` its complete test
source. `source-bound-inputs/` preserves the oracle and original hook bytes,
plus the new control test before its format-only correction; the final test
source hash is in `rust-checkpoint/run.json`. The original `final-integrity.json` receipt
covers the first handoff bytes; the review follow-up receipt below covers this
revision without changing that historical inventory.

The stronger RED executable SHA-256 is
`111ad4fedc898c61777e544f052c0a1229d3cfeefc2922449b717c5ebd9e6b8a`.
The ordinary observed hook's compiled identity is
`4061dfcebf9c5c458e69b072d69361580e8002e14bae66a8bb996e8d6b7402a2`,
its binary SHA-256 is
`458c15430ea8e30ecada517e0b018d6f8dc8828a89b68e540ab351643d68bccc`.
The paired plain hook identity is
`b90a0e806f5a62653cc22ab2ee145b6c7c394c65c711a49fd2a660abcaf0c520`,
its binary SHA-256 is
`38a98dffb7b524ea199fa241b76357186752cd9e42cd45d96428409539c45080`.
`compiler-builds/` preserves both manifests and overlay bytes; their binary
digests were verified against the immutable compiled cache. Manifests include
the pinned source, Go environment, compilation command and every overlay
hash. Each ordinary request still starts a fresh process/checker: compilation
reuse is not semantic-state reuse.

Final registered format passed as
`vrun-92e55fa6-b5c3-4c04-b8a2-74c1ad70a273`; receipt `format-final/`.
No lint or review certification is inferred from that check.

## Invariant audit and handoff limits

- **Proof only / preservation:** the baseline SHA-256 inventory covers every
  pre-existing tracked or untracked, non-ignored file. The only changed
  pre-existing files are the three concise status documents and
  `tools/type-oracle.mjs`. Removing exactly the opt-in observer block from the
  latter reproduces its baseline hash. All production Rust, N8d2 files, old
  tests, fixtures/goldens and prior hook changes are byte-identical.
- **Phase identity:** executable interval assertions place the String
  reduction and later property reads inside an internal diagnostic string;
  initialization and the final summary have separately recorded offsets.
- **Failure contract:** the exact RED asserts a whole invalid failure, retains
  the earlier primary, requires all later causes in order and no omission,
  and never asserts a successful fallback. Correct controls assert only
  pinned acquired failures or the healthy index query.
- **Bounded evidence:** the fixture inventory contains exactly four candidate
  `.ts` source templates, two global declaration controls and eight configs.
  No extra options, evolving-switch run, process failure experiment or large
  matrix capture was added. The existing required compatibility suites ran
  with their unchanged ordinary expectations.
- **Working handoff:** both RED sources and their outputs are archived; the
  temporary failing file is absent from `tests/`. The final correct tests
  pass. Validation is terminal, with no detached or running command and no
  commit, merge or newly launched workflow. `final-integrity.json` records the first handoff
  preservation comparisons, delivered-file hashes and receipt inventory. The
  review follow-up audit records this revision separately.

This establishes the diagnostic continuation defect through the missing-member
and index witnesses and their relevant controls, not universal serializer
conformance. Warm replay, alias-specific
continuation, outer nonrecoverable cleanup and other early admissions remain
bounded P2b validation obligations or their separately named owners; the
current proof does not manufacture evidence for them. The next workflow may
repair the complete diagnostic node operation under those obligations after
this evidence increment's engine review. The first handoff claimed no review certification. Review dispositions for
this revision are recorded below; acceptance of the revised evidence remains
a subsequent gate.

## First review follow-up

The blocking ac-5 finding is **accepted and addressed**. Revision 1 wrongly
called `index-failed-missing` a control because its unresolved annotation was
already known. That inference contradicted the charter's `failure-contract`
and `analysis.rs::append_causes`: later acquisitions of the same failure must
still appear in order. The corrected second-witness section gives offsets
46, 47 and 49, the full primary/five-cause expectation and the observed missing
suffix in all three public modes. The matrix contract and oracle
`expectedProductAdmission` now include that complete sequence and the
supplied-String control's primary/three-cause sequence. P2b obligation 2
explicitly requires the index regression. No new source template, production
fix or fresh index assertion RED is claimed; the immutable original native
and final-query records already establish the finding.

Both optional advice items are **addressed within scope**:

- Removed the captured-flags equality check and documented why it cannot
  establish restoration. The serialization-level comparison remains: it
  compares a field read at both boundaries. Shared instrumentation is
  unchanged.
- Added typed-acquisition interval pairing and containment assertions. Each
  row's first internal diagnostic must lie inside `getTypeOfSymbol(answer)`;
  the missing-member rows additionally require containment within
  `checkExpressionEx(receiver.absent)`, itself nested inside the selected
  query. The output records those intervals as `phaseEvidence.queryNesting`.

The revised dedicated oracle passed under registered run
`vrun-da3be694-e313-48bf-ad8a-f5bf091551f2`: **one explicit file, one test passed,
zero skips**, from **2026-10-27 00:57:22 UTC** to **00:57:33 UTC**. Exact argv,
terminal output, unchanged before/after input hashes, compiler manifests and
fresh ordinary records are in `.cc/temp/p2a/receipts/review-dedicated/`.
This reruns the same eight rows solely to validate the changed assertions and
expectation metadata; it adds no matrix and changes no old expectation or
historical record. A receipt comparison confirms that every row's source,
request, native answer, plain answer and API answer exactly matches the
original dedicated receipt. The new output differs only in proof/expectation
metadata.

Only this dedicated oracle and two status/evidence documents changed in this
follow-up. Production Rust, Rust controls, fixtures, shared instrumentation
and all other oracle files are unchanged. The earlier explicit compatibility
batch, Rust checkpoint and format receipts remain historical evidence; they
were not rerun because their inputs were not changed by this revision. The
new directly affected oracle was run alone through the registered command.
This is an evidence correction and strengthened proof assertions, not a
production behavior change requiring another product RED/green loop.

`review-follow-up/integrity.json` records the follow-up baseline comparison,
unchanged historical receipt hashes, final revised file hashes and validation
record. The original `final-integrity.json` remains immutable and describes
revision 1. The corrected document is published for re-review; no successful
re-review or engine certification is claimed here. No finding was declined
or deferred as outside scope, and the separate F owners remain unchanged.
