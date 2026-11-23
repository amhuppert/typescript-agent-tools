# Capability F V2 evidence

V2 adds the dynamic soundness oracle of [plan task V2](flow-plan.md#v2-the-dynamic-soundness-oracle):
`tools/value-flow-oracle.mjs`, its test `tools/value-flow-oracle.test.mjs`,
observation metadata beside the V1 `basics` fixture, and two new authored
fixture areas, `calls` and `partial`. It is implemented and uncommitted above
`1d203535f29620e7c2c131ac127fafcad05e519f`, on top of accepted V1
([V1 evidence](value-flow-v1-evidence.md)). It passed its blocking review
(round 1, no blocking findings). The review's optional advice was then
addressed or assigned ([review advice](#review-round-1-advice)). Those
post-review changes are validated on their final bytes
([receipts](#red-green-and-final-validation)) but were not themselves
re-reviewed. The approved [acceptance policy](flow-acceptance-policy.md) and
Alignment version 2 authorize it. Nothing was committed, merged or released.
C-N1 and Capability F remain incomplete. V3 is next.

## Scope and operating envelope

This is a test-harness increment. It changes no production semantics. All 728
Rust and build files and 11 of the 12 other files in V1's accepted final
manifest (`.cc/temp/value-flow-v1-continuation/round3-manifest-final.json`,
SHA-256 `c2d26eda…`) are byte-identical to it. The twelfth file is
`fixtures/value-flow/basics/README.md`, which V2 may update. The identical
files include basics' `main.ts`, `live.ts`, `other.ts`, `tsconfig.json` and
`expected.json` (`a03aa138…`), and `docs/value-flow.md`, the registry
references, the skill, the shared agent block and the plugin manifest. No
CLI operation, flag, output, exit code or service behavior changed, so no
distribution surface needs an update.

Envelope: the author's local harness. It runs one finite set of
repository-authored fixtures (`FIXTURES`: `basics`, `calls`, `partial`), one run
at a time, in disposable temporary copies. The runner has no project argument
and never executes corpus or user input. The exported `runOracle({ fixtures })`
accepts fixture directories so the test can run altered copies of authored
fixtures. Each directory must carry the authored `observations.json`,
`expected.json` and a `files`-only configuration, and only the sources it lists
are emitted. The only program the harness executes is the emitted copy of such
a fixture, with an empty environment and a 30 s bound.

## Boundary and owners

Following AGENTS.md and the Ousterhout design skill, each decision has one
owner inside the runner, and callers see a single operation (`runOracle`, or
the command) whose report states what was checked:

| Owner | Decision it hides |
| --- | --- |
| `readFixture`, `instrument`, `analysisCopy` | The authored observation contract: exact whole-line anchors, slot bindings, the `{tag: "NAME"}` origin form and tag uniqueness, insertion of slot comments, the recorder import and observation lines, and the analysis copy's integrity guards. |
| `analysisProject`, `sameSpan`, `sameUnknown`, `compareRuntime`, `compareStatic` | Exact identity: every answer location becomes a canonical span (file, start, end) through the slot-comment offsets. A slot answer's root, origins, unknown sites and witness steps are compared as spans or as `[file, kind, snippet]` triples of canonical text. |
| `dependencies`, `run`, `execute`, `ask` | Missing versus bad tools, bounded processes, emit diagnostics, Node execution and the CLI answer's validity. |
| Reused: `semanticCompilerVersion`, `lineStarts`, `position` (`tools/semantic-oracle.mjs`) | The TypeScript 7.0.2 native pin, line breaks (CR, LF, CRLF, U+2028, U+2029) and one-based UTF-16 positions. The runner splits lines with `lineStarts` and converts offsets with `position`; the inverse is the existing `starts[line - 1] + column - 1` idiom. |

Alternatives considered:

- **Module form at run time.** Option A was CommonJS emit with
  `--module commonjs`, which Node resolves without help but which changes the
  fixture's configured module system. Option B was the fixture's own ESNext
  emit, with a five-line resolve hook (`module.registerHooks`) that adds `.js`
  to extensionless relative specifiers, as the fixtures' bundler resolution
  allows. B was chosen: the executed program is exactly what the analyzed
  configuration emits.
- **Checking during emit.** `--noCheck` was not needed. Emit runs the full
  checker on the execution copy, with a declaration of the recorder so its
  import resolves. A fixture declares its exact diagnostic codes. All three
  declare only TS2318, the missing global types under `noLib`. Exit status 2
  with exactly those codes, an empty stderr, and every source emitted are
  required; anything else is an `emit` failure.
- **Removal from the execution copy.** Option A removes the lines at the
  recorded positions where they were inserted; option B removes lines by
  grammar and guards the result. B was chosen, as the plan specifies: a
  canonical line that looks like an observation is then caught, not silently
  preserved or dropped.
- **Tag to origin.** An authored table of origins would add a second owner
  that could drift from the source. Instead, the runner derives each tag's
  origin from the source: the one `{tag: "NAME"}` literal. Any other `tag:`
  property and any repeated tag are refused.

## The fixture copy boundary

For each fixture, in a temporary directory:

1. **Authored inputs.** `observations.json` names each slot by its file, an
   exact whole line, and a binding identifier that occurs once on that line. A
   slot may be `returns: true`, which makes it the `--returns` root of a
   function declaration. It lists one or more observation points
   (`after`/`before` an exact whole line, with a `value`). It also lists the
   exact set of tags and untagged kinds the program must hold there; the set
   is non-empty. A partial fixture may declare one located `unknown` per slot.
   An anchor line that appears more than once, a binding repeated on its line,
   a repeated slot, an unknown key, an unknown declared in a complete fixture,
   and a tag without its one authored origin are refused. Sources are decoded
   as strict UTF-8 (no replacement characters).
2. **Execution copy.** The runner adds `/*@slot NAME*/` immediately before
   each slot binding, `import {observe} from "./value-flow-recorder.js";` as
   line 1, and whole lines `observe("NAME", value); // @observe` at the
   observation points.
3. **Analysis copy** (`analysisCopy`). It removes every line equal to the
   import or ending with `// @observe`. Each removed line must match
   `^observe\("NAME", IDENTIFIER\); // @observe$`; anything else, including a
   property read, is refused as a non-bare observation. The number of removed
   lines must equal the inserted observations plus one import. The remaining
   slot comments must be exactly the inserted ones. Removing them must give
   the canonical bytes exactly. Each slot's query position is found from its
   comment in this copy, not from the instrumentation's bookkeeping.
4. **Separation.** The analysis directory holds only the canonical
   configuration and sources (with slot comments). The recorder, its
   declaration, the entry module and the emitted JavaScript live in other
   directories. Every answer must report a universe of exactly the fixture's
   source count (3, 1 and 2).

The Rust tests keep reading the canonical, uninstrumented files. No second
stripping policy or companion copy of basics exists.

## Inventory and results

The final report on final bytes (`.cc/temp/value-flow-v2/final-report.json`,
SHA-256 `98648190…`, after the review advice): 3 fixtures, 17 observed slots,
16 observed slot tags (15 satisfied by their own origin, 1 by the declared
unknown), 2 untagged observations, and 23 static cases. Of those, 15 share
their root with a slot that observed a tag, 2 (`calls` `absent` and `same`)
with a slot that observed only untagged values, which require no origin and
prove nothing about one, and 6 are static-only.

| Fixture | Slot (`--sources` root) | Runtime observation | Satisfied by |
| --- | --- | --- | --- |
| basics | `constant` | A | origin |
| basics | `changing`, after declaration and after reassignment | A, B | origins |
| basics | `fromImport` (live binding) | live-second | origin |
| basics | `resultA`, `resultB` (two-caller identity wrapper) | A; B | own origins |
| basics | `wrapped` (`as`, `!`, `satisfies`) | A | origin |
| basics | `chosen` (conditional) | A | origin |
| basics | `exportedResult` | A | origin |
| calls | parameters `input`, `spare` | request; backup | origins |
| calls | parameter `absent` (argument omitted) | untagged `undefined` | needs no origin |
| calls | local `kept` | request | origin |
| calls | `same = input === spare` | untagged `boolean` | needs no origin; the answer is the `computed` origin |
| calls | `relay.returns` (`--returns` on `relay`, observed on the `return` operand) | request | origin |
| calls | `relayed` (call result) | request | origin |
| partial | `returned = echo(sent)` (external `echo`) | sent | declared unknown `external_code` at `echo(sent)`, witness `escape` at `echo(sent)` |
| partial | `local` | kept | origin (in a partial answer) |

Static-only cases, checked against the frozen projection but not observed at
run time:

- basics: the parameter at `main.ts:8:19`;
- `computed`, `empty` and `absentReturn`;
- the sinks of `first`, with its inclusion and exclusion lists;
- the returns of `identity`.

Inline Rust test programs (`tests/value_flow_*.rs`) are not executed fixtures
and gain no runtime certification. The wrapper's results are observed only as
inclusion of their own caller's origin; cross-caller precision remains V6's.

For the 12 tag-observed `sources` rows whose tags were satisfied by their own
origin, a passing run proves both `answer ⊇ observed` and `answer = expected`.
So those rows of the hand-reviewed projections include every origin observed
on the executed paths. The claim is narrower for three rows:

- the two wrapper rows check inclusion of the own caller's origin, not
  equality;
- `partial` `returned` is satisfied by the declared unknown, so it proves that
  unknown and its witness are present, not an origin.

## Comparison contract

Every query is `tsparse --value-flow --direct --json --project ANALYSIS/tsconfig.json`
plus a selection. An answer is accepted only when all of these hold:

- it is JSON with `operation: value-flow`;
- its outcome is `complete` (exit 0) or `partial` (exit 1);
- `coverage.status` equals the outcome, and `complete` ⇔ no unknowns;
- every result, unknown, step and the root has a location inside the analysis
  copy.

An error document, an unselected answer, an exit status that contradicts the
outcome, or malformed output is a `query` failure carrying the CLI's own kind
and message. The fixture stops there.

**Runtime lower bound** (`compareRuntime`), independent of `expected.json`:

- Each slot is asked about `--at` its binding (plus `--returns` when
  declared) with `--sources`.
- The answer's root must be the slot: a `variable` at exactly the binding's
  span, or for `--returns` a `return` whose span contains the declaration's
  name. Otherwise it is a `runtime` failure, and no tag counts for that slot.
- The recorded tags and untagged kinds must equal the slot's declared sets
  (`coverage` failure otherwise).
- Each observed tag needs a result of kind `object_literal` at exactly its
  origin's span.
- Failing that, and only in a fixture not marked complete whose slot declares
  one, the answer needs an unknown with the same reason, exactly the declared
  site span, and exactly the declared witness steps (names and spans, in
  order).
- In a fixture marked complete, every slot answer must be complete, and no
  unknown can excuse anything.
- Untagged observations are reported and require nothing.
- A run that compares no tagged observation fails.

**Static projection** (`compareStatic`), on the same analysis copy:

- `sources` rows (by `name` or canonical `at`, optionally `returns`): the
  `[file, kind, snippet]` origins must be exactly equal, in order. The outcome
  is `complete` unless the row states otherwise. Any listed `unknowns` must be
  present exactly as declared.
- V1's basics keys keep `tests/value_flow_basics.rs`' meaning:
  - `wrapper_soundness`: the own caller's origin is included, the answer is
    complete, and each result is explained through an `argument` and a
    `return` step;
  - `sinks_first_include`/`_exclude` on `--sinks` of `first`, complete;
  - `returns_identity_origins`: exact origins of `--returns` on `identity`,
    whose root is a `return`, complete.
- Every answer, from either comparison, must state the projection's
  `assumptions` (`closed_project`) and a universe of exactly the fixture's
  sources; a mismatch is an `invariant` failure.
- Unrecognized keys are refused.

**New hand-authored projections.** `calls/expected.json` follows from
ECMA-262 call semantics: argument *i* initializes parameter *i*, an omitted
argument contributes no origin, `===` computes a new value, and `return` passes
its operand to the call. With one caller and no export, every answer is
complete. `partial/expected.json` follows from Part V: a declaration file has
no examined body, so the value of `echo(sent)` is an `external_code` unknown at
the call. Both were authored before any product run on those fixtures.

**Correction disclosed.** The first direct oracle run, with the first-authored
bytes saved in `red-bytes/`, rejected my partial witness
`[initialize "returned = echo(sent)"]` in both comparisons. The product reports
the declared site with the witness `[escape "echo(sent)"]`
(`partial-witness-first-run.txt`). That is V1's documented project-wide effect
envelope ([value-flow guide](value-flow.md)): the external call is a deferred
effect site related directly to every examined slot. Its breadth-first witness
is therefore that one relation, the design's `escape` step at the site. The
initialization route goes through the call's internal value and is longer. My
first authoring overlooked the envelope, which the same fixture's `local` row
already accounted for. This is not a product counterexample. Both declarations
were corrected, and the basis text says what to revisit: when V3–V5 narrow the
envelope, `local` becomes complete and the witness becomes the initialization.
The guide documents the envelope's one-step relation but does not name its
step. So the label `escape` was taken from the product's output, and the
witness label is **product-informed**; after review round 1, the basis text
and README say so. No other expectation changed after a product run.

## Negative controls

Each control runs the real runner and asserts on its final report. They
either alter a copy of an authored fixture, or use a stand-in `tsparse` that
asks the built binary and rewrites its `--sources` documents.

| Control | Input | Required rejection |
| --- | --- | --- |
| Wrong expected origin | basics `constant` expects `{tag: "B"}` | `static` failure for `sources constant` naming both triples; no runtime failure (the lower bound is independent) |
| Missing expected origin | basics `changing` loses `{tag: "B"}` | `static` failure for `sources changing` |
| Observed origin missing from the answer, even partial | stand-in drops `{tag: "A"}` and makes every answer partial with an unknown at its root | `runtime` failures `constant:A`, `changing:A`, `resultA:A`, `wrapped:A`, `chosen:A`, `exportedResult:A`, and a "marked complete" failure for all eight slots |
| Answer about another root | stand-in shifts every `--sources` root by one column | exactly eight `runtime` failures, one per basics slot ("the answer's root is the variable at main.ts:4:8 "onstant", not the slot's binding…"); no tag counts |
| Observed tags differ from the declaration | basics `constant` declares `B` | one `coverage` failure: observed `[A]` where `[B]` is required |
| Observation that never runs | `calls` gains an uncalled `idle(unused)` with an observed slot | one `coverage` failure: observed `[]` where `[request]` is required |
| Fixture program fails | `calls` ends with `throw request;` | one `execution` failure: `node exit 1`, with the thrown value |
| Declared witness missing | stand-in replaces the unknowns with an unrelated one (still partial, non-empty) | `runtime` failure `returned:sent` naming the declared unknown; `local` still passes |
| Witness altered | stand-in changes every unknown's reason, site start, step names, or path length | the same `returned:sent` failure for each |
| Partial without unknowns | stand-in empties the list | `query` failure: malformed answer |
| Non-bare observation | `constant` observed as `first.tag` | `instrumentation`: removed line 6 is not a bare-identifier observation; nothing emitted or executed |
| Extra removed line | canonical `main.ts` gains `observe("constant", first); // @observe` | `instrumentation`: removes 11 lines, inserted 10 |
| Duplicate tag | `other.ts` carries `{tag: "A"}` | `instrumentation`: origin tag "A" appears 2 times |
| Ambiguous anchor | canonical `main.ts` repeats `const constant = first;` | `instrumentation`: anchor line appears 2 times |
| Wrong pin | native prints `Version 7.0.1` | `dependency` failure via `semanticCompilerVersion` |
| Denied access | tsparse without execute permission | `dependency` failure (EACCES) |
| Signal | tsparse kills itself | `dependency` failure: signal SIGKILL |
| Timeout | tsparse sleeps; 300 ms bound | `dependency` failure: timed out after 300 ms |
| Malformed output | tsparse answers `not json` | `query` failure: not a JSON document |
| Failed query | tsparse answers an `Internal: boom` error document, exit 2 | `query` failure: `exit 2: Internal: boom` |
| Absent tsparse, unset or absent native | missing path / no variable | report `unavailable` with the reason, no fixtures and no failures; the command exits 2 |
| Test-mode skip | a child `node --test` of this file with tsparse missing | seven tests `# SKIP no tsparse at …; build it or set TSPARSE`, `# pass 0`, `# fail 0`; the child must not inherit `NODE_TEST_CONTEXT` |

No case of bad, refused, malformed or failed input yields `passed`,
`unavailable` or an empty comparison. The child run's skips belong to the
child process. The parent's registered run reports 0 skipped. Strict mode
(`HARNESS_REQUIRE_COMPILERS=1`) is compatible by construction: the only skips
are for absent dependencies, with the runner's reason, and strict mode fails
them. No strict-mode run is claimed here.

## RED, GREEN and final validation

All receipts are under `.cc/temp/value-flow-v2/`, with UTC timestamps.

| Step | Run | Result |
| --- | --- | --- |
| Rust precondition, which builds and verifies the accepted CLI: `tests/value_flow_basics.rs` | `vrun-9be3c880-5b7d-47cc-8f22-a7dc3eea2b93`, 18:08:07–18:08:12Z | passed, 0 skipped (`precondition-rust.txt`); `target/debug/tsparse` `b2f7131c…`, unchanged through the final run |
| RED against a minimal importable scaffold | `vrun-e4de9353-a340-4bf3-a82d-cb265a971e72` | all 7 tests failed on behavior assertions: exit 1 instead of 0, empty failure lists instead of the controls, `failed` instead of `unavailable`, no child skips (`red.txt`; bytes and hashes in `red-bytes/`, manifest `039adcf0…`) |
| Direct oracle run, first-authored partial witness | tool run, not a check | rejected, as recorded above |
| First GREEN attempt | `vrun-f00ddc55-a4a4-4a63-bbe3-cef4cc0b1381` | 5 passed, 2 failed on test-side defects: an emptied unknown list is a malformed answer, rejected earlier as a `query` failure; and the child inherited `NODE_TEST_CONTEXT` (`green-01.txt`) |
| GREEN | `vrun-301588ec-e9fa-4567-a8a3-7c3e18de8ac3`, then `vrun-d03ab37d-4f0a-499a-8605-a9c2c272bfe7` | 7 passed, 0 skipped (`green-02.txt`, `green-03.txt`) |
| Submitted candidate, final bytes before review | `vrun-c4073e69-e6d6-46ad-8817-ce435ee36377`, 18:36:11–18:36:22Z | 7 total, 7 executed, 7 passed, 0 skipped (`final-harness.txt`); manifests `68c579ad…`/`622c6732…` |
| After review advice | `vrun-d5a2f677-33e8-476c-bee5-d1b3e9d938e2` | 8 passed, 0 skipped (`advice-green-01.txt`) |
| Throwaway mutation probe | `node --test` on scratch copies, not a registered check | with the root check suppressed, only the runtime-control test fails; with the coverage check or Node's exit check disabled, only the new coverage/execution test fails (`mutation/receipt.txt`; its first root mutant was malformed by operator precedence and is marked as not evidence) |
| **Final, on final bytes** | `vrun-d77702b5-dbcd-4fe8-b6a3-559016fbbc18`, 18:53:49–18:54:03Z | **8 total, 8 executed, 8 passed, 0 skipped** (`advice-final-harness.txt`) |

Two test changes followed RED. Each is the smaller of the two named defects:

- The "missing" witness variant now leaves an unrelated non-empty unknown,
  which is the stronger case. The emptied list is still asserted, now as the
  malformed answer it is.
- The child run drops `NODE_TEST_CONTEXT`.

No assertion was loosened. After that GREEN, the runner gained an explicit
`NaN` guard for out-of-range locations, refusal of unknown keys in
`observations.json`, shorter multi-line descriptions, and the authored README
files. The final run covers all of them.

Final-byte binding: `advice-manifest-pre.json` (`8b90b74d…`) and
`advice-manifest-post.json` (`6db85198…`) list identical file hashes and tool
identities. They differ only in their timestamps. The V1 manifest comparison
was repeated afterwards: all 728 Rust and build files and the same 11 of 12
other files remain identical.

| Bytes | SHA-256 |
| --- | --- |
| `tools/value-flow-oracle.mjs` (46,769 B) | `ab7005391665ef7f5a82607f033757a25540adcd57aa6fa0f5787bbe6669c576` |
| `tools/value-flow-oracle.test.mjs` (17,030 B) | `a5570b22717ae0a73c1b0694fffb7fa7f565872005d505528c8d37ffcc0f4651` |
| `tools/semantic-oracle.mjs` (reused, unchanged) | `3517bbb6964c5df5d8b0c040bdbd5b60ec27568df66106be756628d527e34597` |
| `fixtures/value-flow/basics/observations.json` | `e5e4f9725167357bb41c55b9fac2b3855348ffe8ea08e99dbe09d1bc8710161f` |
| `fixtures/value-flow/calls/main.ts`, `expected.json`, `observations.json` | `f8027fe3…`, `113b2374…`, `be626967…` |
| `fixtures/value-flow/partial/main.ts`, `outside.d.ts`, `outside.js`, `expected.json`, `observations.json` | `73dc0c88…`, `71f65ca9…`, `40253678…`, `6b3338d0…`, `ea749554…` |
| `target/debug/tsparse` (`tsparse 0.1.0 (build 18e2c1ba16f1aa08-15a7f)`) | `b2f7131cd8093cc820f0725f5a4ee6dfdbebe595e7f2041451db8536ef0d220c` |
| Native `tsc` (`Version 7.0.2`, `typescript-darwin-x64-7.0.2`) | `76e4987d060ef8207875a53a73619ce665ff16fb2800c0d57a452e21c829bd7b` |
| Node `v24.16.0` | `47483a524a057d93e246bb0e63867e2b4d189810aef53a6978d9e708a3d0f453` |

The final report also records each copy's hash. Basics' `main.ts` copies are
`a7b0fb22…` (execution) and `53b10d22…` (analysis). Its emitted `main.js` is
`e4b48f21…`. Copies of files without slots equal their canonical bytes.

The emit command is `tsc -p execution/tsconfig.json --outDir emitted --pretty false`,
exit 2, diagnostics `[TS2318]` for each fixture. This is emit evidence under
`noLib` with checking on: no other diagnostic occurred, and none is masked.
No new corpus, performance or full-suite measurement was made.

## Limits

- Observations are lower bounds on the paths each program executes. They do
  not prove completeness or precision, and they do not cover unexecuted
  branches, such as the `second` arm of `chosen`. Static projections remain
  the precision record.
- Tag identity relies on the authored form: a tagged object is the one
  `{tag: "NAME"}` literal, and the fixtures do not copy or spread tagged
  objects. The recorder reads only an own data property, so it invokes no
  getter. A copy carries its source's tag, so a product that reported only the
  source at a copy's slot would pass. Before V3 adds object, field or spread
  fixtures, it must switch to per-allocation identity or mechanically refuse
  tagged copies.
- Observation values are bare ASCII identifiers.
- Only `--sources` is observed at run time. Sinks, return-root identity of
  basics' `identity`, and the other static-only rows are checked statically
  only.
- The partial fixture's outcomes and its `escape` witness are staged to V1's
  coarse effect envelope. V3–V5 own revisiting them as the envelope narrows.
- Execution needs Node with `module.registerHooks` (Node 24 here); without it
  the run fails as an `execution` failure, never a skip.

## Outstanding obligations and owners

- **V3 is next**, then V4–V8 and D.
- **C-N1 and Capability F remain incomplete**, and the final validation
  obligations still stand under the [acceptance policy](flow-acceptance-policy.md):
  - the warm member-reference ceilings;
  - direct member gates of 1.5× C-N0;
  - the 2,471,798,784-byte settled-footprint ceiling;
  - the other non-member performance requirements;
  - the BackendModelInfo construction timing.
- **Stale text outside V2's permitted edits.** Three files still say the V2
  dynamic oracle is pending:
  - `docs/value-flow.md`;
  - the header comment of `tests/value_flow_basics.rs`;
  - basics' `expected.json` basis, which must stay byte-identical.

  Updating the guide falls to the next owner of the value-flow surfaces (V8 or
  the next accepted increment), after V2's review.

## Review round 1 advice

Blocking review round 1 passed with no blocking findings. Its six optional
items were handled as follows:

1. **Slot answers checked against the slot's binding: addressed.** A slot
   answer's root must be a `variable` at exactly the binding's span, or for
   `--returns` a `return` whose span contains the declaration's name; no tag
   counts otherwise. The control shifts every root by one column. A mutation
   probe confirms that suppressing the check fails that control.
2. **Controls for the coverage guard and a failed execution: addressed.** One
   new test drives three failures through the final report: declared tags that
   differ from the observed ones, an observation inside a function nobody
   calls, and a fixture program that throws. The mutation probe confirms each
   check is what fails them.
3. **Overstated evidence wording: addressed.**
   - The soundness statement is now limited to the 12 tag-observed `sources`
     rows that were satisfied by their own origin, with the wrapper and
     `returned` exceptions stated.
   - Static cases observed only as untagged values are reported separately
     (`untaggedCases`) and no longer count as observed.
   - The partial fixture's basis text, observations and README say that its
     `escape` label is product-informed.
4. **Tag identity cannot distinguish a copy: deferred to V3.** It is recorded
   above as a V3 precondition: before adding object, field or spread fixtures,
   switch to per-allocation identity or refuse tagged copies mechanically.
5. **Failure labelling: addressed.** An emitted file that cannot be inspected
   is now an `emit` failure saying so, through the shared NotFound/NotADirectory
   rule rather than `existsSync`. Assumption and universe mismatches are kind
   `invariant` from either comparison.
6. **Stale "V2 pending" text: deferred** to the next owner of the value-flow
   surfaces (V3 or V8), after V2's acceptance. This covers `docs/value-flow.md`
   and the header of `tests/value_flow_basics.rs`. Basics' `expected.json`
   must stay byte-identical; its basis can change only by a deliberate owner
   decision.
