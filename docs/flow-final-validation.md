# Capability F final Linux validation

**2026-12-13 · Passed locally, unreleased.** D is closed for use-site
narrowing and runtime value relationships on candidate
`4f62216ab7a53a53268bf77071c8b7ab22232cd9`, tree
`72a38802b2756eed7548eef3d6d3e7e6a81d750f`. The verdict covers the checks
and conditions below. The plugin candidate `0.2.0` is prepared locally.
The Rust CLI remains `0.1.0`. No merge or release is authorized.

## Registered checks and repairs

Use the [full commands and batch guide](flow-plan.md#d-completion).
Each row passed. The first three ran on the exact tree later committed as
`dc2ba30` (`bf1d2876f8a4307b39c01f758943195530f70fe7`).

| Revision | Full check | Validation ID |
| --- | --- | --- |
| dc2ba30 | format | `vrun-ee8f1453-d1d3-4da5-b07c-e06dfd1316dd` |
| dc2ba30 | lint | `vrun-f43e0b01-a5c5-4459-acd3-484de744cdf1` |
| dc2ba30 | test | `vrun-ffe64239-419e-4fdc-936f-97ded958afdc` |
| 4f62216 | format | `vrun-7026a4f1-07d7-4f95-9312-92343074bd7d` |
| 4f62216 | lint | `vrun-1ba048df-5c3b-4cff-b856-8bb6647a2850` |
| 4f62216 | semantic | `vrun-c0f296e0-08ab-464e-84d1-765acab082fa` |
| 4f62216 | native-corpus-journeys | `vrun-d14f17af-5783-48f8-9459-b20cf8687312` |

**Rust ran once.** This case-sensitive filesystem skipped
`folded_case_extensions_follow_the_file_system_case_policy` (unsupported `.TSX`),
`declaration_files_are_named_by_their_exact_spelling` and
`input_extensions_follow_the_file_system_case_policy`. Comparing both
7,483-path manifests and `git diff --name-only dc2ba30 4f62216` gives the
same 26 changes, all in the compiler harness and [its guide](validation.md).
The product, Rust suite and golden answers stayed unchanged.

**The first strict run failed** on `dc2ba30`. All three batches failed,
with 1,247 of 1,271 tests passing, 24 failures in 22 files and zero skips.
None counted toward the rerun. The original receipts show the failures by batch.

| Positions | Failed | Validation ID |
| --- | ---: | --- |
| 1–67 | 1 | `vrun-1c49d026-aa1e-4656-bf22-bbc170b81916` |
| 68–219 | 12 | `vrun-da25c5ec-589a-49ae-8a59-a6daf7ddba78` |
| 220–371 | 11 | `vrun-e152e907-fe9d-48fd-933e-6328f10a75af` |

- `31b3827` fixed three cases. Go's standard JSON encoder lost ordered
  `paths` mappings in compiler-option replay. The [hook](../fixtures/types/compiler-hook/oracle-test.go)
  now uses the compiler's serializer and still compares options exactly.
- In the other 21 tests an ancestor `package.json` added an input to 675 rows.
  `4f62216` isolated [frozen fixtures](../tools/type-oracle-filesystem.mjs)
  from acquisition through replay. All rows matched the original goldens.
  This assumes stable, symlink-free roots with exact spelling and
  reviewed dependencies. Ancestor discovery misses for `package.json` and
  `node_modules` can mask identical explicit probes. Requalify changed
  inputs. Case folding was simulated on Linux.

**Strict rerun on 4f62216.** The three explicit `harness-test-strict`
selections ran all 371 files exactly once on Node 24.16.0, including every
previously failing file. All 1,282 tests passed with zero skips. The
increase comes from 11 added tests.

| Positions | Files | Passed | Validation ID |
| --- | ---: | ---: | --- |
| 1–67 | 67 | 374 | `vrun-f9d5d1a9-7af0-4bd5-b6dc-cf620fb57b99` |
| 68–219 | 152 | 410 | `vrun-2bc10216-c754-4505-b5ab-abfc9fc2b81e` |
| 220–371 | 152 | 498 | `vrun-6ae357bd-a981-46ba-80db-ad5b5394c937` |

The harness retained the Rust test build of `target/debug/tsparse`, SHA-256
`55426baa5f346a6670cf536d61076b2749acb8230473d7225ca873d493dc7baa`.
All three sampled runners matched the worktree, time and ordered arguments
with `TSPARSE` unset. Receipts identify paths. Sampling cannot attest to
every child's executable or independently verify compiler versions.

**Semantic** rebuilt the debug CLI (SHA-256
`5ccfebf2374c2e6db776fa2978bcb2e58273eacb5decfacb866959d41df66154`)
and reference helper. The [comparison](../tools/semantic-conformance.mjs)
matched TypeScript 7.0.2 expectations across 46 fixtures, 1,655 positions
and 524 names after 27 token classification normalizations. Of those
positions, 1,208 yielded groups, 101 were unresolved and 346 unsupported.
Project totals sum to 486 groups. Navigation across 17 files matched 303
entries and ranges from 317 tool and 325 compiler entries. No unexplained
differences remained after allowances for merged (17), untraversed (5),
expando (4), shorthand (5), JSDoc (4) and transparent (7) entries. The
comparison covers those fixtures and allowances.

## Corpus and release identity

Linux 6.8.0-151-generic x86-64, i9-9980HK, 16 logical CPUs,
67,034,079,232 bytes of RAM, rustc 1.97.1. The frozen Command Center
revision was `aa484f422f00dfb64967d2008fac3c4f9a92538e`
with `tsconfig.native-corpus.json` (single-threaded profile, SHA-256
`563bd5f1c045574432d556fd2c09f9bfa4f71325fff7fc6633ce8f889339d464`).
All three [native captures](../fixtures/types/command-center/aa484f4-2026-10-12/single-threaded-native/README.md)
verified 7,968 inputs each after remapping only the corpus and compiler
package roots (7,879 and 89 files).

All 1,010 release inputs match `71d336160995b94fe083bb58e732c186f6bf8f26`.
Native replay, Q5 and both direct and warm service value-flow trials used
the same release binary from the accepted `storage-benchmark-build`
(`vrun-504d30e6-0db3-4359-a61a-2f3432236b69`), build
`18f0c94142dd8b5c-212908`, SHA-256
`6ea365774be57a1e5f390e23cb65e4a4a223bea979cb321d8c5f64c1328098f4`.
Manifests and image hashes establish that link. Cargo could reuse artifacts.
The warm value-flow runner recorded the image and inputs without a Git HEAD.

## Native journeys and construction search

**32/32 registered answers passed.** Two direct and two service rounds used
`--json --limit all`. Each member search matched one native group after
excluding only reported `jsx_typing_required` gaps. All were partial (exit 1).
Counts are per response. Times below are rounded to 0.001 ms.

| Member | Occurrences | Gaps | Causes | Warm ms in order | Ceiling per request |
| --- | ---: | ---: | ---: | ---: | ---: |
| annotated-member | 7 | 2 | 2 | 3,724.446 | 7,000 ms |
| contextual-member | 7 | 2 | 2 | 4,082.465 / 4,023.366 | 7,000 ms |
| jsx-member | 2 | 7 | 4 | 2,291.011 / 2,036.600 | 4,000 ms |

All five `--type` summaries matched without issues or truncation (exit 0).
These covered the same three names, inferred-factory and predicate-callback,
the last against the no-truncation capture.

**31/31 timing decisions passed.** The first service annotated-member took
9,670.422 ms cold (Linux C-N0 16,551.418 ms). The [member policy](flow-acceptance-policy.md)
replaces 1.5× only for the five warm member samples above, including both
JSX ratios above 2.4×. All six direct member and all 20 type samples met
1.5× their corresponding Linux C-N0 times.

**Q5 passed separately.** Use the [four fixed roots and list criteria](flow-corpus-checkpoint-attempt-02.md#eligible-q5-sequence-and-independent-equality)
in order with `--constructs --at ROOT --json --limit all` on that project.
Two direct rounds preceded a separate private service's cold lexical
initialization (6,171.404 ms versus 11,302.390 ms), then two warm rounds.
Both native and Q5 used the default 8,192 MiB and 120,000 ms watchdog.
All 16 Q5 samples met 1.5×, including BackendModelInfo at 0.732× and
0.681× direct, 0.748× and 0.747× warm. The earlier Mac breach stands.
There was no macOS retest.

Each partial response (exit 1) counted 156,594 literals with the default
target-key selection. Primary gap reasons and secondary causes each follow
the order `unsupported_semantic_form`, `jsx_typing_required`,
`overload_recovery`, `error_type`. Sites are observations without a new
compiler golden.

| Root | Examined | Sites | Gaps | Primary | Secondary |
| --- | ---: | ---: | ---: | --- | --- |
| ApiError | 14,136 | 177 | 1,210 | 923 / 285 / 2 / 0 | 925 / 285 / 4 / 6 |
| BackendModelInfo | 22,020 | 9 | 1,392 | 831 / 556 / 5 / 0 | 836 / 556 / 10 / 15 |
| PortableMcpConfig | 8,594 | 122 | 788 | 519 / 267 / 2 / 0 | 521 / 267 / 4 / 6 |
| SpecRevision | 22,643 | 99 | 1,315 | 895 / 418 / 2 / 0 | 897 / 418 / 4 / 6 |

Across journeys and Q5, rounds and modes agreed per query on stdout bytes,
empty stderr, exit and absence of signals. No primary or secondary
`flow_required` remained. There were no list cuts or omitted causes.
Each SpecRevision response includes all 99 sites and 1,315 gaps **with
abbreviated type spellings**. The 200 `summaryTruncated` flags cover the target, its
alternative and 99 each for contextual and constructed types (C-N0 had
192 flags with 95 sites).

After Q5, with no intervening requests, service RSS at 60 s was
**2,157,416,448 bytes**, below the [Linux limit](flow-corpus-checkpoint-linux.md#the-restated-gate)
of 5,071,266,816 bytes (1.05 × 4,829,777,920). The earlier reading of
4,871,028,736 failed the original 2,471,798,784-byte limit, now informational
here. Both native and Q5 runs started quiet, throttled and ended with their
services stopped.

**Recheck the [48-row CSV](flow-final-native.csv)** by mode, operation, ID
and round. Divide measured by baseline milliseconds for ratios (shown to
nine decimals). Compare unrounded milliseconds to the applicable ceiling
per row. The cold member has no timing limit. Q5 initialization is outside
the table. Memory and stdout sizes are bytes. Service RSS is a sample,
HWM a high-water mark. The last column counts Q5 throttle increments.
Blank fields were inapplicable or unmeasured.
CSV SHA-256 is `3f3d6d3bc3039a182166ad51bcb62ad7ad920f6cd94f70ef015b1d575e76c93d`.

[Linux C-N0](flow-corpus-checkpoint-linux.md#2-c-n0-here) attribution to
`1d20353` is retrospective (binary SHA-256
`56a8f9cd1c15b411600d6491c4f1901a4033ebb799a8fa94cdb5e0969f030003`).
No contemporaneous build hash or commit was logged. Git counts 393 Rust
source files versus 389 in the note, with all 363 compiled paths accounted
for. The replay snapshot describes the later runner. All timings count,
including 12 expected baseline member failures under the JSX-only comparator.
Different capture code, older defaults (6,144 MiB and 60,000 ms), shared
load and throttling limit comparisons.

## Value flow

Production keeps FIFO. [T30-10](value-flow-t30-10-evidence.md) found
that LIFO lost flows. Each frozen request covered 5,325 searched files.
From the corpus root use the [six frozen argument lists](../fixtures/value-flow/command-center-c-v0/requests.json)
(SHA-256 `5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`).
Append `--limit all` in both modes. Remove `--direct` for service requests.
Three roots were complete and three partial. All 30 responses matched the
accepted T30-9 stdout byte for byte, including coverage, with empty stderr and
matching exits. Complete answers exit 0 and partial answers exit 1.
Unknown counts below are `external_code` /
`too_many_values` per answer. Times are in seconds. Per-root warm times
are rounded to six decimal places. The maximum retains all nine.

| Root | Results | Exit | Unknowns | Direct 1 / 2 / 3 | Median | Warm 1 / 2 |
| --- | ---: | ---: | ---: | --- | ---: | --- |
| observe-target | 3 | 0 | 0 / 0 | 33.75 / 34.19 / 33.79 | 33.79 | 25.728004 / 27.092256 |
| gateway-returns | 10 | 0 | 0 / 0 | 34.14 / 33.82 / 34.05 | 34.05 | 26.075386 / 26.000970 |
| predicate-mode | 0 | 1 | 1 / 0 | 33.80 / 33.48 / 33.62 | 33.62 | 26.164534 / 27.112225 |
| factory-deps | 7 | 0 | 0 / 0 | 33.89 / 34.27 / 34.14 | 34.14 | 26.047893 / 26.164559 |
| class-returns | 37 | 1 | 220 / 8 | 33.79 / 33.93 / 33.87 | 33.87 | 25.892964 / 26.068330 |
| module-const | 36 | 1 | 220 / 8 | 33.88 / 33.88 / 33.64 | 33.88 | 27.224267 / 26.199262 |

| Measure | Maximum | Limit |
| --- | ---: | ---: |
| Direct wall through exit, median per root | 34.14 s | 65 s |
| Direct instructions including kernel and wrapper | 297,470,907,763 | 350,000,000,000 |
| Direct peak RSS | 6,484,570,112 bytes | 7,900,000,000 bytes |
| Warm client launch through last byte | 27.224266828 s | 30 s |
| Settled service RSS | 2,350,112,768 bytes | 5,071,266,816 bytes |

- Both modes used **14,000 MiB and 600,000 ms**, with
  `GLIBC_TUNABLES` and `TSPARSE_VALUE_FLOW_DIGEST` unset at launch.
  The service used automatic `glibc.malloc.hugetlb=1` and 14,400 s idle.
  Cool between requests. Take the first five-second window with no new
  core throttles, one-minute load below 3 and TSKN at most 48 °C at its end.
- Direct ran three passes in fixture order. Use GNU time elapsed and peak
  KiB × 1,024, with `perf stat` around GNU time for total instructions
  (100% counter coverage). Only wall time uses medians.
- One private service loaded separately with an untimed `--type` at
  `src/lib/git/client.ts:58:14`. Run forward then reverse. Time from just
  before client launch to the last nonempty stdout read on a monotonic clock.
  Reset service HWM per request and sample at client exit and +5, +8
  and +10 s. Peak was
  6,909,140,992 bytes. Use the larger RSS at +8 and +10 s for settling.
  These short samples cannot establish long-term retention. CPU seconds
  came from ticks without raw deltas. The owner observed successful teardown
  and a later check found the PID absent. No separate final assertion
  receipt or exact stop latency is available.

Throttle counts rose during every trial. Shared counters cannot isolate
interference. Cooldowns between requests preclude a sustained throughput
estimate. All 12 [loaded T30-9 warm requests](value-flow-t30-9-evidence.md#warm-service)
on the accepted algorithm missed 30 s and some exceeded 60 s. The owner
revisited the [watchdog budget](value-flow-budget-evidence.md) and retained
the shared defaults of 120,000 ms and 8,192 MiB. The 30 s warm goal
leaves client waits and service behavior unchanged. On 16 GiB run one
value-flow request at a time across services and allow cleanup.

## Limits and local receipts

[P1a is fixed](flow-plan.md#p1a-generic-instantiation-of-keyof-unions-2026-12-12).
The user deferred P1b secondary diagnostics. [Historical N8c failures](flow-pre-d-investigation.md#existing-transport-check-only)
remain unverified. The [model](flow-design.md#examined-universe) retains
[O1 imprecisions](flow-plan.md#o1-lost-flow-obligations-closed-accepted-ones-recorded)
and [V4p assumptions](flow-plan.md#v4p-property-access-under-the-adopted-assumptions).
A computed accessor can be missed even in a complete answer. A slot keeps
its first 256 distinct non-marker values. On overflow a located
`too_many_values` unknown propagates, retained values keep flowing and
rejected objects and functions escape. Flows through the full slot are
partial. See [overflow behavior](value-flow-t30-10-evidence.md#what-256-changes).

Supplementary records are local to this worktree under `.cc/temp/`.
The saved checkers read their bundles with `python3 -B verify.py` in
`d-semantic/`, `d-native/` and `d-value/`. From the worktree root use
`python3 -B .cc/temp/d-recheck/verify.py --require-pass` for strict coverage.

- `d-rust/`, `d-harness/runs.tsv`, `d-recheck/ledger.json` and batch
  receipts record the suites. `perf-investigation/d-recheck-owner/` holds
  final format and lint. See `d-oracle/` and `d-isolation/` for repairs and
  `perf-investigation/d-final-pins.sha256` for report hashes.
- `d-native/registered/` and `d-native/q5/q5-d-4f62216/` hold the reports
  and Q5 streams. See `d-native/record.md` for baseline provenance.
- `d-value/direct/`, `d-value/verification.txt` and
  `d-value/saved/.cc/temp/perf-investigation/` hold direct receipts,
  comparisons, the `post-t30-9-*` answers and `t309-warm-9a/` trials.
  The collectors are local scratch tools.
