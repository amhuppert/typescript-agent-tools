# Contextual JSX failure classification: C-N1b

C-N1b preserves the existing `jsx_typing_required` reason when a demanded
contextual dependency reaches deferred JSX typing. It adds no JSX typing and
establishes no new corpus or performance result. The failed C-N1 attempt-01
and stopped Part V remain governing gates. C-N1a's annotation result and its
separate identity/proof follow-ups are unchanged.

## Owner and interface decision

The operating envelope is the existing local, single-operator CLI and
per-configuration service on macOS/Linux, with demand-driven semantics and
explicit unsupported dependencies. This correction adds one typed field to
an existing internal recipe; it needs no service protocol or general
contextual-typing framework.

Applying the Ousterhout skill proportionately, two alternatives were compared:
retain the complete decision in `Source::reference_context`, or classify the
pending dependency again in `Evaluator::contextual_type_completion`. The latter
would make the evaluator reconstruct syntax knowledge from a parent range or
message and keep another copy of the JSX/non-JSX distinction. The source
already knows the native parent kind, exact parent token span and message.
`Pending { location, reason, message }` keeps that decision complete and makes
the evaluator a lossless consumer. No caller has new setup obligations.

The source comment names native `getContextualType` and distinguishes the
product's documented refusal from native contextual typing. The only producer
is its `pending` closure. Its JSX arm supplies `JsxTypingRequired`; yield,
decorator and import-attribute arms supply `UnsupportedSemanticForm`.
`contextual_type_completion` forwards all three fields unchanged. The recipe
remains inert until dispatch, preserving the evaluator's guards before failure.

`spread_contribution` is the other recipe reader. It asks Q5's distinct
structural question, follows forwarding/spread recipes, and stops at a recipe
with its own context. Its wildcard behavior is unchanged; actual contextual
acquisition still uses the evaluator above. The JSX expression-result gate in
`source.rs` and attribute-role gate in `reference_symbols.rs` answer different
questions and retain their owners. The latter still runs **after** the
containing-call prelude. `gaps.rs` still owns admission and wire spelling.

The two-file semantic diff preserves InWith-before-frame-before-recipe
precedence, active-frame lookup, invocation flags, request/cache identities,
source ranges, messages, native sequencing and final admission. It neither
moves a gate nor substitutes a recovery value. No message-text matching,
downstream JSX-kind switch, failure fallback, cause filtering or new reason
was added.

## Corpus linkage and public proof

The frozen C-N1 report names the native occurrence
`TasksSection.tsx:309:38–309:56`, the `maxCollapsedHeight` attribute in
`<CollapsibleText maxCollapsedHeight={100}>` with a CompactMarkdown child.
The unsupported cause has parent range `207:11–418:14` and exact message
`native contextual JSX acquisition requires excluded JSX typing`. Its generic
reason was correctly rejected by the unchanged JSX-only comparator. Only the
relevant source excerpts and attempt-01 range assessment were inspected.
`receipts/corpus-read-identity.json` records the source-file hash; this is not
a fresh whole-corpus identity bracket or checkpoint.

`fixtures/types/native-contextual-jsx-gaps/member.tsx` retains the nested JSX,
`tasks.map` callback, CollapsibleText attribute and CompactMarkdown child.
`selected_reference_symbol` executes the enclosing-call signature prelude
before its ordinary JSX attribute-role gate; the contextual dependency is
therefore exposed at the attribute candidate. The new native golden has five
occurrences in one group. The product retains exactly the declaration and
ordinary property access and reports three JSX gaps. The nested gap remains at
`8:29–8:47`; its sole ordered cause remains at `7:15–9:6`. Two simple JSX
attributes remain controls with their distinct attribute-role message and no
secondary causes. Native membership never converts an excluded location into
a proven match.

The dedicated `tests/contextual_jsx_gaps.rs` asserts the complete serialized
reference result, including group boundaries, roles, locations, selection,
filters, coverage, messages, ordered causes and absent omission metadata. The
same Project receives repeated requests. Type failures assert the complete
public semantic error kind/reason/message/path/position and empty ordered
causes/omission metadata in summary, depth-zero expansion and repeated summary
requests. Successful controls compare native summaries and successful outcomes;
they do not assert unbounded graph expansion. The minimized gap chains contain
one secondary dependency each; the existing 16-cause cap and longer-chain
ordering are not newly exercised.

Q5 checks both the default target-key universe and all literals. An ordinary
Options construction remains the sole site. The JSX options object remains a
gap with a separate JsxExpression parent cause. All-literals also examines a
JSX spread object whose native context is Props, not Options: it remains a gap,
never an invented Options construction. The native contextual identities and
literal ranges are frozen independently of these product exclusions.

## Compiler evidence and bounded parent matrix

The dedicated oracle calls the existing `pinnedGoSource`, `compilerHookOracle`,
`typeOracle` and `memberOracle` facilities. Pristine source identity is release
`typescript/v7.0.2`, commit `2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, under
`/Users/alex/github/typescript-agent-tools/.cache/typescript-go-7.0.2`.
`pinnedGoSource` verifies the release/HEAD, tracked cleanliness and extra build
inputs. No shared observer, compiler source or partial N8c transport changed.
These are ordinary requests, not blocked native experiments.

The native `getContextualType` source first checks InWith, then
`findContextualNode`, then dispatches the parent. Native dependencies justify
the deliberate exclusion; TypeScript itself emits none of the product reason
vocabulary. The three new `expected-*.json` files retain exact native type
summaries/errorType flags, demanded diagnostic codes, member groups/candidates
and construction contexts/ranges. Raw requests and answers are retained in
`.cc/temp/c-n1b/native`. The dedicated harness checks public API/hook type
agreement and member origin/candidate agreement on every run.

| Parent family | Native operation | Final public evidence and limit |
| --- | --- | --- |
| JsxExpression | `getContextualTypeForJsxExpression` | Generic union-constrained read and parentheses/non-null forwarding produce the contextual JSX refusal; nested member prelude and Q5 options-object requests also expose it. |
| JsxSpreadAttribute | `getContextualTypeForJsxAttribute` | Generic union-constrained read and Q5 all-literals spread context produce the contextual JSX refusal. The native spread read reports TS2322 but a valid type; diagnostics alone do not define product admission. |
| JsxAttribute | `getContextualTypeForJsxAttribute` | A string initializer's public selection is refused before context; an element-valued attribute's containing variable reaches the existing JSX result gate. Neither control proves this Pending arm ran. |
| JsxOpeningElement | `getContextualJsxElementAttributesType` | Tag read returns its native callable type without generic-context demand. Independently, `reference_has_context_role` excludes tag names; this is not pending-branch coverage. |
| JsxSelfClosingElement | `getContextualJsxElementAttributesType` | Same successful tag control and source-order limit as opening elements. |
| YieldExpression | `getContextualTypeForYieldOperand` | Generic read reaches the existing contextual yield refusal with the generic reason and exact yield position. |
| Decorator | `getContextualTypeForDecorator` | Generic union-constrained decorator read reaches the contextual decorator refusal with its unchanged generic reason/position. |
| ImportAttribute | `getContextualImportAttributeType` | Literal-string selection is refused before contextual evaluation; no claim of reaching this Pending arm. |

The ImportAttribute and attribute-string **ordinary native type-position
requests** return `any` with `errorType: true`. They do not establish successful
contextual types; the pinned source establishes their separate native parent
operations. Expanding public syntax selection or implementing JSX attributes
just to reach those arms would exceed the charter's classification-only scope.
No internal traversal is inferred merely from a shared failure message.

Healthy controls include a concrete number read inside JSX (no generic context
demand), a generic read with absent context, and an assertion that supplies its
own supported context before outer JSX. Parentheses/non-null forwarding retains
the original JSX parent location. Ordinary member uses and simple attribute
exclusions prove that the changed reason neither invents matches nor changes
the prelude/role-gate order in the minimized witnesses.

All rows use strict checking and JSX preserve; decorators use the modern
(default) mode. The parent switch has no compiler-option split. This increment
does not measure legacy decorators, alternative JSX runtime modes, InWith or
active-frame precedence independently, nor every created-node/cache acquisition
path. The guards are unchanged by exact diff audit; the existing contextual
compatibility suites remain the broader controls. This matrix is bounded
classification/public-reachability proof, not full JSX/contextual conformance.

## RED, GREEN and delivery

Production was unchanged while the fixture and public assertions were built.
The first native capture intentionally compared against empty **new** expected
files, then those ordinary compiler results were frozen and the dedicated
oracle passed. That capture mismatch is not the behavior RED. No old golden was
recaptured.

Early Rust REDs also exposed overstrong test assertions about depth-zero graph
truncation and callable graph labels. Those unrelated assertions were removed;
public successful summaries/outcomes remain exact. No native expectation was
changed. The final pre-correction RED has ten passing controls and six failures,
all at the intended JSX reason. Its explicit final member assertion shows
`unsupported_semantic_form` versus expected `jsx_typing_required`. The first
GREEN uses byte-identical Rust assertions and TS/JSON expectations; only the
two semantic owners changed. All 16 dedicated tests pass.

The dedicated delivery test uses `Fixture::copy_from_repository` and `Service`
with a private runtime directory and disposable configuration. Both direct and
actual service CLI paths execute JSON and text member requests. It asserts
exit 1, empty stderr, complete parsed JSON, exact text and byte-for-byte
path equality. Service PID/build/generation remain stable across formats; it
stops the exact task endpoint and checks absent status and removed
fixture/runtime before output assertions. This adds no timing measurement or
service capability. Registered successful test output is summarized by the
wrapper; the public assertions, not an inferred success from command launch,
are the delivery proof.

The first compatibility Rust batch found one stale product assertion in
`tests/constructs.rs`: `view.tsx:5:33–5:60` still expected the generic reason.
Only that expected reason changed to `JsxTypingRequired`. Its existing native
golden identifies the literal's `View` context and construction; that golden,
the fixture, range, other gap reasons and unrelated accumulated test changes
remain byte-preserved. This is the same correction already pinned by the new
Q5 RED/GREEN, not another capability or recaptured native expectation. The
first full suite then found the same stale classification in the construction
CLI summary: two generic gaps became one JSX gap and one generic gap, beside
the unchanged overload-recovery gap. Only that summary expectation changed;
its focused CLI check and the final full suite cover the revised bytes. Both
failed compatibility/full receipts remain preserved.

Validation receipts are under `.cc/temp/c-n1b/receipts`. Every command has
UTC start/end, exact argv, terminal output, and before/after SHA-256 snapshots
of tracked and nonignored untracked inputs. Commands ran serially. No other
build overlapped full Rust.

| Check | Run | UTC start → end (2026-10-27) | Result |
| --- | --- | --- | --- |
| Dedicated ordinary compiler oracle | `vrun-c431cdbf-f5a6-47de-a883-8884fe1b6f40` | 16:24:41.334788Z → 16:24:56.272586Z | PASS: 3 tests, 0 skips |
| Final public assertion RED | `vrun-b3e6e70e-3445-4fbe-ae2c-f3405f31e60b` | 16:27:48.592192Z → 16:27:56.159130Z | Expected FAIL: 10 pass / 6 wrong-reason failures |
| Identical-expectation GREEN | `vrun-98b857fb-ed68-41d7-a1fe-5e1a515bc18f` | 16:29:02.090655Z → 16:31:08.851340Z | PASS: 16 tests, 0 skips |
| Registry reference generation | `generation only` | 16:32:11.994474Z → 16:32:41.031757Z | PASS: generation-only exception |
| Explicit harness compatibility | `vrun-a9936caf-ba7c-4ab1-8b98-07bd4731f4f1` | 16:33:09.679681Z → 16:33:24.239402Z | PASS: 5 files / 13 tests, 0 skips |
| Explicit Rust compatibility | `vrun-e577e4f8-22a7-43e4-9816-3fadc79d3aa7` | 16:36:55.468555Z → 16:37:04.302213Z | PASS: 7 files, 0 skips |
| Additional construction CLI compatibility | `vrun-f20210fe-30fe-44ce-b604-faf838aeab3a` | 16:50:37.397612Z → 16:50:41.364740Z | PASS: 1 file, 0 skips |
| Final format | `vrun-57082d95-9ac4-4818-aa85-266cf21d9a1b` | 16:51:18.340330Z → 16:51:21.294623Z | PASS |
| Final lint | `vrun-7fd938b2-81bd-4101-ada2-6663b8f3b83b` | 16:51:24.947159Z → 16:51:28.933180Z | PASS |
| Final isolated full Rust | `vrun-d4676050-ded7-44ed-91ba-2360f6f2868b` | 16:51:32.318522Z → 16:56:23.176561Z | PASS: 3 established platform skips |

Both final RED/GREEN commands were exactly:

```sh
cctl validate run test --queue-if-busy --require-match -- tests/contextual_jsx_gaps.rs
```

The harness batch explicitly names the dedicated contextual JSX oracle,
`type-native-jsx-member-gaps-oracle`, `type-native-jsx-partial-oracle`,
`type-native-contextual-recovery-oracle`, and `native-corpus-comparison`.
The Rust batch explicitly names `contextual_jsx_gaps`, `member_jsx_gaps`,
`type_contextual_recovery`, `member_contextual_seed`, `type_presentation`,
`constructs`, and `cli_registry`. Full Rust used
`cctl validate run test --queue-if-busy --scope full`. Format/lint used their
registered commands. There was no changed-scope harness sweep.

The reference generator ran alone with the authorized exception
`cargo test --test cli_registry -- --ignored write_reference`, followed by
registered registry validation in the Rust batch. Earlier capture, RED, format
and stale-assertion compatibility receipts remain present as superseded evidence.

Full Rust reported exactly these existing filesystem-platform skips:

```text
SKIP a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command: the file system refuses names that are not UTF-8 (Illegal byte sequence (os error 92))
SKIP a_working_directory_that_is_not_unicode_is_unsupported_input: the file system refuses names that are not UTF-8 (Illegal byte sequence (os error 92))
SKIP an_included_file_without_a_unicode_name_is_unsupported: the file system requires Unicode names
```

No validation response required an oversized artifact expansion.

| Source / immutable proof input | SHA-256 |
| --- | --- |
| Pre-correction `src/project/semantic/source/narrowing.rs` | `d20f2218dc65e0ddb87910a60d3d3cada5d9cbd0ed7003558d7af80df7e25779` |
| Pre-correction `src/project/semantic/evaluation/contextual.rs` | `468c6500e65f8d68afa71bb0d405937666f3d874c8f645be216171e76de13c73` |
| Corrected `src/project/semantic/source/narrowing.rs` | `e575a2227b3c58d6d8c74e5f9c765602c3f06fdcb6d363c2e7317d769f6168fe` |
| Corrected `src/project/semantic/evaluation/contextual.rs` | `227b38104dd4d420b7d8d7686169672c20266bad50f3abafcb4cd80e5b49f401` |
| `tests/contextual_jsx_gaps.rs` | `63ce7f29c244f37ee548aaf0e2267b1f3da0589f5cb7b5df2ef8d1599b264c0d` |
| `fixtures/types/native-contextual-jsx-gaps/member.tsx` | `e46d68122ac1a3fd2f2a0c0a0bca55788de895a867e4d949757e038477020462` |
| `fixtures/types/native-contextual-jsx-gaps/expected-types.json` | `e99b26a05003763fa316bd265700d8536deb49bf71cb819c7f267e8432df9c63` |
| `fixtures/types/native-contextual-jsx-gaps/expected-members.json` | `3e30e56c64ebf16d8e4e728d644ab55fa076a89c277b5df3608ea0fa877ae4a5` |
| `fixtures/types/native-contextual-jsx-gaps/expected-constructs.json` | `8dc74db30863f6ed798695f8ed30a224f1cb98b46d8303b487f5780dc0cae476` |

`red-green-binding.json` verifies all 35 Rust/TS/JSON proof inputs identical
between final RED, GREEN and final bytes, and all production source identical
to the initial snapshot at RED. `final-source-hashes.json` retains the complete
affected-source/proof inventory. `full-validation-binding.json` verifies every
source/test/oracle and TS/JSON fixture input it inventories, plus the generated
CLI reference, still matches the final full run. Evidence, current plan status
and the fixture README's reachability prose were finalized afterward; these
publication-only changes have no behavior to test first. The 19 raw native
evidence files have their
own `native-capture-hashes.json`; these selected hashes do not replace it.

## Preservation, cleanup and remaining gates

`preservation-final.json` compares every pre-existing tracked/nonignored file
against the initial snapshot. Only the two semantic owners, registry and
required guidance surfaces, the existing Q5 reason and CLI summary expectations,
and current plan status differ. Reversing this increment's guidance, generated-reference,
compatibility-test and plan edits restores their exact initial hashes, keeping
all unrelated accumulated work. The semantic files' exact two-file increment
is separately checked against the first GREEN diff.

The initial 230-file protected inventory and inherited 176-file manifest/native/
blocked-work inventory remain unchanged. A further comparison checks 75
C-N0/N9-retirement historical entries against the C-N1 preservation inventory.
The read TasksSection file is unchanged. Original/local frozen corpus and
remapped inputs were not rebuilt or measured; earlier full corpus identity
verification remains historical. Old fixtures/goldens, comparator policy and
thresholds, C-N0/C-N1/N9/C-N1a records, shared oracle/transport bytes and blocked
N8c assets are unchanged within those explicit inventories.

`invariant-audit.json` checks the single pending producer, all grouped JSX and
three generic arms, direct reason forwarding, unchanged InWith/frame order,
unchanged distinct result/attribute/gap owners, identical proof inputs, and
protected artifacts. `service-cleanup.json` records the post-suite process
audit and task-owned cleanup; no task service or test child remains. Each full
suite left one child-configuration service from `tests/project_cli.rs` after
its private runtime directory was removed. The scoped stop reported no service;
cleanup then verified each PID, exact disposable configuration and executable
identity, sent SIGTERM, and confirmed exit. PIDs 73182 and 88001 and the complete
commands/timestamps are recorded in the receipt. This is explicit cleanup of
this task's processes, not a fix to the separate test-service lifecycle issue.
HEAD is still `1d203535f29620e7c2c131ac127fafcad05e519f`; this increment and all
accumulated work remain uncommitted.

Guidance in the maintained plugin skill, shared agent block, COMMANDS and the
registry-derived CLI reference consistently names demanded contextual JSX as
`jsx_typing_required` and distinguishes excluded gaps from proven matches.
Other unsupported reasons and whole resource/internal failures remain distinct.
Only registry prose changed; no new flag, exit/channel, cap or operation was
introduced. Documentation-only edits have no new behavior to test first; the
existing registry drift/contract tests validate the generated reference. The
plugin scope/version and generated Codex package are unchanged.

C-N1 remains FAILED, with five warm-member timing breaches, Q5 and settled
footprint blocked, and Part V stopped. The next owner-selected work is
member-specific performance diagnosis. A later separately labeled C-N1 attempt
must still satisfy every original correctness/range, JSX-only omission,
1.5× timing, Q5 and footprint gate. The minimized proof cannot certify the full
corpus. No JSX/yield/decorator/import-attribute typing, identity cleanup,
annotation proof extension, member optimization, corpus rerun, Q5 measurement,
N8c experiment/transport change, Part V work, commit, merge or release occurred.
The owner reports round-one blocking Opus 5.5 xhigh review passed. The following
advice dispositions refine documentation only; no fresh review of these prose
changes is claimed.

## Round-one review advice

Advisory IDs below share the prefix
`run-128c5f7d-a312-4b85-aa5f-88216d11e479.contextual-jsx:round:1:reviewer-1:`.

**1 — addressed: dormant JSX failure sites.** The owner map above covers the
changed recipe and the reachable exclusion gates. Three other JSX-related
generic failures were omitted from that map. They answer separate questions
and remain unchanged:

| Existing owner/site | Generic failure message | Dormant prerequisite |
| --- | --- | --- |
| `evaluation/contextual.rs::apparent_contextual_type_completion` | `native JSX contextual discriminant selection requires the JSX producer` | A union contextual type for a captured `JsxAttributes` node; this requires unimplemented JSX checking or a JSX-argument context frame. |
| `evaluation/relations/reporting.rs` intrinsic relation elaboration | `native JSX intrinsic relation elaboration is pending` | A source with `ObjectFlags::JSX_ATTRIBUTES` and an intersection target. |
| `evaluation/relations/excess.rs` JSX suggestion | `JSX suggestion requires an exact native symbol name` | JSX-attributes excess-property handling and a symbol display that cannot be decoded as an exact UTF-8 name. |

The latter two use `relation_pending`, whose reason is
`UnsupportedSemanticForm`. A source search finds the `JSX_ATTRIBUTES` flag
definition and consumers but no product producer. The review's dormancy
assessment is therefore a source-based reachability limit, not a newly exercised
public branch. A later JSX implementation owner must revisit classification at
these distinct owners before making them reachable, preserving exact-name
failure semantics and the maintained JSX exclusion contract. This increment
does not broaden the contextual recipe owner to absorb those questions.

**2 — deferred: decorator/yield reason policy.** A later owner-selected
classification decision may consider `DecoratorTypingRequired` and
`GeneratorInferenceRequired`, with public RED/GREEN evidence for any change.
For C-N1b, the charter's `classification-only` invariant explicitly requires
the non-JSX pending recipes to keep `UnsupportedSemanticForm`; their current
final-query controls and production bytes remain unchanged.

**3 — addressed: shared guidance heading.** Added `Semantic Results and
Failures` before the existing type, JSX and summary contract paragraphs in
`SHARED_AGENTS_BLOCK.md`. Issue-reporting instructions now end before those
paragraphs. Their wording and all operation summaries are unchanged.

**4 — declined for this increment: whole Q5 result comparison.** The
representative Q5 test already compares the outcome, complete coverage with
ordered causes and omission metadata, and all sites across default/all/default
requests. Selection, project, alternatives and filters are not compared as a
whole serialized result; this remains an explicit proof limit. The reviewer
found the existing representative case sufficient. Adding assertions for those
unchanged fields would not further distinguish this classification correction,
so the dedicated test and its identical-expectation RED/GREEN remain intact.

This advice pass changes only this evidence, the current C-N1b plan status and
the shared heading. It adds no behavior to test first. The review-advice receipts
compare all pre-existing worktree file hashes and the 5,910 inputs bound to the
final full Rust run, and check whitespace with `git diff --check`. Runtime,
tests, native expectations, generated CLI reference and historical records are
unchanged; the existing validation receipts continue to apply to those bytes.
All four charter invariants remain intact: the semantic owners and classification
are byte-identical, the public proof is unchanged, and no historical or later
gate is advanced by these documentation refinements.
