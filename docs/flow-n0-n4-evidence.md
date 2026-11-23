# Capability F: N0–N4 implementation evidence (archive)

Moved verbatim on 2026-10-26, during plan task N6, from
[flow-design-evidence.md](flow-design-evidence.md), whose size approached
Command Center's 256 KiB document limit: its sections from "Implementation
measurements" (checkpoint C-N0) through "N4", unchanged below. Each statement
holds as of the task that wrote it: "remains", "pending", "not started" and
line citations describe that time, not the present. The design-time
evidence, N5a onward and the current status stay in that file, which keeps
every moved heading as a link to its section here; the
[plan](flow-plan.md) and [design](flow-design.md) own each task's status.

## Implementation measurements

### C-N0: corpus baseline before any production F change (P1–P3)

Taken 2026-10-25 08:24–08:39 UTC (run `run-89c1f805`, tasks P1–P3 and
C-N0) at repository `1d20353` with only the three F documents uncommitted: no
production, test, fixture or tool change. Scratch tools and raw reports are
**throwaway**, in this worktree's `.cc/temp/c-n0/`: `verify-local-corpus.mjs`
(sha256 `72c1e604…`), `measure-constructs.mjs` (`4970fd40…`),
`summarize-journeys.mjs`, `render-evidence.mjs`, `host-snapshot.sh`, the
preserved registered reports `native-corpus-{direct,service}-c-n0.json`
(`f17a9723…`, `47e0d81d…`), `constructs-c-n0.json` (`84f7b4a7…`) and each
target's full direct answer under `constructs-c-n0/`.

**P1, compilers.** `.cache/compiler-oracles` in the canonical checkout:
native `tsc` `Version 7.0.2` (binary sha256 `76e4987d…`, the
`compiler.binarySha256` both corpus manifests record), semantic API package
7.0.2 (`package.json` `3722b302…`, equal to the manifests'
`apiPackageSha256`), syntax API 6.0.3; tarballs `typescript-7.0.2.tgz`
`da2513f4…`, `typescript-darwin-x64-7.0.2.tgz` `eba158cb…`,
`typescript-6.0.3.tgz` `33cd0ee1…`. Go source `.cache/typescript-go-7.0.2`
at `2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, tag `typescript/v7.0.2`;
`pinnedGoSource()` passed (clean, no untracked build inputs). Node v24.16.0,
Go 1.27.3, rustc 1.99.1 (Homebrew, `58cf8f9c3`).

**P2, corpus.** `cp -cR` of the recorded `snapshotRoot` (the `…-f03075`
worktree's `.cc/temp/command-center-aa484f4-corpus`) to this worktree's
`.cc/temp/command-center-aa484f4-corpus`; the source was never written (only
`git --no-optional-locks` reads). Runner limitation:
`tools/native-corpus-journeys.mjs:99-101` calls `verifyCapturedInputs`
(`tools/type-corpus-capture.mjs:85`) on the captures' absolute paths, which
all lie under the *original* prefix, so its pass proves the original
snapshot's bytes, not the copy's (and it fails if the original is removed,
even with a good copy). The scratch verifier therefore checks, at every
bracket:

- Original against its pre-copy record: content digest `0830758f…` (every
  non-`.git` entry's path, kind, bytes, sha256 and mode) and `.git` digest
  `04d63c92…`, unchanged at every bracket.
- Copy against original: the same content digest; 0 missing, extra or
  differing entries among 8,071 directories, 73,482 files (5,506 in `.git`)
  and 103 symlinks (all relative, targets equal); `.git` identical apart from
  the copy's `index`, which `git diff` refreshes; each regular file is a
  separate inode with one link; no object alternates.
- Tracked bytes: HEAD `aa484f422f00dfb64967d2008fac3c4f9a92538e`; for all
  6,258 tree entries the git blob id recomputed from the copy's bytes equals
  the commit's (stat-independent; no `.gitattributes`); `git diff --quiet
  HEAD` exits 0; the only untracked, unignored file is
  `tsconfig.native-corpus.json` (`563bd5f1…`).
- Accounting: every non-`.git` file is tracked (6,258), a dependency, one of
  the 7 provenance generated inputs (all hashes equal; both absent generated
  directories absent), or the profile configuration (base `tsconfig.json`
  `2e09a914…`). The excluded live change keeps its snapshot bytes
  (`1fa361c6…`).
- Dependencies: inventory `b9bc5b66…` (= `inventorySha256`) holds exactly in
  `node_modules`: 61,710 files, 1,518,400,874 bytes, 103 symlinks, nothing
  unlisted.
- Captured inputs: the three single-threaded captures each list 7,968 raw
  inputs (union 7,968; every observation row agrees). The 7,879 under the
  original prefix map to identical bytes at the copy's prefix; the 89
  outside it (pinned default libraries under
  `.cache/compiler-oracles/typescript-darwin-x64-7.0.2`) keep their exact
  absolute paths and bytes; none lies under the copy's prefix. Both native
  manifests (single-threaded and the superseded parallel one): 7,639 program
  files plus generated inputs and both locks equal; their relative outside
  paths resolve to the same absolute file from either root (equal depth).
- Goldens unchanged: `artifact-hashes.json` rows hold (`input-manifest.json`
  `e48d09ec…`, `profile-provenance.json` `c552136d…`,
  `member-observations.json` `c489675b…`, `type-observations.json`
  `485d2b2b…`), `no-truncation-observations.json` `1f777ec6…`,
  `snapshot-provenance.json` `348196e9…` (= the profile's base hash).

Brackets `original-baseline` (before copying), `after-copy`,
`after-journeys` and `after-constructs` all passed.

**P3, binary.** `target/release/tsparse` sha256
`e0208f6c0254c012e350e83016e67486d6ce563502cc8c414a860e4624957939`
(12,474,096 bytes; service build `18e1b1d61603bb08-be2f`), from the
registered run's `cargo build --release` (already current). Source identity:
the runner's 982 hashed build inputs (`src`, `vendor`, `.cargo`,
`Cargo.toml`, `Cargo.lock`, `build.rs`), digest
`sha256(JSON.stringify(sourceHashes))` = `57cb0fb0…`, unchanged during
every replay; no `RUSTFLAGS`. Runner hashes: `native-corpus-journeys.mjs`
`ad83ce38…`, `native-corpus-resources.mjs` `9aac7573…`,
`native-corpus-comparison.mjs` `9519f617…`, `type-corpus-capture.mjs`
`c533fc29…`.

**Host.** MacBookPro16,1, Intel i9-9880H (8 cores, 16 threads), 16 GiB,
Darwin 24.6.0; 73–75% memory free; no other tsparse, cargo or rustc
process; resident neighbours were one agent session, a `next-server`
(about 0.9 GB RSS) and Chrome. One-minute load 2.49–3.19 during the journeys,
1.55–2.64 during Q5, 1.21 after.

**Registered `native-corpus-journeys`**
(`vrun-dd9e6377-be99-439d-bfb5-cfec51788254`, passed: direct 16/16,
service 16/16, service stdout, stderr and exit code identical to direct, one
service generation, stopped and exited). Peak RSS is the timed CLI process;
the service figure is `ps` RSS sampled after each query, not a peak. The
first service row includes the service's load.

| Journey | Direct s (r1 / r2) | Direct peak RSS GB | Service s (r1 / r2) | Service RSS after query GB | Established / native occurrences | Gaps by reason | Gap causes by reason |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| Q3 `annotated-member` | 11.2 / 10.9 | 2.73 / 2.72 | 12.4 / 3.0 | 2.41 / 2.46 | 5 / 7 | flow_required 30, jsx_typing_required 2 | flow_required 30, jsx_typing_required 2 |
| Q3 `contextual-member` | 10.8 / 11.1 | 2.73 / 2.74 | 3.0 / 3.1 | 2.43 / 2.47 | 5 / 7 | flow_required 30, jsx_typing_required 2 | flow_required 30, jsx_typing_required 2 |
| Q3 `jsx-member` | 8.6 / 8.6 | 2.72 / 2.73 | 0.7 / 0.7 | 2.40 / 2.46 | 2 / 9 | flow_required 2, jsx_typing_required 6 | flow_required 2, jsx_typing_required 3 |
| Q4 `annotated-member` | 7.9 / 8.2 | 2.71 / 2.72 | 0.3 / 0.3 | 2.41 / 2.46 | summary = native | | |
| Q4 `contextual-member` | 8.2 / 8.2 | 2.73 / 2.72 | 0.3 / 0.3 | 2.41 / 2.46 | summary = native | | |
| Q4 `inferred-factory` | 8.3 / 8.5 | 2.72 / 2.72 | 0.4 / 0.4 | 2.41 / 2.46 | summary = native | | |
| Q4 `jsx-member` | 8.2 / 8.2 | 2.71 / 2.72 | 0.3 / 0.3 | 2.41 / 2.46 | summary = native | | |
| Q4 `predicate-callback` | 8.3 / 8.2 | 2.72 / 2.72 | 0.3 / 0.3 | 2.40 / 2.46 | summary = native | | |

Q4 summary sha256 prefixes (each equals the native capture;
`predicate-callback` against `no-truncation-observations.json`):
`annotated-member` `b037bd35…`, `contextual-member` `f5994371…`,
`inferred-factory` `51f9b4b4…`, `jsx-member` `dc4b6520…`,
`predicate-callback` `284f5c3f…`.

**Q5 `--constructs`**, the four recorded targets at fixed declaration-name
roots, `--project tsconfig.native-corpus.json --constructs --at ROOT --json
--limit all`, default universe and limits (6,144 MiB, 60,000 ms), two direct
rounds under `/usr/bin/time -l`, then one private service
(`TSPARSE_SERVICE_DIR` under `/tmp`) loaded by a lexical query and asked each
target twice. Gap counts are located gaps by primary reason; causes count
every listed cause. No gap omitted causes and no output was cut.

| Target (fixed `--at` root) | Literals / examined | Sites | Gaps | Gaps by reason | Gap causes by reason | Direct s (r1 / r2) | Peak RSS GB (r1 / r2) | Peak footprint GB (r1 / r2) | Warm service s (r1 / r2) |
| --- | ---: | ---: | ---: | --- | --- | ---: | ---: | ---: | ---: |
| `ApiError` `src/lib/api/errors.ts:36:18` | 156,594 / 14,136 | 176 | 3,384 | flow_required 2,147, unsupported_semantic_form 1,111, jsx_typing_required 124, overload_recovery 2 | flow_required 2,149, unsupported_semantic_form 1,111, jsx_typing_required 124, error_type 6, overload_recovery 4 | 25.7 / 25.5 | 3.89 / 3.85 | 3.62 / 3.58 | 17.7 / 17.3 |
| `BackendModelInfo` `src/lib/agent-backends/descriptor.ts:186:18` | 156,594 / 22,020 | 9 | 5,368 | flow_required 3,929, unsupported_semantic_form 1,227, jsx_typing_required 207, overload_recovery 5 | flow_required 3,934, unsupported_semantic_form 1,227, jsx_typing_required 207, error_type 15, overload_recovery 10 | 27.9 / 27.8 | 4.11 / 4.16 | 3.88 / 3.91 | 19.9 / 19.8 |
| `PortableMcpConfig` `src/lib/agent-backends/portable-mcp.ts:31:18` | 156,594 / 8,594 | 103 | 2,325 | flow_required 1,497, unsupported_semantic_form 716, jsx_typing_required 110, overload_recovery 2 | flow_required 1,499, unsupported_semantic_form 716, jsx_typing_required 110, error_type 6, overload_recovery 4 | 22.1 / 21.9 | 3.57 / 3.57 | 3.33 / 3.32 | 13.6 / 13.4 |
| `SpecRevision` `src/lib/specs/schemas.ts:1416:13` | 156,594 / 22,643 | 95 | 5,701 | flow_required 4,318, unsupported_semantic_form 1,184, jsx_typing_required 197, overload_recovery 2 | flow_required 4,320, unsupported_semantic_form 1,184, jsx_typing_required 197, error_type 6, overload_recovery 4 | 28.3 / 28.3 | 4.15 / 4.15 | 3.85 / 3.86 | 20.3 / 20.6 |

Every outcome is `partial` (exit 1). Each target's second direct answer is
byte-identical to its first, and each service answer to the direct one.
Answer sha256: `ApiError` `ab2b5831…`, `BackendModelInfo` `554fa3ef…`,
`PortableMcpConfig` `e47848fd…`, `SpecRevision` `d604ae9a…`.

**Service footprint** (`footprint -p`, `phys_footprint`; `ps` RSS beside
it). After the 8.4 s lexical load: 2.16 GB (peak 2.70 GB, RSS 2.27 GB).
After each Q5 query: 2.31–2.39 GB. Post-settle, 60 s after the last query
with no request in between: **2,354,094,080 bytes** (2.35 GB; peak 4.25 GB;
RSS 3.81 GB, the difference reclaimable), the same at 0, 10, 30 and 60 s.

**Comparing at C-N1.** Rerun the verifier (`node
.cc/temp/c-n0/verify-local-corpus.mjs LABEL`; the content digest must stay
`0830758f…`), the registered journeys, `summarize-journeys.mjs LABEL` on
copies of both reports, `measure-constructs.mjs LABEL` (it refuses a binary
other than the one the latest registered direct report measured, and changed
sources), then the verifier again. The 1.5× bound applies per row above
(direct and warm service separately); the 5% footprint bound applies to the
post-settle `phys_footprint` (2,354,094,080 bytes), with the journeys'
after-query RSS samples (2.40–2.47 GB) as a second check. Q4 summaries must
keep the hashes above.

Limits of this baseline: one run per configuration and two rounds each on a
shared laptop at load 1.2–3.2, so variance beyond those rounds is unmeasured
(round-to-round spread was at most 4.3%, direct Q4 `annotated-member`,
apart from the service's first, loading query). Peak RSS of a direct CLI includes the project load. The service's
own peak during a query is only bounded by its `phys_footprint_peak` (4.25 GB
across all eight queries), not measured per query. The older Q5 figures in
`constructs-design.md` (110,159 literals, `ApiError` 150 sites and 1,563 gaps)
do not record their corpus revision or profile and counted different
literals; they are not this baseline. Gaps here are product outcomes, not
compiler expectations: `flow_required` is the gate's refusal that N2–N9
remove, and its share (63–76% of each target's gaps) is what C-N1 records
moving.

## N0: compiler goldens for every F family

Taken 2026-10-25 (run `run-89c1f805`, task N0) at repository `1d20353` with
the F documents uncommitted. No production code, Rust test or agent surface
changed. Test-first was skipped because N0 adds fixtures and compiler oracle
captures only: there is no product behavior to pin, and every expected answer
below is the pinned compiler's output, never this tool's.

### Layout

`fixtures/types/flow-families/` (all sources ASCII, so hook byte offsets equal
API UTF-16 offsets):

| Project | Inputs | Reads |
| --- | --- | --- |
| main | `globals.d.ts` (noLib library with `Object`/`Function` constructor values, iteration, `Symbol` well-known keys, disposables, `Date`, `Record`) and `cases/<family>.ts` | 233 `/*#name*/` reads in 12 family files; `/*@drawCircle*/` member target and `/*@ConsumerOptions*/` construction target; `/*$name*/` error-typed dependencies |
| `no-record/` | the same library without `Record` | `inNoRecord`, `inNoRecordKnown` |
| `jsx/` | the library plus a `JSX` namespace, `jsx: preserve` | `jsxNarrowed` (declared type needs JSX typing), `jsxIndependent` |
| `depth/` | the main library (asserted equal) and a `cases.json` recipe, `prefix + line × count + suffix`, generated per case into a temporary project with the profile's configuration | `depthGuards1999`, `depthGuards2000`, `depthGuards2001` (narrowing guards); `depthFlat4000` (4,000 matching assignments, which stop at the last one) and `depthFlatUnrelated4000` (4,000 assignments to another variable, walked iteratively to the start) |

Each project has the same eleven profiles; the oracle asserts that every
sub-project's effective options equal the main project's for the same profile
(the JSX project adds only `jsx`):

| Profile | Options over `{strict, noLib, target: ESNext, module: ESNext, types: []}` | Design option row |
| --- | --- | --- |
| `tsconfig` | — | baseline (explicit `strict: true`) |
| `loose` | `strict: false` | explicit false |
| `exact` | `exactOptionalPropertyTypes` | missing-type checks (`in`, `hasOwnProperty`) |
| `unchecked` | `noUncheckedIndexedAccess` | element-access declared types |
| `nocheck` | `noCheck` | (plan profile) |
| `legacy` | `target: ES2021`, `useDefineForClassFields: false` | before-use in class initializers (the design names static initializers; their answers do not change, a parameter property read by a field does) |
| `implicit` | `noImplicitAny: false` | automatic types, auto diagnostics, property inference |
| `nullable` | `strictNullChecks: false` | initial types, definite assignment, truthiness, optional chains, non-null parent, `this` uninitialized |
| `uninitialized` | `strictPropertyInitialization: false` | constructor `this.p` uninitialized reads |
| `catchany` | `useUnknownInCatchVariables: false` | catch bindings |
| `unset` | no `strict` key (standalone) | inherited defaults |

Goldens: `expected-<profile>.json` beside each project's configuration. A
document records the compiler (`7.0.2`, Go source `2bd066d…`), the effective
options (without the configuration path), the hashed inputs under the project
root, and per read: marker, file, one-based `at`, kind, summary, `errorType`,
the selected `getFlowTypeOfReferenceEx` return (`sameDeclared`,
`sameInitial`, `errorType`; `null` when the reference has no flow
invocation), the request's maximum `flowDepth`, `acquired` dependencies,
`errorAcquisitions`, the demand's diagnostic codes and native
`demandFailures`.

`acquired` is flow-return evidence only: it names a `/*$name*/` dependency
whose own `getFlowTypeOfReferenceEx` return is an error type. An error type can
also reach a narrowing operation without a flow return (an unresolved predicate
type, a `[Symbol.hasInstance]` predicate type, an assertion callee typed
through `getTypeOfDottedName`), so `acquired: []` does not mean "no recovery
dependency". `errorAcquisitions` is the flow-independent signal: the number of
distinct error-typed results of `getTypeFromTypeNode`, `getTypeOfSymbol`,
`checkExpressionEx` and `getContextFreeTypeOfExpression` during the demand,
from the hook's existing `inspectDiagnosticCache` and
`inspectExpressionAcquisitions` traces (runtime switches of the same overlay,
which add no demand). A read with `errorAcquisitions > 0` consumed a recovery
value, and the design's recovery row applies to it whatever its summary. The main document adds
`members` (hook groups, native ranges, candidate observations with related
origins, and the semantic API's reference groups) and `constructs` (the hook's
construction rows). Later product tests select rows by `file` (the family) and
`name`, and can use `at` directly instead of re-scanning sources.

### Oracle mechanics

`tools/type-flow-families-oracle.test.mjs`: every read is its own fresh
baseline session of the replayed checker (`compilerHookOracle`, one checker,
`singleThreadBinding: true`) and of the semantic API (`typeOracle`); kind,
summary and `errorType` must agree. The selected flow return is the
`referenceFlow` observation whose end is the selected node's end; at most one
may match. A dependency is acquired when its identifier's flow return in the
same file is an error type. `inspectFlowNodes` and `inspectReachability` are
not used (the overlay collision recorded above). Independent floors, from the
compiler rules rather than the goldens: each guard row's depth is
`min(count, 2000)`, the error type and `error_type` failure appear exactly
from 2,000, and both flat 4,000-assignment chains stay shallow; each narrowed
`drawCircle` use is a native occurrence of `Circle.drawCircle`; each narrowed
call's literal is a `ConsumerOptions` construction; the ten-constituent
key-property cases compute a key map (the hook's `unionKey:` observation with
`hasMap`); and every recovery read acquires an error type under strict
checking, and in each profile exactly when its demand reports TS2304. Floors are
checked after the answers are recorded. Actual answers are written
to `.cc/temp/flow-families/` before any comparison.

### Coverage: plan N0 list to markers

| Plan item (owning task) | Markers |
| --- | --- |
| Probe-1 rows (N2–N7) | `instanceofTrue` (ab), `instanceofFalse`, `instanceofUnknown` (instdate), `instanceofHasInstance`, `inTrue` (io), `inUnknownProperty`, `predicateTrue`/`predicateUnknown` (u), `predicateThis`, `assertsIs` (u2, assertpred), `inferredFilter`, `inferredCall`, `evolvedPush`, `evolvedLengthTarget` (evlen), `evolvedOneBranch` (evjoin), `autoAssigned`/`autoBranches`, `autoNone`, `ctorBranches`, `staticBlock`, `beforeUse`, `containsref`, `forin`, `nonnull`, `widenedlet` |
| Masked divergences (N1, N2; auto default N5) | `containsref` (+ `containsrefControl`); continuation `continueConst`, `continueConstArrow`, `continueUsing`, `continueAwaitUsing` with controls `continueVar`, `continueLet`, `continueConstObject`; `nonnull`, `nonnullUndefined`, `nonnullControl`, `nonnullParenthesized` (every profile, strict and loose included); `forin`, `forinOptionalChain`, `forinExisting`, `forinAfter`; `autoUnreachable` |
| Unrelated reads after guards (N3, N4) | `unrelatedInstanceof`, `unrelatedInstanceofInside`, `unrelatedIn`, `unrelatedPrivateIn`, `unrelatedPredicate`, `unrelatedAssertion`, `unrelatedPlainAssertion` |
| `[Symbol.hasInstance]` (N4) | `instanceofHasInstance`, `instanceofHasInstanceFalse`, `instanceofHasInstanceBoolean` |
| `instanceof` branches (N4) | `instanceofUnknownFalse`, `instanceofPrototype`, `instanceofErased`, `instanceofEmpty`, `instanceofEmptyFalse`, `instanceofNotFunction`, `instanceofGeneric`, `instanceofGenericUnknown`, `instanceofTypeParameter`, `instanceofUnionRight`, `instanceofOptionalChain`, `instanceofOptionalChainFalse`, `instanceofProperty`; key-property path `instanceofKeyProperty`, `instanceofKeyPropertyFalse`; added by N4 review round 1: `instanceofCallable`, `instanceofCallableFalse`, `instanceofConstructPrimitive`, `instanceofConstructPrimitiveFalse`, `instanceofConstructPrimitiveSame` (`getInstanceType`'s empty object type and a non-object instance type) |
| Private `#x in` (N4) | `privateInTrue`, `privateInFalse`, `privateInStatic`, `privateInObject`, `privateInMissing` |
| `switch (true)` clauses and inlined alias conditions reaching the `instanceof` and `in` dispatch (N4; added by N4) | `instanceofSwitchTrue`, `instanceofSwitchTrueDefault`, `instanceofAlias`, `inSwitchTrue`, `inSwitchTrueDefault`, `inAlias`, `privateInSwitchTrue`, `privateInAlias` |
| `in` with a missing global `Record` (N4) | `no-record/`: `inNoRecord`, `inNoRecordKnown` |
| `in` on unions with optional and index-signature members, names, missing type (N4) | `inOptionalTrue`, `inOptionalFalse`, `inIndexTrue`, `inIndexFalse`, `inFalse`, `inConstantName`, `inWideName`, `inUnknownPropertyFalse`, `inUnknownPropertyUnion`, `inMissingType`, `inMissingTypeFalse`, `hasOwnMissingType`, `inProperty` |
| `is`, `this is`, `asserts`, `asserts is`: matching, non-matching, optional-chain, discriminant (N3) | `predicateFalse`, `predicateUnionFalse` (named `predicateUnknownFalse` until the N3 review follow-up), `predicateNonMatching`, `predicateMethod`, `predicateThisFalse`, `predicateOptionalChain`, `predicateOptionalChainFalse`, `predicateDiscriminant`, `predicateDiscriminantArgument`, `predicateOptionalCallFalse`, `predicateGeneric`; key-property path `predicateKeyProperty`, `predicateKeyPropertyFalse`, `predicateKeyPropertyUnknownKey`; `assertsIsUnion`, `assertsMethod`, `assertsThis`, `assertsNonMatching`, `assertsOptionalChain`, `assertsDiscriminant`, `assertsPlain`, `assertsPlainAnd`, `neverReturn`; added by the N3 review follow-up: `predicateUnknownReferenceFalse` (an `unknown` reference's false branch), `predicateRepeated` (a within-request `getNarrowedType` cache hit) |
| `any` with `Object`/`Function` (N3, N4) | `predicateAnyObject`, `predicateAnyFunction`, `predicateAnyClass`, `predicateUnknownObject`, `instanceofAnyObject`, `instanceofAnyFunction`, `instanceofUnknownObject`, `instanceofAnyDate`, `instanceofAnyFalse`, `assertsAnyObject` |
| Inferred predicates: `filter`, `find`, boolean alias, `{}`, unconstrained `T` (N3) | `inferredFilter`, `inferredFilterDefined`, `inferredFind`, `inferredCallFalse`, `inferredDeclaration`, `inferredBooleanAlias`, `inferredOneSided`, `inferredEmptyObject`, `inferredUnconstrained`, `inferredConstrained` |
| Evolving arrays: push, unshift, numeric and non-numeric element keys, `length`, joins, loops, `for … of`, finalization at a condition (N5) | `evolvedUnshift`, `evolvedIndexNumber`, `evolvedIndexString`, `evolvedEmpty`, `evolvedPushTarget`, `evolvedJoin`, `evolvedLoop`, `evolvedForOf`, `evolvedCondition`, `evolvedAfterCondition`, `evolvedReassigned`, `evolvedScalarAssignment`, `evolvedClosure`, `evolvedElementRead` |
| Automatic `let` in branches, loops, closures (N5) | `autoOneBranch`, `autoLoop`, `autoLoopBody`, `autoClosurePast`, `autoClosureBefore`, `autoCompound`, `autoNonNull`, `autoVar`, `autoNull`, `autoUndefined` |
| Constructor and static-block inference: nullable-only, private names, `declare` (N7) | `ctorNullOnly`, `ctorUnassigned`, `ctorOptional`, `ctorNullable`, `ctorPrivate`, `ctorEvolving`, `ctorDeclare`, `declareBase`, `noConstructor`, `staticBlocksSecond`, `staticBlockNullOnly`, `staticPrivate`, `staticNoBlock`, `staticDeclare` |
| Property used before assignment (N7) | `afterAssignment`, `beforeUseOptional`, `beforeUseInitialized`, `beforeUseMethod`, `beforeUseBranch`, `parameterPropertyBeforeUse`, `staticInitializerBeforeUse` |
| Definite assignment of captured and uncaptured `let` (N2) | `letUncaptured`, `letOneBranch`, `letAssigned`, `letCapturedAssignedLater`, `letCapturedNeverAssigned`, `letCapturedPast`, `letDefinite`, `letUnionUndefined`, `letAny` |
| Flow depth 1,999 / 2,000 / 2,001 on a narrowing chain (N2) | `depth/`: `depthGuards1999`, `depthGuards2000`, `depthGuards2001`, and the shallow controls `depthFlat4000` and `depthFlatUnrelated4000` |
| Logical parents `isTopLevelLogicalExpression` excludes, plain, parenthesized, negated (N6) | `logical{If,While,Do,For,Conditional,LogicalParent,OptionalReceiver}{,Paren,Not}` (21), `logicalIfOr`, `logicalIfCoalesce`, `logicalNestedRight`, controls `logicalTopLevel`, `logicalArgument` |
| Consumers (N8) | members of `drawCircle` with uses `drawViaInstanceof`, `drawViaPredicate`, `drawViaDiscriminant` and receivers `receiverVia*`; constructions of `ConsumerOptions` through `calleeNarrowed`, `receiverBuilder`, `receiverBuilderPredicate`; `jsx/`: `jsxNarrowed`, `jsxIndependent` |
| Recovery values consumed by each family (N3–N7) | `recoveryInstanceof`, `recoveryHasInstance`, `recoveryInKey`, `recoveryPredicateCallee`, `recoveryPredicateType`, `recoveryAssertCallee`, `recoveryAssertType`, `recoveryEvolving`, `recoveryAuto`, `recoveryConstructor`, `recoveryInferred`; added by the N3 review follow-up: `recoveryPredicateTypeRepeated` (a repeated predicate over the recovered type; the branch label stops at its first, declared-type narrowing, so it reaches no cache hit); added by N4: `recoveryPredicateTypeCacheHit` (`&&`: the right call re-asks the left call's `getNarrowedType` key, a recovered cache hit) |
| Option-only rows | `catchTruthy`, `catchTypeof`, `catchAssigned`; `uncheckedElement`, `uncheckedUnguarded`, `uncheckedAssigned`, `uncheckedArray`, `uncheckedProperty`; `switchOptionalChain` |

### Option distinctions observed

Rows that differ from `tsconfig` in summary, flow identity, codes or acquired
dependencies (main project):

| Profile | Rows that differ | Distinction |
| --- | ---: | --- |
| `loose` | 93 | No automatic types (`any`, `any[]`), no property inference, no definite-assignment or before-use diagnostics, nullable narrowing off (`nonnull` `string`, `forinExisting` `{ a: 1; }`), `catchTruthy` `any` |
| `exact` | 4 | `inMissingType` `string`, `inMissingTypeFalse` `undefined`, `hasOwnMissingType` `string`, `inOptionalTrue` display `{ a?: number; }` |
| `unchecked` | 5 | `uncheckedUnguarded` `number \| undefined`; the four narrowed element reads keep `number` but change identity (`sameDeclared: false`) |
| `nocheck` | 0 | No flow answer or demand diagnostic changes |
| `legacy` | 1 | `parameterPropertyBeforeUse` loses TS2729 (without define semantics a parameter property is assigned before field initializers run); static initializers keep it |
| `implicit` | 50 | `let a = []` is `never[]` (TS2345 at `push`), `let x;` is `any` (`autoNull` `null`, `autoUndefined` `undefined`), no property inference |
| `nullable` | 49 | Initial types without `undefined`, no TS2454/TS2565, optional-chain and non-null rules off, `catchTruthy` `unknown`; `autoNonNull` gains TS7034/TS7005 |
| `uninitialized` | 3 | `beforeUse`, `beforeUseBranch` lose TS2565; `afterAssignment` identity |
| `catchany` | 2 | `catchTruthy`, `catchAssigned` are `any` |
| `unset` | 0 | TS 7.0.2 defaults `strict` to true: identical to `tsconfig` |

Sub-projects: `no-record` and `jsx` rows are the same in every profile;
`depth` rows are the same in every profile.

### Compiler facts the later tasks must match

Strict (`tsconfig`) answers unless a profile is named; every value is in the
goldens.

- `containsMatchingReference` returns the declared type itself
  (`containsref`: `string | undefined`, `sameDeclared: true`). The
  continuation past a `const`, `using` or `await using` declaration initialized
  by a function or arrow expression reaches an assignment made before the
  declaration (`continueConst*`, `continueUsing`, `continueAwaitUsing`:
  `string`, with TS2448); `var`, `let` and a `const` with another initializer
  answer the declared `string | number | undefined`. The fixture annotates `f`
  because the binder adds expando members only for `const` and `await using`
  (`NodeFlagsConst`), never for `let`, `var` or `using` in TypeScript files.
- The non-null-parent rule needs the direct parent: `n!` after `n === null` is
  the declared `string | null`, `(n)!` is `null`.
- `for (const k in maybe)` and `maybe?.inner` give the non-null type inside the
  loop; a pre-declared `k` and a read after the loop do not.
- A call predicate's discriminant branch needs `hasMatchingArgument`:
  `isKindA(value.kind)` leaves `Tagged`, while a second matching argument
  (`predicateDiscriminantArgument`) and an assertion call
  (`assertsDiscriminant`) narrow. An optional call's false branch uses no
  predicate (`predicateOptionalCallFalse`).
- `any` stays `any` for `instanceof Object`/`Function` and `v is Object`/
  `Function`; `unknown instanceof Object` is `Object`. A constructor's
  non-`any` `prototype` wins over its construct signatures (`Prototyped`);
  generic construct signatures are erased (`{ item: any; }`); a `Function`
  right operand's empty instance type changes neither branch; a
  `[Symbol.hasInstance]` returning `boolean` does not narrow.
- `in` with a non-literal key, `#p in (value as object)` (no reference through
  `as`) and an undeclared `#missing` leave the type unchanged. With no global
  `Record`, `"q" in value` returns `object` and reports TS2318.
- Evolving arrays: a non-numeric element write does not evolve (`any[]`,
  TS7034 and TS7005); operation targets (`arr.length`, `arr.push`) read
  `any[]`; a non-array assignment gives `any[]`; `let arr; arr = []` evolves.
  Automatic `let`: a closure before the last assignment reads `any` (TS7034,
  TS7005), after it the assigned type; `v!` and an unreachable read are `any`.
- Property inference: nullable-only and unassigned members are `any` with
  TS7008; `declare` with a constructor uses the constructor; `declare` without
  one takes the base class's instance type, but a static `declare` member does
  not (`staticDeclare`: `any`, TS7008).
- Before use: `this.value` before assignment is the declared `string` with
  TS2565; static initializers and a parameter property read by a field report
  TS2729.
- Depth: 1,999 guards answer `string | number` at depth 1,999; 2,000 and 2,001
  answer error `any` at depth 2,000 with `error_type` and TS2563; 4,000
  matching assignments answer `string` at depth 0 (the walk stops at the last
  one), and 4,000 unrelated assignments answer the declared
  `string | number | boolean` at depth 0 (the walk iterates to the start
  without recursing).
- Key-property path (`getKeyPropertyName` needs at least ten object
  constituents): `isK3` gives `{ kind: "k3"; v3: number; }`, its false branch
  the other nine, an unrelated key (`kind: "zz"`) `never`; `instanceof K3`
  gives `K3`, and its false branch filters the other nine without a key map.
- Recovery: every recovery read acquires an error type under strict checking
  (`errorAcquisitions` 1–5); the flow-return `acquired` list names the operand
  for `instanceof`, the `in` key, a predicate callee, an evolving `push`, an
  automatic assignment, a constructor assignment and an inferred predicate's
  body, and is empty for the hasInstance, predicate-type, asserts-type and
  assertion-callee rows. Without `noImplicitAny` (`loose`, `implicit`) the
  evolving, automatic and constructor reads never demand the operand: no
  acquisition and no TS2304. The guarded and
  asserted reads stay at their declared types and `recoveryEvolving` is
  `any[]`; the automatic and constructor-inferred reads answer the error type
  `MissingItem` (`errorType: true`). All report TS2304.

### Migration controls (N2–N8)

Every FlowRequired expectation scheduled in the migration table has a pinned
compiler answer for its marker and profile. New in N0 are marked **new**.

| Test file (task) | Migrated expectations | Pinned control |
| --- | --- | --- |
| `type_alias_conditions.rs` (N2; `crossPredicateCall` N3) | rows with `acquired: []` and `sameDeclared: false` (13 + `crossPredicateCall`), both profiles | `native-alias-conditions/expected-{tsconfig,loose}.json` (`type-native-alias-conditions-oracle`) |
| `type_composite_properties.rs` (N2) | `narrowed`, three profiles | `type-composite-properties-oracle.test.mjs:22` |
| `type_equality_flow.rs` (N2) | 8 markers | `type-equality-flow-oracle.test.mjs:14-17,34,38-41` |
| `type_expression_operators.rs` (N2) | `conditionalNested` | `native-expression-operators/expected-*.json`; inner read `type-native-expression-flow-admission-oracle.test.mjs:19-20` |
| `type_filter_origins.rs` (N2) | 5 rows | `native-filter-origins/expected-*.json` |
| `type_flow_continuation.rs` (N2) | `optionalAssigned`, `optionalSatisfiedEquality` | `native-flow-continuation/expected-tsconfig.json` |
| `type_identifier_completion.rs` (N2) | 3 `*Narrowed` rows | `native-identifier-completion/expected-*.json` |
| `type_mixed_alias_variables.rs` (N2) | 4 rows (message assertion dropped) | `native-mixed-alias-variables/expected-*.json` |
| `type_native_string_values.rs` (N2) | 6 switch rows | `native-string-values/expected-switches-{strict,loose}.json` |
| `type_optional_joins.rs` (N2) | `narrowedArm`, `truthyArm` | `type-optional-joins-oracle.test.mjs:16-17` |
| `type_switch_flow.rs` (N2) | 13 markers | `native-switch-flow/native-observations.json` (`type-switch-flow-oracle`) |
| `type_switch_properties.rs` (N2) | `sameDeclared: false` rows; trailing cause removed under `UnresolvedSymbol` | `native-switch-properties/expected-*.json` |
| `type_inference_lifecycle.rs` (N2) | `Partial` with a flow issue becomes the full envelope | **new**: root summary `{ failed: "chosen"; healthy: "chosen"; repeated: "chosen"; }` and the `narrowed = value` read `string` (`type-native-inference-lifecycle-oracle.test.mjs`) |
| `type_graph_inferred_constraint.rs` (N2) | depth-1 partial becomes the expanded constraint | constraint `string \| 0` (existing); **new**: the getter's `external` read `string` in all three profiles (`type-graph-inferred-constraint-oracle.test.mjs`) |
| `type_access_anchors.rs` (N2) | `assignedRead` | `type-access-anchors-oracle.test.mjs:32` |
| `type_assignment_continuation.rs` (N2) | 4 markers | `native-assignment-continuation/expected-*.json` |
| `type_basic_flow.rs` (N2) | `nested-pattern-key` | `type-basic-flow-oracle.test.mjs:24-29` (default `number`) |
| `type_flow_identity.rs` (N2) | `binaryIdentity` | `type-flow-identity-oracle.test.mjs:38-45`: `symbolIDPrefix: 1` gives `{ warm: string \| number; result: string; }`; prefix 0 shows the pinned checker's collision (`result: string \| number`), the documented identity difference. Already present; unchanged. |
| `type_loop_cache.rs` (N2) | 4 markers | `type-loop-cache-oracle.test.mjs:11-12,23-24` |
| `type_property_lookups.rs` (N2) | 17 numeric rows | `type-property-lookups-oracle.test.mjs:41-42` |
| `type_qualified_access.rs` (N2) | `assigned` | `type-qualified-access-oracle.test.mjs:21` |
| `type_capture_boundaries.rs`, `type_capture_flow.rs` (N2) | captured and definite-assignment markers | `type-capture-boundaries-oracle.test.mjs:12-13,26-27`; `type-capture-flow-oracle.test.mjs:11-15,30-32,50-54` |
| `type_reads.rs` (N2; `automatic-read` N5) | 10 rows; `automatic-read` | `type-native-read-admission-oracle.test.mjs` (`:41-50,93,127,133,171-173,191,195`; `automatic-read` `:43`) |
| `type_query.rs` (N2; `automatic-*` N5) | `narrowed-*`, `ordinary-pending`; `automatic-type`, `automatic-value` | `type-native-type-query-oracle.test.mjs:46-50` |
| `type_elaboration.rs` (N2) | 4 rows; `compoundReadonly` is `errorType: true` | `native-elaboration/expected-*.json` |
| `type_presentation.rs` (N2) | partial-child fixtures need a non-flow excluded dependency | **new**: `fixtures/types/presentation-jsx/` (a getter returning a JSX element, the same graph as `presentation-flow`): every lazy dependency `Element`, `array` `number[]`, `host` `Host`, three profiles (`type-presentation-flow-oracle.test.mjs`) |
| `constructs.rs`, `constructs_cli.rs` (N2) | the two `flow.ts` gaps become sites | `constructs-gaps/expected-tsconfig.json`: `flow.ts:6:26` and `flow.ts:14:10` are constructed `View` sites |
| `type_predicate_eligibility.rs` (N3) | `inferred`, `oneSided` | `type-predicate-eligibility-oracle.test.mjs:15,20-21` |
| `type_intrinsic_undefined.rs` (N5) | `automaticRead` (tsconfig, exact) | `type-intrinsic-undefined-oracle.test.mjs:20-21` |
| `type_before_use.rs` (N7) | 3 markers (tsconfig, legacy) | `type-before-use-oracle.test.mjs:18-27` |
| `type_property_inference.rs` (N7) | 6 markers | `type-native-property-inference-oracle.test.mjs:10-13,27,31` |
| `type_class_expression_checks.rs`, `type_class_heritage_checks.rs` (N7) | `initialized`, `initializedOverride` | `native-class-expression-checks/expected-*.json` (`"99"`); `native-class-heritage-checks/expected-*.json` (`"218"`) |
| new `type_flow_parity.rs`, `type_flow_predicates.rs`, `type_flow_instanceof_in.rs`, `type_flow_evolving.rs`, `type_flow_logical_targets.rs`, `type_flow_properties.rs` (N1–N7) | — | `flow-families` rows by case file |
| new `flow_consumers.rs`, `flow_cli.rs` (N8) | member occurrences, construction sites, a JSX-dependent narrowed read | `flow-families` `members`, `constructs`, `cases/consumers.ts` receiver reads; `jsx/` rows |

The presentation replacement is a JSX element because the product's JSX
refusal (`jsx_typing_required`, `source.rs` expression acquisition) is the
established partial-child producer (`native-jsx-partial`); the plan also
allows a generator body, which would need its own control. No migration is
blocked by a later family at N0; the red runs of N2–N7 identify such rows.

The (marker, profile) correspondence for the pre-existing controls comes from
four read-only inventory passes over the 35 test files, one per group of the
migration table, each recording the Rust assertion, its fixture, profiles and
the oracle row or line that pins it; the citations above were re-read at those
lines, and the 32 untouched oracles pass in the receipted batches. That is not
a mechanical proof for every row. Each N2–N7 task's red run is therefore the
enforcing check: a migrated expectation must cite a committed golden row or
oracle assertion for its exact marker and profile, and a row without one is
blocked until its oracle is extended, never pinned from product output.

### Validation receipts

All through `cctl validate run harness-test --queue-if-busy --require-match`
with explicit paths; no Rust build ran (nothing touched `target/`).

| Run | Files | Result |
| --- | --- | --- |
| `vrun-69c319e5-2ae4-4ea0-9def-019d0145e798` | flow-families oracle | cancelled: superseded when the recovery cases were added |
| `vrun-65634814-1ece-4dac-90f9-fc53aa97b369` | flow-families oracle | cancelled: the library lacked `Object`/`Function` values (TS2693 hid the `any` exception) |
| `vrun-82f82f80-e783-4c70-b89c-f82c4ee1ed57` | flow-families oracle | cancelled: launched detached by mistake; relaunched tracked |
| `vrun-0b488a6e-b56a-488f-ba4f-877f151a62c8` | flow-families oracle | failed: five profiles recorded, then every hook call failed with `spawnSync … EAGAIN` (below) |
| `vrun-a9f2e3ec-c873-45b3-9cd7-6b5b3495629f` | `tools/type-oracle-sessions.test.mjs` | RED: 8 unreaped compiler processes after 8 requests |
| `vrun-2c0dfdfe-a79e-4944-bca7-038e9229d7bd` | `tools/type-oracle-sessions.test.mjs` | GREEN: 1/1 after the fix |
| `vrun-ea225289-d5bb-4b3d-a89a-2197abca3cef` | flow-families oracle | capture: 44/44 fail only on missing goldens (ENOENT); every floor held; its 20 documents shared with `vrun-0b488a6e-b56a-488f-ba4f-877f151a62c8` are byte-identical |
| `vrun-5a3d1e56-f4e3-441f-b0bd-c2d1aed8ad62` | flow-families oracle | capture after adding `parameterPropertyBeforeUse`: sub-projects byte-identical to `vrun-ea225289-d5bb-4b3d-a89a-2197abca3cef`, main rows identical apart from the added row; goldens frozen from this run |
| `vrun-702d7c41-acba-4a6d-a628-b15df1dacc4b` | flow-families oracle | verification of the first freeze: 44/44 passed, 0 skipped (superseded by the review revision below) |
| `vrun-d78b0cea-cebe-4264-899e-85d521018ff5` | flow-families oracle | review revision (`errorAcquisitions`, key-property rows, depth library and unrelated chain): failed an over-strong recovery floor under `loose` and `implicit`, which do not demand the operand; floors moved after recording and narrowed to the TS2304 agreement |
| `vrun-bfaca9f5-92a4-4bf6-912f-0cf7a8bde824` | flow-families oracle | review capture: every floor held; 44/44 differ from the first goldens only by the new field, the five added rows, the depth recipe (one more line, no TS2318) and the unrelated chain; no earlier answer changed; goldens frozen from this run |
| `vrun-6c2225bb-6254-482a-ab58-61fd9e0deb88` | flow-families oracle | **verification: 44/44 passed, 0 skipped** (every golden equals a fresh compiler answer) |
| `vrun-dc52f2e4-8e24-47a0-888d-c1a1985f2d5d`, `vrun-dc4d67cb-d0b9-466c-a321-752771398c4c`, `vrun-57b5f671-717c-42ee-9334-5c4efde0e21d` | the three touched oracles, one per run | 2/2 each, 0 skipped |
| `vrun-c6c46487-59cd-479a-9cd8-3d689bb4bed8`, `vrun-3c855ef2-57d1-4176-88b8-59d8bfcbe6ca`, `vrun-75c9c71e-55ea-486f-b0c5-a61f4d631ae7` | the 32 untouched oracles behind the migration table, three batches | 29/29, 31/31, 46/46, 0 skipped (before the fix) |
| `vrun-73fe473f-9f15-48c1-a598-a277eae6a166`, `vrun-c6613fa9-ab6f-4dd6-a30b-ee58a462342c`, `vrun-39014c03-57f7-4c23-8d64-a384ac6bcbb4`, `vrun-635ff9de-0eba-43d1-979b-2ae110a2397c` | the same three batches; the touched oracles, the sessions test and `tools/type-oracle.test.mjs` | 29/29, 31/31, 46/46, 36/36, 0 skipped (after the fix) |

Three earlier batch submissions (`vrun-cf30235b-6e51-4acb-b17c-1da77ac83669`, `vrun-b8932311-6700-400b-8d0a-4b3e1a9452b4`,
`vrun-7f79fa06-ce9d-4b74-8062-e43c97d1bef3`) were refused with exit 2 before any test ran: the shell passed
the file list as one argument.

**Oracle tooling defect fixed.** Every `freshRequest` session closes its
compiler process, but the synchronous API keeps the event loop from turning,
so the closed process was never reaped while a test kept awaiting further
synchronous requests. The flow-families oracle's ~5,000 sessions reached the
macOS per-user process limit (2,784) at the sixth profile. `freshRequest`
(`tools/type-oracle.mjs`) now awaits one event-loop turn after `api.close()`;
`tools/type-oracle-sessions.test.mjs` is its regression test (RED and GREEN
above). No compiler answer changes: the 20 flow-families documents recorded
before it (`vrun-0b488a6e-b56a-488f-ba4f-877f151a62c8`) are byte-identical to those after it
(`vrun-ea225289-d5bb-4b3d-a89a-2197abca3cef`), and the 32 control oracles and `tools/type-oracle.test.mjs`
pass unchanged.

Throwaway probes behind the case design (not evidence of any answer):
`.cc/temp/n0/{time-probe,review-probe,options-probe,migration-probe,jsx-probe,object-probe,leak-probe,keyprop-probe}.mjs`
and `.cc/temp/n0/legacy-probe/`. One oracle run takes about 21 minutes on the
C-N0 host (`vrun-ea225289-d5bb-4b3d-a89a-2197abca3cef`: 1,238 s).

## N1: close the silent skips

Taken 2026-10-25 (run `run-89c1f805`, task N1) on top of the uncommitted N0
work. The admission gate (`reads.rs`, end of `read_flow_inner_completion`) is
unchanged: every read whose completed type differs from the admitted identity
is still refused with `flow_required`. Nothing is committed.

### Production changes

| Compiler operation (`flow.go`) | Native owner | Change |
| --- | --- | --- |
| `getTypeAtFlowAssignment` 254-268 (`containsMatchingReference` branch) | `reads.rs` `Node::Assignment` arm | A non-matching target that the reference contains is no longer skipped: an unreachable assignment gives the unreachable sentinel (`isReachableFlowNode`), an expando declaration continues to its antecedent as a **recursive** invocation (new `ReadWork::Recursive`: depth + 1 and its own Shared publication, as `return c.getTypeAtFlowNode(f, flow.Antecedent)`), anything else answers the declared type. |
| `containsMatchingReference` 1820-1829 | new `contains_matching_reference_completion` beside `is_or_contains_matching_reference_completion`, which now calls it (`isOrContainsMatchingReference` 1877) | One owner for receiver containment; the matching question stays `matching_reference_completion`. |
| `ast.IsVarConstLike` / `IsFunctionExpressionOrArrowFunction` in 261-263 | new `is_expando_function_declaration` over `syntax::is_var_const_like_flags` (combined flags from `variable_declaration_read_facts`) and `syntax::is_function_expression_or_arrow_function`; `FlowSyntax` gains the declaration's `initializer` child | `const`, `using`, `await using` continue; `var`, `let`, a non-function initializer and a parenthesized function do not. `IsInJSFile` is excluded by the input envelope (JavaScript roots are refused at load, `program/files.rs`; JavaScript resolutions are `Unsupported`). |
| `getFlowTypeOfReferenceEx` 111-113 (non-null parent) | new `non_null_parent_declared_completion`, in the same condition as the unreachable sentinel at the end of `read_flow_inner_completion` | Direct `NonNullExpression` parent (no parenthesis skipping), non-Never result, `getTypeWithFacts(NEUndefinedOrNull)` Never → declared type, for every reference kind (`reference_syntax(...).parent`, captured and created). As in the compiler, both declared-type answers precede the result check, so they return before the gate. |
| `getFlowTypeOfReferenceEx` 103-109, `getUnionOrEvolvingArrayType` 1294-1297 | end of `read_flow_inner_completion`; `flow_branch_union_completion` | Explicit refusal through `finalize_evolving_array_type` (N5). Not observable before N5: no evolving-array type is constructed. Test-first skipped for this reason. |
| `optionalChainContainsReference` 1830-1839 | `optional_chain_contains_reference_completion` | The inline copy in `has_matching_argument_completion` now calls the owner; `optional_chain_contains_completion(state, …)` is its reference-question form. |
| `narrowTypeByCallExpression` 457-466 (`hasOwnProperty`) | `narrow_call_condition_completion` | **Audit fix.** The false branch filters with `EQUndefined` (`TypeFacts::EQUAL_UNDEFINED`), not `IsUndefined`: a type parameter or `void` survives (`hasOwnFalseGeneric`, `hasOwnFalseVoid`, `exact` profile). |
| `narrowTypeBySwitchOptionalChainContainment` 1203 | `read_switch_clause_completion` | **Audit fix.** The case types are demanded only for a nonempty clause range: a bypass read no longer acquires the case expressions (`switchOptionalBypass`, `switchTypeofOptionalBypass`). |
| `getTypeAtFlowAssignment` 269-273 (`for (… in ref)`) | new `for_in_non_null_target_completion` in the `Node::Assignment` arm | **Review fix.** The branch's test (a variable declaration heading a `for … in` whose expression matches the reference or is an optional chain containing it) now refuses with `flow_required` in every profile; N2 replaces the refusal with the port. Before, the read continued to the antecedent, which answered `forin` with the declared type and, once the non-null rule was ported, `nonnullForin` too (TypeScript: `never`). |
| `isExhaustiveSwitchStatement` 1912-1926 | `exhaustive_switch_completion` | **Audit fix.** An interrupted computation removes its `Computing` slot, so a later question in the same request recomputes (and fails again) instead of reading the circular `false`. A reentrant `false` that a nested question installed stays, as in the compiler. Reproduction: `jsx/cases.tsx` `exhaustiveHost`, whose second deferred property answered `string \| number` (TypeScript: `string`) after the first property's JSX refusal. |

Names attached to inline ports (no behavior): `getTypeAtFlowNode` (doc of
`read_flow_inner_completion`), `getTypeAtFlowAssignment`, `getTypeAtFlowCall`
(the `Node::Call` arm and `ReadWork::Assertion`), `getTypeAtSwitchClause`,
`getTypeAtFlowBranchLabel` (`ReadWork::Branch`/`Bypass`),
`narrowTypeByAssertion`, `narrowTypeByOptionality` (the
`narrow_condition_completion` prologue; its doc no longer claims
`narrowTypeByTypeof`, which is in `equality.rs`), `narrowTypeBySwitchOnTrue`,
`narrowTypeBySwitchOptionalChainContainment`, `eachTypeContainedIn`,
`narrowTypeByTypeFacts`, `getUnionType` (`switch_union_completion`),
`getAssignedTypeOfArrayLiteralElement`, `getAssignedTypeOfSpreadExpression`,
`getAssignedTypeOfPropertyAssignment`,
`getAssignedTypeOfShorthandPropertyAssignment` (`source/assignments.rs`),
`getTypeOfDestructuredSpreadExpression` and `getTypeWithDefault`
(`evaluation/reads/assignments.rs`, where they actually run; the evidence
above placed them in `source/assignments.rs`).

### Fixture additions (oracle capture; test-first exempt)

Expected answers come from the pinned compiler only. `cases/parity.ts` gains
thirteen reads at its end (`containsrefElement`, `containsrefDeep`,
`containsrefUnreachable`, `continueConstParenthesized`, `nonnullProperty`,
`nonnullThis`, `nonnullNever`; from the audit `hasOwnFalseGeneric`,
`hasOwnFalseVoid`, `switchOptionalBypass`, `switchTypeofOptionalBypass`; from
the implementation review `nonnullForin`, `nonnullBoth`), so no earlier
position moves. `jsx/cases.tsx` gains `exhaustiveFirst`, `exhaustiveSecond`
and `exhaustiveHost` (the oracle's JSX read count is 5). The `depth/` recipe
gains `depthContinuation1998` and `depthContinuation1999`, which replace the
recipe's prefix and suffix (the oracle now accepts per-case ones) and add a
compiler-rule floor: the continuation is one recursive level after the
guards (`flowDepth` = guards + 1, error type from 2,000). Each of the three
captures was compared with the previous goldens before they were replaced:
in every profile only the new rows, the edited file's input hash and, in the
first capture, three non-target `constructs` literal rows (the new
`{ y: undefined }` literals) differ; no earlier read, member, construction
or depth answer changed, and the untouched sub-project documents are
byte-identical.
Compiler facts the new rows fix:

- An unreachable containing assignment gives the unreachable sentinel, which
  a join drops (`containsrefUnreachable`: `string`, changed), where the
  declared type would have been admitted.
- A parenthesized function initializer does not continue
  (`continueConstParenthesized`: declared).
- The non-null rule applies to property and `this` references
  (`nonnullProperty`, `nonnullThis`: declared) and not to a Never result
  (`nonnullNever`: `never`).
- `exact` profile only: the `hasOwnProperty` false branch keeps `T` and
  `void` (`hasOwnFalseGeneric`: declared `T | undefined`;
  `hasOwnFalseVoid`: `void | undefined`).
- A bypass read on an optional-chain switch acquires no case type
  (`switchOptionalBypass`, `switchTypeofOptionalBypass`: declared, no
  diagnostic code, `errorAcquisitions` 0, while the case names are
  unresolved).
- Both JSX-project reads and both `Host` properties are `string`: the switch
  is exhaustive.
- `nonnullForin` is `never` under `strictNullChecks` (the for-in branch makes
  the `undefined` antecedent Never, so the non-null rule does not apply) and
  the declared `{ a: 1; }` without it; `nonnullBoth` (`null | undefined`
  after `n == null`) is the declared type.
- `depthContinuation1998` is `string` at depth 1,999 (TS2448 for the use
  before the declaration); `depthContinuation1999` reaches 2,000: the error
  type, TS2563 and `error_type`.

### Validation receipts

| Run | Files | Result |
| --- | --- | --- |
| `vrun-7833a6a3-dff1-40a7-b3d9-2d6a3a856d01` | flow-families oracle | capture 1: 33 passed; the 11 main tests failed only on their golden comparison (seven new rows); goldens replaced from it |
| `vrun-471200ab-41ad-4333-8e95-6d7572934978` | `tests/type_flow_parity.rs` | invalid red: the test's marker list was not in source order (setup) |
| `vrun-8823fb65-3c18-4e69-9f6f-4a7b56a64da0` | same | red for the right reason, but stopped at the first row; the test was changed to report every row |
| `vrun-14a43623-1daa-4817-b072-94b31dcb1e80` | same | invalid red: the pending rows were wrongly required to be changed types in every profile (they are the declared type without `strictNullChecks`) |
| `vrun-743b542d-013c-461c-ab39-c4843ea715a6` | same | **RED 1**: 107 reads fail, each with the gate's `flow_required` where TypeScript answers the declared type: `containsref`, `containsrefElement`, `containsrefDeep`, `continueVar`, `continueLet`, `continueConstObject`, `continueConstParenthesized`, `nonnull`, `nonnullUndefined`, `nonnullProperty`, `nonnullThis` (strict profiles), and the `continue*` declared rows in `loose`/`nullable`; every changed-type row already matched |
| `vrun-34e30263-9e89-4917-a47b-a5b317d222d7` | same | **GREEN 1**: passed |
| `vrun-44c140ff-1fb1-4d1d-960f-731fbcfec04a` | same, with three temporary mutations (no reachability question, no continuation, no Never condition), reverted afterwards (file compared byte for byte) | 64 reads fail: `containsrefUnreachable` (9 strict profiles), `continueConst`, `continueConstArrow`, `continueUsing`, `continueAwaitUsing` and `nonnullNever` (all 11): the changed-type rows discriminate the branches they guard |
| `vrun-ffa2f34e-2341-4d08-b8f1-477828da809a`, `vrun-28707b43-3e61-40ce-86b8-4e3baa99afbe` | format | line-width diffs, then passed |
| `vrun-02c60bf5-0662-4adf-8b3b-0a9c6cf430af` | lint | passed (batch 1) |
| `vrun-b99f088f-e4c6-4750-9931-cdb88840e148` | flow-families oracle | capture 2, cancelled when the agent session ended; rerun below |
| `vrun-751dbd4f-2146-4a96-9d18-dbf39de0ae79` | flow-families oracle | capture 2: 22 passed; the 11 main and 11 JSX tests failed only on their golden comparison (four and three new rows); goldens replaced from it |
| `vrun-c39be9d3-e00e-4e43-8162-d64f1f7cd0ca` | `tests/type_flow_parity.rs` | **RED 2**: 19 parity reads (`switchOptionalBypass`/`switchTypeofOptionalBypass` fail with `unresolved_symbol` from the case names in the 9 strict profiles; `exact` `hasOwnFalseGeneric` with `flow_required`); `exhaustiveHost`'s second property is `string \| number` after the first property's `jsx_typing_required` |
| `vrun-43189908-c993-49e2-b2c5-89ff9d1ecdef` | same | **GREEN 2**: both tests passed |
| `vrun-56f11bb3-a70a-4139-93c5-4338d99af236`, `vrun-463b9dcf-f6b1-40e7-92ca-715ffde22841` | format | test line widths, then passed |
| `vrun-1dc2a086-6c2a-46f1-aef1-a3fd71172015` | the plan's N1 batch: `type_basic_flow`, `type_reads`, `type_loop_cache`, `type_switch_flow`, `type_flow_identity`, `type_flow_limits` | **passed unchanged** (6 files, 0 skipped) |
| `vrun-47956b27-0e94-4fb5-b595-c0cc6dedee08` | the 30 migration-table Rust files outside the N1 batch, plus `type_try_flow.rs` | passed unchanged: no `flow_required` expectation needed migrating at N1 |
| `vrun-c0f3df63-f794-45ea-b018-3d46f9ab722e` | 19 member, reference, CLI and narrowing consumer files | passed unchanged |
| `vrun-224ae8b6-874a-42eb-b9e0-753943129bb0` | lint | passed (final code) |
| `vrun-ac5e57e5-b178-45f3-9b95-584b46a1bb78` | flow-families oracle | verification, cancelled when the agent session ended; rerun below |
| `vrun-60aa0425-f64c-4221-ba05-36546b5d1a32` | flow-families oracle | verification of the capture-2 goldens: 44/44 passed, 0 skipped (superseded by the review revision) |
| — | independent read-only implementation review (see "Implementation review" below) | one high finding (`nonnullForin`), accepted |
| `vrun-d64a4758-de3f-47cf-adfa-1777214fdad7` | flow-families oracle | capture 3: 22 passed (every floor held, including the new continuation floor); the 11 main and 11 depth tests failed only on their golden comparison (two new rows each); goldens replaced from it |
| `vrun-0ad2f900-9260-4e84-84c9-c4ff8453300b` | `tests/type_flow_parity.rs` | **RED 3**: 33 reads; `nonnullForin` answered `{ a: 1; } \| undefined` (TypeScript `never`) and `forin`/`forinOptionalChain` their declared types, where the for-in refusal is expected in every profile; the recursion test already passed (GREEN 1 implemented it; proven by the mutation below) |
| `vrun-f98dd48d-3a23-4419-ac65-8e09a14beddb` | same | **GREEN 3**: all three tests passed |
| `vrun-070af4c3-3dd2-4f7e-866b-0ce4f1db1999` | same, with the continuation temporarily a tail step (reverted, compared byte for byte) | `depthContinuation1999` answered the gate's refusal instead of the compiler's depth error: the recursion test discriminates |
| `vrun-a5f9c907-dd8d-43d3-81ac-0a02f4c77866`, `vrun-6dbd2ce1-8f57-47e5-aae7-45344dfebeb0` | format | line-width diffs, then passed |
| `vrun-103edbd1-89ae-450c-8556-5034d58fa2b5` | `type_flow_parity` and the plan's N1 batch | **passed** (7 files, 0 skipped) on the final code |
| `vrun-1a254ac5-6446-4e72-85d5-8ddc174a422f` | the 31 files of `vrun-47956b27…` and the 19 of `vrun-c0f3df63…` | passed unchanged (50 files) on the final code |
| `vrun-ac507933-2fa4-495f-a617-04c8d393ad3f` | lint | passed (final code) |
| `vrun-860084b4-6a9e-4160-8544-4f4a65a4632e` | flow-families oracle | **verification of the final goldens: 44/44 passed, 0 skipped** (every golden equals a fresh compiler answer, every floor holds) |

No `cargo` test command ran outside `cctl validate`. Throwaway probes behind
the cases (not evidence of any answer): `.cc/temp/n1/probe-*`.

### Implementation review

An independent read-only review of the diff against `flow.go` (this run,
before task completion) found:

| Finding | Disposition |
| --- | --- |
| High: the non-null rule answers the declared type before the gate, so a wrong nullable result from the unported `for … in` branch became an admitted answer (`if (maybe === undefined) for (const k in maybe) maybe!`: TypeScript `never`, product the declared type; before N1 it was refused) | Accepted. The branch now refuses (`for_in_non_null_target_completion`) wherever it applies, in every profile, until N2 ports it; `nonnullForin` reproduces it (RED 3, GREEN 3). With it, no unported arm can feed the non-null rule: every other unported family refuses before a result exists. |
| Medium: the `for … in` rows were skipped by the test while the product answered them wrongly | Accepted with the same change: `forin`, `forinOptionalChain` and `nonnullForin` are asserted as the for-in refusal in every profile. Cost until N2: reads of a `for … in` statement's iterated reference inside its body refuse even where the antecedent is already non-null, or `strictNullChecks` is off and the answer would equal it (`loose`/`nullable` `forin`). Nothing is merged between N1 and N2. |
| Low: no row separated the recursive continuation from a tail step; no `null \| undefined` non-null row | Accepted: `depthContinuation1998/1999` (and the mutation run) and `nonnullBoth`. The reviewer verified by reading, with no row needed, that `export const`, `const` in a `for` initializer, `declare const`, binding patterns and catch variables match `isVarConstLike`. |

The reviewer found no other in-progress or partial cache state in `reads/`
that a later question in the same checker could read as a success: the loop
cache publishes only completed loops and restores its scopes, the switch type
and reachability caches publish only completions, capture marking replaces
`Marking` with `Failed`, and the narrowed and assignment caches install only
after success.

### Per-arm parity checklist

Each arm was read against the pinned `internal/checker/flow.go` (Go source
`2bd066d…`); line numbers are that file's. "Exact" means every branch,
early return, cache read and cache write of the Go function has a native
counterpart in the same order. Four independent read-only audits (loop label
and keys; switches; equality; assignment recipes and reachability) and this
task's own reading of `reads.rs` produced it; each divergence they reported
was reproduced with a throwaway probe against the release binary and the
pinned API (`.cc/temp/n1/probe-*`) before it was fixed. Markers are
flow-families golden rows (`cases/<file>.ts` unless a project is named);
tests are existing Rust files that pin the arm's behavior.

**`getTypeAtFlowNode` (117-206) — `read_flow_inner_completion` (`reads.rs`)**

| Native arm | Go | Status | Markers / tests |
| --- | --- | --- | --- |
| `Visit`/`VisitCreated` entry depth guard; `native_flow_depth_error` sets `analysis_disabled` | 118-127 | exact | `depth/` `depthGuards1999/2000/2001`, `depthFlat4000`, `depthFlatUnrelated4000`; `type_flow_limits.rs` |
| Shared lookup and publication (`visit_shared`, `ReadInvocations::finish`; first entry wins) | 130-140, 195-198 | exact | `type_flow_limits.rs` (`shared_diamond_recovery…`), `type_basic_flow.rs` |
| `Node::Unreachable` → declared | 190-193 | `convertAutoToAny` **pending N5**: it differs only for an auto declared type; every such read is refused afterwards (identifier: `check_identifier_completion`'s automatic tail; `this.p` of an auto-typed property: `variables.rs` property inference, N7, refuses before `flow_type_of_property_completion` is reached — probe `probe-autounreachable`) | `evolving.ts` `autoUnreachable` (N5); `type_reads.rs` (`…unreachable_nodes_keep_exact_reads`), `type_loop_cache.rs` |
| `Node::Start` (`schedule_flow_start`) | 181-189 | exact | `definite.ts` `letCaptured*`; `type_capture_flow.rs`, `type_capture_boundaries.rs` |
| `Node::Assignment`, matching target: reachability, compound (`ReadWork::Compound`), `isInCompoundLikeAssignment`, union assignment reduction | 223-248 | exact; the auto branch (231-240) is an explicit refusal (N5) | `evolving.ts` `autoAssigned`… (N5); `type_assignment_continuation.rs`, `type_basic_flow.rs` |
| `Node::Assignment`, `containsMatchingReference` | 254-268 | **ported (N1)** | `containsref`, `containsrefControl`, `containsrefElement`, `containsrefDeep`, `containsrefUnreachable`, `continueConst`, `continueConstArrow`, `continueUsing`, `continueAwaitUsing`, `continueVar`, `continueLet`, `continueConstObject`, `continueConstParenthesized` |
| `Node::Assignment`, `for (… in ref)` non-null | 269-273 | **explicit refusal** (`for_in_non_null_target_completion`), ported in N2 | `forin`, `forinOptionalChain`, `nonnullForin` (refused in every profile); controls `forinExisting`, `forinAfter` asserted as their declared answers |
| `Node::Assignment`, no effect → tail | 274 | exact | every unrelated assignment, e.g. `depthFlatUnrelated4000` |
| `Node::Call` (`getTypeAtFlowCall`): asserts predicate → `ReadWork::Assertion`; never return → unreachable sentinel; else tail | 288-314 | exact | `predicates.ts` `neverReturn`, `assertsPlain*`; `type_try_flow.rs`, `type_reads.rs` |
| `ReadWork::Assertion` | 293-308 | exact, except a predicate with a type: explicit refusal (N3, `narrowTypeByTypePredicate`); evolving antecedent refused (N5) | `assertsIs*`, `unrelatedAssertion` (N3); `unrelatedPlainAssertion`; `type_flow_continuation.rs` |
| `Node::Condition` + `ReadWork::Condition` | 354-375 | exact | `type_reads.rs` (`a_never_antecedent_does_not_consume…`), `type_equality_flow.rs` |
| `Node::Label` (branch), `ReadWork::Branch`/`Bypass`, `next_branch_path`, `branch_antecedents` | 158-164, 208-218, 1232-1291 | exact (declared/initial early returns, dedup, per-antecedent subset question, bypass after all paths with Never → seen → exhaustive short circuit) | `type_basic_flow.rs` (`a_declared_initial_branch_stops…`), `type_switch_flow.rs` (`exhaustive_switches_remove_only…`), `type_optional_joins.rs` |
| `Node::Label` (loop), `begin_flow_loop`/`resume_flow_loop` (`loops.rs`) | 165-170, 1304-1381 | exact: key once per read, non-dotted → declared, completed cache, first nonempty active entry (Literal, incomplete), first antecedent unscoped, later ones push the active entry and hide the expression cache, a cache hit after a back edge returns, subset against the initial type, stop at the declared type, incomplete first antecedent writes no cache | `type_loop_cache.rs`, `type_flow_identity.rs`; `evolvedLoop`, `autoLoop` (N5) |
| `Node::ArrayMutation` | 1383-1413 | a matching auto receiver is an explicit refusal (N5); otherwise tail, exact | `evolvedPush`… (N5); `type_basic_flow.rs` (`only_native_array_mutation_forms…`) |
| `Node::ReduceLabel` + `ReadWork::Reduce` | 177-180 | exact (recursive, reduction scope pushed and popped) | `type_try_flow.rs` |
| `Node::Pending` | binder `bindLogicalLikeExpression` | explicit refusal (N6) | `logical.ts` `logical*` (N6) |
| `Node::SwitchClause` + `ReadWork::Switch` | 156-157, 1046-1076 | see switches below | |
| End of the read | `getFlowTypeOfReferenceEx` 81-115 | `flowAnalysisDisabled` (82-84) exact (`check_identifier_completion`, `flow_type_of_reference_with_admission_completion`); evolving result and operation target (103-109) explicit refusal (N5); unreachable sentinel (111) exact; **non-null parent (111-113) ported (N1)**; the admission gate remains (N2) | `nonnull`, `nonnullUndefined`, `nonnullProperty`, `nonnullThis`, `nonnullNever`, `nonnullParenthesized`, `nonnullControl` |
| `flow_branch_union_completion` | `getUnionOrEvolvingArrayType` 1293-1302 | evolving list and finalization explicit refusals (N5, with the auto-sentinel refusal); union, `recombineUnknownType`, declared identity exact | `evolvedJoin`, `autoBranches` (N5); `type_basic_flow.rs` |

**Narrowing (`reads.rs`, `reads/narrowed.rs`)**

| Native owner | Go | Status | Markers / tests |
| --- | --- | --- | --- |
| `narrow_condition_completion` (optionality prologue; `alias_condition_initializer_completion`; wrappers; `!`; binary dispatch) | `narrowType` 377-413, `narrowTypeByOptionality` 415-426, `narrowTypeByBinaryExpression` 469-554 | exact, except `instanceof` and `in` (516-536): explicit refusal for every reference (N4) | `type_alias_conditions.rs`; `unrelatedInstanceof`, `unrelatedIn`, `unrelatedPrivateIn` (N4) |
| `narrow_truthiness_completion` | `narrowTypeByTruthiness` 428-442 | exact | `type_optional_joins.rs` |
| `narrow_call_condition_completion` | `narrowTypeByCallExpression` 444-467 | `is`/`this is` predicate: explicit refusal (N3); **`hasOwnProperty` false branch fixed (N1): `EQUndefined`** | `predicates.ts` (N3); `hasOwnMissingType`, `hasOwnFalseGeneric`, `hasOwnFalseVoid` |
| `narrow_assertion_completion` | `narrowTypeByAssertion` 338-352 | exact | `assertsPlain`, `assertsPlainAnd` |
| `discriminant_property_access_completion`, `candidate_discriminant_property_access_completion`, `narrow_discriminant_facts_completion` | 1415-1486, 713-736 | exact | `type_switch_properties.rs`, `type_equality_flow.rs` |
| `matching_reference_completion`, `stable_element_key_completion` | `isMatchingReference` 1576-1634 | exact | `type_flow_identity.rs`, `type_reads.rs` |
| `contains_matching_reference_completion` (new), `is_or_contains_matching_reference_completion` | 1820-1829, 1877-1884 | exact | the `containsref*` and `continue*` rows |
| `optional_chain_contains_reference_completion` (one owner now) | 1830-1839 | exact | `switchOptionalChain`, `predicateOptionalChain` (N3) |
| `reference_candidate`, `has_matching_argument_completion` | 1840-1853, 1865-1875 | exact | `predicateDiscriminant*` (N3) |
| `getReferenceRoot` | 1855-1863 | not ported here: its only caller is `isEvolvingArrayOperationTarget` (1521-1534), so it is **transferred to N5** (an uncalled port would be dead code) | `evolvedLengthTarget`, `evolvedPushTarget` (N5) |

**Equality (`reads/equality.rs`)**: `narrow_equality_condition_completion`
(469-515), `narrow_equality_value_completion` (`narrowTypeByEquality`
556-600), `coercible_under_double_equals` (1907-1910), `is_unit_like_type_completion`
and `extract_unit_type`, `narrow_optional_equality_completion`
(`narrowTypeByOptionalChainContainment` 1019-1044), `narrow_typeof_condition_completion`
(602-632), `narrow_literal_condition_completion` (634-643),
`narrow_discriminant_equality_completion` (690-711), `narrow_discriminant_completion`
(713-736), `matching_constructor_reference_completion` (738-745),
`narrow_constructor_equality_completion` (`narrowTypeByConstructor`,
`isConstructedBy` 747-791) and the inline `narrowTypeByBooleanComparison`
(793-796, named by its comment): every branch exact, operand sides and order
included (`typeof` on either side, left match first, strict optional-chain
adjustment reassigning the type, discriminant left then right, constructor,
boolean literal against a non-access operand). The audit found no divergence.
Tests: `type_equality_flow.rs`, `type_composite_properties.rs`,
`type_native_string_values.rs`, `type_expression_operators.rs`.

**Switches (`reads/switches.rs`)**

| Native owner | Go | Status | Markers / tests |
| --- | --- | --- | --- |
| `read_switch_clause_completion` | `getTypeAtSwitchClause` 1046-1076 | exact | `type_switch_flow.rs`, `type_switch_properties.rs` |
| its `true` arm | `narrowTypeBySwitchOnTrue` 1166-1200 | exact; a clause using `instanceof`/`in` refuses through `narrow_condition_completion` (N4) | `type_switch_flow.rs` |
| its optional-chain arm | `narrowTypeBySwitchOptionalChainContainment` 1202-1208 | **fixed (N1)**: `start != end` before the case types | `switchOptionalChain`, `switchOptionalBypass`, `switchTypeofOptionalBypass` |
| `switch_discriminant_completion` | `narrowTypeBySwitchOnDiscriminant` 1078-1134 | exact | `type_switch_flow.rs` |
| `switch_typeof_completion`, `narrow_type_name_completion`, `narrow_type_facts_completion` | 1136-1164, 645-671, 673-688 | exact | `type_switch_flow.rs` (`typeof_witnesses_preserve…`) |
| `switch_discriminant_property_completion` | 1210-1230 | exact | `type_switch_properties.rs` |
| `replace_primitives_with_literals_completion` | 1886-1905 | exact | `type_switch_flow.rs` |
| `exhaustive_switch_completion` | `isExhaustiveSwitchStatement` 1912-1926 | **fixed (N1)**: an interrupted computation leaves no `Computing` slot | `jsx/` `exhaustiveHost`, `exhaustiveFirst`, `exhaustiveSecond` |
| `compute_exhaustive_switch_completion` (with inline `eachTypeContainedIn`) | 1928-1966 | exact | `type_switch_flow.rs` (`exhaustive_switches…`) |
| `switch_witnesses`, `switch_not_equal`, `switch_clause_types_completion` | 1968-2024 | exact | `type_native_string_values.rs` (`typeof_switch_witnesses…`) |

**Initial and assigned types, reachability.** `initial_or_assigned_type_completion`
and the `source/assignments.rs` recipes (276-281, 2209-2419) and
`reachable_flow_completion` (`isReachableFlowNode(Worker)`, `isFalseExpression`
2483-2573) are exact. Where the compiler silently obtains `errorType` (an
object rest binding or assignment, a non-literal computed destructuring key, a
`never` iterated initializer) and then keeps the declared union, the product
carries that recovery value and the read fails; this is the design's
recovery row ("Failure distinctions preserved"), not a skip, and it is
unchanged. Tests: `type_assignment_continuation.rs`, `type_basic_flow.rs`,
`type_try_flow.rs`, `type_reads.rs`.

**Explicit refusals that remain, by owning task**

| Task | Producers |
| --- | --- |
| N2 | the admission gate (end of `read_flow_inner_completion`); the `for … in` branch (`for_in_non_null_target_completion`) |
| N3 | `ReadWork::Assertion` with a typed predicate; `narrow_call_condition_completion` with an `is`/`this is` predicate |
| N4 | `narrow_condition_completion` on `instanceof`/`in` (also reached from `switch (true)` clauses and inlined aliases) |
| N5 | `check_identifier_completion` automatic tail; the `Node::Assignment` auto branch; `Node::ArrayMutation` on a matching auto receiver; `flow_branch_union_completion` auto sentinels; `finalize_evolving_array_type` (end of read, condition, assertion, branch union); `convertAutoToAny` in `Node::Unreachable`; `getReferenceRoot` |
| N6 | `Node::Pending` (`reads.rs`, `reads/reachability.rs`) |
| N7 | `access.rs` property used before assignment; `variables.rs` constructor/static-block property inference |

### What this proves and what remains

The tests prove, through `Project::type_of` and the expanded `Host` type in
every profile, that the reads TypeScript leaves at their declared type now
return it, that the continuation is one recursive level (the compiler's
depth error at exactly 1,999 guards), and that each closed branch's guard
rows discriminate (the mutation runs). They do not prove parity of any
changed-type answer: with the gate in place those reads are asserted only as
the gate's refusal (`containsrefControl`, `containsrefUnreachable`,
`continueConst`, `continueConstArrow`, `continueUsing`,
`continueAwaitUsing`, `nonnullControl`, `nonnullParenthesized`,
`nonnullNever`, `switchOptionalChain`, `widenedlet`, `exact`
`hasOwnFalseVoid`, `depthContinuation1998`) or the for-in refusal
(`forin`, `forinOptionalChain`, `nonnullForin`), and N2 asserts their
TypeScript answers when it removes the gate and ports `for … in`. The checklist is a
reading of every arm against `flow.go`, cross-checked by the four audits, not
a mechanical proof. Removing the gate alone would not establish parity; the
families listed as refusals above still need their own ports and red runs.

Transferred or pending, with their markers:

- `for … in` (`forin`, `forinOptionalChain`, `nonnullForin`): N2, as
  planned, but it now refuses until then (review finding below) instead of
  keeping the pre-existing declared answer the design expected to persist
  between N1 and N2.
- `convertAutoToAny` in the unreachable arm (`autoUnreachable`): N5. It also
  answers auto-typed `this.p` reads in a constructor, which N7's
  property-inference refusal reaches first; N7, after N5, relies on it.
- `getReferenceRoot`: N5, with `isEvolvingArrayOperationTarget`
  (`evolvedLengthTarget`, `evolvedPushTarget`).
- N4: the `in` missing-type branch's false facts are `EQUndefined`, as in the
  corrected `hasOwnProperty` branch.

## N2: remove the admission gate

Taken 2026-10-25 (run `run-66294cec`, task N2) on top of the uncommitted N0
and N1 work. The admission gate at the end of `read_flow_inner_completion`
is gone: a completed use-site read is `getFlowTypeOfReferenceEx`'s result.
The families that are not ported (N3–N7) still refuse explicitly before a
result exists. No flag, output field, failure reason or CLI text changed, so
no agent distribution surface changed (N9 retires `flow_required` and owns the
guidance). Nothing is committed.

### Production changes

| Compiler operation (`flow.go`) | Native owner | Change |
| --- | --- | --- |
| `getFlowTypeOfReferenceEx` 103-115 | end of `read_flow_inner_completion` (`reads.rs`) | The identity comparison and its `flow_required` refusal are deleted. The native order is unchanged: the error type returns as is, an evolving result refuses (N5, `finalize_evolving_array_type`), the unreachable sentinel and the non-null-parent rule answer the declared type, otherwise the completed type is the answer. |
| `getTypeAtFlowAssignment` 269-273 (`for (… in ref)`) | `Node::Assignment` arm; new `ReadWork::ForIn` | N1's refusal is replaced by the port. `for_in_non_null_target_completion` stays the branch test. The antecedent is a recursive invocation (a child frame: depth + 1, its own Shared publication), then `finalizeEvolvingArrayType` (the N5 refusal for an evolving antecedent) and `getNonNullableTypeIfNeeded` (the existing `non_nullable_type_if_needed_completion` in `structure.rs`). The result is a complete flow type: the compiler's `FlowType{t: …}` drops the antecedent's incomplete flag. |
| admission plumbing | `ReadState`, `reads/reference.rs`, `reads/invocations.rs`, `expression.rs` | Deleted: `ReadState.admitted`, `literal_base_admission`, `regular_expression`; `FlowReferenceQuestion.admitted`; `ReadInvocations.admitted_literal_base` and its two writers (the compound and compound-like assignment branches, which keep their `getBaseTypeOfLiteralType` demand); the expression cache's `regular_reference` and `is_regular_expression_reference` (`getRegularTypeOfExpression` keeps its regular-literal normalization). |
| `getFlowTypeOfReferenceEx` entry | `flow_type_of_reference_completion` (`reads/reference.rs`) | `flow_type_of_reference_with_admission_completion` is folded into it: one operation (`flowAnalysisDisabled`, explicit or attached flow node, absent flow → declared, the read). `access_reference_flow_completion` is deleted; its three callers (`access.rs` twice, `indexed_access.rs`) build the question with no container and no explicit node, as the compiler passes `nil, nil`. |
| callers | `this.rs`, `variables.rs`, `type_checks/classes.rs`, `signatures/predicates.rs`, `reads/narrowed.rs`, `reads/before_use.rs`, `check_identifier_completion` | `admitted` removed from every question; comments that described the gate are rewritten (also `reads/switches.rs`, `reads/assignments.rs`, `source/reads.rs`). |

Searches for the removed identifiers (the `admitted` field,
`literal_base_admission`, `regular_expression`, `admitted_literal_base`,
`with_admission`, `access_reference_flow`, `regular_reference`) find no
remaining use in `src/`; the word "admitted" survives only in comments about
the input and syntax profiles, which are unrelated to the gate.
The new code adds no `.ok()`, `unwrap_or*`, wildcard arm, lossy conversion,
`unwrap` or `expect`.

### Test migrations

Every expected value is a committed compiler control for its marker and
profile; none was taken from product output. "Golden" means the test reads
the `expected-*.json` row at run time.

| File | Rows (profiles) | Final outcome | Control |
| --- | --- | --- | --- |
| `type_flow_parity.rs` | all 32 parity markers (11 profiles), including `forin`, `forinOptionalChain`, `nonnullForin` | `Found`, expression, golden summary, no issues; `FOR_IN_READS`, the gate and for-in messages and the refusal branches are deleted | `flow-families/expected-*.json` |
| `type_flow_parity.rs` (added after review) | all 17 `cases/definite.ts` reads (11 profiles): captured and uncaptured `let` before and after assignment, `let x!`, `number \| undefined`, `any`, and the option-only catch-variable and unchecked-access rows | `Found`, expression, golden summary, no issues (for example `catchTruthy` `{}` strict, `any` loose and `catchany`, `unknown` nullable; `uncheckedUnguarded` `number \| undefined` under `unchecked`) | `flow-families/expected-*.json` |
| `type_flow_parity.rs` | all 7 `depth/` rows (11 profiles) | `depthGuards1999` `string \| number`, `depthFlat4000` `string`, `depthFlatUnrelated4000` declared, `depthContinuation1998` `string`: `Found`; `depthGuards2000`/`2001`, `depthContinuation1999`: `InvalidSemantic`/`error_type` on the read's line | `flow-families/depth/expected-*.json` (`errorType`, `demandFailures: ["error_type"]`) |
| `constructs.rs`, `constructs_cli.rs` | View in `constructs-gaps` | `flow.ts:6:26` and `flow.ts:14:10` are sites (4 decided sites with `10:10` and `22:22`); 3 gaps: `coverage partial (3 gaps: 2 unsupported_semantic_form, 1 overload_recovery)`, `… 1 more gap` at `--limit 2`, `display.gaps.total` 3 | `constructs-gaps/expected-tsconfig.json` |
| `type_presentation.rs` | the eight partial-child tests | unchanged subject: the lazy child is now the `presentation-jsx` getter (`.tsx` files with its JSX namespace and `jsx: preserve`), refused as `jsx_typing_required` at its `<div />` with message "JSX result types require deferred JSX typing"; wire builders, byte boundaries and source-site order follow it | `presentation-jsx` rows of `type-presentation-flow-oracle.test.mjs` |
| `type_presentation.rs` | new `narrowed_lazy_dependencies_expand_as_their_typescript_types` | the old `presentation-flow` graphs (`array`, `host`, `shared`, `independent`, `later`, 3 profiles) are `Found` with every dependency node the union `string \| 0` and no unsupported node | `presentation-flow` rows of the same oracle |
| `type_alias_conditions.rs` | 13 rows (tsconfig, loose) | golden summaries; `crossPredicateCall` keeps its refusal (N3) | `native-alias-conditions/expected-*.json` |
| `type_composite_properties.rs` | `narrowed` (3) | `{ p: 1; b: number; }` | `type-composite-properties-oracle.test.mjs:22` |
| `type_equality_flow.rs` | 8 markers (3) | `1`, `1`, `2`, `number`, `never` (`number` loose), `{ value: number; }`, `number`, `{ kind: "a"; value: number; }` | `type-equality-flow-oracle.test.mjs:14-17,34` |
| `type_expression_operators.rs` | `conditionalNested` (3) and its inner read | golden `1 \| 2 \| 3`; inner `booleanValue` `true` | `native-expression-operators/expected-*.json`; `type-native-expression-flow-admission-oracle.test.mjs:19-20` |
| `type_filter_origins.rs` | 5 rows (3) | golden (`Pair`, `Tagged`, `string`, the intersection union) | `native-filter-origins/expected-*.json` |
| `type_flow_continuation.rs` | `optionalAssigned`, `optionalSatisfiedEquality` | golden `{ p: number; }` | `native-flow-continuation/expected-tsconfig.json` |
| `type_identifier_completion.rs` | 3 `*Narrowed` (3) | golden | `native-identifier-completion/expected-*.json` |
| `type_mixed_alias_variables.rs` | 4 rows (2) | `string`; the generic-message assertion is gone with its refusal branch | `native-mixed-alias-variables/expected-*.json` |
| `type_native_string_values.rs` | 6 switch rows (2) | golden | `native-string-values/expected-switches-*.json` |
| `type_optional_joins.rs` | `narrowedArm`, `truthyArm` (2) | `Box`, `string` | `type-optional-joins-oracle.test.mjs:16-17` |
| `type_switch_flow.rs` | 13 markers (2) | `1`, eleven `never`, `"\uD800"` | `native-switch-flow/native-observations.json` |
| `type_switch_properties.rs` | the `sameDeclared: false` rows (3) | golden, or `untruncatedSummary` where the compiler's default display elides members (below); the four recovery rows keep their primary `UnresolvedSymbol` failure and its ordered causes, without the trailing flow cause | `native-switch-properties/expected-*.json` |
| `type_inference_lifecycle.rs` | the envelope; new read test | `Found` `{ failed: "chosen"; healthy: "chosen"; repeated: "chosen"; }`; `narrowed = value` `string` | `type-native-inference-lifecycle-oracle.test.mjs` |
| `type_graph_inferred_constraint.rs` | depth 1 (3); new read test | `Found` `U` with constraint `string \| 0`; `return external` `string` | `type-graph-inferred-constraint-oracle.test.mjs` |
| `type_access_anchors.rs` | `assignedRead` (3) | `string` | `type-access-anchors-oracle.test.mjs:32` |
| `type_assignment_continuation.rs` | 4 markers (3) | golden (`never`, `true`, `true`, `string`) | `native-assignment-continuation/expected-*.json` |
| `type_basic_flow.rs` | `nested-pattern-key` (2) | `number` | `type-basic-flow-oracle.test.mjs:25-28` |
| `type_flow_identity.rs` | `binaryIdentity` (2) | `{ warm: string \| number; result: string; }`, the `symbolIDPrefix: 1` control; prefix 0 is the compiler's documented flow-key collision | `type-flow-identity-oracle.test.mjs:38-45`; `references.md#compiler-identity-evidence` |
| `type_loop_cache.rs` | 4 markers (2) | `number`, `string`, `string`, `number` | `type-loop-cache-oracle.test.mjs:11-12` |
| `type_property_lookups.rs` | 17 numeric rows (2) | `number` | `type-property-lookups-oracle.test.mjs:41-42` |
| `type_qualified_access.rs` | `assigned` (3) | type `string` | `type-qualified-access-oracle.test.mjs:21` |
| `type_capture_boundaries.rs`, `type_capture_flow.rs` | captured and definite-assignment markers | `string` or `number` per the oracles | `type-capture-boundaries-oracle.test.mjs:12-13`; `type-capture-flow-oracle.test.mjs:11-15,30-32,50-54` |
| `type_reads.rs` | 10 rows (2) | per the oracle; `automatic-read` keeps its refusal (N5) | `type-native-read-admission-oracle.test.mjs` |
| `type_query.rs` | `narrowed-*`, `ordinary-pending` (2) | `number`; `automatic-*` keep their refusal (N5) | `type-native-type-query-oracle.test.mjs:46-50` |
| `type_elaboration.rs` | 4 rows (tsconfig, exact) | `undefined`, `string`, `string`; `compoundReadonly` `InvalidSemantic`/`error_type` | `native-elaboration/expected-*.json` (`errorType: true`) |
| `type_predicate_eligibility.rs` (planned N3) | `inferred`, `oneSided` (2) | `"predicate"`, `"boolean"` | `type-predicate-eligibility-oracle.test.mjs:12-15` |
| `type_before_use.rs` (planned N7) | `initialized`, `alreadyOptional`, `optionalInitialized` (tsconfig, legacy) | `number`, `number \| undefined`, `number \| undefined` | `type-before-use-oracle.test.mjs:19-20` |
| `type_class_expression_checks.rs` (planned N7) | `initialized` (strict, legacy, nocheck) | `99` | `native-class-expression-checks/expected-*.json` |
| `type_class_heritage_checks.rs` (planned N7) | `initializedOverride` (4) | `218` | `native-class-heritage-checks/expected-*.json` |

Unchanged later-family expectations, run and still passing with their
owners' refusals: `type_intrinsic_undefined.rs` `automaticRead` (N5) and
`type_property_inference.rs` (N7).

### Control added (oracle capture; test-first exempt)

`tools/type-native-switch-properties-oracle.test.mjs` also asks the hook for
each read with `noTruncation` and records `untruncatedSummary` where that
display differs from the default one. The default display elides long unions
(`{ ...; }`); the product's summary is the whole display, so the seven rows
whose default display is elided (`tenAll`, `elevenAll`, `tenDefault`,
`bracket`, `escapedName`, `constantName`, `optionalAll`, each profile) were
not exact controls for it. The capture was compared with the previous goldens
before they were replaced: in each profile exactly those seven rows gain the
field and no other value changes.

### Validation receipts

| Run | Files | Result |
| --- | --- | --- |
| `vrun-11e7dbea-a8a9-4899-bd6d-0a162eed21d2` | `tests/type_flow_parity.rs` | RED for the right reason (gate and for-in refusals), but the wrapper's output cap hid the depth test's failure; the test was changed to group mismatches by answer |
| `vrun-6bc8a079-cb75-4d1f-ab4a-3911f6873d4e` | same | RED, but `depthContinuation1999` failed a too-strict column assertion (an access read's error is at the access, not the name): setup, fixed to the line as N1 asserted |
| `vrun-ffe287c6-1770-4a6c-ad31-c87d22ff0005` | same | **RED**: 145 parity reads (the for-in refusal for `forin`, `forinOptionalChain`, `nonnullForin` in every profile; the gate for every changed type) and 33 depth reads (`depthGuards1999`, `depthFlat4000`, `depthContinuation1998` in every profile), all `flow_required` |
| `vrun-b172358a-a832-4c9c-aa6b-27080a6be8a7`, `vrun-d33e789c-c89e-4118-9558-bd67925985ff` | `constructs.rs`, `constructs_cli.rs`, one per run | **RED**: the two `flow_required` gaps |
| `vrun-54801267-5d04-4a59-b4df-988c449eba0d` | `type_presentation.rs` | **RED**: 31 passed (every JSX replacement already holds); the new narrowed-expansion test is `Partial` |
| `type_alias_conditions.rs` `vrun-243026d5-bf33-4ad1-a8e8-fe2b9619f910`<br>`type_composite_properties.rs` `vrun-5776fd8f-ad11-4274-9627-4142facf7d6f`<br>`type_equality_flow.rs` `vrun-cc87c4a8-9688-4e29-9eca-2fcf7fa1a4b5`<br>`type_expression_operators.rs` `vrun-fb02f931-0a2b-4680-b438-ed961ca72927`<br>`type_filter_origins.rs` `vrun-0753e7f0-c721-4a21-a6b5-230083623ea5`<br>`type_flow_continuation.rs` `vrun-508441a1-dcf5-49e4-a6ee-006e326d7391`<br>`type_identifier_completion.rs` `vrun-25876bd0-4328-4366-b645-77680ea67c36` | the seven condition files of group A, one per run | **RED**: the gate's refusal in each |
| `type_mixed_alias_variables.rs` `vrun-eb950124-b670-4bd1-9152-63778cd9bbdf`<br>`type_native_string_values.rs` `vrun-e2487376-f245-4ff6-82ef-66f42786e491`<br>`type_optional_joins.rs` `vrun-4fe622e1-626b-4091-9fe1-9f18547d7e96`<br>`type_switch_flow.rs` `vrun-7bfedb02-2ac2-4d13-abf4-e56816ce9d7b`<br>`type_switch_properties.rs` `vrun-a3a8f080-737f-43b1-9c27-72ab78e7c96d`<br>`type_inference_lifecycle.rs` `vrun-702c9728-d0bd-4c72-82a3-3062afc3ed0f`<br>`type_graph_inferred_constraint.rs` `vrun-096361da-c0bd-4ab1-9614-59b191a75dc8` | the seven files of group B, one per run | **RED**: the gate's refusal; switch properties also the trailing `FlowRequired` cause |
| `type_access_anchors.rs` `vrun-9e3b5309-1a76-4ffa-a5d9-47eaf09a2f6f`<br>`type_assignment_continuation.rs` `vrun-2f37e788-d2a4-4be2-924c-aceb2f8cc30f`<br>`type_basic_flow.rs` `vrun-2c207003-64b7-4ada-8871-87094eeae618`<br>`type_flow_identity.rs` `vrun-47530af7-d707-4531-9b7e-6d8116319b2d`<br>`type_loop_cache.rs` `vrun-1d6626d3-94af-4781-b20e-efc64a347c12`<br>`type_property_lookups.rs` `vrun-03e47f72-33aa-44fb-a8df-b824c03647b9`<br>`type_qualified_access.rs` `vrun-880282ec-5353-45fa-83b3-4e8cb9c131fc` | the seven assignment files, one per run | **RED**: the gate's refusal |
| `type_capture_boundaries.rs` `vrun-cac4ea1c-87eb-47cc-9330-8744b904f363`<br>`type_capture_flow.rs` `vrun-fbe070fa-a18b-4747-beb7-52e3936d3123`<br>`type_reads.rs` `vrun-13984ac5-f7bd-4568-a038-f9d053d67868`<br>`type_query.rs` `vrun-af0cf73b-89a8-4819-baaf-173a8b9fc254`<br>`type_elaboration.rs` `vrun-6a8c3638-f0d7-4c52-9694-ca394424969c` | the five files of group D, one per run | **RED**: the gate's refusal |
| `vrun-aacbd6b4-2e4b-49c7-92d5-dd99e09dba2d` | `tests/type_flow_parity.rs` | **GREEN** after the change |
| `constructs.rs` `vrun-f6093b4c-d1fa-4480-afbd-9a6b1cd659de`<br>`constructs_cli.rs` `vrun-172e6a56-d6c5-4225-9679-e5fb315c3ab0`<br>`type_presentation.rs` `vrun-ea5ec5b0-da89-42b0-acff-923b30c9e83d`<br>`type_alias_conditions.rs` `vrun-a81e514a-df2c-4c71-81c9-16f1e84f7d68`<br>`type_composite_properties.rs` `vrun-a8ac01f8-2c94-422a-bdaf-ff9b6e7d7a55`<br>`type_equality_flow.rs` `vrun-b854a2dd-b780-431b-ab7a-c9b127a82e4d`<br>`type_expression_operators.rs` `vrun-88037317-1a69-4f2c-965d-7aedb441dcbc`<br>`type_filter_origins.rs` `vrun-e21e3fd6-34ca-4f93-9020-63367a025881`<br>`type_flow_continuation.rs` `vrun-12bd5e48-3672-4cf8-b6f7-4c5f43bf53b4`<br>`type_identifier_completion.rs` `vrun-5cc31ef4-ecb7-4bb9-b1a6-7337189dd43b`<br>`type_mixed_alias_variables.rs` `vrun-24258b49-48a6-41fe-b808-ae2317cf365c`<br>`type_native_string_values.rs` `vrun-88544f8d-6b02-4942-8a15-fd830fa653ec`<br>`type_optional_joins.rs` `vrun-47cbeb9c-0db2-4794-804f-ba579a4cb611`<br>`type_switch_flow.rs` `vrun-26faee4e-e02a-4f62-95ea-7333dfac6ced`<br>`type_inference_lifecycle.rs` `vrun-a5ab1135-abbf-419d-965b-f9b33948bb65`<br>`type_graph_inferred_constraint.rs` `vrun-1691d4e4-db6b-42d7-9e24-7f087919eb30`<br>`type_access_anchors.rs` `vrun-980f31f3-ef8e-4686-91b3-3a0427da3e12`<br>`type_assignment_continuation.rs` `vrun-1230b90d-c419-4a71-8912-b9e96f9b5af7`<br>`type_basic_flow.rs` `vrun-0c1ff90f-50db-49c2-8e0a-932f03260e0a`<br>`type_flow_identity.rs` `vrun-de33eedf-2ab2-40c6-b2ac-07c1c182e850`<br>`type_loop_cache.rs` `vrun-666e67fb-5c3e-44e1-8ed5-d209a49d1f5e`<br>`type_property_lookups.rs` `vrun-98351ff8-c07f-41a2-a6a3-a61d7f3928f1`<br>`type_qualified_access.rs` `vrun-77d5687e-6a47-4934-9e34-a147e798883e`<br>`type_capture_boundaries.rs` `vrun-b10e4f22-b724-4409-aa20-a6627a80c71e`<br>`type_capture_flow.rs` `vrun-fcdf2247-030b-46f9-9d10-8caba9889b8d`<br>`type_reads.rs` `vrun-31cd100c-51e5-4363-8511-6dbf9228a96b`<br>`type_query.rs` `vrun-47ab78e9-8e76-4eb5-ae0a-dafb1ab962a5`<br>`type_elaboration.rs` `vrun-230b2506-a9ee-4ae5-bb30-97d2b5f35cc8` | every file above except switch properties, one per run | **GREEN** |
| `vrun-6afb8c5a-6cd7-4ff9-abe3-527175b726ed` | `type_switch_properties.rs` | failed: seven rows' controls were elided displays (control added below) |
| `type_predicate_eligibility.rs` `vrun-867ce8d8-72a7-480f-8095-eb886f775fbb`<br>`type_before_use.rs` `vrun-e85a6b17-93db-4990-b995-1d6aa3d787f8`<br>`type_class_expression_checks.rs` `vrun-246388aa…`, `type_class_heritage_checks.rs` `vrun-c8cf1c6a…` (full identifiers not retained: their saved outputs were overwritten by the later green runs, and these prefixes do not read back)<br>`type_intrinsic_undefined.rs` `vrun-640358df-e5a2-4deb-b796-091b3c94e6ae`<br>`type_property_inference.rs` `vrun-c1fcb5d1-624b-4829-92cf-e2dc3b8dc00f` | the six later-family files, unchanged, on the new code | four fail because their reads are now exact (their refusal assertions no longer hold); `type_intrinsic_undefined.rs` and `type_property_inference.rs` pass with their owners' refusals. The two unrecoverable runs are superseded by the fully identified red and green runs of the next two rows |
| `type_predicate_eligibility.rs` `vrun-e7607d69-f8ee-492c-8ef1-0681adf289b9`<br>`type_before_use.rs` `vrun-22618f2f-fb5c-4e7f-9ba5-6df4e3e6c7e1`<br>`type_class_expression_checks.rs` `vrun-6373aa26-c8a7-428a-a882-80696a849857`<br>`type_class_heritage_checks.rs` `vrun-0ac505b5-89aa-484d-b36f-2c623f63fb6d` | the four migrated later-family files, one per run, on the pre-N2 production code (temporarily restored; the N2 files were restored afterwards and compared byte for byte) | **RED**: the gate's refusal in each |
| `type_predicate_eligibility.rs` `vrun-9f8aa006-7700-49a9-a5c0-03c0b2529fd2`<br>`type_before_use.rs` `vrun-e9ec15b9-9247-4b19-b5c9-3403739e6d4a`<br>`type_class_expression_checks.rs` `vrun-a298367d-f6e0-42a5-97c6-1ea1ad1144ec`<br>`type_class_heritage_checks.rs` `vrun-792431f3-efce-46a2-9487-87ec3bdbb902` | the same four on the N2 code | **GREEN** |
| `vrun-b03a0c27-2b0f-4518-8541-5af7c7901034` | switch-properties oracle | capture: 3 tests fail only on the golden comparison (the new field); goldens replaced from it |
| `vrun-de0dfb9d-129e-4d37-849b-18a3d2cb0e08` | switch-properties oracle | **verification: 3/3 passed, 0 skipped** |
| `vrun-a3bec31a-dd5d-4660-94d4-d133da2d73a3` | `type_switch_properties.rs` | **GREEN** |
| `vrun-687d64ae-424d-430d-a9bd-b60fdd23390a` | lint | passed |
| `vrun-245aa98f-7e6d-45a3-93be-a6877c7fba2d` | the N2 batch: 38 files (every migrated file, `type_intrinsic_undefined`, `type_property_inference`, `type_flow_limits`, `type_try_flow`) | **passed, 0 skipped** |
| `vrun-02cd7602-6826-4e87-b96b-2ae57e852616` | the full Rust suite (`--scope full`) | **passed**; the three platform skips for file names that are not UTF-8, as in `docs/validation.md` |
| `vrun-13db0c32-6c29-402e-9e2f-ced78b8602d6`, `vrun-2a9d1115-dd0a-4e5d-83f3-30459ed770b8` | format | rustfmt layout in two test files, then passed |
| `vrun-385d1adb-eb31-4254-81c5-ea8f991cc580`, `vrun-8b88a53b-cfc4-4ade-b3b8-a6a5915d00b3` | `type_flow_parity.rs`, `type_presentation.rs`, one per run | passed on their final (reformatted) bytes |
| `vrun-8e69a0c4-5d15-4962-8596-333d708347da` | `type_flow_parity.rs` with the added `cases/definite.ts` test, on the pre-N2 production code (temporarily restored, then the twelve N2 files restored and compared byte for byte) | **RED**: 61 definite-assignment and option reads, every one the gate's refusal (for example `letUncaptured`, `letCapturedPast`, `catchTruthy`, `catchTypeof`, and under `unchecked` the four guarded element reads) |
| `vrun-23317b61-a985-4bbd-98e2-d51184a1a83c` | the same file on the N2 code | **GREEN** |
| `vrun-870d6ea7-eba7-4417-9359-4807becb2c5b`, `vrun-8fb44092-c9fd-46b1-bece-07f6b93e41ba` | format, lint, after the added test | passed |

Ordering: the full suite (`vrun-02cd7602-6826-4e87-b96b-2ae57e852616`) ran
before the format check reported layout diffs in `type_flow_parity.rs` and
`type_presentation.rs`. Those edits were layout only and both files were
rerun on their final bytes. The test added after review changed only
`type_flow_parity.rs`, which has its own red and green runs above; no
production file changed after the full suite.

No `cargo` command ran outside `cctl validate`. The flow-families oracle was
not rerun: no fixture or oracle byte of it changed.

### What this proves and what remains

Through `Project::type_of`, `Project::constructs`, the CLI and the type
expansion, in every profile the controls cover: every read whose answer the
gate alone withheld is now the compiler's answer, including every N0
definite-assignment and option-only read (`cases/definite.ts`) in all eleven
profiles; `for … in` refinement
answers the non-null antecedent (`{ a: 1; }`, the optional-chain receiver) and
`never` under a `!` parent after `=== undefined`, and the declared types
without `strictNullChecks`; the 1,999/2,000/2,001 recursion boundary holds on
a narrowing chain, so the product's narrowed answer at 1,999 and its depth
error at 2,000 are both observable; both 4,000-assignment chains stay shallow;
the expando continuation is still one recursive level
(`depthContinuation1998` `string`, `depthContinuation1999` the depth error).
The gate's regular-literal and literal-base proofs needed no replacement: the
compound and `checkIdentifier` literal-base demands are still made, and their
results are returned as computed.

Remaining explicit refusals, by owning task (unchanged from N1 except N2's
rows, which are gone):

| Task | Producers | Test rows that still assert them |
| --- | --- | --- |
| N3 | `ReadWork::Assertion` with a typed predicate; `narrow_call_condition_completion` with an `is`/`this is` predicate | `type_alias_conditions.rs` `crossPredicateCall` (tsconfig, loose) |
| N4 | `narrow_condition_completion` on `instanceof`/`in` (also through `switch (true)` and inlined aliases) | none outside the N0 goldens |
| N5 | `check_identifier_completion` automatic tail; the `Node::Assignment` auto branch; `Node::ArrayMutation` on a matching auto receiver; `flow_branch_union_completion` auto sentinels; `finalize_evolving_array_type` (end of read, condition, assertion, branch union, and now the `for … in` continuation); `convertAutoToAny` in `Node::Unreachable`; `getReferenceRoot` | `type_reads.rs` `automatic-read`, `type_query.rs` `automatic-type`/`automatic-value` (tsconfig), `type_intrinsic_undefined.rs` `automaticRead` |
| N6 | `Node::Pending` (`reads.rs`, `reads/reachability.rs`) | none |
| N7 | `access.rs` property used before assignment; `variables.rs` constructor/static-block property inference | `type_property_inference.rs` |

Constraints learned here for the next tasks:

- The migration table's family assignment is a prediction; only the red run
  decides. Three consumer operations the design lists with "F change: none"
  (`getTypePredicateFromBody`, `isPropertyInitializedInStaticBlocks`,
  `isPropertyInitializedInConstructor`) became exact with the gate's removal,
  so `type_predicate_eligibility.rs` (planned N3) and `type_before_use.rs`,
  `type_class_expression_checks.rs`, `type_class_heritage_checks.rs` (planned
  N7) moved to N2. Inferring a body predicate does not need
  `narrowTypeByTypePredicate`; narrowing *by* one does (N3).
- A golden `summary` is the compiler's default display, which elides long
  unions; the product's summary is the whole display. A migrated read whose
  answer is long needs a `noTruncation` control (`untruncatedSummary`), as
  added here for switch properties. N3–N7 should check their long answers the
  same way.
- The definite-assignment variants (`never-initialized`,
  `compound-not-definite`, `nested-compound`, the parenthesized non-null read)
  now give the same type as their definitely-assigned controls; the compiler
  separates them only by diagnostic TS2454, which no product answer reports.
  Their tests now pin the shared answer for every variant; they no longer
  observe which initialization question ran.
- The presentation tests' partial child is a JSX dependency; any later change
  to the JSX refusal (`source.rs` expression acquisition) moves their
  locations and messages.

Next workflow (N3, predicate narrowing) is ready: it depends only on N2, its
red rows are the N0 predicate goldens and `crossPredicateCall`, and its
remaining batch files pass on the N2 code. Nothing in N2 changed the predicate
refusals it replaces.

## N3: predicate narrowing

Taken 2026-10-25 (run `run-ae003f09`, task N3) on top of the uncommitted
N0–N2 work. Declared `is`/`this is` predicates in conditions and typed
`asserts … is` calls narrow through one owner of `narrowTypeByTypePredicate`,
`getNarrowedType` and `getNarrowedTypeWorker`; both N3 refusals are deleted.
No flag, output field, failure reason or CLI text changed (`flow_required`
stays in the vocabulary until N9), so no agent distribution surface changed.
Nothing is committed. The review's coverage advice was finished by a
follow-up (run `run-c9e76cc7`, "Review follow-up" below) that added three
golden rows and renamed one marker; it changed no production code.

### Production changes

| Compiler operation (`flow.go` unless named) | Native owner | Change |
| --- | --- | --- |
| `narrowTypeByTypePredicate` 316-336 | new `reads/predicate_narrowing.rs` `narrow_type_by_type_predicate_completion` | Ported in order: a predicate without a type leaves the type; the `any` exception for the global `Object`/`Function` identities (`is_global_object_or_function_completion`, the `globals.rs` identity owner); `getTypePredicateArgument`; a matching argument (`matches_reference_completion`) → `getNarrowedType(checkDerived=false)`; otherwise, under `strictNullChecks`, an optional chain containing the reference (`optional_chain_contains_completion`) whose predicate type lacks `EQUndefined` facts (true) or is all `IsNullableType` (false, `everyType`) → `getAdjustedTypeWithFacts(NEUndefinedOrNull)`; then `getDiscriminantPropertyAccess` (`discriminant_property_access_completion`) → `narrowTypeByDiscriminant` (`narrow_discriminant_completion`) with `getNarrowedType` as its callback. The call site's own file is used, so an inlined alias condition in another file (`crossPredicateCall`) reads its own syntax. |
| `getNarrowedType` 833-844 | `narrowed_type_completion`; `ReadCache.narrowed_types` (`NarrowedTypes`) | Only a union input is cached, keyed by `(type, candidate, assumeTrue, checkDerived)`, request-local. As `assignment_reduced_type_completion` does, a hit returns the stored `NativeCompletion` (its recovery evidence replays), only a completed worker result is published (a recovered one included), and an interruption installs nothing. |
| `getNarrowedTypeWorker` 846-949 | `narrowed_type_worker_completion`, `narrowed_candidate_completion`, `directly_related_completion` | False: the candidate itself → `never`; `checkDerived` → `filterType(!isTypeDerivedFrom)`; otherwise `unknown` → `unknownUnionType`, the true narrowing (a cached `getNarrowedType`), `filterType(!isTypeSubsetOf)`, `recombineUnknownType`. True: `any`/`unknown` and the candidate itself → candidate; `getKeyPropertyName` for unions; `mapType(candidate)`: the key-property constituent (`getTypeOfPropertyOfType` + `getConstituentTypeForKeyType`) or the whole type, then directly related constituents (derived either way for `checkDerived`; strict subtype then subtype, each both ways, otherwise), else generic (`maybeTypeOfKind(Instantiable)`) constituents intersected with the candidate when unconstrained or related by constraint (`isTypeDerivedFrom` / subtype); last, subtype of the candidate, assignability both ways, then the intersection. Existing owners only: `discriminants.rs`, `unions.rs`, `relations.rs`, `structure.rs`, `intersections.rs`, `constraints.rs`, `enums.rs`, `model.rs`. The `checkDerived` branches are implemented but no N3 read reaches them; their runtime proof is N4's. |
| `getTypePredicateArgument` 2421-2434 | `source/effects.rs` `type_predicate_argument` (the existing argument owner) | The `this` branch is added: the receiver, without parentheses, of a parenthesized property or element access callee; any other callee has none. The parameter branch is the existing `call_argument`. |
| `getTypeAtFlowCall` 293-309 | `reads.rs` `ReadWork::Assertion` | A predicate with a type calls `narrowTypeByTypePredicate(assumeTrue=true)` in place of the refusal; the plain-assertion and `never` branches are unchanged. |
| `narrowTypeByCallExpression` 444-457 | `reads.rs` `narrow_call_condition_completion` | An `is`/`this is` predicate calls `narrowTypeByTypePredicate(assumeTrue)` in place of the refusal; `hasMatchingArgument` still precedes `getEffectsSignature`, and an optional call's false branch still acquires no predicate. |
| `IsNullableType` (`checker.go`) | new `facts.rs` `is_nullable_type_completion` | One owner for the facts question; `checkNonNullTypeWithReporter` and `getNonNullableTypeIfNeeded` (`structure.rs`), which asked it inline, and the predicate's `everyType(…, IsNullableType)` route through it. Same computation. |

Searches: neither refusal message ("native call type-predicate relation
admission is pending", "native assertion type-predicate relation admission
is pending") remains in `src/`. The new and changed production code adds no
`.ok()`, `unwrap_or*`, wildcard arm, lossy conversion, `unwrap` or `expect`.
The remaining `flow_required` producers are N4's (`reads.rs`
`narrow_condition_completion` on `instanceof`/`in`), N5's (`checkIdentifier`
automatic tail, the automatic assignment, the evolving-array mutation, branch
union and finalization), N6's (`Node::Pending` in `reads.rs` and
`reads/reachability.rs`) and N7's (`access.rs` used-before-assignment,
`variables.rs` property inference).

### Tests

Every expectation is a committed compiler control; none was taken from
product output.

| File | Rows (profiles) | Final outcome | Control |
| --- | --- | --- | --- |
| `type_flow_predicates.rs` (new), declared and assertion predicates | all 34 `cases/predicates.ts` reads (11; 32 at the review, two appended by the follow-up) | 32 rows `Found`, expression, golden summary (`untruncatedSummary` for `predicateKeyPropertyFalse`), no issues: positive and negative calls, methods, `this is` and `asserts this`, non-matching arguments, optional-chain and optional-call branches (`predicateOptionalChainFalse` `{ inner: A; }` in `loose` and `nullable`), discriminant arguments, `any` with `Object`/`Function`/a class, `unknown`, `T & A`, the key-property cases, plain assertions and `never`; the follow-up's `predicateUnknownReferenceFalse` (`unknown`) and `predicateRepeated` (`A`). `assertsAnyObject` (TypeScript `any`): N4's `instanceof` refusal at the read. `predicateKeyPropertyUnknownKey` (TypeScript `never`): `Found` with the compiler's unreduced display (`unreducedSummary`), see findings | `flow-families/expected-*.json` |
| same, inferred predicates | all 11 `cases/inferred.ts` reads (11) | `Found` golden summaries: `filter`/`find` results, inferred call predicates both ways, boolean alias, one-sided, `{}`, unconstrained and constrained `T` (the declared types without `strictNullChecks`) | same |
| same, unrelated guards | `unrelatedPredicate`, `unrelatedAssertion`, `unrelatedPlainAssertion` (11) | declared `string \| number`; the four `instanceof`/`in` rows are N4's | same |
| same, recovery | `recoveryPredicateCallee`, `recoveryPredicateType`, `recoveryAssertCallee`, `recoveryAssertType`, `recoveryInferred`, and the follow-up's `recoveryPredicateTypeRepeated` (11) | `InvalidSemantic`/`UnresolvedSymbol` at the unresolved name (`MissingCheck` twice, `MissingPredicateType` twice, `MissingAssert`, `MissingAssertedType`), no omitted cause, every cause `UnresolvedSymbol` there or `ErrorType` at an acquired `/*$name*/` dependency. The goldens have `errorAcquisitions` 1–4 and TS2304 in every profile; `acquired` is empty for the predicate-type, assert-type and assert-callee rows, which is why the test keys on `errorAcquisitions`. The N4 (3), N5 (2) and N7 (1) rows are their tasks' | same |
| same, consumers | `receiverViaPredicate` `Circle`, `drawViaPredicate` `() => void`, `receiverBuilderPredicate` `Builder` (11) | `Found`; the `instanceof` rows are N4's, the others N8's | same |
| `type_alias_conditions.rs` | `crossPredicateCall` (tsconfig, loose; both expand modes) | `number` through the generic golden branch; its refusal branch is deleted | `native-alias-conditions/expected-*.json` |

Each case file's golden rows must equal its test table exactly, in source
order, so a row cannot be dropped silently; a row of another family is listed
with its task and not queried.

### Fixture and oracle additions (oracle capture; test-first exempt)

- `tools/type-flow-families-oracle.test.mjs` records, for a row whose default
  display contains `...`, the compiler's `noTruncation` display as
  `untruncatedSummary` (only `predicateKeyPropertyFalse`, every profile:
  the nine other `{ kind: "kN"; vN: number; }` members), and, for the rows of
  its `UNREDUCED` list, the display without `getReducedType` as
  `unreducedSummary` (only `predicateKeyPropertyUnknownKey`:
  `Keyed & { kind: "zz"; extra: string; }`), asserting that it differs. The
  values were first read by throwaway probes
  (`.cc/temp/n3/untruncated-probe.mjs`, `.cc/temp/n3/unreduced-probe.mjs`);
  the goldens differ from N0's only by the two fields.
- The compiler hook (`fixtures/types/compiler-hook/oracle-test.go`,
  `tools/type-oracle.mjs`) accepts `noTypeReduction`, adding
  `TypeFormatFlagsNoTypeReduction` to `TypeToString`'s flags; without either
  option the summary is `TypeToString`'s as before.
- `fixtures/types/native-algebra/cases.ts` and its oracle gain seven pinned
  display rows (both profiles): `intersectionConflict` and
  `intersectionProductConflict` `never`, `intersectionProductPartial`
  `{ kind: "c"; d: string; } & { kind: "c"; c: boolean; }`,
  `intersectionConflictElement` `never[]`, `intersectionConflictMember`
  `string`, `intersectionConflictProperty` `{ value: never; }`, and the
  control `intersectionOptionalConflict`, which does not reduce. No product
  test consumes them yet; they are the presentation finding's counterexamples
  (throwaway probe `.cc/temp/n3/reduce-probe.mjs`).

### Findings

1. **The product's summaries omit `typeToTypeNode`'s `getReducedType`**
   (`nodebuilderimpl.go` 3198: every type node is reduced unless
   `NoTypeReduction` is set, which `TypeToString` does not set). This is a
   type-presentation defect, not a flow rule: a plain
   `declare const c: { kind: "a"; a: number } & { kind: "b"; b: string }`
   displays `{ kind: "a"; a: number; } & { kind: "b"; b: string; }` where
   TypeScript displays `never`. N3 exposed it through
   `predicateKeyPropertyUnknownKey`, whose worker reaches the last-resort
   intersection of `Keyed` with the unknown key's object, a ten-constituent
   union of never-reduced intersections whose origin the product prints. A
   fix at the presentation owner (reducing at the root, at each child type
   node with its precedence, at a substitution's base and at graph labels,
   but not at a union's display origin) made the native-algebra
   reproduction pass (`vrun-bb392c3b-b686-43af-9469-d3b635151bd1` RED,
   `vrun-a1d12179-acdf-4d6f-877e-994ed545ecc0`), but also failed two
   pinned `type_intersections.rs` tests, first at
   `intersectionConstrainedNarrow` (`U & "ready"`) and
   `intersectionLiteralEmptyString` (`{} & string`), now
   `InvalidSemantic`/`ErrorType`: under `noLib`, reducing an intersection
   with a primitive enumerates the recovered global `String` apparent type,
   which the product reports as consumed recovery. By the pinned source,
   TypeScript makes the same acquisition (`getPropertiesOfUnionOrIntersectionType`
   → `getPropertiesOfType` → `getReducedApparentType`) and still displays the
   type. Whether display acquisitions follow the recovery policy is a
   presentation decision outside F, so the fix was withdrawn
   (`presentation.rs` and `type_intersections.rs` restored byte for byte,
   `reduced_type`'s visibility restored), and N3's row asserts the pinned
   unreduced display instead. **Owner: type presentation
   (`presentation.rs` `summary`/`summary_at`).** Counterexamples: the
   native-algebra rows above and `predicateKeyPropertyUnknownKey` in every
   profile.
2. The migration table's assignment held: `crossPredicateCall` was the only
   pre-existing N3 expectation; `type_predicate_eligibility.rs` stayed
   exact. The predicate case files were not all N3's: `assertsAnyObject`
   narrows by `instanceof` (N4); `unrelated.ts`, `recovery.ts` and
   `consumers.ts` mix N3 rows with N4, N5, N7 and N8 rows.
3. Reads that were already exact before the change, now regression controls:
   `predicateNonMatching`, `predicateDiscriminant`,
   `predicateOptionalCallFalse` and `unrelatedPredicate` (no matching
   argument or no predicate, so the refusal was never reached), `assertsPlain`,
   `assertsPlainAnd`, `neverReturn`, `unrelatedPlainAssertion`,
   `inferredFilter`, `inferredFilterDefined`, `inferredFind`,
   `inferredOneSided`, and in `loose`/`nullable` the `inferredEmptyObject`,
   `inferredUnconstrained` and `inferredConstrained` reads (no inferred
   predicate without `strictNullChecks`); `recoveryPredicateCallee`,
   `recoveryAssertCallee` and `recoveryInferred` (no effects signature for an
   error-typed callee). `assertsNonMatching` and `unrelatedAssertion`
   were refused although their argument is another reference: the assertion
   branch refused before reading its argument.
4. Before the change, `recoveryPredicateType` and `recoveryAssertType`
   failed with the right primary cause but a trailing `FlowRequired` cause;
   they now carry only their recovery.

### Validation receipts

| Run | Files | Result |
| --- | --- | --- |
| `vrun-b160749b-6739-47e9-9f43-167997f58a84` | flow-families oracle, with `untruncatedSummary` | **44/44 passed, 0 skipped** |
| `vrun-2608cb5a-f466-4d59-992a-f7c3df3adda6` | `type_flow_predicates.rs` | RED for the right reason in four tests; the recovery test stopped on a setup assertion (a golden check applied to another family's row) |
| `vrun-6a3dd330-a30c-4027-8935-88fe97f1487f` | same | RED; two setup errors in the recovery expectations (`MissingAssert` matched as a prefix of `MissingAssertedType`; the `ErrorType` cause at an acquired dependency was not allowed) |
| `vrun-3a2c6c75-f9ea-46ce-8bbd-02b27c0a6042` | same | **RED**: 275 predicate reads (25 markers × 11), 71 inferred, 33 consumer and 11 unrelated reads refused with `native call/assertion type-predicate relation admission is pending`; `recoveryPredicateType` and `recoveryAssertType` with a trailing `FlowRequired` cause (22) |
| `vrun-0490c6ef-8554-4b53-ac9a-74a450d114e1` | `type_alias_conditions.rs` | **RED**: `crossPredicateCall` refused |
| `vrun-1a6ed36f-7794-4e3b-a85f-e0c411cc4e3e` | `type_flow_predicates.rs` | 4/5: every row exact except `predicateKeyPropertyUnknownKey` (finding 1) |
| `vrun-e2df5d36-7d08-4f91-b382-24f6a7b88748` | native-algebra oracle with the seven display rows | **8/8 passed, 0 skipped** |
| `vrun-bb392c3b-b686-43af-9469-d3b635151bd1`, `vrun-a1d12179-acdf-4d6f-877e-994ed545ecc0` | `type_intersections.rs` with a reproduction test | RED, then the withdrawn presentation fix (finding 1); the test and the fix were removed |
| `vrun-f28bb02e-36d5-4ca7-82b5-47648bd744d9` | switch-properties oracle after the hook change | 3/3 passed, 0 skipped (`noTruncation` displays unchanged) |
| `vrun-6fd4f2d8-325d-43b7-a861-ca0e502e368f`, `vrun-b21a6fe9-366d-4008-9a14-7b8f7a5b1222` | `type_flow_predicates.rs` | **GREEN**, then GREEN after the refactor (the `Object`/`Function` identity helper) |
| `vrun-3e30958c-fa55-47d5-be7b-8ca76ac25af3` | `type_alias_conditions.rs` | **GREEN** |
| `vrun-c653d257-268c-4605-a803-b822a14d79cc` | lint | passed |
| `vrun-ba4465b7-26ad-4924-bbf1-20f03c60b56f` | the N3 batch: `type_flow_predicates.rs type_predicate_eligibility.rs type_alias_conditions.rs type_reads.rs` | **passed** |
| `vrun-f5161d5e-0c05-4efa-9561-53fd1934f919` | targeted regressions, 22 files: predicate declarations and signatures (`type_signatures`, `type_predicate_source_checks`, `type_structured_signatures`), calls and effects (`type_calls`, `type_call_cycles`, `type_assertion_call_tail`, `type_try_flow`, `type_flow_continuation`), inferred `filter` (`type_filter_origins`), parity (`hasOwnProperty`, `for … in`), the `IsNullableType` routing (`type_non_null_assertions`, `type_nullable`, `type_optional_calls`, `type_optional_reads`, `type_access`, `type_elaboration`), the appended fixture (`type_intersections`, `type_tuples`), key-property and discriminant users (`type_switch_properties`, `type_equality_flow`), construction consumers (`constructs`, `constructs_cli`) | **passed** |
| `vrun-4e28d5ac-fd7c-4399-8415-9a84eb67452c` | `tools/type-oracle.test.mjs`, `tools/type-oracle-review.test.mjs` after the hook change | 36/36 passed, 0 skipped |
| `vrun-aa7157a7-a153-478e-bc09-56690bdafe70` | flow-families oracle, with `unreducedSummary` (and the hook's `noTypeReduction`) | **44/44 passed, 0 skipped**: every golden, both added fields included, equals a fresh compiler answer in all eleven profiles |

After review, `vrun-48e97cec-a4eb-4c96-8931-394c30142854` (format) reported
rustfmt layout in `reads.rs`, `source/effects.rs`, `reads/predicate_narrowing.rs`
and `tests/type_flow_predicates.rs`; the reported layout was applied and
nothing else changed. On the bytes before the review follow-up (which changed
only the fixture, goldens, test table and documents; its own receipts are
below): format
`vrun-3bca3395-c6ad-4f01-b405-ca59824f7358` passed, lint
`vrun-121fd77f-cdb8-4b09-9d1c-6c47ff7df072` passed, and
`vrun-2ad07bee-6134-41e6-bf4a-b2d058468a29` (the N3 batch plus
`type_flow_parity.rs`, `type_assertion_call_tail.rs`, `type_try_flow.rs`)
passed.

No `cargo` command ran outside `cctl validate`. The full Rust suite was not
rerun: the production changes are the new owner, its two call sites, one
new syntax branch and a behavior-identical routing of `IsNullableType`, and
the batches above cover their consumers; N2's full run
(`vrun-02cd7602-6826-4e87-b96b-2ae57e852616`) stands for everything else.
The green and batch runs of
`type_flow_predicates.rs` read the `unreducedSummary` goldens before the last
oracle run verified them; no Rust input changed afterwards until the review
follow-up. The second oracle
run supersedes the first for the hook change, which the first run partly
picked up mid-run (the hook source is read per request; the new option is
off by default, so its sessions were unaffected).

### Review follow-up: three rows and a rename (oracle capture; test-first exempt)

Taken 2026-10-25 (run `run-c9e76cc7`), after N3's run `run-ae003f09` was
accepted with a failing tree. N3's reviewer (Fable, round 2) passed the
production change and gave five advisories. Work on the first one stopped
halfway: the three rows below were appended to the fixtures and to the test
table, but their capture (`vrun-b6fc956a-d30d-401a-9a60-fb9b8c4ff7b6`) was
cancelled when that session ended. The goldens lacked the rows, so
`type_flow_predicates.rs` failed its row-list check, and the oracle failed
its golden comparison. The owner chose to finish the coverage rather than
remove it. No production code changed. The rows pin behavior N3 already had:
the reviewer's probes had compared it with the pinned `tsc`. So there is no
behavioral RED, and the stale-golden failures were setup mismatches.

| Row | What it exercises | TypeScript 7.0.2, every profile |
| --- | --- | --- |
| `predicateUnknownReferenceFalse` (`cases/predicates.ts`) | `!isString(value)` on `value: unknown`: the worker's false branch substitutes `unknownUnionType`, narrows it true, filters and calls `recombineUnknownType` | `unknown`; the flow return is `sameDeclared` and `sameInitial`; depth 1; no diagnostic |
| `predicateRepeated` (same) | `isA(value) \|\| isA(value)` on `A \| B`: the within-request cache hit ("What this proves") | `A`; depth 3; no diagnostic |
| `recoveryPredicateTypeRepeated` (`cases/recovery.ts`) | the same `\|\|` form with the unresolved `MissingPredicateType` as candidate. Narrowing `A \| B` by the error type returns the declared union itself, so `getTypeAtFlowBranchLabel`'s declared-type early return ends the label after the left operand: no second narrowing and no cache hit (follow-up review below) | `A \| B` with TS2304; `errorAcquisitions` 1, `acquired` empty, no demand failure; the single `recoveryPredicateType`'s facts, with depth 2 (the label and the left condition) for its 1, where `predicateRepeated` records 3 because it also visits the right operand's antecedent |

**Rename.** `predicateUnknownFalse` is now `predicateUnionFalse`
(`cases/predicates.ts` 34-35, function and marker). The row narrows
`string | number` by `!isString`, not `unknown`; its answer stays `number`
in every profile. Every capture and receipt taken before this follow-up uses
the old name and is left as recorded. That covers the N0–N3 goldens and
their oracle runs through `vrun-aa7157a7-a153-478e-bc09-56690bdafe70`, the
RED output of `vrun-3a2c6c75-f9ea-46ce-8bbd-02b27c0a6042`, and the
throwaway outputs under `.cc/temp/n0`, `.cc/temp/n1` and `.cc/temp/n3`.
The N0 coverage table names the current marker.

**Golden delta.** Before the capture, the eleven main goldens and the 33
sub-project goldens were copied to `.cc/temp/n3-followup/goldens-before/`.
A throwaway script (`.cc/temp/n3-followup/golden-delta.py`, output
`delta-capture.txt`) compared them with the capture's actual answers. Each
main profile differs by exactly these three things:

- Inputs: only `cases/predicates.ts` (`7b9eaf19…` → `a2b49150…`) and
  `cases/recovery.ts` (`14490371…` → `fc11ca59…`). The old hashes predate
  the earlier session's appends as well as the rename, and each new hash
  equals the file on disk.
- Reads: 246 → 249. The three rows come last among their file's rows, so no
  other row moved.
- The renamed row: `name`, and `at.column` 60 → 58 (the marker is two
  characters shorter). Every other field is equal.

Everything else is equal: the header (compiler `7.0.2`, source `2bd066d…`,
effective options); every other read's answer and recovery evidence (`flow`,
`flowDepth`, `acquired`, `errorAcquisitions`, `codes`, `demandFailures`,
`untruncatedSummary`, `unreducedSummary`); the `drawCircle` member results;
and the `ConsumerOptions` constructions. The `no-record/`, `jsx/` and `depth/`
documents equal their goldens, which were not touched. The eleven main
captures were then copied unchanged into `expected-<profile>.json`.

Receipts on the follow-up's bytes. Only a test-table comment changed after them, and "Review of the follow-up" below lists its reruns:

| Run | Files | Result |
| --- | --- | --- |
| `vrun-b6fc956a-d30d-401a-9a60-fb9b8c4ff7b6` | flow-families oracle capture (previous session) | cancelled; not proof |
| `vrun-2adbd26a-f32f-468d-86d6-621a0c379dd8` | flow-families oracle, capture | 33/44 passed, 0 skipped, 0 cancelled. The eleven main tests failed only at their final `main <profile> golden` comparison; every floor before it held, including the recovery rows' acquisition and TS2304 agreement. Every sub-project and depth test passed. The fixture and oracle-tool hashes were the same at the start and the end |
| `vrun-2a960355-139d-46ba-a684-b132d5cbcc8c` | flow-families oracle, verification on the frozen goldens | **44/44 passed, 0 skipped**: every golden equals a fresh compiler answer in all eleven profiles, and each main actual answer is byte-identical to its golden. The inputs were unchanged throughout |
| `vrun-421557ee-08a6-4d1f-abf0-1852e73961b0` | `type_flow_predicates.rs` on the frozen goldens | **passed** |
| `vrun-b3d4b934-03c4-42f4-9598-c75f49aa98b4` | the N3 batch: `type_flow_predicates.rs type_predicate_eligibility.rs type_alias_conditions.rs type_reads.rs` | **passed** |
| `vrun-2cbaba25-83eb-4153-a778-c537c2a9c3a1` | format | passed |
| `vrun-4734cd8f-60f3-4148-8e85-8fef30043aea` | lint | passed |

The two Rust runs read the frozen goldens while the verification oracle was
running, and nothing they read changed afterwards. The full Rust suite was
not repeated, because this follow-up changed only fixtures, goldens, the test
table and documents. N2's full run and N3's targeted receipts above stand for
the production code.

Dispositions of the round-2 advisories:

1. *Unknown false branch and within-request cache hit:* addressed by
   `predicateUnknownReferenceFalse` and `predicateRepeated`. This replaces
   the "started, not finished" deferral recorded when N3 was accepted. The
   advisory's recovered hit is not pinned: `recoveryPredicateTypeRepeated`
   never reaches the cache (follow-up review below), so that part is
   deferred to the next fixture refresh.
2. *`predicateUnknownFalse` is misnamed:* addressed by the rename. N3 had
   deferred it to a later refresh that also updated the citations, and this
   refresh needed an oracle rerun anyway.
3. *The presentation owner decides on `getReducedType` before N9:* still
   addressed by N9's dependency in the plan. The owner will schedule a
   separate, bounded presentation follow-up before N9. Nothing here changed
   it: `predicateKeyPropertyUnknownKey` still asserts the compiler's
   `noTypeReduction` display and remains a known display-time reduction
   defect (finding 1).
4. *Probing technique:* addressed at N3 by the memory note
   `a-throwaway-narrowed-type-probe-pairs-tsc-s-ts2322-message-for`; no
   change.
5. *Verification summary:* requested no change. Its receipt list predates
   this follow-up, which the receipts above supplement.

### Review of the follow-up

The follow-up's review (round 1) found one blocking error: the evidence, the
test table and the fixture claimed that `recoveryPredicateTypeRepeated`
reaches a cache hit, and it never does. The finding holds against the
pinned source (`getTypeAtFlowBranchLabel`, `flow.go` 1244-1250), the
product's `ReadWork::Branch` and the goldens (`flowDepth` 2 against
`predicateRepeated`'s 3; `sameDeclared` true). The coverage table, the
follow-up's row table, the cache paragraph in "What this proves", the first
disposition above and the test-table comment in `type_flow_predicates.rs`
now say what the row pins. No golden, fixture input or assertion changed.

Left as recorded until the next flow-families fixture refresh, because
editing a case file changes its recorded input hash and needs a full
recapture:

- The `cases/recovery.ts` comment on `recoveryPredicateTypeRepeated` (lines
  65-66) says "the same predicate narrowing twice in one request". The
  narrowing runs once.
- The `cases/predicates.ts` comment on `predicateRepeated` (lines 175-176)
  places the hit in the right operand's narrowing. The hit is in the left
  call's false-condition worker, reached as the right operand's antecedent.
  The right operand itself narrows the non-union `B`, which is not cached.
- A row that pins a recovered cache hit (the forms named in "What this
  proves").

Optional advice from the same review: a row that claims a schedule
property, such as a cache hit or an evaluation order, cites a golden fact
that distinguishes it, as `flowDepth` 3 against 2 does here, rather than the
final type alone. Later F rows follow it. The rest of the review confirmed
the provenance, the golden delta, the receipts, the rename and the N4 and
presentation boundaries without change.

Receipts after the test-comment edit (the only Rust byte change):

| Run | Files | Result |
| --- | --- | --- |
| `vrun-a8b8a26c-50ee-4a34-b766-8920d45233a1` | `type_flow_predicates.rs` | **passed** |
| `vrun-a06c0cdd-48e4-436b-b446-cfeb108dddfc` | the N3 batch: `type_flow_predicates.rs type_predicate_eligibility.rs type_alias_conditions.rs type_reads.rs` | **passed** |
| `vrun-c0cf946e-f373-4f3e-ab91-e2602de6aa93` | format | passed |
| `vrun-43926b5f-f5c5-4612-abca-32f500c8d4eb` | lint | passed |

The fixture tree, the goldens and the oracle tools are byte-identical to
the bytes verified by `vrun-2a960355-139d-46ba-a684-b132d5cbcc8c`, so that
oracle receipt still holds.

### What this proves and what remains

Through `Project::type_of`, in all eleven profiles: declared `is` and
`this is` predicates narrow both branches, including methods, the `any`
exceptions, `unknown`, generics (`T & A`), optional chains under and without
`strictNullChecks`, optional calls' false branches, discriminant arguments
and the ten-constituent key-property map (its true, false and unknown-key
results); typed assertions narrow, including `asserts this is`; inferred
predicates narrow calls and `filter`/`find` results; calls about another
reference leave the read unchanged; plain assertions and `never` returns
are unchanged; recovery values consumed by a predicate's callee or type stay
located failures without a refusal in their causes; a cross-file alias
condition calling a predicate narrows. The `getNarrowedType` cache is
exercised by the union inputs, and since the review follow-up a `Project`
test reaches a hit within one request. In `predicateRepeated`
(`isA(value) || isA(value)` on `A | B`) the `then` label's antecedents are
the left operand's true condition and then the right operand's
(`bindLogicalLikeExpression` and `addAntecedent`, which appends, in the
pinned `binder.go`). The left one stores `getNarrowedType(A | B, A, true,
false)`. The right one's antecedent is the left call's false condition,
whose worker asks that same key for its true narrowing (`flow.go` 859), so
the lookup hits. The golden's `flowDepth` 3 shows that second antecedent
visited. The test asserts the final outcome after the hit, `A`; a hit that
returned another type would fail it. A recovered cache hit is not pinned.
`recoveryPredicateTypeRepeated` has the same shape, but narrowing `A | B` by
the error-typed `MissingPredicateType` returns the declared union itself, and
`getTypeAtFlowBranchLabel` returns at an antecedent whose type is the
declared type when declared and initial types agree (`flow.go` 1244-1250;
the product's `ReadWork::Branch` in `reads.rs` ports the same return). The
right operand is never narrowed, the golden records depth 2, and the row pins
the early return with a recovered candidate and its recovery evidence
surviving the label, not a hit. By the pinned source, a form whose second
narrowing re-asks the stored true key would hit:
`isMissingType(value) && isMissingType(value)`, whose right call narrows the
left call's unchanged `A | B` by the same candidate, or
`!isMissingType(value) || isMissingType(value)`, whose left false branch
stores the true key that the right operand's antecedent asks again. Neither
form is captured or verified. Any fixture edit costs a full recapture, so the
row waits for the next refresh that touches `cases/recovery.ts`. N4 may not
recapture these goldens; the presentation follow-up or a later family's
refresh is the likelier vehicle. Prefer the `&&` form. Its right call
re-asks the exact key the left call stored, and by the pinned source its
answer and recovery facts are expected to equal the single call's. Its
expected depth is 2 against the single call's 1, the golden fact that would
show both conditions visited. Neither the product
nor the hook counts hits, so the hit itself is established from the pinned
source and the product's identical antecedent order (`binding/flow.rs`
`add`, the `addAntecedent` port), not observed. This paragraph
used to say that no read observes a cache hit because a key recurs only
inside a loop or a second query. That claim missed the false branch reusing
the true key, and `predicateRepeated` now covers it. The cache follows the
reviewed `assignment_reduced_type_completion` schedule rather than a new one.

Remaining by owner:

| Owner | What | Rows |
| --- | --- | --- |
| N4 (`reads/instanceof.rs`, `reads/in_keyword.rs`) | `narrow_condition_completion`'s `instanceof`/`in` refusal; the runtime proof of `getNarrowedType(checkDerived=true)` | `assertsAnyObject` (every profile, TypeScript `any`); `unrelatedInstanceof`, `unrelatedInstanceofInside`, `unrelatedIn`, `unrelatedPrivateIn`; `recoveryInstanceof`, `recoveryHasInstance`, `recoveryInKey`; the `instanceof`/`in` case files |
| N5, N6, N7 | unchanged from N2 | unchanged |
| The next refresh that touches `cases/recovery.ts` (more likely the presentation follow-up or a later family than N4) | a row that pins a recovered `getNarrowedType` cache hit, preferably `isMissingType(value) && isMissingType(value)`; the two inaccurate case-file comments ("Review of the follow-up") | `recoveryPredicateTypeRepeated` (no hit), `predicateRepeated` (comment only) |
| Type presentation (outside F) | `getReducedType` in summaries (finding 1), in a separate bounded follow-up the owner schedules before N9 | `predicateKeyPropertyUnknownKey` display (the test asserts the compiler's `noTypeReduction` display until then); the native-algebra rows |

Next workflow (N4, `instanceof` and `in`) is ready on the bytes the review
follow-up verified, with these constraints:

- Call `narrowed_type_completion(…, check_derived: true, …)` from
  `reads/instanceof.rs` and the private-`in` port; it is `pub(super)` within
  `reads`. Make `is_global_object_or_function_completion` `pub(super)` for
  `narrowTypeByInstanceof`'s `any` exception instead of a second identity
  test.
- `narrowTypeByInstanceof` asks its `[Symbol.hasInstance]` predicate through
  the existing binary `getEffectsSignature` path and uses only
  `TypePredicateKind::Is` at parameter 0; it does not call
  `getTypePredicateArgument`.
- Check each long or composite N4 answer for display elision and reduction:
  extend the oracle's `UNREDUCED` list only for a row whose `noTypeReduction`
  display actually differs, and leave the reduction itself to the
  presentation owner.
- The assertion that turns into an exact read in N4 is `assertsAnyObject` in
  `tests/type_flow_predicates.rs` (`INSTANCEOF`), together with the four
  unrelated and three recovery rows listed as N4's there.

## N4: `instanceof` and `in`

Taken 2026-10-25 (run `run-4f2590c3`, task N4) on top of the uncommitted
N0–N3 work. `narrow_condition_completion`'s early `instanceof`/`in` refusal
is gone: both operators dispatch, in the compiler's order, to new owners of
`narrowTypeByInstanceof`, `getInstanceType`, the `in` arm,
`narrowTypeByInKeyword`, `isTypePresencePossible` and
`narrowTypeByPrivateIdentifierInInExpression`, which reuse N3's
`getNarrowedType(checkDerived=true)`, the existing binary
`getEffectsSignature`, one owner of `getSymbolForPrivateIdentifierExpression`
and a new `getGlobalRecordSymbol`. No flag, output field, failure reason or
CLI text changed (`flow_required` stays in the vocabulary until N9), so no
agent distribution surface changed. Nothing is committed. The configured
Fable reviewer's round 1 finding (one blocking, one optional) and their
dispositions are in "Review round 1" below; a later round is appended there.

### Production changes

| Compiler operation (`flow.go` unless named) | Native owner | Change |
| --- | --- | --- |
| `narrowTypeByBinaryExpression` 469, its `instanceof` and `in` arms 516-538 | `reads.rs` `narrow_condition_completion` | The refusal ("native condition narrowing admission is pending") is replaced by `instanceof` → `narrow_type_by_instanceof_completion` and `in` → `narrow_in_condition_completion`. Every route to `narrowType` reaches this one dispatch: condition nodes, `narrowTypeBySwitchOnTrue` clauses (`reads/switches.rs`), inlined alias conditions (the Identifier arm) and assertion arguments (`narrow_assertion_completion`). |
| `narrowTypeByInstanceof` 798-831 | new `reads/instanceof.rs` `narrow_type_by_instanceof_completion` | In order: `getReferenceCandidate(left)` and `isMatchingReference` before the right operand is typed; an unmatched left returns the type, except that in the true branch under `strictNullChecks` an optional chain containing the reference (`optional_chain_contains_completion`) applies `getAdjustedTypeWithFacts(NEUndefinedOrNull)`; `getTypeOfExpression(right)`; `isTypeDerivedFrom` the global `Object` identity; the binary `getEffectsSignature` (`effects.rs`, `source/effects.rs` `call_syntax`) and `getTypePredicateOfSignature`, where only an `x is T` predicate on parameter 0 narrows (`getNarrowedType(checkDerived=true)`; `getTypePredicateArgument` is not asked); `isTypeDerivedFrom` the global `Function`; `mapType(getInstanceType)`; the `any`-with-`Object`/`Function` exception through N3's `is_global_object_or_function_completion` (now `pub(super)`), and the false branch only for a non-empty object instance type (`is_empty_anonymous_object_type_completion`, asked only when the branch is false and the instance is an object); `getNarrowedType(checkDerived=true)`. `calls/instanceof.rs` (`resolveInstanceofExpression`, checking the expression) is unchanged: it is a different question. |
| `getInstanceType` 953-967 | `instance_type_completion` | A non-`any` `prototype` (`getTypeOfPropertyOfType`, the full `getPropertyOfType` with its function augmentation), else the union of `getReturnTypeOfSignature(getErasedSignature(s))` over the construct signatures, all acquired before the union, else `emptyObjectType`. |
| `narrowTypeByBinaryExpression`'s `in` arm 518-538 | new `reads/in_keyword.rs` `narrow_in_condition_completion` | A private left operand dispatches first. Otherwise `getReferenceCandidate(right)`; then the missing-type branch (`containsMissingType`, an access reference, `isMatchingReference(reference.expression, target)`, then `getTypeOfExpression(left)`, `isTypeUsableAsPropertyName`/`getPropertyNameFromType` and `getAccessedPropertyName`, in that order) with `getTypeWithFacts(NEUndefined)` or, false, `EQUndefined` (`TypeFacts::EQUAL_UNDEFINED`, the facts N1 corrected at `hasOwnProperty`); then a matching right operand with a key usable as a property name. The key decision is the existing single owner `property_key_from_type`. |
| `narrowTypeByInKeyword` 988-1009 | `narrow_type_by_in_keyword_completion` | `someType(isTypePresencePossible(…, true))` over the constituents, stopping at the first; when known, `filterType(isTypePresencePossible(…, assumeTrue))`; otherwise, true only, `getGlobalRecordSymbol` and `getIntersectionType(t, getTypeAliasInstantiation(Record, [nameType, unknown]))` through the existing alias owner (`declared_reference_type_completion`, then `type_alias_instantiation_completion`); nil leaves the type. |
| `isTypePresencePossible` 1011-1017 | `is_type_presence_possible_completion` | `getPropertyOfType` by the native key; a property answers its symbol's `Optional` or `Partial` flag (`property_symbol_flags`) or `assumeTrue`; without one, `getApplicableIndexInfoForName` is always asked before `!assumeTrue`. |
| `narrowTypeByPrivateIdentifierInInExpression` 969-986 | `narrow_type_by_private_identifier_in_completion` | The right operand's candidate is matched before the private symbol is asked; nil returns the type; the raw `symbol.Parent` (`reference_raw_parent_symbol`), and `HasStaticModifier(symbol.ValueDeclaration)` selects `getTypeOfSymbol(class)` (static) or `getDeclaredTypeOfSymbol(class)`; then `getNarrowedType(checkDerived=true)`. A private symbol without a class parent or a captured value declaration is an internal invariant failure, never an unchanged answer. |
| `getSymbolForPrivateIdentifierExpression` (`checker.go` 7823-7829) | `access/private.rs` `private_identifier_expression_symbol_completion` (moved whole from `reference_symbols.rs`) | One owner beside `lookup_private_identifier_declaration`: the node's installed `resolvedSymbol` link is replayed; otherwise the node's exact text (new `Source::private_identifier_text`, the existing `exact_text`, `UnrepresentableIdentity` for an unrepresentable spelling) is looked up lexically (Members before Exports, raw keyed reads, exact class identity, no unrelated declaration demand) and only a found symbol is installed. `ReferenceSymbolRecipe::Private(root)` (symbol at location, `checkPrivateIdentifierExpression`) and the flow caller both call it; the recipe no longer carries its own copy of the text. The link map (`ReferenceSymbolsState.identifiers`, `pub(super)`) is documented as `symbolNodeLinks.resolvedSymbol`, whose identifier (`getResolvedSymbol`) and private-name producers keep their own installation policies. `checkPropertyAccessExpression`'s direct `lookupSymbolForPrivateIdentifierDeclaration` (`access.rs`) correctly bypasses the link, as the compiler's does. |
| `getGlobalRecordSymbol` (`checker.go` 1074, `getGlobalTypeAliasResolver` 1158, `getGlobalTypeAliasSymbol` 1185) | `globals.rs` `global_record_symbol_completion` | The memoized checked `("Record", 2)` alias resolver through the existing `global_type_alias_checked_completion`: a missing, wrong-kind or wrong-arity `Record` is actual nil (the compiler reports TS2318 or TS2317); an interrupted resolution installs nothing. |
| `ast.HasStaticModifier` | `source/members.rs` `declaration_has_static_modifier` | The declaration's own `static` modifier through `syntax::has_modifier`; unlike `declaration_is_static` (`IsStatic`) it does not count a static block. |

Searches: the refusal message no longer occurs in `src/`; none of the
compiler names above had an owner before (only the private recipe's comment
named `getSymbolForPrivateIdentifierExpression`). The new and changed
production code adds no `.ok()`, `unwrap`, `expect`, wildcard arm or lossy
conversion; its one `unwrap_or` (`types.as_deref().unwrap_or(&[ty])`) selects
a non-union's single constituent for `someType`, the idiom `narrowing.rs`
uses, and involves no failure. Request-local state is unchanged: the only
cache N4 reaches is N3's `narrowedTypes`, now also with `checkDerived=true`
keys, plus the existing effects, alias-resolver and `resolvedSymbol` links.
The remaining `flow_required` producers are N5's, N6's and N7's, unchanged
from N3.

### Tests

Every expectation is a committed compiler control; none was taken from
product output. The shared harness moved from `tests/type_flow_predicates.rs`
to `tests/support/flow_families.rs` (included by path, as
`support/allocations.rs` is), which both F files use; its refusal variant had
no remaining user and was removed.

| File | Rows (profiles) | Final outcome | Control |
| --- | --- | --- | --- |
| `type_flow_instanceof_in.rs` (new), `cases/instanceof.ts` | all 34 reads (11) | `Found`, expression, golden summary, no issues: both branches of classes, `Date`, `Object` and `Function` on unions, `unknown` and `any` (`any` stays `any` for `Object`/`Function` and in the false branch), `[Symbol.hasInstance]` with a predicate (`A`, false `B`) and with `boolean` (unchanged), `prototype` precedence (`Prototyped`), erased generic construct signatures (`{ item: any; }`), operands that are not function objects and so leave the type before any instance type is computed (a value of the library's `Function` interface, `instanceofEmpty` both ways, which declares no signatures and no `bind`, so `isTypeDerivedFrom(…, globalFunctionType)` is false: `relater.go` 4979, `isFunctionObjectType` `checker.go` 30897-30905; and a plain object, `instanceofNotFunction`), `Generic<string>`, `Generic<any>`, `T & A`, a union right operand (`A \| B` from `unknown`), optional chains (`{ inner: A \| B; }` in strict profiles, unchanged false branch), a property reference, the ten-class key-property path (`K3`; false the other nine), the new route rows, and, since review round 1, `getInstanceType`'s empty object type for a call-only function object whose `prototype` is `any` (`{ a: 1; }`; false branch unchanged through the non-empty-object exception, where narrowing would give `string`) and a primitive construct return (`string`; false branch unchanged, and `string` for a `string` reference, where narrowing would give `never`) | `flow-families/expected-*.json` |
| same, `cases/in.ts` | all 25 reads (11) | `Found` golden summaries: known keys both ways, constant and wide keys, `object & Record<"q", unknown>`, `({ a: 1; } \| { b: 2; }) & Record<"q", unknown>`, the unchanged unknown-key false branch, optional (display per profile) and index-signature members, the missing-type branch (`exact`: `string`, false `undefined`; otherwise the declared type) with its `hasOwnProperty` control, a property reference, `#p in` both ways (`PrivateHolder`, `Discriminated`), static (`typeof PrivateHolder`), `#p in (value as object)` (no flow condition, `unknown`), undeclared `#missing` (unchanged, not a failure), and the new route rows | same |
| same, `no-record/cases.ts` | both reads (11) | `inNoRecord` `object` (TS2318 in the golden, no failure), `inNoRecordKnown` `{ q: number; }` | `flow-families/no-record/expected-*.json` |
| `type_flow_predicates.rs` (migrated) | `assertsAnyObject`; `unrelatedInstanceof`, `unrelatedInstanceofInside`, `unrelatedIn`, `unrelatedPrivateIn`; `receiverViaInstanceof`, `drawViaInstanceof`, `receiverBuilder` (11) | `Found`: `any`; the declared `string \| number` four times; `Circle`, `() => void`, `Builder` | `flow-families/expected-*.json` |
| same | `recoveryInstanceof`, `recoveryHasInstance`, `recoveryInKey` (11) | `InvalidSemantic`/`UnresolvedSymbol` at `MissingConstructor`, `MissingInstance` and `MissingKey`, no omitted cause, every cause `UnresolvedSymbol` there or `ErrorType` at an acquired `/*$name*/` dependency (`ctor`, `key`). The goldens keep the distinctions: `errorAcquisitions` 3, 1 and 3; `acquired` names the constructor and the key but is empty for the `[Symbol.hasInstance]` predicate type; TS2304 in every profile | same |
| same | the new `recoveryPredicateTypeCacheHit` (11) | the same recovery at `MissingPredicateType` | same |

`type_flow_predicates.rs` keeps the only, exhaustive tables of the case files
that mix families (`unrelated.ts`, `recovery.ts`, `consumers.ts`) and now
queries their N4 rows exactly instead of listing them as N4's; the new file
owns `instanceof.ts`, `in.ts` and `no-record/cases.ts`. No N4 row depends on
a later family, and none needed the presentation exception: every N4
answer's product summary equals the compiler's default display, none is
elided, and no row was added to the oracle's `UNREDUCED` list.

### Fixture and oracle additions (oracle capture; test-first exempt)

Existing fixtures had no `switch (true)` or inlined alias condition reaching
`instanceof` or `in` (searched across `fixtures/types`), so N4 refreshed the
flow-families goldens. That refresh also carried the N3 obligations deferred
to it ("Review of the follow-up"): the recovered cache-hit row and the two
inaccurate comments. Appended, each at the end of its file so no other row
moved:

- `cases/instanceof.ts`: `instanceofSwitchTrue` (`A`) and
  `instanceofSwitchTrueDefault` (`B`, the default clause narrows by the
  preceding case false), and `instanceofAlias` (`const isA = ab instanceof A`,
  `A`).
- `cases/in.ts`: `inSwitchTrue`, `inSwitchTrueDefault`, `inAlias`, and a
  `PrivateRoutes` class with `privateInSwitchTrue` and `privateInAlias`
  (`PrivateRoutes`).
- `cases/recovery.ts`: `recoveryPredicateTypeCacheHit`,
  `isMissingType(value) && isMissingType(value)` (`A | B`, TS2304,
  `errorAcquisitions` 1, `acquired` empty, `sameDeclared`).
- Comments, rewritten in place on the same two lines each: `cases/recovery.ts`
  on `recoveryPredicateTypeRepeated` (the first narrowing returns the declared
  type, so the branch label stops before the right operand) and
  `cases/predicates.ts` on `predicateRepeated` (the left call's false branch,
  the right operand's antecedent, asks the true key again).

The cache-hit claim rests on the flow graph's shape and the pinned source,
not on the final type or on depth alone. The row's `flowDepth` 2, against the
single `recoveryPredicateType`'s 1, shows a second condition visited, but
`recoveryPredicateTypeRepeated` also records 2 in every profile and reaches no
hit, so depth separates both rows from the single call, not from each other.
What separates them is the `&&` shape. Here the right call's true condition
has the left call's true condition as its antecedent, and
`getTypeAtFlowCondition` (`flow.go` 354-373) has no declared-type early
return (only `never`), so after the left condition returns the declared
`A | B` unchanged it calls `narrowType` on that same union. In the `||` row
both conditions are antecedents of one branch label, which returns at its
first antecedent whose type is the declared type when the declared and
initial types agree (`getTypeAtFlowBranchLabel`, `flow.go` 1249-1252), before
the right operand is narrowed. In this row, `narrowTypeByCallExpression`
→ `narrowTypeByTypePredicate` → `getNarrowedType` then asks the key
`(A | B, errorType, true, false)` the left call stored, a hit. The product's
`ReadWork` condition path asks the same antecedent first (`binding/flow.rs`
`add`, the `addAntecedent` port), and its `narrowed_types` hit returns the
stored recovered completion. Neither the hook nor the product counts hits, so
the hit itself is established from the source and order, and the test pins
its outcome: the recovery survives the hit. The row passed before N4's
production change (it is a predicate path), so it is a regression control,
not N4's RED.

Golden delta (`.cc/temp/n4/golden-delta.py`, throwaway, output
`.cc/temp/n4/delta-capture.txt`), against copies of all 44 goldens taken before
any edit (`.cc/temp/n4/goldens-before/`): in each main profile only the input
hashes of `cases/in.ts`, `cases/instanceof.ts`, `cases/predicates.ts` and
`cases/recovery.ts` changed, the reads grew 249 → 258 with the nine rows last
in their files in source order, and every other read (every field), the
`drawCircle` members and the `ConsumerOptions` constructions are equal. The
nine rows have identical facts in all eleven profiles. The `no-record/`,
`jsx/` and `depth/` captures equal their goldens. The eleven main captures
were then copied unchanged into `expected-<profile>.json`; each golden's
input hashes equal the files on disk. The oracle tool and the hook did not
change.

### Findings

1. **A design-time parity entry was mislabeled.** The parity table lists
   `tryGetNameFromType` as missing and "used by `in` naming". In the pinned
   source the function is called only by `tryGetNameFromEntityNameExpression`
   (`flow.go` 1732-1759, `getAccessedPropertyName`'s entity-name branch), and
   a checker method of the same name only by
   `getEffectivePropertyNameForPropertyNameNode` (`checker.go` 18615,
   computed property names). The `in` arm uses `isTypeUsableAsPropertyName`
   and `getPropertyNameFromType` instead. The flow function and that pair ask
   the same type flags, and the product already has one owner for the
   decision, `property_key_from_type` (`property_names.rs`), which the
   accessed-name owner (`access.rs` `name_from_entity_expression_completion`)
   used before N4 and the `in` arm uses now. No owner was missing.
2. Reads that were already exact before the change, now controls:
   `hasOwnMissingType` (N1) and `privateInObject`, whose right operand
   `(value as object)` is not a narrowing expression (`binder.go` 2678-2679
   and `isNarrowingExpression` 2602-2618, which has no `as` case), so the
   binder creates no condition (`flowDepth` 0 in the golden); and `recoveryPredicateTypeCacheHit` (above).
3. No N4 answer showed the presentation defect of N3 finding 1, including
   the two `Record` intersections.
4. **`instanceofEmpty` was credited with the wrong rule** (review round 1,
   below). The record and the test's doc comment said its two rows covered
   "a `Function` operand's empty instance type"; in the pinned compiler they
   return the type before `getInstanceType`, because the library's `Function`
   is not a function object. The empty-object return and the false-branch
   exception for an empty or non-object instance type had no golden until
   review round 1 added them.

### Validation receipts

Result tails, with the hashes of the checked inputs, are under
`.cc/temp/n4/receipts/`.

| Run | Files | Result |
| --- | --- | --- |
| `vrun-10af5ab1-4a90-4e0a-a9f2-dd9af5b1df18` | flow-families oracle, capture | 33/44 passed, 0 skipped, 0 cancelled: the eleven main tests failed only at their final `main <profile> golden` comparison, after every floor (recovery acquisition and TS2304 agreement, key maps, members, constructions); every sub-project and depth test passed. Fixture, oracle-tool and hook hashes were equal at its start and end |
| `vrun-e098c1ec-455c-43dd-83b9-0c791bc62071` | `type_flow_instanceof_in.rs` on the frozen goldens | **RED** for the missing narrowing: 319/319 `instanceof.ts`, 253/275 `in.ts` and 22/22 no-record reads refused with `native condition narrowing admission is pending`; the 22 others are the two controls above |
| `vrun-ca4edd53-6571-42b0-944e-58bab79646b6` | `type_flow_predicates.rs` | **RED**: `assertsAnyObject`, the four unrelated, three consumer and three recovery N4 rows (11 profiles each) refused the same way; the inferred test passed |
| `vrun-731b8f5c-7d10-436f-8210-ec8170dc708b`, `vrun-99b69cfa-8cde-4631-b778-b0a73ced0f28` | the same two files after the port | **GREEN** |
| `vrun-ef4c2f26-eda4-41fc-9f4e-52da465cc9f8` | format | rustfmt layout in the new and changed files; applied with `rustfmt --edition 2024` on those files only, nothing else changed |
| `vrun-99095145-7ac8-4dc0-96a8-05dbab5f1bdc` | 21 files: the N4 plan batch (`type_flow_instanceof_in.rs`, `type_expression_operators.rs`, `type_equality_flow.rs`, `type_flow_parity.rs`); the predicate owner (`type_flow_predicates.rs`, `type_predicate_eligibility.rs`, `type_alias_conditions.rs`, `type_reads.rs`); private names (`type_private_access.rs`, `type_private_names.rs`, `member_references.rs`, `reference_fixtures.rs`); effects (`type_effects_review.rs`, `type_assertion_call_tail.rs`, `type_calls.rs`, `type_try_flow.rs`); globals (`type_fixed_globals.rs`, `type_global_display.rs`); switches and continuation (`type_switch_flow.rs`, `type_switch_properties.rs`, `type_flow_continuation.rs`) | **passed**, on the formatted bytes |
| `vrun-d3a67685-d776-426f-bb8b-0c240f065d46`, `vrun-c82fa72f-e1ed-4e4c-97dc-f12e1f2af628` | flow-families oracle, verification | cancelled when the agent session ended; not proof |
| `vrun-eb9d3be4-4654-4329-8f8f-b32dd5df59ef` | the full Rust suite | cancelled when the agent session ended; not proof |
| `vrun-3a807b16-3828-4092-9e05-cff229ac9665` | the full Rust suite (`--scope full`) | **passed**; the three platform skips for file names that are not UTF-8, as in `docs/validation.md` |
| `vrun-ab7532f8-a0bc-44e9-b3a7-752f94aa99d3` | lint | **passed** |
| `vrun-07d56112-7d78-4bd9-9603-c47fc14c04f3` | format | **passed** |
| `vrun-f3847a92-8618-4d6e-afe0-85f9caeca3cd` | flow-families oracle, verification on the frozen goldens | **44/44 passed, 0 skipped**: every golden equals a fresh compiler answer in all eleven profiles, and each main actual answer is byte-identical to its golden. Fixture, oracle-tool and hook hashes were equal at its start and end |

Ordering, from the saved tails and hash snapshots: the RED runs read the
frozen goldens and unchanged production code; the green, batch, full-suite,
lint and format runs read the same Rust bytes after the port (the batch,
suite, lint and format runs after the rustfmt pass), and no Rust byte changed
afterwards. The fixture tree, goldens, oracle tool and hook are byte-identical
from the freeze through the verification. No `cargo` command ran outside
`cctl validate`; rustfmt was run directly on the changed files only, as the
format wrapper does in check mode.

### Review round 1 (Fable): `getInstanceType`'s empty and non-object instance types (oracle capture; test-first exempt)

The blocking finding holds against the pinned source: `Bare: Function` is the
fixture library's `Function` interface (`globals.d.ts` 4), which declares no
call or construct signatures and no `bind`. `isTypeDerivedFrom(source,
globalFunctionType)` takes its `target == c.globalFunctionType` arm
(`relater.go` 4979) and asks `isFunctionObjectType` (`checker.go`
30897-30905), which is false, so `narrowTypeByInstanceof` returns the type at
`flow.go` 820, before `mapType(getInstanceType)`. The `instanceofEmpty` goldens
were right; the record credited them with the wrong rule (finding 4), and two
ported variants had no golden: `instance_type_completion`'s empty object type
and the false-branch exception for an instance type that is not a non-empty
object.

Five rows were appended to `cases/instanceof.ts` (`Callable: { (): void;
prototype: any }`, `PrimitiveConstruct: { new (): string }`), each answer
distinguishing the rule it pins:

| Row | Compiler answer, every profile | Without the rule |
| --- | --- | --- |
| `instanceofCallable` | `{ a: 1; }`: no construct signature and an `any` prototype give `emptyObjectType`, and `getNarrowedType(checkDerived)` keeps the constituent derived from it | another answer: with the constructor as the fallback, `(string \| { a: 1; }) & { (): void; prototype: any; }` (mutation probe below) |
| `instanceofCallableFalse` | `string \| { a: 1; }`, unchanged (`sameDeclared`) | `string` (`filterType(!isTypeDerivedFrom(t, {}))` removes `{ a: 1 }`) |
| `instanceofConstructPrimitive` | `string`: the erased construct return; no constituent derives from a primitive, so the worker's subtype fallback picks the candidate | — |
| `instanceofConstructPrimitiveFalse` | `string \| { a: 1; }`, unchanged | unchanged as well: this row exercises the non-object short circuit (`IsEmptyAnonymousObjectType` is not asked) but cannot distinguish the exception, since nothing derives from a primitive |
| `instanceofConstructPrimitiveSame` (`value: string`) | `string`, unchanged | `never` (`getNarrowedTypeWorker`'s false branch for `t == candidate`) |

The fifth row was added after the first capture of the other four
(`vrun-816a9142-c92d-4714-997c-a8f0e940fb0e`, 33/44 with only the final main
golden comparisons failing, delta exactly the four rows), because
`instanceofConstructPrimitiveFalse` cannot distinguish the exception; that
capture was not frozen. The second capture
(`vrun-754a8aac-d4fc-46be-a7af-a4f746cad1fb`) recorded all five; the delta script
(`.cc/temp/n4/r1/golden-delta.py`, throwaway, output
`.cc/temp/n4/r1/delta-capture2.txt`), against copies of the 44 N4 goldens taken
before the edit (`.cc/temp/n4/r1/goldens-before/`), found in every main profile
only the `cases/instanceof.ts` input hash changed and the reads grew from
258 to 263 with the five rows last in source order, every other read, member and
construction equal, identical facts for the five rows in all eleven profiles,
and the `no-record/`, `jsx/` and `depth/` captures equal to their goldens. The
main captures were then frozen unchanged. No production code changed: the
rows pass against the N4 port.

Optional advice accepted: the cache-hit paragraph above now names the `&&`
flow shape, not depth, as the fact separating `recoveryPredicateTypeCacheHit`
from `recoveryPredicateTypeRepeated` (both record depth 2). The review's
other observations confirmed the ported order, owners, routes, receipts and
the unchanged agent surfaces; no change was owed.

Receipts (tails and hash snapshots under `.cc/temp/n4/r1/receipts/`):

| Run | Files | Result |
| --- | --- | --- |
| `vrun-816a9142-c92d-4714-997c-a8f0e940fb0e` | flow-families oracle, capture of the first four rows | 33/44, 0 skipped: only the eleven final main golden comparisons failed; not frozen (superseded) |
| `vrun-754a8aac-d4fc-46be-a7af-a4f746cad1fb` | flow-families oracle, capture of all five rows | 33/44, 0 skipped, 0 cancelled: only the eleven final main golden comparisons failed, after every floor; fixture, oracle-tool and hook hashes equal at start and end |
| `vrun-192e2294-dca6-4b5a-a2f2-945b53240331` | `type_flow_instanceof_in.rs` (34 `instanceof.ts` rows) on the frozen goldens | **passed**, with no production change |
| `vrun-17cc93be-3e10-4744-8229-1dee8f9da9eb` | the same file with the false-branch exception removed (throwaway mutation of `reads/instanceof.rs`, restored byte for byte, hash checked) | failed exactly at `instanceofCallableFalse` (`string`) and `instanceofConstructPrimitiveSame` (`never`) in all eleven profiles; no earlier row noticed |
| `vrun-74efa3e8-9e79-4f60-809a-f7c26f1c2fff` | the same file with `getInstanceType`'s fallback returning the constructor instead of `emptyObjectType` (throwaway mutation, restored and hash checked) | failed exactly at `instanceofCallable` (`(string \| { a: 1; }) & { (): void; prototype: any; }`) in all eleven profiles |
| `vrun-2c8301c5-694c-4d03-8e01-e31c819b17bd` | the full Rust suite (`--scope full`) on the restored final bytes | **passed**; the three platform skips for file names that are not UTF-8 |
| `vrun-1d323c4a-f19f-44fd-86a1-b11bf5be3819` | lint | **passed** |
| `vrun-4a042d78-533f-4732-8552-9b176b387a78` | format | **passed** |
| `vrun-3c4532ae-e117-465d-a466-07e40eacc6a3` | flow-families oracle, verification on the frozen goldens | **44/44 passed, 0 skipped**: every golden equals a fresh compiler answer in all eleven profiles and each main actual answer is byte-identical to its golden; inputs unchanged throughout |

The suite, lint and format read one Rust snapshot, equal to the bytes before
the mutation probes; the only Rust change since N4's receipts is the test
table and doc comment. The snapshot pair brackets them: `rust-inputs.sha256`,
taken before the probes, and `after-final-rust-inputs.sha256`, taken after
the review of round 1 (round 2's advice), are identical, and
`reads/instanceof.rs` equals its saved pre-probe copy. The Rust runs read the frozen goldens while the
verification oracle ran; nothing either reads changed afterwards. The N4
receipts above stand for the production code, which did not change.

### What this proves and what remains

Through `Project::type_of`, in all eleven profiles: `instanceof` narrows both
branches by class, `Date`, `Object` and `Function` constructors, by a
`[Symbol.hasInstance]` type predicate and not by a `boolean` one, by a
`prototype` before construct signatures, by erased generic construct
signatures, by `getInstanceType`'s empty object type for a call-only function
object, never in the false branch by an empty or non-object instance type
(including for a reference of exactly that primitive type), and not at all by
an operand that is not a function object (including a value of the reduced
library's `Function`); it narrows over unions, `unknown`, `any` (with its
`Object`/`Function` and false-branch exceptions), generic references, a type parameter, a union
right operand, a property reference and the ten-class key-property path, and
an optional chain containing the reference loses only nullability in its true
branch; `in` filters known, optional, partial and index-signature members,
intersects an unknown property with `Record<K, unknown>` (unchanged without a
global `Record`, a genuine nil and not a failure), leaves a wide key
unchanged, and applies the missing-type branch under
`exactOptionalPropertyTypes` with `EQUndefined` for its false branch; private
`#x in` narrows to the class instance or, for a static member, the class
value, and an undeclared name or an unmatched operand leaves the type. The
same dispatch answers through `switch (true)` clauses (including a default
clause's false narrowing), inlined alias conditions and an assertion
argument. Reads that only cross `instanceof`, `in` or `#x in` conditions about
another reference keep their declared types. Recovery values consumed by an
`instanceof` constructor, a `[Symbol.hasInstance]` predicate type or an `in`
key, and a recovered `getNarrowedType` cache hit, stay located
`UnresolvedSymbol` failures whose causes are that name or an acquired
error-typed dependency, never a refusal; N4's `checkDerived=true` keys share
N3's request-local `narrowedTypes` cache and its recovery replay.

Not observed directly: the hook and the product count no cache hits, so the
recovered hit is established from the `&&` flow shape and the pinned
source as described above (its `flowDepth` 2 shows only that the left
condition was visited); the `resolvedSymbol` link's positive-only installation for
private names is a code fact (the moved operation is unchanged), and no read
distinguishes a retried nil from an installed one. A unique-symbol `in` key
naming a missing-type property is not among the goldens.

Remaining by owner:

| Owner | What | Rows |
| --- | --- | --- |
| N5 (`reads/evolving.rs`, `model.rs`, `reads.rs`) | the automatic and evolving refusals (`reads.rs` `check_identifier_completion` tail, the automatic assignment, `ArrayMutation`, the branch union and finalization) | `cases/evolving.ts` (31 reads); `recoveryEvolving`, `recoveryAuto` in `type_flow_predicates.rs`'s `RECOVERY` table; `automatic-read` (`type_reads.rs`), `automatic-type`/`automatic-value` (`type_query.rs`), `automaticRead` (`type_intrinsic_undefined.rs`) |
| N6, N7, N8 | unchanged from N3 (`Node::Pending`; `access.rs` used-before-assignment and `variables.rs` property inference; consumers) | `cases/logical.ts`, `cases/properties.ts`, `recoveryConstructor`, the N8 consumer rows |
| Type presentation (outside F) | `getReducedType` in summaries (N3 finding 1), a separate bounded follow-up before N9 | `predicateKeyPropertyUnknownKey`; the native-algebra rows. N4 added none |
| C-N1, part V | unchanged | — |

The N3 obligation "a row that pins a recovered `getNarrowedType` cache hit
and the two inaccurate case-file comments" is closed by this refresh.

Next workflow (N5, automatic types and evolving arrays) can start from these
bytes, with these constraints:

- Put the `cases/evolving.ts` table in the new `tests/type_flow_evolving.rs`
  through `tests/support/flow_families.rs`; the N5 rows of `recovery.ts`
  stay in `type_flow_predicates.rs`'s exhaustive table and migrate there.
- Those rows need expectations the harness does not have yet. Their goldens
  depend on the profile: `recoveryEvolving` consumes the recovery (TS2304,
  `errorAcquisitions` 4) except in `loose` (`any[]`) and `implicit`
  (`never[]`), which demand nothing; `recoveryAuto` (and N7's
  `recoveryConstructor`) answer the error type `MissingItem` (`errorType: true`) in the strict
  profiles and `any` in `loose`/`implicit`. The harness asserts
  `errorType: false` and one expectation per row, so N5 must add a
  per-profile or error-typed expectation from those goldens, never one that
  accepts either answer.
- The remaining `flow_required` producers are `reads.rs` 445, 1041, 1251,
  1275, 1361, 1411 and `reads/reachability.rs` 355 (N5 and N6), `access.rs`
  707 and `variables.rs` 1320 (N7), at these bytes.
- N4 changed no CLI, help, output or failure contract; N9 still owns
  retiring the reason and the distribution surfaces.

