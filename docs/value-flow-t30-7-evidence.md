# T30-7 · Skip empty key escapes

2026-12-13 · [Flow plan](flow-plan.md)

On `module-const`, direct instructions fell by 1.483 G total
and 1.546 G user. Warm time to last byte averaged **34.278 s
on P1a and 33.595 s on T30-7** (-0.682 s). The candidate finished
sooner in 9 of 12 pairs. P1a met 30 s in 0 of 12 trials and the
candidate in **1 of 12**. All memory and instruction gates passed.

The 30 s target remains open. Only the first `class-returns` trial met it.
Candidate times spanned 29.948–35.205 s. Changes use unrounded times.
The largest warm slowdown was 3.470 s on the first `factory-deps` pair.
The second pair on that root went the other way. Both `module-const`
pairs finished sooner on the candidate. No threshold required an owner ruling.

This shared Linux host had competing workloads. Two pairs per root cannot establish a
quiet-machine result or separate a small timing effect from contention.
The owner retains the final timing decision and independent upstream sweep.

## Why the guard is safe

A known name cannot distinguish `o.x` from `o["x"]`. Only the latter
evaluates a key. Fact collection finishes all operand maps before
`Solver::allocate`. The two runtime writers cover pending names and
enum reverse mappings. The other writers record the left operand of
public `in` and the evaluated slot of a literal element key.

`PropertyStates::new` fills the existing vector in reverse lookup
priority, with runtime keys last. The new `Operand` variant carries a
slot for the two non-runtime sources. Pending, resolved and wide states
still use the runtime map. Slots may gain values or conversion returns
later. Only the presence of the slot is fixed. The negative case follows
tsz's distinction between known absence and an unindexed lookup
(`../perf-investigation/t30-5-tsz.md`). The solver appends protocol and
iteration reads, ordinary conversion, copy and resolution reads, and
exact children. No late operation adds a new operand map entry. A child
keeps its written ID through parent widening.

`Solver::key_operand` supplies the same written ID and slot to key escapes
and enumeration. In the external lookup branch the solver now asks for
that pair before recording `OwnerRead::KeyEscape`. It still uses the exact
operation for the watch and escape step, the written operation for the
boundary, and `key_value_slot` for primitives and conversion results.
The guard skips only this owner part. The full-slot marker exclusion,
membership restriction on inherited effects, per-receiver transfers,
checked watch keys, and control ticks are unchanged.

## Work on module-const

Two disposable builds with the solution digest and T30-6 trace hooks ran
the frozen request. Both reproduced exit 1, full JSON and both reference
digests. The head probe (`runs/counters`) and `model.cpp` confirmed the
earlier study. The candidate probe (`runs/reference`) checked the new
operand lookup against the original three maps on each call, on the
incoming and resolved operations at every access, and on all 807,593
properties after solving. `verify.cpp` compared all 5,206,911 trace records
in order, including IDs, outcomes, owner decisions and replay sources.
It ignored timers, clock counts and owner-map capacity changes and
removed just the predicted empty key checks from the head records.
The metadata files matched byte for byte.

| Written operand | Access attempts | Retained trap checks |
| --- | --- | --- |
| None | 4,445,861 | 0 |
| Runtime | 299,031 | 182,980 |
| Membership | 18,459 | 9,427 |
| Literal element | 443,560 | 296,026 |

Of 2,157,425 eliminated checks, 1,730,313 ran the empty operation and
427,112 found a previous record. The caught subset had 382,007
checks under T30-6's first-arrival labeling. It overlaps the total.
All 488,433 checks with operands retained their decisions, including
49,493 entering as children and 5,441 redirected to children.
Of these 488,433 checks, 171,356 ran and 317,077 were duplicates.
The lookups themselves still ran.

### Setup and space

Initialization visited 11,682 literal entries (map capacity 14,336)
and 487 memberships in addition to the existing 3,831 runtime
entries. One instrumented sample measured 91,567 ns for the extra loops.
This is a setup observation only. All release measurements include setup.
The proposed separate presence table was unnecessary. Both enum layouts
measure 16 bytes (`layout.log`). The existing vector started with
482,876 collected properties and capacity 504,308, ending at capacity
1,008,616 (16,137,856 bytes). Added vector storage was zero.

The owner map ended with 3,793,335 versus 2,068,762 records.
Key records fell from 1,852,980 to 128,407, exactly 1,724,573 fewer distinct
pairs. Reported capacity fell from 7,340,032 to 3,670,016. At 16 bytes
per key/value tuple, with 7/8 load and one control byte per bucket, that
capacity step corresponds to about 71.3 MB of table storage.
The estimate excludes allocator rounding and transient growth. The RSS
measurements below cover the process. The earlier 0.25–0.40 CPU second
estimate was a hypothesis. Probe timings include instrumentation and
competing builds, so they do not establish the release saving.

## Release measurements

`cost.py` adapts T30-6's runner. Each adjacent pair used one frozen request.
The prefix in each table expands to `runs/<prefix>-head` and
`runs/<prefix>-after`. H denotes the owner's uninstrumented P1a release
and C the new release. Δ is C minus H. All times to last byte use the
monotonic clock from before client or wrapper launch to the last nonempty
stdout read. EOF and exit are separate in `receipt.json`.

### Warm service

Each release had a private service loaded by a cold type request. The runner
checked executable identity, service tunable, build, generation and PID.
Each root ran twice per service. The first release alternated by root and
reversed in round two. `runs/<release>-status.json` and
`runs/<release>-end.json` bracket the trials. Both services were stopped
after the measurements. Their lock directories are archived under
`service-locks/`.

| Release | Service PID | Build | Directory |
| --- | --- | --- | --- |
| head | 864572 | 18f0b51d3e5b02a4-3d1dd1 | .cc/f7h |
| after | 864593 | 18f0b84dcbadc704-a9f48 | .cc/f7a |

The runner resets VmHWM before each request to measure peak RSS.
Immediate RSS is sampled just after client exit. The runner waits for cleanup between trials,
recording RSS at 5, 8 and 10 seconds from the last byte. Settled is the
larger of the latter two. The highest settled readings were 2,351,546,368 and
2,342,076,416 bytes, both within 5,071,266,816 bytes. Maximum peaks were
6,976,618,496 and 6,887,239,680 bytes. The largest paired
peak change was -68.4 MB.

| Prefix | First | Last byte s H / C | Δ s | CPU s H / C | Peak MiB H / C | Immediate MiB H / C | Settled MiB H / C |
| --- | --- | --- | --- | --- | --- | --- | --- |
| warm-1-observe-target | H | 33.048 / 33.864 | 0.816 | 39.420 / 41.280 | 6570.6 / 6446.1 | 6514.9 / 6415.2 | 2099.8 / 2099.2 |
| warm-1-gateway-returns | C | 34.471 / 34.099 | -0.372 | 40.900 / 40.380 | 6560.5 / 6473.6 | 6553.8 / 6473.6 | 2133.6 / 2161.3 |
| warm-1-predicate-mode | H | 33.745 / 33.363 | -0.382 | 39.980 / 39.600 | 6587.6 / 6514.5 | 6581.8 / 6514.5 | 2165.8 / 2171.2 |
| warm-1-factory-deps | C | 31.448 / 34.918 | 3.470 | 38.020 / 41.350 | 6590.6 / 6525.4 | 6577.7 / 6525.4 | 2168.6 / 2219.4 |
| warm-1-class-returns | H | 30.570 / 29.948 | -0.622 | 36.510 / 35.880 | 6626.1 / 6537.1 | 6602.7 / 6537.1 | 2177.5 / 2208.0 |
| warm-1-module-const | C | 36.240 / 31.711 | -4.528 | 42.740 / 37.810 | 6617.8 / 6537.5 | 6613.7 / 6537.5 | 2199.4 / 2192.9 |
| warm-2-observe-target | C | 34.468 / 33.937 | -0.531 | 40.690 / 40.390 | 6622.3 / 6539.6 | 6599.2 / 6539.6 | 2237.3 / 2196.0 |
| warm-2-gateway-returns | H | 35.997 / 34.512 | -1.485 | 42.720 / 40.720 | 6633.4 / 6549.7 | 6604.4 / 6538.3 | 2242.6 / 2199.1 |
| warm-2-predicate-mode | C | 34.572 / 35.205 | 0.633 | 40.820 / 42.050 | 6611.4 / 6536.6 | 6605.4 / 6536.6 | 2187.4 / 2193.5 |
| warm-2-factory-deps | H | 35.925 / 33.339 | -2.586 | 42.180 / 39.720 | 6631.1 / 6541.6 | 6625.4 / 6541.6 | 2219.6 / 2233.6 |
| warm-2-class-returns | C | 36.090 / 33.888 | -2.203 | 42.930 / 40.320 | 6648.4 / 6561.9 | 6627.9 / 6561.9 | 2223.7 / 2212.2 |
| warm-2-module-const | H | 34.760 / 34.361 | -0.399 | 41.180 / 40.940 | 6653.4 / 6568.2 | 6634.9 / 6568.2 | 2237.5 / 2220.4 |

Mean service CPU went from 40.674 to 40.037 s (-0.637 s). This sums user and
system ticks from the service's `/proc/<pid>/stat`, starting before the
client launch and ending just after client exit. It can include the start
of cleanup. It excludes work after the sample.

### Direct release

One pair per root, with order alternating. `perf stat` launched GNU time
and the command together. Instructions include that small wrapper and all
threads from launch. Both counters ran for the full interval. GNU time
reports CLI wall time through exit, user and system CPU (summed below)
and maximum RSS in KiB. The last-byte column includes wrapper startup.
See `perf` and `time` in each run directory.

| Prefix | First | All G H / C | User G H / C | Wall s H / C | Last byte s H / C | CPU s H / C | Peak MiB H / C |
| --- | --- | --- | --- | --- | --- | --- | --- |
| direct-1-module-const | H | 295.408 / 293.925 | 285.305 / 283.759 | 42.330 / 40.170 | 42.138 / 39.957 | 58.860 / 54.360 | 6243.3 / 6170.3 |
| direct-1-class-returns | C | 295.383 / 293.834 | 285.356 / 283.760 | 41.060 / 41.850 | 40.840 / 41.644 | 56.100 / 56.480 | 6231.8 / 6159.5 |
| direct-1-factory-deps | H | 295.358 / 293.586 | 285.285 / 283.594 | 41.500 / 40.380 | 41.291 / 40.167 | 55.900 / 54.810 | 6232.2 / 6165.7 |
| direct-1-predicate-mode | C | 295.264 / 293.723 | 285.270 / 283.568 | 42.510 / 40.280 | 42.271 / 40.069 | 58.160 / 56.040 | 6248.2 / 6167.7 |
| direct-1-gateway-returns | H | 295.488 / 293.606 | 285.251 / 283.634 | 41.390 / 41.380 | 41.177 / 41.173 | 55.690 / 57.290 | 6233.2 / 6169.2 |
| direct-1-observe-target | C | 295.484 / 293.544 | 285.237 / 283.584 | 42.660 / 40.320 | 42.439 / 40.100 | 59.610 / 54.390 | 6279.0 / 6174.4 |

Mean direct CPU went from 57.387 to 55.562 s (-1.825 s). Mean direct time to
last byte went from 41.692 to 40.518 s (-1.174 s). Both instruction
counters fell on all six roots.
Mean counts were 295.397 → 293.703 G total and
285.284 → 283.650 G user.
On `module-const` the reductions were 1.483 G total
and 1.546 G user. The largest direct instruction count
was 295.488 G. The largest peaks were
6,584,037,376 and 6,474,346,496 bytes. The largest paired peak change was
-67.1 MB. Both builds stayed within
350 G instructions and 7.9 GB. Neither mode crossed the 300 MB increase
threshold.

### Machine state

The one-minute load average was 2.18–7.42. Package temperatures were
95–100 °C. Values below are snapshots immediately before launch.
MHz is the rounded mean across logical CPUs in `/proc/cpuinfo`. It cannot
establish a worker's clock while executing. Each receipt also records a
post-request snapshot. No warm clock was inferred from counters.

| Prefix | Load H / C | Package °C H / C | Mean MHz H / C |
| --- | --- | --- | --- |
| warm-1-observe-target | 3.38 / 2.98 | 100 / 99 | 3893 / 2959 |
| warm-1-gateway-returns | 2.75 / 2.79 | 100 / 99 | 2525 / 2385 |
| warm-1-predicate-mode | 2.98 / 2.83 | 99 / 100 | 1985 / 2188 |
| warm-1-factory-deps | 2.72 / 2.69 | 98 / 100 | 1530 / 2361 |
| warm-1-class-returns | 2.53 / 2.4 | 100 / 99 | 2197 / 1612 |
| warm-1-module-const | 2.43 / 2.45 | 100 / 100 | 1575 / 2211 |
| warm-2-observe-target | 2.28 / 2.34 | 100 / 98 | 2398 / 2603 |
| warm-2-gateway-returns | 2.33 / 2.75 | 99 / 100 | 2766 / 2393 |
| warm-2-predicate-mode | 3.02 / 2.95 | 100 / 100 | 1800 / 1796 |
| warm-2-factory-deps | 2.84 / 2.85 | 100 / 100 | 2433 / 2998 |
| warm-2-class-returns | 2.42 / 2.54 | 100 / 100 | 2390 / 3073 |
| warm-2-module-const | 2.47 / 2.18 | 99 / 100 | 1801 / 1806 |
| direct-1-module-const | 7.42 / 5.12 | 95 / 100 | 2681 / 2827 |
| direct-1-class-returns | 3.68 / 4.46 | 100 / 100 | 2211 / 2162 |
| direct-1-factory-deps | 3.09 / 2.8 | 100 / 100 | 1994 / 1763 |
| direct-1-predicate-mode | 2.87 / 2.59 | 99 / 100 | 1389 / 2786 |
| direct-1-gateway-returns | 2.95 / 2.78 | 100 / 100 | 2394 / 2545 |
| direct-1-observe-target | 3.15 / 3.12 | 100 / 100 | 2158 / 1996 |

## Answer identity

The start commit was `25c4c7adc5585d27709da72fe471498c94fba9db`, tree
`8a40709c16f467dcbb7adff3c5f69ae7446cc56b`. All 1,010 supplied
source hashes and the owner's adjacent P1a release checksum matched.
The only production change between T30-6 and P1a was
`evaluation/generics.rs`. The table covers all six frozen requests
with `--limit all`. Every release, service and digest run reproduced
the corresponding `../perf-investigation/post-p1a-<root>/stdout.json`
bytes and reference exit. The check also matched the recorded outcome,
error, results and unknowns in `../v7b/corpus-answers`. The configuration
and selected file hashes matched the request manifest.

Both solution digests matched `../t30-6/runs/digest-<root>-after/stderr`
including all components and counts, ignoring only each trailing time.
The table shows the two aggregate hashes. Full lines are in
`runs/digest-<root>-after/stderr`.

| Root | Outcome, results, unknowns | Exit | Solve | End | Full stdout SHA-256 |
| --- | --- | --- | --- | --- | --- |
| observe-target | complete 3 0 | 0 | e77368a02f009acf | e77368a02f009acf | f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea |
| gateway-returns | complete 10 0 | 0 | aeb0a879fd73191e | aeb0a879fd73191e | a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4 |
| predicate-mode | partial 0 1 | 1 | 177775a81263dbbb | 177775a81263dbbb | 2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751 |
| factory-deps | complete 7 0 | 0 | 2f0da80b2fd01b74 | 2f0da80b2fd01b74 | b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da |
| class-returns | partial 37 228 | 1 | 99ec90d9435df8e8 | 6ea9714440162356 | 18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41 |
| module-const | partial 36 228 | 1 | aa6a3dedb413c669 | aa6a3dedb413c669 | 6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea |

The unchanged token driver used both directions and `--limit all` for
4,609 v4d and 372 v4e1 tokens from `../t30-4/`. All 9,962 JSONL records
matched `../t30-6/token-after/` byte for byte, including statuses.

| Sample | Records | SHA-256 |
| --- | --- | --- |
| v4d-part1 | 4610 | 5f30961c50ee0a57983296a45ee83b5584acf94f0562f19b9867c8124a21dc3d |
| v4d-part2 | 4608 | bbeac95ef28ddbf5f7529ad681ed913066b8869cc40aa876c8fc48f7cb2d7857 |
| v4e1 | 744 | 742cf0936241fd87cbb5b0b38c01106e449208b2b6a62c0414d46451a5fb4d0f |

## Regression checks

On the measured snapshot, all 7 property-state tests, 30 located boundary tests and
99 located deferral tests passed. The public queries cover
escaped prototypes, get, set, membership, conversion hooks and key
enumeration. A direct external read test checks the returned external
value for dot, element and late reads. Only the element gets an owner
record and its key escapes at that read. The widening test retains the
exact child through relinking and checks that both written key values
reach the trap at the read only after escape.

On a disposable copy the control passed. Adding a redundant record
failed the dot check (`defect-empty.log`). Losing the operand on a
child of a wide parent failed the written-slot check (`defect-lost.log`).
Suppressing just that child's trap on replay left zero exits instead
of one (`defect-replay.log`). An inherited candidate can send the
receiver out and let the wide parent supply the same exit. The test
isolates a receiver visited only by the child to prevent that masking.

After discarding disposable build directories the registered Rust suite
ran alone, followed by the harness scoped to `tools/value-flow-oracle.test.mjs`.
The harness ran 37 of 37 and skipped none. Rust reported these three skips.

- folded_case_extensions_follow_the_file_system_case_policy — the file system is case-sensitive, so `.TSX` is unsupported input
- declaration_files_are_named_by_their_exact_spelling — case-sensitive file system
- input_extensions_follow_the_file_system_case_policy — case-sensitive file system

## Lint correction and reuse of measurements

The initial lint check rejected the unordered iteration over
`graph.key_operands`. The corrected source adds `clippy::iter_over_hash_type`
to that loop's existing allowance in `PropertyStates::new` and explains
why each key writes independently to its preallocated index. Membership
and runtime passes follow in fixed order. Hash order affects no graph
events, queued work or ID allocation. The module-wide lints remain in force.

Owner decision 1 authorized reuse of the measured suite, oracle, answer,
digest and performance results after verifying the exact source difference.
`lint-repair/check.py` checked all 1,378 inputs at that stage against
`lint-repair/final.sha256`. It reverses just the specified local attribute
in memory, compares the file byte for byte with the saved measured
`property_state.rs`, and reproduces the original `final.sha256` exactly.
All 1,377 other inputs match unchanged. The diff and verification output
are in `lint-repair/attribute.diff` and `lint-repair/check.log`.

The registered full lint check passed on the lint-corrected snapshot.
The full Rust suite and oracle receipts refer to the measured snapshot.

## Conversion hook regression

The added row 36 test selects the string `"converted-probe"` returned by
`Symbol.toPrimitive` and queries its sinks. It finds `external_code` at
`main.ts:4 receiver[key]` for the external receiver only. The local
receiver never escapes. The raw key object must also have no sink at
that access. This catches forwarding the object even if escaping its
stored hook would expose the returned string indirectly.

The first assertion expected only one boundary. Conversion can also
report a separate boundary at `main.ts:4 key`. The final test checks
the element access specifically. The initial receipt is preserved in
`hook-test/initial/test.log`. The registered boundary target then
passed all 31 tests with zero skips, recorded separately below.

`hook-test/check.py` verified all 1,378 final inputs. Removing the one
new test restored the previous integration file byte for byte and
reproduced `lint-repair/final.sha256`. All 1,377 other inputs, including
every production file, matched unchanged. The verifier also repeats the
lint-to-measured comparison above. See `hook-test/added.diff` and
`hook-test/check.log`. Under owner decision 2 the full suite, oracle,
digests and performance results are reused. The owner will independently
build and compare the accepted release.

| Check | Command Center run | Receipt | SHA-256 |
| --- | --- | --- | --- |
| test | vrun-24f40a68-9f8d-4faa-b21d-d9090f3085ed | test.log | 2a60867dfb049e6e14cda7a2de325f03ea804874e1a6597cfa501f169b7940da |
| oracle | vrun-8595e254-972c-4caf-ab4d-380988b10c40 | oracle.log | d282d0936ae7d858cc8186fa466c477dae0fee43a6a411e93a66ea232263c65f |
| lint | vrun-5a2e0f19-bb1b-411e-9e10-0325c21eea0f | lint-repair/lint.log | c5cc3fb247904bdf77e4ae4695c96c4dfdead691acc1166a5bcfc3fbfa7b535d |
| boundary target | vrun-426c6813-fc6d-434b-b5c2-d77b0894d307 | hook-test/test.log | 429e792b5190a9274bc97778760ef9efed60186911610a22421950fcf707187c |

## Reproduction and provenance

All relative artifact paths use `.cc/temp/t30-7/`. The probe and release
sources are separate. The release builds used the normal Cargo release
profile. Only the identity build enabled `solution-digest` among the
release comparisons. The runner set `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`
with Linux transparent huge pages on `madvise`, a memory watchdog limit
of 14,000 MiB (`TSPARSE_MAX_MEMORY_MB=14000`) and a 600,000 ms timeout. It checked the live executable and tunable via
`/proc` and verified generation 1, PID and build after every warm trial.

`proof.py` rechecks sources, full receipts, trial order, thresholds
and byte comparisons. `compose.py` generates both this report and the
plan entry from those checks, `studytext.py` and `costtext.py`.
`product.sha256` excludes only the edited test module from the measured
source manifest `final.sha256`. Its inputs stayed fixed through builds and checks.
`machine.log` records the build and runner hashes. The original
`delivery.sha256` is preserved, with prior script and document versions in
`lint-repair/measured/`. The lint-corrected delivery manifest remains
in `lint-repair/delivery.sha256`, with the previous report and generators
in `hook-test/lint-snapshot/`. The current `hook-test/delivery.sha256`
covers all three source manifests, receipts, scripts and documents.

| Artifact | SHA-256 |
| --- | --- |
| Start manifest | 2b61cd08ca550b3897b62489e76ed95f4a3240b49b0c4b166103f7815679a3fe |
| Production build inputs and unchanged tests | 6e028c4a0e5aabc17823ed575c243b13e8b576ee987d4cb2e3a1707ce74587c9 |
| Measured sources including focused tests | 595d0684a5af072a5ce50aac9e0a0497c75d9d6822ab35ca3df4697c47ffdcf3 |
| P1a release | 857621db975fdd7d01a3e06f53117058a9ee7911fe397098a151c04dc2cc6342 |
| Measured T30-7 release | 5ada898de5ad305a759b37d1f0f0656b42a02bc56bc3ccd6a13f0a83d9745e48 |
| Measured T30-7 solution digest | 3b378315b998e1e04e2e16a9cad2a8630270d7511c8aa3c8420b0818343adb69 |
| Frozen requests | 5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c |
| Lint-corrected sources including focused tests | af173da8c323caa5d10bbf500f192ee5eed641a235204430ae9abb0ee68cf625 |
| Final sources with the conversion test | 68562b943c70564bfd241f03c897280976e75b5f9a63c4243a1c919ff07badf4 |
