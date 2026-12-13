# C-N1 on the Linux machine: blocked before any journey (2026-12-02)

> **Later the same day, C-N1c measured C-N1 here.** With the runner's input remap
> fixed, the registered journeys passed 16/16 per path, and every timing gate passed
> against C-N0 re-measured on this machine. The checkpoint **fails on settled memory**:
> settled service RSS after Q5 is 4,871,028,736 bytes against the 2,471,798,784-byte
> ceiling. See [C-N1c](#c-n1c-the-remap-c-n0-here-and-c-n1-measured-2026-12-02) below.
> The blocked attempt is recorded unchanged.
>
> **The user then restated that gate** as 1.05 × C-N0's settled RSS here, 5,071,266,816
> bytes. **Under it C-N1 passes on this machine**, with C-N1c's reading and with
> N-trim's, after which the service gives memory back after construction searches,
> reference searches and loads. See
> [N-trim](#n-trim-memory-given-back-after-construction-searches-reference-searches-and-loads-2026-12-02).

**Verdict: BLOCKED. No gate was measured.** This was a rerun of checkpoint C-N1
("corpus after N9", [plan](flow-plan.md#checkpoint-c-n1-corpus-after-n9)) at branch head
`80ef07481fbb408698db34adb0c1de28641b505f` on the Linux machine described in
[the handoff](capability-f-handoff.md#update-2026-11-30-linux-read-this-first).
Both registered attempts of `native-corpus-journeys` stopped before the first journey, for
two environmental reasons:

1. **git-lfs is not installed on this machine** (and `sudo` needs a password), so the three
   native expectation captures are LFS pointer files in the worktree. No LFS object exists
   anywhere on the machine.
2. **The runner's captured-input check uses macOS absolute paths.** It rehashes all 7,968
   inputs the native capture read at the absolute paths recorded on the old Mac. None of
   those paths exists here.

Under the owner's two rulings (answers `6965d571…` and `9d257e27…`), the expectations were
materialized from history for one attempt and then restored. No root symlinks were created
under `/Users`, and the checkpoint is recorded as blocked. Nothing was measured: no journeys,
`--type` summaries, member timings, Q5, footprint or BackendModelInfo. No product, test,
fixture or tool file changed, and nothing was committed.

This record measures nothing new about correctness or performance. The most recent measured
C-N1 evidence is still attempt-02 from 2026-10-27 on the Mac
([flow-corpus-checkpoint-attempt-02.md](flow-corpus-checkpoint-attempt-02.md)). It is cited
below only as context, labelled as another machine's.

## Runs and receipts

Receipts are in `.cc/temp/c-n1-linux/`.

| Attempt | Run | Interval (UTC) | Exit | Where it stopped |
| --- | --- | --- | --- | --- |
| 1 | `vrun-b8a33ac3-1e98-48c9-98e4-35ec02370531` | 10:47:57.534–10:47:57.629 | 1 | `tools/native-corpus-journeys.mjs:18`, `JSON.parse` of `no-truncation-observations.json`: `SyntaxError: Unexpected token 'v', "version ht"...`. That file is an LFS pointer. This happened before `--capture-build-inputs` and before the build. |
| 2 | `vrun-d826dfcd-d4b7-4f74-a395-b29131268285` | 10:50:41.277–10:50:42.987 | 1 | `verifyCapturedInputs` ([`tools/type-corpus-capture.mjs:85`](../tools/type-corpus-capture.mjs)), called from `native-corpus-journeys.mjs:95` in round 1 before the first journey: `ENOENT … /Users/alex/github/typescript-agent-tools/.cache/compiler-oracles/typescript-darwin-x64-7.0.2/package/lib/lib.decorators.d.ts`. The direct report has `replayComplete:false`, 0 journeys. The service replay then failed its precondition (`direct replay did not finish`) before creating a runtime directory or starting a service. |

Both runs used the command `cctl validate run native-corpus-journeys --queue-if-busy --scope full`.
The registration defines only `full`, so `--scope full` was passed explicitly, as on
2026-10-27. Attempt 2 is the one rerun the brief allows after an environmental failure.
Attempt 1's failure would have repeated unchanged, so attempt 2 ran only after the owner's
ruling made the expectations available. No further attempt was made.

Attempt 2's build was already current (cargo finished within the 1.7 s total).

| Item | Value |
| --- | --- |
| Release binary `target/release/tsparse` | `38e0d50e9524c2cff6d9d9c432ab90eaf9123bc9a580cd8cd1373545e2a42543` |
| Source inputs hashed by the runner | 1,006 files; compact-JSON digest `85fc30637b5d39572f7c850eea023b729201f762863e8a2d728dc057420dc42a` |
| Toolchain | rustc 1.97.1 (`8bab26f4f`), Node v24.16.0, Linux 6.8.0-151-generic, 16 logical processors, 67,034,079,232 bytes RAM; `RUSTFLAGS` unset |
| `tools/native-corpus-journeys.mjs` | `ad83ce38…` (as 2026-10-27) |
| `tools/native-corpus-resources.mjs` | `9aac7573…` (as 2026-10-27) |
| `tools/native-corpus-comparison.mjs` | `40335e2c…` (as 2026-10-27) |
| `tools/type-corpus-capture.mjs` | `c533fc29…` (as 2026-10-27) |
| `scripts/validate/native-corpus-journeys-full.sh` | `269101e1…` (as 2026-10-27) |
| `scripts/validate/common.sh` | `05dbfb85…` (2026-10-27: `8f9a387e…`) |
| Direct report `attempt-2-native-corpus-current.json` | `cb53ce4c…` |
| Service report `attempt-2-native-corpus-service-current.json` | `a5524f1b…` |
| Build inputs `attempt-2-native-corpus-build-inputs.json` | `cb7f7fd3…` |

Other receipts: `attempt-{1,2}-{stdout,stderr,exit}.txt`, the full cctl responses in
`attempt-{1,2}-response.json`, and `materialize.txt`.

### How the expectations were made available

git-lfs is not installed here (`git: 'lfs' is not a git command`), and `.gitattributes`
routes `single-threaded-native/*-observations.json` through LFS (commit `0206134`). The
commit before it, `0206134^`, holds the three captures as ordinary git blobs. Under the
owner's ruling, each blob was written to its path and checked against the pointer it
replaced before attempt 2:

| File | Pointer oid / size | Materialized sha256 / size |
| --- | --- | --- |
| `member-observations.json` | `c489675b283a0007b90dc535b627db89c8cd97ece4886cc0d6575ac1f9752c0a` / 61,749,306 | `c489675b283a0007b90dc535b627db89c8cd97ece4886cc0d6575ac1f9752c0a` / 61,749,306 |
| `type-observations.json` | `485d2b2bc9ff7bed40c62ed9595cceed2369066cc5de7451e6d6ed4a4129f50e` / 73,558,217 | `485d2b2bc9ff7bed40c62ed9595cceed2369066cc5de7451e6d6ed4a4129f50e` / 73,558,217 |
| `no-truncation-observations.json` | `1f777ec60dc1c9aaeec9e1330f4b9f2e2fdc31c9850cbc631a27b637b7e5c850` / 19,439,378 | `1f777ec60dc1c9aaeec9e1330f4b9f2e2fdc31c9850cbc631a27b637b7e5c850` / 19,439,378 |

All three match, and they are also the hashes the 2026-10-27 checkpoint recorded. After
attempt 2, the three paths were restored with `git checkout --` on exactly those paths. Each
restored file is byte-identical to the saved pointer (`.cc/temp/c-n1-linux/pointers/`), and
`git status --porcelain` is empty, including under `fixtures/`. A scratch copy of the
materialized captures, used for the read-only remap check below, is in
`.cc/temp/c-n1-linux/captures/`.

### The runner's macOS input paths, and the remap check

Each of the three captures lists the same 7,968 inputs (checked: the sets are identical).
By prefix:

| Recorded prefix | Inputs |
| --- | ---: |
| `/Users/alex/github/typescript-agent-tools/.worktrees/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-f03075/.cc/temp/command-center-aa484f4-corpus` (the snapshot's `physicalRoot` in `input-manifest.json`) | 7,879 |
| `/Users/alex/github/typescript-agent-tools/.cache/compiler-oracles/typescript-darwin-x64-7.0.2/package` (the package of `compiler.binary` in `input-manifest.json`) | 89 |

C-N0 had already recorded this limitation
([evidence](flow-n0-n4-evidence.md#c-n0-corpus-baseline-before-any-production-f-change-p1p3)):
the runner's pass proved the original snapshot's bytes, and it "fails if the original is
removed, even with a good copy". On the Mac the original stayed in place. On this machine it
never existed.

**Read-only remap check** (`.cc/temp/c-n1-linux/remap-check.py` → `remap-check.json`). Each
recorded prefix was replaced with its counterpart on this machine, and every one of the
7,968 inputs was hashed:

- Corpus files map to this worktree's `.cc/temp/command-center-aa484f4-corpus`:
  **7,879 / 7,879 match**.
- Library files map to the canonical checkout's compiler cache,
  `/home/alex/github/typescript-agent-tools/.cache/compiler-oracles/typescript-linux-x64-7.0.2/package`:
  **89 / 89 match**. This linked worktree has no `.cache/compiler-oracles` of its own.

No input was unmapped, missing or different. Every byte the native capture consumed is
present on this machine at a predictable location, and all 89 default libraries in the
linux-x64 package are byte-identical to the darwin-x64 ones.

The native answers' reference locations are corpus-relative (`src/...`), but the captures
hold macOS absolute paths in more fields than `inputHashes`. A read-only walk of the three
materialized captures (`.cc/temp/c-n1-linux/users-fields.py` → `users-fields.json`) finds
`/Users/...` strings in all of these fields, in each capture:

- `inputHashes[].file`;
- `programBaseline.files[].file`;
- `programBaseline.compilerOptions.configFilePath` and `.pathsBasePath`;
- `observations[].answer.inputFiles[]` and `.inputHashes[].file`;
- `observations[].answer.programFiles[].file`, `.apiProgramFiles[].file` and
  `.nativeProgramFiles[].file` (the last also holds `bundled:///libs/...` entries);
- `observations[].answer.compilerOptions.configFilePath` and `.pathsBasePath`.

The runner touches the filesystem with only the top-level `inputHashes`, through
`verifyCapturedInputs`. It checks each row's `answer.inputHashes` against that map in
memory, and for `predicate-callback` it deep-compares `answer.programFiles`,
`answer.inputHashes` and `answer.compilerOptions` between the type and no-truncation
captures. The other path-bearing fields (`programBaseline`, `inputFiles`,
`apiProgramFiles`, `nativeProgramFiles`) are never read. None of these fields is compared
against this machine. Input verification is therefore the only step that needs the macOS paths, and a
remap must leave the in-memory comparisons untouched. This check is evidence for the fix
below. It is not a substitute for the runner's gate, and no product query ran.

## Machine state

`linux-lib.sh state` reports average MHz, the cumulative core throttle count and the 1/5/15-minute load.

| When | State |
| --- | --- |
| Before attempt 1 (10:47:50Z) | 3,972 MHz, throttles 4,755,222, load 4.23 / 5.98 / 4.77 (lagging: `top` showed 93% idle; no cargo/rustc/tsparse/node measurement process; two other agent sessions, Chrome, next-server); 36 GB free disk, so no cleanup was needed |
| Before attempt 2 (10:50:37Z) | 4,009 MHz, throttles 4,755,950, load 3.20 / 4.58 / 4.42; hottest thermal zone 80 °C |
| After attempt 2 (10:51:19Z) | 4,087 MHz, throttles 4,756,054, load 2.95 / 4.39 / 4.37 |
| Final (10:54:25Z) | 4,163 MHz, throttles 4,756,106, load 1.37 / 3.01 / 3.83 |

The `top`, process and disk figures in the first row come from this session's command
output and were not written to the state receipt at the time. They are now appended to
`state-before.txt`, verbatim and labelled as transcribed. A later run should write `df`,
`ps` and `top` output into the receipt as it takes them.

The throttle counter rose during the session, so the processor throttled at times. No
timing sample was taken, so no sample is affected. The 15-second sampler recorded nothing
because each attempt ended before its first sample. No `tsparse` process or
`/tmp/tsparse-corpus-*` runtime existed afterwards, and no service was started.

## Gate ledger

The gates are those of the plan's C-N1 entry as amended by
[the acceptance policy](flow-acceptance-policy.md) (2026-10-28).

| Gate | Verdict | Evidence / comparison |
| --- | --- | --- |
| Registered journeys, passed per path | **BLOCKED** | 0/0 direct, 0/0 service; replay stopped at input verification (attempt 2). |
| Member journeys: exact groups after only permitted JSX omissions; no `flow_required` | **BLOCKED** | Not measured. See the cause comparison below. |
| Every `--type` root's summary unchanged (five roots) | **BLOCKED** | Not measured. Hashes to keep: `b037bd35…`, `f5994371…`, `51f9b4b4…`, `dc4b6520…`, `284f5c3f…`. |
| Warm-service member timings ≤ 7,000 / 7,000 / 4,000 ms | **BLOCKED** | Not measured. |
| Direct member timings ≤ 1.5× C-N0 | **BLOCKED** | Not measured. The C-N0 observations come from the old Mac (MacBookPro16,1, i9-9880H): annotated 11,189.465952 / 10,929.917354 ms, contextual 10,823.689036 / 11,065.468912 ms, jsx 8,587.22695 / 8,610.956284 ms (rounds 1 / 2). Any ratio taken here compares two machines. |
| Cold service observation (first service request, annotated-member; reported separately, not gated) | **BLOCKED** (unmeasured) | No service started. C-N0 (Mac): 12,356.870741 ms. |
| Direct `--type` timings ≤ 1.5× C-N0, five roots × two rounds (non-member; unchanged by the amendment) | **BLOCKED** | Not measured. C-N0 baseline is the old Mac's (7,874–8,490 ms per sample, [attempt-01 table](flow-corpus-checkpoint.md#per-sample-elapsed-comparison)). |
| Warm-service `--type` timings ≤ 1.5× C-N0, five roots × two rounds (non-member; unchanged by the amendment) | **BLOCKED** | Not measured. C-N0 baseline is the old Mac's (321–381 ms per sample, same table). |
| Direct/service and round equality | **BLOCKED** | No pairs exist. |
| BackendModelInfo construction search (open obligation) | **BLOCKED** | Q5 not run. Recorded figure: attempt-02 direct round 1, 45,130.987536 ms against C-N0's 27,911.286079 ms, ratio 1.6169440350495288 (Mac, 2026-10-27; other attempt-02 BackendModelInfo samples 1.307–1.431×). |
| Q5 direct and warm-service timings ≤ 1.5× C-N0 for ApiError, PortableMcpConfig and SpecRevision, two rounds each (non-member; unchanged) | **BLOCKED** | Q5 not run. C-N0 baselines (Mac) are in [attempt-01's Q5 table](flow-corpus-checkpoint.md#conditional-q5-and-memory-blocked). Attempt-02 measured all twelve within 1.5× (1.232–1.498×). |
| Q5 results, reason composition, equality | **BLOCKED** | Registered journeys did not pass, as the plan requires; collector also absent (below). |
| 60-second settled footprint ≤ 2,471,798,784 bytes | **BLOCKED** | Q5 sequence not run. |
| Cleanup: no service/process left | PASS | No service started; no `tsparse` process; no runtime directory. |
| Protected bytes (product, tests, fixtures, corpus, tools) | PASS | `git status` clean after pointer restore; corpus read only. |

## Comparison with 2026-10-27

C-N1 has two 2026-10-27 attempts. Attempt-01 (the failed checkpoint that named the causes)
measured 10/16 journeys per path. Attempt-02 (C-N1h), run after the C-N1a and C-N1b
corrections, measured 16/16 per path. Neither cause can be confirmed or refuted on this
machine today. The verdict for each is based on the current source and on attempt-02's Mac
measurement.

| 2026-10-27 cause (attempt-01) | Source at `80ef074` | Attempt-02 (Mac) | Here |
| --- | --- | --- | --- |
| Pending async/generator signature check, roots `active-wait-production.ts:62:13` and `actor-implementations.ts:1629:7`, secondary `active-wait-dispatch.ts:173:5–176:6` and `actor-implementations.ts:1509:7–1521:8` (both async non-generator, explicitly annotated), emitted by `check_signature_declaration_completion` | **Changed.** The async non-generator branch now runs `check_async_function_return_type_completion`, a port of `checkAsyncFunctionReturnType` (C-N1a) ([`signatures.rs:110–113`](../src/project/semantic/evaluation/type_checks/signatures.rs)). The same refusal remains for valid **generator** annotations (`signatures.rs:103–109`). | Gone: annotated and contextual members pass with `jsx_typing_required` gaps only. | Unmeasured |
| Contextual JSX acquisition at `TasksSection.tsx:309:38` (dependency `207:11–418:14`) reported as `unsupported_semantic_form` (`source::reference_context` → `evaluation/contextual.rs`) | **Changed.** `ContextRecipe::Pending` carries a typed reason; the five JSX parent kinds pass `JsxTypingRequired` ([`narrowing.rs:370–377`](../src/project/semantic/source/narrowing.rs)) and `contextual.rs:348–359` forwards it (C-N1b). | Gone: jsx-member passes (roots `jsx_typing_required` 7, causes 4). | Unmeasured |
| Warm member timings over 1.5× C-N0 (five samples) | Gate replaced by the absolute ceilings. | Under the amendment's ceilings, attempt-02's warm samples (annotated 5,278 ms; contextual 5,277 / 4,917 ms; jsx 2,781 / 2,778 ms) fall within 7,000 / 7,000 / 4,000. Contextual round 1 is at 75% of its ceiling and jsx round 1 at 70%. Attempt-01's would also have fallen within (contextual 6,387 ms at 91%, jsx 3,679 ms at 92%). | Unmeasured. Margins are thin for a processor whose wall time can double when hot. |

## Q5: what it needs

Q5 is **blocked**. The plan requires the registered direct replay to pass first, and here it
did not run. Even after the runner is fixed, Q5 needs the following:

- **A collector.** The C-N0 collector `.cc/temp/c-n0/measure-constructs.mjs` (sha256
  `4970fd40…`) and attempt-02's adaptation (`.cc/temp/c-n1/attempt-02/measure-constructs-final.diff`)
  exist only on the Mac. Neither is in git history (`.cc/` is excluded).
- **The request sequence, which is documented well enough to rebuild.** The C-N0 evidence
  and attempt-02 give:
  - the four fixed roots, in order: ApiError `src/lib/api/errors.ts:36:18`, BackendModelInfo
    `src/lib/agent-backends/descriptor.ts:186:18`, PortableMcpConfig
    `src/lib/agent-backends/portable-mcp.ts:31:18`, SpecRevision `src/lib/specs/schemas.ts:1416:13`;
  - the argv `--project tsconfig.native-corpus.json --constructs --at ROOT --json --limit all`,
    with `--direct` for direct rows;
  - two direct rounds, then one private service (`TSPARSE_SERVICE_DIR` under `/tmp`)
    initialized by `--references --json --name __tsparse_resource_calibration_absent__`,
    followed by two warm rounds;
  - settled samples 0/10/30/60 s after the last query with no request between them;
  - the recorded `identicalToRound1` / `identicalToDirect` booleans, asserted independently
    with raw byte, exit and signal comparisons;
  - attempt-02's 300,000 ms collector guards and 512 MiB output buffers.
- **Limits: settled, no decision needed.** The plan's procedure runs Q5 "with defaults".
  V7 made the defaults 8,192 MiB and 120 s for every operation
  ([handoff](capability-f-handoff.md#update-2026-11-30-linux-read-this-first)). The rebuilt
  collector leaves `TSPARSE_MAX_MEMORY_MB` and `TSPARSE_QUERY_TIMEOUT_MS` unset and records
  the effective limits the service reports. The Mac's 6,144 MiB / 60,000 ms belong in the
  comparison with C-N0 and attempt-02, together with the fact that Q5's timing ratios
  compare against the Mac's C-N0. For direct peaks, the existing
  `native-corpus-resources.mjs` already reads GNU `time -v` in place of the Mac's
  `/usr/bin/time -l`.
- **One measurement definition the documents do not settle for Linux: the footprint
  metric.** The 2,471,798,784-byte ceiling is 1.05 × a macOS `footprint -p`
  `phys_footprint` (2,354,094,080 bytes), and Linux has no `phys_footprint`. C-V1 compared
  settled service **RSS** (2,389,630,976 bytes) against the same number. An owner ruling
  should say which Linux measure (RSS, PSS or another) is Q5's settled-footprint gate before
  the collector is rebuilt under `.cc/temp/c-n1-linux/`.

Without that ruling, the documents describe the request sequence and limits but not a
memory verdict that means the same thing on this machine. Per the brief, no substitute was
improvised.

## Diagnoses and smallest closing changes

These come from reading source and receipts only, with no product change.

### 1. Runner portability (first item for the fix run)

**What blocks it.** [`verifyCapturedInputs`](../tools/type-corpus-capture.mjs) hashes each
captured input at its recorded absolute path. Two kinds of caller use it:

- capture publication (`type-corpus-capture.mjs:73`), which must keep exact paths;
- replay, in `native-corpus-journeys.mjs:95,151` and `native-corpus-load-baseline.mjs:32,118`.
  The registered `native-corpus-load-baseline` is therefore blocked on this machine in the
  same way.

This is a tool rule, not a TypeScript port.

**Change.** Give the replay path one owner that turns a recorded input path into a local
path through recorded prefixes, and route both replay callers through it inside the
operation they already call. The prefixes come from the frozen provenance:

- `input-manifest.json` `physicalRoot` → the local corpus (the runner's existing
  `.cc/temp/command-center-aa484f4-corpus`);
- the package directory of `compiler.binary` → the local native package, resolved by the
  existing locator `sources().packageDir` in
  [`tools/vendor-typescript-libs.mjs:42`](../tools/vendor-typescript-libs.mjs). That locator
  finds the canonical checkout's `.cache` through `git rev-parse --git-common-dir`, so it
  works from a linked worktree, and it honors `TYPE_SCRIPT_NATIVE`. Here it resolves to
  `/home/alex/github/typescript-agent-tools/.cache/compiler-oracles/typescript-linux-x64-7.0.2/package`,
  the directory the remap check used. A path relative to the worktree would not work, because
  this linked worktree has no `.cache/compiler-oracles`. Reusing the locator keeps one owner
  for where the native package lives.

The identity check stays exact:

- Every input must fall under exactly one recorded prefix at a path-segment boundary.
  Neither the prefix nor the remainder is normalized or folded.
- Every input must exist (any I/O error is a failure, not an absence) and must match its
  recorded sha256.
- A failure names the recorded path, the local path and the cause.

Capture publication keeps its unmapped identity. The runner should also report an LFS
pointer as "LFS object not present" rather than a JSON `SyntaxError`. The machine still
needs git-lfs (or the owner's materialization ruling) for the captures themselves.

**Size.** Small: about 40–60 lines across `type-corpus-capture.mjs` and the two replay
tools, plus a node test of about 80–120 lines. The test needs these variants:

- corpus prefix match;
- library prefix match;
- a byte difference;
- a missing file;
- an unmapped prefix;
- a boundary near-miss (`…-corpus2/…`);
- capture-side paths unchanged.

It also needs the registered journeys passing on this machine as the end-to-end proof. No CLI or agent surface changes. `docs/validation.md`
does not describe the corpus checks today, so the runner's header comment is the place to
state the remap rule.

### 2. Annotated generator signatures (the rest of 2026-10-27 cause 1)

**Closed by N-gen (2026-12-03), in the commit that follows `638faba`.** The change below
is ported as diagnosed. The iteration owner (`evaluation/iteration.rs`) gains the two
generator-return uses (the async-only one skips the sync protocol; its cache key is 2), the
generator-return entry points, `createGeneratorType`, and `IterationResolver`, a port of
`IterationTypesResolver` that owns each protocol's global names and `resolveIterationType`.
The void stop and `checkGeneratorInstantiationAssignabilityToReturnType` are in
`type_checks/signatures.rs`. Diagnostic display of a reference now uses the reference's
actual symbol, so a failed relation that displays a merged lib global such as `Promise`
no longer refuses. Tests: `tests/type_generator_annotation.rs`, fixtures
`fixtures/types/native-generator-annotation`. See
[the plan's N-gen entry](flow-plan.md#n-gen-2026-12-03-annotated-generator-signatures).
The text below is the original diagnosis.

**Owner.** [`check_signature_declaration_completion`](../src/project/semantic/evaluation/type_checks/signatures.rs)
ports `checkSignatureDeclaration`. For an explicit return annotation on a valid generator,
it still returns `UnsupportedSemanticForm`, "native async/generator signature annotation
checks are pending" (lines 103–109). C-N1a closed only the async non-generator half.

**What TypeScript 7.0.2 does** (`internal/checker/checker.go`, `checkSignatureDeclaration`).
After `checkSourceElement(returnTypeNode)`, a valid generator calls
`getTypeFromTypeNode(returnTypeNode)`. If the result is `voidType`, it reports "A generator
cannot have a 'void' type annotation". Otherwise it calls
`checkGeneratorInstantiationAssignabilityToReturnType`, which:

1. gets the yield, return and next types, each with the singular
   `getIterationTypeOfGeneratorFunctionReturnType` (pinned `checker.go` line 29461 calls
   it three times):
   - For an explicit **any** annotation, the singular function returns nil before calling
     anything else (line 6195). The plural helper is never reached, and the caller's
     defaults give yield any, return any (the yield type) and next unknown.
   - Otherwise it calls the plural `getIterationTypesOfGeneratorFunctionReturnType`, which
     tries `getIterationTypesOfIterable` with use `GeneratorReturnType` (sync iterables
     only) or `AsyncGeneratorReturnType` (**async iterables only**; flag definitions near
     line 502), then `getIterationTypesOfIterator` with the sync or async resolver. A nil
     component falls back to the same defaults: any, then the yield type, then unknown.
2. calls `createGeneratorType` (line 20339) with the sync or async resolver:
   - The resolver's `resolveIterationType` passes yield and return types through unchanged
     for sync, and through `getAwaitedTypeEx` for async. A nil result becomes unknown.
   - It instantiates the global `Generator` / `AsyncGenerator`. If that global is absent, it
     falls back to `IterableIterator` / `AsyncIterableIterator`. If that is absent too, it
     performs the checked `IterableIterator` / `AsyncIterableIterator` lookup, which reports
     the missing global, and returns `emptyObjectType`.
3. relates the result to the annotation with `checkTypeAssignableTo`, error node the
   annotation.

**Change.** Port that branch at the same owner, extending the existing iteration-types
owner [`evaluation/iteration.rs`](../src/project/semantic/evaluation/iteration.rs). That
owner ports `getIterationTypesOfIterable` / `…OfIterator` and already looks up the
`Generator`, `AsyncGenerator`, `IterableIterator` and `AsyncIterableIterator` globals by
name, but it has no generator-return use or entry point.

- **Two generator-return uses, including an async-only one.** `IterationUse` today has
  only uses that allow sync iterables. In
  `iteration_types_of_iterable_worker_completion` (from line 361), the sync-protocol
  fast/slow lookup after an async miss (from line 402) runs unconditionally, and
  `cache_flags` always sets the sync bit.
  - `AsyncGeneratorReturnType` must skip the sync protocol entirely.
  - Its cache key must not set the sync bit, so that its result never shares a cache entry
    with a sync-allowing use.
  - For example, an async generator annotated `Iterable<number>` finds no async iterable or
    async iterator protocol, so every component falls back to its default.
  - This is a decision inside the existing owner, not a guard in the new caller.
- **The generator-return entry point and the singular wrapper,** with the any early-return
  in the singular wrapper and the caller's defaults in the check.
- **`createGeneratorType`,** through the same owner's global lookups, the awaited-type owner
  (`promises.rs`, `getAwaitedTypeEx` with its diagnostic) for async `resolveIterationType`,
  both fallbacks, the checked lookup and `emptyObjectType`.
- **The void diagnostic and the relation,** reusing `check_type_related_to_completion` for
  the diagnostic relation.

**Size.** Medium, somewhat larger than C-N1a: about 300–500 production lines, plus ordinary
oracle fixtures and final-query tests. The variants:

- sync and async generators;
- `void`;
- explicit `any`;
- an `Iterable`-only annotation;
- an `Iterator`-only annotation;
- an async generator annotated with a sync-only `Iterable<number>`, the async-only gate;
- the cache separation between a sync-allowing use and the async-only use on the same
  type;
- a mismatched `BadGenerator`-shaped interface;
- a missing `Generator` / `AsyncGenerator` global (`IterableIterator` /
  `AsyncIterableIterator` fallback);
- both globals missing (checked lookup, `emptyObjectType`);
- an awaited-type failure in the async `resolveIterationType`;
- the `noCheck` state.

**Corpus relevance.** None of the measured journeys depends on it: attempt-02 passed all
16. The corpus's `src` contains explicitly annotated generators, including multiline
declarations and generator methods, so this branch can affect Q5
`unsupported_semantic_form` counts. This record gives no count: a line-based regex scan
proved unreliable (it both missed multiline declarations and matched comments). Their
effect on Q5 is unmeasured.

### 3. Contextual JSX classification (2026-10-27 cause 2)

Closed in source by C-N1b, which forwards a typed reason from the source owner that ports
`getContextualType`'s parent dispatch, and confirmed by attempt-02. No change is proposed
until a Linux measurement shows otherwise.

### 4. Member timings and BackendModelInfo

There is nothing to diagnose without a measurement. The member-query design assessment
(C-N1l) remains the current analysis. The BackendModelInfo breach stays an open
final-validation obligation at the recorded 1.617× (Mac, 2026-10-27).

## Order for the fix run

1. Make the captures available: install git-lfs or repeat the materialization ruling.
2. Land diagnosis 1 with its test.
3. Run the registered journeys once on a cool machine.
4. If they pass, take the owner's ruling on the Linux settled-footprint measure, rebuild
   the Q5 collector with default limits (recording the effective limits), and run Q5 once.

Diagnosis 2 is independent product work that the journeys do not require.

# C-N1c: the remap, C-N0 here, and C-N1 measured (2026-12-02)

**Verdict: C-N1 FAILS on one gate, settled memory. Every correctness, equality and
timing gate passes.** (The user restated that gate on 2026-12-02; under it this
measurement passes. See [N-trim](#n-trim-memory-given-back-after-construction-searches-reference-searches-and-loads-2026-12-02).) The checkpoint was measured at head `bcba3ba` plus this increment's
uncommitted runner fix, on the same Linux machine as the blocked attempt above. It
follows the owner's decisions of 2026-12-02:

- git-lfs is installed, and the three captures are real files.
- The 1.5× rule is judged against C-N0 re-measured here, with a binary built from `1d20353`.
- Q5's settled-footprint gate is judged as settled **RSS** against 2,471,798,784 bytes.

| Run | Id / receipt | Result |
| --- | --- | --- |
| Registered `native-corpus-journeys` (head) | `vrun-f9efec67-dc69-45e2-99d1-009c7405f71f`, 19:50:33–19:53:59 UTC | passed, exit 0: direct 16/16, service 16/16 |
| Registered `harness-test -- tools/type-corpus-capture.test.mjs` | `vrun-93b033d1-4931-4369-8077-440792b6906f` | 14/14 passed |
| Registered `harness-test -- tools/type-corpus-capture.test.mjs tools/type-corpus-baseline.test.mjs` (after review fixes) | `vrun-95059977-effc-4a14-8a12-0ad4d4a7b188` | 20/20 passed |
| Registered `format` / `lint` | `vrun-beae8469-295e-427d-a46b-d379159a4b5c` / `vrun-8929e881-f99d-4087-b708-01ff4c48ce61`; after review fixes `vrun-89df4cfc-05c5-44af-be9b-f687edc028d1` / `vrun-bae42d5f-3ac4-4796-b92c-29d721f779fa` | passed |
| C-N0 journeys here (today's runner, `TSPARSE` = C-N0 binary, as the registered script runs it) | `.cc/temp/c-n1c/c-n0-journeys/` | ran to completion; 10/16 per path pass today's comparator (below) |
| Q5, head | `.cc/temp/c-n1c/q5-c-n1/constructs.json` (`24c3fcb2…`) | `complete: true`, every equality asserted |
| Q5, C-N0 binary | `.cc/temp/c-n1c/q5-c-n0/constructs.json` (`b3c5146b…`) | `complete: true`, every equality asserted |

All receipts are in `.cc/temp/c-n1c/`. The registered run was the one measurement, with no
rerun.

## 1. The runner fix

`verifyCapturedInputs` in [`tools/type-corpus-capture.mjs`](../tools/type-corpus-capture.mjs)
now owns the remap. Replay callers do not change their calls: the default argument,
`replayInputRoots()`, reads the two recorded roots from the single-threaded capture's
`input-manifest.json`:

| Recorded root | Local root |
| --- | --- |
| `physicalRoot` (`/Users/…/…-f03075/.cc/temp/command-center-aa484f4-corpus`) | `REPLAY_CORPUS`, this checkout's `.cc/temp/command-center-aa484f4-corpus` |
| package of `compiler.binary` (`/Users/…/.cache/compiler-oracles/typescript-darwin-x64-7.0.2/package`) | `sources().packageDir` (here `/home/alex/github/typescript-agent-tools/.cache/compiler-oracles/typescript-linux-x64-7.0.2/package`) |

The identity check stays exact:

- A recorded name that is not well-formed UTF-16 (a lone surrogate) is rejected as
  unsupported before any filesystem call. On Linux that call would encode the surrogate as
  U+FFFD and read a differently spelled file.
- A recorded path must lie under exactly one root at a `/` boundary. The rest must name a
  file inside that root: an empty, `.` or `..` segment is rejected before reading, since
  the filesystem would resolve it elsewhere. The rest is appended byte for byte, with no
  normalization or case folding.
- The local file is read, and any read error fails with its code (`ENOENT` and others
  stay distinct). The file must hash to the recorded sha256.
- Every failure names the recorded path. A read error or a different hash also names the
  local path it read. The rejections made before mapping name only the recorded input,
  because no local path exists yet: an ill-formed name, a path under no root or more than
  one, and an escaping segment.

Capture publication (`completeCapture`) now calls the module-private `verifyExactInputs`
and keeps the exact paths. The in-memory comparisons in the runners are untouched.
`REPLAY_CORPUS` is also the corpus path both replay runners load
(`native-corpus-journeys.mjs`, `native-corpus-load-baseline.mjs`), so one constant
decides where the corpus lives. [`docs/validation.md`](validation.md) describes the check.

Against the real captures, the final operation verifies 7,968/7,968 inputs of each of the
three captures, in 361–384 ms per capture (receipt `.cc/temp/c-n1c/verify-real-captures.json`,
module `68a1ab98…`). So every real input is a well-formed name and a normalized path under
its root.

**Which runner measured.** The registered run and both Q5 runs used the first version of
the fix (module `5d417ee1…`, the hash in the registered report's `toolingHashes`). Review
then found two inputs that version accepted and should not: a `.`, `..` or empty segment
after a root, and a lone surrogate. The final module (`68a1ab98…`) adds only those two
rejections. The receipt above shows all 7,968 real inputs pass them, so the measured runs
verified the same files the final runner verifies. They were not rerun.

The first version also broke an existing harness. `tools/type-corpus-baseline.test.mjs`
copies `type-corpus-capture.mjs` into an isolated fixture without
`vendor-typescript-libs.mjs`, which the module now imports. `member-probe.mjs` then exits
with `ERR_MODULE_NOT_FOUND` before the publication case can finalize its observations
(`.cc/temp/c-n1c/baseline-test-before-fix.txt`). The fixture now copies the dependency.

**Tests** ([`tools/type-corpus-capture.test.mjs`](../tools/type-corpus-capture.test.mjs),
seven new cases; registered `harness-test`
`vrun-95059977-effc-4a14-8a12-0ad4d4a7b188` ran it together with
`tools/type-corpus-baseline.test.mjs`: 20/20 passed). Each fixture keeps a correct file at the *recorded* path, so the old
exact-path check would accept it. To show the failures, the test file was run once against
HEAD's module with stub exports (`.cc/temp/c-n1c/test-without-fix.txt`). The nine existing
tests passed there, and the five new ones failed for these reasons:

| Case | Without the fix | With it |
| --- | --- | --- |
| Corpus and library inputs found under their local roots; the recorded tree then removed | `ENOENT` at the recorded path | passes |
| Missing local file; changed byte; dropped BOM (both paths named) | missing expected exception (old code read the intact recorded file) | fails as required |
| Changed library file under the package root | missing expected exception | fails as required |
| Path under no root; segment near-miss `…/corpus2/…`; the root itself | missing expected exception | fails as required |
| Default roots equal the manifest roots mapped to `REPLAY_CORPUS` and `sources().packageDir` | stub mismatch | passes |

The two later cases were run against the first version of the fix
(`.cc/temp/c-n1c/test-without-round2-fix.txt`). The first 14 tests passed there, and both
new ones failed with "missing expected exception". The dot-segment test stops at its first
case, so each of its four cases was also run alone against both versions
(`.cc/temp/c-n1c/dot-cases-check.txt`). Each case was accepted by the first version and
rejected by the final one. In every case the target file exists with the recorded digest
on both the recorded and the local side:

| Case | First version | Final |
| --- | --- | --- |
| `…/corpus/../outside.ts` (leaves the root) | accepted | rejected |
| `…/corpus/src/../a2.ts` (re-enters the root) | accepted | rejected |
| `…/corpus/./src/a3.ts` | accepted | rejected |
| `…/corpus//src/a4.ts` | accepted | rejected |
| `…/corpus/src/\uD800.ts`, with `src/\uFFFD.ts` present on both sides | accepted | rejected as unsupported |

## 2. C-N0 here

The C-N0 binary was built from `1d203535f29620e7c2c131ac127fafcad05e519f` in a temporary
detached worktree (`.cc/temp/c-n1c/c-n0-src`, since removed) with
`CARGO_TARGET_DIR=.cc/temp/c-n1c/c-n0-target` and `cargo build --offline --release --bin
tsparse`. It took 5 min 29 s with rustc 1.97.1, and `RUSTFLAGS` was unset. Binary:
`56a8f9cd1c15b411600d6491c4f1901a4033ebb799a8fa94cdb5e0969f030003`, 13,315,672 bytes,
service build `18ed87202fea08b4-2c8ee8`. The Mac's C-N0 binary (`e0208f6c…`) is a
different platform's build of the same source.

The build receipt `c-n0-build.txt` logged neither the commit, the toolchain nor the binary
hash. `c-n0-provenance.txt`, written after the worktree was removed and labelled so, adds:

- the binary's sha256 and the toolchain (rustc 1.97.1, `8bab26f4f`, LLVM 22.1.6);
- the build command;
- a check that the build's dependency file `tsparse.d` names none of the 24 source files
  that exist at HEAD but not at `1d20353`.

That check and the exact reproduction of every Mac C-N0 count below corroborate the
source. A later baseline build should log `git rev-parse HEAD`, `git status --short`,
`rustc --version --verbose`, `RUSTFLAGS` and the binary's sha256 before its worktree is
removed.

**Today's runner drives the old binary.** Every flag and output it uses exists in
`1d20353`: `--direct`, `--references`, `--type`, `--constructs`, `--json`, `--limit all`,
`--references-status --json`, `--references-stop`, and the coverage and status fields. Two
things differ, neither of which needed a change:

- Today's comparator (`40335e2c…`; C-N0's was `9519f617…`) permits only JSX gaps. The old
  binary's member answers still carry `flow_required` gaps, so all 12 member rows fail
  `unexpected semantic coverage gap`. Their answers and timings are recorded in full.
  Because the runner pairs service with direct only after a row's comparison passes, the
  old binary's member rows have no runner-asserted service/direct pairing.
- The runner's source snapshot hashes today's source (1,006 files) while running the old
  binary. It checks only that the source did not change during the replay, which held.

The old binary's answers equal the Mac C-N0's in every count recorded there:

- Member answers: annotated and contextual 5/7 occurrences, gaps flow_required 30 and
  jsx_typing_required 2. Jsx 2/9, gaps jsx 6 and flow 2, causes jsx 3 and flow 2.
- The five `--type` summaries have the same hashes.
- Q5: literals, examined, sites, and gaps by reason and by cause are identical for all
  four targets (for example, ApiError has 3,384 gaps: flow_required 2,147,
  unsupported_semantic_form 1,111, jsx 124, overload_recovery 2).

The answer bytes differ from the Mac's hashes because the answers carry absolute paths.
The C-N0 service reports its own defaults: 6,144 MiB and 60,000 ms.

## 3. Machine state and order

Measurements alternated binaries so each comparison ran in similar machine state:
1. C-N0 journeys, 19:45:53–19:50:08 UTC.
2. The registered C-N1 run, 19:50:31–19:53:59.
3. Q5 head, 19:54:16–20:03:45.
4. Q5 C-N0, 20:03:46–20:13:31.

Before each pass:
- No cargo, rustc, tsparse or other measurement process was running, apart from the
  pass's own wrapper.
- `top` showed 92.6–99.2% idle (93.2, 93.0, 99.2 and 92.6% in pass order). The neighbours were Chrome, gnome-shell, Xorg and
  next-server.
- 35 GB of disk was free, so no cleanup was needed.

`snapshot.sh` receipts hold `state`, `df`, `ps` and `top` for every pass. A 1-second
sampler recorded MHz, the cumulative core throttle count, load, the hottest thermal zone
and report mtimes during both journey passes.

| Point | `linux-lib.sh state` (local time) | Hottest zone |
| --- | --- | --- |
| Before C-N0 journeys | 14:45:53 mhz 3682 throttles 4784076 load 2.33 2.74 2.38 | 81 °C |
| Before registered run | 14:50:31 mhz 3539 throttles 4795028 load 2.62 3.06 2.62 | 88 °C |
| After registered run | 14:53:59 mhz 944 throttles 4818524 load 3.09 3.01 2.69 | 98 °C |
| Before Q5 head | 14:54:16 mhz 3424 throttles 4818540 load 2.54 2.89 2.66 | 85 °C |
| After Q5 C-N0 | 15:13:31 mhz 3480 throttles 4905116 load 2.21 2.41 2.48 | 95 °C |

**Throttling ran through every pass.** Measured in throttle events per second:

| Pass | Throttle events per second |
| --- | ---: |
| Registered direct | 110 |
| Registered service | 134 |
| C-N0 direct | 49 |
| C-N0 service | 16 |
| Q5 head | about 96 |
| Q5 C-N0 | about 55 |

The 1-second sampler recorded a hottest zone of 100 °C during both journey passes. The
Q5 passes have no sampler. Their collector records MHz and the throttle count before and
after each query, but no temperature. Their only thermal readings are at pass boundaries:
85 °C before and 94 °C after Q5 head, and 78 °C before and 95 °C after Q5 C-N0. A sample
is marked **T** below when the throttle counter rose during it. Direct journey rows are
placed by the sampler, which locates each row by its report save. Q5 rows use the
collector's before/after reads.

The head's direct times varied by more than 2× between rounds: round 1 took 6.8–17.9 s,
round 2 6.4–10.1 s. The slowest round-1 row, contextual-member at 17,873 ms, is marked T.
The three round-1 `--type` rows that took 12.9–14.7 s saw no throttle events, so the
throttle counter does not explain the variance. It is recorded, not attributed. The C-N0
binary's direct rows were steadier (10.5–16.3 s).

## 4. Gate ledger

The gates are the plan's C-N1 entry as amended by
[the acceptance policy](flow-acceptance-policy.md) and the owner's 2026-12-02 decisions.
Ratios are C-N1 ms ÷ C-N0-here ms, unrounded inputs, by mode, operation, id and round.

| Gate | Verdict | Evidence |
| --- | --- | --- |
| Registered journeys pass per path | **PASS** | direct 16/16, service 16/16; `replayComplete` true; inputs verified (7,968) before and after each capture's rows |
| Member journeys: exact groups after only permitted JSX omissions; no `flow_required` | **PASS** | annotated and contextual: 1 group, 7 occurrences, gaps jsx_typing_required 2 (causes jsx 2); jsx-member: 1 group, 2 occurrences, gaps jsx 7 (causes jsx 4); no omitted causes; exit 1 `partial` |
| Five `--type` summaries unchanged | **PASS** | `b037bd35…`, `f5994371…`, `51f9b4b4…`, `dc4b6520…`, `284f5c3f…`, each against its native capture (`predicate-callback` against `no-truncation-observations.json`); no issues; exit 0 |
| Warm member ≤ 7,000 / 7,000 / 4,000 ms | **PASS** | below |
| Direct member ≤ 1.5× C-N0 here | **PASS** | 0.616–1.391×, below |
| Direct `--type` ≤ 1.5× C-N0 here | **PASS** | 0.529–1.191× |
| Warm `--type` ≤ 1.5× C-N0 here | **PASS** | 0.309–0.742× |
| Cold service observation (not gated) | reported | annotated-member r1: 9,942.505 ms (C-N0 here 16,551.418 ms) |
| Direct/service and round equality | **PASS** | all 16 service rows byte-equal to direct (stdout, stderr, exit, signal; runner-asserted), and all round-2 rows equal round 1 (hashes in `journeys-analysis.json`); one service generation, stopped and exited |
| Q5 results, reasons, equality | **PASS** | four targets: `identicalToRound1` and `identicalToDirect` all true and asserted; no `flow_required` at root or cause; no omitted causes; no signals; stderr empty |
| Q5 direct and warm ≤ 1.5× C-N0 here (16 samples) | **PASS** | 0.654–1.318×, below |
| BackendModelInfo (open obligation) | **within 1.5× here** | direct 0.732 / 0.675×, warm 1.257 / 1.160×. The Mac breach (1.617×, 2026-10-27) is not reproduced against C-N0 measured here |
| Settled footprint ≤ 2,471,798,784 bytes, as settled RSS | **FAIL** | 4,871,028,736 bytes at 0, 10, 30 and 60 s (1.971×); diagnosis below |
| Cleanup | PASS | every service stopped and exited, runtime directories removed, temporary worktree removed, no `tsparse` process |

### Member and `--type` timings

| Path | Operation / id | Round | C-N0 here ms | C-N1 ms | Ratio or ceiling | Verdict | Throttled (C-N1 / C-N0) |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| direct | member / annotated-member | 1 | 14449.011 | 16727.742 | 1.158 | PASS | T / T |
| direct | member / contextual-member | 1 | 14048.436 | 17873.391 | 1.272 | PASS | T / T |
| direct | member / jsx-member | 1 | 11585.780 | 16121.475 | 1.391 | PASS | – / T |
| direct | type / annotated-member | 1 | 12346.918 | 13782.346 | 1.116 | PASS | – / – |
| direct | type / contextual-member | 1 | 12182.512 | 12913.347 | 1.060 | PASS | – / – |
| direct | type / inferred-factory | 1 | 12343.604 | 14705.720 | 1.191 | PASS | – / – |
| direct | type / jsx-member | 1 | 12709.875 | 9342.778 | 0.735 | PASS | T / – |
| direct | type / predicate-callback | 1 | 12103.290 | 6829.169 | 0.564 | PASS | T / – |
| direct | member / annotated-member | 2 | 16292.409 | 10028.946 | 0.616 | PASS | T / – |
| direct | member / contextual-member | 2 | 15698.167 | 10118.572 | 0.645 | PASS | T / T |
| direct | member / jsx-member | 2 | 12536.813 | 8333.435 | 0.665 | PASS | T / T |
| direct | type / annotated-member | 2 | 10469.624 | 6595.093 | 0.630 | PASS | T / T |
| direct | type / contextual-member | 2 | 11695.939 | 6507.884 | 0.556 | PASS | T / T |
| direct | type / inferred-factory | 2 | 12334.825 | 6527.575 | 0.529 | PASS | T / – |
| direct | type / jsx-member | 2 | 11979.735 | 6446.105 | 0.538 | PASS | T / – |
| direct | type / predicate-callback | 2 | 12107.786 | 6743.831 | 0.557 | PASS | T / – |
| service | member / annotated-member | 1 | 16551.418 | 9942.505 | cold, not gated | reported | pass-level T / T |
| service | member / contextual-member | 1 | 4266.658 | 3611.237 | ≤ 7,000 ms (52%) | PASS | pass-level T / T |
| service | member / jsx-member | 1 | 943.240 | 2034.623 | ≤ 4,000 ms (51%) | PASS | pass-level T / T |
| service | type / annotated-member | 1 | 433.955 | 237.384 | 0.547 | PASS | pass-level T / T |
| service | type / contextual-member | 1 | 342.524 | 239.961 | 0.701 | PASS | pass-level T / T |
| service | type / inferred-factory | 1 | 444.440 | 300.783 | 0.677 | PASS | pass-level T / T |
| service | type / jsx-member | 1 | 314.614 | 233.308 | 0.742 | PASS | pass-level T / T |
| service | type / predicate-callback | 1 | 387.952 | 284.759 | 0.734 | PASS | pass-level T / T |
| service | member / annotated-member | 2 | 3806.992 | 3404.930 | ≤ 7,000 ms (49%) | PASS | pass-level T / T |
| service | member / contextual-member | 2 | 3588.013 | 3414.691 | ≤ 7,000 ms (49%) | PASS | pass-level T / T |
| service | member / jsx-member | 2 | 836.493 | 1921.252 | ≤ 4,000 ms (48%) | PASS | pass-level T / T |
| service | type / annotated-member | 2 | 548.035 | 241.114 | 0.440 | PASS | pass-level T / T |
| service | type / contextual-member | 2 | 756.316 | 233.896 | 0.309 | PASS | pass-level T / T |
| service | type / inferred-factory | 2 | 821.462 | 303.210 | 0.369 | PASS | pass-level T / T |
| service | type / jsx-member | 2 | 415.429 | 226.961 | 0.546 | PASS | pass-level T / T |
| service | type / predicate-callback | 2 | 449.476 | 275.732 | 0.613 | PASS | pass-level T / T |

Service rows under a second are too short for the 1-second sampler to place, so they carry
their pass's marking. Warm jsx-member is 2.16–2.30× the C-N0 binary's time here. That
ratio is not gated: the amendment replaced it with the 4,000 ms ceiling, which both rounds
meet at about half. Peak direct RSS was 2.76–3.09 GB for C-N1 and 2.73–2.95 GB for C-N0.

### Q5

Both runs used `--project tsconfig.native-corpus.json --constructs --at ROOT --json --limit
all`, with the four roots in order:
- two direct rounds under GNU `time -v`;
- one private service (`TSPARSE_SERVICE_DIR` under `/tmp`, idle 600 s), initialized by the
  lexical calibration query;
- two warm rounds;
- RSS samples at 0, 10, 30 and 60 s with no request between them;
- final status, then a scoped stop.

`TSPARSE_MAX_MEMORY_MB` and `TSPARSE_QUERY_TIMEOUT_MS` were unset, so the services
reported their own defaults: head 8,192 MiB / 120,000 ms, C-N0 6,144 MiB / 60,000 ms.
Collector guards were 300,000 ms and 512 MiB output buffers.

The collector, `.cc/temp/c-n1c/measure-constructs.mjs` (`23f84c49…`), was rebuilt from
the C-N0 and attempt-02 descriptions:
- It verifies all 7,968 captured inputs through the fixed remap before and after.
- For the head binary, it refuses unless the registered direct report passed with the
  same binary hash.
- It records `identicalToRound1` and `identicalToDirect` by stdout/stderr hash, exit and
  signal, and fails `complete` unless every one is true.

| Target | Run | Literals / examined | Sites | Gaps | Gaps by reason | Causes by reason |
| --- | --- | ---: | ---: | ---: | --- | --- |
| ApiError | C-N1 | 156,594 / 14,136 | 177 | 1,210 | unsupported_semantic_form 923, jsx 285, overload_recovery 2 | unsupported 925, jsx 285, error_type 6, overload 4 |
| ApiError | C-N0 here | 156,594 / 14,136 | 176 | 3,384 | flow_required 2,147, unsupported 1,111, jsx 124, overload 2 | flow 2,149, unsupported 1,111, jsx 124, error_type 6, overload 4 |
| BackendModelInfo | C-N1 | 156,594 / 22,020 | 9 | 1,392 | unsupported 831, jsx 556, overload 5 | unsupported 836, jsx 556, error_type 15, overload 10 |
| BackendModelInfo | C-N0 here | 156,594 / 22,020 | 9 | 5,368 | flow 3,929, unsupported 1,227, jsx 207, overload 5 | flow 3,934, unsupported 1,227, jsx 207, error_type 15, overload 10 |
| PortableMcpConfig | C-N1 | 156,594 / 8,594 | 122 | 788 | unsupported 519, jsx 267, overload 2 | unsupported 521, jsx 267, error_type 6, overload 4 |
| PortableMcpConfig | C-N0 here | 156,594 / 8,594 | 103 | 2,325 | flow 1,497, unsupported 716, jsx 110, overload 2 | flow 1,499, unsupported 716, jsx 110, error_type 6, overload 4 |
| SpecRevision | C-N1 | 156,594 / 22,643 | 99 | 1,315 | unsupported 895, jsx 418, overload 2 | unsupported 897, jsx 418, error_type 6, overload 4 |
| SpecRevision | C-N0 here | 156,594 / 22,643 | 95 | 5,701 | flow 4,318, unsupported 1,184, jsx 197, overload 2 | flow 4,320, unsupported 1,184, jsx 197, error_type 6, overload 4 |

Every outcome is `partial`, exit 1. Gaps without omitted causes: all. Site lists are
complete (`sites` equals `coverage.sites`). These counts are product outcomes, not native
expectations.

| Path | Target | Round | C-N0 here ms | C-N1 ms | Ratio | Verdict | Throttle events (C-N1 / C-N0) |
| --- | --- | --- | ---: | ---: | ---: | --- | --- |
| direct | ApiError | 1 | 33721.980 | 24538.175 | 0.728 | PASS | 4,362 T / 7,302 T |
| direct | BackendModelInfo | 1 | 37778.909 | 27647.629 | 0.732 | PASS | 4,566 T / 7,886 T |
| direct | PortableMcpConfig | 1 | 32500.029 | 21271.018 | 0.654 | PASS | 3,566 T / 0 |
| direct | SpecRevision | 1 | 43601.175 | 28565.647 | 0.655 | PASS | 6,272 T / 0 |
| direct | ApiError | 2 | 37249.770 | 25010.442 | 0.671 | PASS | 5,288 T / 1,502 T |
| direct | BackendModelInfo | 2 | 40408.079 | 27266.515 | 0.675 | PASS | 5,866 T / 2,794 T |
| direct | PortableMcpConfig | 2 | 32355.177 | 31309.513 | 0.968 | PASS | 7,604 T / 0 |
| direct | SpecRevision | 2 | 40549.824 | 46650.014 | 1.150 | PASS | 9,220 T / 2,906 T |
| warm | ApiError | 1 | 27304.212 | 33579.540 | 1.230 | PASS | 0 / 0 |
| warm | BackendModelInfo | 1 | 28913.589 | 36333.255 | 1.257 | PASS | 38 T / 1,570 T |
| warm | PortableMcpConfig | 1 | 19724.082 | 22156.068 | 1.123 | PASS | 1,584 T / 590 T |
| warm | SpecRevision | 1 | 29478.723 | 38861.848 | 1.318 | PASS | 0 / 3,324 T |
| warm | ApiError | 2 | 25887.250 | 32105.459 | 1.240 | PASS | 646 T / 538 T |
| warm | BackendModelInfo | 2 | 30074.949 | 34878.436 | 1.160 | PASS | 2,590 T / 0 |
| warm | PortableMcpConfig | 2 | 18629.119 | 24451.942 | 1.313 | PASS | 0 / 1,006 T |
| warm | SpecRevision | 2 | 28806.781 | 36465.357 | 1.266 | PASS | 2,908 T / 2,312 T |

On this machine 7 of the head's 8 direct construction searches are faster than C-N0's
(0.654–0.968×). Direct SpecRevision round 2 is 15% slower (1.150×; 9,220 throttle events,
the most of any Q5 sample). All 8 warm searches are 12–32% slower. The warm rows are under 1.5× and are recorded without a
cause. Peak direct RSS: head 4.34–5.40 GB, C-N0 4.17–5.05 GB.

**Settled memory** (service VmRSS; PSS and `ps` RSS agree within 2.4 MB):

| | Head | C-N0 binary here |
| --- | ---: | ---: |
| After the lexical load | 2,800,640,000 | 2,797,867,008 |
| After the 8 warm queries | 4,346,302,464 → 4,871,028,736 | 4,205,862,912 → 4,829,777,920 |
| Settled, 0 / 10 / 30 / 60 s | 4,871,028,736 (all four) | 4,829,777,920 (all four) |
| Peak (VmHWM) | 5,800,239,104 | 5,343,866,880 |
| Against 2,471,798,784 | **FAIL**, 1.971× | over, 1.954× |

The head settles 0.85% above the C-N0 binary measured the same way. That would pass the
plan's original relative bound ("within 5% of C-N0"), but the owner ruled the absolute
ceiling, so the verdict is FAIL. The ceiling is 1.05 × the Mac's settled `phys_footprint`;
the Mac's settled **RSS** in the same C-N0 run was 3.81 GB (see C-N0 baseline). By the
ruled measure, the C-N0 binary itself does not meet the ceiling on this machine. Even
before any construction search, both services are about 330 MB over it right after the
load.

## 5. Diagnosis: settled RSS after construction searches

**Owner.** `Answered::after` in [`src/service/mod.rs`](../src/service/mod.rs) (line 1497,
called at line 1676) decides what the service does after answering a request. It returns
`Answered::Release` for `ProjectRequest::ValueFlow` only, and `Answered::Rest` for every
other request, `--constructs` and the load included. The release itself is owned by
`allocator::release_free_memory` (`malloc_trim(0)` under Linux and glibc). The design
records the choice in [flow-design.md, "Memory after a served
request"](flow-design.md#memory-after-a-served-request): "Releasing after other operations
was measured and rejected". The [measurement behind
it](value-flow-arena-evidence.md#after-value-flow-only-not-after-every-request) covered
warm outlines, which gave back 7–21 MB, and the cold load, which gave back 279 MB (not
taken). Construction searches were not measured. This is a tool decision about service
memory, not a TypeScript rule: no TypeScript 7.0.2 function owns it.

**Confirmed, measured and inferred.**

- *Confirmed from source:* the service never releases free allocator memory after a
  construction search or after the load.
- *Measured in Q5:* total resident memory only (VmRSS, PSS and `ps` RSS). The first
  construction search raised it from 2.80 GB after the load to 4.35 GB (VmHWM 5.06 GB).
  Later searches raised it to 4.87 GB (VmHWM 5.80 GB). It stayed flat for 60 s after the
  last answer. The C-N0 binary, which has no release at all, settles 41 MB lower.
- *Inferred, not measured:* that the excess is freed memory held in glibc arenas rather
  than live data. Q5 did not separate live from free bytes (no `mallinfo2`, no trim
  probe), so how much a release would reclaim after a construction search is unknown.
  The inference rests on V7k's and V8b's value-flow measurements, which found the same
  retention and a 514 MB reclaim. It is also consistent with the Mac, where
  `phys_footprint` excludes such free pages, and C-N0's settled RSS (3.81 GB) exceeded
  its footprint (2.35 GB).

**Smallest change to try.** The source supports making `Answered::after` return `Release`
for `ProjectRequest::Constructs` as well. Possibly also release once after the load
publishes a generation: V8b measured 279 MB there and left it untaken, and the service is
already about 330 MB over the ceiling right after the load.

- **Size.** Small: a match arm or two, plus a service test like V8b's that a constructs
  request asks the release thread once and a failed one still asks, each shown to fail
  without the arm.
- **Unmeasured.** Both the bytes it reclaims and its cost after a construction search.
  The only cost figure, about 0.1 s off the reply path (106–137 ms), was measured after
  value flow.
- **Proof.** A test of the ask, then a Q5 settled-RSS rerun. After value flow, the same
  release settled the service at 2,145–2,390 MB (V8b, C-V1), with 1,951 MB live.
  Construction searches may leave more in the reuse cache. Whether the settle falls under
  2,471,798,784 bytes is open until that rerun.

**Not the cause.** The C-N0 binary shows the same retention, so nothing between N0 and
N9 introduced it. The 41 MB difference between the binaries is not attributed. The head's
peak is 456 MB higher.

## 6. Other carried items

- **Annotated generator signatures**: diagnosis 2 of the blocked attempt above, closed
  by N-gen (2026-12-03). Not exercised by the journeys. Q5's `unsupported_semantic_form` counts
  (519–923 per target) include whatever it contributes. Unmeasured.
- **BackendModelInfo**: within 1.5× of C-N0 here in all four samples. The obligation's
  closure is the owner's to decide: the recorded breach was against the Mac's C-N0.

## 7. Receipts and cleanup

All under `.cc/temp/c-n1c/`:

| Receipt | Contents |
| --- | --- |
| `registered/` | `stdout.txt`, `stderr.txt`, `exit.txt`, `interval.txt`; both reports (`0c5acbe4…`, `0c934ea4…`); build inputs (`cb7f7fd3…`, 1,006 sources, digest `85fc3063…`); `state*.txt`; `sampler.tsv` |
| `c-n0-journeys/` | the same set for the C-N0 binary; reports `12299450…`, `75594795…` |
| `q5-c-n1/`, `q5-c-n0/` | every stdout and stderr; `constructs.json` |
| `q5-c-n1-state.txt`, `q5-c-n0-state.txt` | machine state around each Q5 run |
| `journeys-analysis.json` (`39ff385b…`), `q5-analysis.json` (`90a4a018…`) | every pairing and ratio |
| `c-n0-build.txt` | the C-N0 build |
| `head-prebuild.txt` | the head release was already current, `38e0d50e…`, the same binary as the blocked attempt |
| `test-without-fix.txt` | the test file run against HEAD's module |
| `test-without-round2-fix.txt`, `dot-cases-check.txt` (`dot-cases-check.mjs`, `round1/`) | the later cases run against the first version of the fix |
| `baseline-test-before-fix.txt` | `tools/type-corpus-baseline.test.mjs` failing with `ERR_MODULE_NOT_FOUND` before its fixture copied the dependency |
| `verify-real-captures.json` (`verify-real-captures.mjs`) | the final module against all three real captures, with timings |
| `c-n0-provenance.txt` | the C-N0 binary's provenance, written after the build |
| `measure-constructs.mjs`, `analyze-journeys.mjs`, `analyze-q5.mjs`, `summarize-journeys.mjs`, `sampler.sh`, `snapshot.sh`, `run-*.sh` | the scratch tools |

The C-N0 build directory `c-n0-target/` (145 MB) is kept for a later comparison.

Tracked changes are limited to the runner fix:
- `tools/type-corpus-capture.mjs` (final `68a1ab98…`; the measured runs used `5d417ee1…`, see section 1)
- `tools/type-corpus-baseline.test.mjs` (its isolated fixture copies `vendor-typescript-libs.mjs`)
- `tools/native-corpus-journeys.mjs` (`2b945359…`; corpus constant only)
- `tools/native-corpus-load-baseline.mjs` (`265467b5…`; corpus constant only)
- the test file `tools/type-corpus-capture.test.mjs`
- `docs/validation.md`
- this record and the plan entry

Nothing was committed. The temporary worktree is removed (`git worktree list` shows only
the canonical checkout and this worktree). Every service was stopped and its process
exited. No `tsparse` process and no `/tmp/tsparse-q5-*` or `/tmp/tsparse-corpus-*`
directory remains. The corpus, fixtures, `.cc/temp/v7b` and `.cc/temp/perf-investigation`
were only read.

# N-trim: memory given back after construction searches, reference searches and loads (2026-12-02)

**Verdict: C-N1 PASSES on this machine under the restated settled-memory gate**, both
with C-N1c's head reading and with this increment's. Every other C-N1c gate verdict
stands. This increment also makes the service give memory back after construction
searches, reference searches and loads. With that change Q5 settles at 2,153,058,304
bytes on the fourth candidate's release, which owner ruling `8e43b732` accepts for the
final source; that is also under the original figure.

## The restated gate

The user's decision of 2026-12-02:

> C-N1's settled-footprint gate on this machine is **1.05 × C-N0's settled RSS measured
> here: 5,071,266,816 bytes** (C-N0 settled at 4,829,777,920; the original rule was
> 1.05 × the Mac C-N0's settled `phys_footprint`). C-N1c's head read 4,871,028,736
> bytes, a pass under the restated gate. And the service should give memory back after
> `--constructs` and after a load.

| Settled service RSS after Q5 | Bytes | Restated gate 5,071,266,816 | Original 2,471,798,784 (information) |
| --- | ---: | --- | --- |
| C-N1c head (`38e0d50e…`), 0–60 s | 4,871,028,736 | **PASS** (0.961×) | over (1.971×) |
| N-trim fourth candidate (`26e4c67e…`, accepted for the final source by ruling `8e43b732`), 10, 30 and 60 s | 2,153,058,304 | **PASS** (0.425×) | under (0.871×) |
| N-trim third candidate (`dbd7d407…`), 10, 30 and 60 s | 2,140,471,296 | PASS (0.422×) | under (0.866×) |
| N-trim second candidate (`3e92e4bf…`), 10, 30 and 60 s | 2,212,114,432 | PASS (0.436×) | under (0.895×) |
| N-trim first candidate (`67e187bc…`), 10, 30 and 60 s | 2,187,595,776 | PASS (0.431×) | under (0.885×) |

## 1. What each request leaves free

**Method.** A throwaway probe of head `746e725` (binary `a4a19bc1…`; diffs
`.cc/temp/n-trim/probe-*.diff`). After each served connection the serving thread logs
the following, read on the corpus service under `tsconfig.native-corpus.json` with its
own `TSPARSE_SERVICE_DIR` and default limits:
- VmRSS and `mallinfo2`;
- with `TSPARSE_PROBE_TRIM=each`, how long a `malloc_trim(0)` took and how much
  resident memory it gave back;
- after a load, once the load's background free (`Release::Background`) has ended,
  the same again: a second trim.

Because every request is trimmed, each starts from a trimmed service, and its figure is
what it alone leaves.

Passes (scripts `.cc/temp/n-trim/scripts/per-request.sh`, `kinds.sh`; receipts
`.cc/temp/n-trim/measure/*/probe.log` and `client.log`):
- `each-1` and `each-2`: the load, the four Q5 targets, a member query, `--type`, an
  outline.
- `kinds-each`: the load, all three member and all five `--type` roots of the native
  captures, a search by name, a member query twice more, one construction search, an
  outline. Its `--show` request failed CLI validation (exit 2, `--show requires exactly
  one of --at or --name`) and never reached the service.
- `off-1`: observes the `each` sequence without trimming.

**One rule for `each-1`.** It ran while a local test build competed for the processor.
Its memory figures are used, its times are not.
- **Memory figures** come from all three trimming passes.
- **Trim and free times** come from `each-2` and `kinds-each` only.

| After | Requests (memory / times) | RSS given back by a trim | Trim |
| --- | --- | ---: | ---: |
| The load (first request, Q5's calibration query), at the answer | 3 / 2 | 188–219 MB | 32–35 ms |
| The same load, once its background free ended | 3 / 2 | 98–111 MB more (299–317 MB with the first) | 33 ms (about 0.07 s with the first) |
| `--constructs`, Q5's four targets | 9 / 5 | 1,502–2,112 MB | 125–152 ms |
| `--references --at` on a member, the three member roots | 7 / 6 | 402–612 MB | 71–91 ms |
| `--references --name ApiError` | 1 / 1 | 55 MB | 8 ms |
| `--type`, the five roots | 7 / 6 | 58–102 MB | 7–14 ms |
| `--outline` | 3 / 2 | 10–15 MB | 4–56 ms |

- **The load's background free.** It took 0.24 s in `each-2` and `kinds-each` (0.55
  and 0.59 s in `off-1` and `each-1`). It was still running at the first answer in
  every pass.
- **Untimed.** The service makes one trim after the wait. That single trim of the
  load's 0.3 GB was not timed on its own.
- **What is live.** Once the load's background free has ended, `mallinfo2` shows the
  same live memory after every request: 1,692 MB in blocks plus 259 MB mapped, as V8b
  found. At the first answer, while that free still ran, it showed 1,808–1,819 MB in
  blocks plus 259–624 MB mapped.
- **What a trim restores.** Every trim made after the load's background free had ended
  returns the service to 2,136–2,200 MB. The trim at the first answer, during the free,
  left 2,238–2,609 MB (`kinds-each` 2,609,127,424 bytes, then 2,143,039,488 after the
  second trim).
- **Without trims** (`off-1`), the service holds 4,140–4,525 MB after the four
  construction searches and settles at 4,280 MB. Later member, `--type` and outline
  requests reuse that free memory rather than adding to it.
- **Not measured.** Show and edit requests were not probed.

**Triggers chosen.**
- `--constructs`, value flow, and both reference requests (`ProjectRequest::ReferenceSearch`,
  which `--references` sends, and the library's `References`). A member search leaves
  about a quarter of the settled service free. A search by name leaves little, and its
  trim costs as little.
- Any request that loaded a new generation, the first or a refresh. The trim waits for
  the load's background free to end; at the answer it would miss about 100 MB of the
  load's 0.3 GB.
- Not `--type` or outline: at most about 100 MB each (5% of the settled service), which
  the next request reuses.
- Show and edit, not measured, do not ask either.

## 2. The change

Owner: `Answered::after` in [`src/service/mod.rs`](../src/service/mod.rs). It now
decides on the request's kind and on whether the answer loaded a new generation:
`handle` compares `ProjectSession::generation` before and after the query.

The release still runs on the existing `Releaser` thread (`tsparse-trim`), asked at once
after the connection closes. It never runs on the reply path and is never deferred.

Before it releases, the release thread waits for the background frees of load-only
state that had begun when the release was asked for:
- **Numbering.** `free_in_background` in [`src/project/mod.rs`](../src/project/mod.rs),
  owned with `Release::Background`, numbers each background free in the order it began.
  It keeps the free among the running ones until the state is dropped.
- **The mark.** `LoadsFreeing::now()` marks the frees begun so far, and
  `LoadsFreeing::wait` waits for those, never for one begun later.
- **Taken when asking.** `Releaser::settle`, on the serving thread, takes the mark without
  waiting and sends it through the release channel. The release thread waits for it and
  then calls `allocator::release_free_memory`.
- **Asks that arrive during a release.** The release thread holds every distinct mark it
  has been sent, makes one release per mark in order, and answers with each release every
  ask that release's wait covered. So each queued load or refresh is given back once its
  own free ends, never only with the last one's.
- **Pending asks.** When no release thread can start, or the one started ends before
  it has taken every ask, each ask stays pending with its own mark (`Releaser::settle`).
  The failure is reported as V8b reports release-thread failures, and the next served
  connection delivers the asks unchanged. A refresh in between does not extend what they
  wait for, and its own release is asked for with its own mark.
- **Review round 1.** The first candidate waited until no free was running, so
  overlapping refreshes could keep an earlier trim pending.
- **Review round 2.** The second candidate took its mark on the release thread when it
  took the ask, so a refresh that began freeing in between still delayed the earlier
  release.
- **Review round 3.** The third candidate kept only the latest of the marks queued
  during a wait, so an intermediate refresh's freed pages waited for the last
  refresh's free. A failed restart kept only a flag, so the retry took a new mark.
- **Review round 4** (owner ruling `8e43b732`). The fourth candidate ignored a failed
  send to a restarted thread, so asks it never took were cleared and reported as
  delivered. Now they stay pending and the failure is returned.

No value-flow, solver, fact or semantic code changed. The allocator is unchanged apart
from its module comment. Final source diff: `.cc/temp/n-trim/final5-source.diff`
(`474db4e6…`).

**Q5 and the overlap ran on the fourth candidate.** Under owner ruling `8e43b732` they
are accepted without a new measurement:
- **What was measured.** The release `26e4c67e…`, built from `final4-source.diff`
  (`a7bec5c2…`).
- **First difference.** `#[cfg(test)]` and its comment on `Releaser::ask`, a wrapper the
  service never calls (`final4-to-final.diff`).
- **Second difference.** The round-4 fix, which changes only what `settle` does when a
  restarted release thread ends before taking its asks. None did in those runs.

## 3. Tests

Each is shown to fail without what it pins. Mutation runs on the final source, receipts
in `.cc/temp/n-trim/tests4/`:

| Test | Pins | Mutation and run | Fails at |
| --- | --- | --- | --- |
| `service::tests::constructs_references_and_loads_ask_for_a_release_and_others_do_not` | On a real session through `serve_connection`: the first load, a construction search, a member search as `--references` sends it (`ReferenceSearch`) and as the library does (`References`), and a refresh after an edit ask for a release; outline and `--type` requests that loaded nothing do not | no `Constructs` arm, `vrun-3bd18a91-6ec8-47e8-9750-48e88a491ada` | "constructs" |
| | | no `References` arm alone, `vrun-f7b0d6c8-0ab2-4794-8765-787420823659` | "library references" |
| | | no `ReferenceSearch` arm alone, `vrun-736ded2c-4736-4495-83ce-1cbfa2cd0bc1` | "references" |
| | | loads ignored, `vrun-5ddc6917-3b3b-41ea-ae2b-20c15ed44f8f` | "first load", "refresh"; the restart test too |
| | | every request releasing, `vrun-6a8f6c9c-b3fc-443f-8264-27146c5586cd` | every outline and `--type` entry; V8b's two tests too |
| `service::tests::a_release_is_made_on_the_release_thread_even_after_it_ended` | A release that could not start is retried after the next served connection, here an outline on a session already loaded, which asks for none itself | pending asks delivered only by a connection that asks itself, `vrun-6c2af9bc-b45e-4921-bffc-0a93d21b186a` | two releases where three are due (and the next test) |
| `service::tests::a_pending_release_keeps_its_mark` (round 3; revised in round 4) | A pending ask keeps its own mark. It is delivered by a connection that refreshed, which asks for its own release (`Release`). The pending release is made while the refresh's free (1 s) runs, and the refresh's own release after that free ends: releases `[false, true]` | the retry takes a new mark, as the third candidate did, `vrun-fbd1e074-db1d-47b4-aa80-39fefdb2d1ef` (round-3 form of the test) | "the pending release waited for the refresh's free" |
| | | the refresh's mark not appended while an older one is pending, `vrun-045163e0-b9c1-48ee-84c8-b12bcfd3b880` | releases `[false]`: the refresh never released |
| `service::tests::asks_a_restarted_thread_did_not_take_stay_pending` (round 4) | A restarted release thread that ends before it takes its asks leaves them pending, and the failure is returned; the next connection, asking for nothing itself, delivers them | a failed send after a restart ignored, as the fourth candidate did, `vrun-318a6252-170d-4114-86b3-f127d7624a4a` | `settle` returned `Ok` and the ask was lost |
| `service::tests::each_queued_load_has_its_own_release` (round 3; revised in round 4) | Behind a busy release thread, a load and two refreshes ask in turn. The second's release is made once its free (600 ms) ends, while the third's (2 s) runs. The last release is made once the third's free ends | one release for the latest mark held, as the third candidate did, `vrun-690d40b5-b4f2-4a67-b9af-bc3e7ec7a916` (round-3 form) | releases (false,false), (false,false), (true,true) |
| | | the final mark dropped once it is the only one left, `vrun-c858c667-67dc-4ce6-b8aa-0f3eb993162a` | no release once the third free ended (and the pending-mark and late-refresh tests) |
| `service::tests::the_release_thread_waits_for_a_loads_background_free` | Through `Releaser::start`: `ask` returns while a load's background free (500 ms) still runs, and the release is made only after it ends | the release thread's wait removed, `vrun-9ec10631-43b9-42ba-93c9-dd45c08c8057` | "the release was made while the load's state was being freed" |
| | | the wait moved into `settle`, on the serving thread, `vrun-643129db-0bf6-4bb7-9a24-d957d85491ad` | "the serving thread waited for the load's state to be freed" |
| `service::tests::a_later_refresh_does_not_put_off_an_earlier_release` | Through a real `Releaser`, busy with an earlier release: a load's release is made while a refresh's free (5 s), begun right after the ask and before the thread takes it, still runs | the mark taken by the release thread, as the second candidate did, `vrun-40cd93cc-f809-49d7-865e-e844ab8fd3a1` | "the load's release waited for the refresh's free" (and the pending-mark test) |
| `project::release_tests::waiting_for_loads_freed_outlasts_a_background_free` | `LoadsFreeing::wait` returns only after a running background free has ended | the wait made a no-op, `vrun-7a67ca16-c215-42f3-9011-d57d651dd9d1` | "the state was still being freed" (and the next test) |
| `project::release_tests::a_later_free_does_not_hold_up_a_wait_for_an_earlier_one` | A free that begins after the mark does not hold up its wait | wait for every running free, as the first candidate did, `vrun-7dc81dc5-0807-48f5-97d2-ca1fa7a6c5d5` | "the wait lasted until the later free ended" (460 others pass) |

Receipts: the round-4 runs are in `.cc/temp/n-trim/tests5/`, the others in `tests4/`.
The binary's and the library's unit tests pass on the fourth candidate
(`vrun-3367e7df-6362-4bdd-8cce-db9e6ea6830c`), and the binary's on the final source
(`vrun-603dd124-743c-4c0f-aba0-9cee93302c0f`).

**The slow-free tests run alone** (`alone_with_frees`). Marks cover every background
free in the process. Run in parallel, the 5 s free of the late-refresh test made the
round-4 forms of the queued-load and pending-mark tests fail locally: their first
releases waited for it. So the four tests that start slow frees take one lock. Each
begins once earlier frees have ended and ends once its own have.

Earlier candidates' runs, each followed by a review that found a gap:
- **First** (`.cc/temp/n-trim/tests/`, passing `vrun-cc1f8168…`): its mutations removed
  both reference arms together, and the worker's wait and the retry were untested.
- **Second** (`tests2/`, passing `vrun-bed9999d…`): its worker test passed with the wait
  on the serving thread, and nothing exercised a refresh beginning between the ask and
  the release thread taking it.
- **Third** (`tests3/`, passing `vrun-a8ab3aac…`): no test queued asks for more than one
  later refresh, and the restart test retried on an unchanged generation.
- **Fourth** (`tests4/`, passing `vrun-3367e7df…`). Its pending-mark test settled the
  refresh as `Rest`, so a refresh mark that was never appended went unseen. Its
  queued-load test stopped before the last refresh's release, so a dropped final mark
  went unseen. Nothing sent to a thread that ended at start.

## 4. Q5

The unchanged C-N1c collector (`.cc/temp/c-n1c/measure-constructs.mjs`, `23f84c49…`,
through `run-q5.sh n-trim4`) ran on a release of the fourth candidate (`26e4c67e…`,
built from the snapshot `.cc/temp/n-trim/final4-src/`). Owner ruling `8e43b732` accepts
it for the final source; section 2 states the difference. It ran with default limits (8,192 MiB,
120,000 ms) and without `--require-direct-report`, since the registered journeys were not
rerun. Receipts: `.cc/temp/c-n1c/q5-n-trim4/`, `q5-n-trim4.log`,
`q5-n-trim4-state.txt`; analysis `.cc/temp/n-trim/q5-analysis4.json`.

- `complete: true`, and every equality assertion holds.
- All 16 stdouts are byte-identical to C-N1c's head run (same sha256 per target and
  round). So are the counts: gaps 1,210 / 1,392 / 788 / 1,315, no `flow_required`.
- So the journeys' answers cannot change either, and the registered
  `native-corpus-journeys` was not rerun.

| Settled | VmRSS | PSS | Restated 5,071,266,816 | Original 2,471,798,784 |
| --- | ---: | ---: | --- | --- |
| 0 s (read 0.03 ms after the last answer, while the release ran; `ps` RSS 3,461,369,856) | 4,236,435,456 | 4,125,421,568 | PASS | over |
| 10 s | 2,153,058,304 | 2,150,662,144 | PASS | under |
| 30 s | 2,153,058,304 | 2,150,662,144 | PASS | under |
| 60 s | 2,153,058,304 | 2,150,662,144 | PASS | under |

- **Peak.** VmHWM 5,190,684,672, against C-N1c head's 5,800,239,104.
- **After the calibration load.** 2,643,140,608 (`smaps_rollup` RSS 2,436,124,672, `ps` RSS 2,348,068,864, VmHWM
  2,790,416,384), read as the answer arrived, while the post-load release ran.
- **Each warm search.** The figure read right after each answer, before its release
  ends, is 3.74–4.28 GB.

Timings against C-N1c's C-N0 readings here. Every sample had throttle events, so every
sample is throttled (column 6). The direct samples started at a one-minute load of
0.6–1.8.

| Path | Target | Round | C-N0 ms | N-trim ms | Ratio | Throttle events (N-trim / C-N0) |
| --- | --- | --- | ---: | ---: | ---: | --- |
| direct | ApiError | 1 | 33721.980 | 24035.3 | 0.713 | 4,498 T / 7,302 T |
| direct | BackendModelInfo | 1 | 37778.909 | 26655.9 | 0.706 | 4,368 T / 7,886 T |
| direct | PortableMcpConfig | 1 | 32500.029 | 20836.7 | 0.641 | 3,182 T / 0 |
| direct | SpecRevision | 1 | 43601.175 | 28581.0 | 0.656 | 4,862 T / 0 |
| direct | ApiError | 2 | 37249.770 | 25069.8 | 0.673 | 4,678 T / 1,502 T |
| direct | BackendModelInfo | 2 | 40408.079 | 27024.1 | 0.669 | 5,602 T / 2,794 T |
| direct | PortableMcpConfig | 2 | 32355.177 | 20534.3 | 0.635 | 3,088 T / 0 |
| direct | SpecRevision | 2 | 40549.824 | 28474.9 | 0.702 | 5,590 T / 2,906 T |
| warm | ApiError | 1 | 27304.212 | 19310.6 | 0.707 | 3,668 T / 0 |
| warm | BackendModelInfo | 1 | 28913.589 | 22080.7 | 0.764 | 4,020 T / 1,570 T |
| warm | PortableMcpConfig | 1 | 19724.082 | 14795.9 | 0.750 | 2,330 T / 590 T |
| warm | SpecRevision | 1 | 29478.723 | 22569.4 | 0.766 | 4,426 T / 3,324 T |
| warm | ApiError | 2 | 25887.250 | 19672.8 | 0.760 | 4,364 T / 538 T |
| warm | BackendModelInfo | 2 | 30074.949 | 21732.0 | 0.723 | 5,050 T / 0 |
| warm | PortableMcpConfig | 2 | 18629.119 | 14808.9 | 0.795 | 2,256 T / 1,006 T |
| warm | SpecRevision | 2 | 28806.781 | 22858.4 | 0.794 | 4,006 T / 2,312 T |

**All 16 pass the 1.5× gate (0.635–0.795×).**

**Earlier candidates.** All had byte-identical answers.

| Candidate | Settled at 10–60 s | 0 s, during the release | Timings | Machine |
| --- | ---: | ---: | --- | --- |
| Third (`dbd7d407…`, `.cc/temp/c-n1c/q5-n-trim3/`, `q5-analysis3.json`) | 2,140,471,296 | 2,810,384,384 | 1.071–1.349× | load 2.0–3.1 |
| Second (`3e92e4bf…`, `q5-n-trim2/`, `q5-analysis2.json`) | 2,212,114,432 | 3,069,677,568 | 1.108–1.365× | load 2.5–3.6, up to 88 °C |
| First (`67e187bc…`, `q5-n-trim/`, `q5-analysis.json`) | 2,187,595,776 | 4,266,741,760 | 0.634–1.297× | load 1.3–1.5 |

Their direct rounds, which do not use the service, moved with the machine as well: 0.63–0.74×
on a quiet machine, 1.07–1.36× on a busy one.

## 5. The overlap cost after a construction search

Script `.cc/temp/n-trim/scripts/overlap.mjs`, three passes on the same binary
(receipts `.cc/temp/n-trim/measure/overlap-final4/`, `overlap-final4.txt`,
`overlap4-state.txt`). Each pass ran one `--constructs` PortableMcpConfig, then a short
warm query sent the moment its answer arrived, two more right after it, and three 3 s
later. It used the outline of `src/lib/api/errors.ts` and then the `--type`
inferred-factory root, each after its own construction search.

| Query | Before the search | Sent as the answer arrived (1st) | 2nd and 3rd | 3 s later |
| --- | ---: | ---: | ---: | ---: |
| outline | 52–64 ms | **104–112 ms** | 52–62 ms | 53–70 ms |
| `--type` | 185–232 ms | **254–400 ms** | 182–224 ms | 184–221 ms |

- **Who pays.** The query that runs during the release waits about 0.05 s (outline) to
  0.07–0.2 s (`--type`); the trim takes 125–152 ms. After value flow, V8b measured
  107–155 ms for the same kind of outline. The queries after it are not slowed.
- **Earlier candidates.** On busier machines they measured:
  - outline 97–191 ms against 45–102;
  - `--type` 273–535 ms against 176–343;
  - in one pass, two more `--type` queries slowed after it.

  So a query that arrives during the release can take up to about 0.2 s longer.
- **Throttling.** Samples with throttle events are counted in each receipt.
- **Decision unchanged.** The cost falls on at most a few requests within about 0.15 s
  of a construction search, which itself takes 15–37 s. It is the same order as the cost
  the owner accepted for value flow (ruling `01735c32`).

**Value flow (C-V1).** Not remeasured. After a value-flow answer the service released
before this change too. The only new step on that path is the wait for a load's
background free, which has ended long before a 40 s value-flow answer. So C-V1's
service figure is not expected to change.

## 6. Receipts and cleanup

All under `.cc/temp/n-trim/` unless noted:
- `probe-src/` and `bin/probe-tsparse` (`a4a19bc1…`);
- the measured fourth candidate: `final4-src/`, `bin/final4-tsparse` (`26e4c67e…`),
  `final4-build.txt`; the final source: `final5-src/`;
- the earlier candidates:
  - `final3-src/` and `bin/final3-tsparse` (`dbd7d407…`);
  - `final2-src/` and `bin/final2-tsparse` (`3e92e4bf…`);
  - `final-src/` and `bin/final-tsparse` (`67e187bc…`);
- `measure/`, `tests/` through `tests5/`, `scripts/`;
- Q5 under `.cc/temp/c-n1c/q5-n-trim*`.

Every service was stopped and exited. No `tsparse` process and no `/tmp/tsparse-ntrim*`
directory remains. Nothing was committed.
