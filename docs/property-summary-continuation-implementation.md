# Public property-summary continuation: P3b implementation

P3b corrects the public property formatter in `src/project/semantic/presentation.rs`.
The actual completed preparation/mode result now joins the invocation-local
`NativeSequence`; its child/signature clauses and admitted later siblings run
before `complete_summary` or `graph_summary` admits recovery. Invalid recovery
still fails the whole query. This is a bounded, uncommitted capability F
correction, not completion of F or of other presentation admissions.

The user's explicit implementation instruction and the P3b run charter govern;
the ticket's historical proposal-only wording does not retract that authority.
Accepted [P3a revision 2](property-summary-continuation-evidence.md) defines the
six-row contract; [presentation reduction](type-presentation-reduction.md)
defines the independent display and native-demand boundaries.

## Owner and design

Assumed envelope: the local single-author CLI and serialized per-project
service in `ENVELOPE.md`, with hostile source inputs and request-local evaluator
state. No API, persistence, service, cap or failure-vocabulary change is needed.

The Ousterhout comparison is between completing this existing shared operation
and catching/rereading children in the root, graph or sibling callers. The latter
makes callers know acquisition order and laziness and risks duplicated recovery.
The implementation keeps that decision inside `property_parts`: it accepts only
the existing invocation's sequence, with no new recovery framework or broad
presentation API conversion. The doc comment names `addPropertyToElementList`;
its shared read/name/mode decisions remain in their existing evaluator owners.

Outer errors still reach `Issues::record_failure` before any sequence read.
Established unsupported leaves therefore keep `failed_property` / `PropertyValue`
identity without poisoning and resuming a sequence. Outer invalid errors have
no value and interrupt. Completion composition and `sequence.finish` keep
whole-operation resource/I/O/internal precedence. No fallback value, recovery
filter, caller reread or cause deduplication was introduced. The placeholder
branch, including its separate admission and no-read exception, is unchanged.

The sequence holds completed recovery outside display/literal checkpoints.
Existing rollback and unentered-row controls remain the preservation evidence;
property recovery uses the same context sequence already pinned by entered-alias
rollback tests, with no new rollback state or cap policy;
this increment claims no separate rollback or cap-policy correction. The change
introduces no new rollback mechanism. The 512-byte summary limit, 32 nesting
visits and independent graph limits remain unchanged.

## Pre-change assertion audit

Before promoting tests or editing production, all 23 literal empty-cause
assertions in 22 files were classified, with a search of all cause uses for
multiline, vector and dynamic zero-length forms. The full per-file record is
`.cc/temp/p3b/receipts/cause-audit.md`; search inputs are beside it.

The literal assertions concern root establishment/selection, module identity,
call/operand/class checks, iteration boundaries or comparison interruption;
these fail before public property formatting. The sole directly affected file,
`tests/type_property_summary_continuation.rs`, has the valid sole-MissingTail
control. Its empty secondary list remains correct and is preserved on promotion.
Dynamic counts were traced to the same pre-summary owners, including interface
base/inventory failure before any property label. Q3 gap assertions are separate;
Q5's required files have no empty-cause assertion to migrate. No existing
expectation migration was justified or made. The explicit audit checkpoint
includes the literal-assertion and alternate-length files, not just changed tests.

| Test file (tests/) | Empty-cause branch / acquisition boundary | Disposition |
|---|---|---|
| type_module_specifiers.rs | missing imported alias, unknown/error root before summary | preserve |
| type_declaration_initializers.rs | strict emptyObjectNull parameter checkNonNullType; declaration establishment | preserve |
| type_native_string_values.rs (2) | overload recovery during call establishment; unrepresentable enum key during type construction | preserve both |
| type_flow_identifier_tail.rs | absentTargetRecovery index failure in identifier completion | preserve |
| type_missing_properties.rs | unqualified interface heritage value lookup; qualified branch separately expects a second read | preserve |
| type_private_access.rs | sole ErrorType from invalid private access; root expression checking | preserve |
| type_generated_literal_keys.rs | own missing/private index access ErrorType; root access checking | preserve |
| type_alias_diagnostics.rs | unknown alias after diagnostic-only spelling traversal | preserve |
| type_manifest_edges.rs | missing/selected unknown export root | preserve |
| type_global_this_raw.rs | call overload recovery on raw global metadata | preserve |
| native_string_names.rs | non-scalar JSON key rejected during module construction before selection | preserve |
| type_iteration_protocol.rs | explicit unsupported async-from-sync native nil boundaries during binding value acquisition | preserve |
| type_mapped_reduction_recovery.rs | neverMapped.value receiver reduction/missing access, skips unrelated mapped children | preserve |
| type_enum_relations.rs | invalid enum key root access, not enum summary | preserve |
| type_global_this_missing.rs | consumed ordinary Any fallback during missing global access | preserve |
| type_mixed_alias_variables.rs | Combined.Absent namespace lookup before presentation | preserve |
| type_class_expression_checks.rs | decorator boundary during class checking | preserve |
| type_property_summary_continuation.rs | entered property: only MissingTail remains after repairing first; one real acquisition | preserve control on promotion |
| type_class_decorator_prefix.rs | unsupported decorator boundary before later class checks | preserve |
| type_relation_recovery.rs | comparison depth interruption; later comparison property not entered | preserve |
| type_special_expressions.rs | non-null assertion operand ErrorType during expression checking | preserve |
| type_module_spelling.rs | unknown exported alias at selection | preserve |


## Root and graph proof

The promoted P3a six-row test keeps all eighteen final-query outcomes, exact
public primary kind/reason/message/path/start, ordered secondary ranges and
messages, and `omitted_causes == None`. Healthy answers assert Found, the exact
summary, no issues/truncation and expansion presence matching the request.
Private primary end ranges and Debug text are not contract assertions.

Before production changed, the root test failed on exactly nine missing-cause
outcomes; all primaries and nine controls passed. A separate graph test was then
added and run before the repair. Its first run had an authored delimiter error,
which is setup failure, not RED evidence. The corrected test produced genuine
missing-cause REDs at depths 1 and 2, with every primary and healthy control
passing. The executed source is archived in `graph-red-certified/test.rs`.

Two new graph fixtures add only a failed and repaired plain-property child:
`interface Box { child: { first: MissingFirst; tail: MissingTail; }; }`.
Summary-only and depth-zero queries succeed as `Box`, with no issue or summary
truncation. Depth zero has only the root and no property inventory in its output.
At depths 1 and 2, the repaired graph's actual `child` edge points to an object
node labelled `{ first: number; tail: boolean; }`. The failed graph reaches that
same child-label operation: primary MissingFirst at 1:33, secondary MissingTail
at 1:53–1:64, no omitted causes. The whole query fails, rather than returning a
partial graph.

Fresh ordinary hook/API requests in the dedicated oracle prove the native
premise independently of the product. Each root request has six clean initial
acquisition events and no added display acquisition: summary `Box`. Each child
request has eighteen clean pre-summary events, then annotation exits at indices
20 (MissingFirst) and 26 (MissingTail), with symbol exits first/first/tail/tail.
A single outer string interval encloses those twelve display events. The API
request uses `properties: false`; no extra property traversal or internal
error-message string is used to infer order. All requests are fresh baseline,
one checker, pinned TypeScript Go 7.0.2 commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`; source/input hashes and complete
observations are archived. The repaired child has the same acquisition shape
without error types. Native declaration serialization's second symbol read is
still outside Q4's retained-read operation, as accepted P3a specifies; diagnostic
multiplicity is unchanged.

New graph proof covers node-label invocations at depths 1 and 2, plus successful
unexpanded and depth-zero controls. It does not cover omitted-edge labels under
depth/node/byte pressure. Those call the same `graph_summary` owner and retain
existing compatibility coverage; this is not a new omitted-label defect claim.
The P3a expansion modes still prove root-summary continuation only, since a root
error prevents graph construction.

Q5 `bounded_summary` still calls `complete_summary`. `constructs.rs` and
`constructs_cli.rs` are compatibility gates for failure conversion and output,
not evidence of a newly reproduced comprehensive Q5 defect. Each of root/Q5 and
graph label owns its own sequence; none is evaluator/session state.

## Validation

| Receipt / run | UTC start–end (2026-10-27) | Result |
|---|---|---|
| `root-red` / `vrun-0c851d15-6b55-4149-99b9-b25aca9aef0e` | 02:54:42–02:55:05 | Expected RED: nine missing-cause outcomes; nine controls pass |
| `graph-red-certified` / `vrun-95c2dd13-e028-47c6-8a8f-92b698841c8d` | 02:57:52–02:58:03 | Expected RED: root nine plus graph depths 1/2; primaries and controls pass |
| `first-green` / `vrun-c01949e1-4091-4c82-b314-3342c10c481a` | 02:58:27–03:00:00 | Both regressions pass, zero skips |
| `rust-checkpoint` / `vrun-4f75611a-24c3-4903-8076-9310e92edba1` | 03:04:01–03:04:38 | 36 explicit Rust files pass, zero skips |
| `dedicated-final` / `vrun-9b157394-cfd6-4cc8-bdd8-6c2a1d100a9b` | 03:05:01–03:05:13 | Two oracle tests, ten fresh hook/API pairs; zero skips |
| `oracle-batch` / `vrun-cd199009-feb8-4636-b5f3-e2c3433fd186` | 03:05:49–03:07:22 | Three explicit files; 16 tests pass, zero skips |
| `rust-full-final` / `vrun-53f9ec4d-c787-437c-8819-b06a7ca195ae` | 03:07:40–03:14:53 | Isolated full Rust pass; three known non-Unicode filesystem skips |

| Receipt / run | UTC start–end (2026-10-27) | Result |
|---|---|---|
| `format-final` / `vrun-06dfb05f-5670-4f2d-9d43-5ca0d29f0b05` | 03:15:40–03:15:52 | Pass; stable inputs |
| `lint-final` / `vrun-629bfeb4-454c-4e7e-9189-5d699c526835` | 03:16:33–03:18:49 | Pass; stable inputs |

Exact commands and all preliminary receipts are in `run-index.json`. Every run
reported stable inputs. The full suite skipped only the saved-plan non-Unicode
path, non-Unicode working directory and non-Unicode included-file cases because
this filesystem refuses those names; no other skip was reported.

The preliminary `formatted-green` receipt followed the first formatting hunks;
the complete formatter diff was then applied, and `format-ready` and the
36-file Rust checkpoint bind the final formatted code/test bytes. Format-only
and documentation edits add no behavior requiring a separate test-first loop.
Early copied native-output directories may contain the inherited P3a
`product-outcomes.txt`; it is not a fresh P3b execution. P3b behavior evidence is
the registered Rust terminal result, with exact RED source archives.

Every command was submitted through registered cctl validation and awaited
serially. Receipts under `.cc/temp/p3b/receipts` record exact argv, UTC start/end,
terminal output/exit, before/after nonignored input hashes, native source/overlay/
compiler hashes and relevant Rust executable hashes. The final full Rust run
hashes all Rust test executables. No concurrent build, changed-scope harness,
draft evolving-switch oracle, observer change or process-failure experiment ran.

## Review, preservation and limits

The accepted P3a advice is implemented here: three caller paths are distinguished;
placeholder admission is unchanged; real completions are kept distinct from
outer errors; retained Q4 reads do not imitate diagnostic rereads; cause assertions
were audited before promotion; preliminary/setup receipts are distinguished from
true RED and final gates. The run owner reports that P3b passed round-one review.
The optional-advice follow-up below records its dispositions; no new behavior
correction is claimed by that follow-up.

The concrete checks in `invariants.json` verify the single production owner,
unchanged shared evaluator/completion policy, placeholder branch, final summary
admissions, lower bounds/previews, caps, all old fixtures and all existing tests
except the promoted file. The original six-row oracle remains an exact prefix;
only graph proof is appended. The archived P3a RED hash and distribution surfaces
match the starting baseline. `final-executable-binding.json` verifies that every compiler/executable byte
recorded after the full suite still matches after lint (532 entries), and all
6,580 nonignored input files match except this prose-only implementation record.
No broad behavior suite was repeated after the documentation update.

The full suite left one private service from
`tests/project_cli.rs::no_ancestor_directory_is_searched_for_a_configuration`: PID
17783, fixture process 17236, project
`/private/var/folders/98/t2zj9vqs32x_z9yjdz50x4340000gn/T/tsparse-references-17236-12/child/tsconfig.json`,
socket `/tmp/tsps-17236-tsparse-references-17236-12/ad7b48078a07af34.sock`.
The fixture had already removed that runtime directory. After verifying the
exact process command and socket ownership, `kill -TERM 17783` stopped only that
process; its exit was verified. `private-service-cleanup.json` records the exact
command, UTC interval and before/after observations. The separate harness
lifecycle issue was not repaired. No task-owned service, compiler, build or
validation process remains; unrelated processes were untouched. No commit or
merge was made; HEAD remains `1d203535f29620e7c2c131ac127fafcad05e519f`.

No CLI operation, selector, flag, cap, failure code, service or editing contract
changed, so AGENTS.md requires no distribution-surface or generated package edit.
Union formatting, expanded parameters, enum admission, placeholder/computed-name
reachability, generic Index-origin instantiation, diagnostic wording, N8c,
binder/service advisories, N9, C-N1 and Part V retain separate owners under the
charter's non-goals. This change does not complete capability F.


Implementation-gate fingerprints before the advisory comment edit (SHA-256):

| File | SHA-256 |
|---|---|
| `src/project/semantic/presentation.rs` | `af35fdbe682833704882caf2c8a87335f8d616860b4ebf061856dba0cc46bd63` |
| `tests/type_property_summary_continuation.rs` | `35220738aa2d57b3984c398c9e56e56417892385d9d2dde90e546c02b66e964a` |
| `tools/type-property-summary-continuation-oracle.test.mjs` | `0a09ab52c9e20bd113333d5f9fb058dd98c67243948b3a0d459f522fcb275f8d` |
| `target/debug/tsparse` | `b5c2f2cfa6075bab8218aa73ba0d8b919ee78aab3efaaf2bd2a512f5e8470d25` |

## Round-one optional advice dispositions

The owner reports that P3b passed review. This follow-up changes documentation
and one Rust doc comment only. There is no behavior to pin with a new test-first
loop; prior RED/GREEN and compatibility evidence remains unchanged. Historical
receipts are preserved, and follow-up receipts are separate under
`.cc/temp/p3b/receipts/review-follow-up*`.

- **run-8cb036d9-0eff-429b-b6e8-484c11044c84.property-continuation-fix:round:1:reviewer-1:1 — addressed.** Corrected the inline early-admission debt lists in `type-presentation-reduction.md` and `flow-plan.md`. P3b fixes the non-placeholder property path. The placeholder branch retains its separate admission, without an established defect; union, expanded-signature and enum continuation remain separate work.
- **run-8cb036d9-0eff-429b-b6e8-484c11044c84.property-continuation-fix:round:1:reviewer-1:2 — addressed.** The `property_parts` doc comment now names both final admission owners, `complete_summary` and `graph_summary`, and preserves their invocation-local ownership.
- **run-8cb036d9-0eff-429b-b6e8-484c11044c84.property-continuation-fix:round:1:reviewer-1:3 — addressed.** Documented the literal rollback caveat below. No runtime change is warranted for the current callers, and no rollback defect or correction is claimed.
- **run-8cb036d9-0eff-429b-b6e8-484c11044c84.property-continuation-fix:round:1:reviewer-1:4 — deferred.** A separate method-family proof increment should pin native recovered-read/mode acquisition and zero-clause rendering, then add a final `Project::type_of` control that checks continuation to later siblings. Obtain a genuine final-query RED before any correction if that investigation reveals a mismatch. Accepted P3a and the P3b charter scope this correction's proof to plain and accessor families; method behavior was not separately proved here.

`complete_summary` and `graph_summary` roll back literal handles when their
formatting `result` is `Err`. They do not roll back when formatting returns `Ok`
and final sequence admission then rejects carried recovery. This pattern predates
P3b through `summary_at`. Current ownership makes it harmless: `present` and both
graph-label callers (`skeleton` and the omitted-edge label) propagate that error
as a whole-query failure, while Q5's `bounded_summary` owns a fresh
`LiteralPresentation`. A future caller that catches an admission failure and
continues using that literal presentation must handle rollback itself. This is
a caller constraint, not authorization to change the charter's preserved rollback
policy or add a speculative recovery mechanism.

Follow-up validation: registered format passed as
`vrun-e7995246-5d4c-4a11-abc0-d0cae837499e`, with stable before/after inputs.
`review-follow-up/integrity.json` verifies that only the two debt-list documents,
this implementation record and the single Rust doc-comment line changed; all
executable Rust statements, tests, fixtures and oracles remain unchanged.
The source-comment hash is now `efe91613362830565133ad28765ca03fd494ffc5adc53d12b55f3b4f18bfbd04`.
The earlier fingerprints describe the implementation gates before this comment
edit. Broad behavior suites were not repeated for documentation/comment-only
changes. No compiler, test service or build was started; everything remains
uncommitted and historical receipts remain intact.
