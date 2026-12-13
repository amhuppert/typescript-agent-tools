# Capability F: design evidence

**2026-12-13 · Validated locally on Linux, unreleased.** See the
[final validation](flow-final-validation.md) for `4f62216` and the
[plan's evidence index](flow-plan.md#current-status) for limitations,
including unverified N8c failures. The [Linux C-N1 update](flow-corpus-checkpoint-linux.md#the-restated-gate)
and [C-V1 measurements](value-flow-c-v1-evidence.md) cover earlier builds.
The dated sections below are historical.

## Historical scope

Status: evidence for the reviewed [F design](flow-design.md) and
[plan](flow-plan.md), gathered 2026-10-25 at repository revision `1d20353`
(clean worktree). The design-time sections below are not production proof.
Live-code facts were read from the source at that revision; compiler facts
come from the pinned sources and binaries named below; probes are labeled
**throwaway** and live under
`.cc/temp/run-013409a8-1747-41df-91fb-1786927b130d_002eagent_002eimplementer/`.
Implementation has begun and is uncommitted: checkpoint C-N0 and the work
and proof of plan tasks N0–N4 (goldens, the parity audit, the admission
gate's removal with the `for … in` port, predicate narrowing, and
`instanceof`/`in` narrowing) were moved verbatim to
[flow-n0-n4-evidence.md](flow-n0-n4-evidence.md) during N6, each heading
kept below as a link; "N5a" and "N5b" record N5's compiler proof and its
port, "N6" the enclosing logical-expression targets and the removal of
the binder's `Pending` node, "N7a" the property read before
assignment, and "N7b" constructor and static-block inference, which removed
the last `flow_required` producer. N8a records the semantic consumer proof,
green on the existing N7b code without production changes. Both Fable review
rounds and engine format/lint passed; optional review refinements and their
validation are recorded below. N8b is accepted with its first-round Fable
xhigh review and both engine-check rounds; its second round was checks only
(`.cc/temp/n8b-owner-audit.json`). P0 adds compiler-proof scaffolding and a
presentation design/P1 plan, recorded below; its blocking review follows the
candidate. N9 and phase V are not implemented; `flow_required` has no producer but is not retired (N9).

## Sources and versions

| Input | Identity |
| --- | --- |
| Repository | `1d20353` (Q5 `--constructs` commit), worktree clean before these documents |
| TypeScript Go source | `/Users/alex/github/typescript-agent-tools/.cache/typescript-go-7.0.2`, HEAD `2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, tag `typescript/v7.0.2` (the commit `tools/type-oracle.mjs` `pinnedGoSource` requires) |
| Native compiler | `.cache/compiler-oracles/typescript-darwin-x64-7.0.2/package/lib/tsc`, `Version 7.0.2` |
| Semantic API | `.cache/compiler-oracles/typescript-7.0.2/package` (version 7.0.2) |
| Runtimes | Node v24.16.0, Go 1.27.3 |

Line citations into the Go source (`flow.go`, `binder.go`, `checker.go`,
`nodebuilderimpl.go`) are for commit `2bd066d`. A re-pin must re-check every
citation, not carry it forward.

## Operating envelope sources

`ENVELOPE.md` (single author, agents in several worktrees, one service per
configuration, 4,000–8,000 inputs, warm queries 100–200 ms, about 2 GB
retained per service as the ceiling, request-time process limits of 6,144 MiB
and 60 s from `docs/types.md`). Command Center measurements used below:

| Fact | Value | Source |
| --- | --- | --- |
| Searched files / declarations | 5,312 files, 666,913 declarations (navigation run); 4,275 files, 110,159 object literals (Q5 run) | `docs/navigation-performance.md:64-68`, `docs/constructs.md` cost section |
| Retained after load | 1,410.3 MiB requested heap; process peak 2,673 MB footprint | `docs/performance-single-thread-opportunities.md:28-34,69-70` |
| Retained flow graphs | 565,935 nodes, 128,105 containers, 157.0 MiB with read-site maps | same, `:139,166` |
| Occurrences / references | 2.03 M occurrences, 1.22 M references | same, `:136,144` |
| Parsing every searched file in one request | about 3.2 s | `docs/constructs-design.md` alternative 5 |
| Q5 query time | 13.8–30.8 s; 35–58 KB per examined literal in checker arenas | `docs/constructs-design.md:330-345` |

## Verified premises

| Premise (from the task) | Verdict | Evidence |
| --- | --- | --- |
| `binding/flow.rs` and `flow/*` construct a retained binder graph | Verified | `Node` (`flow.rs:126-170`), `Graph` (`:172-197`); built at load on capture workers inside `Collector::run` (`collect.rs:719-730`), held in `Arc<SharedFacts>.flow`, reused across refresh for unchanged files (`program/mod.rs:713-735`). |
| `reads.rs` interprets it with `reads/{assignments,equality,switches,loops,reference,capture,reachability,invocations}` | Verified, plus `narrowed`, `before_use`, `constant`, `deprecated`, `loops/key` | `reads.rs:5-18`; explicit continuation stack `ReadStack` (`:132-145`). |
| `read_flow_inner_completion` rejects changed final types (~1230-1262) | Verified at `reads.rs:1235-1263` | A completed flow type is accepted only if it is the error type, the unreachable sentinel (normalized to declared), `== state.admitted`, the literal-base proof, or (regular-expression roots) the same regular literal. Otherwise `flow_required` "native reference flow changes this read and requires excluded flow analysis". |
| Independent FlowRequired blockers: call/assertion predicates, `in`/`instanceof`, auto/evolving arrays, property before-use, constructor/static-block inference | Verified | Producer inventory below. |
| `signatures/predicates.rs` implements body-predicate eligibility and synthetic true/false references, blocked by admission | Verified | `type_predicate_from_body_completion` (`predicates.rs:15-142`) creates `new_flow_condition` nodes and reads through `flow_type_of_reference_completion` with `admitted: initial`; a changed true/false type therefore fails at the shared gate. |
| Identifier definite-assignment recovery is already implemented | Verified for identifiers only | `reads.rs:441-449` ports `checkIdentifier`'s `Variable_0_is_used_before_being_assigned` branch: it acquires the diagnostic symbol display and returns the declared type. The property counterpart (`getFlowTypeOfAccessExpression`) still returns `flow_required` (`access.rs:686-699`). |
| Q5 `--constructs` is a downstream consumer | Verified | `semantic/constructs.rs:25-140`; Command Center gaps are 13–15% of examined literals, "mostly `flow_required`" (`docs/constructs-design.md:345`). |
| Public dispatch under `src/project`, `semantic/mod.rs`, `src/cli`, `src/types.rs` | Verified | `Project::execute` → `ProjectRequest` (`project/mod.rs:180-209,302-315`); `semantic::worker` (`semantic/mod.rs:99-159`); CLI registry `src/cli/registry.rs`; failure codes `cli::delivery::failure_code` (`delivery.rs:443-472`). |

## `flow_required` producers (live)

| Site | Message | Compiler operation | Disposition (design) |
| --- | --- | --- | --- |
| `reads.rs:1258` | native reference flow changes this read … | `getFlowTypeOfReferenceEx` result | Remove the admission gate (N2) after the parity audit (N1). |
| `reads.rs:436` | automatic use-site evolution … | `checkIdentifier` auto branch | Port the auto/evolving family (N5). |
| `reads.rs:967` | matching automatic assignment … | `getTypeAtFlowAssignment` auto branch | N5. |
| `reads.rs:1180` | native evolving-array mutation … | `getTypeAtFlowArrayMutation` | N5. |
| `reads.rs:1275` | branch evolving-array union … | `getUnionOrEvolvingArrayType` | N5. |
| `reads.rs:1320` | evolving-array finalization … | `finalizeEvolvingArrayType` | N5. |
| `reads.rs:731` | assertion type-predicate relation admission is pending | `getTypeAtFlowCall` → `narrowTypeByTypePredicate` | Port `narrowTypeByTypePredicate`/`getNarrowedType` (N3). |
| `reads.rs:2192` | call type-predicate relation admission is pending | `narrowTypeByCallExpression` | N3. |
| `reads.rs:1834` | condition narrowing admission is pending (`instanceof`, `in`) | `narrowTypeByBinaryExpression` | Port `narrowTypeByInstanceof`, `narrowTypeByInKeyword`, `narrowTypeByPrivateIdentifierInInExpression` (N4). |
| `reads.rs:1202`, `reads/reachability.rs:352` | `Node::Pending` message | binder `bindLogicalLikeExpression` | Prove the one producer unreachable or port its parent (N6). |
| `access.rs:697` | property used-before-assignment … | `getFlowTypeOfAccessExpression` | Return the declared property type after its diagnostic prerequisites (N7). |
| `variables.rs:1321` | automatic constructor/static-block property inference … | `getFlowTypeInConstructor` / `getFlowTypeInStaticBlocks` | N7. |

The binder's only `Node::Pending` producer is `bind_logical` (`flow.rs:1078-1081`,
"native enclosing conditional branch targets are pending"). It fires for a
non-top-level logical expression without enclosing branch targets. Every parent
that `isTopLevelLogicalExpression` excludes (statement conditions, logical
parents, an optional chain's receiver) appears to establish targets first
(`bind_optional` schedules its receiver in branches, `flow.rs:1147-1159`), so it
may be unreachable; this is **not verified**. The nested optional-chain case
uses `expect` instead (`flow.rs:1126-1128`). Of the `TypeBindingFailure::Pending`
producers, only `native_inputs.rs:1351` ("value reference has no captured
native flow attachment") concerns flow; it is a binding-capture invariant, not a
narrowing exclusion.

This table and paragraph record the design-time state at `1d20353`. N6 proved
the `Node::Pending` producer unreachable and removed it with both interpreter
arms ([N6](#n6-enclosing-logical-expression-targets-nodepending-removed)); each
task's section records its own removals, and only N7's two producers remain.
N7a then removed `access.rs`'s
([N7a](#n7a-property-reads-before-assignment)), and N7b `variables.rs`'s, the
last ([N7b](#n7b-constructor-and-static-block-inference)).

## Compiler operation parity (`internal/checker/flow.go`)

Doc-comment owners were found by searching `src` for each backticked function
name. "Inline" means the logic exists without its name in a doc comment, which
`AGENTS.md` requires to be added. The complete name-by-name listing with
locations is reproducible with the throwaway script recorded in this run
(`flowgo-parity.txt`).

| Status | Functions |
| --- | --- |
| Ported with named owner | `newFlowType`, `getFlowNodeOfNode`, `getFlowTypeOfReferenceEx`, `getTypeAtFlowNode`, `getBranchLabelAntecedents`, `getInitialOrAssignedType`, `getTypeAtFlowCondition`, `narrowType`, `narrowTypeByTruthiness`, `narrowTypeByCallExpression` (partial), `narrowTypeByBinaryExpression` (partial), `narrowTypeByEquality`, `narrowTypeByTypeof`, `narrowTypeByLiteralExpression`, `narrowTypeByTypeName`, `narrowTypeByTypeFacts`, `narrowTypeByDiscriminantProperty`, `narrowTypeByDiscriminant`, `isMatchingConstructorReference`, `narrowTypeByConstructor`, `isConstructedBy`, `narrowTypeByBooleanComparison`, `narrowTypeByOptionalChainContainment`, `getTypeAtSwitchClause`, `narrowTypeBySwitchOnDiscriminant`, `narrowTypeBySwitchOnTypeOf`, `narrowTypeBySwitchOnDiscriminantProperty`, `getTypeAtFlowBranchLabel`, `getUnionOrEvolvingArrayType` (partial), `getTypeAtFlowLoopLabel`, `getTypeAtFlowArrayMutation` (gate only), `getDiscriminantPropertyAccess`, `getCandidateDiscriminantPropertyAccess`, `getCandidateVariableDeclarationInitializer`, `finalizeEvolvingArrayType` (gate only), `isMatchingReference`, `getFlowReferenceKey`, `writeFlowCacheKey`, `getAccessedPropertyName`, `tryGetElementAccessExpressionName`, `tryGetNameFromEntityNameExpression`, `getDestructuringPropertyName`, `getLiteralPropertyNameText`, `isConstantReference`, `optionalChainContainsReference`, `getReferenceCandidate`, `hasMatchingArgument`, `isOrContainsMatchingReference`, `replacePrimitivesWithLiterals`, `isCoercibleUnderDoubleEquals`, `isExhaustiveSwitchStatement`, `computeExhaustiveSwitchStatement`, `getSwitchClauseTypeOfWitnesses`, `getNotEqualFactsFromTypeofSwitch`, `getSwitchClauseTypes`, `getTypeOfSwitchClause`, `getEffectsSignature`, `getSymbolHasInstanceMethodOfObjectType`, `getPropertyNameForKnownSymbolName`, `getTypeOfDottedName`, `getExplicitTypeOfSymbol`, `isDeclarationWithExplicitTypeAnnotation`, `hasTypePredicateOrNeverReturnType`, `getExplicitThisType`, `getInitialType`, `getInitialTypeOfVariableDeclaration`, `getTypeOfInitializer`, `getInitialTypeOfBindingElement`, `getAssignedType`, `getAssignedTypeOfBinaryExpression`, `getTypeOfDestructuredArrayElement`, `includeUndefinedInIndexSignature`, `getTypeOfDestructuredProperty`, `isDestructuringAssignmentTarget`, `getAssignmentReducedType`, `getAssignmentReducedTypeWorker`, `typeMaybeAssignableTo`, `getTypePredicateArgument`, `isReachableFlowNode`, `isReachableFlowNodeWorker`, `isFalseExpression`, `isSymbolAssignedDefinitely`, `isSymbolAssigned`, `isPastLastAssignment`, `ensureAssignmentsMarked`, `hasParentWithAssignmentsMarked`, `markNodeAssignmentsWorker`, `extendAssignmentPosition` |
| Inline, name to be attached | `getTypeAtFlowAssignment` (`Node::Assignment` arm), `getTypeAtFlowCall` (`Node::Call` arm and `ReadWork::Assertion`), `narrowTypeByAssertion` (`narrow_assertion_completion`), `narrowTypeByOptionality` (`narrow_condition_completion` prologue), `narrowTypeBySwitchOnTrue` and `narrowTypeBySwitchOptionalChainContainment` (`read_switch_clause_completion`), `eachTypeContainedIn`, and the array-literal, spread, property and shorthand assigned-type projections with `getTypeOfDestructuredSpreadExpression` and `getTypeWithDefault` (`source/assignments.rs` recipes) |
| Missing, required by F | `narrowTypeByTypePredicate`, `getNarrowedType`, `getNarrowedTypeWorker`, `narrowTypeByInstanceof`, `getInstanceType`, `narrowTypeByInKeyword`, `narrowTypeByPrivateIdentifierInInExpression`, `isTypePresencePossible`, `getEvolvingArrayType`, `getElementTypeOfEvolvingArrayType`, `isEvolvingArrayTypeList`, `isEvolvingArrayOperationTarget`, `addEvolvingArrayElementType`, `getFinalArrayType`, `createFinalArrayType`, `isEmptyArrayAssignment`, `containsMatchingReference`, `getReferenceRoot`, `getFlowTypeInConstructor`, `getFlowTypeInStaticBlocks`, `tryGetNameFromType` (used by `in` naming) |
| Not needed (no type effect) | `getFlowState`/`putFlowState` (pooling), `isNil`, `getFlowTypeOfReference` (wrapper), `reportFlowControlError` (diagnostic; the depth-2000 recovery already exists), `isPostSuperFlowNode`/`Worker` (only `checkThisBeforeSuper` diagnostics; its type prerequisites are already consumed in `this.rs`/`super_expression.rs`), `isExpandoPropertyFunctionWithReturnTypeAnnotation` (JavaScript expando, already `expando_semantics_required`) |

### Divergences the admission gate masks

The gate made every *changed* read fail, so a handler that skipped a compiler
branch could only produce a false refusal. Removing the gate turns such a skip
into a wrong answer. Four were found by reading the live arms against
`flow.go`; fresh compiler answers are in the probe below.

| Compiler branch | Live code | Consequence once the gate is gone |
| --- | --- | --- |
| `getTypeAtFlowAssignment`: `containsMatchingReference(reference, node)` returns the declared type (or, for a `const`/JS variable initialized by a function expression, continues to the antecedent) | `Node::Assignment` arm continues to the antecedent whenever the target does not match (`reads.rs:921-935`) | `if (holder.y) { holder = …; holder.y }` would keep the stale `string`; TypeScript answers `string \| undefined` (probe `containsref`). |
| `getTypeAtFlowAssignment`: `for (const k in ref)` acts as a non-null on `ref` | Not ported | `for (const k in maybe) { maybe }` answers the declared `{ a: 1 } \| undefined`; TypeScript answers `{ a: 1; }` (probe `forin`). Because the live answer is the *unchanged* declared type, the gate admits it: this is a current wrong answer, not only a masked one (current-binary check below). |
| `getFlowTypeOfReferenceEx`: a `NonNullExpression` parent whose result would be `never` after `NEUndefinedOrNull` returns the declared type | Not ported (`reads.rs:1235-1245` only normalizes the unreachable sentinel) | `if (n === null) { n! }` would answer `null`; TypeScript answers `string \| null` (probe `nonnull`). |
| `getTypeAtFlowNode` default branch returns `convertAutoToAny(declaredType)` | `Node::Unreachable` returns `state.declared` (`reads.rs:908-910`) | Masked today by the automatic-type gate; wrong for auto types once N5 lands. |

The remaining arms were compared with their Go functions without finding a
divergence, but that is a reading, not a proof: the plan requires a per-arm
parity checklist and oracle controls for every compiler branch (plan task N1).

### Flow consumers outside `flow.go`

Every `checker.go` call of `getFlowTypeOfReference(Ex)` at the pinned commit
has a native owner. All are affected by the gate removal (N2); the last column
names any further F change.

| `checker.go` caller (line) | Native owner | F change |
| --- | --- | --- |
| `isPropertyInitializedInStaticBlocks` (4951) | `reads/before_use.rs` `block_scoped_name_declared_before_use_completion` | none |
| `isPropertyInitializedInConstructor` (4970) | `type_checks/classes.rs` `property_initialized_in_constructor_completion` | none |
| `checkIdentifier` (11147, 11149) | `reads.rs` `check_identifier_completion` | automatic tail (N5) |
| `getFlowTypeOfAccessExpression` (11395) | `access.rs` | used-before-assignment branch (N7) |
| `getFlowTypeOfProperty` (11420) | `access.rs` `flow_type_of_property_completion` | callers in N7 |
| `tryGetThisTypeAtEx` (12131, 12142) | `this.rs` `this_reference_flow_type` | none |
| `getNarrowedTypeOfSymbol` (13697, 13742) | `reads/narrowed.rs` | none |
| `getFlowTypeOfDestructuring` (17765) | `variables.rs` `flow_type_of_destructuring` | none |
| `checkIfExpressionRefinesParameter` (20499, 20506) | `signatures/predicates.rs` | none |
| `getPropertyTypeForIndexType` (26920) | `indexed_access.rs` | none |

`getNarrowableTypeForReference` (`narrowing.rs:11`) and the initial/assigned
type recipes (`reads/assignments.rs`, `source/assignments.rs`) feed these
operations and are unchanged.

## Binder graph facts relevant to F

From the binder audit (all in `src/project/binding/`):

- Every tsgo flow node kind is built: `Unreachable`, `Start`, `Assignment`, `Condition`, `Label` (branch and loop), `Call`, `ArrayMutation`, `ReduceLabel`, `SwitchClause`, and `Pending`. `isNarrowingExpression` includes `instanceof` (left narrowable operand) and `in` (right side narrowing) (`flow/syntax.rs:98-156`), so their condition nodes already exist.
- `Assignment` stores only the target site and antecedent; assigned values are recovered from reparsed syntax by `source/assignments.rs` recipes. Parameters have no assignment node (as in tsgo `bindParameterFlow`).
- There is no call graph, no return-statement inventory, and no container-to-declaration link in binding. `Node::Call` covers only dotted expression-statement calls and `super()`. Occurrences carry a `call` bit for callee name tokens (`syntax::call_target`).
- `Decl.flow` and `Alias.flow` are written but never read (`collect.rs:719-730`).
- Not retained (no type effect for F): `CaseOrDefaultClause.FallthroughFlowNode` (`noFallthroughCasesInSwitch` diagnostics), `NodeFlagsUnreachable` on statements (diagnostics), label-referenced flags.
- Semantic `Source` reparses a file per request and maps `Site`s back to nodes (`source.rs:786-809`); `holds_syntax`/`release_syntax` let one request scan every file without holding all trees (Q5's pattern, `constructs.rs:100-122`).

## Request lifecycle, resources and failures

- One `tsparse-semantic` worker thread per request with a fresh `Control` (`semantic/mod.rs:122-159`); the checker (`Evaluator`), `Source` captures, `ReadCache`, `ExpressionCache` and `Model` are request-local and dropped at the end. No semantic state persists across requests or generations (`ENVELOPE.md` lists a per-generation semantic cache as deferred).
- Limits: `Control` recursion depth 1,024 (`SemanticDepthLimit`), superseded flag (`Internal`), process watchdog time 60,000 ms (`SemanticDeadline`) and memory 6,144 MiB (`SemanticMemoryLimit`, which exits the process), presentation budgets (512-byte summaries, 2,000 nodes, 256 KiB), 16 retained causes (`OutputLimit` on unrepresentable counts). Native flow recursion at 2,000 is `InvalidSemantic`/`error_type` and disables further flow analysis in the request (`reads.rs:1328-1336`).
- Gap admission (`semantic/gaps.rs:27-83`): only `UnsupportedSemantic`/`InvalidSemantic` failures with a failure reason become located gaps; resource, I/O and internal failures end the operation.
- Exit codes: `cli::delivery::failure_code` (`delivery.rs:443-472`); partial and unselected answers exit 1; `Internal` and I/O exit 2.
- Service: `Action::Query(ProjectRequest)` carries any request kind; a new `ProjectRequest`/`ProjectResponse` variant needs no protocol change. Client and service of different builds are refused by identity. The service and direct answers must be byte-identical (`tests/project_service.rs`), which today covers references but not `--type` or `--constructs`.

## Existing tests that expect `flow_required`

59 test functions in 35 Rust test files expect it (57 assert it, 2 depend on
it through partial results). Two assert message text
(`type_mixed_alias_variables.rs:60-65`, `type_presentation.rs:42-43`). Most
fixtures already carry the exact TypeScript 7.0.2 answer in
`fixtures/types/*/expected-*.json` or a pinned `tools/type-*-oracle.test.mjs`.

| Category | Files (test count) |
| --- | --- |
| Use-site narrowing by conditions (typeof, equality, truthiness, discriminant, switch, alias conditions) | `type_alias_conditions` (1), `type_composite_properties` (1), `type_equality_flow` (1), `type_expression_operators` (1), `type_filter_origins` (1), `type_flow_continuation` (1), `type_identifier_completion` (1), `type_mixed_alias_variables` (2), `type_native_string_values` (1), `type_optional_joins` (1), `type_reads` (several), `type_switch_flow` (2), `type_switch_properties` (3, including a trailing FlowRequired *cause* under `UnresolvedSymbol`), `type_inference_lifecycle` (1), `type_graph_inferred_constraint` (1), `type_presentation` (8), `constructs` (1), `constructs_cli` (1) |
| Assignment and initializer refinement | `type_access_anchors`, `type_assignment_continuation`, `type_basic_flow`, `type_filter_origins`, `type_flow_identity`, `type_loop_cache`, `type_property_lookups`, `type_qualified_access`, `type_query`, `type_reads` |
| Captured reads | `type_capture_boundaries` (4), `type_capture_flow` (3), `type_mixed_alias_variables` |
| Definite assignment of uninitialized `let` (strict) | `type_reads`, `type_query`, `type_capture_flow`, `type_elaboration` |
| Call and assertion predicates, inferred predicates | `type_reads` (asserts false), `type_alias_conditions` (crossPredicateCall), `type_predicate_eligibility` (2) |
| `in` / `instanceof`; evolving arrays; binder `Pending` | none |
| Automatic types | `type_reads`, `type_query`, `type_intrinsic_undefined` |
| Property before-use, constructor/static inference | `type_before_use`, `type_property_inference`, `type_class_expression_checks`, `type_class_heritage_checks` |

Special migration cases:

- `type_presentation.rs` uses a flow failure only to manufacture a failing lazy child for partial-graph and wire-format tests. Once the read is exact, those tests need a different deliberately unsupported dependency (for example a JSX attribute or generator body), not a changed expectation.
- `type_flow_identity.rs:96` (binaryIdentity): the pinned checker's own flow-cache key collision on equal symbol IDs can hide the change; the product deliberately keys opaque identities apart ([compiler identity evidence](references.md#compiler-identity-evidence)). Its expected answer must come from the hook with a non-colliding `symbolIDPrefix`, under the existing documented difference.
- `type_switch_properties.rs:242,282` expect FlowRequired as the last cause of an `UnresolvedSymbol` failure; migration removes the cause and keeps the primary failure.
- `tools/native-corpus-comparison.mjs:12` admits only `flow_required` and `jsx_typing_required` gaps in member journeys; its test uses `flow_required` as the representative reason.
- Tests that require reads **not** to be `flow_required` (joins back to the declared identity, loop caches, identity rows) constrain the implementation and stay unchanged: `type_basic_flow`, `type_loop_cache`, `type_reads`, `type_switch_flow`, `type_equality_flow`, `type_optional_joins`, `type_flow_continuation`, `type_alias_conditions` (16 rows), `type_try_flow`, `type_flow_limits`, among others.

## Oracle facilities

- `typeOracle(config, {at})` (`tools/type-oracle.mjs:233-258`) opens a fresh TS 7.0.2 sync-API session. An identifier or literal token in an expression is answered with `getTypeAtLocation` (`kind: "expression"`), which is the narrowed type; declaration names use `getTypeOfSymbol`. Composite expressions are reachable through the property-access name, a call's `)`, an element access's `]`, or `new`. `diagnostics: true` adds whole-program semantic diagnostics.
- `compilerHookOracle` (`:437-1370`) builds a `go test -overlay` binary from the pristine Go source with string patches (`replaceExactly` throws unless the anchor occurs once) and records observations. Always-on flow observations: `referenceFlow:<pos>:<end>` per `getFlowTypeOfReferenceEx` return (`sameDeclared`, `sameInitial`, flags), `counters.flowDepth`, `assignment:N`. `symbolIDPrefix` controls checker symbol IDs.
- Pitfall: `inspectFlowNodes` or `inspectReachability` re-reads pristine `flow.go` into the same overlay key and silently drops the always-on `flow.go` patches (`:1235-1262`); no test uses them. Implementation must not rely on that combination without first fixing or testing it.
- No oracle test runs tsparse. Each `tools/type-*-oracle.test.mjs` pins compiler answers into `fixtures/types/<area>/expected-<profile>.json`, and a Rust integration test reads the same fixture and asserts `Project::type_of`. The only CLI-driving comparison is `tools/native-corpus-journeys.mjs:101-132` (registered `native-corpus-journeys`).
- Profiles are separate config files: `tsconfig.json` (strict), `loose.json` (`strict: false`, hence `strictNullChecks` and `noImplicitAny` off), `exact.json`, `unchecked.json`, `nocheck.json`, and explicit option matrices in the JSON fixtures.
- No oracle exposes runtime value flow; TypeScript has no interprocedural value analysis. The value-relationship proof therefore uses the pinned **emitter** plus execution of authored fixtures (probe 2).

## Fresh probes (throwaway)

### Probe 1: compiler answers for every excluded family

`probe-flow/families.ts` and `probe-flow/cases.ts` with `tsconfig.json`
(`strict`, `es2022` lib) and `loose.json` (`strict: false`), queried with
`typeOracle` at each marker (`run.mjs`, `run2.mjs`). All answers have
`errorType: false`.

| Marker | Construct | strict | loose |
| --- | --- | --- | --- |
| `ab` | `if (ab instanceof A) ab` | `A` | `A` |
| `instfalse` | `if (!(ab2 instanceof A)) ab2` | `B` | `B` |
| `instdate` | `unknown instanceof Date` | `Date` | `Date` |
| `hasinstance` | `pv instanceof hi` with `[Symbol.hasInstance](v): v is A` | `A` | `A` |
| `io` | `"x" in io` (discriminated union) | `{ kind: "x"; x: number; }` | same |
| `inunknown` | `"q" in obj` (`object`) | `object & Record<"q", unknown>` | same |
| `u` | `if (isA(u)) u` (declared `v is A`) | `A` | `A` |
| `thispred` | `if (sh.isCircle()) sh` (`this is Circle`) | `Circle` | `Circle` |
| `u2`, `assertpred` | `assertA(u2); u2` (`asserts v is A`) | `A` / `string` | same |
| `inferred` | `mixed.filter(x => typeof x === "string")` | `string[]` | `string[]` |
| `inferredcall` | `if (isStr(u3)) u3` with inferred predicate | `string` | `string` |
| `evolved` | `let arr = []; arr.push(1); arr.push("s"); arr` | `(string \| number)[]` | `any[]` |
| `evjoin` | evolving array element assignment in one branch | `number[]` | `any[]` |
| `auto`, `autojoin` | `let v;` assigned in branches | `number`, `string \| number` | `any` |
| `autonone` | `let v; v` | `undefined` | `any` |
| `ctorprop` | unannotated `x` assigned in constructor branches | `string \| number` | `any` |
| `staticprop` | unannotated static assigned in a static block | `number` | `any` |
| `beforeuse` | `this.p` before assignment in constructor | `string` (TS2565 reported) | `string` |
| `containsref` | `holder.y` after `holder = …` | `string \| undefined` | `string` |
| `forin` | `maybe` inside `for (const k in maybe)` | `{ a: 1; }` | `{ a: 1; }` |
| `nonnull` / `n!` | `n!` after `n === null` | `string \| null` | `string` |
| `widenedlet` | `let lit = false` read at top level | `false` | `false` |

Strict diagnostics in this fixture include 7034, 7005 and 2565; none changes
the read type. These rows are evidence for the design's coverage list, not
frozen fixtures: implementation re-derives them in committed oracle tests.

### Probe 1b: the current binary on the same markers

A release binary built from this worktree at `1d20353`
(`tsparse 0.1.0 (build 18e1b1d61603bb08-be2f)`, `cargo build --release
--offline --bin tsparse`) answered `--type --direct --at` for each marker of
`families.ts`:

- Strict profile: 19 of 20 markers fail with `UnsupportedSemantic`/`flow_required`. The 20th, `forin`, returns **`{ a: 1; } | undefined`** with outcome `found`: a current wrong answer (TypeScript: `{ a: 1; }`), confirming the unported `for … in` branch above.
- Loose profile: `forin`, `evolved` (`any[]`), `evlen`, `evjoin` (`any[]`), `autojoin`/`autonone` (`any`) and `beforeuse` (`string`) are found and agree with TypeScript, because `noImplicitAny` and `strictNullChecks` are off; the rest fail.
- Many failures are not the marker's own construct. A separate fixture (`probe-unrelated/u.ts`) reads `a`, `b` and `c` (each `string | number`, never guarded) after an unrelated `if (o instanceof Date) {}`, `if (isDate(o)) {}` and `if ("k" in o) {}`. All three reads fail with "native condition narrowing admission is pending", while TypeScript answers `string | number` for each. The live `narrow_condition_completion` refuses an `instanceof`/`in` condition before asking whether its operand matches the reference (`reads.rs:1833-1838`), whereas `narrowTypeByInstanceof` and the `in` branches return the input type for a non-matching reference first. So any read whose flow path crosses such a condition is refused. This is a likely large contributor to the real-project gap counts above.

### Probe 2: a dynamic oracle for value relationships

`probe-values/` compiles `src/main.ts` and `src/probe.ts` with the pinned
native compiler (`tsc -p tsconfig.json`, emitting ES2022 modules; one
unrelated TS2584 for `console` under `lib: es2022`) and runs the emitted
`out/main.js` under Node. A recorder `observe(slot, value)` collects the
`tag` of each value reaching a slot:

```text
[["a",["A"]],["b",["B"]],["Host.run:this.deps.clock",["C1"]],["h.run()",["[object Object]"]],["callback param x",["D"]],["e",["E"]]]
```

This establishes that (a) the pinned emitter fixes TypeScript runtime forms
(parameter properties, `await` of an async function, closures stored in an
array and invoked by a library callback), and (b) execution records actual
value identity per slot. It also shows why call/return matching matters:
`wrap({tag:"A"})` reaches only `a`, while a context-insensitive analysis would
report both `A` and `B` there. A recorder can check soundness (every observed
origin is reported) but not precision, so frozen expected answers are still
hand-reviewed. The callback row passes through `Array.prototype.forEach`, which
the design treats as an external boundary: the analysis must report an unknown
there, never `D` as a proven source or the slot as complete.

## Adversarial review record

Round 1 (Fable, Ousterhout reviewing route, xhigh) read the three documents
against live code and the pinned Go source and ran its own throwaway probes,
which reproduced the `for … in` wrong answer and the unrelated-guard refusals
on the release binary. Verdict: not ready until three blocking findings were
fixed. Every finding was accepted; the documents now carry the remedies.

| Finding | Disposition |
| --- | --- |
| B1 Literal-key reads ignored the unknown-key field, so `o[k] = v; o.p` could be a false `complete` | Every known-key read and every object spread includes the unknown-key field (design, transfer table). |
| B2 An async `return` of another async call was not unwrapped | One resolution rule for `await` and async `return` (design, transfers and example). |
| B3 The dynamic oracle needed a CLI that the plan added last | The registry entry, request validation and JSON/text output move to V1; V8 keeps caps, service parity and distribution. |
| M1 `containsMatchingReference`'s continuation is `isVarConstLike` (const/using/await using), not `var` | Corrected, with `var`/`let` controls in N0. |
| M2 The envelope gate came after the whole implementation | A gate before the remaining owners; after round 2 it is checkpoint C-V0, run after V3; V7 re-measures. |
| M3 The closed-project assumption made framework entry points `complete` with no origins | Uncalled exports are unknowns; `coverage.assumptions` states the assumption. |
| M4 Handled forms misattributed: namespace merges, `super.m()` receiver, `this` in field initializers, class/prototype conflation, symbol keys | Each fixed in the value model and covered by V3 fixtures. |
| M5 "Realizable" overstated the guarantee | The contract states call/return pairing only, with the `F(cb)` counterexample. |
| m1–m8 | `convertAutoToAny` moves to N5; V1's wrapper row asserts soundness only; surfaces update in N9 and V8; evidence numbering fixed; checker.go consumers inventoried; oracle copy guard; `--name` shares `declaration_name_sites`; the facts owner moves to `value_flow/facts.rs`. |

Round 2 (the same reviewer, focused follow-up) found 14 of the 16 remedies
resolved and two partial, and raised three new findings, all accepted:

| Finding | Disposition |
| --- | --- |
| New N1 (blocking) In-universe lookup chains had no end, so `items.map(cb)`, `arr.push(v)` and `p.then(cb)` produced nothing and could be false `complete`s | Every chain ends at a built-in terminus fixed by the origin kind; a built-in key always also reads it as an `external_code` unknown; language-defined own properties are `computed`; other misses are implicit `undefined`. The key table is checked against the vendored TypeScript 7.0.2 lib interfaces, and lands in V3 with property reads. |
| New N2 (major) The early envelope gate ran on a slice without dynamic constraints | Renamed checkpoint C-V0, run after V3, with a stated projection method for the remaining forms. |
| New N3 (major) Uncalled exports covered only functions reached through fields | Export reachability closes over fields, unknown-key fields, elements, prototype links and returns, and covers classes never constructed and their methods; V5 fixtures added. |
| Minor | `C.prototype`/`constructor` fields, `super` lookup start, `for await`, the stale "realizable", V1 omitting `--limit`, and the owner-sharing sentence are fixed. |

Round 3 (a fresh confirmation by the same reviewer model) found every
round-2 item resolved and one new major finding, accepted: JSON module values
and tagged-template strings arrays had no array methods on their built-in
terminus, so `data.items.map(cb)` or `strings.reduce(cb)` could be a false
`complete`. The JSON terminus is now the union of the array, primitive and
object prototypes; the strings array is an array-kind origin with its own
`raw` array; a constructible function owns a prototype origin; and the
lib-completeness test admits language-defined own properties (`length`,
`name`, `prototype`, `raw`) as a second list, so it cannot contradict the
design. Fixtures for each are in plan V3 and V4.

Round 4 (the owner's review) found three blocking problems, all accepted:

| Finding | Disposition |
| --- | --- |
| Implicit runtime invocations were neither transfers nor unknowns (`${id}` calling `Id.prototype.toString`) | New transfer rows: every ToPrimitive-applying operator and dynamic key implicitly calls `[Symbol.toPrimitive]`, `valueOf` and `toString` through the lookup chain (terminus keys escape the operand); `instanceof` calls `[Symbol.hasInstance]` (the built-in `OrdinaryHasInstance` runs no code); `using` calls the dispose methods. Well-known symbols became language-defined `symbol` origins so these keys have an identity. Fixtures in V3 and V4. |
| Stores into external values and construction through an external base did not escape | External and unknown values are escaped, so stores into them and assignments to external bindings escape; a possibly external constructor or base escapes the arguments, the construction `this` and the derived prototype's methods. Fixtures in V5. |
| The field-key decision had no named owner beside existing ones | Keys are spelled only by `Source::effective_property_name_syntax`, `Source::element_access_name_syntax` and `numbers.rs`; a non-literal key is known only when its solved value is exactly one literal or `symbol` origin; no `ToPropertyKey` or constant evaluation is reimplemented. |

Its optional advice was also taken: the solver's stage order for uncalled
exports, isolated N0 cases (in the probe fixture, the `containsref`, `nonnull`
and `inferred` markers fail today on a preceding `instanceof`/`in` guard
rather than on their own branch), the V2 binary convention with failure
instead of skip, a bare-identifier observe guard, the corpus regeneration
recipe, `super.p = v` writing the receiver, and the documentation of implicit
`undefined` and of unknowns versus gaps.

The owner's second review passed the work and left optional advice, all
taken: `await using` also calls the `[Symbol.dispose]` fallback; a write
under a terminus accessor key (`obj.__proto__ = p`) is an external setter
call that escapes the receiver and the value; loose equality converts against
an external or unknown operand; an unrepresentable property name makes the
key dynamic with a located `unrepresentable_identity` unknown, other owner
failures staying whole-query failures; the V2 oracle skips with a reason, as
its CLI-driving peers do, and a V2–V6 run is green only with `0 skipped`, with
strict mode at gate D; and `instanceof` against library constructors is named
as the first built-in summary candidate for C-V1.

The reviewer verified as correct: the producer inventory, the gate's location
and behavior, the four masked divergences, the early `instanceof`/`in`
refusal, the predicate claim, N1's observability under the gate, that N2
leaves only explicit refusals, the oracle overlay pitfall, the CLI/registry
consistency, every file and command the plan names, and the soundness of the
two-mode search. It did not fully verify the loop-label cache arm or the
switch and equality sub-arms; N1's checklist covers them.

## Not established here

- Whether the binder `Pending` producer is reachable (plan N6 proves it either way).
- The cost of removing the gate: narrowed reads may acquire more types than identity reads. No measurement exists; the plan's compatibility checkpoints measure Q3/Q4/Q5 on the Command Center corpus before and after.
- Value-graph size and solve time on Command Center: estimated only from the counts above (about 2 M occurrences, 1.2 M references, 110 K object literals); plan checkpoint C-V0 measures them after V3 (the first build with dispatch, field and prototype propagation) and projects the remaining forms, and V7 measures the finished implementation before the representation and budget are fixed.
- Native conformance or performance of any part of F.

## Implementation measurements

Moved verbatim, with every section through N4, to
[flow-n0-n4-evidence.md](flow-n0-n4-evidence.md) on 2026-10-26 (N6), to keep
this file under Command Center's 256 KiB document limit. Each moved heading
stays here as a link: [this section](flow-n0-n4-evidence.md#implementation-measurements).

### C-N0: corpus baseline before any production F change (P1–P3)

Archived: [this section](flow-n0-n4-evidence.md#c-n0-corpus-baseline-before-any-production-f-change-p1p3).

## N0: compiler goldens for every F family

Archived: [this section](flow-n0-n4-evidence.md#n0-compiler-goldens-for-every-f-family).

### Layout

Archived: [this section](flow-n0-n4-evidence.md#layout).

### Oracle mechanics

Archived: [this section](flow-n0-n4-evidence.md#oracle-mechanics).

### Coverage: plan N0 list to markers

Archived: [this section](flow-n0-n4-evidence.md#coverage-plan-n0-list-to-markers).

### Option distinctions observed

Archived: [this section](flow-n0-n4-evidence.md#option-distinctions-observed).

### Compiler facts the later tasks must match

Archived: [this section](flow-n0-n4-evidence.md#compiler-facts-the-later-tasks-must-match).

### Migration controls (N2–N8)

Archived: [this section](flow-n0-n4-evidence.md#migration-controls-n2n8).

### Validation receipts

Archived: [this section](flow-n0-n4-evidence.md#validation-receipts).

## N1: close the silent skips

Archived: [this section](flow-n0-n4-evidence.md#n1-close-the-silent-skips).

### Production changes

Archived: [this section](flow-n0-n4-evidence.md#production-changes).

### Fixture additions (oracle capture; test-first exempt)

Archived: [this section](flow-n0-n4-evidence.md#fixture-additions-oracle-capture-test-first-exempt).

### Validation receipts

Archived: [this section](flow-n0-n4-evidence.md#validation-receipts-1).

### Implementation review

Archived: [this section](flow-n0-n4-evidence.md#implementation-review).

### Per-arm parity checklist

Archived: [this section](flow-n0-n4-evidence.md#per-arm-parity-checklist).

### What this proves and what remains

Archived: [this section](flow-n0-n4-evidence.md#what-this-proves-and-what-remains).

## N2: remove the admission gate

Archived: [this section](flow-n0-n4-evidence.md#n2-remove-the-admission-gate).

### Production changes

Archived: [this section](flow-n0-n4-evidence.md#production-changes-1).

### Test migrations

Archived: [this section](flow-n0-n4-evidence.md#test-migrations).

### Control added (oracle capture; test-first exempt)

Archived: [this section](flow-n0-n4-evidence.md#control-added-oracle-capture-test-first-exempt).

### Validation receipts

Archived: [this section](flow-n0-n4-evidence.md#validation-receipts-2).

### What this proves and what remains

Archived: [this section](flow-n0-n4-evidence.md#what-this-proves-and-what-remains-1).

## N3: predicate narrowing

Archived: [this section](flow-n0-n4-evidence.md#n3-predicate-narrowing).

### Production changes

Archived: [this section](flow-n0-n4-evidence.md#production-changes-2).

### Tests

Archived: [this section](flow-n0-n4-evidence.md#tests).

### Fixture and oracle additions (oracle capture; test-first exempt)

Archived: [this section](flow-n0-n4-evidence.md#fixture-and-oracle-additions-oracle-capture-test-first-exempt).

### Findings

Archived: [this section](flow-n0-n4-evidence.md#findings).

### Validation receipts

Archived: [this section](flow-n0-n4-evidence.md#validation-receipts-3).

### Review follow-up: three rows and a rename (oracle capture; test-first exempt)

Archived: [this section](flow-n0-n4-evidence.md#review-follow-up-three-rows-and-a-rename-oracle-capture-test-first-exempt).

### Review of the follow-up

Archived: [this section](flow-n0-n4-evidence.md#review-of-the-follow-up).

### What this proves and what remains

Archived: [this section](flow-n0-n4-evidence.md#what-this-proves-and-what-remains-2).

## N4: `instanceof` and `in`

Archived: [this section](flow-n0-n4-evidence.md#n4-instanceof-and-in).

### Production changes

Archived: [this section](flow-n0-n4-evidence.md#production-changes-3).

### Tests

Archived: [this section](flow-n0-n4-evidence.md#tests-1).

### Fixture and oracle additions (oracle capture; test-first exempt)

Archived: [this section](flow-n0-n4-evidence.md#fixture-and-oracle-additions-oracle-capture-test-first-exempt-1).

### Findings

Archived: [this section](flow-n0-n4-evidence.md#findings-1).

### Validation receipts

Archived: [this section](flow-n0-n4-evidence.md#validation-receipts-4).

### Review round 1 (Fable): `getInstanceType`'s empty and non-object instance types (oracle capture; test-first exempt)

Archived: [this section](flow-n0-n4-evidence.md#review-round-1-fable-getinstancetypes-empty-and-non-object-instance-types-oracle-capture-test-first-exempt).

### What this proves and what remains

Archived: [this section](flow-n0-n4-evidence.md#what-this-proves-and-what-remains-3).

## N5a: the automatic and evolving-array compiler proof

Taken 2026-10-26 (run `run-e60e6391`, plan task N5a) on top of the
uncommitted N0–N4 work. At that point N5 was not implemented (N5b, below,
ports it): its five refusals remained and no production code, Rust test,
oracle tool, flag, output or failure contract changed, so no agent
distribution surface changed. Test-first was skipped:
this increment adds fixture rows and compiler captures only, with no product
behavior to pin, and every expected answer below is the pinned compiler's,
never this tool's. Drafts for N5b (`type_flow_evolving.rs` and a harness
patch) are throwaway files under `.cc/temp/n5a/`, outside the test tree and
not compiled.

### The operations, at `2bd066d`

| Operation | Pinned source | Decision | Product owner now |
| --- | --- | --- | --- |
| Automatic declared types | `checker.go` 16610-16622 (`getTypeForVariableLikeDeclaration`) | Under `noImplicitAny`, a plain `VariableDeclaration` name, not exported or ambient: non-`const` without initializer or with a `null`/`undefined` initializer is `autoType`; an empty array initializer (`const` too) is `autoArrayType` | existing (`members.rs` `automatic_array_type`, `model.rs` `automatic_variable`) |
| `getFlowTypeOfReferenceEx` end | `flow.go` 98-114 | An evolving result at an operation target is `autoArrayType`; otherwise `finalizeEvolvingArrayType`; then the unreachable sentinel or a direct non-null parent whose result `NEUndefinedOrNull` empties gives the declared type | `reads.rs` `read_flow_completion` refuses through `finalize_evolving_array_type` |
| `getTypeAtFlowNode` default arm | `flow.go` 194-197 | `convertAutoToAny(declaredType)` | `reads.rs` `Node::Unreachable` returns the declared type |
| `getTypeAtFlowAssignment` automatic branch | `flow.go` 228-241 | After the compound branch (base type of the antecedent): `isEmptyArrayAssignment` gives the evolving `never` array; otherwise `getWidenedLiteralType(getInitialOrAssignedType)` if assignable to the automatic declared type, else `anyArrayType` | `reads.rs` refusal ("matching automatic assignment") |
| `isEmptyArrayAssignment` | `flow.go` 283-286 | A `VariableDeclaration` with a `[]` initializer, or a node that is not a `BindingElement` whose parent is a binary expression with a `[]` right operand | none |
| `getTypeAtFlowArrayMutation` | `flow.go` 1383-1412; binder `binder.go` 2249-2256, 2433-2439, 2686-2700 | Only for an automatic declared type; the receiver's `getReferenceCandidate` must match before any type demand; the antecedent next; a non-evolving antecedent is returned unchanged; otherwise every call argument in order, or, for `x[i] = v`, the context-free index type and, only if `isTypeAssignableToKind(…, NumberLike)`, the value; the antecedent's incomplete flag is kept | `reads.rs` refusal ("native evolving-array mutation") |
| `getEvolvingArrayType`, `getElementTypeOfEvolvingArrayType`, `isEvolvingArrayTypeList` | `flow.go` 1488-1517 | One evolving type per element `TypeId` (`cachedTypes`); `never` constituents are ignored by the list test | none (`ObjectFlags::EVOLVING_ARRAY` exists) |
| `addEvolvingArrayElementType` | `flow.go` 1536-1543 | `getRegularTypeOfObjectLiteral(getBaseTypeOfLiteralType(getContextFreeTypeOfExpression(node)))`; a subset of the element type returns the same evolving type; otherwise a union without subtype reduction | none |
| `finalizeEvolvingArrayType`, `getFinalArrayType`, `createFinalArrayType` | `flow.go` 1545-1567 | The final array is computed once per evolving type: a `never` element gives `autoArrayType`, a union element its subtype-reduced array, otherwise its array | `reads.rs` `finalize_evolving_array_type` refuses |
| Finalizing consumers | `flow.go` 109, 270, 294, 367, 1297 | The read's end, `for … in`, an assertion call and a condition finalize first; a condition or assertion that leaves the finalized type unchanged returns the evolving antecedent | existing arms call the refusing gate |
| `getTypeAtSwitchClause` | `flow.go` 1046-1076 | Does not finalize: an evolving type passes through a clause about another reference | existing arm |
| `getUnionOrEvolvingArrayType` | `flow.go` 1293-1302 (callers 1285, 1328, 1375) | An all-evolving list (ignoring `never`) is the evolving union of element types; otherwise each member is finalized before the ordinary union | `reads.rs` `flow_branch_union_completion` refuses on an automatic member |
| `isEvolvingArrayOperationTarget`, `getReferenceRoot` | `flow.go` 1521-1531, 1855-1863 | From the root (through parentheses, an `=` whose left is the node, a comma whose right is the node): `.length`, a called `push`/`unshift`, or the object of `x[i] = v` that is not itself an assignment target, with `isTypeAssignableToKind(getTypeOfExpression(i), NumberLike)` | none |
| `checkIdentifier` | `checker.go` 11081-11086, 11105-11166 | A definite assignment target returns first; `isAutomaticTypeInNonNull` (direct parent only) starts at `undefined` and takes `GetNonNullableType` of the flow type; a closure extends a constant's flow container only if it is not `autoArrayType`; outside an operation target an automatic declared type enters the tail (a still-automatic flow type reports TS7034/TS7005 under `noImplicitAny` and is converted) and never reaches the used-before-assigned branch, which an operation target does | `reads.rs` `check_identifier_completion` refuses ("automatic use-site evolution") |
| `convertAutoToAny` | `checker.go` 30973-30981 | `autoType` → `anyType`, `autoArrayType` → `anyArrayType` | existing: `members.rs` `convert_auto_to_any` (with `globals.rs` `installed_any_array_type`) |
| Expression questions | `checker.go` 7314-7333, 7519-7528, 27507-27529 | `getTypeOfExpression` (quick types, `flowTypeCache`); `getContextFreeTypeOfExpression` (contextual `any` pushed, `SkipContextSensitive`, `contextFreeTypes`); `isTypeAssignableToKind` (the flag, else assignable to `number`: `any` is, `undefined` only without `strictNullChecks`) | existing: `expression.rs`, `relations.rs` |

### Rule-to-marker matrix

The queried token is always the identifier after the marker (an expression
read through `getTypeAtLocation`). "Strict" is the eight profiles whose
answers agree on every row here (`tsconfig`, `exact`, `unchecked`, `nocheck`,
`legacy`, `uninitialized`, `catchany`, `unset`); a profile is named where it
differs. "Wrong result" is what the named mistake would answer, derived from
the pinned source; it is not a compiler observation.

**1. Scalar automatic state.** In `loose` and `implicit` nothing is
automatic: `let v;` is `any`, and in `implicit` a `null` or `undefined`
initializer gives its own declared type.

| Rule | Marker | Answer | Wrong result it excludes |
| --- | --- | --- | --- |
| No assignment: the tail is entered but the flow type `undefined` is not automatic, so the used-before-assigned branch is never asked | `autoNone` | `undefined` | `any` (the TS2454 branch's declared `autoType`) |
| Definite, one-branch and multiple assignments, widened | `autoAssigned`, `autoOneBranch`, `autoBranches` | `boolean`; `number \| undefined` (`nullable` `number`); `string \| number` | `true`; —; — |
| Loops and a read inside the loop before its assignment | `autoLoop`, `autoLoopBody` | `number \| undefined`, `string \| undefined` (`nullable` without `undefined`) | — |
| Compound assignment (the compound branch precedes the automatic one) | `autoCompound` | `number` | — |
| Closures: past the last assignment the container extends; before it the outer variable is assumed initialized, so the arrow starts at the declared `autoType` and the tail converts | `autoClosurePast`, `autoClosureBefore` | `number`; `any` (TS7034, TS7005) | `any` (no extension); `undefined` (an `undefined` start) |
| `null`/`undefined` initializers make the variable automatic; the initializer itself is the declaration's assigned type | `autoNull`, `autoUndefined`, `autoNullInitial` | `number`, `number`, `null` (`implicit`: `null`, `undefined`, `null`) | —, —, `undefined` (no declaration assignment) |
| `var` is automatic too | `autoVar` | `string \| undefined` | — |
| Direct non-null parent: `GetNonNullableType` of the flow type | `autoNonNullBranch` | `number` | `number \| undefined` |
| An operation target skips the tail and reaches the used-before-assigned branch | `autoLengthTarget` | `any` (TS2454) | `undefined` |
| Unreachable read | `autoUnreachable` | `any` | not distinguishable (below) |

**2. Automatic assignment.**

| Rule | Marker | Answer | Wrong result it excludes |
| --- | --- | --- | --- |
| Declaration `let a = []`: `isEmptyArrayAssignment`'s first clause | every `evolved*` row with `let arr = []` | e.g. `evolvedPush` `(string \| number)[]` | — |
| A later `a = []` on `let a;`: the binary-parent clause | `evolvedReassigned` | `number[]` (`loose`, `implicit` `any`) | `never[]` (the assigned `never[]`, not evolving) |
| The binary-parent clause is syntax: a destructuring default `[v = []] = nested` is one (its parent is the default's `=`) | `evolvedDestructuringDefault` | `string[]` | `number[] \| never[]` (the destructured type, not evolving, so `push("s")` adds nothing) |
| A binding element is never one: `var v; var [v = []] = nested` assigns the destructured type | `autoBindingElementDefault` | `number[] \| never[]` (`nullable` `undefined[] \| number[]`) | `any[]` (an evolving `never` finalized) |
| `getWidenedLiteralType`: fresh literals widen, a regular literal and `null` do not | `autoAssigned`, `autoAssignedRegularLiteral`, `autoAssignedNull` | `boolean`, `1`, `null` (`nullable` `null`) | `true`; `number` (base type); `any` in `nullable` (`getWidenedType`) |
| Assignable to the automatic array type: the assigned type | `evolvedAssignedArray` | `number[]` | `any[]` (the fallback) |
| Not assignable: `anyArrayType` | `evolvedScalarAssignment` | `any[]` (flow not the declared type, no TS7034) | `number` (the assigned type) |

**3. Evolution.**

| Rule | Marker | Answer | Wrong result it excludes |
| --- | --- | --- | --- |
| `push` and `unshift` add the base literal type | `evolvedPush`, `evolvedUnshift` | `(string \| number)[]`, `boolean[]` | a union of the literals |
| Every argument, by base literal type, including a regular literal | `evolvedPushArguments` (`push(one, "s")`) | `(string \| number)[]` | `number[]` (first argument only); a union keeping `1` (`getWidenedLiteralType`) |
| A spread argument adds its element type | `evolvedElementRead` (`push(...items)`) | `number[]` | — |
| Arguments are acquired left to right after the antecedent: the union lists the object types in creation order | `evolvedArgumentOrder`, `evolvedArgumentOrderSwapped` | `({ y: number; } \| { x: number; })[]`, `({ x: number; } \| { y: number; })[]` | the other order in one of the two |
| Element assignment through the context-free index type and `isTypeAssignableToKind(NumberLike)` | `evolvedIndexNumber` (`0`), `evolvedIndexAny` (`any`), `evolvedIndexUndefined` (`undefined`), `evolvedIndexString` (`"key"`), `evolvedIndexNumericString` (`"0"`) | `number[]`, `number[]`, `any[]` (TS7034, TS7005; `nullable` `number[]`), `any[]`, `any[]` | a syntactic or numeric-name test: `any[]` for `any`, `number[]` for `"0"`, no profile split for `undefined` |
| The mutation's index question is context-free, unlike the operation-target question (below): `pick<T>(): T` infers `any` from the pushed contextual `any` | `evolvedIndexContextFree` (`arr[pick()] = 1`) | `number[]` | `any[]` (the ordinary `unknown` index) |
| The receiver's reference candidate must match | `evolvedUnrelatedReceiver`, `evolvedReceiverWrappers` (`(arr).push`, `(0, arr).unshift`) | `any[]` (TS7034, TS7005), `(string \| number)[]` | `number[]`; `any[]` |
| A non-evolving antecedent is returned before any argument is typed | `evolvedAssignedArray` (`arr.push(item)`, `item: MissingAssignedItem`) | `number[]`, `errorAcquisitions` 0 | a recovery failure at `MissingAssignedItem` |
| A non-numeric index never acquires the value | `evolvedIndexStringRecovery` (`arr["k"] = item`, unresolved) | `any[]` (TS7034, TS7005), `errorAcquisitions` 0 | a recovery failure at `MissingIndexedItem` |
| The mutation keeps its antecedent's incomplete flag | `evolvedNestedLoop` | `(string \| number \| boolean)[]` | `(string \| number)[]` (trace below) |
| Loops: the in-process loop union of evolving types stays evolving | `evolvedLoop`, `evolvedForOf` | `number[]`, `string[]` | `any[]` |

`evolvedNestedLoop`'s wrong result follows the pinned loop schedule
(`flow.go` 1304-1381). The read after the inner `while (d)` computes the
inner label; its first antecedent `push(1)` reaches the outer label, which
computes its back edge, which reaches the inner label again. That nested
computation's first antecedent is `push(1)` over the outer label in progress
(incomplete, `[never]`), so its result must be incomplete and uncached
(1376-1378). A mutation that dropped the flag would cache the nested inner
label as `string | number` (1379); after the outer label completes with
`boolean`, the original inner computation's back edge finds that cache entry
and returns it (1355-1356), so the read would lose `boolean`.

**4. Operation targets** (after `arr.push(1)`, so a non-target finalizes to
`number[]` and a target answers `autoArrayType`, `any[]`).

| Rule | Marker | Answer | Wrong result it excludes |
| --- | --- | --- | --- |
| `.length` | `evolvedLengthAfterPush` | `any[]` | `number[]` |
| Called `push` and `unshift` | `evolvedPushTargetAfterPush`, `evolvedUnshiftTarget` | `any[]`, `any[]` | `number[]` |
| An uncalled `push` is not a target | `evolvedUncalledPush` | `number[]` | `any[]` |
| An element assignment whose index `getTypeOfExpression` is number-like | `evolvedIndexTarget` (`[1]`), `evolvedIndexStringTarget` (`["0"]`), `evolvedIndexUndefinedTarget` (`[undefined]`) | `any[]`, `number[]`, `number[]` (`nullable` `any[]`) | the opposite answer in each |
| The target's question is the ordinary expression type: `pick()` is `unknown` there | `evolvedIndexContextFreeTarget` | `number[]` | `any[]` (the context-free `any`) |
| An element read is not a target | `evolvedElementRead` (`arr` of `arr[0]`) | `number[]` | `any[]` |
| An element assignment that is itself a destructuring target is not | `evolvedDestructuringTarget` (`[arr[0] = 5] = items`) | `number[]` | `any[]` |
| `getReferenceRoot` climbs parentheses and a comma's right operand | `evolvedParenthesizedTarget`, `evolvedCommaTarget` | `any[]`, `any[]` | `number[]` |
| It does not climb an assignment's right operand | `evolvedAssignedRightNotTarget` (`(other = arr).push(2)`) | `number[]` | `any[]` |

**5. Joins and finalization.**

| Rule | Marker | Answer | Wrong result it excludes |
| --- | --- | --- | --- |
| All-evolving branches join element types | `evolvedJoin`, `evolvedOneBranch` | `(string \| number)[]`, `number[]` | a union of `number[]` and `string[]`; `any[]` (the empty branch's `autoArrayType` absorbs `number[]`) |
| `never` is ignored by the all-evolving test (a falsy array narrows to `never`) | `evolvedNeverJoin` | `(string \| number)[]` | a union of `number[]` and `string[]` (the inner join finalized) |
| A mixed list finalizes each member | `evolvedMixedJoin` | `string[] \| number[]` | `(string \| number)[]` |
| No evolving member: the ordinary union | `autoBranches` (and the existing non-automatic union rows) | `string \| number` | — |
| An empty final element type is `autoArrayType` | `evolvedEmpty`, `evolvedIndexString`, `evolvedUnrelatedReceiver` | `any[]` (TS7034, TS7005) | `never[]` |
| The final array subtype-reduces the element union | `evolvedSubtypeFinal` (`push(derived); push(base)`) | `Base[]` | `(Base \| Derived)[]` |
| An unchanged condition or assertion keeps the evolving type | `evolvedCondition`, `evolvedAfterCondition`, `evolvedAssertion` | `number[]`, `(string \| number)[]`, `(string \| number)[]` | —, `number[]`, `number[]` |
| A changing condition does not | `evolvedNarrowed` (`isStrings(arr)`) | `number[] & string[]` (`loose` `string[]`) | `(number \| boolean)[]` |
| `for … in` finalizes | `evolvedForIn` | `number[]` | `(string \| number)[]` |
| A switch clause about another value passes the evolving type through | `evolvedSwitch` | `(string \| number)[]` | `any[]` |
| A closure extends a constant's container only if it is not `autoArrayType` | `evolvedConstClosure`, `evolvedClosure` (mutable, past its last assignment) | `any[]` (TS7034, TS7005), `number[]` | `number[]`; `any[]` |

**6. Recovery and options** are in the next two sections.

### Expectations for N5b, per profile

Every `cases/evolving.ts` golden has `errorType` false, `errorAcquisitions`
0, no acquired dependency and no native failure, in all eleven profiles, and
the eight strict-family profiles agree on every fact. N5b's test asserts
`Found` with that profile's golden summary and no issues, except four cells
marked ‡ (owner ruling, 2026-10-26): in `implicit` only, `evolvedPushTarget`,
`evolvedPushTargetAfterPush`, `evolvedUnshiftTarget` and
`evolvedAssignedRightNotTarget` read the array inside a `push`/`unshift`
call with no applicable overload (TS2345 in that golden). There the product
answers `InvalidSemantic`/`OverloadRecovery` at that enclosing call, from the
request's call prelude; the cell's `never[]` is the compiler's selected-node
summary, not a product answer (evidence, N5b). Without `noImplicitAny`
nothing is automatic: in `loose` a `let arr = []` read is the declared `any[]` (narrowed by the
predicate in `evolvedNarrowed`: `string[]`) and in `implicit` the declared
`never[]`; a `let v;` or `var v;` read is `any` in both, and in `implicit` a
`null` or `undefined` initializer gives its own declared type. The table is
generated from the frozen goldens (`.cc/temp/n5a/row-table.py`, throwaway);
`=` repeats the strict summary only, and the codes are the strict family's.
Diagnostics differ under `=` in two ways: without `noImplicitAny` (`loose`,
`implicit`) no row reports TS7034, TS7005 or TS2454, and `autoNonNull` alone
gains TS7034 and TS7005 in `nullable`, where `GetNonNullableType` keeps the
automatic type and the tail reports. The product observes no diagnostics, so
no expectation depends on them.

| Row | Strict family (8) | `nullable` | `loose` | `implicit` |
| --- | --- | --- | --- | --- |
| `evolvedPush` | `(string \| number)[]` | = | `any[]` | `never[]` |
| `evolvedUnshift` | `boolean[]` | = | `any[]` | `never[]` |
| `evolvedIndexNumber` | `number[]` | = | `any[]` | `never[]` |
| `evolvedIndexString` | `any[]` (TS7034, TS7005) | = | = | `never[]` |
| `evolvedEmpty` | `any[]` (TS7034, TS7005) | = | = | `never[]` |
| `evolvedLengthTarget` | `any[]` | = | = | `never[]` |
| `evolvedPushTarget` | `any[]` | = | = | `never[]` ‡ |
| `evolvedJoin` | `(string \| number)[]` | = | `any[]` | `never[]` |
| `evolvedOneBranch` | `number[]` | = | `any[]` | `never[]` |
| `evolvedLoop` | `number[]` | = | `any[]` | `never[]` |
| `evolvedForOf` | `string[]` | = | `any[]` | `never[]` |
| `evolvedCondition` | `number[]` | = | `any[]` | `never[]` |
| `evolvedAfterCondition` | `(string \| number)[]` | = | `any[]` | `never[]` |
| `evolvedReassigned` | `number[]` | = | `any` | `any` |
| `evolvedScalarAssignment` | `any[]` | = | = | `never[]` |
| `evolvedClosure` | `number[]` | = | `any[]` | `never[]` |
| `evolvedElementRead` | `number[]` | = | `any[]` | `never[]` |
| `autoBranches` | `string \| number` | = | `any` | `any` |
| `autoOneBranch` | `number \| undefined` | `number` | `any` | `any` |
| `autoNone` | `undefined` | = | `any` | `any` |
| `autoAssigned` | `boolean` | = | `any` | `any` |
| `autoLoop` | `number \| undefined` | `number` | `any` | `any` |
| `autoLoopBody` | `string \| undefined` | `string` | `any` | `any` |
| `autoClosurePast` | `number` | = | `any` | `any` |
| `autoClosureBefore` | `any` (TS7034, TS7005) | = | = | = |
| `autoCompound` | `number` | = | `any` | `any` |
| `autoNonNull` | `any` | = (TS7034, TS7005 here only) | = | = |
| `autoUnreachable` | `any` | = | = | = |
| `autoVar` | `string \| undefined` | `string` | `any` | `any` |
| `autoNull` | `number` | = | `any` | `null` |
| `autoUndefined` | `number` | = | `any` | `undefined` |
| `autoNonNullBranch` | `number` | = | `any` | `any` |
| `autoLengthTarget` | `any` (TS2454) | = | = | = |
| `autoNullInitial` | `null` | = | `any` | = |
| `autoAssignedNull` | `null` | = | `any` | `any` |
| `autoAssignedRegularLiteral` | `1` | = | `any` | `any` |
| `autoBindingElementDefault` | `number[] \| never[]` | `undefined[] \| number[]` | `any` | `any` |
| `evolvedDestructuringDefault` | `string[]` | = | `any` | `any` |
| `evolvedAssignedArray` | `number[]` | = | `any[]` | `never[]` |
| `evolvedPushArguments` | `(string \| number)[]` | = | `any[]` | `never[]` |
| `evolvedUnrelatedReceiver` | `any[]` (TS7034, TS7005) | = | = | `never[]` |
| `evolvedReceiverWrappers` | `(string \| number)[]` | = | `any[]` | `never[]` |
| `evolvedIndexAny` | `number[]` | = | `any[]` | `never[]` |
| `evolvedIndexUndefined` | `any[]` (TS7034, TS7005) | `number[]` | = | `never[]` |
| `evolvedIndexNumericString` | `any[]` (TS7034, TS7005) | = | = | `never[]` |
| `evolvedIndexContextFree` | `number[]` | = | `any[]` | `never[]` |
| `evolvedIndexStringRecovery` | `any[]` (TS7034, TS7005) | = | = | `never[]` |
| `evolvedArgumentOrder` | `({ y: number; } \| { x: number; })[]` | = | `any[]` | `never[]` |
| `evolvedArgumentOrderSwapped` | `({ x: number; } \| { y: number; })[]` | = | `any[]` | `never[]` |
| `evolvedNestedLoop` | `(string \| number \| boolean)[]` | = | `any[]` | `never[]` |
| `evolvedLengthAfterPush` | `any[]` | = | = | `never[]` |
| `evolvedPushTargetAfterPush` | `any[]` | = | = | `never[]` ‡ |
| `evolvedUnshiftTarget` | `any[]` | = | = | `never[]` ‡ |
| `evolvedIndexTarget` | `any[]` | = | = | `never[]` |
| `evolvedIndexStringTarget` | `number[]` | = | `any[]` | `never[]` |
| `evolvedIndexUndefinedTarget` | `number[]` | `any[]` | `any[]` | `never[]` |
| `evolvedIndexContextFreeTarget` | `number[]` | = | `any[]` | `never[]` |
| `evolvedUncalledPush` | `number[]` | = | `any[]` | `never[]` |
| `evolvedParenthesizedTarget` | `any[]` | = | = | `never[]` |
| `evolvedCommaTarget` | `any[]` | = | = | `never[]` |
| `evolvedAssignedRightNotTarget` | `number[]` | = | `any[]` | `never[]` ‡ |
| `evolvedDestructuringTarget` | `number[]` | = | `any[]` | `never[]` |
| `evolvedNeverJoin` | `(string \| number)[]` | = | `any[]` | `never[]` |
| `evolvedMixedJoin` | `string[] \| number[]` | = | `any[]` | `never[]` |
| `evolvedSubtypeFinal` | `Base[]` | = | `any[]` | `never[]` |
| `evolvedAssertion` | `(string \| number)[]` | = | `any[]` | `never[]` |
| `evolvedNarrowed` | `number[] & string[]` | = | `string[]` | `never[]` |
| `evolvedForIn` | `number[]` | = | `any[]` | `never[]` |
| `evolvedSwitch` | `(string \| number)[]` | = | `any[]` | `never[]` |
| `evolvedConstClosure` | `any[]` (TS7034, TS7005) | = | = | `never[]` |

### Recovery rows and the failure policy

| Row | Profiles | Golden | Product expectation |
| --- | --- | --- | --- |
| `recoveryEvolving` | the nine `noImplicitAny` profiles | `any[]`, `errorType` false, acquired `recoveryEvolvingItem`, `errorAcquisitions` 4, TS2304, no native failure | the evolving `push` consumes the unresolved `item`, so the finalized array carries the recovery: `InvalidSemantic`/`UnresolvedSymbol` at `MissingItem` (occurrence 0), every cause that name or `ErrorType` at the acquired `item` |
| `recoveryEvolving` | `loose`, `implicit` | `any[]`, `never[]`, nothing acquired, no TS2304 | exact (the declared types; the mutation is not asked) |
| `recoveryAuto` | the nine `noImplicitAny` profiles | `MissingItem`, `errorType` true (the error type itself), acquired `recoveryAutoItem`, `errorAcquisitions` 4, TS2304, no native failure | the same located failure at `MissingItem` (occurrence 1), never an answer |
| `recoveryAuto` | `loose`, `implicit` | `any`, nothing acquired | exact |

The policy is the types design's ("An unresolved/error type produced during
checking remains a semantic failure", types-design "Invalidity follows data
dependencies") and F's recovery row; neither row may report `flow_required`
once N5b lands, and a diagnostic alone (TS7034, TS7005, TS2454 in the exact
rows) is not a failure. The current harness asserts `errorType: false` for
every non-`Elsewhere` row and one expectation per row; the draft
`.cc/temp/n5a/n5b-harness.patch` adds a per-profile `RecoveryExcept` taken
from these goldens (recovery in nine profiles, exact in `loose` and
`implicit`) with an `error_typed` flag: the golden's `errorType` must equal
that flag in the recovery profiles and be false elsewhere, so every other
row, including the N3 and N4 recovery rows, keeps the `errorType: false`
check, and only `recoveryAuto` declares an error-typed golden.

### What no `Project` query can observe

| Fact | Why it is invisible | What pins the outcome |
| --- | --- | --- |
| The unreachable arm's `convertAutoToAny` | An identifier read converts a still-automatic flow type in the tail, and an operation target's raw `any`/`autoType` (or `any[]`/`autoArrayType`) displays the same; the two differ only for inference (`autoType` is non-inferrable, `inference.go` 171-183), which needs a raw flow result as an argument. Only N7's `this.p` reads (`getFlowTypeOfProperty`, `checker.go` 11413-11420) return one | `autoUnreachable` (`any`; the golden's flow return is not the declared type and has no TS7034); N5b routes the arm through `convert_auto_to_any` by source; N7 owns the observable row |
| `anyArrayType` versus a converted `autoArrayType` | Both display `any[]`; only the codes (TS7034) and flow identity differ | `evolvedScalarAssignment`, `evolvedEmpty` |
| Target-ness of a read whose array is still empty | The target's `autoArrayType` and the finalized empty array are the same type | `evolvedLengthTarget`, `evolvedPushTarget` pin only their summaries; the after-push rows above pin target-ness |
| `isAutomaticTypeInNonNull` on a never-assigned variable | The declared type returns through the non-null rule; strict `GetNonNullableType` gives `any` (the `NonNullable` fallback intersection), `nullable` keeps `autoType` and the tail converts it: `any` both ways | `autoNonNull`; `autoNonNullBranch` pins the rule |
| Evolving-array interning, the final-array cache, the subset short-circuit, deferred subtype reduction | Array and union types are interned by their members, so identity-preserving shortcuts and eager or deferred reduction give the same final type | the finalization rows; N5b keeps the native schedule (interning by element `TypeId`, the final array computed once per evolving type and published only on completion) |
| `getReferenceRoot`'s `=`-left step | A node that is the left operand of `=` (directly or through parentheses) is a definite assignment target: `checkIdentifier` (11081-11086) and `getFlowTypeOfAccessExpression` (11365-11367) return before any flow invocation | ported exactly by source; the comma, parentheses and assignment-right rows pin the rest |
| `isEmptyArrayAssignment`'s `!IsBindingElement` | A `BindingElement`'s parent is a binding pattern, never a binary expression, so the conjunct cannot change the answer | `autoBindingElementDefault` pins the observable consequence |
| The tail's diagnostics | The product reports no diagnostics; their prerequisites (symbol and type display) fail only through presentation failures, which none of these rows reach | the codes in the goldens |

### Fixture additions (oracle capture; test-first exempt)

Before any edit, existing rows were credited only where the queried token's
answer separates a wrong port, which is how the findings below arose; a row
was added only for a rule no existing row separated. Thirty-nine rows were
appended to `cases/evolving.ts` after its 199 original lines, which are
byte-identical (their SHA-256 equals the N4 input hash), so no earlier marker
moved, with the declarations they use (`nested`, `one`, `anyIndex`,
`pick<T>()`, an `asserts` function, a predicate, `Base`/`Derived`) placed
after those lines, and the unresolved parameter types `MissingAssignedItem`
and `MissingIndexedItem` that no demand acquires. No `cases/recovery.ts` row
was needed, so `tests/type_flow_predicates.rs`'s inventory is unchanged. The
oracle tool, hook and other case files did not change.

Rows were chosen with throwaway probes (`.cc/temp/n5a/probe.mjs`, a copy of
the oracle's per-read measurement over scratch projects and the fixture;
outputs `probe-*.json`, `probe-*.txt`), which also rejected candidates:
object-literal elements as the subtype pair (an object-literal target refuses
extra source properties under the subtype relations, `relater.go` 4233-4242,
so `({ a: number; } | { a: number; b: number; })[]` stays unreduced and
cannot separate a missing reduction), a joined unassignable assignment and a
mixed join with an empty member (`any[]` either way), a destructured `[[]]`
and a read inside the loop body (equivalent to kept rows). Probes are not
evidence; the frozen goldens are.

Golden delta (`.cc/temp/n5a/golden-delta.py`, throwaway, output
`.cc/temp/n5a/delta-capture.txt`), against copies of all 44 goldens taken
before any edit (`.cc/temp/n5a/goldens-before/`; the inputs then equal those
of N4's final verification): in each of the eleven main profiles only the
`cases/evolving.ts` input hash changed, the reads grew from 263 to 302 with
the 39 rows last in that file in source order, and every earlier read (every
field) and the `drawCircle` members are equal. The `constructs` capture
changed only by additions the new rows cause. The native search for
`ConsumerOptions` constructions lists every object literal it examines, so
the four literals of `evolvedArgumentOrder` and `evolvedArgumentOrderSwapped`
appear as non-constructions (context `any`, in `implicit` `never`;
`examinedByDefault` false), and in `implicit`, where the array is `never[]`,
the search's demand reports TS2345 once per `push` call; the nine earlier
literals, including the three N8 construction sites, are unchanged. The added
rows' facts equal the probes' for all 429 (row, profile) pairs. The
`no-record/`, `jsx/` and `depth/` captures equal their goldens. The eleven
main captures were copied unchanged into `expected-<profile>.json`, and each
golden's input hashes equal the files on disk.

### Findings

1. **The plan's unreachable RED was not one.** N5 said the unreachable arm's
   conversion is "red through an auto read whose only path is unreachable";
   `autoUnreachable` answers `any` with or without it. N5b's plan now says
   where it is observable (N7).
2. **Three N0 rows were over-credited by name.** `evolvedLengthTarget` and
   `evolvedPushTarget` cannot show target-ness (above); `evolvedElementRead`
   queries `arr` of an element read, so it pins a non-target read and a spread
   argument, not an element type.
3. **`evolvedScalarAssignment` reaches the unassignable fallback**
   (`anyArrayType`: flow return not the declared type, no TS7034); its summary
   separates the fallback from the assigned type only.
4. **The two index questions differ.** `getContextFreeTypeOfExpression`
   pushes a contextual `any`, so a generic call `pick<T>()` infers `T = any`
   (number-like) for the mutation, while `getTypeOfExpression` infers
   `unknown` for operation-target recognition. A port that shared one
   question would fail `evolvedIndexContextFree` or
   `evolvedIndexContextFreeTarget`.
5. **`undefined` is a number-like index only without `strictNullChecks`**
   (`isTypeAssignableToKind` asks assignability to `number`), in the mutation
   and the target alike.
6. **The design's tail wording was ambiguous.** "Otherwise the existing
   used-before-assignment branch" could be read as asking that branch
   whenever an automatic read's flow type is no longer automatic; the
   compiler never asks it for an automatic declared type outside a target
   (`autoNone`), only at a target (`autoLengthTarget`). The design row now
   says so and names the owners.

### Validation receipts

Result tails, response documents and the hash snapshots of the oracle inputs
(fixture tree, oracle tool, hook) and of the Rust sources are under
`.cc/temp/n5a/` and `.cc/temp/n5a/receipts/`.

| Run | Files | Result |
| --- | --- | --- |
| `vrun-29a17dc9-42ba-449e-8bcb-3b80a6b844af` | flow-families oracle, capture of the first 35 rows | cancelled by this task when four more rows proved necessary (argument order, the incomplete flag, a `null` initializer); superseded, not proof; inputs unchanged while it ran |
| `vrun-c7f227f6-979f-4744-a972-c9d8ec642e73` | flow-families oracle, capture of all 39 rows | 33/44 passed, 0 skipped, 0 cancelled: the eleven main tests failed only at their final `main <profile> golden` comparison, after every floor; every sub-project and depth test passed; fixture, oracle-tool and hook hashes equal at its start and end. Goldens frozen from this run |
| `vrun-dc604ba4-5154-4f53-a231-eaa36d928a21` | `type_flow_predicates.rs`, `type_flow_instanceof_in.rs`, `type_flow_parity.rs` on the frozen goldens | **passed**, 0 skipped. No adaptation was needed: each table selects rows by case file, and no row of their files changed |
| `vrun-02eaf4fe-3c4d-4579-a37a-81cd3ceba681` | format | **passed** |
| `vrun-8c1a6782-7b0e-4689-9057-f717e48dabda` | flow-families oracle, verification on the frozen goldens | **44/44 passed, 0 skipped**: every golden equals a fresh compiler answer in all eleven profiles, and each main and sub-project actual answer is byte-identical to its golden; fixture, oracle-tool and hook hashes equal at its start and end |

No Rust byte changed: the hashes of `src/`, `tests/` and the Cargo files
taken before any edit equal N4's final snapshot and the hashes taken after the
last run. Lint was therefore not run, and N4's full suite
(`vrun-2c8301c5-694c-4d03-8e01-e31c819b17bd`) stands for the same Rust bytes.

### Handoff to N5b

Start from these bytes. Compose existing owners; the only new code is the
evolving family in `reads/evolving.rs`, its record in `model.rs` and
`getReferenceRoot`.

| Site | Change | Owners to reuse |
| --- | --- | --- |
| `model.rs` | An evolving-array object type (`ObjectFlags::EVOLVING_ARRAY`) with its element `TypeId` and a lazily published final array, interned by element; request-local | — |
| `reads/evolving.rs` (new) | `getEvolvingArrayType`, `getElementTypeOfEvolvingArrayType`, `isEvolvingArrayTypeList`, `addEvolvingArrayElementType`, `getFinalArrayType`/`createFinalArrayType`, `isEmptyArrayAssignment`, `isEvolvingArrayOperationTarget` | `expression.rs` `context_free_expression_type_completion` and `type_of_expression_completion`; `unions.rs` `base_type_of_literal_completion`; `structure.rs` `regular_object_literal_type`; `enums.rs` `type_subset_of_completion`; `relations.rs` `type_assignable_to_kind_completion`; the union owner (`union_type_reduced_completion`, subtype for the final element); `globals.rs` `array_type`; `members.rs` `automatic_array_type`; `syntax::is_push_or_unshift_identifier`; `syntax::assignment::assignment_target` (`IsAssignmentTarget`) |
| `reads.rs`, beside `reference_candidate` | `getReferenceRoot` (parentheses, `=` left, comma right; not logical assignments) | — |
| `reads.rs` `Node::Assignment` | The automatic branch after the compound one | `reads/assignments.rs` `initial_or_assigned_type_completion`, `unions.rs` `widened_literal_type_completion`, the assignability relation, `globals.rs` `installed_any_array_type` |
| `reads.rs` `Node::ArrayMutation` | Match first (already), then the antecedent, then arguments or index/value in order; keep `incomplete` | `reference_candidate`, `matching_reference_completion` |
| `reads.rs` `flow_branch_union_completion` (also the loop callers in `reads/loops.rs`) | The evolving list branch; finalize each member otherwise | — |
| `reads.rs` `finalize_evolving_array_type` | Real finalization for every existing caller (condition, assertion, `for … in`, union, the read's end); the switch arm stays unfinalized | — |
| `reads.rs` `read_flow_completion` | Operation target → `automatic_array_type`; otherwise finalize | — |
| `reads.rs` `Node::Unreachable` | `convert_auto_to_any(state.declared)` | `members.rs` `convert_auto_to_any` |
| `reads.rs` `check_identifier_completion` | The tail, with the used-before-assigned branch only in its `else`; the TS7034/TS7005 prerequisites under `noImplicitAny` | `convert_auto_to_any`; `native_display/symbols.rs` `diagnostic_symbol_display_completion`, `native_display.rs` `diagnostic_type_display_completion` |

Constraints:

- Every recovery acquisition stays a `NativeCompletion` dependency: an
  element type or final array built from a recovered argument carries it,
  and an interrupted finalization publishes nothing. Native caches only:
  evolving interning and the final array in `Model`, nothing beyond the
  request.
- Single-file RED before any production change, each against its frozen
  golden: the installed `tests/type_flow_evolving.rs` (70 rows × 11
  profiles); `tests/type_flow_predicates.rs` with the two recovery rows
  migrated (and the harness's per-profile expectation); `tests/type_reads.rs`
  `automatic-read` (`tsconfig` `undefined`, `loose` `any`;
  `type-native-read-admission-oracle.test.mjs` 43);
  `tests/type_query.rs` `automatic-type`/`automatic-value` (`tsconfig`
  `undefined`, `loose` `any`; `type-native-type-query-oracle.test.mjs` 46);
  `tests/type_intrinsic_undefined.rs` `automaticRead` (`tsconfig`, `exact`
  `number`, `loose` `any`; `type-intrinsic-undefined-oracle.test.mjs` 20).
  Each fails today on `flow_required` in its `noImplicitAny` profiles. The
  three migrations replace those files' current `flow_required` assertions
  with the golden answers, as the plan's migration discipline requires; they
  are never added beside them, and no test accepts both outcomes.
- Batch: those files, `tests/type_flow_parity.rs`,
  `tests/type_flow_instanceof_in.rs`, `tests/type_loop_cache.rs`.
- Not pinned: the order in which two recovered dependencies enter one
  failure. Argument and index-before-value order are pinned only through
  the compiler's union display (`evolvedArgumentOrder`,
  `evolvedArgumentOrderSwapped`) and the zero-acquisition rows. The flow
  harness cannot yet express two unresolved names in one row; once it can, a
  `recovery.ts` row such as `arr.push(first, second)` with two missing types
  should pin the primary cause at the first.
- Out of scope: `Node::Pending` (N6); property before-use and inference
  (N7), whose `ctorEvolving` uses this family through `this.value`; the
  presentation follow-up (`predicateKeyPropertyUnknownKey`); C-N1; part V.

## N5b: automatic types and evolving arrays, implemented

Taken 2026-10-26 (run `run-d9517392`, plan task N5b) on the N5a bytes (their
oracle-input and Rust hashes were re-taken and found equal before any edit,
`.cc/temp/n5b/receipts/`). Uncommitted. No CLI operation, flag, output, exit
code or failure reason changed, so no agent distribution surface changed;
`flow_required` remains for N6 and N7.

### Owners

| Operation | Owner now | Composes |
| --- | --- | --- |
| `getEvolvingArrayType` | `model.rs` `Type::EvolvingArray` (element, final completion; `ObjectFlags::EVOLVING_ARRAY`), interned per element `TypeId` by `Model::evolving_array`; `reads/evolving.rs` | — |
| `getElementTypeOfEvolvingArrayType`, `isEvolvingArrayTypeList`, `getUnionOrEvolvingArrayType`'s evolving branch | `reads/evolving.rs`; the branch is chosen in `reads.rs` `flow_branch_union_completion` (branch, bypass, both loop sites) | `union_type_reduced_completion` (literal) |
| `addEvolvingArrayElementType` | `reads/evolving.rs` | `context_free_expression_type_completion`, `base_type_of_literal_completion`, `regular_object_literal_type`, `type_subset_of_completion`, `union_type_reduced_completion` |
| `getTypeAtFlowArrayMutation` | `reads.rs` `Node::ArrayMutation` (receiver match, then a recursive antecedent visit, `ReadWork::Mutation`); `reads/evolving.rs` `evolved_array_mutation_completion` | `reference_candidate`, `matching_reference_completion`, `call_arguments`, `type_assignable_to_kind_completion` |
| `finalizeEvolvingArrayType`, `getFinalArrayType`, `createFinalArrayType` | `reads/evolving.rs`; the completed result, with its recoveries, is published in the record only after `Ok` | `automatic_array_type`, subtype `union_type_reduced_completion`, `array_type_completion` |
| `isEmptyArrayAssignment` / `isEmptyArrayLiteral` | `reads/evolving.rs` / new `syntax::is_empty_array_literal`, which `source/variables.rs`'s `empty_array` fact now uses too | `Source::flow_syntax` |
| `isEvolvingArrayOperationTarget` | `reads/evolving.rs`; its syntax half is `source/reads.rs` `array_operation_syntax` | `syntax::is_push_or_unshift_identifier`, `syntax::assignment_target`, `type_of_expression_completion` |
| `getReferenceRoot` | `reads.rs` `reference_root`, beside `reference_candidate` | `reference_syntax` |
| `getTypeAtFlowAssignment` automatic branch | `reads.rs` `automatic_assignment_completion`, after the compound branch | `initial_or_assigned_type_completion`, `widened_literal_type_completion`, `type_related_completion` (assignable), `installed_any_array_type` |
| `getFlowTypeOfReferenceEx` end; `getTypeAtFlowNode` default arm | `reads.rs` `read_flow_inner_completion` (target → `automatic_array_type`, else finalize); `Node::Unreachable` → `convert_auto_to_any` | — |
| `checkIdentifier` tail | `reads.rs` `check_identifier_completion` | the target question first, then `diagnostic_symbol_display_completion` and `check_diagnostic_type_display_completion` twice in the two errors' order, `convert_auto_to_any` |
| `getBaseTypeOfLiteralType` | `unions.rs`: an object type now returns before its view is read (the compiler tests flags), so a compound assignment's evolving antecedent passes; pinned by `compoundEvolving` (review round 1, below) | — |

The condition, assertion and `for … in` arms finalize through the same
owner; the switch arm does not, as in the compiler. `Model::get` refuses an
evolving type (an internal failure): only this family and identity observe
it.

### Outcomes

`tests/type_flow_evolving.rs` (71 rows × 11 profiles, with review round 1's
`compoundEvolving`) and the migrations pass against the frozen goldens. Two findings changed the planned
expectations:

1. **Four `implicit` reads are the request prelude's.** In `implicit`
   nothing is automatic and `let arr = []` is `never[]`; `evolvedPushTarget`,
   `evolvedPushTargetAfterPush`, `evolvedUnshiftTarget` and
   `evolvedAssignedRightNotTarget` read `arr` inside a `push`/`unshift` call
   with no applicable overload. Their goldens carry TS2345 with no error type
   acquired. The types design's fresh-request prelude resolves enclosing
   calls first and its overload recovery is a located `OverloadRecovery`
   failure (`tests/type_checking_prelude.rs`; reproduced with a declared
   `never[]` under `strict`, so independent of N5). The harness's new
   `PreludeOverload { prelude_in }` asserts that failure at the call there
   (golden TS2345, no acquisition) and `Exact` in the other profiles. N5a's
   "exact in every profile" over-credited these four pairs; the rule governing
   them is `AGENTS.md`'s "Failures stay failures" with that prelude contract.
2. **The tail asks the target question on every identifier read**, as the
   compiler evaluates `!isEvolvingArrayOperationTarget(node)` before testing
   the declared type. An `x[i] = v` read of any declared type therefore
   demands `getTypeOfExpression(i)`. No golden row distinguishes this for a
   non-automatic declared type; corpus cost is C-N1's to measure.

### Two-dependency recovery order

N5a left open which of two recovered dependencies leads one failure. Two
rows were appended to `cases/recovery.ts` (earlier bytes unchanged):
`recoveryPushOrder` (`arr.push(first, second)`, `first: MissingFirst`,
`second: MissingSecond`) and `recoveryPushOrderSwapped` (`push(second,
first)`). The oracle now records `errorTypeNodes`, the error-typed
`getTypeFromTypeNode` results in the order the compiler first completed
them, only where a read has more than one; a probe of the 13 existing
recovery rows in all eleven profiles (throwaway
`.cc/temp/n5b/probe-events-existing.json`) found at most one in each, so no
existing golden gains the field. Goldens, nine `noImplicitAny` profiles:
`any[]`, `errorType` false, TS2304 twice, `errorAcquisitions` 8,
`errorTypeNodes` `[MissingFirst, MissingSecond]` and `[MissingSecond,
MissingFirst]`; `loose` `any[]`, `implicit` `never[]`, nothing acquired.
The harness's `RecoveryExcept` gained `then`: the golden order must equal
`[missing, then]`, the failure is `UnresolvedSymbol` at the first name and
an `UnresolvedSymbol` cause sits at the second; every other row asserts it
has no `errorTypeNodes`. Reversing the product's argument loop (temporary,
restored byte-identical) failed both rows in all nine profiles with the
primary at the second name, so the rows separate the order.

Capture `vrun-f8efd03b-f935-43f5-8297-6e9d7c770c6a`: 33/44 passed, 0
skipped; the eleven main tests failed only at their final golden comparison;
oracle-input hashes equal at start and end. Delta against copies of the N5a
goldens (throwaway `.cc/temp/n5b/golden-delta.py`, output in `receipts/`):
per main profile only `cases/recovery.ts`'s hash changed, the reads grew from
302 to 304 with the two rows last in that file, every earlier read, member
and construct is equal, and the sub-project and depth captures equal their
goldens. The eleven main captures were copied unchanged into
`expected-<profile>.json`.

### Not observable, and deferred

N5a's table stands (the unreachable conversion through an identifier read,
`anyArrayType` versus converted `autoArrayType`, empty-array target-ness,
never-assigned non-null automatic reads, interning and final-cache identity,
the `=`-left root step, the binding-element conjunct, diagnostics); none
became observable. Deferred, unpinned: an evolving antecedent that a switch
narrower inspects. Probes (throwaway `.cc/temp/n5b/probe-switch/`) show
TypeScript 7.0.2 itself panics (`Unhandled case in
resolveStructuredTypeMembers`) for `switch (typeof arr)` and `switch (arr)`;
the product refuses the first through `Model::get` (internal) but answers
`undefined` for the second, whose relation shortcut never reads members.
`switch (true)` with unrelated clauses passes the evolving type through in
both (`(string | number)[]`). Pinning a compiler panic needs an oracle form
the flow families lack; the owner is a follow-up before N9. Also unpinned:
once analysis is disabled at depth 2000 the product's identifier read returns
the recovered `errorType` before the tail, where the compiler still runs it
(its target question can demand an index type); the earlier early return is
kept, as no golden row separates the two.

### Validation receipts

Outputs and hash snapshots: `.cc/temp/n5b/receipts/`.

| Run | Scope | Result |
| --- | --- | --- |
| `vrun-243909ff-1caf-4ea3-9e10-74d65f418adb`, `vrun-d09541b0-fca6-4785-bf70-342f523b120b` | RED `type_flow_evolving.rs` (first run before the prelude variant) | failed: 630 reads, all `flow_required`, the nine `noImplicitAny` profiles × 70 |
| `vrun-6a0f0cf2-4994-4fbf-8a5c-f1871fbc824f` | RED `type_flow_predicates.rs` | failed: 18 reads (`recoveryEvolving`, `recoveryAuto`), `flow_required` |
| `vrun-7d47dd10-1b7f-4ad4-93e3-f0d925ac30ec`, `vrun-ceee2345-8827-4395-b04e-26947ad8fa80`, `vrun-3600a42e-e047-4a82-914d-046fc2c56131` | RED `type_reads.rs`, `type_query.rs`, `type_intrinsic_undefined.rs` | each failed on `flow_required` |
| `vrun-ccdcd379-4a2c-40e3-bda6-31b786f13d8f`, `vrun-673a0b83-6261-406d-b2bc-5f21021077eb`, `vrun-4ae056c3-8da1-42a3-a5c6-c9dac8de7d6b`, `vrun-30d4e518-46bc-4afe-aa2d-ee7a6210e0c9`, `vrun-4e0575c4-676f-4afd-9290-68c2f0b6508b` | GREEN, each file alone | passed |
| `vrun-e6586e50-1fcd-4354-8fc4-63bf397c90c9` | batch: the five files, `type_flow_parity.rs`, `type_flow_instanceof_in.rs`, `type_loop_cache.rs` | passed |
| `vrun-7f992907-0a0b-4ae7-b836-17367dcbfa2d` | risk set: 16 files (N7 refusals, constructor and static reads, prelude, access, capture, continuation, identity, `constructs.rs`) | passed |
| `vrun-3534a06d-bb77-4de0-882a-971844bde319` | `type_flow_predicates.rs` with the order rows on the frozen goldens | passed |
| `vrun-4ffe4c8e-7c07-41df-967a-b382202b744e` | lint (early; an unused import found by `vrun-39027b2b-b56d-43a1-a62e-37f2dcb07d17` was removed) | passed |
| `vrun-02a5a93a-fe4f-4a7e-baf7-38cb588b8820` | flow-families oracle, verification on the frozen goldens | **44/44 passed, 0 skipped**; every main, sub-project and depth actual byte-identical to its golden; oracle-input hashes equal at start, end and freeze |
| `vrun-cba502ad-4eeb-4773-9cb9-72531d3c1593`, `vrun-1081027a-bf1c-4acf-9345-0d4c24d00ffd` | the batch again after the last refactor, then on the final bytes | passed |
| `vrun-c47737b2-cce9-4040-9c15-1dd66cd7d65c`, `vrun-4c2baaaf-5506-4768-9be1-7365749bd695` | lint, format (full), final bytes | passed |

Rust hashes were equal before and after the final batch, lint and format.
Not run here: the full registered Rust suite, which the workflow's final
checkpoint runs.

### Review

The configured Fable xhigh adversarial review and the workflow's final
checkpoint (format and the full registered Rust suite) run after this seat
and receive these results; no finding had reached it when this section was
written, so their dispositions belong to the next N5b turn. The seat's own
design review (Ousterhout's reviewing route, sized to `ENVELOPE.md`'s
single-author local tool) changed three things and deferred two:

| Point | Disposition |
| --- | --- |
| `evolving_array_element(..).is_some()` stood in for the evolving test | fixed: `Model::is_evolving_array`, used by the mutation arm, the read's end and `isEvolvingArrayTypeList` |
| The automatic assignment branch nested four closures deep in the interpreter arm | fixed: `automatic_assignment_completion`, named for `getTypeAtFlowAssignment`'s branch |
| `Model::get`'s refusal said the type "escaped" the read, which a switch narrower inspecting it inside the read contradicts | fixed: the message names the missing structure, as `resolveStructuredTypeMembers` lacks a case too |
| An evolving antecedent consumed by a switch narrower | deferred (above): the pinned compiler panics there |
| The identifier tail after disabled analysis | deferred (above): a change passed its tests (`vrun-75fea28c-ec51-46b3-95a4-954665dad2e8`) but no golden separates it, so it was reverted rather than made without a failing reproduction |

### Review round 1 (Fable)

| Finding | Disposition |
| --- | --- |
| Blocking: the `getBaseTypeOfLiteralType` object shortcut had no golden row or RED | fixed: `compoundEvolving` (`let arr = []; arr.push(1); arr += "x"`) appended to `cases/evolving.ts`, earlier bytes unchanged. Goldens: `number[]` in the nine `noImplicitAny` profiles, `any[]` in `loose`, `never[]` in `implicit`, nothing acquired. RED with the shortcut removed: exactly that row failed in the nine profiles, at the final query, with the model's no-structure failure; GREEN with it restored (byte-identical) |
| Blocking: four `implicit` cells against ac-2 | owner ruling (2026-10-26): the fresh-request prelude and its failure semantics stay; in `implicit` only, these four cells' fixed expectation is `PreludeOverload` (`OverloadRecovery` at the enclosing call); no production change, and no other cell gains an exemption. Round 2 found these documents still pre-ruling; the N5a expectations, the four ‡ cells, this row and the plan were corrected (prose only) |
| Advice: refuse an evolving antecedent in the switch narrowers | deferred as recorded above: the compiler panics there, so neither answer nor refusal has a golden; the follow-up before N9 owns it |
| Advice: the depth-2000 tail | kept deferred, as recorded |
| Advice: `PreludeOverload` assumes the call begins its statement | fixed: the harness comment states the assumption, which holds for its four rows |
| Advice: the evidence size; C-N1's per-read target cost | recorded: this file is near the 256 KiB limit, so N6 splits older sections first; C-N1 measures the cost |

Capture `vrun-479f66fd-1b3a-49ee-bd84-46fe347c9a61`: 33/44 passed, 0
skipped, the eleven main tests failing only at their final golden
comparison; input hashes equal at start and end. Delta against copies of the
round-0 goldens (throwaway `.cc/temp/n5b/golden-delta-compound.py`): per main
profile only `cases/evolving.ts`'s hash changed, the reads grew from 304 to
305 with the row last in that file, and every other read, member, construct,
sub-project and depth capture is equal; the main captures were frozen
unchanged. Verification `vrun-d1f5276e-7da3-4b9b-a1a5-e16e1ef31f83`: 44/44
passed, 0 skipped, every actual byte-identical to its golden. RED
`vrun-907e83e9-1b42-4868-bc6f-4582fc305c65`; GREEN
`vrun-f409105d-c2dc-45e7-b477-3ba47e9b159e`; batch
`vrun-6412fb9c-58dc-42b7-9bb2-44d297c6ecf4`, lint
`vrun-e53bb59c-7a03-4df0-9ae9-122e2fc14697` and format
`vrun-a1d2f948-f7e6-43fe-9158-0abc22eb6ee0` passed on the final bytes.

### Handoff to N6

N6 starts from these bytes. Its scope is `Node::Pending` (`binding/flow.rs`
`bind_logical`, the two interpreter arms in `reads.rs` and
`reads/reachability.rs`). Nothing in N5b touched the binder. Still pending:
N6, N7 (whose `ctorEvolving` and `this.value` reads reach this family
through `flow_type_of_property_completion` and the shared read end; its
observable unreachable-property row), N8, N9, the presentation follow-up
(`predicateKeyPropertyUnknownKey`), the switch-over-evolving deferral above,
C-N1 and part V. Capability F is not complete.

## N6: enclosing logical-expression targets; `Node::Pending` removed

Done, uncommitted, at `1d20353` plus the uncommitted N0–N5b work. The
baseline was already green: before any production change, all 26
`cases/logical.ts` reads matched their goldens in all eleven profiles, so no
parent reached `Node::Pending` and no RED is claimed. Removing the
representation is the behavior-preserving cleanup the charter's test-first
exception allows (no valid input reaches it, per the inventory below), not a
fix. No binding rule, golden, fixture, CLI surface or failure vocabulary
changed.

### Source inventory

Native (`binder.go` at `2bd066d`): `currentTrueTarget`/`currentFalseTarget`
are written only by `doWithConditionalBranches` (1789-1797, save, set,
restore) and the `!` reversal in `bindPrefixUnaryExpressionFlow`
(2174-2183, swap, restore). They are read only by `bindBinaryExpressionFlow`
(2236) and `bindOptionalChainFlow` (2359) for an expression that
`isTopLevelLogicalExpression` (2782-2787, over `isStatementCondition`
2770-2780) does not call top-level, and neither read checks for nil.
`bindContainer` (1477) neither saves nor clears them. Rust: `Builder::branches`
(`flow.rs:357`) is written only by `Work::SetBranches` (`:524`), pushed only
by `schedule_in_branches` (`:1379`, `doWithConditionalBranches`),
`optional_rest` (`:1154`, the chain rest) and the `!` arm of `bind`
(`:767-772`); containers do not reset it either. `top_level_logical`
(`flow/syntax.rs:233`) stays the one owner of the parent decision.

| Parent role `isTopLevelLogicalExpression` excludes | Native: targets set by | Rust owner | Rows |
| --- | --- | --- | --- |
| `if` expression | `bindIfStatement` → `bindCondition` (1929) | `bind_if` → `schedule_condition` (`:1001`, `:1365`) | `logicalIf{,Paren,Not}`, `logicalIfOr`, `logicalIfCoalesce` |
| `while` expression | `bindWhileStatement` → `bindCondition` (1864) | `bind_while` (`:1195`) | `logicalWhile{,Paren,Not}` |
| `do` expression, after the body | `bindDoStatement` → `bindCondition` (1881) | `bind_do` (`:1224`) | `logicalDo{,Paren,Not}` |
| `for` condition (an absent one binds nothing) | `bindForStatement` → `bindCondition` (1894) | `bind_for` (`:1253`) | `logicalFor{,Paren,Not}` |
| Conditional-expression condition | `bindConditionalExpressionFlow` → `bindCondition` (2297) | `bind_conditional` (`:1023`) | `logicalConditional{,Paren,Not}` |
| Logical parent (`&&`, `\|\|`, `??`; `IsLogicalExpression` excludes logical assignment), either operand | `bindLogicalLikeExpression` → `bindCondition` (2265-2277) | `bind_logical` → `schedule_condition` (`:1059`) | `logicalLogicalParent{,Paren,Not}`, `logicalNestedRight` |
| Optional-chain receiver (the chain member's `Expression()`) | `bindOptionalChain` → `bindOptionalExpression` (2383-2391), from the access, call and non-null flows (2340, 2417, 2444) | `bind_optional` → `schedule_in_branches`, from the guarded access/non-null arm (`:849-851`) and `bind_call` (`:929-933`) | `logicalOptionalReceiver{,Paren,Not}` |

Each parent sets the pair immediately before binding that child and restores
the caller's pair after it. Parentheses bind their child with the pair
unchanged and `!` reverses it, in both binders: exactly the wrappers
`top_level_logical` walks through, so a nested logical expression receives
its parent's pair, possibly reversed. The controls `logicalTopLevel` (an
initializer) and `logicalArgument` (a call argument) are top-level and own
their join.

- **Unreachable flow.** Native `bindChildren` (1651-1661) and Rust `bind`
  (`:694`) bind every child of a node entered in unreachable flow without
  dispatching, so a logical expression there never asks for targets. Such a
  subtree stays unreachable: only a non-immediate container starts a flow,
  and it restores the outer one when it ends, while an IIFE or static block
  shares the unreachable flow and its return label gains no reachable
  antecedent. The path from an excluded parent to its logical expression is
  only parentheses and `!`, never a container, so a logical expression bound
  in reachable flow has a parent that was bound reachable, through the flow
  operation in the table.
- **Operator class.** Logical binary (`&&`, `||`, `??`) and logical
  assignment (`&&=`, `||=`, `??=`) expressions both reach this branch
  (`syntax::is_logical_operator`). The pair at a node is set by its ancestors
  before the node is bound, and no writer inspects the child's operator, so
  the rows, all of the binary class, prove each role for both. No golden has
  a non-top-level logical assignment. None was added: the target rule does not
  distinguish the operator; only `bindLogicalLikeExpression`'s body after the
  pair is chosen does, and N6 left that body unchanged.

### Changes

- `binding/flow.rs`: `Node::Pending` is deleted. `bind_logical`'s fallback
  (a mutation node, "native enclosing conditional branch targets are
  pending", followed by unrouted children) becomes
  `self.branches.expect("a non-top-level logical expression has enclosing
  targets")`, the binder's invariant style (`bind_optional`'s nested-chain
  `expect`); its doc comment states why the pair exists.
- `reads.rs` (the `read_flow_inner_completion` graph walk) and
  `reads/reachability.rs`: both `Node::Pending` arms are deleted. Both matches
  stay exhaustive without a wildcard arm.
- `tests/type_flow_logical_targets.rs` (new): the 26 rows in source order, each
  `Exact` in every profile, through `tests/support/flow_families.rs`
  `assert_case` (`Project::type_of` summary, `Found`, expression target, no
  issues).

Searches at the final bytes: `Node::Pending` and the old message occur in no
source, test or tool, only in this file's historical text and the archive.
`TypeBindingFailure::Pending` (`binding/semantic.rs:487`) and its producers
are untouched. The remaining `flow_required` producers are N7's
(`access.rs:707`, `variables.rs:1320`). The change adds no `.ok()`,
`unwrap_or*` or wildcard arm.

### Validation receipts

Outputs and hash snapshots: `.cc/temp/n6/receipts/`.

| Run | Scope | Result |
| --- | --- | --- |
| `vrun-e0e86779-3222-42e8-a225-d0887b3fe5c1` | baseline: `type_flow_logical_targets.rs` alone, before any production change | passed (26 rows × 11 profiles) |
| `vrun-c0b2faa2-e674-4b26-b7d8-5513733eb9df` | the same file after the cleanup | passed |
| `vrun-cc410fc1-33fe-475a-97ec-a3f761c2ad61` | batch: `type_flow_logical_targets.rs`, `type_flow_parity.rs`, `type_flow_continuation.rs`, `type_optional_reads.rs`, `type_optional_calls.rs`, `type_capture_flow.rs`, `type_flow_evolving.rs` | passed, 7 files |
| `vrun-f05932b6-2804-42d0-a8eb-664756fc1545` | `src/project/binding/flow.rs` | refused before running: the wrapper scopes `src/lib.rs`, `src/main.rs` or `tests/<target>.rs` |
| `vrun-3d2d7621-0510-403d-be8d-3fa2539e68f7` | `src/lib.rs` unit tests (including `flow.rs`'s) | passed |

The 112 oracle inputs and goldens N5b's final verification hashed
(`.cc/temp/n5b/receipts/inputs-compound-verify-end.sha256`, including all 44
`expected-*.json` and `cases/logical.ts`) are byte-identical now
(`oracle-inputs-now.sha256`), so verification
`vrun-d1f5276e-7da3-4b9b-a1a5-e16e1ef31f83` stands. No binding rule changed,
so the Rust evidence is N5b's full-suite checkpoint, this batch and the
library unit tests. Correction (N7a): the workflow's checks were format and
lint only (`.cc/temp/capability-f-n6-workflow.json`); no full Rust suite ran
in N6.

The archive split was checked separately (`evidence-split-check.txt`,
`evidence-link-check.txt`): the archive's body equals frozen lines 355-2024
byte for byte (SHA-256 `8916eacf…ae02`), this file's other lines equal the
frozen copy except the status paragraph, the dated pointer after the
producer table (review round 1) and this section, all 40 moved headings keep
their original anchors here, and all 58 relative links (45 with anchors) in
the four flow documents resolve under `github-slugger`, inline code spans
excluded (rerun after review round 1). The moved body has no links of its
own. Sizes: this file is about 109 KB and the archive is 166,854 bytes, both
under the 262,144-byte limit.

### Review

The seat's design review (Ousterhout, sized to `ENVELOPE.md`'s single-author
local tool) kept both remaining choices:

| Point | Disposition |
| --- | --- |
| `bind_logical` and `bind_optional` both choose a post-expression label or the enclosing pair | kept separate: native has two operations, and only the logical one resets `hasFlowEffects`; a shared helper would need a flag for that difference |
| An `expect` rather than a typed failure | kept: no valid input reaches it (inventory), the binder states construction invariants this way, and a typed variant would be a failure no input produces |

The configured Fable xhigh adversarial review runs after this seat. No
finding had reached it when this section was written, so its dispositions
belong to the next N6 turn.

### Review round 1 (Fable)

The review passed with four advisory items and no blocking finding.

| Advice | Disposition |
| --- | --- |
| `final-hashes.txt` recorded this file before its last edit | addressed: the receipt was regenerated after the review edits, with a note on the stale line |
| The final link-check receipt reported two code spans as broken targets without the explanation | addressed: the throwaway checker now skips inline code spans, and its rerun on the final bytes reports no broken target |
| The design-time producer table still reads as live for `Node::Pending` | addressed: a dated forward pointer to this section follows that table; the table itself is unchanged history |
| No golden nests a logical assignment under an excluded parent | deferred: the reviewer confirmed the operator-independence argument, so N6 needs no row; an `if (a && (x \|\|= y))`-style golden is an optional regression control for N8 or a corpus pass |

### Handoff to N7

N7 starts from these bytes, with the binder unchanged in behavior. Its scope
is the two remaining `flow_required` producers: `access.rs:707`
(`getFlowTypeOfAccessExpression`, a property read before assignment) and
`variables.rs:1320` (`PropertyInference::AutomaticFlow` →
`getFlowTypeInConstructor`/`getFlowTypeInStaticBlocks`), with synthetic
`this` references in `reads/reference.rs`. Its RED is
`tests/type_flow_properties.rs` over `cases/properties.ts` plus the migration
of `tests/type_property_inference.rs`, with `type_before_use.rs`,
`type_class_expression_checks.rs` and `type_class_heritage_checks.rs` as
regressions. It also owns the raw `this.p` row that observes the unreachable
arm's automatic conversion and the `ctorEvolving`/`this.value` reads (N5b).
Carried unchanged: the four `implicit` `PreludeOverload` cells (owner ruling,
N5b), neither broadened nor undone; the presentation follow-up
(`predicateKeyPropertyUnknownKey`) and the switch-over-evolving deferral,
both before N9; the documented depth-2000 early tail; N8 consumers; N9's
retirement of `flow_required` and the agent surfaces; C-N1's per-identifier
operation-target cost and corpus limits; part V, not started. An optional
regression golden with a non-top-level logical assignment is deferred to N8
or a corpus pass (review round 1). Capability F is not complete.

## N7a: property reads before assignment

Done, uncommitted, at `1d20353` plus the uncommitted N0–N6 work. A `this.p`
read that `getFlowTypeOfAccessExpression` assumes uninitialized, and whose
flow type still contains that `undefined`, now answers the declared property
type after the diagnostic's prerequisite, as the compiler does, instead of
refusing with `flow_required`. Constructor and static-block inference is
N7b's and still refuses (`variables.rs:1320`).

### The operation, at `2bd066d`

`checker.go` 11361-11405, in order: a definite assignment target returns
`removeMissingType(propType, optional)`; a symbol that is not a variable,
property or accessor (other than a method with a union type) returns
`propType`; an automatic `propType` returns `getFlowTypeOfProperty`;
otherwise `propType` becomes `getNarrowableTypeForReference(propType)`. Under
`strictNullChecks`, with a `prop` and its value declaration,
`assumeUninitialized` holds for (a) under `strictPropertyInitialization`, a
`this` access to an instance property without initializer, not ambient,
whose control-flow container is a constructor of the declaring class, or
(b) a `BinaryExpression` declaration with a property-access left operand in
the access's control-flow container. The flow type starts from
`addOptionalityEx(propType, false, assumeUninitialized)`. If the assumption
holds, `propType` lacks `undefined` and the flow type contains it, the
compiler reports TS2565 with `symbolToString(prop)` and returns `propType`
("to reduce follow-on errors"); only after that does a compound target take
`getBaseTypeOfLiteralType(flowType)`, and any other read the flow type.

`access.rs` `flow_type_of_access_completion` already ported every step in
that order, with gate (a) in its existing syntax owner
(`reference_property_access_context` → `source/members.rs`
`property_access_context`) and the display through
`diagnostic_symbol_display_completion`, the owner the identifier branch
(`reads.rs` `check_identifier_completion`) uses for TS2454. Only the
branch's result was missing.

Gate (b) is unreachable in the admitted profile: in a TypeScript file,
`GetAssignmentDeclarationKind` gives a binary-expression property declaration
only for an expando assignment (`ast/utilities.go` 1522-1543; the
module-exports, exports-property and this-property kinds are JavaScript-only),
the product's binder has no expando producer (`native_inputs.rs:330`), and
symbol tables refuse expando assignment declarations
(`symbol_tables.rs:239-241`). This is source inventory, not a final-query
proof; `property_access_context`'s doc comment now says so.

### Changes

- `access.rs` `flow_type_of_access_completion`: the branch returns
  `Ok(ty)` (the narrowable declared type, the compiler's reassigned
  `propType`) after reading the symbol display through the native sequence,
  instead of `flow_required`. Refactor with the file green: the assumption
  is held as `uninitialized: Option<PropertySymbolId>` (the property it was
  made for, as `assumeUninitialized` is set only with a `prop`), so the
  display demand can no longer be skipped by a separate `if let`; the gate's
  conditions and their order are unchanged. The N7a-only diff, against the
  file whose hash the RED receipt recorded, is
  `.cc/temp/n7a/receipts/n7a-access.diff`.
- `source/members.rs` `property_access_context`: doc comment on gate (b)
  only.
- `tests/type_flow_properties.rs` (new): all `cases/properties.ts` markers
  in source order through `assert_case`; the sixteen inference rows are
  `Elsewhere { task: "N7b" }`, the ten before-use rows `Exact` in every
  profile. No `PreludeOverload`, `Recovery` or `Unreduced` expectation is
  used.

No other `flow_required` producer, CLI surface, exit code or failure
vocabulary changed. The change adds no `.ok()`, `unwrap_or*` or wildcard
arm: the display's failure or recovery passes through `sequence.read(…)?`
unchanged, as every earlier prerequisite's does. No admitted input makes a
class property's symbol display fail, so that propagation is shown by the
code path, not by a failing row.

### Fixture additions (oracle capture; test-first exempt)

The planned eight rows cannot tell the declared type from the flow type
without `undefined` (in `beforeUse` and `beforeUseBranch`, the two that reach
the branch, both are `string`), and none has a compound target, whose
literal-base conversion the compiler applies only after this branch. Two rows were appended to `cases/properties.ts`, after
probes (throwaway, `.cc/temp/n7a/probe.mjs`, a copy of N5a's; scratch
project `.cc/temp/n7a/probe/`, outputs `probe-run1.txt` and, on the edited
fixture, `probe-fixture.txt`):

| Row | Strict profiles (both options) | `loose`, `nullable`, `uninitialized` |
| --- | --- | --- |
| `beforeUseNarrowed`: `value: string \| number`; `if (typeof this.value !== "number") this.value` before assignment | `string \| number` (TS2565): the declared type, not the narrowed `string` | `string` |
| `beforeUseCompound`: `value: string`; `this.value += "x"` before assignment | `string` (TS2565; the flow returned the initial `string \| undefined`): the declared type, before the compound conversion that would answer `string \| undefined` | `string` |

Neither row acquires an error type or a demand failure. Rejected candidates:
a literal compound (`"a" | "b"` with `+= ""`), which separates more but adds
TS2322 to the statement, and a compound target after assignment, whose
answer no ordering changes.

The capture (`vrun-cc05e6b8-b0b7-4dbc-987d-bee40da63216`, 29 minutes) failed
only the eleven main profiles' golden comparisons, as a capture must; the
jsx, no-record and depth projects passed, and the oracle inputs were equal at
its start and end. The delta (`.cc/temp/n7a/golden-delta.py`, throwaway,
output `golden-delta.output.txt`) compares the capture with copies of all 44
goldens taken before the edit (`.cc/temp/n7a/goldens-before/`; the 112
oracle inputs then equalled N5b's final verification,
`inputs-before-edit.sha256`): in each main profile only `cases/properties.ts`'s
input hash changed, the reads grew by exactly the two rows, last in that file
in source order, and every earlier read, `members` and `constructs` are
equal; the jsx, no-record and depth captures equal their goldens. The new
rows' facts equal the probes' in all 22 cells. The eleven main captures were
copied unchanged into `expected-<profile>.json`, whose recorded
`properties.ts` hash equals the file. Verification
`vrun-ff8f20c1-aed8-4f2c-b64e-f1a410ca02fd` then passed 44 of 44 with none
skipped; the inputs were equal at the freeze and at its start and end, and
every actual is byte-identical to its golden. Because `properties.ts` and
the eleven main goldens changed, this run, not N5b's
`vrun-d1f5276e-7da3-4b9b-a1a5-e16e1ef31f83`, verifies the current inputs.

### RED, GREEN and mutations

The RED ran the planned 24-row table before any production change
(`vrun-4144703f-5f41-46b4-bd40-9ea93128689b`): exactly 16 cells failed,
`beforeUse` and `beforeUseBranch` in the eight profiles with both
`strictNullChecks` and `strictPropertyInitialization`, each on
`flow_required` ("property used-before-assignment consumes excluded
definite-assignment analysis") at the read; the other 72 cells of the eight
rows already passed, since no other row reaches the branch. Changing the
refusal to the declared type made the file green
(`vrun-fac34dcb-3e86-42e7-bc77-4d8f01d4cbfd`), and it stayed green after the
refactor (`vrun-168b16f8-2588-4c17-b0f5-7c54574ca4c7`) and on the 26-row
table with the new goldens (`vrun-9cc15b5e-56ec-4f84-931e-7d42ad0a24d8`).

The two appended rows were captured after the fix, so their fail-without-fix
proof is a mutation run. Each mutation was applied to the green bytes by
`.cc/temp/n7a/mutate.py` (throwaway), run on the single file, and restored
to the green hash (`eb38046b…`), checked:

| Mutation | Run | Failed cells |
| --- | --- | --- |
| A: the old refusal | `vrun-dbb95c99-9586-4770-932d-f5c52e74209d` | 32: `beforeUse`, `beforeUseBranch`, `beforeUseNarrowed`, `beforeUseCompound` in the eight strict profiles, each `flow_required` |
| B: the compound literal-base conversion before the branch | `vrun-c36b6448-66a9-4be5-a339-4d44e7821d01` | 8: `beforeUseCompound` only, answering `string \| undefined` |
| C: the flow type without `undefined` instead of the declared type | `vrun-931449b6-06bc-4222-ba4c-a3c1ee600fd1` | 8: `beforeUseNarrowed` only, answering `string`; the planned eight rows pass under it |

### Validation receipts

Outputs and hash snapshots: `.cc/temp/n7a/receipts/`.

| Run | Scope | Result |
| --- | --- | --- |
| `vrun-4144703f-5f41-46b4-bd40-9ea93128689b` | RED: `type_flow_properties.rs` (24 rows) before the production change | failed: 16 cells, `flow_required` |
| `vrun-fac34dcb-3e86-42e7-bc77-4d8f01d4cbfd`, `vrun-168b16f8-2588-4c17-b0f5-7c54574ca4c7` | GREEN, then after the refactor (24 rows) | passed |
| `vrun-d0ced582-bd28-4e05-9550-2d948cc12e12` | format (changed scope) | passed |
| `vrun-cc05e6b8-b0b7-4dbc-987d-bee40da63216` | flow-families oracle capture | 33 of 44; the eleven main goldens differ by the two rows only |
| `vrun-ff8f20c1-aed8-4f2c-b64e-f1a410ca02fd` | flow-families oracle verification on the frozen goldens | **44/44 passed, 0 skipped**; byte-identical actuals; inputs equal at freeze, start and end |
| `vrun-9cc15b5e-56ec-4f84-931e-7d42ad0a24d8` | `type_flow_properties.rs` (26 rows) on the new goldens | passed |
| `vrun-dbb95c99-…`, `vrun-c36b6448-…`, `vrun-931449b6-…` | mutations A, B, C (above) | each failed exactly as tabled; restored |
| `vrun-9b61549f-d1f8-4336-8cea-d1bea90a3013` | batch: `type_flow_properties.rs`, `type_before_use.rs`, `type_class_expression_checks.rs`, `type_class_heritage_checks.rs`, `type_access_anchors.rs`, `type_flow_evolving.rs` | passed, 6 files |
| `vrun-01fcd76c-4a2d-483d-a233-f316f67c5829` | the other golden readers and N7b's refusals: `type_flow_parity.rs`, `type_flow_predicates.rs`, `type_flow_instanceof_in.rs`, `type_flow_logical_targets.rs`, `type_property_inference.rs` | passed, 5 files |
| `vrun-9064375c-efe6-4b60-85b6-5924e7a8268f` | lint (full) | passed |

Hashes: `red-hashes.sha256` (the RED's inputs), `inputs-*.sha256` (the 112
oracle inputs at each step), `checked-files-start.sha256` and
`checked-files-end.sha256` (the N7a sources, test and case file; equal).
Not run here: a full Rust suite. The workflow's checks are format and lint
(`.cc/temp/capability-f-n7a-workflow.json`); the Rust evidence is these
batches, N6's batch and library run, and N5b's full-suite checkpoint before
them.

### Review

The seat's own design check (Ousterhout, sized to `ENVELOPE.md`'s
single-author local tool) kept these choices:

| Point | Disposition |
| --- | --- |
| The assumption as `Option<PropertySymbolId>` rather than a `bool` beside the symbol | kept: the property the assumption was made for is the one the display needs, so no separate `if let` can skip the demand; conditions and order unchanged |
| A helper for the declared-type return | none: three lines in the existing owner, the shape of the identifier branch; a helper would be a pass-through |
| Gate (b) | not ported: no admitted input reaches it; its reason is recorded at the syntax owner and above |
| Two rows beyond the planned eight | added: the probe showed the eight could not separate the declared type from the flow type without `undefined` (mutation C confirms), nor pin the compound order (mutation B); the cost was one capture and one verification |

### Review round 1 (Fable)

The review passed with three advisory items and no blocking finding.

| Advice | Disposition |
| --- | --- |
| The plan's N7a "Red" and "Done when" bullets still said 24 markers and eight rows | addressed: both bullets now say 26 markers and ten rows, naming the two appended rows |
| Gate (b)'s unreachability rests on source inventory, with no final-query proof | deferred: the reviewer verified the claim against `GetAssignmentDeclarationKind` and the product source; a pinned `Project::type_of` test that an expando property read before assignment fails explicitly (the `symbol_tables.rs` refusal) belongs to N7b or N9 (handoff below) |
| `strictNullChecks` is checked both in `access.rs` and in `property_access_context` | declined: the reviewer found it justified and suggested no change; it mirrors the compiler's nested conditions, and the syntax owner still makes the gate's one syntax decision |

### Handoff to N7b

N7b starts from these bytes and is planned separately. Its scope is the one
remaining `flow_required` producer, `variables.rs:1320`
(`PropertyInference::AutomaticFlow` →
`getFlowTypeInConstructor`/`getFlowTypeInStaticBlocks`), source recipes in
`source/variables.rs`, `access.rs` `flow_type_of_property_completion`, and
synthetic `this` references (including private names) in
`reads/reference.rs`. It migrates, each from its pinned outcome and never to
an either-answer expectation:

- the sixteen inference rows of `tests/type_flow_properties.rs`
  (`ctorBranches`, `ctorNullOnly`, `ctorUnassigned`, `ctorOptional`,
  `ctorNullable`, `ctorPrivate`, `ctorEvolving`, `ctorDeclare`,
  `declareBase`, `noConstructor`, `staticBlock`, `staticBlocksSecond`,
  `staticBlockNullOnly`, `staticPrivate`, `staticNoBlock`, `staticDeclare`),
  now `Elsewhere { task: "N7b" }`;
- the six `FlowRequired` markers of `tests/type_property_inference.rs`
  outside `implicit-any.json` (`emptyConstructor`, `assignedConstructor`,
  `emptyStatic`, `assignedStatic`, `declareWithConstructor`,
  `staticDeclareWithBlock`), whose answers
  `tools/type-native-property-inference-oracle.test.mjs` checks;
- `recoveryConstructor` in `tests/type_flow_predicates.rs`
  (`Elsewhere { task: "N7" }`): the located error-typed `MissingItem`
  recovery failure (TS2304, acquiring `recoveryConstructorItem`) in the nine
  `noImplicitAny` profiles and exact `any` in `loose` and `implicit`.

It inherits N5's obligation to find a raw `this.p` read that observes the
unreachable arm's automatic conversion; that conversion is ported but still
unobserved, and an unchanged summary does not prove it. Optional, for N7b or
N9 (review round 1): a pinned `Project::type_of` test that an expando
property read before assignment fails explicitly, giving gate (b)'s
unreachability a final-query proof. Carried unchanged:
the four `implicit` `PreludeOverload` cells (owner ruling, N5b), neither
broadened nor reused; N8's consumers and service integration, with N6's
optional logical-assignment regression golden; the presentation follow-up
(`predicateKeyPropertyUnknownKey`) and the switch-over-evolving deferral,
both before N9; the documented depth-2000 early tail; N9's retirement of
`flow_required` and the agent surfaces; C-N1's costs and corpus limits;
part V, not started. N7 stays partial until N7b removes the inference
refusal. Capability F is not complete.

## N7b: constructor and static-block inference

Done, uncommitted, at `1d20353` plus the uncommitted N0–N7a work. Under
`noImplicitAny`, an unannotated property without initializer now takes the
type its class's constructor or static blocks assign, as
`getTypeForVariableLikeDeclaration` does, instead of refusing with
`flow_required`. That was the last producer: no source produces
`flow_required` now (its private helper was removed, below), and the public
`FlowRequired` reason, its gap name and the agent guidance stay until N9
retires them. No CLI operation, flag, exit code, output field or failure
reason changed, so no agent distribution surface changed.

### The operations, at `2bd066d`

- `getTypeForVariableLikeDeclaration`'s property branch (`checker.go`
  16665-16701): an instance property uses `FindConstructorDeclaration` (the
  first constructor with a body, `ast/utilities.go` 2479), a static property
  every class static block in member order; only without one does its own
  Ambient modifier ask `getTypeOfPropertyInBaseClass`. Each passes
  `declaration.Symbol()`, the binder's symbol, never a late-bound or merged
  one. A found type gets `addOptionalityEx(t, true, isOptional)`; none stays
  none, which widening reports (TS7008) and answers `any`.
- `getFlowTypeInConstructor`/`getFlowTypeInStaticBlocks` (`flow.go`
  2436-2482): the name node is created from `symbol.Name`, a
  PrivateIdentifier of what follows the first `@` for an internal private
  name, otherwise an Identifier of the whole name, once per call; each
  container gets a fresh `this.name` access whose parent is the constructor
  or block and whose FlowNode is its `ReturnFlowNode`. `getFlowTypeOfProperty`
  reads it; a result that is `autoType` or `autoArrayType` first reports
  TS7008 (`symbolToString`, then `TypeToString`); `everyType(t,
  IsNullableType)` is no type (constructor) or the next block (static);
  anything else is `convertAutoToAny(t)`, so a static property stops at its
  first block with a type.
- `getFlowTypeOfProperty` (`checker.go` 11413): initial `undefined`, or the
  first base type's property type when the property is not auto-typed or is
  Ambient; then `getFlowTypeOfReferenceEx(reference, autoType, initial)`
  with no flow container.
- `isMatchingReference` (`flow.go` 1576) compares access names as text
  (`getAccessedPropertyName`), so `#value` matches `this["#value"]`, and
  `this` matches only `this`.
- The binder (`binder.go` 1520-1583) treats a static block as immediately
  invoked: no Start node, a return label, and the enclosing flow continues
  from the block's end. A block's return flow therefore runs back through
  earlier module code, including other classes' static blocks.
- `IsNullableType` (`checker.go` 18583) is `hasTypeFacts(t,
  IsUndefinedOrNull)`; `any` and the error type have `UnknownFacts` without
  it, so an error-typed result is a type, not an absence.

### Owners

| Native operation | Owner now | Composes |
| --- | --- | --- |
| `getTypeForVariableLikeDeclaration`, property branch | `variables.rs` (the `noImplicitAny` property arm): one raw `declaration.Symbol` lookup (`reference_raw_symbol_of_declaration`, registered once) for all three sources, then `addOptionalityEx(t, true, isOptional)` or none | `add_optionality_completion` |
| Source selection (`FindConstructorDeclaration`, `core.Filter(members, IsClassStaticBlockDeclaration)`, own Ambient) | `source/variables.rs` `property_inference` → `Option<PropertyInference>`: `Constructor(root)`, `StaticBlocks(roots)` in member order, `BaseClass`; `None` is no source | `syntax::find_constructor_declaration`, `syntax::modifier_flags` |
| `getFlowTypeInConstructor` | `access.rs` `flow_type_in_constructor_completion` | the shared step below |
| `getFlowTypeInStaticBlocks` | `access.rs` `flow_type_in_static_blocks_completion`: one created name, blocks in order, the first type returns | the shared step below |
| the step both take per container | `access.rs` `inferred_property_type_completion`: the container's binder `return_flow`, the created access, `getFlowTypeOfProperty`, the TS7008 displays for an automatic result, `everyType(…, IsNullableType)`, `convertAutoToAny` | `diagnostic_symbol_display_completion`, `check_diagnostic_type_display_completion`, `members.rs` `convert_auto_to_any` |
| `getFlowTypeOfProperty` | `access.rs` `flow_type_of_property_completion`, now over a `ReferenceNode` (an actual access, or a created one) | `type_of_property_in_base_class_completion`, `flow_type_of_reference_completion` |
| the created name node (`NewIdentifier`/`NewPrivateIdentifier` from `symbol.Name`) | `binding/ordering.rs` `NativePropertyKey::created_access_name`: the exact `strings.Index(Name, "@")` port over the key's parts | `property_symbol_name_facts` (the raw symbol's key) |
| the created access (`NewPropertyAccessExpression(NewKeywordExpression(ThisKeyword), name)`) | `reads/reference.rs` `new_this_created_property_reference`, over the factory shared with the initialization checks; `AccessName` names its three shapes (captured name, computed element, created name) | — |
| `everyType(t, IsNullableType)` | moved from `reads/predicate_narrowing.rs` to `facts.rs` `every_type_nullable_completion`, beside `IsNullableType`; `narrowTypeByTypePredicate` still uses it | `is_nullable_type_completion` |

The created access stores its name's text in the created node's
`property_name`, now a `NativePropertyKey` (the destructuring literal and
access store `NativePropertyKey::fixed` of the same name they stored before,
the key `reference_property_name_completion` already built from it), and
created nodes no longer report a `reference_name`, which only qualified names
and meta-properties carry (no consumer read it for a created kind). Native
shares one name node across a call's static blocks; each product access
carries the same key, and nothing observes the name node's identity. The
`flow_required` helper in `reads.rs` lost its last caller and was removed
mechanically because lint (`-D dead-code`) rejects it; the public
`SemanticFailureReason::FlowRequired`, `gaps.rs`'s `flow_required` name, the
CLI unit test and the agent guidance are unchanged for N9.

### Fixture additions (oracle capture; test-first exempt)

The sixteen planned rows pin the precedence, nullability, optionality,
private spelling, evolving arrays and continuation after a nullable block,
but not which flow a constructor reads, the stop at the first static type,
what a nullable block's consumed recovery becomes, or the name the reference
is created with. Probes (throwaway, `.cc/temp/n7b/probe.mjs`, a copy of
N7a's; scratch projects `.cc/temp/n7b/probe*/`, outputs `probe-run*.txt`)
settled ten rows, appended to `cases/properties.ts` after its 26 (earlier
bytes unchanged). The nine `noImplicitAny` profiles answer as below; `loose`
and `implicit` answer `any` for every row, and none acquires an error type
except where noted.

| Row | Answer | What it separates |
| --- | --- | --- |
| `ctorExits`: `if (c === 0) { this.value = 1; return; }`, `if (c === 1) { this.value = true; throw 0; }`, then `this.value = "s"` | `string \| number` | the return label (an early return joins, a throw does not) from the fall-through end (`string`) or every exit (with `boolean`) |
| `ctorAlwaysThrows`: `this.value = 1; throw 0;` | `any`, codes `[]` | an unreachable return flow; see the raw-property section (`any` with or without the conversion) |
| `ctorEmptyArray`: `this.value = []` | `any[]`, TS7008 | the automatic array type is a type, reported and converted, not an absence (`any`) |
| `ctorCompound`: `this.value = 0; this.value += 1` | `number` | the compound branch's antecedent base type, which never reads the property's own type (`any` by circularity) |
| `ctorSelfReference`: `this.value = 0; this.value = this.value + 1` | `any`, TS7022 twice | reading the property inside its own inference is the compiler's circular resolution (`reportCircularityError`), which the product reports, as its established policy, as the located `CircularType` failure at the declaration (`CircularExcept`, below) |
| `ctorComputed`: `[key]` (a `unique symbol`) with `this[key] = 1`, read through `const value = i[key]` | `any`, TS7008 | the reference is named from the binder's symbol, `\xfecomputed`, which no access matches; the late-bound key, or the declaration's own computed expression as `isPropertyInitializedInConstructor` builds it, would match (`number`) |
| `ctorPrivateText`: `this.#value = 1; this["#value"] = "s"` | `string` | the PrivateIdentifier's `#value` text matches the element access with the same string; a private identity would not (`number`) |
| `staticEnclosingFlow`: an empty `static {}` after another class's `static { this.value = 1; }` | `number` | a static block's return flow continues through earlier module code, where the other class's `this.value` matches syntactically; a block with its own Start answers `any` |
| `staticFirstStops`: `static { this.value = 1; }` then `static { this.value = missingLater; }` | `number`, no acquisition | the first block with a type ends inference; reading the later block acquires TS2304's error type |
| `staticRecoveredNullable`: `static { this.value = (missingFirst, null); }` then `static { this.value = 1; }` | `number`, one error acquisition, TS2304 and TS2695 | a nullable block continues to the next, and what it consumed stays with the result; the product's answer is therefore the located `missingFirst` failure (`RecoveryExcept`) |

`ctorComputed` reads the property through a variable because the compiler
oracle has no typed anchor at an element access's `[`. Rejected candidates:
a class-name assignment in a static block (`StaticClassName.value = 1`),
which does not match `this.value` and so answers from whatever earlier
module code assigns, the same rule `staticEnclosingFlow` pins directly; a
static block that always throws, which makes every later module statement
unreachable for the rows after it; string and numeric literal names
(`"a b"`, `0x10`), whose symbol name and declaration text agree, so they
separate nothing.

### The inherited raw `this.p` obligation

N5b expected the unreachable arm's `convertAutoToAny` to become observable at
N7's raw `this.p` reads (`flow_type_of_property_completion`). The source and
probes show it does not, and why:

1. A raw read reaches `getFlowTypeOfProperty` only when its `propType` is
   `autoType` (`checker.go` 11372), which
   `checkPropertyAccessExpressionOrQualifiedName` sets only when
   `isThisPropertyAccessInConstructor` holds (11350, 27194): a JavaScript
   constructor-declared this-property (a BinaryExpression value
   declaration, `isConstructorDeclaredThisProperty` 18104) or an auto-typed
   property whose `getDeclaringConstructor` (27211) is the read's
   this-container. A TypeScript PropertyDeclaration's `GetThisContainer` is
   never a constructor, and `getTypeOfSymbol` returns `autoType` only for
   variables (16617), so in the admitted profile no raw property read takes
   that path. The product's `is_automatic` arm in `flow_type_of_access_completion`
   is unreachable for the same reason (it also admits `autoArrayType`, where
   the compiler compares with `autoType` only; unreachable either way,
   recorded, not changed).
2. The created references reach the arm: a constructor that always throws
   has an unreachable return flow (`ctorAlwaysThrows`), and a raw read after
   `return;` (probe `rawUnreachable`) answers its declared, inferred type,
   which the conversion leaves unchanged (`number` in the strict profiles).
3. Inference answers `any` with or without the conversion. Converted, the
   result is `any`, not nullable, and converts to itself; unconverted, it is
   `autoType`, which demands TS7008's two displays, is not nullable, and
   converts to `any`. A static block stops at that block either way. The
   difference is TS7008's prerequisites only: `ctorAlwaysThrows`'s golden
   codes are `[]` in every profile, where `ctorUnassigned`'s are `[7008]`,
   which is compiler-only evidence that the compiler converts. The product
   exposes no diagnostics, and both displays (a class property's
   `symbolToString`, `autoType`'s `TypeToString`) are clean for every
   admitted declaration, so no public query separates them.
4. Mutation H (the arm returns the declared type unconverted) leaves
   `tests/type_flow_properties.rs` green (below). The existing conversion is
   therefore source and invariant evidence (the ported default arm), not
   final-query proof. The remaining limit: an admitted declaration whose
   TS7008 symbol or type display fails or recovers would separate the two;
   none is known.

The ten rows' facts in the capture equal the probes' in all 110 cells.

### RED, GREEN and mutations

The three migrations ran first, each alone, before any production change
(hashes `.cc/temp/n7b/receipts/red-hashes.sha256`):

| Run | File | Result |
| --- | --- | --- |
| `vrun-13a813d1-3d52-4ca0-b522-942d59a14e3d` | `type_flow_properties.rs` (26 rows) | failed: 108 cells, the twelve rows that reach a constructor or block in the nine `noImplicitAny` profiles, each `flow_required` at the declaration; `declareBase`, `noConstructor`, `staticNoBlock` and `staticDeclare` already passed |
| `vrun-6a36dc4b-e03e-415f-87bc-782a80be0155` | `type_property_inference.rs` | failed on `flow_required` at the first migrated marker (`strict.json/emptyConstructor`); the missing-global recovery test passed |
| `vrun-b124cbad-b74b-419a-93e8-39007e479762` | `type_flow_predicates.rs` | failed: `recoveryConstructor` in exactly the nine profiles, on `flow_required`; `loose` and `implicit` already answered `any` |

After the production change all three passed alone
(`vrun-7e4690a3-e8b8-4a5c-9117-0a484c4cbdf2`,
`vrun-6b3c77e2-ecfb-49e5-9077-f8274bf984c7`,
`vrun-16719452-e776-44d2-95f3-613fa53d9b05`). On the frozen 36-row goldens
the properties file failed only `ctorSelfReference` in the nine profiles
(`vrun-442fe4a1-bfbf-4c79-818c-4eb734608bb4`): the product answered the
located `CircularType` failure at the property declaration. That is the
product's established answer to a consumed `reportCircularityError`
recovery, whose compiler type is `any` and not the error type (an Invalid
`circular_type` in the [types design](types-design.md)'s closed vocabulary;
`node_types.rs` `report_symbol_circularity_completion`;
`tests/type_constant_return.rs` pins the same TS7023 shape,
`tests/type_circular.rs` the alias form), so the harness gained
`CircularExcept { class, exact_in }`: exact in `loose` and `implicit`,
elsewhere the golden must report TS7022 without an error acquisition and the
product must fail with `CircularType` at the first member of `class`. The
file then passed (`vrun-fe6f698c-b8a7-4d5d-90d1-9eb5fb1e5d5c`) and again on
the final formatted bytes (`vrun-0247100c-0679-449f-b256-1878e646a0da`).

The ten controls were captured after the change, so their fail-without-fix
proof is a mutation run. Each mutation was applied to the final green bytes
by `.cc/temp/n7b/mutate.py` (throwaway), run on the properties file alone,
and restored to the green hashes (`.cc/temp/n7b/green/hashes.json`,
checked after the last run):

| Mutation | Run | Failed cells |
| --- | --- | --- |
| A: the old refusal for both automatic sources | `vrun-69b3f577-9e7c-4b6f-bf7e-8ff0501b08f1` | 198: the twelve original automatic rows and all ten controls, in the nine profiles, each `flow_required` |
| B: every static block is read; the first type still wins | `vrun-8f2040b6-b939-4128-a13a-75f118edaf31` | 9: `staticFirstStops`, the located `missingLater` failure |
| C: a nullable block's recovery is dropped before the next block | `vrun-1e09f636-e255-4472-bbec-541fa200984a` | 9: `staticRecoveredNullable`, exact `number` |
| D: the created name keeps the private identity | `vrun-b1282588-dc13-427c-9c39-a21a1dce656d` | 27: `ctorPrivate`, `staticPrivate`, `ctorPrivateText`, each `any` |
| E: the late-bound declaration symbol instead of `declaration.Symbol` | `vrun-b5da81ce-40aa-43bb-adfd-ac1b88d7d2b2` | 9: `ctorComputed`, `number` |
| F: the constructor's fall-through end instead of its return flow | `vrun-ab141116-53b6-48bf-9ac1-b4483feb6b3b` | 9: `ctorExits`, `string` |
| G: a static block bound with its own Start (`flow/syntax.rs` `immediate`) | `vrun-588ff0e2-107c-47d6-8003-5ec5e49f097f` | 9: `staticEnclosingFlow`, `any` |
| H: the unreachable arm without `convertAutoToAny` | `vrun-80b6e97a-ae31-4835-b1a2-37fb6a7845ce` | none (the observability limit above) |
| I: inference without `convertAutoToAny` | `vrun-3647655b-6e0d-43e1-ad45-ac0ac8c6b795` | 9: `ctorEmptyArray`, `undefined` (the unconverted `autoArrayType` sends the raw read through the product's `is_automatic` arm) |
| K: a nullable block ends static inference | `vrun-2aaa8276-a81f-4977-9053-69ce20177227` | 9: `staticBlocksSecond`, `any` |

Not separated by a row: the TS7008 displays' order and presence (both clean
for every admitted declaration), and `ctorAlwaysThrows` beyond reaching an
unreachable return flow without failing.

### A throwaway cross-check

Eleven shapes outside the fixture (`.cc/temp/n7b/probe3/`: a loop, a class
expression, an `accessor` field, `??=`, a condition on the property,
`try`/`finally`, `switch`, a static `for` loop, a second property read from
the first, an element write and `declare` over a base with a constructor)
were run through the compiler probe (`probe-run3.txt`) and a temporary
product test deleted after its run (`vrun-9a6fca19-cbe1-4c40-8ad4-cbce59d35ac0`,
output `product-probe3.txt`) in `tsconfig`, `loose` and `nullable`: all 33
answers agree. It is not a committed expectation; the loop row exercised the
flow-cache key for a created access, which no golden does.

### Validation receipts

Outputs and hash snapshots: `.cc/temp/n7b/receipts/`.

| Run | Scope | Result |
| --- | --- | --- |
| `vrun-13a813d1-…`, `vrun-6a36dc4b-…`, `vrun-b124cbad-…` | RED, each file alone, before any production change | failed as tabled above |
| `vrun-7e4690a3-…`, `vrun-6b3c77e2-…`, `vrun-16719452-…` | GREEN, each file alone (26-row properties table) | passed |
| `vrun-3a74c8a7-8302-4a79-9113-e43d63c51a31` | flow-families oracle capture | 33 of 44; the eleven main goldens differ by the ten rows only (`golden-delta.output.txt`) |
| `vrun-a5cbc618-b95c-4129-a78d-e7d5391f5e4e` | flow-families oracle verification on the frozen goldens | **44/44 passed, 0 skipped**; byte-identical actuals; inputs equal at freeze, start and end |
| `vrun-442fe4a1-…`, `vrun-fe6f698c-…`, `vrun-0247100c-…` | the 36-row properties table: before `CircularExcept`, after it, on the final bytes | failed (`ctorSelfReference` only), passed, passed |
| mutations A–K | above | each as tabled; restored |
| `vrun-98b644de-b8ec-4d99-8784-38aa0ab5bcb0` | batch: `type_flow_properties.rs`, `type_property_inference.rs`, `type_flow_predicates.rs`, `type_before_use.rs`, `type_class_expression_checks.rs`, `type_class_heritage_checks.rs`, `type_flow_evolving.rs`, `type_flow_logical_targets.rs`, `type_access_anchors.rs`, `type_identifier_completion.rs` (destructuring's created access), `type_destructuring_dependencies.rs`, `type_loop_cache.rs` (flow-cache keys), `type_flow_parity.rs`, `type_flow_instanceof_in.rs`, `type_circular.rs` | passed, 15 files |
| `vrun-7e3bec14-c586-46b9-b0fe-1c036c2e5e69` | `src/lib.rs` unit tests | passed |
| `vrun-119b9e87-…`, `vrun-6a04692b-…` | lint, before and after removing the `flow_required` helper | failed (`-D dead-code` on the helper), passed |
| `vrun-417e4ba8-…`, `vrun-f4ec6e22-…` | format, before and after applying its diff | failed, passed |
| `vrun-c8c5da6c-742a-4f4e-a7ce-8742b466c051` | lint (full) on the final bytes | passed |
| `vrun-03f4e51b-f7df-4cd4-984d-8d9e3d3c433e` | format on the final bytes | passed |

Hashes: `inputs-*.sha256` (the 112 oracle inputs at each step),
`checked-files-start.sha256` and `checked-files-final.sha256` (the N7b
sources, tests and case file). N7b-only diffs exist where a start copy is
hash-verified: `n7b-access.diff` (against `.cc/temp/n7a/access.rs.green`,
the N7b start), `n7b-properties-ts.diff` (append only) and
`n7b-head-baseline.diff` (`ordering.rs` and `type_property_inference.rs`,
whose start is HEAD). `n7b-tracked.diff` compares with HEAD `1d20353` and
so includes all uncommitted N0–N7a work; it served only the banned-pattern
search (`DIFFS-README.md`). Not run here: the full Rust suite, which
this workflow's checks run after the seat (with format again); the corpus
checkpoint (C-N1).

### Review

The seat's own design check (Ousterhout, sized to `ENVELOPE.md`'s
single-author local tool) kept these choices:

| Point | Disposition |
| --- | --- |
| Two entry points over one per-container step, rather than one function with a flag | kept: each names its native operation for the next search; the step holds the shared rule (displays, nullability, conversion) once, and only the static loop's continue-or-stop differs |
| The created name as a text key on the created access, without a created name node | kept: native's name node has no parent and only its text is read (`getAccessedPropertyName`, the flow-cache key); `AccessName` makes the three shapes explicit instead of four optional parameters |
| `created_access_name` on `NativePropertyKey` | kept: the private prefix and `@` rule is a name-domain decision; the port is exact for every key shape, not only the private one the binder produces |
| The container's return flow read in `access.rs` as the initialization check reads it | kept, not unified: the before-use caller maps the same `NotRetained` invariant through `read_binding_failure`, and changing either caller's failure identity is outside N7b |
| `everyType(t, IsNullableType)` moved, not copied | done: one owner in `facts.rs` for both callers |
| `flow_type_of_access_completion`'s `is_automatic` arm also admits `autoArrayType` | recorded, not changed: unreachable for TypeScript inputs (the raw-property section), so no row can pin a change |

### Review round 1 (Fable)

The review passed with four advisory items and no blocking finding.

| Advice | Disposition |
| --- | --- |
| The design's ownership row for `getFlowTypeInConstructor`/`getFlowTypeInStaticBlocks` still named the removed `PropertyInference::AutomaticFlow` arm and `new_this_property_reference` | addressed: the owner column now names `access.rs` `flow_type_in_constructor_completion`, `flow_type_in_static_blocks_completion` and `inferred_property_type_completion`, called from `variables.rs`, with `new_this_created_property_reference`; the plan's N7b "Owns" bullet, which named the same variant, now says what replaced it |
| `n7b-tracked.diff` has a baseline before N7a, so it shows N7a's return and the admission removal as N7b work | addressed: the receipts now hold N7b-only diffs wherever a start copy is hash-verified (`access.rs` against the N7a green copy, the case file, and the two files whose start is HEAD), and `DIFFS-README.md` states each baseline and that `n7b-tracked.diff` is a HEAD diff used only for the banned-pattern search; no start copy exists for the other sources, whose N7b changes the Owners section lists |
| No row pins a constructor whose only, nullable assignment consumed a recovery (`this.value = (missing, null)`) | deferred: the reviewer confirmed from `NativeCompletion::and_then` that the recovery survives the `None` arm in `variables.rs`, so the product already gives the located failure; the row needs a fixture edit and a capture, an optional control for N8 or a corpus pass (handoff below) |
| `flow_type_of_access_completion`'s automatic arm admits `autoArrayType` where the compiler compares `autoType` only | declined as a change, as advised: the arm is unreachable for TypeScript inputs, the divergence stays recorded (raw-property section, Review above), and it changes only when a row can separate it |

### Handoff to N8

N8 starts from these bytes. No source produces `flow_required` now; the
reason, its gap name, the CLI unit test, `tools/native-corpus-comparison*`
and the agent guidance stay for N9, which also retires the vocabulary.
Carried unchanged: the four `implicit` `PreludeOverload` cells (owner
ruling, N5b); N8's consumers and service integration, with N6's optional
logical-assignment golden, and the optional constructor control with a
recovered nullable-only assignment (review round 1); the optional expando
refusal control from N7a's review (gate (b)), for N9; the presentation follow-up
(`predicateKeyPropertyUnknownKey`) and the switch-over-evolving deferral,
both before N9; the documented depth-2000 early tail; C-N1's costs and
corpus limits, now including constructor and static-block inference on the
corpus; part V, not started. N7 is complete; capability F is not.

## N8a: semantic consumer proof

Status (2026-10-26): public-query proof complete, uncommitted, on the N7b
working tree at HEAD `1d20353`. Added `tests/flow_consumers.rs`, extracted
the construction adapter shared with `tests/constructs.rs` into
`tests/support/constructs.rs`, and updated the three current flow documents. The initial single-file test was
**green**: no production defect, source change or RED is claimed. N8b has
not started; capability F remains incomplete.

### Public-query contract and oracle mapping

The new file has two tests, each using every one of
`support::flow_families::PROFILES`' eleven configurations and reading that
profile's existing `expected-<profile>.json` directly. It introduces no
fixture, capture or production compiler dependency. Review factored the
existing construction vocabulary mapping into one test-support module for
the two current callers.

- `Project::references` selects `drawCircle` at the golden's `at` position
  in `cases/consumers.ts`. It requires a selected answer, member baseline,
  complete outcome and coverage status, no gaps, default filters and empty
  unsearched members (both count and selectors). Each golden group's
  origins are normalized from `{kind, location}` to its exact location;
  product declarations and occurrences are normalized to their locations.
  The full ordered arrays are equal, retaining group boundaries and all
  occurrences. Each profile has one group, one origin and four occurrences:
  declaration, `instanceof`, predicate and discriminant uses. Extra groups,
  origins or occurrences fail just as missing ones do.
- `Project::constructs` selects `ConsumerOptions` at its golden position
  using `ConstructsRequest::new` with default filters. It compares the target
  summary, ordered alternative summaries, and the complete ordered sites:
  exact spans, contextual summaries, constructed alternative indices and
  summaries, and every lacks key, optionality and presence. Its test-support
  vocabulary mapping is shared with `tests/constructs.rs` (string keys bare,
  private/symbol keys tagged, `a0` mapped to oracle index 0). The expected
  inventory examines every golden `examinedByDefault` literal without a
  source-file filter, checks that its context is not error-typed, and admits
  only nonempty constructed alternatives whose literal is not error-typed.
  The unrelated empty object is examined but not a construction. The three
  sites are the narrowed callee, `instanceof` receiver and predicate
  receiver. Outcome and coverage are complete with no gaps, the universe is
  `target_keys`, and literal/examined/site counts come from the full golden
  inventory: 13/4/3 in each profile.

Both rows require empty golden `demandFailures`; query errors or unselected
answers fail. The construction golden's `codes` field aggregates project
diagnostics, including implicit's `[2345, 2345]` from `cases/evolving.ts`; it
is not a site-local failure result. The test documents why it asserts the
examined literals' `contextError` and sites' `literalError` flags rather
than requiring an empty aggregate `codes` array. There is no recovery-to-success exception in this test.
`src/project/mod.rs::references` and `::constructs` route to
`semantic/mod.rs`, whose two workers each create and initialize an evaluator
before `reference_search::search` or `constructs::search`. The test uses
those operations; it never calls lexical `find_references` or substitutes
`type_of` reads. Request-local state and native matching remain unchanged.

The authoritative compiler evidence is the existing
`tools/type-flow-families-oracle.test.mjs`: it compares the member hook's
origins and demands to `memberOracle`, freezes the member groups and
construction literal facts, and requires all three narrowed member uses
and narrowed-call literals in its floors. Its current verification is N7b's
`vrun-a5cbc618-b95c-4129-a78d-e7d5391f5e4e` (44/44, zero skips), reused here.

### Validation receipts and checked bytes

All N8a receipts are under `.cc/temp/n8a/receipts/`.

| Run | Exact scope | Terminal result |
| --- | --- | --- |
| `vrun-0f57fd8b-a763-47d0-a74e-65e8f885958a` | `cctl validate run test --queue-if-busy --require-match -- tests/flow_consumers.rs` | passed, 1 file matched, zero skips; green baseline before any production change |
| `vrun-365d63c4-de06-403c-9676-0d94e62cc576` | `cctl validate run test --queue-if-busy --require-match -- tests/flow_consumers.rs tests/member_references.rs tests/constructs.rs tests/type_flow_predicates.rs` | passed, 4 files matched, zero skips |

`baseline.output.txt` and `batch.output.txt` preserve terminal output;
`baseline.status.json` and `batch.status.json` preserve the durable results.
`baseline-tests.sha256`, `batch-tests-start.sha256` and
`batch-tests-end.sha256` are identical, proving both runs checked the same
four test files. `oracle-inputs-start.sha256` and
`oracle-inputs-end.sha256` match every one of the 112 entries in N7b's
`inputs-verify-end.sha256`: fixtures, all 44 goldens, oracle tools and hooks
are byte-unchanged. `oracle-reuse.txt` records the reused run, and
`golden-inventory.txt` records each profile's counts and empty demand failures.
`workspace-start.sha256` and `workspace-end.sha256` also match all 5,795
pre-existing files inventoried across `src/`, `tests/`, `fixtures/`, `tools/`,
`plugins/`, Cargo files and the distribution surfaces: all earlier work is
preserved in that initial candidate. Review later changed only the test
adapter in `tests/constructs.rs` among those pre-existing files; the
review-only diff and post-review manifest record that exception. The new
test and shared adapter are separately bound by the review test hashes.

No additional owner regressions were needed because production did not
change. No full Rust suite, new oracle verification, manual lint or manual
format check is claimed in N8a. The workflow's round-one format/lint checks
and blocking Fable xhigh review passed, verified from the context audit
(saved through `.cc/temp/n8a/review1/audit.json`). The revised
candidate also passed round-two review and engine checks, recorded below;
the final inclusion note changes documentation only.

### Design review and dispositions

Ousterhout assessment assumes `ENVELOPE.md`'s single-author local tool and
request-local native checker. The tests exercise complete public operations
and hide only the product-to-oracle vocabulary mismatch. Round-one advice
identified two callers of the same construction mapping; it now lives once
in `tests/support/constructs.rs`, directly included only by those callers.
The extraction is mechanical and keeps the existing golden assertions; no
new production behavior or manufactured RED is involved. No production
abstraction or broad test harness refactor is warranted. Exact ordered equality keeps the test's
contract visible and rejects extra answers without separate exclusion lists.

| Point | Disposition |
| --- | --- |
| Reuse existing compiler evidence or recapture | Reused: all 112 inputs match the verified N7b snapshot before and after both tests; no capture or fixture edit. |
| Green initial test or manufacture a behavior change | Recorded as green integration coverage; production remains byte-identical. |
| Brief says all nine consumer expression reads are already tested | Corrected in the plan and handoff: the live `CONSUMERS` table in `type_flow_predicates.rs` has six `Exact` rows and three `Elsewhere { task: "N8" }` rows (`receiverViaDiscriminant`, `drawViaDiscriminant`, `calleeNarrowed`). N8a proves their consumer operations; separate direct type-read assertions are explicitly deferred to a later proof pass, per this charter's semantic-consumer mission and the brief's instruction not to add more type-read assertions. No existing assertion or policy is weakened. |
| Fable xhigh adversarial review | Passed round 1 with five optional items and no blocking findings; dispositions follow below. |

### Review round 1: Fable xhigh

The blocking review passed with five optional items and no blocking finding.
The context audit also records initial-candidate format and lint as passed.
These results precede the optional test refinements below; their subsequent
engine checks passed in round 2, recorded below.

Advisory IDs share the prefix
`run-62578459-e259-4cee-bdf6-18e6c6ec1467.semantic-consumers:round:1:reviewer-1:`.

| Advisory | Disposition |
| --- | --- |
| `1`: three deferred type reads | **Deferred.** Keep `receiverViaDiscriminant`, `drawViaDiscriminant` and `calleeNarrowed` unchanged in this consumer-only increment, as the brief expressly excludes adding type-read assertions. A later proof pass should flip them to `Exact` against their eleven existing goldens, or relabel the task owner if it defers them again. Their operations are already proved directly here; no new compiler capture is needed for that later migration. |
| `2`: duplicated construction adapter | **Addressed.** Moved the exact span and site mapping into `tests/support/constructs.rs`, directly included by both `tests/constructs.rs` and `tests/flow_consumers.rs`. Both use the same strict `strip_prefix('a')` conversion. The adapter preserves site/alternative/lacks order and does not filter or deduplicate. Existing public-query goldens verify this mechanical extraction; no production change or RED is claimed. |
| `3`: missing transitive oracle imports | **Addressed.** Added supplemental manifests for all eight repository-local module imports recursively reachable from the oracle test, including `semantic-oracle.mjs`. The expanded inventory has 118 files. Every imported module matches the original N8a workspace snapshot; the six additions also equal HEAD. Original N7b receipts are retained unchanged, and the supplement does not pretend those six files were in its historical 112-entry capture. Future input receipts should use the expanded inventory, refreshed when imports change. |
| `4`: aggregated construction diagnostic codes | **Addressed.** Added a comment at the golden inventory explaining that `codes` aggregates diagnostics across searched files (implicit's TS2345 entries are from `evolving.ts`). The consumer contract uses demand failures and per-literal recovery flags; it does not assert that unrelated project diagnostics vanish. The aggregate field is deliberately not compared to a product field that does not exist. |
| `5`: member filters and unsearched members | **Addressed.** Added exact comparisons with `ReferenceFilters::default()` and `UnsearchedMembers::default()` in every profile. The latter pins both count zero and an empty selector list. |

### Review-refinement validation

All runs used `cctl validate run test --queue-if-busy --require-match --`
followed by the exact paths below, serially. All commands reached terminal
completion. Receipts remain under `.cc/temp/n8a/receipts/`.

| Run | Exact paths | Result |
| --- | --- | --- |
| `vrun-1998e469-080f-4a94-affc-d3d513750a47` | `tests/flow_consumers.rs` | passed, 1 file, zero skips; new assertions and shared adapter |
| `vrun-f6ccb0c7-c4c9-4c87-a074-7ed197f79c18` | `tests/flow_consumers.rs tests/member_references.rs tests/constructs.rs tests/type_flow_predicates.rs` | compilation failed: the extraction removed `ConstructsResult` from imports, but the existing `selected` helper still returns it; setup error, not behavior RED |
| `vrun-878b1055-2600-4804-b1aa-99dc3ace0fc6` | `tests/constructs.rs` | passed, 1 file, zero skips after restoring that import |
| `vrun-2e89bbc5-4ef1-4b1c-a19d-44e2f0a2ca02` | `tests/flow_consumers.rs tests/member_references.rs tests/constructs.rs tests/type_flow_predicates.rs` | passed, 4 files, zero skips on the final test bytes |

`review-single`, `review-batch-failed`, `review-constructs` and `review-batch`
output/status files preserve each terminal result. `review-tests-start.sha256`
binds the first two runs; `review-tests-corrected.sha256` and
`review-tests-end.sha256` are identical and bind the corrected import plus
both callers, the shared adapter and the two regression files.
`oracle-imports-review-{start,end}.sha256` binds the eight-module closure;
`oracle-inputs-expanded-review-{start,end}.sha256` binds the 118-file
inventory. Both pairs are identical. `oracle-imports-review.txt` states the
provenance and limits: this covers repository modules, not Node builtins or
a new verification of the pinned external compiler packages.

`workspace-review-end.sha256` confirms that the only pre-existing inventoried
file changed since N8a began is `tests/constructs.rs`, for the shared-adapter
extraction. `review-constructs.rs.diff` preserves that review-only change;
the initial N0–N7 test migrations are kept. `review-invariant-checks.txt`
records the final semantic-query, failure/identity, complete-result and
unchanged-production checks. No full Rust suite or oracle recapture was
needed for these test-only refinements.

### Review round 2: shared-adapter inclusion note

Fable xhigh review and engine format/lint passed again, verified in the
context audit saved through `.cc/temp/n8a/review2/audit.json`. One optional
item was returned:

- `run-62578459-e259-4cee-bdf6-18e6c6ec1467.semantic-consumers:round:2:reviewer-1:1`
  — **Addressed.** The module doc comment in `tests/support/constructs.rs`
  now states that only `constructs.rs` and `flow_consumers.rs` include it
  via `#[path]`, and that it should stay out of `support/mod.rs` so other
  test crates do not compile it.

No behavior test was added or rerun for this documentation-only revision.
The exact two added doc-comment lines are the only difference from the
shared adapter exercised by `vrun-878b1055-2600-4804-b1aa-99dc3ace0fc6` and
`vrun-2e89bbc5-4ef1-4b1c-a19d-44e2f0a2ca02`; executable code and both callers
are unchanged. `review2-comment-only.txt` and
`n8a-files-review2-final.sha256` under the receipts directory record this
check and the current hashes. Production, fixtures, oracle inputs and
remaining deferrals are unchanged. No new validation run is claimed.

### Invariant checks and handoff

`invariant-checks.txt` records concrete checks of the new file and the
unchanged-file manifests: only public semantic operations are used; no
lexical fallback, lossy identity conversion, error-discarding `.ok()`,
`unwrap_or` fallback, golden write or partial-result acceptance was added.
Both initial validations reached terminal success serially; the review
refinement runs and the corrected compilation error are recorded above. No detached command,
commit, merge, publication or next-workflow launch occurred.

N8b remains unstarted and is the next separate workflow. Also still open:
the presentation reduction and evolving-switch dispositions before N9;
the depth-2000 tail evidence/disposition; N9's failure vocabulary and agent
distribution updates; C-N1 including identifier-operation-target and
constructor/static inference cost; Part V; and final gates. The existing
prelude-overload and circular-recovery policy rulings remain unchanged.
N6's optional nested logical-assignment golden and N7b's optional
nullable-only constructor recovery golden remain deferred to a later
proof/corpus pass; the optional N7a expando refusal control remains for N9.
No optional item is partially implemented here.


## N8b — CLI/service delivery and freshness (2026-10-26)

Implementation proof is complete and uncommitted at HEAD `1d203535`.
The initial candidate passed the workflow's round-one engine format/lint
and blocking Fable xhigh review. All three optional items are addressed
below, with successful refinement checks. N8a's two accepted reviews remain
its own evidence. This increment changes tests, new compiler fixture assets and
current flow documents only. Both Rust baselines were green, so no RED or
production repair is claimed.

### Exact compiler inputs and provenance

`fixtures/types/flow-cli/` holds two complete source assets, two unrelated
external-module assets, strict/loose configuration assets and `expected.json`.
Both Node and Rust assemble the same files in disposable roots:

| Temporary input | Shared asset |
| --- | --- |
| `tsconfig.json` | `flow-cli/tsconfig.json` or `flow-cli/loose.json` |
| `globals.d.ts` | unchanged `native-operators/globals.d.ts` |
| `cases.ts` initially | `flow-cli/guarded.ts` |
| `cases.ts` after removing the guard | `flow-cli/unguarded.ts` |
| `unrelated.ts` initially | `flow-cli/unrelated-before.ts` |
| `unrelated.ts` after its separate edit | `flow-cli/unrelated-after.ts` |

The guarded source exports one function with parameter `value: string |
number` and a marked return under `typeof value === "string"`. The edited
asset blanks only the guard, retaining the block and every position; both
tests assert that transformation. The read is `cases.ts:3:25–3:30`.
`tools/type-flow-cli-oracle.test.mjs` uses fresh `typeOracle` requests for
all three assembled states in both profiles, asserting compiler 7.0.2,
expression kind, exact location, non-error type and no diagnostics. The
answers are `string`, `string | number`, and `string | number`. Its
single-file registered run passed 2/2, zero skips, before Rust used that
record. Temporary projects are removed in `finally`. This small proof does
not expand or recapture the flow-families goldens.

Existing flow-family evidence is reused only after checking all 118 entries
in `.cc/temp/n8a/receipts/oracle-inputs-expanded-review-end.sha256`, before
and after this work. They are byte-identical, so N7b's
`vrun-a5cbc618-b95c-4129-a78d-e7d5391f5e4e` (44/44, zero skips) remains the
compiler proof for the existing goldens, including JSX and the three
consumer rows. It does not prove the new lifecycle sources.
`consumer-goldens.json` under the N8b receipts records the three exact rows
inspected in all eleven main profiles; the Rust adapter reads each profile's
own golden, rather than repeating prose expectations.

### Product proof and ownership

`tests/flow_cli.rs` is Unix-gated and uses `support::service::Service::both`
for every result. The existing helper compares status, stdout and stderr
bytes between the live service and direct process. The new test then
independently asserts exit 0, found/no issues, expression target, exact read
range, summary and full text rendering. JSON and text successes both have
empty stderr.

Each strict/loose lifecycle uses one service and private runtime throughout:
initial and unchanged repeat serve generation 1; writing the disposable
unguarded asset publishes generation 2; changing only the included unrelated
module (different content and length) publishes generation 3 without changing
the answer; another unchanged repeat stays at 3. Generation is read from
live service status after each format, never from a type result. There are
no sleeps or explicit stops/restarts in the test. `Service::drop` cleans up.

The separate refusal test copies the unchanged strict JSX config, globals
and `cases.tsx`. It queries the golden `jsxIndependent` read before and
after `jsxNarrowed`. The independent result is the pinned `string` with
exit 0. Native's `Element` for `jsxNarrowed` remains outside the product
profile: the test expects exit 1 and the complete JSON error object with
`UnsupportedSemantic`, `jsx_typing_required`, the established message,
absolute path and position at `<div />` (the dependency, not the selected
read). JSON errors have empty stderr; the exact text diagnostic is on
stderr with empty stdout. Every request and following healthy read stays
at generation 1.

`tests/type_flow_predicates.rs` changes only the three N8 `Elsewhere` rows
to `Exact`, their inventory comment, and removal of the now-unused import.
`receiverViaDiscriminant`, `drawViaDiscriminant` and `calleeNarrowed` are now
queried through `Project::type_of` in all eleven profiles. No N8 deferral
remains there; all nine consumer rows use `Exact`. The presentation-owned
`Unreduced` row remains deliberately unchanged.

Production, CLI vocabulary and distribution surfaces are byte-unchanged.
No new semantic owner, service architecture, flag, exit or failure contract
was added. Earlier N0–N8a changes are preserved.

### Serial validation and checked bytes

All receipts are under `.cc/temp/n8b/receipts/`. Each run reached terminal
success before the next validation began.

| Run ID | Exact registered scope | Terminal result |
| --- | --- | --- |
| `vrun-7fa025ca-f1d5-440d-ac5c-5642bc18b09e` | `harness-test -- tools/type-flow-cli-oracle.test.mjs` | passed; 1 file; 2 total/executed/passed; 0 skipped |
| `vrun-a8c8e37e-c1af-4d9c-8f33-2f8bb9643eed` | `test -- tests/type_flow_predicates.rs` | passed; 1 file; 0 skipped; green baseline |
| `vrun-884a793f-8289-4e6e-b9ca-01715e7f1eb9` | `test -- tests/flow_cli.rs` | passed; 1 file; 0 skipped; green baseline |
| `vrun-7232affd-2832-4476-a00b-4c63f235744c` | `test -- tests/flow_cli.rs tests/flow_consumers.rs tests/type_flow_predicates.rs tests/type_cli.rs tests/project_service.rs tests/reference_session.rs` | passed; 6 files; 0 skipped |

The implementation turn invoked every command through `cctl validate run`
with `--queue-if-busy` and `--require-match`. The original terminal receipts
do not independently record those invocation flags or wall-clock stamps;
this evidence limitation is retained, not retrospectively filled in. The
durable results confirm requested/effective scope `changed`, the stated
matched-file counts and zero skips. The review follow-up below records
complete commands and UTC start/finish stamps for its new runs. `oracle`, `predicates`, `cli` and `batch` each have an
`.output.txt` terminal transcript and `.status.json` durable result. The
`*-start.sha256`/`*-end.sha256` pairs match for the new oracle, reused oracle
inputs, single-file checks and batch. The new oracle manifest includes its
transitive repository import closure: `type-oracle`, `semantic-oracle`,
`navigation-oracle`, `type-oracle-compiler`, `type-oracle-filesystem`,
`vendor-typescript-libs` and `corpus-selection`, plus its own test, fixture
assets and reused globals. The batch manifest includes all test-support
Rust files. Workspace manifests and `invariants.txt` bind preservation of
previous work and the final source checks. No full Rust suite, changed-scope
harness, manual format or manual lint run is claimed; this workflow's engine
gates passed for the initial candidate (review audit below).

### Ousterhout review and dispositions

Assumed envelope: one author's local CLI, separate per-worktree services,
files edited between requests, request-local checker and existing service
cleanup. No persistent checker state or new production mechanism is needed.
The existing service helper hides transport/comparison/cleanup; the local
`found` helper hides the repeated delivery assertions while keeping each
state transition visible in the test. Sharing complete source/config assets
avoids two independently maintained versions of the compiler question.
A new generic lifecycle framework would add interface complexity for one
sequence and is unwarranted here.

| Decision or review item | Disposition |
| --- | --- |
| New lifecycle expectations | Establish them first with the small fresh-request compiler test; do not borrow an unrelated golden. |
| Existing consumer/JSX expectations | Reuse N7b only with the unchanged expanded 118-file manifest. |
| Initial product tests pass | Record integration coverage; no artificial RED and no production change. |
| Service generation evidence | Observe live status in one service after each result; never infer freshness from output alone. |
| Ousterhout design review | Complete for this test-only increment; no production abstraction/refactor warranted. |
| Fable xhigh adversarial review | Passed round 1 with no blocking findings; all three optional items addressed below. |
| Engine format/lint | Passed round 1, verified in the audit; no duplicate manual run. |

### Handoff and remaining gates

The N8a semantic-consumer proof plus N8b's delivery/freshness and final
consumer-read assertions complete N8's implementation proof. Round-one
review and engine checks passed; the reviewed follow-up is recorded below.
`flow-plan.md`
contains the next bounded presentation-reduction workflow plan; none is
launched here. Presentation reduction and evolving-switch disposition before
N9, depth-2000 tail evidence/disposition, N9 failure-vocabulary retirement and
agent-distribution updates, C-N1 (including identifier-operation-target and
constructor/static inference costs), Part V and final gates remain open.
N6 nested logical-assignment, N7b nullable-only constructor recovery and N7a
expando refusal controls remain explicitly deferred to their owning proof
follow-ups. Per the charter's non-goals, N8b does not implement those tasks.
Nothing is committed, merged or published.


### N8b review round 1 — optional refinements

The context audit saved through `.cc/temp/n8b/review1/audit.json` confirms
round-one `format` and `lint` passed and blocking Fable xhigh reviewer-1
returned `pass`, with no findings and three advisories. These statuses
belong to candidate 1; no second review or engine-check result is claimed
for the refinement until the engine records it.

- `run-52567673-57a1-470a-9707-59f6bfa7d568.service-refresh:round:1:reviewer-1:1`
  — **addressed**. New `review-cli.output.txt` and `review-batch.output.txt`
  receipts contain the exact invocation, working directory, UTC start and
  finish timestamps, terminal output and exit code. The local receipt runner
  `.cc/temp/n8b/review1/validate.py` invokes only registered `cctl` checks
  and brackets each with input manifests. Original receipts are retained;
  their missing command/stamp fields have not been reconstructed as if
  recorded at execution time. This is the recording pattern for subsequent
  checks.
- `run-52567673-57a1-470a-9707-59f6bfa7d568.service-refresh:round:1:reviewer-1:2`
  — **addressed**. The JSX target end column now adds `"value".len() as u64`
  instead of the literal `5`, consistent with the lifecycle test. This is a
  mechanical test cleanup; assertions and production behavior are unchanged,
  so no RED is claimed.
- `run-52567673-57a1-470a-9707-59f6bfa7d568.service-refresh:round:1:reviewer-1:3`
  — **addressed**. `predicates-inputs-expanded.sha256` is a self-contained
  122-entry input record for the original predicates run: the original test,
  its flow-family adapter, support module and service helper, plus the full
  unchanged 118-entry oracle-input inventory (including all eleven main
  goldens, configurations and source assets). The added hashes come from
  the original workspace/oracle manifests and were verified against current
  bytes. `predicates-inputs-expanded-provenance.txt` explicitly identifies
  this as a post-review expansion, not a new run or contemporaneous capture.
  The original `predicates-end.sha256` is preserved.

Follow-up validation was serial and terminal, with zero skips:

| Run | Exact registered scope | Result |
| --- | --- | --- |
| `vrun-50e82781-e8d1-4679-aef8-61739a084d8c` | `test -- tests/flow_cli.rs` | passed, 1 file, 0 skipped |
| `vrun-2245de43-8b13-4f63-9e1e-0824d0830e49` | `test -- tests/flow_cli.rs tests/flow_consumers.rs tests/type_flow_predicates.rs tests/type_cli.rs tests/project_service.rs tests/reference_session.rs` | passed, 6 files, 0 skipped |

Both used `--queue-if-busy --require-match`, now recorded verbatim with UTC
stamps. `review-cli-{start,end}.sha256` and
`review-batch-{start,end}.sha256` are matching whole-workspace input pairs.
Their `.status.json` files preserve durable results. Documentation was
updated after these runs; executable inputs remained unchanged.
`review-final.sha256` and `review-invariants.txt` record the final checked
bytes and confirm the only test edit is the derived length, with production,
existing goldens, new oracle inputs and earlier work preserved. No optional
item remains partly implemented; no further workflow was launched.

## P0: display reduction and consumed-global compiler proof (2026-10-26)

Round-two blocking Opus 5.5 xhigh review and engine format/lint passed.
Its optional documentation refinements are recorded at the end of this P0
section. This is test-only
proof and design, not the production fix. The current contract and small P1
plan are in [type-presentation-reduction.md](type-presentation-reduction.md) and
[flow-plan.md](flow-plan.md#next-small-workflows-after-n8b-acceptance-presentation-reduction).
The original N3 evidence archive is byte-identical to this workflow's entry.
N8b's accepted state is unchanged; `.cc/temp/n8b-owner-audit.json` records that
its second round was engine checks only, not a second Fable review.

### Conclusions and observation boundary

All seven N3 object-intersection rows have fresh normal/reduction-disabled
results under strict and loose; the sole predicate row is freshly checked in
all eleven existing profiles without editing or recapturing the family corpus.
Normal display is `never` for `predicateKeyPropertyUnknownKey`, while its
existing Rust `Expect::Unreduced` remains untouched for P1. The four existing
primitive/constrained rows retain their compiler text but normal serialization
consumes failed apparent globals. String/Number were resolved during checker
initialization, whereas BigInt's silent resolver is first called during
serialization. The same operation with compatible supplied globals succeeds;
wrong arity/kind declarations still take the failed resolver branch. The
satisfies control prints `1` plus TS1360, but only supplied globals permit
admission: missing/wrong-kind Number is consumed by diagnostic elaboration
before display. The original broader found claim was incorrect and is
superseded by the Opus-review correction below. The NoInfer control
prints `NoInfer<never>` versus `NoInfer<{ kind: "a"; } & { kind: "b"; }>`.

Native `getGlobalType` returns `emptyObjectType` on these failed lookups. The
actual fallback event and the later `getApparentType` consumption establish
recovery provenance; neither a diagnostic code nor root `errorType=false`
establishes product admission. The existing global/recovery owner requires
InvalidSemantic/ErrorType for consumed missing or malformed wrappers. A later
independent `MissingDisplay` annotation is still acquired after the String
consumer, so P1 must sequence the recovered reduction value through formatting
and retain both failures. This is the existing `docs/types-design.md` policy,
not a display exemption or a narrowing change.

`inspectPresentationReduction` is an opt-in, zero-demand overlay addition to
`tools/type-oracle.mjs`. It reads existing input/result fields and records
native operation entry/exit and the failed global-resolver branch. The existing
`beforeSummary` snapshot is copied after selected type acquisition and before
the single serialization; final observation follows serialization. No counters
are reset. The ordered suffix and acquisition indices distinguish stages.
The default hook and its existing diagnostic/acquisition observations are
compared exactly against the traced hook after removing only the new trace.
No existing hook fixture or consumer file required modification.

The predecessor candidate passed seven tests: 56 normal/disabled mode pairs
(112 recorded mode rows), 56 fresh normal public-API comparisons, plus three
ordinary/traced compatibility pairs. Every request has one replay checker and
single-threaded binding. This counts queries, not compiler process launches
(the helper's input capture and filesystem replay may create extra sessions).
Its two explicit affected existing oracle files passed 11 tests, zero skips.
Those receipts predate the initialized-global regression; the continuation
section below records final-byte proof.
There was no whole changed-scope harness, 44-profile recapture, raw Cargo or
full Rust run. Production and existing Rust tests are unchanged, so P0 has
no product RED/green claim. The observation addition itself had the intended
failing assertion before implementation.

### Predecessor receipts and exact provenance

Every command used the registered wrapper, serialized to terminal. Receipts
live under `.cc/temp/p0/receipts/`; each `<label>.json` contains the exact argv,
UTC start/end bracket, exit status, and before/after hashes. `<label>.out` is
the complete terminal response envelope, including `payload.data.result.output`.
No input/transitive-oracle-import hash changed during any listed check.
These are new receipts, separate from historical N3/N8b receipts. Status reads
are not used as chronology evidence.

| Run | Scope | UTC bracket | Result / terminal artifact |
| --- | --- | --- | --- |
| `vrun-29d8ec66-00a9-43c6-ab85-c9849eaa4b39` | focused file; intended observation RED | 2026-10-26T16:59:33.688978+00:00 → 2026-10-26T16:59:35.674019+00:00 | failed; `red-observation.out` |
| `vrun-688c1431-d34c-4d6c-ae20-1a5bc9ae4386` | focused file; observation GREEN | 2026-10-26T17:00:22.764241+00:00 → 2026-10-26T17:01:49.072447+00:00 | passed; `green-observation.out` |
| `vrun-0f94b490-c803-4e4f-8f9a-503d70a26fa9` | focused file; test decoder error, not product evidence | 2026-10-26T17:03:08.154791+00:00 → 2026-10-26T17:03:48.409076+00:00 | failed; `matrix-first.out` |
| `vrun-a67226ab-df21-496a-ab13-87fef7cbf1fa` | focused file; preliminary five-test matrix | 2026-10-26T17:04:37.252239+00:00 → 2026-10-26T17:05:40.971443+00:00 | passed; `matrix-second.out` |
| `vrun-78ab7abd-885b-4f17-be9b-7a74f723bc00` | focused file; compatibility and independent recovery added | 2026-10-26T17:08:43.451122+00:00 → 2026-10-26T17:11:10.964407+00:00 | passed; `matrix-candidate.out` |
| `vrun-3369f5c2-e0fb-40cd-9f33-29eaeb62b058` | native-algebra and diagnostic-cache oracle files | 2026-10-26T17:15:33.389497+00:00 → 2026-10-26T17:15:58.991090+00:00 | passed; `compatibility.out` |
| `vrun-c3c1683e-8387-434c-93d5-82a1c7cc02e4` | focused file; final seven-test candidate including NoInfer | 2026-10-26T17:18:20.004821+00:00 → 2026-10-26T17:19:31.607622+00:00 | passed; `focused-final.out` |

Exact commands (reused for continuation; global `--json` precedes the forwarded path delimiter):

```sh
cctl validate run --json harness-test --queue-if-busy --require-match -- tools/type-presentation-reduction-oracle.test.mjs
cctl validate run --json harness-test --queue-if-busy --require-match -- tools/type-native-algebra-oracle.test.mjs tools/type-native-diagnostic-cache-oracle.test.mjs
```

The earliest `red.out` is a CLI argument refusal (`--json` was initially placed
after `--`); no validation ran. `red-observation.out` is the real RED, failing
on the missing observation assertion with valid setup. `matrix-first.out`
records two test-decoder failures from using JavaScript rather than Go numeric
TypeFlags, corrected from pinned `checker/types.go`; its other three tests
passed. Neither is hidden or represented as a product failure. The final proof
supersedes those intermediate matrices.

* `native-pin.json`: exact source path, clean source status, HEAD/tag
  `2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, Node/Go versions and SHA-256 of
  the 7.0.2 native binary and API package metadata. Each oracle request also
  runs `pinnedGoSource`'s immutable-source checks. Source Go files are hashed
  before and after validation; the native source was never mutated.
* `input-provenance.json`: exact config options, selected request positions,
  source/configuration input SHA-256, the predecessor output matrix and
  hashes/paths for every raw observation. It includes the other unchanged
  program files captured for the eleven-profile projects, without querying
  their other rows.
* `observations/2026-10-26T17-18-20.696Z/`: the predecessor 112 mode records and three
  compatibility records, retaining full before/final observations, acquired
  error producers, replay metadata and effective options. Earlier timestamped
  directories are intermediate observations. The continuation manifest below
  names the current matrix.
* `boundary-before.json` and `boundary-after.json`: repository file SHA-256
  snapshots relative to workflow entry, preserving all prior uncommitted
  work. `invariants.json` records the concrete protected-surface and overlay
  isolation checks. `candidate.sha256.json` hashes the predecessor deliverable files.

### Design, review and remaining gates

Q4 presentation owns its complete display operation and invocation-local
completion sequence; `evaluation/structure.rs` retains reduction/cache
mechanics. The existing `evaluation/native_display.rs::diagnostic_type_node`
port owns the common native entry/origin rule, which P1 extracts for both
renderers without unifying their distinct budgets or output policies. Reduced precedence, real substitution-base visits, and origin
spelling within an existing visit are explicit. Graph structure keeps the
original semantic IDs/edges independently of labels. Existing bounds may avoid
unvisited children but cannot erase encountered invalidity; unsupported child
issues and whole failures retain their existing classification. The design
compares this with per-call-site reduction and rejects changing narrowing or
adding a general recovery filter. Source-only limits are stated separately
from runtime facts, notably the exact origin bypass and cache invariants.

The predecessor's first-round engine format/lint passed, then Fable xhigh
failed one finding, with two advisories. Review-fix work began and established
the initialized-Object RED before cancellation on 2026-10-26T17:52:21.658Z.
The owner cancelled only to replace the frozen reviewer with Opus 5.5 xhigh;
its work and historical Fable findings remain evidence. The replacement is
`run-67d62eb1-80b7-417e-b68d-e725c85b1b06`. No prior review is reused as
approval, and no Opus approval is claimed. See the dispositions below. The next accepted increment
is the small P1 plan, starting with `tests/type_intersections.rs` through
`Project::type_of`, with four known noLib expectation migrations and the
single eleven-profile predicate migration. P1 is neither implemented nor
launched here. N9, evolving-switch panic/product disposition, depth-2000 tail,
C-N1 including identifier/constructor costs, all Part V/final gates and optional
prior-family controls remain open with their recorded owners.


### P0 continuation: initialized-global observation and review dispositions

The verified artifact receipt `.cc/temp/p0-reviewer-switch-audit.json` points
at the complete predecessor audit (SHA-256
`9d95e7e3df0aa47cadfc162501f54b4631fd60ba0651197609087118ff98e8aa`).
Its cancelled state supersedes the earlier ready-for-review summary.
`review1-audit-expanded.json` preserves the first review's complete finding and
advisories. The user steering of 2026-10-26 makes Opus 5.5 xhigh the blocking
reviewer for this candidate and future increments; accepted earlier Fable
reviews are not rewritten.

1. **Blocking finding, initialized globals:** addressed by observing the exact
   Object/Function-family receiver in `getPropertyOfTypeEx`, with no added
   semantic call. The inherited RED assertion is retained. A member-bearing
   String and empty Number make `U & "ready"` consume Object during display;
   missing-versus-supplied Object distinguishes recovery from an ordinary
   lookup despite zero failed primitive apparent consumers. The design names
   the trace's remaining limits and verifies the object-row source argument:
   combined intersection lookup skips augmentation and distributed product
   constituents are object literals. The focused test additionally asserts no
   display augmentation for the seven rows in both profiles and modes.
2. **Repeated partial-child/cache visit:** assigned explicitly to P1, with a
   chosen outcome and a required `tests/type_presentation.rs` regression. Keep
   the native computed marker after interruption; a later clean hit may spell
   the unreduced type, but the first issue remains and the answer is Partial.
   Cover summary and graph visits and rollback. No production implementation
   belongs in this charter's proof-only increment.
3. **Receipt directory:** completed. The test resolves the receipt root from
   `import.meta.url`, creates it on first write, and uses a unique subdirectory.
   Module import no longer creates a timestamp directory relative to arbitrary
   `process.cwd()`. This is mechanical artifact-path wiring, verified by the
   registered run's anchored artifacts, not a separate semantic TDD change.

The extension observes initialized globals only at this property augmentation
consumer. Function-family receiver selection is verified against source;
separate runtime missing/supplied Function-family controls and unrelated plain
field reads are not claimed as covered. The bounded object-row source argument
is required alongside the absence assertions. No diagnostic/error-root filter
or admission exception was introduced.


Final-byte continuation checks (serialized; all inputs/transitive oracle
imports and pinned checker sources unchanged within each command):

| Run | Exact scope | UTC bracket | Terminal receipt |
| --- | --- | --- | --- |
| `vrun-e3e7016c-a2c4-49e1-961c-4c59d656d3b3` | focused single file; inherited RED, 7 pass / 1 assertion fail / 0 skips | 2026-10-26T17:49:29.717940+00:00 → 2026-10-26T17:50:45.549599+00:00 | `review1-red.out`, `review1-red.json` |
| `vrun-94c2f544-4717-4281-8139-2219c4681a73` | focused single file; 8/8 pass / 0 skips | 2026-10-26T17:56:01.083934+00:00 → 2026-10-26T17:58:42.018818+00:00 | `review1-green.out`, `review1-green.json` |
| `vrun-b2acbc04-0423-4001-8004-a1a4bd42348a` | native-algebra + diagnostic-cache; 11/11 pass / 0 skips | 2026-10-26T17:59:26.431985+00:00 → 2026-10-26T17:59:52.574144+00:00 | `review1-compatibility.out`, `review1-compatibility.json` |

`red-reuse-verification.json` verifies the inherited RED's recorded inputs
against the continuation's pre-edit bytes. The assertion failed because the
actual Object receiver was invisible, with valid compiler setup; it was never
removed or weakened. `review1-green.json` and `review1-compatibility.json`
record the same final oracle bytes. No full Rust run is claimed or needed for
this proof-only boundary. Engine format/lint and the blocking Opus review run
after candidate submission; those later verdicts are not claimed here.

`continuation-input-provenance.json` names the final 116 normal/disabled mode
records (58 fresh mode pairs with 58 separate public-API checks) and three
ordinary/traced compatibility records under
`observations/2026-10-26T17-57-25.624Z-t4RqfB/`. It stores exact input hashes,
effective compiler options, source positions, phase cutoffs and raw receipt
hashes. The Object controls show one `Object.length` consumer with
`emptyObject=true` for missing and `false` for supplied, and none with
NoTypeReduction. `continuation-native-pin.json` re-verifies the original native
pin and artifact hashes. Historical manifests remain unchanged.

`continuation-boundary-after.json` compares current bytes with P0 entry and
`continuation-before.json`; `continuation-invariants.json` records protected
surface hashes, native-source hashes, default-overlay isolation and terminal
check consistency. `continuation-candidate.sha256.json` hashes the reviewable
candidate. All N0–N8b work remains uncommitted. P1 is a plan only; the charter's
non-goals keep N9, evolving-switch/depth follow-ups, C-N1, Part V and final gates
open. No capability-F completion is claimed.


### First Opus review: corrected admission and existing display owner

The blocking Opus 5.5 xhigh review found two P0 defects after the continuation
candidate's engine format/lint passed. The verified full engine audit is
preserved by `opus1-audit.json` (follow its artifact receipt), with the extracted
round in `opus1-review.json`; earlier Fable reviews and the reviewer-switch history remain
unchanged. This revision addresses both findings and all three optional items.
Re-review is pending; the previous 8/8 and 11/11 receipts remain historical.

**Finding 1 — satisfies admission:** accepted. The existing receipts already
showed two Number apparent reads before display, at sequence 33 and 41 for
missing/wrong-kind globals (number-literal flags 2048, satisfies source span
367–385). `relater.go::elaborateError` tries construct then call suggestions,
each of which calls `getSignaturesOfType` → `getReducedApparentType(1)`.
The product's `evaluation/relations/elaboration.rs::elaborate_call_suggestion_completion`
uses `signatures_of_type`, and the global owner retains failed Number
provenance. Thus normal and disabled native output remains `1`, but the product
outcome is InvalidSemantic/ErrorType for `tsconfig.json` and `wrong.json`.
Only `supplied.json` is the clean unrelated-diagnostic control. No diagnostic
filter or display-only recovery exemption is introduced. The source fixture
and its identities remain unchanged.

The focused RED applies the new found invariant to the previous claim and
fails on exactly those two pre-display Number reads. The corrected test keeps
the invariant and replaces the false admission with explicit phase/site,
missing-versus-wrong-kind and supplied-global assertions in both display modes.
Every pair claimed found now checks both phases for failed String/Number/BigInt
apparent consumers, failed observed initialized-global augmentation, and
observed error-type acquisitions, plus display-stage
lazy-global resolver fallbacks. Initialization failure alone is not treated as
consumption. These checks cover the observed channels; the trace's remaining
source-only limits still apply.

**Finding 2 — diagnostic owner:** accepted. The design maps the existing
`native_display.rs::diagnostic_type_node` port, including reduction before
primitive/alias dispatch and its in-node origin handling. These are the same
native questions as Q4's entry/origin rule. P1 extracts one prepared display
view in that existing owner and routes both renderers through it. The complete
renderers retain their distinct flags, budgets, traversal and admission
policies, as `docs/types-design.md` requires. The diagnostic entry's existing
admitting `reduced_type` is a known continuation gap, explicitly deferred to a
native-diagnostic-display follow-up owned by that serializer and
`tests/type_diagnostic_display.rs`. The P1 extraction preserves its current
admission boundary; no unproven diagnostic fix is bundled into this proof.

**Optional advice dispositions:**

* Receipt capture is now opt-in via the checkout-anchored
  `.cc/temp/p0/capture-observations` marker. `.cc/temp/p0/check.py` enables it
  only with `P0_CAPTURE_OBSERVATIONS=1`, records that choice, and removes the
  marker in `finally` after the registered check terminates. Ordinary focused
  and full harness runs do not create persistent observation directories.
  This avoids relying on this clone's `.git/info/exclude` to keep default runs
  from generating large artifacts; no repository ignore rule was changed.
* All intended found pairs use the same before/display recovery assertions,
  including object rows, eleven predicate profiles and healthy controls.
* The unchanged native-algebra `intersectionProduct` is now traced under both
  strict and loose noLib profiles. Both modes display
  `(A | { gamma: boolean; }) & (B | { delta: bigint; })`; intended admission is
  found, checked by the same recovery assertions. This grounds P1's existing
  retained-origin expectation directly.

The production boundary remains unchanged. Diagnostic continuation, P1, N9,
evolving-switch/depth follow-ups, C-N1 and Part V/final gates remain open with
the named owners. P0 does not implement those charter non-goals.


Final checks for the first Opus-review revision:

| Run | Scope/result | UTC bracket | Terminal receipts |
| --- | --- | --- | --- |
| `vrun-03920fe0-f746-475b-abb2-1d16d69dbc32` | Focused single file: 7 pass, 1 intended assertion failure, zero skips | 2026-10-26T18:17:29.005410+00:00 → 2026-10-26T18:18:40.848117+00:00 | `opus1-red.json`, `opus1-red.out` |
| `vrun-3f455e28-1f7f-466d-bf58-af4240236b91` | Focused single file, capture opted in: 9/9, zero skips | 2026-10-26T18:19:39.460660+00:00 → 2026-10-26T18:21:33.092641+00:00 | `opus1-green.json`, `opus1-green.out` |
| `vrun-961c789f-619a-436a-8bdd-eddc1075ff2d` | Focused single file, default capture off: 9/9, zero skips | 2026-10-26T18:22:59.126910+00:00 → 2026-10-26T18:24:27.451355+00:00 | `opus1-default.json`, `opus1-default.out` |
| `vrun-9d9ce418-59b0-44c2-af59-77c5359ccdbf` | Native-algebra + diagnostic-cache: 11/11, zero skips | 2026-10-26T18:24:36.145916+00:00 → 2026-10-26T18:25:02.199360+00:00 | `opus1-compatibility.json`, `opus1-compatibility.out` |

All checks used registered `harness-test --queue-if-busy --require-match`
with explicit file paths, serialized to terminal. The exact argv and
before/after input/transitive-import hashes are in each JSON receipt; capture
mode is also recorded for the final checks. No oracle or fixture input changed
during a check. The original hook bytes are unchanged by this review revision;
the compatibility batch nevertheless re-verifies its existing consumers.
The RED is a correction to a false proof claim, not a failing product test.
Documentation and capture-path wiring are test-first-exempt; the explicit
capture/default runs verify both artifact modes on the final test bytes.

`opus1-input-provenance.json` names 120 mode rows (60 fresh normal/disabled
pairs with 60 separate normal public-API checks) and three default/traced
compatibility records, under
`observations/2026-10-26T18-19-41.726Z-k9LbI1/`. `opus1-native-pin.json`
re-verifies the immutable source and compiler artifact hashes;
`opus1-source-arguments.json` records hashed native and product source excerpts
for the elaboration cause and existing display owner.
`opus1-default-observations-verification.json` confirms no observation file or
directory was added/modified by the default run and that the capture marker
was removed. `opus1-boundary-after.json`, `opus1-invariants.json` and
`opus1-candidate.sha256.json` record the preserved proof boundary and final
candidate. All older receipts remain historical and unmodified.

The first Opus round's format/lint passed; the revised candidate's engine
checks and Opus re-review still follow submission. All three work tasks are
ready for review, with no detached check or production change. The diagnostic
continuation deferral has an explicit owner and reproduction obligation; the
other original P0 non-goals remain open.


### Round-two Opus pass and optional advice

`opus2-audit.json` points to the verified complete engine audit;
`opus2-review.json` preserves both rounds. Round 2 passed engine format/lint
and blocking Opus 5.5 xhigh review, with zero findings and three advisories.
This approval applies to the reviewed P0 proof/design candidate. The following
subsequent refinements change documentation only; no fresh compiler or Rust
validation is claimed for them.

* `run-67d62eb1-80b7-417e-b68d-e725c85b1b06.presentation-proof:round:2:reviewer-1:1`
  — **addressed** by narrowing the claim to the String/Number/BigInt apparent
  families actually decoded by `assertFound`. Boolean/Symbol coverage is not
  claimed, and legitimate NonPrimitive/Unknown empty-object results are not
  classified as failed primitive globals. `opus2-decoder-scope.json` records
  reverified hashes for all final observation artifacts and confirms their
  fallback apparent reads belong only to the three decoded families. No
  current matrix outcome or test assertion changes.
* `run-67d62eb1-80b7-417e-b68d-e725c85b1b06.presentation-proof:round:2:reviewer-1:2`
  — **addressed** in the P1 contract: the non-composite origin re-entry at
  `diagnostic_type_node` is now an explicit preservation caveat. P1 must audit
  origin producers, establish the unreachable-branch invariant or reproduce
  a reachable case, and confirm the shared preparation with
  `tests/type_diagnostic_display.rs` and the native-diagnostic-display oracle.
  These gates were already in P1; the specific edge is now named. Its production
  validation remains P1 work under the charter's proof-only boundary, not a
  new claim that P0 proved the branch unreachable.
* `run-67d62eb1-80b7-417e-b68d-e725c85b1b06.presentation-proof:round:2:reviewer-1:3`
  — **addressed** by specifying `pub(in crate::project::semantic)` for the
  shared preparation operation and its required view/accessors. It is internal
  to the semantic subsystem, not private to the evaluation module; Q4's sibling
  presentation module must be able to call it. No external API is added.

`opus2-advice-boundary.json` verifies these edits are limited to the four current
design/evidence documents and that all recorded final test inputs still match.
`opus2-advice-candidate.sha256.json` records the amended document hashes. No
test-first loop is needed for these wording/plan changes; `git diff --check`
passes. Prior 9/9 capture, 9/9 ordinary and 11/11 compatibility receipts remain
applicable to the unchanged proof code. P1, diagnostic continuation repair,
N9 and all other recorded non-goals remain open; nothing is committed.

## P1a: native display preparation

P1a is a behavior-preserving extraction on HEAD `1d20353` plus the unchanged
N0–N8b/P0 work. The operating envelope is still the local, single-author,
request-local checker in `ENVELOPE.md`; no persistence, concurrency or general
rendering framework was added. Q4/Q5 still have their previous behavior.
The delivery split in `flow-plan.md` governs over the older combined P1 list.

### Implemented owner and production path

`evaluation/native_display.rs::type_display_view_completion(ty, reduce,
consumer) -> NativeResult<TypeDisplayView>` names native `typeToTypeNode`.
The operation, view and `node()`, `metadata()` and `body()` accessors are
`pub(in crate::project::semantic)`; model visibility is unchanged. The operation
gets the optional reduction from `structure.rs::reduced_type_completion`, then
reads metadata once to prepare actual node identity and structural body identity.
It never evaluates/reduces the origin. The diagnostic serializer now uses this
operation, not an unused helper awaiting Q4. It immediately admits the result,
then uses actual node metadata for primitive/alias selection and the body for
structural spelling. The original native flags, InTypeAlias clearing, alias
argument order, approximate length, sticky truncation, enclosing/lexical scopes,
printer bytes and source-free cache boundaries remain in the diagnostic owner.
The structure owner, caches and recovery composition were not edited in P1a.

A concrete final-query caller is `Project::type_of` on an `inspectOrigin` call.
Its selected declaration's checking prelude checks the explicit type argument;
`evaluation/type_checks/indexes.rs::check_index_constraint_for_property_completion`
(on incompatible `value` versus the number index signature) calls
`check_diagnostic_type_display_completion(value)` →
`diagnostic_type_display_completion` → `raw_diagnostic_type_display_completion`
→ `diagnostic_type_node` → the extracted preparation. Index structural spelling
then calls `diagnostic_type_node(index.target)`. Reference type arguments and
substitution bases likewise still enter as actual children. The new recovery
control proves this path matters to a final Project outcome: a hidden unresolved
child fails at its exact source location despite the selected call's native
result being healthy `number`.

The design alternative was to retain per-renderer reduction/origin decisions
or add a caller-managed “already reduced” protocol. The implemented prepared
view keeps actual-node and structural-body identities together and hides the
shared ordering in its existing owner. Renderer-specific budgets and admission
remain separate. P1b can consume the same typed completion without reproducing
the optional reduction/origin rule; P1a does not impose diagnostic early admission
on that future caller. No performance claim is made for this extraction.

### Complete origin trace and preservation limit

Pinned Go source is `2bd066d87f5bafd315be9f40889d0a60b9e58e0b` (TypeScript 7.0.2).
`nodebuilderimpl.go::typeToTypeNode` reduces at 3198, replaces a union by its
origin at 3409 inside the current node, dispatches composites at 3412, and
handles Index as keyof with a **new target visit** at 3445. Its substitution
base is also a new visit at 3479. Product producer searches covered the union
factories and all explicit origin arguments, not just metadata readers:

- `model.rs::union_with_reductions` (`getUnionTypeWorker` / `addNamedUnions`)
  creates a denormalized Union origin with `new_union_origin` when named unions
  plus remaining types cover the flattened set. It can return an already
  established named union. `filtered_type_with_origin` (`filterType`) retains
  unchanged identity, reuses a single surviving origin member, rebuilds a Union
  origin when its independently filtered membership aligns, or discards origin.
- `evaluation/intersections.rs::intersection_type_ex_completion`
  (`getIntersectionTypeEx`) creates the unreduced Intersection origin for a
  distributed product when the constituent-count condition applies.
- `evaluation/keyof.rs::literal_type_from_properties_completion`
  (`getLiteralTypeFromProperties`) creates `new_index_type(target, NONE)` before
  property/index inventories when includeOrigin permits a class/interface/
  reference, **or** when the target is aliased. `union_type_ex_completion` passes
  this Index through normalization. `model/keyof.rs::new_index_type` always
  creates a fresh symbol-free Index; it does not inspect the target.
- `model.rs::union_sorted_ex` (`getUnionKey`) accepts exactly Union,
  Intersection and Index origins. Index identity includes both origin identity
  and the current alternatives; equal key sets cannot absorb each other's
  targets. Only the Union node exposes `summary_origin` in metadata, but its
  origin can be any of these three kinds. Native `checker.go` 17421, 25116 and
  26588 establish the corresponding key, fresh Index and producer rules.

The old non-composite re-entry was therefore reachable. For this admitted
Index-origin path, its extra entry had no additional effect: Index's reduction
is a clean identity, with no reduction-cache installation or property walk;
its metadata is empty (the intrinsic-alias side table only creates fresh Any
identities); primitive and alias branches do not apply. InTypeAlias has already
been cleared. The entry adds no visited/cache frame, length, scope, serializer
level or depth charge before reaching keyof. Both versions charge six bytes
and visit exactly the same target next. Composite origins were already read
in-node; their constituent visits remain unchanged. Metadata preparation itself
adds no demand before admission: metadata reads established headers. Its only
fallible header variant, ParameterClone, must be established. Direct union
children are inspected by reduction; the constrained-variable substitution is
a distinct path that can expose an intersection operand. The round-two advice
disposition below supplements this original argument with that path and its
clone-publication assumption. Union reduction may collapse to a surviving
non-composite; not every recovered result is composite or intrinsic.
This is a bounded source/invariant preservation argument, not a baseline-green
claim of a new behavior or a proof about future model kinds.

### New preservation controls and compiler proof

The existing `type_keyof_origin_identity`, `type_keyof` and `type_filter_origins`
files remain unchanged starting evidence and regression controls. P1a adds
`native-diagnostic-display/origins.ts` and `origins.json`, an independent config
that does not change the original diagnostic-display fixture inputs, plus one
final-query test in `tests/type_diagnostic_display.rs` and one oracle test in
`tools/type-native-diagnostic-display-oracle.test.mjs`. The five controls cover
interface, class, aliased-object and generic-reference origins. A real child
reduces the conflicting intersection to `KeyGeneric<never>`; another reaches
`ChildBox["payload"]` and consumes `Missing_originChild` while formatting the
origin's target/argument. The same Project is queried with/without expansion,
including a healthy repeat after recovery.

The public compiler API reports the exact TS2411 spellings `keyof KeyInterface`,
`keyof KeyClass`, `keyof KeyAlias`, `keyof KeyGeneric<never>`, and
`keyof KeyGeneric<{ hidden: Missing_originChild; }>` respectively. That full-file
diagnostic text is explicitly a **separate checker observation**. The native
hook's selected prelude instead proves `[2411]` for the first four controls and
`[2304, 2411]` for recovery, plus the actual target-symbol tracking. Its first
error-type acquisitions for the hidden child have positive diagnostic-cache
event counts: they begin after serialization starts, unlike an inline type
literal checked earlier by the prelude. Every selected native/API result stays
`number`, `errorType=false`; that does not admit consumed recovery in the
product. Product controls assert Found/number or the exact located
InvalidSemantic/UnresolvedSymbol, not just diagnostic codes or helper values.

Throwaway exploration is saved separately in `origin-throwaway-probe.json` and
`probe-refined-output.txt`; it is not the registered proof. The initial inline
child probe was refined to an indexed-access child so the acquisition is
actually diagnostic work. Registered oracle proof and the new Rust controls
both passed **before production edits**. No observable discrepancy required a
fix, so this mechanical extraction has no invented RED and no migrated existing
expectations. The oracle test independently checks the new inputs rather than
recapturing flow-family or P0 goldens.

### Validation, invariants and review

Receipts are under `.cc/temp/p1a/receipts/`. Each validation has exact command,
UTC start/end, terminal output/response and a checked-input hash snapshot;
snapshots cover tracked and untracked repository sources, tests, fixtures,
configs and transitive oracle modules. `native-source.json` pins the clean Go
source; `origin-input-provenance.json` records the hook's actual frozen input
hashes and source commit. Baseline and final compiler observations are separate
files. No validation process is left running at candidate submission.

| Check | UTC start → end | Result |
| --- | --- | --- |
| Original diagnostic baseline: `vrun-1c033c34-499a-45e0-8d33-6c06b6815d92` | 2026-10-26T18:40:18.702048+00:00 → 2026-10-26T18:40:21.131304+00:00 | passed, zero skips |
| New compiler controls before extraction: `vrun-4dc40009-00e3-4cd6-85f3-4cb36ffa16b6` | 2026-10-26T18:44:19.605569+00:00 → 2026-10-26T18:44:50.320021+00:00 | 2/2, zero skips |
| Extended diagnostic baseline before extraction: `vrun-19903adc-4dec-4a44-87c7-7382d320b9de` | 2026-10-26T18:45:07.611538+00:00 → 2026-10-26T18:45:10.742972+00:00 | passed, zero skips |
| Diagnostic extraction check: `vrun-6bb26e61-36a3-45e2-a489-9d09821da677` | 2026-10-26T18:45:41.535266+00:00 → 2026-10-26T18:47:49.179801+00:00 | passed, zero skips |
| Explicit 10-file Rust batch: `vrun-ad8c5cab-29ab-4092-ba10-4e0ea36a0d80` | 2026-10-26T18:48:09.600808+00:00 → 2026-10-26T18:48:16.257015+00:00 | passed, zero skips |
| Explicit 3-file oracle batch: `vrun-7cfa3510-520c-41fc-bf00-5b8480f18140` | 2026-10-26T18:48:57.387898+00:00 → 2026-10-26T18:49:31.840600+00:00 | 6/6, zero skips |
| Serial full Rust checkpoint: `vrun-ec997360-74e7-42c1-ba6f-a888222146f0` | 2026-10-26T18:51:23.394651+00:00 → 2026-10-26T18:56:42.362060+00:00 | passed; 3 filesystem/platform skips |

The full suite's three skips are the existing non-Unicode saved-plan path,
working-directory and included-file controls: this filesystem rejects non-UTF-8
names (os error 92). They are unrelated to display. Only the evidence/design
Markdown changed while the full check ran; production, tests, fixtures and
oracle inputs stayed byte-identical to its input snapshot. All focused checks
had zero skips. Engine format/lint follow this full checkpoint; no manual lint
run duplicates them.

`invariants.json` records the P1a-only changed-file boundary against the initial
worktree, unchanged structure/presentation/flow-family/distribution hashes,
scoped visibility and the real diagnostic call. It also verifies that optional
reduction and summary-origin selection occur only in the new preparation within
this owner, while Q4's two origin readers are retained for P1b. No CLI operation,
flag, output cap, exit/failure code, service or editing contract changed, so no
agent distribution update is due in this refactor.

The prior P0 Opus round-two origin advisory is now discharged by the producer
trace and preservation proof above; its scoped-visibility advisory is implemented.
The first P1a candidate was submitted for configured engine format/lint checks
and blocking **Opus 5.5 xhigh** review. The round-one check outcome and format
correction are recorded below, followed by the round-two Opus pass and its
optional-advice dispositions.

### Concrete next-workflow handoff and remaining owners

After P1a acceptance, plan P1b from the actual `TypeDisplayView` operation above.
Start with the compiler-pinned single-file `tests/type_intersections.rs` RED
already specified in the plan. Integrate the shared preparation into Q4's
complete summary invocation with reduction enabled, an invocation-local
NativeSequence and one final admission; use node/metadata for dispatch and body
in-node for structural spelling. Do not copy diagnostic's immediate `.admit()`.
Then remove Q4's summary-origin and precedence copies together with its public
behavior change. P1b owns root/child completion sequencing, emitted precedence
(including substitution bases), deferred-child partial handling, graph label
reduction without semantic identity/edge changes, repeated-TypeId cache partials,
Q5 bounded summaries, exact P0-backed expectation migrations (including
`Expect::Unreduced`), distribution guidance and a **new** serial full Rust suite.
No P1b work or workflow was launched here.

Diagnostic early-admission continuation remains separate debt owned by
`native_display.rs::diagnostic_type_node` /
`raw_diagnostic_type_display_completion` and `tests/type_diagnostic_display.rs`.
It needs its own pinned reproduction, not silent recovery resequencing in P1b.
N9, evolving-switch compiler panic/product disposition, depth-2000 tail evidence,
C-N1 (including identifier/constructor costs), Part V, corpus performance and
final capability gates remain open under their recorded owners. Capability F
is not complete. Everything remains uncommitted.


### P1a round-one format correction

The engine audit (`.cc/temp/p1a/receipts/round1-audit.json`) records round-one
**format failed, lint passed**. The sole reported blocker was rustfmt's line
wrapping for the new recovery-location assertion in
`tests/type_diagnostic_display.rs`. Applied exactly that formatting correction;
no assertion, fixture, oracle input or production byte changed. This is
formatting-only work, so no new RED is appropriate. No P1a Opus approval is
claimed; the corrected candidate proceeds through the configured review again.

Registered verification after the correction:

- `format`: `vrun-be5ee05f-eb40-4c48-9a7d-5efc8eb20f7f`, passed,
  2026-10-26T19:01:39.052278+00:00 → 2026-10-26T19:01:41.060034+00:00.
- Explicit `tests/type_diagnostic_display.rs`:
  `vrun-37b6c271-de36-40ad-af47-75298ae781ee`, passed with zero skips,
  2026-10-26T19:01:54.495303+00:00 → 2026-10-26T19:01:57.152923+00:00.

Exact commands, outputs and checked-input snapshots use the `format-fix*`
receipt prefix. `format-fix-boundary.json` verifies the exact whitespace-only
test delta against the earlier full-suite input hash and unchanged production
and oracle inputs. The serial full-suite receipt remains evidence for the final
production bytes; the focused check covers the newly formatted test bytes.
No full suite, compiler capture or manual lint was repeated for line wrapping.
The earlier `candidate.json` and `invariants.json` describe the first candidate;
the new correction boundary and `format-fix-candidate.json` record this revision.
All P1b and separate diagnostic-continuation obligations remain open unchanged.


### Round-two Opus pass and optional advice

`round2-audit.json` verifies that candidate 2 passed engine format/lint and
blocking **Opus 5.5 xhigh** review in round 2, with zero findings and four
advisories. That approval applies to the reviewed extraction. Subsequent changes
are confined to documentation and one explanatory test comment; production,
assertions and oracle inputs are unchanged. The following are the dispositions
for `run-b2d8ac44-ae03-40d1-b7bc-bfb7d00d1955.display-preparation:round:2:reviewer-1`:

1. **`:1` — deferred to P1b.** The whole MetadataView still exposes
   summary_origin. Before adding the Q4 consumer, restrict returned dispatch
   metadata to the needed fields or clear its origin after selecting body.
   Both the plan and presentation design now name this obligation. The current
   diagnostic consumer uses body(); no production interface change is made in
   this documentation refinement, and enforcement by the current type is not
   claimed.
2. **`:2` — addressed.** A comment immediately above the marker list explains
   that the second child query deliberately follows recovery on the same
   Project, guarding against recovery leaking into later requests. This does
   not claim that one request-local evaluator is reused across Project queries.
3. **`:3` — addressed in the bounded source argument.**
   `model.rs::union_with_reductions` can replace intersections carrying
   IS_CONSTRAINED_TYPE_VARIABLE with their variable operand. That variable need
   not have been a direct union child visited by getReducedType. The factory
   requests its base constraint through UnionFailure::Constraint;
   `evaluation/unions.rs::union_type_worker_completion` supplies it through
   base_constraint_completion. A fresh constraint computation calls model.get;
   an installed constraint answer instead relies on the existing clone lifetime.
   `instantiate_signature_ex_completion` completes every clone before building
   the signature and calls fail_parameter_clone only on an outer factory error.
   The argument is bounded to these admitted factory/publication paths, not all
   hypothetical poisoned cached graphs. If recovered reduction and a subsequent
   Allocating/Failed ParameterClone metadata interruption coexisted, the new
   operation would append that interruption to recovery rather than return the
   old bare recovery. No final-query reproduction establishes that combination.
   The design now explicitly names the path, assumption and limit; no recovery
   resequencing or production fix is claimed.
4. **`:4` — deferred outside P1a.** Source inspection confirms the product/native
   selection difference: `generics.rs` unconditionally selects summary_origin,
   while pinned checker.go::instantiateTypeWorker (22148–22157) follows it only
   for Union/Intersection. Reachability and final-result impact remain unverified.
   Record a separate generics-owner compiler-pinned final-query reproduction,
   including whether the suggested generic template-index case's TS1337 and
   recovery already prevent admission. Do not silently broaden P1b. The charter's
   non-goal "unrelated semantic-family refactors" excludes implementing it here.

`opus2-advice-boundary.json` verifies unchanged production/oracle inputs and that
removing the two added comment lines restores the previously checked diagnostic
test bytes exactly. `opus2-source-arguments.json` pins the source files consulted
for the constrained-variable and instantiation observations. These comment/doc
changes have no behavior to pin, so no new RED, compiler capture, full test suite
or duplicate lint run is needed. Existing validation remains evidence for the
unchanged production and assertion bytes. All prior non-goals and remaining
capability gates remain open; no P1b workflow was launched and nothing is committed.


### Round-three Opus pass and clone-producer clarification

`round3-audit.json` verifies candidate 3 passed engine format/lint and blocking
Opus 5.5 xhigh review, with zero findings and one optional advisory.
`run-b2d8ac44-ae03-40d1-b7bc-bfb7d00d1955.display-preparation:round:3:reviewer-1:1`
is **addressed** by naming the second ParameterClone producer in the presentation
design's failure-identity argument.

`evaluation/constraints.rs::clone_with_reporting_constraint` allocates and
completes a fresh clone before substituting its reporting constraint. On an
aborted substitution it calls fail_parameter_clone, stores the same Err in
constraints.raw and returns that Err. raw_constraint_completion checks the raw
cache first and replays that outer error. A fresh compute_base_constraint_completion
also reads the clone header through model.get, which rejects a poisoned clone.
When union_type_worker_completion consumes either interruption from its
base-constraint request, NativeSequence stops the union factory rather than
supplying a recovered variable value. This complements the signature-instantiation
producer argument; it does not assume that an already-installed base answer
rechecks the raw slot. The existing limit concerning arbitrarily retained
poisoned clone graphs remains explicit. No reachable counterexample or behavior
change is claimed.

This follow-up changes documentation only. `opus3-advice-boundary.json` verifies
that production, test and oracle inputs remain byte-identical to the reviewed
candidate and records hashes of the consulted source and changed documents.
No new behavior or oracle inputs require a RED, test rerun or compiler capture.
Prior validation still applies to the unchanged implementation. This later
wording refinement has no fresh review claim; all earlier deferred advice,
P1b, diagnostic-continuation debt and final capability gates remain unchanged.


## P1b public display candidate

P1b implements shared preparation for public Q4/Q5 summaries and graph labels,
with origin-free dispatch metadata, local completion sequencing, preserved
partial-child identity and the exact P0 noLib/predicate migrations. Detailed
RED/green receipts, compiler controls, graph/cache/boundary/Q5 evidence and
review dispositions are in [flow-p1b-evidence.md](flow-p1b-evidence.md).
P1a remains baseline evidence, including the later owner audit of Opus rounds
2–4 and round-five format/lint; its earlier failures/passes are not rewritten.
P1b's 12-file Rust batch and 21-test oracle batch passed without skips. Full
Rust `vrun-bd22247e-3d93-4110-9c73-a2c9ad7c2876` passed on final production
bytes with three filesystem-platform skips. Round-one Opus 5.5 xhigh review
passed; advisory edits and their new validation are recorded in the dedicated
evidence. Those earlier receipts cover the pre-advisory bytes. Diagnostic continuation, generic Index-origin
instantiation, evolving-switch/depth, N9, C-N1 and Part V/final gates remain
with their separate recorded owners. Nothing is committed or published.
