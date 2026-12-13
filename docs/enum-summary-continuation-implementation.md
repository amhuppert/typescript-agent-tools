# Public enum and union summary continuation: P5b

P5b completes the two accepted public-summary operations in the existing owners.
The original seven rows retain exact ordered cached-parent replay and later
child/sibling failures. A separate nominal-root graph witness covers entered
child labels at depths 1 and 2. Invalid recovery remains a whole failure.
This is an uncommitted correction above HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`, preserving the accumulated F work;
it does not complete capability F. Validation and review status are below.

## Ownership and design

The operating envelope remains ENVELOPE.md's local single-author CLI and
serialized per-project service, with request-local checker state and bounded
public summaries. No protocol, service state, new serializer or recovery policy
is needed. Explicit user authorization and the P5b charter govern over the
historical proposal-only ticket wording.

`presentation.rs::summary_body` now obtains the actual
`formatted_union_types_completion(..., false, ...)`, uses `Result::and_then` to
enter `SummaryContext::sequence` only for an actual completed value, and
propagates an outer error unchanged.
Only that returned constituent vector is visited. The intersection arm,
coalescing, nullable ordering, native parent lookups and caches are untouched.

`evaluation/enums.rs::enum_display_summary_completion` exposes the complete
native diagnostic serializer's completion with `DiagnosticTypeFormat::DEFAULT`.
Its map consumes the existing `RenderedTypeName` into the same exact bytes;
recovery is retained. Public enum dispatch reads the completion into the local
sequence, then uses the existing exact UTF-8 conversion and bounded-token
handling. Dispatch still uses the prepared actual node before ordinary aliases.
Native enum identity, member/parent caches and native diagnostic spelling remain
in their existing owners. This is not a second enum serializer.

Both sites follow `summary_at` and P4b's classify-before-read discipline:
an outer error propagates before touching the sequence (the enum site uses
`?`; the union site uses `Result::and_then`, as in P4b). An enclosing
unsupported-child boundary can therefore classify the original deferred/property
identity without poisoning and resuming a sequence. Actual completed recovery
remains ordered through NativeCompletion/NativeSequence, including the existing
whole-error precedence. `complete_summary` and `graph_summary` still admit only
after their dynamic cleanup. There is no caller catch/reread, fallback value,
deduplication, pending side channel or evaluator-wide recovery state.

The Ousterhout choice is to finish the existing deep presentation operation,
using the already-shared completion abstraction. Keeping the old admissions
loses later acquired evidence. Catching and reconstructing values at root,
property, graph or Q5 callers would spread cache/formatting knowledge and create
rereads. The chosen two-site change keeps the distinct native formatting and
spelling decisions hidden in their existing owners; it adds no new policy or
interface for callers. A presentation-wide conversion is beyond this proof.

## Pre-change cause audit

The full pre-production audit and owner searches are in
`.cc/temp/p5b/receipts/cause-audit.md`, `owner-search.txt` and
`assertion-search.txt`. No existing expectation was migrated.

- `type_enum_types` bad/later initializer failures query enum declarations;
  they fail initial acquisition before presentation. Its overload mismatch is
  likewise an initial call failure. Healthy identities/names remain compatibility.
- `type_enum_relations` count assertions concern actual initial overload/call
  consumers and const-key checks, not entered public formatting.
- `type_presentation` and `type_union_subtypes` protect reduction, union origins,
  lazy omission, unsupported identities, byte/visit/graph caps and literals.
  Their apparent-global causes are different from parent enum replay.
- `type_native_string_values` additionally exercises exact enum spelling and
  non-scalar key identity. Its key failures are initial demands; it is included
  in the focused batch without changing expectations.
- P2b/P3b/P4b remain baseline. Native plain-property rereads and the required-
  initialized parameter predicate's annotation reread remain separate fidelity
  limits. Their bounded accepted counts are not a deduplication rule for enums.
- Q5 library/CLI callers share bounded_summary for targets, instances, contexts
  and alternatives. Their checks establish compatibility, not new recovery
  reachability or enumeration changes.

## RED, staged isolation and GREEN

The archived P5a test was copied into the existing integration file. The first
registered single-file run reproduced all six final-query cause assertion REDs,
with fifteen controls passing. Adding the graph witness yielded eight case-level
assertion REDs and 21 correct controls; final GREEN covers all 29 mode outcomes.
The archive itself and all original fixtures,
expected native rows and observer code remain byte-identical.

All three request modes `(false,0)`, `(true,0)`, `(true,2)` now require:

| Row | Ordered primary then secondary causes |
| --- | --- |
| union-failed | MissingEnum, MissingEnum, MissingEnum, MissingChild, MissingTail |
| union-enum-repaired | MissingChild, MissingTail |
| union-repaired | none |
| spelling-failed | MissingEnum, MissingEnum, MissingTail |
| spelling-enum-repaired | MissingTail |
| spelling-repaired, union-coalescing | none |

Failure kind/reason, message, canonical file, primary position, secondary file
and exact ranges, and `omitted_causes = None` retain the archived assertions.
The three Found controls retain exact native summaries, no issues/truncation,
and requested expansion presence. Initializer-repaired failures still fail the
root and never enter graph construction. The public primary exposes its start;
its exact internal range is visible in RED terminal records, while secondary
ranges are directly asserted through the public cause locations.

For attribution, the spelling-only production stage left the same test intact:
all spelling modes passed, but each union mode still stopped with two total
MissingEnum occurrences. Both graph depth failures retained that same short
sequence. This isolates the formatting interruption after spelling is corrected,
without an additional coalescing fixture or weakening the original regression.
The initial staged build had a mapping-type compilation error (RenderedTypeName
versus String); its receipt is retained and is not called an assertion RED.
The subsequent compiled staged result supplies the attribution evidence.

The first MissingEnum is the cold lazy-property acquisition. Formatting replays
its completed parent once, and member spelling replays that parent again.
These are cached completions, not fresh initializer evaluations or new native
diagnostics. Cold member lookup maps the parent's completed result to the
installed member identity without rereading the slot; warm B's slot is clean.
Neither name/location nor TypeId identity deduplicates those operations.

## Separate graph witness

All native evidence uses TypeScript Go 7.0.2, source commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, with ordinary display flags.
Only two additional source templates were added, `graph-failed` and its fully
repaired counterpart. `Box.child` holds the same anonymous enum-bearing union
object used by the original regression. Each native root/child request runs in
fresh observed-hook, plain-hook and ordinary API sessions; API properties are
disabled. The original seven expectations and opt-in observer semantics are
unchanged, and every graph row checks observed/plain equivalence too.

Native root formatting returns `Box`, with six initial acquisitions and no
subsequent acquisitions, enum phases or diagnostics. Child selection is initially
clean with 18 acquisitions. Its summary has the original union's exact enum
phase/cache sequence shifted by that clean 12-entry prefix: cold member/parent/
values at 21, values/parent/member complete at 29, formatting and its warm parent
read at 36, then spelling and its warm parent read at 36. Failed annotation exits
are stream indexes 27 (MissingEnum), 38 (MissingChild) and 44 (MissingTail).
The repaired child has the same phase offsets and no errors. Native final strings
are the corresponding original union strings. Raw requests, responses, source
hashes and the ordered phase extraction are in `receipts/native/` and
`native-phase-summary.json`.

Before production edits, the graph final-query assertion failed at both depths
1 and 2 for omitted causes. Summary-only/depth-zero controls and all repaired
modes passed. GREEN retains the same complete failure sequence as union-failed,
with child/tail ranges 3:48–3:60 and 3:70–3:81. Successful controls assert nominal
`Box` root, its `Box (file:3:11)` graph suffix, one root property referencing the
anonymous child node, that referenced node's exact summary and
`TypeNodeData::Object` kind, absent child inventory at depth 1 and ordered
first/tail properties at depth 2. These are reference linkage and node-kind
assertions, not a separate semantic type-identity assertion. For `graph-failed`,
child-label `graph_summary` admission stops the graph before that child's property
inventory: depths 1 and 2 exercise the same failure path. Only `graph-repaired`
proves the depth-2 first/tail property inventory. Depth zero has one root node
and no property inventory. This proves entered node labels; it does not prove
omitted-edge-label recovery under graph limits.

## Bounds, invariant checks and limits

The two production hunks in presentation and one bridge hunk in enums leave
512-byte/32-visit summary limits, independent graph limits, lazy lower bounds,
unentered children and existing literal/display checkpoint and rollback code
unchanged. Existing cap and P4b rollback tests are compatibility evidence; no
boundary policy or broad boundary matrix was recaptured.

The known final-admission caveat remains: successful spelling followed by
sequence-admission failure does not take the earlier formatting-Err rollback
branch. P5b moves the demonstrated enum/union recovery from a body Err to that
final-admission Err. For the demonstrated `InvalidSemantic` failures, the graph
abandons the operation. This does not establish that every graph failure abandons
or uses fresh literal handles.

`Graph::edge_result` catches failures from `edge_type` → `reserve` → `skeleton`
→ `graph_summary`. If `unsupported_child` permits a leaf, it continues with the
shared `graph.literals` registry. Cloning `LiteralPresentation` shares its
`Rc<RefCell<…>>` map. If a recovery eligible for that leaf
policy ever reached either changed admission site after label spelling had
allocated unique-symbol literal entries, final-admission failure would leave
those entries in the registry and could shift later `s{n}` spellings. No such
reproduction is established here or by the review. The same exposure already
exists at P3b/P4b continuation sites. No new catching/reusing caller was added,
but the preexisting graph caller must not be treated as universally abandoning.
A repair remains outside this charter's bounded continuation scope and requires
its own native-backed final-query reproduction before implementation; this
follow-up changes documentation only.

Current plan/presentation debt lists point to this correction while preserving
historical proof contracts. There is no operation/flag/cap/failure-code/service
contract change, so distribution surfaces and generated Codex packages require
no task change. Parameter optionality/name/predicate/type-parameter, placeholder/
property mode/reread, late signature argument/synthetic-array, generic
instantiation, diagnostic wording, N8c, binder/service, N9, C-N1 and Part V remain
with their separate owners. Q5 recovery and omitted-edge labels remain unproved.

## Preservation and private-service cleanup

`invariants.json` compares all baseline maintained files and the captured P5a
archive files. Only the two production files, the dedicated Rust/oracle tests
and the two current-status documents changed among preexisting maintained files.
The only new maintained assets are two graph fixtures and their configs, plus
this record.
All 91 captured files under `.cc/temp/p5a/` remain byte-identical, including
`receipts` and `review-follow-up`. No baseline file was removed, and HEAD remains
unchanged. The checker observer, original seven fixtures/expected rows, native
serializer/cache owners, other tests and distribution surfaces retain their
starting bytes. Source diffs in the receipts isolate this task from the prior
uncommitted work.

Concrete invariant checks reconstruct presentation.rs from its starting bytes
plus exactly the two intended replacements, and verify that enums.rs differs
only in its display bridge. That checks unchanged dispatch, intersection,
coalescing, caps, graph/literal cleanup, classifications and all unrelated calls.
The bridge check requires NativeResult, DEFAULT flags and recovery-preserving
map, with no admission. The two read gates accept only actual completed values;
there is no added state, deduplication, catch or fallback. The RED/staged/first-
GREEN test hash is identical; final test changes are exactly the registered
formatter's layout/trailing-comma hunks, checked by reconstructing the final file.
Final focused/full gates bind the formatted file and final production bytes.

The isolated full suite left one private service from
`project_cli::no_ancestor_directory_is_searched_for_a_configuration`, PID 26751,
fixture process 26410, configuration ending
`tsparse-references-26410-11/child/tsconfig.json` and open socket
`/tmp/tsps-26410-tsparse-references-26410-11/1b3f6d2c564c15f2.sock`.
No worktree service existed before the full run. Its exact worktree executable
and hash, command/start time, private fixture, process owner and open socket
owner established ownership. The first cleanup preflight stopped before sending
any signal because the socket pathname had already been unlinked by test cleanup;
`lsof` then verified the still-open descriptor and its owner. Only this PID was
sent SIGTERM, and its absence was verified. `private-service-cleanup.json` retains
argv, observations and UTC interval. The separate harness lifecycle issue was
not repaired; no task-owned process remains.


## Registered validation and source bindings

All gates were submitted serially and awaited with stable inputs. Receipt files
under `.cc/temp/p5b/receipts/` retain exact argv, UTC start/end, complete registered
terminal output and before/after hashes for source, tests, fixtures, native checker
source, compiler overlays and their verified executable manifests, ordinary API/
compiler bytes and Rust executables. The full Rust receipt additionally hashes
all executable targets under target/debug/deps on both sides. Table intervals
are receipt windows in UTC on 2026-10-27; later receipts also isolate the command
start/end within that window. `invariants.json` checks interval ordering and input
stability, rather than inferring ordering from a pass status.

| Receipt / registered run | UTC interval | Result |
| --- | --- | --- |
| `original-red` / `vrun-fca908b0-3e96-4e74-8408-bbfca73f9316` | 05:50:55–05:51:08 | Six missing-cause assertion REDs; fifteen controls correct |
| `native-graph` / `vrun-df09123e-5864-4e87-b502-1707c31967a8` | 05:51:49–05:52:11 | Dedicated native proof: 2 tests passed, zero skips |
| `graph-and-original-red` / `vrun-b65169a7-25ca-40ba-a66b-447163b1de75` | 05:52:51–05:53:07 | Eight case-level assertion REDs; 21 controls correct |
| `spelling-only-assertion` / `vrun-ae6ebe8e-51d9-43e4-b45b-2c316063d3da` | 05:54:23–05:56:20 | Spelling passes; union three modes and graph two depths still stop at two MissingEnum |
| `original-and-graph-green` / `vrun-afc5e023-f97e-4bde-949b-077a08236e5d` | 05:56:34–05:58:10 | Same test bytes GREEN; all 29 mode outcomes |
| `refactor-green` / `vrun-18f2026b-92bc-457a-b385-3ef891939aa2` | 05:59:32–06:00:57 | Final production and formatted test GREEN |
| `dedicated-final` / `vrun-07b6b1b2-a44d-42ff-93f4-e17489d2554d` | 06:01:13–06:01:45 | 2 tests passed, zero skips; original seven plus four graph query rows |
| `enum-presentation-oracles` / `vrun-6b67bd10-c017-4c27-ba05-938e51861a88` | 06:01:54–06:04:39 | 3 explicit files, 18 tests passed, zero skips |
| `continuation-oracles` / `vrun-cc5e1c19-abe6-4372-b2ca-6ba7918b117e` | 06:05:07–06:06:08 | 3 explicit files, 5 tests passed, zero skips |
| `focused-rust` / `vrun-b610b585-f9ae-4c5d-8208-01f661c97e6a` | 06:07:09–06:07:36 | 11 explicit files passed, zero skips |
| `rust-full` / `vrun-607567e8-fbc0-4037-84eb-9b18c473df03` | 06:07:42–06:15:17 | Isolated full Rust passed; only the three known filesystem skips |
| `format-final` / `vrun-a88d3cf1-fca3-4705-89d5-ae2fa997166f` | 06:15:45–06:16:12 | Full format passed |
| `lint-final` / `vrun-8a03a24a-b963-4c6d-9a48-dff8f2dfee80` | 06:16:26–06:18:38 | Full lint passed |

The focused Rust argv includes all ten required files plus audit-affected
`tests/type_native_string_values.rs`. The enum/presentation batch names native-
enum-types, native-enum-relations and presentation-reduction; the continuation
batch names diagnostic, property and signature continuation. No changed-scope
harness, raw cargo, draft evolving-switch oracle or process-failure experiment
was run. The preliminary format failure requested only layout changes; its
receipt and exact final-test formatting diff are retained. A subsequent preflight
and the final format gate pass. Prose and formatting edits
have no new behavior to pin; production corrections have the final-query REDs
above.

Actual full-suite skips, and no others:

- `a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command`
- `a_working_directory_that_is_not_unicode_is_unsupported_input`
- `an_included_file_without_a_unicode_name_is_unsupported`

This filesystem refuses their non-UTF-8 names. No failing test was ignored or
converted to a skip.

The common expanded-RED/staged-isolation/first-GREEN test SHA-256 is
`c09635d6955c6618b66d90dc648ffebe6203b5815c8d1d6af2979f249d9a4422`.
Final source/test SHA-256 bindings (also in all final gate receipts):

| File | SHA-256 |
| --- | --- |
| `src/project/semantic/presentation.rs` | `c0d6fffe5bd6f4e76327dbb8a8e25523202c5e38e220419967e6513b65fb5d98` |
| `src/project/semantic/evaluation/enums.rs` | `3428708d72230b37a6d77222781a16508e8d4c9b4ce0cfeb970e1fc9742efd41` |
| `tests/type_enum_summary_continuation.rs` | `4bb4713cdfc0d31a40724307aae7f688cda62150048816ba1309a2ce4e5a8370` |
| `tools/type-enum-summary-continuation-oracle.test.mjs` | `f0f84e075e2012a9ffdbe68dbb65ae76e1d3f851489a57574efcff9a4bb35702` |

The post-validation documentation update changes prose only. Final preservation
checks bind it to unchanged tested source, tests, fixtures, compilers and
executables; no second full suite is warranted. All work remains uncommitted.

At the original implementer handoff, the configured blocking **Opus 5.5 xhigh
review** and subsequent engine checks were pending. The owner now reports that
the work passed review and supplied the three optional advisories below. The
registered validation results above remain bound to the unchanged implementation;
this documentation follow-up does not claim a new behavioral proof or completion
of F. No new workflow or substitute reviewer was launched.

## Round-one optional advice dispositions

- **run-ba11a75e-e992-432b-80b0-9a22e86136aa.enum-continuation-fix:round:1:reviewer-1:1 — addressed.** Corrected the rollback caveat to name the existing graph catch path and shared literal registry. Demonstrated InvalidSemantic failures abandon the graph; a permitted unsupported recovery could instead continue with retained literal entries. No reproduction or rollback repair is claimed; that repair remains outside the governing charter.
- **run-ba11a75e-e992-432b-80b0-9a22e86136aa.enum-continuation-fix:round:1:reviewer-1:2 — addressed.** Explicitly distinguished identical failed child-label paths at depths 1 and 2 from the depth-2 first/tail property inventory asserted only by the repaired control.
- **run-ba11a75e-e992-432b-80b0-9a22e86136aa.enum-continuation-fix:round:1:reviewer-1:3 — addressed.** Replaced “object identity” with the actual assertions: the root property's reference reaches the node, whose summary and TypeNodeData::Object kind are checked. No separate semantic type-identity assertion is claimed.

This follow-up changes only this record. Test-first and behavioral reruns are
inapplicable to these prose corrections. Source inspection, a whitespace check
and hash-integrity checks are recorded separately under
`.cc/temp/p5b/review-follow-up/`; the original P5a and P5b receipts are preserved.
The tested production, tests, fixtures, native observer, compilers and executable
bindings remain unchanged, so no additional full suite is required.
