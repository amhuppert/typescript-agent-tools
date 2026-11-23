# Diagnostic continuation: P2b implementation

P2b retains recovered preparation through the complete diagnostic node operation.
The working correction is uncommitted above HEAD `1d20353`; earlier F work is
preserved. Round-one review passed; the optional advice follow-up is recorded
below. This is a bounded correction, not completion of capability F. The explicit F/P2b implementation instruction
and run charter govern; the old ticket's proposal-only text and P2a's completed
proof-only restriction do not govern this implementation.

The accepted [P2a evidence](diagnostic-continuation-evidence.md), revision 2 with
owner certification, supplies the expected outcomes. Its original receipts are
unchanged. Its revised dedicated run and earlier revision-1 six-file batch are
historical, distinct runs; the fresh P2b batch below validates current bytes.
The envelope remains the local single-author CLI and serialized project service
in `ENVELOPE.md`, with request-local checker state and hostile source inputs.

## Owner change and invariant checks

`evaluation/native_display.rs::diagnostic_type_node` still captures and clears
InTypeAlias before optional preparation. It now calls the existing
`type_display_view_completion(...)?` and composes its completion with
`NativeCompletion::and_then`, passing the actual prepared view to the private
`diagnostic_prepared_type_node`. That body is byte-identical to the prior body
from `let ty = prepared.node()` through its final return. The extracted helper
has exactly one caller. Ownership comments name TypeScript `typeToTypeNode`.
The source comparison is saved in `.cc/temp/p2b/receipts/source-audit.json`.

This makes entry and continuation one operation without changing any reporter
or recursive caller's interface. A closure around the entire existing body
would also compose correctly, but would indent and obscure a large unchanged
serializer. The private entry/body split makes that preservation reviewable.
Reporter workarounds would duplicate dispatch and ordering knowledge and could
lose recovery by rereading a clean reduction cache. This is the Ousterhout
choice: complete the operation in its existing owner, with no new framework or
caller protocol.

Concrete checks against the charter:

- **Complete owner:** only the entry calls the new private body; the body adds
  no reduction, metadata selection or dependency reconstruction. Reporters,
  `structure.rs`, preparation, and all child helpers match the starting snapshot.
- **Native values:** `.admit()` is removed only at this diagnostic entry.
  `and_then` invokes the body with the actual value, combines completed evidence
  in acquisition order, and returns an outer error without inventing a node.
  Its existing `append_failure` policy keeps the earlier semantic primary and
  appends later semantic evidence; resource/I/O/internal failures take precedence.
  No recovery filtering, deduplication or new failure vocabulary is introduced.
- **State boundaries:** reduced identity/metadata still control primitive and
  alias selection; structural spelling uses `prepared.body()` in the same visit.
  Primitive-before-alias order, Any alias order, ordinary alias arguments,
  flags, lengths, recursive child visits, prepared origins and NoInfer handling
  are unchanged. Searches of entry/recursive calls in native display, mapped,
  declarations, pseudo-output, reuse, qualified and scopes found no new protocol.
- **Reduction timing:** `structure.rs` still installs the clean intersection
  computed marker before property traversal. Unchanged intersections do not
  install that invocation's recovery. No rerun is used to recover lost causes.
- **Public TDD:** both principal witnesses produced assertion REDs before the
  production edit; the same 24 outcomes passed after it. All invalid rows are
  whole failures, even when native prints a healthy-looking string.
- **Preservation:** the starting snapshot includes every tracked and untracked
  nonignored file, its hash, full tracked diff and process inventory. The final
  increment diff and preservation audit enumerate every change against it.
  No commits, merges, shared instrumentation changes or new workflows occurred.

## Exact final-query RED and GREEN

The regression promotes the archived exact P2a reproduction into
`tests/type_diagnostic_continuation.rs`, retains its correct controls, and adds
the index witness plus repaired-member/missing-String expectation. Separate
family tests collect cause mismatches across all modes so both witnesses are
visible in the RED. Every row checks summary-only, expansion depth 0, and depth 2.
Invalid answers assert primary kind, reason, message, canonical path, position,
ordered cause reasons/messages/files/start/end, and absent omission metadata.
Healthy answers assert Found `number` and no issues.

`red/` records `vrun-b7cdf89e-b8dd-4c9b-8539-712e9a575784`: both tests failed
on missing causes, with setup and all primary assertions successful. Member
failed/missing retained only the String pair, omitting two later reads and
access recovery; member repaired/missing omitted access recovery; index
failed/missing retained the earlier MissingLater cause and String pair but
omitted two later reads. Each mismatch occurred in all three modes. All other
rows passed. The executed test source is archived beside the full terminal output.

`green-serial/` records `vrun-263a803f-2095-47a2-907c-40dde6c188c4`:
the same assertions passed, with stable input hashes. Subsequent formatting
changed whitespace only; the nine-file batch and full suite cover final bytes.

All failures below have kind `InvalidSemantic`, exact fixture path, and
`omitted_causes: None`. These are product acquisition locations, not a claim
that native diagnostic ranges must literally equal product ranges.

| Row | Primary | Ordered secondary causes |
| --- | --- | --- |
| missing-member-failed-missing | E at 2:26 | S, G, M, M, A |
| missing-member-failed-supplied | E at 2:26 | M, M, A |
| missing-member-repaired-missing | E at 2:26 | S, G, A |
| missing-member-repaired-supplied | E at 2:26 | A |
| index-failed-missing | M at 2:73 | M, S, G, M, M |
| index-failed-supplied | M at 2:73 | M, M, M |
| index-repaired-missing | S at 2:34 | G |
| index-repaired-supplied | Found `number` | No issues |

The table applies identically to all three request modes (24 outcomes).
Exact legend:

- E: `ErrorType`, `native getTypeOfSymbol consumed a non-value symbol`.
- S: `ErrorType`, `global type 'String' dependency consumed compiler recovery`;
  member cause range 2:35–2:41, failed index cause range 2:34–2:112.
- G: `UnresolvedSymbol`, `Cannot find global type 'String'.`, no location.
- M: `UnresolvedSymbol`, ``cannot find `MissingLater` ``;
  member range 1:55–1:67, index range 2:73–2:85.
- A: `ErrorType`, `property and applicable index signature are absent`,
  member range 2:35–2:41.

Each located cause uses its own row's source file. Repeated M causes are
separate acquisitions; neither the tests nor production deduplicate them.

## Cache, context and compatibility coverage

The established `tests/type_diagnostic_cache.rs` and its ordinary pinned cache
and acquisition oracles exercise natural repeated calls within ONE evaluator.
The recovered annotation control retains ten MissingCache causes cold; warm
retains fifteen, then a second overload marker, with exactly fifteen omitted
causes. Other controls exercise scopes, truncation, recursion, cache hits and
misses, nil-scope nonreads, tracked-symbol replay and builder-diagnostic vetoes.
The oracle asserts actual transitions; final Project queries assert outcomes.
Separate calls to `Project::type_of` reset evaluator state and are not warm-cache
proof, including repeated requests in the new 24-outcome regression.

The local fix newly allows a parent serialized-node cache to finish after child
reduction recovery. Existing MissingCache controls cover recovered children but
do not establish this reduction path. One narrow ordinary control was therefore
added to the same cache family: `native-diagnostic-cache/reduction.ts` and its
strict noLib config reuse the dedicated globals without String. It checks two
`take(reduced)` calls in one `observe` expression. The pinned compiler records
one actual String fallback consumption, one source-node installation and three
hits, with ordinary summary `"observed"` and no error type or demand failure.
No new shared instrumentation or source/config matrix was added.

The public query remains invalid. Its existing completion policy yields a first
OverloadRecovery primary, three String consumed/unresolved pairs, a second
OverloadRecovery cause, then three more String pairs: four displays plus two
failed-relation reads, exactly thirteen secondary causes and no omission.
The new final-query control checks this in all three modes. The count follows
the existing [relation-cache accounting](types-diagnostic-cache-evidence.md),
not a literal count of fresh native getters on cache hits.

The first test draft correctly expected multiplicity but wrongly expected call
ranges and later reattachment. `cache-product/` preserves that failed assertion.
Source inspection of `globals.rs::global_type_recovery_error(Some(consumer))`
and `analysis.rs::observe_recovery` establishes the existing rule: this global
acquisition already has the first argument range (6:15–6:22); all replayed copies
retain it. Only source-free typed markers are bound on an observed copy.
The second overload retains its own call range (6:25–6:38). The corrected test
uses this unchanged contract and passed in `cache-product-green/`.
This does not turn raw display into an observation boundary or move any cache
installation, replay, global binding or consumer attachment owner. Source-free
markers remain source-free in cache entries; concrete acquired locations are
not erased or rebound. Universal rebinding of cached causes is not claimed.

Alias, Index-origin, structural child, native UTF-8 truncation and option
inheritance controls remain in `type_diagnostic_display.rs` and its pinned
oracle. The changed body has identical alias paths beyond the common entry
composition, so no alias-specific addition was justified. Source preservation
establishes unchanged dispatch; existing runtime controls establish their
bounded outputs, not every possible recovered alias argument history.

`raw_diagnostic_type_display_completion` stores the node result, decrements
serialization level, and only then applies `?` and prints. This order is unchanged
on completed and outer-error paths. `diagnostic_visit` cleans visited/depth/track
state after either worker result and installs only completed, nonvetoed nodes.
Declaration and conditional helpers likewise restore their flags/maps or infer
context before propagating results. The new wrapper owns no additional mutable
state. Same-evaluator repeated displays exercise completed cleanup; healthy-after
and reversed-order final-query controls exercise request isolation. They do not
prove restoration after every interrupted same-evaluator history. Outer-error
restoration here is the direct source/control-flow argument, not an invented
runtime probe. No public control exposing private state or process-failure
experiment was added.

Native serialization level 2, approximate length limits 160/1,000,000 and printer
limits 320/2,000,000 remain independent of Q4's 512-byte/32-level bounds and graph
depth. Whole-operation failure composition, public caps, messages and admission
policy remain unchanged.

## Validation and receipts

| Receipt | Run | UTC start–end (2026-10-27) | Result |
| --- | --- | --- | --- |
| `red` | `vrun-b7cdf89e-b8dd-4c9b-8539-712e9a575784` | 01:10:36–01:10:42 | Two expected assertion failures; 24 outcomes exercised |
| `green-serial` | `vrun-263a803f-2095-47a2-907c-40dde6c188c4` | 01:13:25–01:13:27 | 24 outcomes pass; same test SHA as RED |
| `cache-product-green` | `vrun-771a9eb6-516d-49fc-9101-58c31e8df721` | 01:14:39–01:14:46 | Four tests pass, including new reduction replay |
| `rust-batch` | `vrun-cd8b5c8f-ba0c-4e94-8803-1c3635543943` | 01:15:28–01:15:39 | Nine explicit Rust files pass; zero skips |
| `dedicated-oracle` | `vrun-c50024cd-83eb-4d24-a16c-b63243cfd887` | 01:16:13–01:16:23 | One explicit file; 1 passed, zero skips |
| `oracle-batch` | `vrun-4f084656-71a8-4ea0-b1f5-4d3e735657d3` | 01:16:47–01:18:45 | Six explicit files; 25 passed, zero skips |
| `rust-full` | `vrun-a82c425b-6c00-4f6a-9382-c4a79eb8eae8` | 01:21:21–01:27:28 | Isolated full Rust suite passes; 3 filesystem-platform skips |
| `format-final` | `vrun-a2cc0966-b33d-43b6-a0bd-565cfe2b95b8` | 01:28:16–01:28:26 | Full registered format passes |
| `lint-final` | `vrun-120a1f4b-615c-4a3a-80fb-cd64366bebff` | 01:29:03–01:30:36 | Full registered lint passes |

All commands and UTC start/end times, complete terminal responses, exit status,
and before/after input hashes are under `.cc/temp/p2b/receipts/<name>/run.json`
and `terminal.txt`. The exact commands use `cctl validate run`; the table's
explicit files are in those argv arrays. The nine-file Rust batch is
`type_diagnostic_continuation`, `type_diagnostic_display`, `type_diagnostic_cache`,
`type_recovery_display`, `type_global_display`, `type_recovery_continuation`,
`type_intersections`, `type_presentation`, and `type_flow_identifier_tail`
(all `tests/*.rs`). The six-file ordinary batch is
`type-diagnostic-continuation-oracle`, `type-native-diagnostic-display-oracle`,
`type-native-recovery-display-oracle`, `type-presentation-reduction-oracle`,
`type-native-diagnostic-acquisitions-oracle`, and
`type-native-diagnostic-cache-oracle` (all `tools/*.test.mjs`). Passing wrappers emit bounded summaries;
no unobserved per-test stdout is claimed. Full-suite skips were only the saved
plan path, working-directory path, and included-file non-Unicode-name cases,
because this filesystem refuses those names. At the initial handoff, all final
production, test, fixture and oracle bytes matched the full-suite input inventory;
only documentation/status was written after those checks. The later comment-only
review follow-up is recorded separately below, not as a fresh full-suite run. The RED receipt retains the complete
missing-cause output and its executed test source.

There was one execution-order mistake: the initial `green/` command overlapped
`cache-oracle/`, and cache test/fixture inputs changed while GREEN was running.
Both passed, but those are preliminary evidence only, not the claimed stable
serial validation sequence. `green-serial/` supersedes that GREEN; the final
six-file batch repeats the cache oracle serially. All later validation commands
were awaited before another began. Format preflight reported only new-test
layout; its exact suggested hunks were applied before final Rust validation.

Fresh eight-row ordinary records are archived under
`dedicated-oracle/diagnostic-continuation/` and
`oracle-batch/diagnostic-continuation/`; fresh cache-reduction records and ordinary
compatibility outputs are archived under the batch receipt. Compilation reuse
is not checker reuse: each ordinary request starts its own checker, with the
cache control repeating calls inside that request. Compiler manifests retain
pinned identities and overlay hashes. The existing presentation-reduction
capture opt-in was not enabled, so that compatibility check has its passing
terminal evidence, not a new P0 observation archive. Any `product-outcomes.txt`
copied from the task-independent output directory is legacy P2a output, not
fresh P2b public-query evidence; P2b claims its executed assertions and receipts.

## Scope and handoff

The external skill, shared AGENTS block, COMMANDS and CLI reference were inspected.
No operation, flag, selector, failure code/message, cap, service behavior or
editing contract changes. This restores the already documented acquisition
contract, so distribution edits and generated Codex package edits are unnecessary.
All those surfaces remain byte-identical to the starting snapshot.

P2a's advisories are addressed by fresh explicit six-file compatibility, both
exact public witnesses, bounded cache proof, and explicit separation of source
invariants from runtime coverage. The private entry/body choice adds no special
alias path. The initial handoff preceded review; round-one review has since
passed, with the optional advice dispositions below.

Per the P2b charter's non-goals, other Q4 union/signature/property/enum early
admissions, generic instantiation, later-cause wording, N8c closeout and process
failure proof, binder/service/harness advisories, N9, C-N1 and Part V remain with
their existing owners in `flow-plan.md`. They are not expanded here. No draft
N8c scripts or process-failure experiments ran. All submitted commands reached terminal results. The full suite left one new
private service (PID 58156, child fixture configuration); it was absent from the
starting inventory, started during this suite, and was stopped with SIGTERM after
its exact executable/configuration identity was checked. `service-cleanup.json`
records the action and confirmed exit. The harness lifecycle defect remains with
the already assigned service/harness owner; no harness repair or prior-orphan
cleanup was attempted. Final process evidence confirms no processes from this
increment remain.


## Round-one optional advice dispositions

The owner reported that P2b passed review. This follow-up changes only comments
and documentation; executable code, fixtures, tests and oracle inputs are unchanged.
No test-first loop is needed for these nonbehavioral clarifications. Existing
validation above remains historical evidence for the tested implementation;
the follow-up format check and preservation audit are recorded separately under
`.cc/temp/p2b/receipts/review-follow-up*`.

- **run-d83c2aeb-7f0b-4d43-a28a-b81eef17b0b9.diagnostic-continuation-fix:round:1:reviewer-1:1 — addressed.**
  Added an explicit diagnostic node-cache location policy to
  `types-diagnostic-cache-evidence.md`, linked it from the presentation contract,
  and corrected raw-display/cache comments. Replay preserves the first acquired
  concrete location, including String at 6:15–6:22; only typed source-free
  markers are bound on observed copies. Frozen P2a evidence is not rewritten.
- **run-d83c2aeb-7f0b-4d43-a28a-b81eef17b0b9.diagnostic-continuation-fix:round:1:reviewer-1:2 — declined.**
  The added cache case remains compatibility coverage: it has not been shown
  failing against the start implementation, and no such RED is claimed.
  The two required public witnesses already supply demonstrated RED/GREEN for
  this owner change. Reverting and rebuilding the owner solely to establish
  sensitivity of this optional compatibility case is not necessary for the
  accepted bounded correction. Its native transition and final-outcome evidence
  remain valid, with regression sensitivity explicitly unproved.
- **run-d83c2aeb-7f0b-4d43-a28a-b81eef17b0b9.diagnostic-continuation-fix:round:1:reviewer-1:3 — addressed.**
  The entry comment now describes capturing/clearing InTypeAlias, preparation
  and completion chaining. Primitive/alias ordering is documented on the
  prepared body that implements it.
- **run-d83c2aeb-7f0b-4d43-a28a-b81eef17b0b9.diagnostic-continuation-fix:round:1:reviewer-1:4 — declined.**
  `SemanticError::exact_location` is `pub(crate)` and `#[serde(skip)]`; the public
  integration test cannot inspect it. No public accessor exposes the primary
  range end. Widening that API would conflict with the charter's public-API
  non-goal, and parsing Debug output would test an incidental representation.
  The 24 outcomes retain their complete public primary-field checks and exact
  secondary ranges; internal primary range ends remain outside this test's proof.

Follow-up validation: registered full format passed as
`vrun-e2abbf58-60d8-4738-b111-9c21b9e09b30`, with stable before/after input hashes.
`review-follow-up/integrity.json` verifies that both changed Rust files are
identical after removing standalone comment lines, all tests/fixtures/oracles
are unchanged, and the remaining changes are documentation only. No behavioral
suite was repeated for these comment/documentation changes. The original
receipts remain immutable; no new service, commit, merge or workflow was created.
