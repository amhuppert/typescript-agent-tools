# C-N1e: exact-key declaration candidate index experiment

**Experiment complete; adoption recommendation: inconclusive, retain the scan.**
All 26 fixed requests preserve raw stdout/stderr, exits and signals, and both
explicit six-file public compatibility batches pass. The index reduced observed
warm Q3 wall durations by **0.65–7.25%** (six-request total **4.09%**, 21,739.825 →
20,850.555 ms). Annotated Q3 saves 171–182 ms per warm request, contextual Q3
150–317 ms, and JSX Q3 15–54 ms. Direct Q3 improvements are **0.41–3.21%**;
initialization improves 6.85%. The Q4 control also improves 1.17–2.82% warm and
1.31% direct. Every pair favors the prototype, but these are modest changes in
one baseline-first matrix with two warm rounds and uncontrolled host/order
conditions; they do not isolate the index's causal contribution.

The accounted added representation is **5,122,320 bytes (4.885 MiB)**: 5,000,096
measured payload bytes plus 122,224 bytes attributed to per-file headers. The
header contribution is inferred from the new 16-byte field, not a measured
baseline/prototype SharedFacts size delta (see storage accounting below). Storage
is modest and the ownership is plausible: one immutable facts-owned slice with existing policy
left in place. However, this cost applies to every frozen file, and the small,
uneven end-to-end benefit is not strong enough here to select a permanent
optimization and undertake its additional native-backed proof work. This is an
**inconclusive benefit/cost decision**, not proof that indexing is useless or
that the original scan caused the historical regression. Leave the scan in the
delivered tree; the owner can choose a later bounded step. The 1.5× C-N1 bound
is not used as a requirement for this feasibility recommendation.

The prototype, diagnostic and temporary test are archived and removed; exact
source restoration, the registered restored release build, final format/lint and
process cleanup are recorded below. Only this report and current C-N1e plan status
remain as permanent changes. **C-N1 remains FAILED; Q5/settled-footprint acceptance
remain blocked and Part V stopped.**


## Authority, alternatives and exact contract

The [selected C-N1e](flow-plan.md#c-n1e-compare-a-declaration-candidate-index-with-the-scan)
and this run's [charter](../.cc/run-docs/run-30861471-d803-4989-98b9-367ec1b3bc26.declaration-index/charter.md)
govern. They select an index comparison without the additional lookup-frequency
census advised by C-N1d. The exact production equality predicate establishes
indexability independently of repeat frequency. Later implementation authority
governs older proposal-only wording. C-N1d's counts are neither exclusive time
nor evidence of historical regression causation.

The Ousterhout comparison assumes ENVELOPE.md's local single-operator CLI/service,
concurrent worktrees, immutable file reuse/refresh and large-project latency/memory
constraints. The unchanged scan adds no storage or construction work and keeps
candidate discovery trivial, but visits unrelated declarations on every demand.
The prototype pays one immutable index per frozen file, including files that never
receive this query, and moves exact candidate discovery into the facts owner.
It avoids a semantic cache's lifetime/invalidation obligations. This is a concrete
tradeoff between lookup work and retained structural data, not a generic indexing
platform (P01/P08/P12: account for added complexity, preserve policy ownership,
compare alternatives).

The complete [prototype patch](../.cc/temp/c-n1e/prototype.patch) changes exactly
`collect/facts.rs`, `inputs.rs`, and `native_inputs.rs`:

- At `From<CollectedFacts> for Facts`, collect the existing checked `DeclId`s of
  declarations with `Some(native_span)`. Sort in place by native kind number,
  exact existing `usize` span endpoints, then declaration ID. Freeze the IDs into
  one `Box<[DeclId]>` in `SharedFacts`; equal keys retain every ID in original
  declaration order. `None` spans cannot match the production `Some(span)` query.
- Two partition points select the exact kind/span range. No first-wins or
  last-wins collapse occurs. The index stores no keys, FileIds, checker state,
  symbols, completion values or query results. `DeclId::new` reuses the existing
  checked representation; collection already assigns these IDs. Spans undergo
  no new narrowing conversion. `SharedFacts` travels through its existing Arc;
  both Loading and Retained `BindingFiles::File` borrow the same index.
- The production call acquires this candidate slice **after** unchanged alias
  and Module association precedence. The test-only anchor question still scans.
  Both feed the existing role/header reducer, with its raw/ordinary paths intact.
- That reducer still excludes FunctionType/ConstructorType intermediate
  call/construct roles, and excludes a constructor-local parameter only when
  its existing full-file inner scan finds the same native kind/span's
  parameter-property role. It still acquires headers in declaration order;
  no candidates or a missing header yields `NotRetained`, while distinct
  retained headers produce the same ambiguous-role `Pending` failure at the
  same point. No fallible acquisition is sorted, cached or eagerly performed.

Inspected neighboring operations retain distinct final policies, but several ask
**the same exact kind/span candidate question**: `declaration_local_symbol`,
`select_parameter_type_name`, and the nested parameter-property `.any` in the
role reducer. Production adoption must route these candidate lookups through
the same facts-owned operation under AGENTS.md's one-owner rule, while preserving
their local-symbol, reference/cardinality, and role/failure decisions. The nested
comparison also admits `None` spans today; narrowing it must preserve that case
rather than assuming every declaration has a span. `parameter_property_table`
currently finds the first `DeclKind::Parameter` at the span; adoption must prove
its correspondence to the native Parameter kind before using that exact range,
then preserve its role filter and first-match order. `native_declaration` asks
a separate kind/anchor/cardinality question. All these scans remained unchanged
in this bounded prototype. Broader candidate-owner routing adds adoption work
and could add benefit not measured here; this run supports neither an estimate
nor a performance claim for that broader implementation. C-N1d counted 4,747,023
nested predicates per annotated/contextual Q3 and 325,786 for JSX; these are
work counts, not exclusive time or predicted savings. `SiteMap` sorts and
deliberately collapses duplicate sites; it cannot supply this multiset and was
not changed. `NativeInputs` remains a Copy borrowed view. Call caches, lexical
rules, headers, service policy, CLI/public interfaces and unrelated allocations
were untouched.

## Reproduction and image provenance

All new scratch evidence is under [`.cc/temp/c-n1e`](../.cc/temp/c-n1e/).
The [baseline archive](../.cc/temp/c-n1e/baseline-source.tar.gz),
[before manifest](../.cc/temp/c-n1e/before-manifest.json),
[archive identity](../.cc/temp/c-n1e/baseline-source-archive.json),
[paired patch manifest](../.cc/temp/c-n1e/patch-manifest.json), `originals/`, and
`prototype-source/` bind exact bytes above unchanged HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`. All **986** baseline build inputs equal
C-N1d's baseline, including untracked inputs under `src`, `vendor`, `.cargo`,
plus Cargo.toml, Cargo.lock and build.rs. Every build has its own before/after
inventory and separately named executable. The patch applies to these archived
working bytes, not to HEAD alone. [patch-replay.json](../.cc/temp/c-n1e/patch-replay.json)
confirms applying it to copied originals produces the exact prototype hashes.

Reproduction drivers are [preserve.py](../.cc/temp/c-n1e/preserve.py),
[build.py](../.cc/temp/c-n1e/build.py),
[prototype.py](../.cc/temp/c-n1e/prototype.py),
[controller.py](../.cc/temp/c-n1e/controller.py),
[verify-local-corpus.mjs](../.cc/temp/c-n1e/verify-local-corpus.mjs),
[validate.py](../.cc/temp/c-n1e/validate.py),
[diagnostic.py](../.cc/temp/c-n1e/diagnostic.py),
[restore.py](../.cc/temp/c-n1e/restore.py), and
[analyze.py](../.cc/temp/c-n1e/analyze.py). Use a fresh disposable worktree and
new evidence destinations; original observations must remain recoverable. The
review annotation to the relocated cached receipt preserves its original bytes
separately and is identified below; other measurement receipts are unchanged.
Controllers use exclusive per-image output directories and foreground children, await queries,
admin commands and monitors, and stop on drift. No historical runner that
writes old acceptance reports was invoked.

All release builds used exactly
`cctl validate run storage-benchmark-build --queue-if-busy --scope full`
(with `--json` only selecting receipt representation). The first successful
baseline invocation was cached and reused C-N1d's restored executable; its
`builds/baseline-cached` receipt and `bin/tsparse-baseline-cached` remain archived.
It exposed no compiler process and was not used for timing.
[cached-build-relocation.json](../.cc/temp/c-n1e/cached-build-relocation.json)
records its renamed archive path. The relocated `binary.json` now includes a
review annotation identifying its current cached archive and warning that its
original `path` names the fresh baseline today. The original receipt bytes are
preserved in `review-advice-01/originals/.cc/temp/c-n1e/builds/baseline-cached/binary.json`;
The cached image hash and all original observation fields are unchanged.
To obtain actual-build compiler evidence, only build.rs's timestamp was advanced, without changing a
byte; the next registered build produced the measured baseline. The original
timestamp was saved and restored. No direct cargo build bypassed validation.

The actual canonical registered wrapper and common script are copied with hashes
in [registered-wrapper](../.cc/temp/c-n1e/registered-wrapper/). Observed wrapper
and child ancestry/cwd bind the process observations to this worktree. Their
command is `cargo build --offline --release --jobs 2 --bin tsparse --bench references`.
`RUST_BUILD_JOBS=4` belongs to common test setup; this build's explicit `--jobs 2`
governs. No caller environment injection into cctl is assumed.

The fresh builds record their own PATH and RUSTC, RUSTUP_TOOLCHAIN,
RUSTC_WRAPPER, RUSTC_WORKSPACE_WRAPPER, RUSTFLAGS and CARGO_ENCODED_RUSTFLAGS
settings. Compiler metadata was obtained with that recorded PATH/overrides;
observed rustc PIDs and `lsof` mappings independently identify
`/usr/local/Cellar/rust/1.99.1/bin/rustc`, SHA-256
`b81938e1cb5bc1459f11f2b7dfff3c7655ffdb739bd106fdfde40f7e31f7c4cd`:
Homebrew rustc 1.99.1, commit `58cf8f9c35b355199727627d07ae34a4e2846d67`,
x86_64-apple-darwin, LLVM 23.1.4. See [provenance-checks.json](../.cc/temp/c-n1e/provenance-checks.json) and each build's `compiler.json`,
`process-environment.json` and `observer-errors.json`. This improves provenance
for these builds; it does not retroactively prove C-N1d's compiler identity.
Build.rs embeds a fresh service identity, so byte-identical restored source does
not imply identical executable hashes.

| Image | Registered run | UTC interval (2026-10-27) | Executable SHA-256 |
| --- | --- | --- | --- |
| baseline-cached | `vrun-b7ee34bd-c6a5-4d1d-8547-82ad65497aac` | 2026-10-27T18:58:16.037936+00:00 → 2026-10-27T18:58:17.114295+00:00 | `d2a03bffb6f5e596c9c028497ce9559100b74a873d772a28dc016ac4b5983559` |
| baseline | `vrun-cf1cbd01-0eed-49f9-9509-b4149434934a` | 2026-10-27T18:59:28.430856+00:00 → 2026-10-27T19:04:37.929017+00:00 | `1727f5e36cb92a44bb794a39c63a1e49032b53b51fd3f06e3b4664988a14144b` |
| prototype | `vrun-e518b198-bb47-4a11-8a49-9883d2fa1ffa` | 2026-10-27T19:08:32.693627+00:00 → 2026-10-27T19:13:41.872605+00:00 | `024af4a089a55dd5b761fdf67fea6c473b886b093a0f69a723ab157c7128847a` |
| restored | `vrun-ef387969-1403-47f5-831d-8aeacc7bc885` | 2026-10-27T19:17:53.070951+00:00 → 2026-10-27T19:23:21.892539+00:00 | `a33bb6b2d4a17a25d6705712e9d314846f3c29afcb7a9cb82ab4881c626dbf70` |

UTC-bracketed `stdout.bin`/`stderr.bin` retain raw registered validation tails
beside each receipt, rather than relying on a later cctl status as timing evidence.
Tests, builds and measurements were sequential; no task build/test overlapped a
query service. The C-N1c executable remains
`960af041beae11b8416f569a8421a1865061a3ee4d006c82b13a8218e3204fa8`.

## Bounded public compatibility evidence

Test-first is intentionally skipped for this throwaway behavior-preserving spike.
Both implementations should return the same results; no artificial semantic RED
was manufactured. Baseline and prototype ran the same explicit command:

```text
cctl validate run test --queue-if-busy --require-match -- tests/type_global_merge.rs tests/type_function_symbols.rs tests/type_members.rs tests/type_parameter_selection.rs tests/member_references.rs tests/reference_session.rs
```

Both passed, matching all six files with zero skips (28 test functions in the
inspected source). [test-files.json](../.cc/temp/c-n1e/test-files.json) records
exact test bytes/counts; [test-provenance.json](../.cc/temp/c-n1e/test-provenance.json)
hashes existing fixtures, native controls and support. No TypeScript compiler
experiment or golden regeneration ran here.

| Public file | Existing final assertions and native source |
| --- | --- |
| `type_global_merge.rs` (1) | 14 type summaries and healthy outcomes under checked/noCheck configs: cross-file interface/type-parameter identity, nested members/this, overloads and computed getter context. `fixtures/types/native-global-merge`; `tools/type-native-global-merge-oracle.test.mjs` pins 7.0.2. |
| `type_function_symbols.rs` (1) | Recursive function summaries, source spellings and graph self-reference; 7 markers, strict/loose, expanded/unexpanded. `fixtures/types/function-symbols`; `tools/type-function-symbol-oracle.test.mjs`. Its native arrow control is **not** included in this Rust file. |
| `type_members.rs` (5) | First merged value precedence across five line-break forms and BOM/astral prefixes; literal/escaped keys; canonical generic inventory order/types/origin counts; shared type-parameter/property declared-versus-value questions; computed-name expression selection. `fixtures/types/native-member-tables`; `tools/type-member-tables-oracle.test.mjs`. The shared T/property case is not a constructor parameter-property test. |
| `type_parameter_selection.rs` (3) | Own declared parameters versus uses, exact raw/decoded name anchors, merged canonical parameters, expansion constraints/defaults and located unresolved-constraint failure. `fixtures/types/native-parameter-selection`; `tools/type-parameter-selection-oracle.test.mjs`. These are type parameters, not constructor-local parameters. |
| `member_references.rs` (3) | CLI Q3 identity excluding unrelated equal names, partial/error-type coverage, directed union/synthetic groups, escaped/numeric decoded inventory under three configs. `fixtures/types/member-search-core`; `tools/type-member-search-core-oracle.test.mjs` uses the pinned shared-checker hook, with the documented decoded-candidate normalization. |
| `reference_session.rs` (15) | Unchanged generation reuse; edits, failed refresh, additions/deletions, inherited config, package/dependency changes, symlink retargeting, absent include roots, automatic types, special/unreadable inputs, and type result after edit. It checks existing `fixtures/references` markers and Project/session equality. Refresh/IO controls also encode the product contract; this is not a fresh native comparison. |

The six integration targets do not compile the library's `#[cfg(test)]` anchor
path. The prototype's changed `declaration_symbol` test-only adapter was therefore
not compiled or exercised by those batches; no prototype `--lib` run was made.
Existing lib tests in `src/project/binding/retained.rs` are directly relevant,
notably `retained_function_constructor_type_nodes_keep_both_native_symbol_roles`,
which calls the anchor operation after Project load for function/constructor,
generic/abstract, line-break and BOM variants. These tests were not part of this
experiment's evidence. Before adopting or reviving the prototype, run baseline
and candidate with `cctl validate run test --queue-if-busy --require-match -- src/lib.rs`
(the registered wrapper selects `--lib`), alongside the explicit public files.
This follow-up is deferred rather than reinstalling the restored spike; it does
not replace the native-backed final-outcome obligations below.

These public assertions do not exhaust exact-span/kind distinctions, collocated
roles, FunctionType/ConstructorType overwrite behavior, constructor parameter
locals/property roles, missing headers, ambiguous-role failures or their order,
or all file-reuse/refresh identity changes. Production adoption still requires
native-backed final-outcome proof for those cases. The later structural
differential below is neither a native oracle nor a replacement for those tests.

| Registered validation | Run | Result | Matched files | UTC interval |
| --- | --- | --- | --- | --- |
| baseline-compatibility | `vrun-923c0f36-4177-45f0-9791-89cd2e0ff684` | passed | 6 | 2026-10-27T18:57:06.245521+00:00 → 2026-10-27T18:57:57.663429+00:00 |
| prototype-compatibility | `vrun-64943173-a136-4d83-b877-bf7e0145b10a` | passed | 6 | 2026-10-27T19:06:27.967878+00:00 → 2026-10-27T19:08:29.163990+00:00 |
| storage-diagnostic | `vrun-c418ae52-da94-4a42-9d6a-d4ade7a739f1` | passed | 1 | 2026-10-27T19:15:51.237992+00:00 → 2026-10-27T19:17:48.708003+00:00 |
| restored-debug-check | `vrun-2c2ab481-07d7-4b3f-bcb6-3865ce59e63f` | passed | 1 | 2026-10-27T19:23:29.229109+00:00 → 2026-10-27T19:26:16.210680+00:00 |
| format | `vrun-9507aa24-863a-4339-9fab-154dfb46e65f` | passed | full | 2026-10-27T19:26:24.086340+00:00 → 2026-10-27T19:26:36.368537+00:00 |
| lint | `vrun-dac0a39a-697c-4b69-ac11-8c07aaa24401` | passed | full | 2026-10-27T19:27:03.967068+00:00 → 2026-10-27T19:29:30.614344+00:00 |

## Fixed matrix, corpus and complete outcomes

Each image ran exactly four direct requests, annotated Q3 initialization, then two
warm rounds of four; **13 per image, 26 total**, with no sampled query, replacement,
extra timing round or benchmark sweep. `IMAGE/schedule.json` and every request's
`started.json`/`receipt.json` retain expanded argv, cwd, environment, UTC/monotonic
intervals, exit/signal and raw stream hashes. Argv comes from C-N1d's retained
baseline receipts:

```text
EXECUTABLE [--direct] --project tsconfig.native-corpus.json OP --json --limit all --at POSITION FILE
```

| Case | OP | POSITION | FILE |
| --- | --- | --- | --- |
| Q3 annotated | --references | 236:3 | src/lib/specs/execution-service.ts |
| Q3 contextual | --references | 24:5 | src/lib/specs/workflow-cleanup-port.ts |
| Q3 JSX | --references | 7:3 | src/components/CollapsibleText.tsx |
| Q4 annotated | --type | 236:3 | src/lib/specs/execution-service.ts |

Cwd is `.cc/temp/command-center-aa484f4-corpus`; the original snapshot is located
by `fixtures/types/command-center/aa484f4-2026-10-12/snapshot-provenance.json`.
Before, between images, after the timed runtime, and after the separate diagnostic,
the scratch verifier retained the
mandatory immutable C-N0 original comparison. Each original/local tree has 8,071
directories, 73,482 files and 103 symlinks, with content digest
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
All 7,968 captured union inputs match (7,879 original-prefix remaps and 89 external
libraries), with Git identities, independent inodes, native captures,
generated/absent inputs, locks and manifests checked. See
`corpus-verification-{before,between,after,after-diagnostic}.json` and their raw verifier streams.
Neither corpus nor native captures were written.

All corresponding baseline/prototype stdout/stderr bytes, exits and signals match.
Within each image, repeated and direct/service results also match. Q3 remains
partial exit 1, Q4 exit 0; stderr is empty and signals absent. Partial gaps and
failure/recovery causes are included in raw comparison, without JSON
normalization. [comparison.json](../.cc/temp/c-n1e/comparison.json), request
`equality.json` files and raw streams retain the checks. Historical C-N1/C-N1d
results provide context, not replacement expectations or historical causation.

Ordinary memory/timeout variables were unset: 6144 MiB / 60000 ms. Each service
used its own short runtime and 120-second idle timeout. After every query,
doctor/status/PID/mapped executable/hash/start/build/generation 1/limits checks
passed; direct requests also checked private-service absence.

| Image | PID | Build | Started unix | Private runtime | Verified state |
| --- | --- | --- | --- | --- | --- |
| baseline | 59210 | 18e27806278a1f38-c28c | 1793127934 | /tmp/cn1e-xq7nkz09 | 1; 6144 MiB / 60000 ms; idle 120 s |
| prototype | 71963 | 18e27884c2c5a660-f3d9 | 1793128487 | /tmp/cn1e-sdmsb_8t | 1; 6144 MiB / 60000 ms; idle 120 s |

Each service stopped through its exact private runtime/configuration endpoint,
with PID exit, post-stop absence and runtime removal verified before any later
build or other image's service. Query/admin/monitor children were awaited. No
fallback signal or unrelated process termination was needed.

## Every paired timing and host condition

Times are foreground-controller wall durations, not exclusive evaluator CPU.
Blocking `Popen.wait()` observes child completion without the predecessor's
up-to-50-ms timeout polling; a separate timer bounds hung children. Measurement
includes process launch/reaping, file setup, a small started-receipt write and
timer-thread setup/scheduling. This overhead was not separately calibrated and
is relevant to the short Q4 control. Host monitoring also adds shared overhead.
Timed release paths contain no counters, shadow scans, logging or alternate
validation mode.

| Request | Baseline ms | Prototype ms | Delta ms | Prototype / baseline | Exit both |
| --- | --- | --- | --- | --- | --- |
| direct-1-member-annotated-member | 12705.021 | 12297.408 | -407.612 | 0.9679 | 1 |
| direct-2-member-contextual-member | 12185.342 | 12135.734 | -49.609 | 0.9959 | 1 |
| direct-3-member-jsx-member | 10438.180 | 10225.605 | -212.575 | 0.9796 | 1 |
| direct-4-type-annotated-member | 8178.250 | 8071.100 | -107.151 | 0.9869 | 0 |
| init-member-annotated-member | 12889.980 | 12006.800 | -883.180 | 0.9315 | 1 |
| warm-1-1-member-annotated-member | 4251.803 | 4069.685 | -182.118 | 0.9572 | 1 |
| warm-1-2-member-contextual-member | 4375.602 | 4058.530 | -317.072 | 0.9275 | 1 |
| warm-1-3-member-jsx-member | 2364.437 | 2310.643 | -53.794 | 0.9772 | 1 |
| warm-1-4-type-annotated-member | 191.791 | 189.554 | -2.237 | 0.9883 | 0 |
| warm-2-1-member-annotated-member | 4222.700 | 4051.965 | -170.734 | 0.9596 | 1 |
| warm-2-2-member-contextual-member | 4182.765 | 4032.455 | -150.310 | 0.9641 | 1 |
| warm-2-3-member-jsx-member | 2342.519 | 2327.277 | -15.242 | 0.9935 | 1 |
| warm-2-4-type-annotated-member | 193.379 | 187.921 | -5.458 | 0.9718 | 0 |

Ratios below 1 favor the prototype; every observation is retained, including any
regression. No request was retried for timing. Load is host 1/5/15-minute load,
recorded immediately before and after each timed child:

| Request | Baseline before → after | Prototype before → after |
| --- | --- | --- |
| direct-1-member-annotated-member | 2.79/2.46/2.44 → 2.74/2.47/2.45 | 2.71/3.03/2.80 → 2.91/3.06/2.81 |
| direct-2-member-contextual-member | 2.74/2.47/2.45 → 2.93/2.52/2.46 | 2.91/3.06/2.81 → 2.77/3.03/2.80 |
| direct-3-member-jsx-member | 2.93/2.52/2.46 → 2.93/2.54/2.47 | 2.77/3.03/2.80 → 2.72/3.01/2.80 |
| direct-4-type-annotated-member | 2.93/2.54/2.47 → 3.16/2.60/2.49 | 2.72/3.01/2.80 → 2.68/2.99/2.79 |
| init-member-annotated-member | 3.16/2.60/2.49 → 3.19/2.63/2.51 | 2.68/2.99/2.79 → 3.13/3.07/2.83 |
| warm-1-1-member-annotated-member | 3.19/2.63/2.51 → 3.09/2.62/2.50 | 3.13/3.07/2.83 → 3.12/3.07/2.83 |
| warm-1-2-member-contextual-member | 3.09/2.62/2.50 → 3.17/2.65/2.51 | 3.12/3.07/2.83 → 2.95/3.04/2.82 |
| warm-1-3-member-jsx-member | 3.17/2.65/2.51 → 3.17/2.65/2.51 | 2.95/3.04/2.82 → 2.96/3.04/2.82 |
| warm-1-4-type-annotated-member | 3.17/2.65/2.51 → 3.17/2.65/2.51 | 2.96/3.04/2.82 → 2.96/3.04/2.82 |
| warm-2-1-member-annotated-member | 3.17/2.65/2.51 → 3.15/2.65/2.51 | 2.96/3.04/2.82 → 2.88/3.02/2.81 |
| warm-2-2-member-contextual-member | 3.15/2.65/2.51 → 3.14/2.66/2.52 | 2.88/3.02/2.81 → 2.89/3.02/2.81 |
| warm-2-3-member-jsx-member | 3.14/2.66/2.52 → 3.21/2.68/2.52 | 2.89/3.02/2.81 → 2.89/3.02/2.81 |
| warm-2-4-type-annotated-member | 3.21/2.68/2.52 → 3.21/2.68/2.52 | 2.89/3.02/2.81 → 2.89/3.02/2.81 |

Baseline: 68 host snapshots, 2026-10-27T19:04:49.332873+00:00–2026-10-27T19:06:14.408247+00:00; 1-minute load 2.74–3.26; summed sampled ps CPU 2.8–440.4%. Observed cargo/rustc/clippy/nextest/vitest rows: 0.

Prototype: 66 host snapshots, 2026-10-27T19:14:02.601784+00:00–2026-10-27T19:15:25.164483+00:00; 1-minute load 2.62–3.13; summed sampled ps CPU 3.0–439.0%. Observed cargo/rustc/clippy/nextest/vitest rows: 0.

Closure [host metadata](../.cc/temp/c-n1e/host-metadata.json) identifies macOS 15.7.7 /
Darwin 24.6.0 on a MacBookPro16,1, 8 physical / 16 logical CPUs and 16 GiB RAM.
This is machine metadata, not a physical-footprint acceptance observation.

Raw host snapshots (before/after every request and approximately every two seconds)
include UTC/monotonic timestamps, `ps` CPU/process data, `vm_stat` and swap state.
`ps` CPU percentages are sampled/decayed process activity, not exclusive or
interval CPU. Snapshots cannot exclude short unrelated activity between them.
The baseline always precedes the prototype, with two warm rounds only; host
conditions, thermal/cache state and order are uncontrolled. This is an observed
paired feasibility result, not a statistical performance guarantee or a C-N1
acceptance run. Whole direct/init deltas include loading, index construction,
query work and teardown; none is relabelled index construction time.

Same-source historical context also cautions against attributing the 4.09%
warm-Q3 gain to indexing. C-N1d's uninstrumented baseline direct/warm Q3 requests
were **5.67–19.00% slower** than C-N1e's baseline (initialization excluded).
Warm annotated round 1 was 4,659.730 versus 4,251.803 ms (+9.59%); direct annotated
was 13,566.608 versus 12,705.021 ms (+6.78%). The source inventories match, but
these are different builds/runs/controllers: C-N1d used timeout polling, adding
up to roughly 50 ms of completion-observation delay. These differences are
context, not controlled estimates of host variance or corrected timings. The
[receipt-derived comparison](../.cc/temp/c-n1e/review-advice-01/historical-timing-context.json)
retains all 13 original pairs and their hashes without modifying C-N1d evidence.
Within C-N1e, direct Q4 improved 107.151 ms despite only 196,151 outer declaration
predicates in C-N1d's census. Predicate counts cannot predict saved time, so this
is not proof of a particular cause; together these observations strengthen the
inconclusive rationale by showing run differences at or above the effect size.
Q4 is a contextual comparison, not an index-free negative control.

## Retained storage and separate structural differential

After both timed images finished and their services exited, a temporary diagnostic
was installed and run through the registered single-file `tests/type_members.rs`
command. It loads the frozen corpus once, without a timed product query. Its
[patch](../.cc/temp/c-n1e/diagnostic/diagnostic.patch), exact pre/post files,
[manifest](../.cc/temp/c-n1e/diagnostic/manifest.json),
[per-file rows](../.cc/temp/c-n1e/diagnostic/storage.json), and
[summary](../.cc/temp/c-n1e/storage-summary.json) are retained. The diagnostic
compares every populated exact key's candidate multiset/order to the original
full scan, including collocated IDs, and counts the actual retained boxes and
shared owners. It adds no observation to either timed executable.

| Diagnostic measure or derived accounting | Value |
| --- | --- |
| files | 7,639 |
| distinctSharedOwners | 7,639 |
| nonemptyBoxes | 7,250 |
| emptyBoxes | 389 |
| totalDeclarations | 1,250,024 |
| retainedIDs | 1,250,024 |
| uniquePopulatedKeys | 1,236,624 |
| extraCollocatedIDs | 13,400 |
| payloadBytes | 5,000,096 |
| headerBytes (field-size accounting; owner delta inferred) | 122,224 |
| idBytes | 4 |
| perOwnerHeaderBytes | 16 |
| maxLength | 52,305 |
| prototypeSharedFactsSizes | [256] |
| allPopulatedKeysMatchOriginalScan | True |
| capacityEqualsLengthForEveryBox | True |
| constructionTimeMeasured | False |
| physicalFootprintMeasured | False |
| addedRepresentationBytes (payload plus inferred header contribution) | 5,122,320 |

The diagnostic measured only the prototype's `size_of::<SharedFacts>()` (256),
not the baseline size. The 16-byte boxed-slice field size and 7,639 owner count
support 122,224 bytes of header accounting, but the assertion that each owner's
layout grows by exactly 16 bytes is inferred for this 8-byte-aligned layout,
not an observed before/after layout delta. A baseline size measurement is
deferred to any renewed index/adoption experiment; measure both layouts under
the same target/compiler before claiming an observed retained-layout delta.
No new source hook or rebuild was introduced solely to refine this estimate.

The 7,639 retained files in this diagnostic are the actual loaded project; the
7,968 verifier inputs above are the captured native **union**, not a claim that
every union input belongs to this single product load. There are 7,250 nonempty
boxes and 389 empty boxes; the latter still contribute 6,224 header bytes.
All 1,236,624 populated keys match the scan, preserving 13,400 extra collocated
IDs rather than collapsing them. The largest index has 52,305 entries.

The only new retained allocation is each nonempty boxed ID slice. Its payload
capacity equals its length; an empty box has no payload allocation but still
requires its inline header. All per-file lengths and capacities, including
empty/default facts, are retained in `storage.json`. Header bytes are counted
once per distinct SharedFacts owner, not again through its Arc borrowers. Keys
reuse existing declarations. Sorting/collection may use transient allocation;
no separate construction-time measurement was made. Requested representation
bytes exclude allocator rounding, physical pages and process/OS overhead.
No settled footprint, load-memory acceptance or Q5 result is inferred.

## Restoration, invariants and remaining gate

[restoration.json](../.cc/temp/c-n1e/restoration.json) verifies each exact temporary
file before copying back only its saved predecessor bytes, then checks all 986
build inputs against the original inventory. The diagnostic's own restoration
receipt separately restores the temporary retained/test hooks. A final registered
`tests/type_members.rs` pass also rebuilds ordinary debug images after removing the
diagnostic; its archived debug image is kept only as scratch evidence. Build.rs's original
timestamp is restored. No git reset/checkout/clean or other work's restoration
was used. The restored registered release image succeeded as recorded above.

[final-audit.json](../.cc/temp/c-n1e/final-audit.json) and its worktree manifest
check all pre-existing tracked/untracked files, the entire tracked binary diff,
HEAD, protected predecessor evidence, historical executable hashes, registered
wrapper bytes and task-process absence. The preservation inventory covers 6,799
pre-existing worktree files and 19,192 protected evidence files. Only this report and current C-N1e status
in `docs/flow-plan.md` are permitted permanent differences. All experiment
source/test/build hooks are removed; the delivered source uses the scan.

[invariant-checks.json](../.cc/temp/c-n1e/invariant-checks.json) and
[debug-image-cleanup.json](../.cc/temp/c-n1e/debug-image-cleanup.json) record concrete
checks. The invariant checks are: source-bound patch review and raw 26-request
comparisons plus six-file compatibility/structural checks (`semantics`); exact
restoration/build and worktree diff audit (`temporary`); original/local/remapped
corpus brackets, source/image/compiler receipts and protected-artifact hashes
(`evidence`); unchanged explicit failed/blocked gates here and in the plan (`gates`).
The archived patch contains no instrumentation, semantic cache or stored project
identity. No CLI/service operation changed, so distribution surfaces required no
update. Final registered format/lint are recorded above. The owner reports that
round-one Opus 5.5 xhigh review passed, with five optional advisories. The
following documentation/receipt revisions respond to that advice; no fresh
review of these revisions is claimed.

C-N1 remains **FAILED**; Q5 and settled-footprint acceptance remain **blocked**;
Part V remains **stopped**. Original correctness, 1.5× time and
**2,471,798,784-byte** footprint gates stand. No blocked N8c retry, TypeScript
compiler experiment, acceptance checkpoint, Q5 measurement, commit, merge or
release occurred. The owner chooses any production adoption or another bounded
step after reviewing this result.


## Round-one optional advice dispositions

All IDs below have prefix
`run-30861471-d803-4989-98b9-367ec1b3bc26.declaration-index:round:1:reviewer-1:`.

- **1 — addressed:** documented the uncompiled/unrun prototype test-only anchor
  path and existing relevant retained lib test. Baseline/candidate `src/lib.rs`
  execution is an explicit later adoption obligation; it was not run retroactively.
- **2 — addressed:** distinguished shared exact-key candidate discovery from
  distinct semantic policies, named the additional consumers, and recorded
  adoption routing/proof cost and possible unmeasured benefit.
- **3 — addressed:** cited receipt-derived same-source C-N1d timing context,
  controller differences and the 107.151-ms direct Q4 improvement without
  converting counts to time or treating historical results as expectations.
- **4 — deferred:** a baseline SharedFacts size measurement belongs in a later
  revived prototype/adoption step. Corrected the present report to identify
  header and total layout accounting as inferred, preserving the restored source.
- **5 — addressed:** added a self-contained relocation annotation to the cached
  binary receipt, verified the cached image hash, and preserved the original
  receipt bytes and original evidence seal. The review supplement records the
  amended receipt hash; it does not rewrite the original seal.

These revisions change documentation and one annotated scratch receipt only.
No new runtime, compiler experiment, source/test hook, or optimization was added.
The review-time preservation check found external drift in the canonical
validation `common.sh` outside this worktree (new TypeScript 5.6 discovery).
It was left untouched; original experiment wrapper bytes remain archived.
[wrapper-observation.json](../.cc/temp/c-n1e/review-advice-01/wrapper-observation.json)
records old/current hashes and binds review-time checks to the current wrapper.
This is distinct from the successful original experiment closure audit above.
Review-time registered full format (`vrun-1f3101a2-153c-4a7f-aab5-455045e050f2`)
and lint (`vrun-bc0eba97-3028-4a86-ac50-953f3580f862`) passed; timestamped raw
receipts are in `validation/review-advice-01-{format,lint}` under C-N1e scratch.
[review-advice-01-audit.json](../.cc/temp/c-n1e/review-advice-01-audit.json) confirms
all 986 source inputs and 19,192 protected files remain unchanged, the original
tracked diff is preserved, and no experiment process remains. The separate
[seal verification](../.cc/temp/c-n1e/review-advice-01/seal-verification.json)
checks all 2,475 originally sealed scratch files: only the annotated receipt
differs, with its original bytes preserved against the original seal hash.
The selected C-N1e and charter's temporary/evidence/gates invariants continue to
govern; permanent adoption and acceptance work remain outside this experiment.
