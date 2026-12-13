# T30-4 · Value flow replies before cleanup

2026-12-12. The baseline is `5d0f839d3e455b992ef75c414789392cc56c9ec1`. The comparison uses the shipped
release profile. All local receipt paths below are relative to
`.cc/temp/t30-4/`. Run `python3 compose.py` there to verify the source,
hashes, runs and comparisons and regenerate this report and the plan entry.

## Warm service result

Mean time to the last byte was **34.436 s on head and 31.996 s on the candidate**.
The mean paired difference was -2.440 s and the median was
-2.341 s. The candidate answered sooner in 12 of 12 pairs.
The largest peaks were 7,000,891,392 and 7,079,882,752 bytes respectively.
The candidate met the 30 s gate in **0 of 12** warm requests.
These are wall times under the load shown below, on an i9-9980HK
running Linux 6.8 and glibc 2.39 (`machine.log`). Cleanup still uses
CPU on the service. A client that immediately sends more work can
pay for the preceding drop. In the back-to-back test below, the
immediate type query took 2.274 s on the candidate.

## Head first

`marker-patch.py` instrumented a copy of the head (`head-src/`,
`marker-src/`, `marker-vs-head.diff`). `first.sh` ran `phases.py`, first
on one service warmed by a type request and then directly. Each row is
one request with `--limit all`. See `phases.log` for load, temperature,
clock and outcomes and `runs/<row>-marks.txt` for monotonic nanoseconds.
All four answers equal the corresponding plain head bytes. All columns
after the run name are milliseconds.

| Run | Solver drop | Root setup and search | Assemble | Graph drop | Other facts | Source | Joins | Session return to write | Search end to write | Search end to last byte |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| warm/module-const-1 | 1391.123 | 538.945 | 0.111 | 4177.474 | 574.349 | 0.048 | 0.337 | 0.718 | 4753.037 | 4758.253 |
| warm/observe-target-1 | 1369.184 | 276.681 | 0.233 | 4497.312 | 537.218 | 0.046 | 0.718 | 0.180 | 5035.706 | 5035.986 |
| direct/module-const-1 | 478.582 | 174.936 | 0.081 | 1249.459 | 149.436 | 0.038 | 0.682 | 0.800 | 1400.496 | 1400.344 |
| direct/observe-target-1 | 472.854 | 90.641 | 0.098 | 1262.571 | 159.329 | 0.039 | 0.581 | 0.160 | 1422.778 | 1422.826 |

The solver was already freed **before** root setup and witness search.
The graph interval starts after answer assembly. The other facts column
includes the small selection and location locals still in scope. Source
is the request’s syntax reader. The joins column includes the semantic
worker’s final check and the session’s answering thread. The warm session keeps its
generation. The direct CLI already left the one-shot session to process
exit. Write means the service socket flush or return from direct delivery
after flush. The pipe reader can timestamp the last byte slightly before
the writer records that return. The marker intervals include marker I/O.
`phase-table.py` also separates the two joins, watchdog and write in
`table.txt`. The marker runs crossed a change in machine conditions.
The one-minute load was 4.63–5.15 before the two warm runs and
3.33–3.75 before the direct runs. The cost comparison below
uses fresh pairs of plain builds.

## Ownership and failure handling

The measurement supported the scoped callback proposed in V7h. No owner
decision beyond the requested change was necessary. The library never
hands out the storage. There is no extra compilation of library sources
or CLI entry in the library.

* A private attempt owns the solver and facts, including the graph, from
  before population. The solver is installed before fallible initialization
  and propagation. The worker borrows that storage, so a failed operation
  or a caught semantic panic can return a failure with its bulk storage
  still held. A stale attempt is dropped before reload or retry.
* `ProjectSession::execute_then` delivers the validated result once and
  drops the storage before returning. Ordinary session execution uses the
  identity callback. The watchdog stops and joins before any normal output.
  The service flushes and ends the socket’s write side, giving the client
  EOF. The serving thread then performs cleanup. A write error still goes
  through cleanup. A panic after delivery is reported on service stderr
  through the same failure route as a release-thread startup failure.
  A foreground supervisor can capture that stream. The auto-start
  launcher redirects it to the null device as for other service errors.
  Earlier panics propagate. Rust destructors here have no error return.
* `Answered::after` still selects the V8b release. The release thread
  receives the request after the drop and handles the load marks as before.
  A following connection can queue, but cannot start its watchdog,
  validation, load or analysis until the drop finishes. The allocator
  trim can still overlap. Direct value flow exits with the delivered
  status after flushing or reporting a write failure. The OS reclaims the
  one-shot heap. No library caller exits.

## Identity

`reuse.sh` checked the clean head against the final T30-3 source manifest
and checked both existing binary hashes against its build receipts
(`reuse.log`). The head and candidate binaries thus name the very same
bundled library directory. `build.sh` built the marker and both candidate
binaries. `final-build.log` and `machine.log` record the builds and hashes.
The release target directories were removed. The binary copies remain.

| Binary | SHA-256 |
| --- | --- |
| marker-tsparse | 13889080ee055d0372ea8f43dae71f1caf7214530572e42b4e563878a281cace |
| head-tsparse | 142d7e1ca0bd9fa134cc2a91ce09db119b14d0a87505c3566494de00b5693b2c |
| head-digest-tsparse | a326c4e614e41129f9a059e13a01bf20ec4dcf759994f94c18d20e2e488078bb |
| after-tsparse | a4b5e5e4a3cde2b8bb9b698a34d6d09dd9ef0373b7f3735374c03ff8a068a687 |
| after-digest-tsparse | 2be7b7bbc27d3a9d42c4a85f35b8e4dcdc44380e2877b4494c258234feb1017f |

The binaries, identity comparisons and timings refer to the measured
revision. `source.sh` checked its diff and hashes for source, tests,
Cargo.toml and build.rs (`checks.log`). The first manifest and patch
remain in `after.sha256` and `candidate.diff`.

| Receipt | SHA-256 |
| --- | --- |
| head.sha256 | 902444ff5de78cdbd1ffd50c324d0a26bda47d4af12ddaed8cd19c3b08436a7c |
| after.sha256 | 09ca957227056eaced6f92cd888d8a05cff23aaa321f18b5f5e0771e9e08e4bd |
| candidate.diff | 10e5df4f9b5abd2fc7c218a124c228c6f2dcd4503642fca5807d424e5bb0f8b8 |
| marker-vs-head.diff | e082af121cbdc73bc2577de5d4749134a73e344ed1a4b492bf7385e9c63f2841 |

**SAME as recorded** for all six roots. `phases.py` compares outcome,
error, sorted result kinds and locations, and sorted unknown reasons,
locations and messages against the accepted V7b records. The generator
also compares the full stdout bytes across every route, repetition, binary
and digest run for a root. Exit status is 0 for complete and 1 for partial.

`identity.py` uses separate direct builds with `solution-digest` and
`TSPARSE_VALUE_FLOW_DIGEST=1`. Both complete digest lines match across
builds after removing elapsed time, including component hashes and counts.
These identity runs are excluded from timing. See `identity.log` and
`runs/digest-<root>-<head|after>/stderr`. The class root adds a view
between the two measurements on both builds.

| Root | Outcome, results, unknowns | After solve | Request end | Answer SHA-256 |
| --- | --- | --- | --- | --- |
| observe-target | complete 3 0 | e77368a02f009acf | e77368a02f009acf | f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea |
| gateway-returns | complete 10 0 | aeb0a879fd73191e | aeb0a879fd73191e | a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4 |
| predicate-mode | partial 0 1 | 177775a81263dbbb | 177775a81263dbbb | 2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751 |
| factory-deps | complete 7 0 | 2f0da80b2fd01b74 | 2f0da80b2fd01b74 | b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da |
| class-returns | partial 37 228 | 99ec90d9435df8e8 | 6ea9714440162356 | 18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41 |
| module-const | partial 36 228 | aa6a3dedb413c669 | aa6a3dedb413c669 | 6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea |

`tokens.sh` ran both directions with `--limit all` on the V4d and V4e-1
samples. It extracted the removed fixture into scratch and redirected
only that fixture’s directory in the sample list. All 9,962 exit and
stdout records match byte for byte without path substitution in output.
See `tokens.log` and `token-<head|after>/<part>.jsonl`.

| Part | Records on each side | Shared SHA-256 |
| --- | --- | --- |
| v4d-part1 | 4610 | 5f30961c50ee0a57983296a45ee83b5584acf94f0562f19b9867c8124a21dc3d |
| v4d-part2 | 4608 | bbeac95ef28ddbf5f7529ad681ed913066b8869cc40aa876c8fc48f7cb2d7857 |
| v4e1 | 744 | 742cf0936241fd87cbb5b0b38c01106e449208b2b6a62c0414d46451a5fb4d0f |

## Interleaved cost

`timed.sh` ran the script preserved as `cost-measured.py`.
See `warm.log` and `direct1.log` (both direct
rounds). Each prefix below expands to
`runs/<prefix>-head/` and `runs/<prefix>-after/`. Each directory contains
`receipt.json`, `answer.json`, `stderr` and `perf`. H is head, C is the
candidate (`after`). Each adjacent pair uses the same root. The order
alternates by root and reverses in the second round. Warm service used
one private service per build, each loaded with a cold type request
before timing. See `runs/head-status.json`, `runs/after-status.json`
and `warm.log`. Both services used transparent huge pages enabled with
`GLIBC_TUNABLES=glibc.malloc.hugetlb=1`, also set on every direct run.
The query limits were 600,000 ms and 14,000 MiB on both sides.
Each request used `--limit all` and the recorded direction and selection.

Time runs from just before client launch to the last stdout chunk
received on a pipe (monotonic clock). EOF and exit are recorded separately.
Load is the one-minute load before launch. CPU MHz is a snapshot just
before launch, the rounded mean across logical CPUs from `/proc/cpuinfo`
(`before.mhz` in each receipt). It describes the machine at that instant.
It cannot establish the frequency of workers during the request. Across
the pairs, load was 1.98–3.73 and the snapshots ranged
from 1344 to 4106 MHz. Package temperatures were
99 to 100 °C.

The original runner attached perf after starting each client, so it
could miss threads created by the warm service. In the following runs,
the time covered by the counter was shorter than process-wide user CPU
time. Dividing the partial cycle count by that CPU time understated the
clock. All tables now use independent CPU snapshots. The revised runner
(`cost.py`) uses those snapshots and omits perf. Every wall and RSS pair
is preserved without filtering, adjustment or reruns.

| Run | Perf counter time (s) | Process user time (s) |
| --- | --- | --- |
| warm-1-class-returns-head | 33.57 | 38.37 |
| warm-1-module-const-head | 33.06 | 37.74 |
| warm-2-module-const-head | 35.22 | 40.58 |

Peak RSS is the service’s VmHWM reset before each
request or direct wait4 maximum RSS, converted from KiB. Service RSS was
sampled at 5, 8 and 10 seconds after receipt, with the latter two used
for settled memory. The largest sample across all three times was
2,488,295,424 bytes. The settled maxima were **2,488,295,424
bytes on head and 2,380,259,328 bytes on the candidate**, both below
5,071,266,816 bytes.

### Warm service

| Run prefix | First | Seconds H / C | C − H (s) | Load H / C | CPU MHz H / C | Peak MiB H / C | 10 s MiB H / C |
| --- | --- | --- | --- | --- | --- | --- | --- |
| warm-1-observe-target | H | 35.275 / 31.623 | -3.651 | 3.0 / 2.55 | 1568 / 2203 | 6533.3 / 6604.2 | 2132.9 / 2078.8 |
| warm-1-gateway-returns | C | 33.162 / 32.812 | -0.350 | 2.25 / 2.37 | 2292 / 1844 | 6548.3 / 6631.1 | 2157.3 / 2103.4 |
| warm-1-predicate-mode | H | 33.917 / 31.574 | -2.343 | 2.05 / 2.03 | 2418 / 2074 | 6585.4 / 6654.3 | 2198.2 / 2107.2 |
| warm-1-factory-deps | C | 34.128 / 32.520 | -1.608 | 2.03 / 1.98 | 2292 / 3951 | 6641.3 / 6701.1 | 2243.8 / 2166.4 |
| warm-1-class-returns | H | 33.544 / 31.206 | -2.338 | 2.27 / 2.33 | 1853 / 2049 | 6641.4 / 6682.9 | 2244.6 / 2142.6 |
| warm-1-module-const | C | 33.047 / 32.299 | -0.748 | 2.12 / 2.23 | 2077 / 1638 | 6637.2 / 6708.9 | 2226.2 / 2146.0 |
| warm-2-observe-target | C | 36.810 / 31.303 | -5.507 | 2.49 / 2.44 | 1644 / 1653 | 6618.8 / 6680.6 | 2223.2 / 2144.1 |
| warm-2-gateway-returns | H | 35.717 / 33.660 | -2.058 | 2.55 / 2.16 | 2287 / 1769 | 6621.1 / 6692.9 | 2249.0 / 2174.6 |
| warm-2-predicate-mode | C | 34.579 / 31.758 | -2.822 | 2.22 / 2.35 | 1863 / 4106 | 6669.2 / 6733.0 | 2287.5 / 2193.2 |
| warm-2-factory-deps | H | 33.610 / 31.557 | -2.053 | 2.31 / 2.19 | 4087 / 3812 | 6668.4 / 6744.0 | 2282.2 / 2230.4 |
| warm-2-class-returns | C | 34.253 / 31.304 | -2.948 | 2.21 / 2.16 | 3940 / 3718 | 6676.6 / 6730.9 | 2281.7 / 2199.3 |
| warm-2-module-const | H | 35.196 / 32.339 | -2.856 | 2.26 / 2.12 | 1425 / 2554 | 6668.7 / 6751.9 | 2284.2 / 2239.0 |

Just after the client exited, service RSS ranged over
3639.8–4029.8 MiB and 6562.9–6736.7 MiB on head and candidate respectively.
The candidate can still hold the entire graph at that point.

### Direct

Mean time to the last byte was **41.921 s on head and 40.198 s on the candidate**.
The mean paired difference was -1.723 s and the median was
-2.098 s. The candidate answered sooner in 11 of 12 pairs.
The largest peaks were 6,541,881,344 and 6,548,738,048 bytes respectively.

For callers waiting for pipe EOF, mean time from launch through EOF was
42.124 s and 40.423 s on head and candidate respectively.
The last byte preceded process exit by an average of
0.203 s and 0.225 s respectively.

| Run prefix | First | Seconds H / C | C − H (s) | Load H / C | CPU MHz H / C | Peak MiB H / C |
| --- | --- | --- | --- | --- | --- | --- |
| direct-1-observe-target | H | 41.071 / 39.672 | -1.398 | 3.28 / 3.18 | 3173 / 3096 | 6221.5 / 6192.2 |
| direct-1-gateway-returns | C | 41.186 / 38.501 | -2.686 | 2.88 / 2.86 | 1800 / 2025 | 6209.6 / 6227.6 |
| direct-1-predicate-mode | H | 42.003 / 38.387 | -3.616 | 2.92 / 2.96 | 1344 / 2822 | 6221.7 / 6245.4 |
| direct-1-factory-deps | C | 41.573 / 38.872 | -2.702 | 2.76 / 2.69 | 2454 / 2475 | 6206.8 / 6194.7 |
| direct-1-class-returns | H | 40.638 / 38.790 | -1.849 | 2.9 / 2.64 | 3900 / 2910 | 6216.5 / 6226.8 |
| direct-1-module-const | C | 43.951 / 39.121 | -4.829 | 2.55 / 2.43 | 2230 / 2031 | 6192.0 / 6198.8 |
| direct-2-observe-target | C | 43.784 / 42.728 | -1.056 | 3.52 / 3.62 | 2042 / 2963 | 6199.7 / 6196.9 |
| direct-2-gateway-returns | H | 43.091 / 48.361 | +5.271 | 3.61 / 3.62 | 2075 / 2881 | 6217.3 / 6205.9 |
| direct-2-predicate-mode | C | 41.454 / 39.650 | -1.804 | 3.16 / 3.73 | 1550 / 2430 | 6208.2 / 6209.2 |
| direct-2-factory-deps | H | 41.354 / 39.007 | -2.347 | 2.91 / 2.66 | 2338 / 1550 | 6238.8 / 6228.4 |
| direct-2-class-returns | C | 41.692 / 40.418 | -1.273 | 2.38 / 2.52 | 3879 / 3397 | 6216.2 / 6229.4 |
| direct-2-module-const | H | 41.256 / 38.869 | -2.387 | 2.47 / 2.44 | 2402 / 2581 | 6203.6 / 6224.3 |

### Requests queued behind cleanup

On each service `chain-1` runs module-const and `chain-2` sends
observe-target immediately after it, without a settling pause. Then a
type query is sent at once. Its bytes (`next.json` in the second run)
equal the cold answer on both builds. Gap is from the previous last byte
to launch. The second flow’s elapsed time includes the queue. Peak is
the maximum of the two high-water marks. RSS columns use MiB.

| Build | Flow gap ms | RSS before second | Second flow s | Chain peak | Type gap ms | Type wall ms | 10 s RSS |
| --- | --- | --- | --- | --- | --- | --- | --- |
| head | 38.35 | 4051.4 | 35.848 | 6688.7 | 0.44 | 374.68 | 2373.0 |
| after | 66.35 | 6732.5 | 36.945 | 6766.7 | 0.38 | 2274.29 | 2270.0 |

| Run | Seconds | Load | CPU MHz | Peak MiB |
| --- | --- | --- | --- | --- |
| chain-1-head | 33.459 | 2.34 | 2074 | 6688.7 |
| chain-2-head | 35.848 | 2.31 | 2470 | 6684.9 |
| chain-1-after | 36.802 | 2.63 | 1360 | 6766.0 |
| chain-2-after | 36.945 | 3.46 | 2181 | 6766.7 |

These four runs are separate from the adjacent timing pairs. Both flows
on one build ran before switching builds, and the machine load changed.
The first request’s pages can still be resident when the next client
starts. The serial dispatch and the blocked-destructor test below pin the
ordering. Relative to each build’s highest ordinary warm peak, the change
for the two requests in sequence was +12.2 MiB on head and
+14.8 MiB on the candidate. Within one request the solver now
remains live during search. Allocator and page placement variation can
also affect peaks. The type query’s wall time includes the queue,
its own work and any contention with the trim.

## Checks

`mutate.sh` moved the actual drop before the delivery callback
(`early-drop.diff`). Both socket tests failed waiting for JSON and EOF
while the destructor was paused (`early-drop.log`). With the source
restored, `focused.log` records both passes and a third test that injects
a destructor panic and checks service stderr, release and a following
answer. The queued test changes the project while paused, submits a
second request and checks its new selection and generation. The seam is
compiled only with debug assertions and fires from the destructor with
the solver and graph present.

`checks.sh` also regenerated the reference (`ref.log`) and ran the
following foreground validations on the measured revision. Test covers all
Rust targets, including the touched ones. Oracle is the scoped harness
run for `tools/value-flow-oracle.test.mjs`.

| Check | Passed run | Receipt |
| --- | --- | --- |
| format | vrun-162b2a13-93c3-4665-9143-1b727e3e311c | format.log |
| lint | vrun-7d74f49f-18ec-4eb2-b429-3aa00181f6ae | lint.log |
| test | vrun-1e7736d3-307d-47a2-a7b1-6278a12e4bd0 | test.log |
| oracle | vrun-808572f8-65d0-496a-8a40-f1d1203d593c | oracle.log |

The first full run (`vrun-8975337f-4859-4373-b69b-f0cb72de19a7`, `test-first.log`) had one failing
executable out of 365. A service status assertion failed in the memory
restart test while the token sample ran. The log does not establish a
cause. On the same source with competing work stopped, all 14 process
limit tests passed alone (`isolated.log`), then the full suite passed
with three case-sensitive filesystem skips. The oracle passed all 37
tests with no skips.

## Final source after review

The two source manifests differ in just two files. The patch from the
measured revision to the final source (`review/changes.diff`) changes
only module documentation in `src/allocator.rs` and the shared helper
inside the test module in `src/service/mod.rs`. The helper takes the
existing `RELEASES` mutex because fact collection increments the same
process-wide allocator counter that other service tests observe. The
release code is unchanged. The separate documentation edits explain why
another service can still encounter high RSS after the client exits.

`review/source.sh` verified the final source around each check. See
`review/source.log` and `review/checks.log`. The runner hash below
identifies the preserved script used for the original timing pairs.

| Receipt | SHA-256 |
| --- | --- |
| review/after.sha256 | ded302536f83d4c98256cb12b1971530a237a0fb129f1d63801618d2bbec1723 |
| review/candidate.diff | c47a1a8bd25aa99a04c62e64fcbff2badb46ee7cb9f1da014b533824e2441a51 |
| review/changes.diff | b1897590105308fcf8fda658a300c8a9f0d5487b76c23da3fc2604ed52808f2f |
| cost-measured.py | 489870ef6a781c7723d3b7990c0bb594ffc4d249efc8fd46fa1edf531a074384 |

`review/checks.sh` ran the service tests with normal concurrency.
All 34 passed (`review/service.log`), including the delayed-drop
tests and the load-release ordering test. The complete Rust suite ran
alone in the foreground and passed with three filesystem skips.
An initial oracle invocation without the debug CLI skipped 36 cases
(`review/oracle-skipped.log`). After the full suite built the CLI,
the scoped value-flow oracle ran and passed all 37 tests.

| Check | Passed run | Receipt |
| --- | --- | --- |
| format | vrun-1f8d7ebb-b934-4099-9641-bba6bbe37e31 | review/format.log |
| lint | vrun-0810abba-33a0-466d-b893-2942e7737868 | review/lint.log |
| test | vrun-2cf936b9-fc09-4d4d-9c70-62526d79a9a6 | review/test.log |
| oracle | vrun-82e428df-02d2-4e48-9bf5-641e915a6107 | review/oracle.log |
