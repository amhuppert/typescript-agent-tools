# Signature-summary continuation implementation (P4b)

P4b completes the existing public signature-summary operation through expanded
parameters, parameter type display and return type display. Actual native values
and their acquired recovery now reach the invocation's final admission. Invalid
dependencies still produce whole `InvalidSemantic/UnresolvedSymbol` failures;
useful compiler strings do not become successful product answers. Capability F
is not complete. This is uncommitted work above HEAD `1d20353`.

## Scope, authority and design

The governing sources are AGENTS.md, accepted P4a revision 2, the presentation
contract and the P4b charter, in that order. Explicit user authorization for F
implementation supersedes historical proposal-only wording. The local
single-author CLI/service envelope requires no new protocol, persistent state,
service mechanism or public option.

Only `src/project/semantic/presentation.rs` changes in production relative to
the starting worktree. `ExpandedSignature` consumes the completed lists from
`expanded_parameters_completion(..., true, ...)`. Its outer error still goes to
`SignatureParameters` before any sequence read. First-list selection, original
signature identity and the post-expansion interior-variadic fallback are intact.

`SummaryPart::Parameter` obtains `demand_completion(parameter.display_type)`.
Only its Ok completion enters `SummaryContext::sequence`; the original demand
and resulting type/error enter the existing `summary_demand_result` boundary.
That operation still classifies child formatting errors with Deferred or
failed-property identity and rolls back failed literal spelling. Type formatting
still precedes parameter-name work. `SignatureReturnOperand` similarly consumes
`get_return_type_of_signature_completion`, preserving the observed returned copy
and source-free raw cache. The preceding predicate question remains separate.
Recovered returns allow admitted later overload/member clauses to run.

No new abstraction or serializer is needed: the existing complete-summary owner
already hides sequencing, child classification and final admission. The
Ousterhout alternative of catches/rereads in root, graph and Q5 callers would
spread ordering and provenance obligations across callers and duplicate reads.
A presentation-wide demand API conversion would exceed the demonstrated need.
The chosen small owner correction reuses the complete operations already
available, without changing native policy or giving callers a new protocol.

`Result::and_then` passes only actual completions to `NativeSequence::read` in
the two type arms. An outer error skips that closure. Permitted unsupported
leaves can therefore be classified without poisoning and resuming a sequence;
unhandled errors reach `finish`, which composes earlier recovery and preserves
resource/I/O/internal whole-operation precedence. The sequence is invocation
local. There is no deduplication by name, location, type identity or symbol.

## Pre-change audit and proof

The audit preceded production changes and is preserved in
`.cc/temp/p4b/receipts/cause-audit.md`, with full cause-assertion searches and
selected contextual excerpts beside it. It searched empty and positive counts,
indexed causes, dynamic lists and omission fields, including Q5. It followed the
actual boundary rather than classifying tests by syntax alone:

- Ordinary invalid parameters in `type_signatures` enter public display, but the
  existing test asserts the primary dependency only. Predicate and generic
  constraint/default failures stop at separately owned admissions.
- `type_structured_signatures` missing parameter/return/this/construct cases are
  call-comparison failures before public display. Declaration/source/predicate
  checks, relation/overload failures and native diagnostic display likewise are
  not public signature continuation. Their existing causes remain unchanged.
- P3b `accessor-failed` selects plain-property display because its write type is
  errorType. Its repaired modes do not prove recovered signature operands.
  Property inference/composite reads fail at establishment. Presentation bounds,
  unsupported identities and graph inventory remain compatibility obligations.
- No existing cause expectation was migrated. The audit-affected compatibility
  files are named in the focused Rust receipt, alongside all required files.

The archived P4a test was promoted into
`tests/type_signature_summary_continuation.rs`, alongside its lasting repaired
controls. The first fresh exact-file run reproduced all 15 expected missing-cause
outcomes across three modes, with the nine original correct outcomes intact.
The root contract remains S,P,S,R; P,R; R; none; A,P,R; P,R; none; R,Q in the
original row order. Exact primary fields, secondary fields and source ranges,
ordered multiplicity and `omitted_causes == None` are asserted. Healthy graph
signatures still contain original p/s identities, not synthetic a/b inventory.

## New native-backed controls

`bounded-controls.json` holds small projections of fresh TypeScript Go 7.0.2
commit `2bd066d87f5bafd315be9f40889d0a60b9e58e0b` requests. They are independent
compiler expectations, not Rust-generated goldens. The dedicated oracle retains
all eight original rows and adds fresh observed/plain/API triples for the bounded
controls. It checks clean initial acquisition, input hashes, exact strings,
phase offsets, annotation failures, symbol reads and observer equivalence.
The observer and all original expectations are unchanged. Full requests,
answers, configs, source and compiler/overlay/executable hashes are in receipts.

| Witness | Public acquired failures | Native basis and limit |
|---|---|---|
| `order` | A,B,P,R | Expansion obtains both tuple arguments before p; secondary B precedes P despite its later source position. Synthetic a/b install clean computed types. |
| `method` | X,Y,Z | Ordinary result `{ m(x: X): Y; t: Z; }` enters parameter and return phases, then t. This does not prove the separate recovered-method-mode/zero-clause advisory. |
| `construct` | X,Y,Z | Construct signature rendering precedes later t. |
| `this` | X,R,Q | First signature's this operand, return, then a non-rest overload. Ordinary p is healthy; no claim about reordering two failed this/ordinary parameters. |
| `accessor` | X,Y,X,Y,Z | Non-error outer tuple identities `[X]`/`[Y]` retain accessor mode. Mode reads both; getter return and setter parameter consume the cached tuple annotations again; t is later. The native tuple identities are equal on each repeated read. Product completion caches replay their dependency evidence. |
| `accessor-gated` | X,Y,Z | Direct errorType read/write selects `{ a: X; t: Z; }`, with no signature phase. This is a passing boundary control, not a forced accessor signature. |
| optional / required initialized / trailing initialized | P,R each | Both strictNullChecks states, three request modes and repaired controls. Initial function-value acquisition is clean; display acquires P and R. |
| nominal `Holder` root, signature child | P,R only when graph enters child | Root and no-expansion/depth-zero controls succeed. Native separate `f.child` requests establish the anonymous child's display path. Public depths 1 and 2 supply actual graph execution proof. |

All shared-clause repairs have healthy exact-summary controls. Optional and
initialized fixtures select a function value use, avoiding declaration/body
checking. Initializers in these ambient declarations are syntactically admitted;
whole-program API diagnostics report TS2371, but that diagnostic enumeration
after display is not an acquisition or cause-count oracle.

The single Z for property t in the method, construct and accessor rows retains
the accepted P3b one-cause-per-property baseline. Native serialization reads t
twice with errorType; these public rows do not claim full native read-count
parity for property rendering. This is a retained boundary of the property
owner, not a deduplication rule. The repeated raw-rest S and accessor X/Y causes
come from distinct acquisitions in the existing public operation; a fixed
synthetic parameter instead holds a clean installed type.

The actual predicate remains `strict && !optional && initializer.is_some()`.
Only strict required-initialized p (before required q) creates ParameterDisplay.
Its owner `optional_parameter_read_completion` consumes the raw p completion once
and applies optionality. Loose required-initialized, ordinary optional and
trailing optional initialized parameters use raw display.

The strict required-initialized P,R count follows the explicit accepted P4a
revision 2 contract; it is not a claim of complete native acquisition-count
parity. Native `declaredParameterTypeContainsUndefined` rereads the P annotation
and recognizes errorType, suppressing implicit undefined. The pinned
`bounded-controls.json` records the same P annotation twice and six acquisitions
in the strict parameterDeclaration phase versus four in loose mode. The current
`requires_adding_implicit_undefined` owner omits that native eligibility check
and relies on union normalization. This is a fidelity limit belonging to that
predicate's owner, outside the charter's bounded presentation repair; a later
change requires its own native/public behavior proof. No optionality owner or
producer cache was changed. Healthy controls pin strict number-or-undefined
versus loose number, and optionality spelling separately.

The complete new matrix was RED before the production edit, then GREEN with the
same substantive assertions and unchanged test bytes. In addition to the original
15 omissions, this established 18 option-mode omissions, 15 order/shared-clause
omissions and two graph child-label omissions. Accessor gating and repaired
controls already passed. The first failing accessor retained X,Y,X but omitted
the later Y,Z; the correction retains the entire X,Y,X,Y,Z acquisition sequence.

## Bounds and caller contracts

A subsequent boundary strengthening restores the exact pre-production owner for
a separate RED, then restores the byte-identical fixed owner for GREEN. Its six
fixtures have repaired full signature spellings of 511, 512 and 513 bytes.
Native requests confirm both failed P/R operands are acquired even when native
text truncates under its separate policy. The public repaired 511/512-byte
spellings fit; 513 becomes `…`. All invalid variants retain P,R through complete
spelling rollback. This is summary-byte rollback proof, not graph omitted-edge
label or node/byte-limit coverage.

Q4 root and graph child labels have separate new final-query RED/GREEN proof.
Q5 constructs library/CLI checks are compatibility only. Their complete-summary
invocations retain their own sequences; there is no session-wide recovery state.
Existing tests preserve 32-visit nesting, independent graph bounds, unentered
children, unsupported leaves, expanded parameters and parameter-name behavior.
No cap policy, cache, synthetic symbol, predicate/type-parameter or name-copying
rule changes.

The accepted P3b caveat remains: complete_summary/graph_summary roll back literal
handles on formatting Err, not on an Ok spelling rejected by final sequence
admission. Current present/graph callers propagate whole failure; bounded_summary
owns fresh literals. This change introduces no catching/reusing caller and does
not claim a rollback-policy repair.

## Validation and integrity

All intervals below are UTC on 2026-10-27. Every registered receipt records stable inputs.

| Receipt / run | UTC interval | Result |
|---|---|---|
| `accepted-red` / `vrun-89141c8d-7a6a-4638-8420-48d6e8ebf8c9` | 04:23:24–04:23:40 | Expected RED: 15 original omitted-cause outcomes; original controls pass |
| `native-new-red-basis` / `vrun-a7c5eba3-8ca1-44e4-8242-f025daba8896` | 04:27:48–04:28:29 | Pass: original eight plus 27 new query rows; observed/plain/API triples |
| `complete-matrix-red` / `vrun-2da6e962-9665-4125-9906-e1659916fba8` | 04:28:41–04:28:51 | Expected RED: original 15, option 18, shared/order 15, graph 2 omissions |
| `complete-matrix-green` / `vrun-78c87d4e-c5c5-4f0b-a1ef-ac1b6c676794` | 04:29:21–04:30:41 | Pass: exact same test bytes as complete-matrix-red |
| `focused-rust` / `vrun-4f7216ff-948b-4f25-b670-c196eef34995` | 04:31:04–04:31:27 | Pass: 20 explicit required/audit-affected files, zero skips |
| `rollback-baseline-red` / `vrun-d89c8b33-c8f5-48b6-8898-885b44271751` | 04:32:48–04:34:16 | Expected RED: nine additional boundary omissions against original owner |
| `rollback-green` / `vrun-d8844616-423c-4490-906c-44165c27cc9a` | 04:34:36–04:36:02 | Pass: exact same boundary test bytes; identical fixed owner restored |
| `dedicated-final` / `vrun-17718f46-4e7a-4d33-9b54-f4b56876e271` | 04:36:52–04:37:39 | Pass: 2 tests; original eight plus 33 bounded query rows, zero skips |
| `signature-oracle-batch` / `vrun-ef120ed0-00b9-471a-b0ea-de3b4f14b6c3` | 04:37:52–04:38:23 | Pass: 4 explicit files, 17 tests, zero skips |
| `continuation-oracle-compatibility` / `vrun-272f1994-ab01-45be-9259-cec529edaed0` | 04:38:48–04:39:01 | Pass: 2 explicit files, 3 tests, zero skips |
| `rust-full-final` / `vrun-9b90521c-9adf-4d09-8c67-d37c807e78fd` | 04:39:18–04:45:47 | Pass: isolated full Rust; only three known non-Unicode filesystem skips |
| `format-final` / `vrun-97b03805-0097-4a58-a23b-acf17590f286` | 04:46:44–04:46:55 | Pass: registered format |
| `lint-final` / `vrun-28ce3564-935d-4529-b4e7-285c09ce77a0` | 04:47:05–04:49:02 | Pass: registered full lint, all targets |

The explicit signature batch is native-expanded-parameters, native-parameter-names,
native-signatures and the existing ordinary parameter-reads oracle. The latter is
included as compatibility for canonical parameter identity/option behavior.
Diagnostic-continuation and property-summary-continuation are the separate
compatibility batch. The focused Rust receipt lists all eleven required files
and nine audit-affected files. Boundary tests were then added with their own
exact-file RED/GREEN; production bytes remained the same as the first GREEN.
The final isolated full suite includes those final tests and fixtures.

The three actual full-suite skips were
`a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command`,
`a_working_directory_that_is_not_unicode_is_unsupported_input`, and
`an_included_file_without_a_unicode_name_is_unsupported`. This filesystem refuses
those names; no other skip was reported.

The suite left one private service from
`project_cli::no_ancestor_directory_is_searched_for_a_configuration`: PID 34709,
fixture process 34245, project ending
`tsparse-references-34245-12/child/tsconfig.json`, socket
`/tmp/tsps-34245-tsparse-references-34245-12/3125fdfece333fb0.sock`.
No same-worktree service existed before the full run. After checking its exact
worktree executable, command, start time and socket ownership, SIGTERM stopped
only that process and absence was verified. `private-service-cleanup.json`
records the observations, exact argv and UTC interval. The separate harness
lifecycle issue was not repaired.

`invariants.json` checks actual-completion consumption, outer-error gates,
original demand identity, first-list/fallback retention, unchanged caps and
final summary/classification owners, no new deduplication/fallback, exact
RED/GREEN test binding and original/fixed owner hashes. Final integrity receipts
bind the post-validation prose to unchanged tested production, tests, fixtures,
compiler/overlay and executable bytes. All prior uncommitted work outside the
six enumerated changed baseline files is preserved. Historical P4a evidence,
its archived RED and original oracle prefix retain their hashes. No task-owned
process, knowingly failing test or new commit remains.


The exact argv, UTC start/end, complete terminal output and before/after hashes
are under `.cc/temp/p4b/receipts/`. Registered validations are serialized and
awaited with stable inputs; status alone is never used for ordering. Exploratory
native probes are explicitly separated from registered certification. The
original eight-row assets, observer and historical proof records are preserved.
No generated Codex package, CLI operation/flag/selector/cap/failure code/service
or editing contract changes, so distribution regeneration does not apply.

## Review and remaining owners

The user reports that the requested review passed. Its two optional advisories
have the following dispositions:

- `run-d45fb22a-f1c4-4bb6-92c8-f50593894831.signature-continuation-fix:round:1:reviewer-1:1`
  — addressed. The multiplicity discussion now explicitly assigns the strict
  required-initialized annotation reread to the predicate owner's fidelity
  limit and the single property Z to the accepted P3b baseline. Neither count
  is presented as complete native read-count parity.
- `run-d45fb22a-f1c4-4bb6-92c8-f50593894831.signature-continuation-fix:round:1:reviewer-1:2`
  — declined. The explicit classify-before-read expressions remain clear,
  match P3b, and keep each established classification boundary visible. A new
  helper adds little for these three small arms; no production refactor is
  needed for this optional preference.

This follow-up changes only this document. Review-follow-up receipts bind its
before/after hashes to the unchanged tested source, tests, fixtures, observers,
compiler overlays and executables. Behavior suites are not rerun for this prose
clarification; the recorded RED/GREEN and final validation remain the evidence.

Parameter-name/predicate/type-parameter admissions, late argument/synthetic-array
recovery without proof, placeholder and property-mode advisories, union/enum,
generic instantiation, diagnostic wording, N8c, binder/service, N9, C-N1 and Part V
remain separate under the charter's non-goals. No unproved branch is automatically
repaired, and this work does not declare F complete.
