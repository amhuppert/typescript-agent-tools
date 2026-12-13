# Capability F V3a evidence: allocation identity in the dynamic oracle

V3a is the bounded oracle prerequisite of
[plan task V3](flow-plan.md#v3-calls-dispatch-fields-and-classes). It closes the
identity limitation recorded by [V2](value-flow-v2-evidence.md#limits): a copy
of a tagged object carried its source's `tag`, so the oracle credited the
copy to the source's origin. The oracle now identifies an observed object by
the authored literal that allocated it, and refuses any object it cannot
identify.

V3a is implemented and uncommitted above
`1d203535f29620e7c2c131ac127fafcad05e519f`, on top of accepted V1 and
accepted V2. Its submitted candidate passed blocking review round 1, which
also covered V2's post-review advice changes. The reviewer's seven optional
items were then handled: six addressed and one deferred
([review advice](#review-round-1-advice)). The post-advice changes are
validated on their final bytes ([receipts](#red-green-and-final-validation)),
but they were not themselves re-reviewed. Nothing was committed, merged or
released. V3 itself, C-V0, V4–V8 and D remain open, as do C-N1 and
Capability F.

## Scope and operating envelope

V3a changes only the test harness and its status text:

- `tools/value-flow-oracle.mjs` and `tools/value-flow-oracle.test.mjs`;
- one new authored fixture, `fixtures/value-flow/allocations/`, because no
  existing fixture runs an origin literal twice;
- README additions in `fixtures/value-flow/basics/` and `partial/`;
- status text in `docs/value-flow.md`, `docs/validation.md` (oracle section),
  `docs/flow-plan.md` and `docs/flow-design.md` (current V3a status),
  `plugins/tsparse/skills/tsparse/SKILL.md`, and the header comment of
  `tests/value_flow_basics.rs`.

No production Rust, CLI operation, flag, output, exit code, service behavior,
registry, package version or `CommandCenter.json` changed. `plugins/codex` was
not edited; the pre-commit hook regenerates it from the skill.

Every canonical fixture source, configuration, `observations.json` and
`expected.json` of `basics`, `calls` and `partial` is byte-identical to V2's
final manifest. That includes basics' `expected.json` (`a03aa138…`), whose
V1 `basis` still says "V2 dynamic certification pending". It is frozen, and
basics' README now says that the wording is the status when it was written.

The envelope is unchanged from V2: the author's local harness, one run at a
time, over the finite authored set in `FIXTURES` (now `basics`, `calls`,
`partial`, `allocations`), in disposable copies. It executes only emitted
copies of those fixtures and never a corpus, user project or production query.

## Identity model

An **origin** is one authored `{tag: "NAME"}` literal: one source site, as Part
V specifies ("one per site regardless of how many times it executes"). Its
**tag** is only a readable label for that site. `readFixture` gives each origin
a site identifier, its canonical position `FILE:LINE:COLUMN` (one-based UTF-16
columns, through the reused `lineStarts`/`position` owner). It refuses a tag
that appears twice, so tags and sites are in one-to-one correspondence.

At run time the recorder keeps a `WeakMap` from each object to
`{site, allocation}`, where `allocation` is the ordinal of that object among
those allocated at its site (1, 2, …). `observe(slot, value)` reports:

- a registered object or function: its site and ordinal;
- any other object or function: `unregistered`, with its `typeof`;
- a primitive: `untagged`, with its kind (`undefined`, `null`, `boolean`,
  `number`, `string`, `bigint`, `symbol`).

The recorder never reads a property of an observed value, so it invokes no
getter. A `WeakMap` lookup uses only object identity. `execute`, the one
owner that reads the recorder's output, validates it: every site must be a
fixture origin, and every ordinal at most that site's allocation count. It
then maps each site to its origin's tag for the comparison.

Consequences. The controls below exercise the alias, the changed, deleted and
accessor tag, repeated allocation, the spread copy and the foreign object; the
other unregistered cases follow from the same identity lookup.

| Runtime situation | V3a observation | Comparison |
| --- | --- | --- |
| Alias of an allocated object | the same site and ordinal | credited as that origin |
| `tag` changed, deleted, or made a throwing accessor | unchanged; the getter never runs | credited as the allocating origin |
| Several objects from one literal | one site, distinct ordinals | one origin |
| Spread copy, an object made by other code (even `{tag: "sent"}` there), or any other object or function no authored literal allocated | `unregistered` | `identity` failure; credited to nothing |

An unregistered observation is never an untagged value, an origin or a
declared-unknown success. `object` and `function` are no longer untagged kinds,
so `readFixture` refuses a slot that declares one. This increment refuses
other allocation kinds; it does not prove spread, `new`, class, array or
function origins. Registering them is later fixture-owner work.

## The reversible-wrapper contract

V3a extends V2's line-only instrumentation contract, as the current plan
specifies. One owner, `insertions(fixture, file)`, lists every insertion with
its canonical offset; `instrument` applies that list, and `analysisCopy` must
undo exactly it. The execution copy of a source gets:

- V2's slot comments and whole observation lines, unchanged;
- each origin literal wrapped in place:
  `__valueFlowAllocation("main.ts:2:15", {tag: "A"})`;
- as line 1, the recorder import of just the helpers the file uses:
  `observe` when it has slots, `__valueFlowAllocation` when it has origins.

The wrapper is a plain call. Its argument is the literal itself, evaluated
once, where it stood, in the same lexical environment. The helper records the
object and returns it unchanged. There is no IIFE, getter, object mutation or
property access. The helper's execution-time type is
`<T>(site: string, value: T) => T`. For example, basics' `live.ts`, which has
origins but no slots, executes as:

```ts
import {__valueFlowAllocation} from "./value-flow-recorder.js";
export let live = __valueFlowAllocation("live.ts:1:19", {tag: "live-first"});
live = __valueFlowAllocation("live.ts:2:8", {tag: "live-second"});
```

`readFixture` refuses authored inputs a wrapper could not reverse or could
misplace:

- any source containing `__valueFlowAllocation` anywhere (the reserved name),
  so a wrapper can neither be shadowed by a source binding nor confused with
  source text;
- a tagged literal in a declaration file, which allocates nothing;
- a tagged literal that does not follow `=`, `(`, a comma, `[`, `:`, `?` or
  `return`, the tokens after which it can only be an object literal
  expression. After `=>` or at a statement start the same text is a block, and
  inside a comment it is not code, so wrapping it there would change the
  executed program alone.

`analysisCopy`, the one removal owner, derives the analysis copy from the
execution copy in this order. Any failure is an `instrumentation` failure
before anything is emitted or executed:

1. Remove the import and observation lines with V2's guards: the grammar of
   each removed line, and the count, with one import line exactly as
   inserted whenever the file has slots or origins.
2. Remove the wrappers, keeping each literal. Every occurrence of the helper's
   name must be a wrapper of exactly the form
   `__valueFlowAllocation("SITE", {tag: "NAME"})`.
3. The removed wrappers' sites, in source order, must equal the inserted
   origins' sites. That catches a missing, extra, duplicated, reordered or
   re-identified wrapper.
4. Each wrapper must still hold its own origin's exact literal text at that
   origin's canonical start offset (through the slot-comment offset map).
5. Removing the slot comments must give back the canonical bytes exactly,
   which catches any other changed byte.
6. Applying the inserted list to the canonical bytes again must give back the
   execution copy exactly. So every removed line, comment and wrapper was the
   inserted one, in its own place: a well-formed observation line with another
   value, or moved, is refused even though checks 1–5 pass.

The analysis copy therefore contains no registration or observation call. On
the final bytes every analysis copy of the three V2 fixtures, slot comments
included, is byte-identical to V2's final report: for example, basics'
`main.ts` is `53b10d22…`, `calls` is `3b2ba846…` and `partial` is
`9f65560a…`. The product was asked about exactly the same bytes as in V2. Only
the execution copies and their emitted JavaScript changed.

Checks 4–6 overlap deliberately. Each later check also refuses what an earlier
one names, but with a less specific message (see the mutation probe below).

## Report

Additions to `.cache/value-flow-oracle.json` and the command's summary line:

- `fixtures[].origins`: each origin's `tag`, `site` and `allocations`, the
  number of objects its literal allocated at run time. basics' `other` has 0:
  `other.ts` is a source that `main.ts` never imports.
- `fixtures[].slots[].tags[].allocations`: the ordinals of the distinct objects
  observed at that slot from that origin, e.g. `[1, 2]` for `latest`.
- `fixtures[].slots[].unregistered`: the kinds of unregistered values observed
  there; any is an `identity` failure.
- A static case whose slots saw unregistered objects but no registered origin
  is labelled `unregistered`, not `untagged`, and is listed in
  `summary.unregisteredCases`. That can only happen in a run that has already
  failed.
- `summary.allocations` (registered objects) and `summary.unregistered`.
- Failure kind `identity`: "SLOT: observed an object that no authored
  {tag: "NAME"} literal allocated (a copy, or a value made by other code), so
  its origin cannot be identified". When the slot required a tag, the existing
  `coverage` failure also reports it missing.

The observed, untagged-only and static-only distinctions, the origin-span,
unknown and witness checks, and every other failure kind keep their V2
meanings. The `--returns` root check is now exact, as described under
[review advice](#review-round-1-advice).

## Inventory and results

The final report on final bytes
(`.cc/temp/value-flow-v3a/advice/final-report.json`, SHA-256 `2bd10703…`;
command line in `advice/final-cli.txt`):

```text
value-flow oracle: passed: 4 fixtures, 10 registered allocations, 21 slots, 20 observed tags
(19 by origin, 1 by declared unknown), 2 untagged, 0 unregistered, 28 static cases
(19 observed with tags, 2 only untagged, 0 with unregistered objects, 7 static-only)
```

The V2 rows are unchanged; each observed origin is allocation 1 of its site.
The new fixture adds:

| Slot | Runtime observation | Satisfied by |
| --- | --- | --- |
| `allocations` `first = make()` | `made` #1 | origin |
| `allocations` `second = make()` | `made` #2 | origin |
| `allocations` `alias = first` | `made` #1 (`first`'s object) | origin |
| `allocations` `latest`, after `= first` and after `= second` | `made` #1, #2 | origin, once |

Its static projection has five `sources` rows, all
`[["main.ts", "object_literal", "{tag: \"made\"}"]]` and complete. Four share
their root with an observed slot. `--returns make` is static-only, because no
binding holds its return operand to observe. `expected.json` and
`observations.json` were authored from ECMA-262 object-literal, call and return
semantics and Part V's per-site origin rule. Their bytes were saved
(`.cc/temp/value-flow-v3a/allocations-authored/`, 19:12:23Z) before the first
product run on the fixture, which then matched every row. No expectation was
changed after a product run.

Static-only cases are now basics' six V2 rows plus `allocations`
`--returns make`. Untagged-only cases are still `calls` `absent` and `same`.

## RED, GREEN and final validation

Receipts are under `.cc/temp/value-flow-v3a/`, with UTC timestamps; the
post-advice ones are under `advice/`.

| Step | Run | Result |
| --- | --- | --- |
| Rust precondition after the header-only edit: `tests/value_flow_basics.rs` | `vrun-a45f20eb-441c-4ad6-8073-25e34dd14cf0`, 19:07:11–19:07:22Z | passed, 0 skipped (`precondition-rust.txt`); `target/debug/tsparse` stays `b2f7131c…`, V2's binary |
| Pre-fix runner on the RED target | tool run, not a check | `partial` with `outside.js` returning `{...value}`: **passed**, `returned` credited `sent@unknown` (`red/pre-fix-copied-tag-report.json`) |
| RED: new test through the real runner | `vrun-659748eb-9013-445b-8236-e794b3d89f83`, 19:08:11–19:08:29Z | 9 tests, 8 passed, 1 failed: the new test, on its first assertion, `'passed' !== 'failed'` for the spread copy (`red.txt`; bytes in `red-bytes/`: runner `ab700539…` = V2 final, test `b677aa9d…`) |
| First GREEN attempt | `vrun-893737c8-5f77-4fad-8b63-5d28890c93d2` | 10 passed, 1 failed on a test-side defect: the "changed byte" control edited a line that carries a slot comment in the execution copy, so its exact-once replacement found nothing (`green-01.txt`) |
| GREEN | `vrun-8e6faef0-c8ac-4693-9389-3e0e10035000`, then `vrun-acdf4dfe-41ee-464e-a2dc-a48d0ed3c380` after a readability refactor of `compareRuntime` | 11 passed, 0 skipped (`green-02.txt`, `green-03.txt`) |
| Submitted candidate, final bytes before review | `vrun-d552cfc6-df39-4e0c-91fc-38b961e603b1`, 19:20:48–19:21:08Z | 11 total, 11 executed, 11 passed, 0 skipped (`final-harness.txt`); runner `b0f626e2…`, test `5355f96a…`; manifests `afb9e27a…`/`423a24ca…`; report `5050da0c…` |
| After review advice: first attempt | `vrun-d6b8096f-a8b4-4ea6-b4d0-74cb3b16c3ff` | not run: a test title's closing quote was lost in an edit, a syntax error (`advice/advice-green-01.txt`) |
| After review advice | `vrun-0baf795c-c021-4c78-b99c-f76911fc656d`, `vrun-6b769432-7534-44d1-bdac-f0fbf5f35017`, `vrun-c7a41b7d-3134-4b44-8d2e-5d1858e00f06` | 11 passed, 0 skipped each (`advice/advice-green-02…04.txt`); the last after the import-collision control was made discriminating (below) |
| **Final, on final bytes** | `vrun-eb8b8168-db61-4380-aae5-d449dd2c6f67`, 19:49:31–19:49:49Z | **11 total, 11 executed, 11 passed, 0 skipped** (`advice/final-harness.txt`) |
| Direct command on final bytes | tool run, 19:49:49Z | `passed`, exit 0 (`advice/final-cli.txt`, `advice/final-report.json`) |
| Mutation probe on final bytes | `node --test` on scratch copies, not a registered check | below (`mutation/receipt.txt`, script `mutation/run.sh`) |

The RED test is unchanged in its final form. After RED the test file gained
the positive controls, the tamper controls, the four-fixture inventory and a
child skip count of 10, one per test that needs the binaries. The fix to the
GREEN defect moved the "changed byte" control to the slot-free `computed` line.
The expected offsets in the tamper messages (55, 330, 307, 287) were computed
from the canonical `basics/main.ts` and its execution copy, not from runner
output. No assertion was loosened, after review or before.

Final-byte binding: `advice/manifest-pre.json` (`5dd11ca7…`, 19:49:30Z) and
`advice/manifest-post.json` (`d8e2d230…`, 19:54:17Z) list identical hashes for
the runner, test, reused `semantic-oracle.mjs` and `vendor-typescript-libs.mjs`,
test reporter, harness wrappers, `tests/value_flow_basics.rs`, every file under
`fixtures/value-flow`, and the tsparse, native compiler and Node identities. They
differ only in their timestamps.

| Bytes | SHA-256 |
| --- | --- |
| `tools/value-flow-oracle.mjs` (56,012 B) | `8471dd89c0b572e68c4648d7f0cce26f67f282c835b6dfe79582e3433b3a1467` |
| `tools/value-flow-oracle.test.mjs` (27,601 B) | `39f14f02418fd2170bb582cf3cbf4ffafe0bb5aeef0bb59e453357f83061b60d` |
| `tools/semantic-oracle.mjs` (reused, unchanged) | `3517bbb6964c5df5d8b0c040bdbd5b60ec27568df66106be756628d527e34597` |
| `fixtures/value-flow/allocations/main.ts`, `expected.json`, `observations.json`, `tsconfig.json` | `b0043aa2…`, `229b6754…`, `1574fef0…`, `c3b974fb…` |
| V2 fixture sources and projections | as in V2's final manifest, e.g. basics `main.ts` `f4208cac…`, `expected.json` `a03aa138…`; partial `outside.js` `40253678…` |
| `tests/value_flow_basics.rs` (header comment only) | `c6ef09df46e5294b…` |
| `target/debug/tsparse` (`tsparse 0.1.0 (build 18e2c1ba16f1aa08-15a7f)`) | `b2f7131cd8093cc820f0725f5a4ee6dfdbebe595e7f2041451db8536ef0d220c` |
| Native `tsc` (`Version 7.0.2`, `typescript-darwin-x64-7.0.2`) | `76e4987d060ef8207875a53a73619ce665ff16fb2800c0d57a452e21c829bd7b` |
| Node `v24.16.0` | `47483a524a057d93e246bb0e63867e2b4d189810aef53a6978d9e708a3d0f453` |

Every fixture still emits with exit 2 and exactly `[TS2318]`. Emitted outputs
differ from V2's only through the wrappers and the import. For example, basics'
`main.js` is now `19d8cae9…` (V2 `e4b48f21…`). The post-advice import change
altered only the execution copies of basics' `live.ts` and `other.ts`. Their
emitted `live.js` and `other.js` are byte-identical to the submitted
candidate's, because the native compiler elides an unused import. No corpus,
performance or full-suite measurement was made, and V1's accepted suite was not
repeated.

## Controls

Each control runs the real runner and asserts on its final report. Identity
controls change only `partial/outside.js`, the runtime-only implementation of
`outside.d.ts`'s `echo`, in a disposable copy, so the analysed program and
every answer stay fixed. Wrapper controls rewrite the execution copy through
`runOracle`'s test-only `tamper(file, text)` option, which applies before the
analysis copy is derived and before anything runs. The V2 runner's outcomes on
the same `echo` bodies (`v2-runner/`, the V2 final runner with only its
`semantic-oracle.mjs` import path adjusted) show what V3a fixes.

| `echo` body | V2 final runner | V3a |
| --- | --- | --- |
| `return {...value};` | passed; credits the copy as `sent@unknown` | `identity` failure for `returned` (+ `coverage`: `sent` not observed); nothing credited; `local` still `kept@origin`; the static case is labelled `unregistered` |
| `return {tag: "sent"};` | passed; credits the foreign object as `sent@unknown` | the same `identity` failure |
| `const alias = value; return alias;` | passed | passed: `returned` `sent` #1 by the declared unknown |
| `value.tag = "kept"; return value;` | `coverage` failure; credits `kept@unknown` | passed: `sent` #1 |
| `delete value.tag; return value;` | `coverage` failure; observed an untagged object | passed: `sent` #1 |
| a `tag` getter that writes to stderr and throws, then `return value;` | `coverage` failure; observed an untagged object | passed: `sent` #1. Because `execute` fails on any stderr, this proves that the getter never ran, however a reader handles its exception. |
| that getter, read by `echo` inside `try { value.tag; } catch {}` | — | `execution` failure `node exit 0: the tag getter ran`: the getter is live, and its stderr write is detected even when its exception is swallowed |

| Tampered `basics` execution copy, or authored input | Required `instrumentation` refusal, with nothing emitted |
| --- | --- |
| A's wrapper removed | removes wrappers `[main.ts:3:16]`; inserted `[main.ts:2:15,main.ts:3:16]` |
| A's wrapper malformed (`,{tag` without the space) | 1 of 2 uses of `__valueFlowAllocation` are not a wrapper of the form |
| an extra well-formed wrapper of A appended | removes `[…2:15, …3:16, …2:15]`; inserted `[…2:15, …3:16]` |
| A's wrapper carries B's site | removes `[…3:16, …3:16]` |
| A's wrapper holds `{tag: "Z"}` | the wrapper of `main.ts:2:15` holds `{tag: "Z"}` at canonical offset 55, not its origin `{tag: "A"}` at 55 |
| a byte outside the wrappers changed (`===` → `!==`) | removing the slot comments does not recover the canonical source (offset 330) |
| `constant`'s observation line observes `first` instead | the execution copy is not the canonical source with exactly the inserted lines, comments and wrappers in place (offset 307) |
| `constant`'s observation line moved below the next line | the same, at offset 287 |
| canonical `main.ts` contains `__valueFlowAllocation` (in a comment) | the source uses the recorder's reserved name |
| a `{tag: "declared"}` type in `partial/outside.d.ts` | a declaration file allocates nothing |
| `calls` slot `absent` declares untagged `object` | unknown untagged kind "object" |
| `calls` gains `const make = () => {tag: "body"};` (a block body) | `main.ts:13:20: {tag: "body"} must follow =, (, a comma, [, :, ? or return, where it is an object literal expression` |
| `calls` gains `{tag: "statement"}` at statement level | the same refusal at `main.ts:13:1` |
| `calls` gains `// see {tag: "comment"}` | the same refusal at `main.ts:13:8` |

Two further controls must pass or fail exactly:

- **Own `observe` in a source without slots.** basics with
  `verbatimModuleSyntax` (imports kept as written) and `function observe() {}`
  in `live.ts` **passes**, because that file imports only the registration
  helper. The submitted candidate imported both helpers into every
  instrumented file. On this input it failed with a confusing `execution`
  failure: Node's `SyntaxError: Identifier 'observe' has already been
  declared` in `live.js` (`advice/collision-probe.mjs`).
- **An enclosing `--returns` root.** A stand-in tsparse moves the start of
  every `--sources` return root to line 1, column 1. The new span still
  contains `relay`, as an enclosing function's return root would. This gives
  exactly one `runtime` failure: "relay.returns: the answer's root is the
  return at main.ts:1:1 "const request = {tag: \"request\"};…", not the slot's
  return of main.ts:3:10 "relay"". Four origins are still credited.

All V2 controls are retained with their V2 assertions: the static, root-shift,
missing-origin, coverage, never-run, failing-program, witness, malformed-answer,
instrumentation, dependency and process-failure controls, and the absent-binary
skip protocol. Only the skip count changed, from 7 to 10. The authored-fixture
test now also asserts each origin's site and allocation count, the ordinals
seen at each slot, the `unregisteredCases` summary and the summary line.

**Mutation probe** (final bytes, `mutation/receipt.txt`; earlier runs on the
pre-refactor, submitted and draft-advice bytes are kept beside it). Each of
the 15 mutants disables one guard in a scratch copy:

| Disabled guard | Tests that fail |
| --- | --- |
| the `identity` failure | only the unregistered-object test |
| the wrapper span/text check (4) | only the removal test: the tamper is still refused, by canonical recovery, but with the wrong message |
| the wrapper site-list check (3) | only the removal test |
| the helper-use count (2) | only the removal test (the site list then refuses) |
| the reserved-name refusal | only the removal test (the helper count then refuses) |
| the exact-reversal check (6) | only the removal test |
| the expression-position refusal | only the removal test |
| importing both helpers into every instrumented file | only the removal test (its own-`observe` control) |
| the recorder consulting `tag` before its registration | only the alias/mutation/getter test |
| the recorder reading `tag` inside `try`/`catch` | only the alias/mutation/getter test |
| the `--returns` declaration-header check | only the runtime-comparison test |
| the `unregistered` static label (merged into `untagged`) | only the unregistered-object test |
| V2: the root failure | only the runtime-comparison test |
| V2: the coverage comparison | the observation test and the unregistered-object test, which asserts the coverage failure too |
| V2: Node's exit check | the observation test and the getter-read control |

## V2 review advice on the final bytes

V2's six advice items were validated in V2 and are covered by V3a's round 1
review. Their state in the final bytes:

1. **Slot answers checked against the slot's binding.** The code is present
   and, for `--returns`, now exact (see below). The one-column root-shift
   control passes, and the mutation probe shows that suppressing the root
   failure fails only that control.
2. **Coverage-guard and failed-execution controls.** Both are present and
   pass. Disabling either guard fails its control.
3. **Evidence wording.** `untaggedCases` stays separate from observed cases in
   the summary, as the authored test asserts. The partial fixture's
   product-informed `escape` wording is unchanged, byte for byte.
4. **Tag identity of copies.** Closed by V3a, as above.
5. **Failure labelling.** An uninspectable emitted file is still an `emit`
   failure through the shared NotFound/NotADirectory rule. Assumption and
   universe mismatches are still `invariant`. Neither path has a dedicated
   control, in V2 or now; both are verified by reading the code only.
6. **Stale "V2 pending" text.** Updated in `docs/value-flow.md`, the header of
   `tests/value_flow_basics.rs`, and the skill, which now uses observed and
   static-only language. Basics' `expected.json` basis is frozen and explained
   by its README. **Still stale, outside V3a's permitted edits:**
   `COMMANDS.md` ("V2 dynamic proof … remain open"); see V3a advice item 6.
   `docs/value-flow-v1-evidence.md` and the V1 status paragraph of
   `docs/flow-design.md` are dated historical records and are kept as written.

## Review round 1 advice

Blocking review round 1 passed. Its seven optional items:

1. **Getter control relied on the exception escaping: addressed.** The getter
   now writes to stderr before throwing, and `execute` fails a run on any
   stderr. So the passing control proves the getter never ran, whatever a
   reader does with its exception. The liveness control reads the getter
   inside `try`/`catch` and still fails, as `node exit 0: the tag getter ran`.
   The mutation probe confirms that a recorder reading `tag` inside
   `try`/`catch` fails the control.
2. **Origins recognized by text alone: addressed.** `readFixture` refuses a
   tagged literal unless the preceding token is `=`, `(`, a comma, `[`, `:`,
   `?` or `return`, after which it can only be an object literal expression.
   Block-bodied arrows, statement-level blocks and comments are refused, with
   controls for each. The narrower residue is in [Limits](#limits).
3. **The `observe` import name was not reserved: addressed differently.** The
   review's premise does not hold under the pinned compiler. With a
   module-level `observe` beside an unused imported `observe`, TypeScript
   7.0.2 reports no conflict and elides the import, for function, `const`,
   `let`, `class` and exported forms alike. The real hazard appears only when
   imports are kept as written (`verbatimModuleSyntax`): there the submitted
   candidate failed in Node with a confusing SyntaxError. V3a now imports just
   the helpers a file uses, so a source without slots never receives an
   `observe` binding. A discriminating control passes that case, and the
   mutation probe confirms it fails under the old import.

   Reserving `observe` outright was declined for now, for two reasons. The
   name is V2's observation-line grammar. And reserving it would turn V2's
   "extra removed line" control (a canonical line `observe("constant", first);
   // @observe`) into a reserved-name refusal, losing its end-to-end proof of
   the line-count guard. A collision inside a file with slots keeps V2's
   behavior: the observation calls then reach the local binding, and the
   missing records fail coverage.
4. **Removed observation lines checked only by grammar and count:
   addressed.** `insertions` is now the one list of every insertion. After
   V2's checks, `analysisCopy` requires that applying that list to the
   recovered canonical bytes gives back the execution copy exactly. The whole
   reversal is therefore exact, including each observation line's slot,
   value, order and position, and each slot comment's position. Controls
   change an observation's value and move a line; both pass every earlier
   check and are refused by this one.
5. **`--returns` root check accepted any containing span: addressed.** The
   product's return root spans the declaration (`main.ts:3:1`–`11:2` for
   `relay`). The check now also requires that only a function declaration's
   header (`export`, `default`, `async`, `function`, `*`) lies between the
   root's start and the slot's name. An enclosing function's return root no
   longer counts, as the enclosing-root control shows. Methods and other
   `--returns` forms that V3 adds will extend this header rule with their
   fixtures.
6. **`COMMANDS.md:317` still describes V2 dynamic proof as open: deferred.**
   It is outside this increment's permitted status surfaces under the
   charter. It understates rather than overstates what is proven. The owner
   can authorise the one-line correction with the next change to the
   value-flow docs (V8, or the next increment that edits those surfaces).
7. **A static case observed only by unregistered objects was labelled
   untagged: addressed.** It is labelled `unregistered` and listed in
   `summary.unregisteredCases`. The command line reports the count. The
   unregistered-object test asserts the label, and the mutation probe
   confirms it.

## Limits

- Observations remain lower bounds on executed paths. They prove neither
  completeness nor precision; static projections remain the precision record.
- Only the exact authored `{tag: "NAME"}` literals are registered. Every other
  observed object or function is refused as unregistered, not proven: spread
  copies, arrays, functions, classes, `new` instances and external objects.
  Registering them is later fixture-owner work.
- Allocation ordinals are per site, in execution order. They make aliasing and
  repetition visible in the report; they are not compared with the product,
  whose origins are per site.
- An origin site that never runs (basics' `other`, 0 allocations) needs
  nothing, as in V2: only observed origins are required.
- Origins are recognized textually, with the preceding-token rule above. Its
  residue is narrow. Text inside a single-quoted string, template or comment
  whose preceding text happens to end in one of those tokens is still wrapped.
  A `:` also precedes a label or a type annotation: a type would fail the
  emit, but a labelled block (`label: {tag: "X"}`) would be wrapped. None of
  these forms occurs in the fixtures. Closing them fully would need a lexer
  owner in the oracle.
- The recorder import makes every instrumented source a module at run time;
  the analysed `calls` and `allocations` sources are global scripts. Their
  programs do not depend on script semantics, such as top-level `this` or
  `var` globals. A fixture that did would need another way to bind the
  recorder. This was already true of V2's `calls`.
- The declared emit diagnostics are the execution copy's. The wrapper's
  generic signature could in principle change a diagnostic of a literal under
  an annotation. The current fixtures declare only TS2318, and any new
  diagnostic fails the emit.
- `observe` is not reserved in sources with slots (advice item 3).
- The recorder trusts the authored fixtures not to replace `WeakMap` methods.
- The partial fixture's outcomes and `escape` witness remain staged to V1's
  effect envelope, for V3–V5 to revisit.

## Outstanding obligations

- **Review:** the post-advice changes are validated but not re-reviewed.
- **V3 production work:** the field, call, prototype, accessor, constructor and
  terminus inventory of plan task V3 is unimplemented. Once this oracle
  contract is accepted, plan its next small vertical slice against the
  accepted oracle and current facts/solver.
- **C-V0** runs after the complete V3 dynamic-constraint work and before V4;
  V3a does not satisfy it. V4–V8 and D follow.
- **`COMMANDS.md:317`**: deferred to the next owner of the value-flow surfaces,
  with the owner's authorisation.
- **C-N1 and Capability F remain incomplete.** The final validation obligations
  of the [acceptance policy](flow-acceptance-policy.md) stand:
  - the warm member-reference ceilings;
  - direct member gates of 1.5× C-N0;
  - the 2,471,798,784-byte settled-footprint ceiling;
  - the other non-member requirements;
  - the BackendModelInfo construction timing.
