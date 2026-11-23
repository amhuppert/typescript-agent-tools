# C-N1a: ordinary async return-annotation checks

This bounded correction completes `checkAsyncFunctionReturnType` through the
existing signature check. It does not certify the corpus. C-N1 remains **FAIL**;
contextual JSX reason classification and warm member performance require
separate work, and Q5, settled footprint and Part V remain gated.

## Owner and interface

The envelope is the existing single-operator local CLI/service, with hostile
source data, request-local checker caches and large projects. No public
operation, flag, failure reason, service mechanism or resource budget changes.

The proportionate Ousterhout comparison was between one complete operation
inside `checkSignatureDeclaration` and separate validation at its callers.
The latter would make methods, function expressions and nested arrows own
ordering and recovery policy independently. The selected operation accepts an
already selected signature and its source location; callers keep using the
existing signature owner without additional setup.

| Decision | Native operation / retained owner |
| --- | --- |
| Source-child checks and async/generator branch | `checkSignatureDeclaration`, `evaluation/type_checks/signatures.rs` |
| Ordinary explicit async annotation sequence | `checkAsyncFunctionReturnType`, same signature module |
| Actual error identity, including alias-bearing Any | `isErrorType`, `model.rs::is_error_type` (existing) |
| Reference flag plus exact target identity | `isReferenceToType`, `model.rs::is_reference_to_type` |
| Checked global Promise acquisition and its actual sentinel | `getGlobalPromiseTypeChecked`, `globals.rs` (existing) |
| Quiet and checked awaited acquisition, caching and adoption | `getAwaitedTypeNoAlias` / `checkAwaitedType`, `promises.rs` (existing) |
| Diagnostic TypeToString traversal | `native_display.rs` (existing) |
| Ordered recovery, outer interruption and final admission | `NativeSequence` / `NativeCompletion` (unchanged) |

The reference operation moves the complete reference-flag/target question from
Promise adoption into the model. Two iteration consumers asking native
`isReferenceToType` use it too; this is not an exhaustive consolidation.
Two equivalent checks remain outside this increment: iterable-default elision
in `native_display.rs:335–347` compares `target == reference.target` (native
`typeReferenceToTypeNode` calls `isReferenceToType`), and built-in iterator
recognition in `iteration.rs:485–490` uses `reference_target` plus membership
(native `isReferenceToSomeType`), without the Reference-flag check. Review found
them equivalent for today's generic, Reference-flagged global targets. A later
identity-owner cleanup should route these through `is_reference_to_type` or a
complete sibling `is_reference_to_some_type`, with native-backed compatibility
proof. `reference_target` remains the distinct
`getRecursionIdentity` question; it is not changed into a flag-filtered getter.
No structural assignability comparison substitutes for target identity.

## Native contract and fixtures

The dedicated oracle verifies the pristine native source through
`pinnedGoSource`: release `typescript/v7.0.2`, commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, matching HEAD/tag, tracked cleanliness
and absence of extra compiler build inputs. Its source is the canonical
`.cache/typescript-go-7.0.2`, not a modified compiler checkout. All fixture
requests use fresh ordinary `compilerHookOracle` and public `typeOracle` or
`memberOracle` sessions; no process-failure experiment or oracle refusal bypass
is involved. Shared observer and transport bytes are unchanged.

The source-child annotation check remains first. The new operation acquires the
annotation type and stops only for actual `isErrorType`. Otherwise it acquires
the checked global Promise. An available global and a nonmatching reference
enter quiet awaited acquisition, substitute native void only for actual nil,
run default diagnostic TypeToString and return. All other completed global
results enter checked awaited acquisition without an alias. Native diagnostic
emission alone does not supply recovery. Recovery actually obtained from these
operations survives the remaining sequence and fails final admission; an outer
error with no completed value interrupts.

The dedicated fixture directory is `fixtures/types/native-async-annotation`.
Most type roots use a comma expression whose final type is `1`: the discarded
left expression demands signature checking, while the result's own display
cannot accidentally supply the annotation's lazy dependencies. This separates
signature diagnostic display from public result display. Each row runs through
summary only, expansion at depth zero and expansion at depth two.

| Rows | Branch and expected public behavior |
| --- | --- |
| void, value, generic | Healthy global `Promise<void>`, `Promise<number>`, `Promise<T>`; successful final type |
| alias | Alias resolving to the same global target; checked awaited path |
| other, structural, scalar, any | Different reference target or non-reference annotation; TS1064 with successful final type when no recovery is consumed |
| error (valid and missing global) | Source-child and annotation acquisition retain unresolved annotation recovery; actual error type exits before checked global lookup |
| scalar (missing/kind/arity) | Actual checked global recovery followed by successful checked awaiting; recovery still fails admission |
| global-then (missing/kind/arity) | Global recovery followed by checked-await errorType; ordered global cause and later await recovery remain distinct |
| checked-bad, checked-recursive | Global target matches; checked awaiting consumes errorType from invalid or recursive thenable |
| quiet-nil | Different target; quiet nil supplies void for diagnostic display without invented error recovery |
| awaited-missing | Matching Promise target; fulfilled callback acquisition consumes missing type recovery |
| display, display-repaired | Quiet awaited object is passed to diagnostic display, which acquires a missing lazy property type; repairing that property makes the query succeed |
| optional | Optional callable then property, strict and loose profiles |
| method, function | Object method and async function expression forms, alongside the arrows used throughout |
| ordinary, unannotated | No-demand controls, including missing global Promise; bodies remain deferred |

Strict/loose and `noCheck` are sampled only where relevant to this operation.
The operation itself has no option branch. Healthy void agrees in strict,
loose and noCheck; scalar's TS1064 still appears in a demanded noCheck request;
optional then agrees in strict/loose in this diagnostic-only mismatch case.
These observations do not assert whole-program diagnostic behavior. Unrelated
option profiles are not multiplied. Generators retain their prior branch and
refusal; generator annotation/inference is outside C-N1a.

Exact compiler summaries, diagnostic codes and member groups are in the new
`expected-types.json` and `expected-members.json`. Product recovery expectations
are separate in `product-failures.json`, derived from the native branch and
existing admission contract. Assertions compare kind, reason, message, path,
start, ordered full causes and omission metadata without deduplicating.
The dedicated test reuses the existing diagnostic-cache, expression-acquisition,
presentation-reduction and diagnostic-continuation observers. Every type row
also runs without these opt-ins and compares the summary, `isErrorType` result,
pre-summary diagnostic codes and demand failures. Shared observer code is
unchanged. Actual checked Promise fallback is observed once for each
missing/kind/arity global row, and not for annotation-error or no-demand
controls. `display` observes two error-typed `getTypeOfSymbol(tail)` returns
before the public summary. Its first new product expectation mistakenly listed
only one acquisition; the native observation justified retaining both. The
original expectation is archived as
`receipts/product-failures-first-expectation.json`, and the final expectation
was tested RED again against hash-identical pre-correction production before
GREEN. No original repository golden was changed.

Compiler diagnostic lists are not acquisition traces. The observers above
establish only their named boundaries: they do not directly record the return
of `checkAwaitedType` or every memoized checked-global invocation. Those paths
are supported by the pinned source sequence and public recovery/control
outcomes, not a claimed complete internal trace. No new observer was added.

## Corpus linkage

The immutable C-N1 attempt-01 report and range assessment identify two native
candidates outside the selected occurrence group:

- `active-wait-production.ts:62:13–62:20` depends on the object method
  `active-wait-dispatch.ts:173:5–176:6`, annotated `Promise<void>`.
- `actor-implementations.ts:1629:7–1629:14` depends on its nested arrow at
  `1509:7–1521:8`, annotated `Promise<ConversationBackendRuntime>`.

Both had the exact secondary message
`native async/generator signature annotation checks are pending`. The shared
message does not make either dependency a generator.

`method-member.ts` retains an inferred factory return containing an explicitly
annotated async stop method. An unrelated observe candidate's receiver demands
that return. `arrow-member.ts` retains a nested annotated async arrow whose use
is demanded by an unrelated contextual observe candidate. Each test selects a
separate `Target.observe`; exact native groups contain only that declaration
and its use. The candidate remains in the native search inventory but outside
those occurrences. The public `Project::references` RED shows the signature
dependency at the candidate as a coverage gap; GREEN must eliminate the gap
without inventing an occurrence.

The first exploratory method fixture did not demand its signature and was
replaced before the final RED. This is why shallow selection or merely having
an async annotation in a fixture is insufficient evidence. No frozen corpus
file was edited, copied over, rebuilt or measured.

## Validation and preservation

Validation receipts live under `.cc/temp/c-n1a/receipts`. Each command's
`receipt.json` records UTC start/end and the command; `terminal.txt` retains
terminal output, and `inputs-before.json` / `inputs-after.json` contain exact
SHA-256 values for every tracked and nonignored untracked input. Oversized
Command Center responses are read from `.cc/temp/cctl-artifacts` when present.
Native raw requests/captures are under `.cc/temp/c-n1a/native` with a separate
hash inventory. The initial compiler-capture runs compared against deliberately
empty or earlier new goldens; those mismatches are capture steps, not the Rust
behavior RED.

| Check | Run | UTC start → end (2026-10-27) | Result |
| --- | --- | --- | --- |
| Dedicated native oracle | `vrun-97d9f949-e4a5-4e98-b69f-a16fb85d04fe` | 15:06:10.596941Z → 15:06:29.511488Z | PASS: 2 tests, 0 skips |
| Native observer proof | `vrun-df896d9e-f5b1-4186-a390-ba40c9456041` | 15:11:09.462677Z → 15:11:50.630463Z | PASS: 2 tests, 0 skips |
| Final assertion RED | `vrun-23b90f63-a1f2-4dab-afcd-b5e5710fca7e` | 15:12:50.501393Z → 15:14:40.363138Z | 21 assertion failures; 2 no-demand controls pass |
| Unchanged-expectation GREEN | `vrun-dcac4f40-7690-4ee1-bd11-0d3c2fed014a` | 15:15:22.361753Z → 15:17:15.889999Z | PASS: 23 tests / 33 type rows in three modes and 2 member requests |
| Harness compatibility | `vrun-57c053b6-f070-4e41-8519-bf5031ced9b9` | 15:18:12.950275Z → 15:19:36.826432Z | PASS: 4 files, 12 tests, 0 skips |
| Rust compatibility | `vrun-4c769d9c-2ef7-4ca7-b5db-518bc3276788` | 15:19:43.489308Z → 15:21:27.923015Z | PASS: 7 files, 0 skips |
| Final lint | `vrun-3ead4a70-8fb3-4b4b-b558-7070abb333c9` | 15:31:32.158653Z → 15:33:59.068266Z | PASS |
| Final format | `vrun-e59e220b-a2d9-4644-8f91-746937fb7237` | 15:35:03.928006Z → 15:35:06.518427Z | PASS |
| Final isolated full Rust | `vrun-2dffa869-beff-4da1-91c9-0409591c6bcb` | 15:35:09.191803Z → 15:43:03.963865Z | PASS: 3 filesystem-platform skips |

Every RED/GREEN Rust command was exactly:
`cctl validate run test --queue-if-busy --require-match -- tests/type_async_annotation.rs`.
The final RED restored all four production files to their exact pre-correction
hashes, including the model's unrelated accumulated changes. The Rust test and
all 66 TS/JSON fixture inputs stayed identical between this RED and GREEN.
Documentation/README and the dedicated harness's extra observer assertions were
edited during RED; none is a Rust execution input. The final GREEN, both
compatibility commands, final lint/format and final full Rust each have empty
input-change lists in their timestamped receipts.

The explicit harness batch contains only the dedicated annotation oracle and
`type-native-async-returns-oracle`, `type-native-checked-promise-oracle` and
`type-native-promised-recovery-oracle`. The Rust batch contains
`type_async_annotation`, `type_async_returns`, `type_checked_promise_factory`,
`type_promised_recovery`, `type_signatures`,
`type_signature_summary_continuation` and `flow_consumers`. No shared observer
bytes changed, so no additional observer suite was required. No changed-scope
harness sweep or blocked switch oracle was run.

The first full Rust run also passed (`vrun-d6a42d71-64c5-44b8-b417-b11a3560ea22`,
15:22:20.750129Z–15:30:28.659343Z). Subsequent lint found the unused `TypeView`
import left by extracting Promise identity. Removing that import is the only
source difference between the compatibility/first full runs and final full
Rust. The latter was deliberately repeated to bind acceptance to final bytes.
The initial format check required two line wraps; it changed no assertions or
semantics. All failed and superseded receipts remain available.

Both full runs reported these exact three platform skips, not new exclusions:

```text
SKIP a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command: the file system refuses names that are not UTF-8 (Illegal byte sequence (os error 92))
SKIP a_working_directory_that_is_not_unicode_is_unsupported_input: the file system refuses names that are not UTF-8 (Illegal byte sequence (os error 92))
SKIP an_included_file_without_a_unicode_name_is_unsupported: the file system requires Unicode names
```

The tests are respectively in `src/cli/editing.rs`, `tests/navigation_cli.rs`
and `tests/reference_loading.rs`. Registered commands ran serially, without an
overlapping build of this target. No validation response was spilled; the
registered terminal output is retained verbatim in the named receipt folders.

### Hash binding

| Identical RED/GREEN input | SHA-256 |
| --- | --- |
| tests/type_async_annotation.rs | 1652c3c60ecfad43b808564080d514c994055398518331b13aa2e951825a9e08 |
| expected-types.json | 7f177c250aa05d186ac70da471762ddbf959c1ae5db57f2d72087c33e664ca71 |
| expected-members.json | 4afae18be696c66faa28c09e381ebba0b34bc8c8b4a67e713f5d30a9e4d57d18 |
| product-failures.json | d1af02bec9f282061b895fbafab439c8d11aa69e6fc0e90f0910c7fdde0d261f |

The pre-correction signature owner is
`570585f7f2fadf362a7087702c3917dcd004ad009b1776c351d145ee8c814024`.
Complete per-file source/fixture snapshots, final native capture hashes and
receipt hashes are retained under the receipt root; they are not replaced by
these selected hashes. `invariant-audit.json` checks the native sequence order,
absence of early admission/discard/fallback/body-demand calls, generator branch
preservation and all 67 identical Rust/TS/JSON RED/GREEN inputs.

`preservation-final.json` compares every pre-existing tracked/nonignored file
with the initial snapshot: only the four intended production files and the
current flow-plan status may differ. It also verifies the unrelated portion of
`model.rs` by removing only this increment's new owned operation. The 176-file
protected inventory (C-N1 attempt-01, frozen corpus manifests/native captures and blocked
N8c assets) remains unchanged. A further comparison against C-N1's prior
preservation inventory checks 95 C-N0/N9 historical receipt files unchanged.
Original goldens, comparator thresholds, distribution surfaces and shared
oracle/partial transport files are unchanged. There was no corpus measurement,
copy, rebuild, commit, merge or release. The corpus source tree was not
rehashed here; its earlier verification remains historical, and only the
reported source ranges were read. HEAD remains
`1d203535f29620e7c2c131ac127fafcad05e519f`.

### Process cleanup

The final audit found two orphaned `target/debug/tsparse --references-serve`
processes for disposable `tsparse-references-…/child/tsconfig.json` projects,
started during the two full-suite windows. `--references-stop --project` with
each process's exact configuration spelling returned `no service`; it did not
stop those processes. After verifying both PID/command identities, cleanup
sent SIGTERM and confirmed their exits. `service-cleanup.json` retains exact
commands and timestamps; `process-audit-before-cleanup.json` and the final
empty `process-audit.json` distinguish manual cleanup from automatic teardown.
No task process or validation run remains. This increment does not repair the
unrelated test-service cleanup behavior.

### Remaining gates and review handoff

The owner reports that round-one blocking Opus 5.5 xhigh review passed. The
documentation-only advisory follow-up is recorded below; no fresh review of
that prose is claimed. The owner
should handle contextual JSX reason classification and member-specific
performance diagnosis as separate increments. A later separately labeled
C-N1 attempt must still satisfy every original gate, including exact ranges,
JSX-only omission policy, unchanged 1.5× warm timing thresholds, Q5 and settled
footprint. The two minimal member witnesses cannot certify the full corpus.
Part V remains stopped under the selected C-N1a contract and failed C-N1 gate.

This proof does not implement generator annotation/inference, measure internal
checked-awaited return phases, test a new resource boundary, or replace the
existing display owner's truncation proof. The small diagnostic displays do
not exercise `noErrorTruncation` cutoffs; the existing owner still receives that
option. The annotation-error fixture exercises native `isErrorType` through an
unresolved alias; the existing model's separate intrinsic error sentinel is not
a newly isolated fixture here. No global project/body checking was added.
Maintained agent guidance was checked: no concrete public statement became
stale, so no generated command documentation or plugin version was changed.

### Round-one review advice

- `run-bf1d92ab-9582-4e3d-b2be-a5d0a13490da.async-annotation:round:1:reviewer-1:1`
  — **addressed** by naming the two remaining equivalent identity checks in
  the owner discussion above and narrowing its consolidation claim. Production
  routing is left to a later identity-owner cleanup, as the advisory permits.
- `run-bf1d92ab-9582-4e3d-b2be-a5d0a13490da.async-annotation:round:1:reviewer-1:2`
  — **deferred**: optional rows for intrinsic `errorType` (for example, bare
  `Promise`, TS2314) and recovery acquired by quiet awaiting on a different
  target (for example, `Other<Missing>`) should be evaluated in a later focused
  proof extension using fresh pinned-compiler requests and public assertions.
  Neither is claimed here. The existing annotation-error row proves the
  alias-bearing variant; the display row acquires recovery during diagnostic
  display, not quiet awaiting. The reviewer confirmed the existing two
  error-typed annotation reads and two error-typed `tail` reads support the
  current multiplicities. These optional additions are not acceptance blockers
  for the bounded correction.

This follow-up changes only this evidence document and current plan status.
No behavior changed, so no new TDD cycle or compiler/Rust rerun was needed.
`receipts/review-advice-01` records before/after hashes and the whitespace check;
the earlier validation receipts retain their original byte bindings. The
charter's `honest-proof`, `bounded-correction` and `preserve-gates` invariants
continue to govern these limits; C-N1 and Part V remain gated.
