# Value flow V7: the watchdog as the budget

Increment V7 of `docs/flow-plan.md` ("V7. Measurement, representation and
budget"), as the user re-scoped it on 2026-11-30, recorded the same day on
the Linux machine named in `docs/capability-f-handoff.md` (Intel Core
i9-9980HK, 16 logical processors, 62 GB, Linux 6.8, rustc 1.97.1, a desktop
with a background load of 2.3 to 3.0 during these runs).

The user's decisions:

1. No value-flow count limits. `value_flow_entries`, `value_flow_edges`,
   `SemanticErrorKind::ValueFlowLimit` and the reason `value_flow_limit` are
   dropped from the plan and the design. The process watchdog in
   `src/process_limits.rs` (`TSPARSE_MAX_MEMORY_MB`,
   `TSPARSE_QUERY_TIMEOUT_MS`) is the only value-flow budget;
   `src/resources.rs` keeps only request-local depth. The 256-value slot
   bound and the 32-bit id bounds stay as they are.
2. Default `TSPARSE_MAX_MEMORY_MB`: 8192 MiB (was 6144), for all operations.
3. Default `TSPARSE_QUERY_TIMEOUT_MS`: 120,000 ms (was 60,000), for all
   operations, to be revisited when the 30 s work is done.
4. `ENVELOPE.md`: a 16 GiB machine runs one value-flow request at a time.

No solver, fact, search or graph code changed. The only source change is in
`src/process_limits.rs`: the two default macros, and the watchdog's decision
moved unchanged from `Limits::failure` into `Limits::exceeded`, which takes
the elapsed time and a memory sampler so that a unit test can call it.

## Why the defaults moved

The Linux baseline of V6 (commit `3904ef1`, binary `1237bd9a…`), from
`.cc/temp/perf-investigation/linux-baseline-notes.md` and not re-measured
here: on three passes all six frozen corpus roots gave their recorded
answers in 337.9 to 338.7 G instructions, with medians of 58.3 to 61.2 s
(single runs 55.7 to 69.6 s) and peaks of 7,146 to 7,362 MB resident
(6,815 to 7,021 MiB). The measurements set both limits explicitly, because
under the old defaults every root exceeded 6,144 MiB and about half exceeded
60 s.

Peak resident memory is the quantity the watchdog samples on Linux
(`VmRSS` plus `VmSwap`, every 25 ms), so 8,192 MiB leaves about 1,170 MiB
(14%) above the largest corpus peak, and 120 s about twice the slowest
median. At four times the corpus counts the watchdog fires long before any
count limit could have; near the corpus a count limit would refuse a
slightly larger project even after its user raised the memory variable.

## Census of one request

A throwaway census build (`.cc/temp/v7/census-patch.py`, applied by
`.cc/temp/v7/make-census-release.sh` to a scratch copy of the final source;
binary `.cc/temp/v7/census-release-tsparse`, `ddc4da22…`) prints, at each
phase boundary of `semantic::value_flow::search`, the phase's wall time and
the process's resident memory, and after fact collection and after solving
the graph's counts. Each counting scan has its own timer, so no phase below
includes one. The request's start and end are also printed as seconds since
the process started (from `/proc/self/stat`, to 10 ms). Each root ran once,
alone, through `.cc/temp/v7/run-root.sh` with no `TSPARSE_*` variable set,
on 2026-11-30 after the machine restarted (kernel 6.8.0-151, load 1.7 to
2.6). Receipts: `.cc/temp/v7/runs/census2-<root>/` (`stderr.txt` for the
`v7:` lines, `summary.txt` for wall, instructions and peak).

| Phase | `module-const` (`--sinks`) | `observe-target` (`--sources`) |
| --- | --- | --- |
| Process start to the value-flow request (loading) | 6.270 s, 2.73 GB | 6.070 s, 2.74 GB |
| Selection | 0.000 s | 0.000 s |
| Fact collection | 8.201 s, to 4.58 GB | 8.099 s, to 4.58 GB |
| Count scan after facts | 0.007 s | 0.007 s |
| Solving | 28.070 s, to 6.82 GB | 28.057 s, to 6.82 GB |
| Count scan after solving | 0.014 s | 0.014 s |
| Root setup | 0.000 s | 0.000 s |
| Search | 0.162 s, 6.83 GB | 0.077 s, 6.82 GB |
| Request end, since process start | 42.720 s | 42.320 s |
| Rest: GNU time `real` minus request end (freeing, output, exit) | 44.58 − 42.72 = 1.86 s | 44.16 − 42.32 = 1.84 s |
| Whole request | 44.58 s, 338.6 G instructions, peak 7,173 MB | 44.16 s, 337.8 G instructions, peak 7,171 MB |

Memory in the table is resident memory at the end of each phase; the peak is
GNU time's maximum. The phases add up to the printed request end (module-const:
6.270 + 0.000 + 8.201 + 0.007 + 28.070 + 0.014 + 0.000 + 0.162 = 42.724 s,
against 42.720 s). These runs are about 14 s faster than the round-1 census
and the defaults pass below, on the same source: the machine had restarted
and its load was lower. Instructions, peaks and counts are as before.

| Count | After fact collection | After solving |
| --- | --- | --- |
| Nodes | 4,603,682 | 7,789,036 |
| Edges | 1,952,609 | 18,377,853 |
| Value-set entries (all slots, unknown markers included) | 1,854,145 | 26,344,232 |
| Full slots (256 non-marker values) | 0 | 7,459 |

The counts are the same for both roots: the request examines the whole
universe, and only search depends on the root. The census receipts show each
run's exit code and answer counts (module-const exit 1, partial, 36 results
and 228 unknowns; observe-target exit 0, complete, 3 results). Each reduced
answer was also compared with the recorded one as the defaults pass compares
(`answer-reduced.json`, `answer-comparison.txt`: "SAME as recorded"); full
equality of every root's answer under the shipped binary is the defaults pass
below. The earlier censuses' census sum (the fall in live bytes as each table
is dropped) is not given: its generator (`.cc/temp/v7i/gen-census*.py`,
`census.rs`) was not carried to this machine, and rebuilding it is not needed
to set a process budget.

The round-1 census (`.cc/temp/v7/runs/census-*`, binary `eff4d37f…`) timed
solving from before the count scan after facts, and search from before the
count scan after solving and root setup; its figures were 37.37 / 36.50 s for
solving and 0.26 / 0.14 s for search with those included. Its remainder for
observe-target, from its receipts, is GNU time `real` 59.30 s minus the
phases 8.290 + 0.000 + 11.650 + 36.499 + 0.143 = 56.582 s, which is 2.72 s,
not the 2.9 s round 1 stated.

## The six roots under the new defaults

One pass of the six frozen roots on a release build of the final source
(`.cc/temp/v7/v7-release-tsparse`, `b7f587d0…`, built with
`CARGO_TARGET_DIR=.cc/temp/v7/target cargo build --release --offline --bin
tsparse`; source `git diff -- src` = `.cc/temp/v7/src.diff`, `af9b5579…`),
run from the corpus directory with every `TSPARSE_*` variable unset
(`.cc/temp/v7/corpus-defaults.sh`, which calls `run-root.sh`; each run's
environment receipt `tsparse-env.txt` is empty). Each answer is compared with
`.cc/temp/v7b/corpus-answers/accepted-<root>.json` exactly as
`.cc/temp/perf-investigation/post-accept-corpus.sh` compares (outcome,
error, sorted results and sorted unknowns with their messages). Receipts:
`.cc/temp/v7/defaults1.txt`, `.cc/temp/v7/runs/defaults1-*/`.

| Root | Answer | Exit | Instructions | Wall | Peak RSS |
| --- | --- | --- | --- | --- | --- |
| `observe-target` | same as recorded: complete, 3 results | 0 | 338.0 G | 54.7 s | 7,130 MB |
| `gateway-returns` | same as recorded: complete, 10 results | 0 | 338.2 G | 56.1 s | 7,360 MB |
| `predicate-mode` | same as recorded: partial, 0 results, 1 unknown | 1 | 338.0 G | 58.8 s | 7,148 MB |
| `factory-deps` | same as recorded: complete, 7 results | 0 | 338.0 G | 58.3 s | 7,134 MB |
| `class-returns` | same as recorded: partial, 37 results, 228 unknowns | 1 | 338.2 G | 59.4 s | 7,164 MB |
| `module-const` | same as recorded: partial, 36 results, 228 unknowns | 1 | 338.1 G | 60.6 s | 7,179 MB |

Every root answers under the compiled defaults; none fails on a limit.
Instructions are user and kernel (`perf stat instructions`); user-mode alone
was 321.6 to 321.8 G.

## The gate

The gate as restated by the user for this machine, per root: 350 G
instructions retired (binding), 65 s wall time as the median of three quiet
runs, and 7.9 GB peak resident memory. The pass above is within it (at most
338.2 G and 7.36 GB; single runs of 54.7 to 60.6 s, against the baseline's
medians of 58.3 to 61.2 s, on code whose compiled solver is unchanged). The
plan's original V7 gate (30 s and 2 GiB of growth) was replaced by the
charter's interim limits, and 30 s remains the final gate for the time work.
Because the restated gate did not fail, cycle collapsing in the solver was
not applied.

The shipped representation: a slot's values are a `ValueSet` of 32-bit ids,
up to three in place, up to 256 in one sorted vector and more in a B-tree
(`src/project/semantic/value_flow/value_set.rs`), solved by one FIFO
worklist with difference propagation (`solve.rs`). Edges are 28-byte records
of seven 32-bit fields (endpoints, step handle, filter, and the parallel,
outgoing and incoming links), whose per-node lists are linked through the
edges (`edges.rs`; its layout test asserts 28 bytes), and nodes are compact
records with their rare data in side tables and interned text (`nodes.rs`).
While solving, a slot keeps at most 256 values that are not unknown markers
(`graph::VALUE_LIMIT`, `Graph::admits`, adopted assumption 7); markers are
always stored beside them and are counted among the value-set entries above.
An id past 32 bits is a checked `Internal` failure (`graph::narrow`).

## Tests

Each was shown to fail without what it pins, by editing the source, running
the test, and restoring it (`.cc/temp/v7/mutations/run.sh`; logs in
`.cc/temp/v7/mutations/`).

| Test | What it pins | Shown to fail by |
| --- | --- | --- |
| `process_limits::tests::each_limit_is_decided_at_its_boundary` (`src/process_limits.rs`) | memory one byte under and at the threshold runs, one byte over fails; elapsed one nanosecond under the deadline runs, at and over fails; the deadline is decided before memory is sampled; an unreadable footprint fails | `>` to `>=` (at-threshold row: "memory", expected "runs"); `>` to `> memory + 1` (over row); `>=` to `>` (at-deadline row: "runs", expected "deadline"); `>=` to `>= deadline + 1 ns` |
| `a_value_flow_request_over_the_memory_threshold_fails_as_any_query_does` (`tests/process_limits.rs`) | with the threshold halfway between loading's footprint and the request's (346 and 629 MiB on the fixture), the unselected request answers and the value-flow request fails with `semantic_memory_limit`, exit 1 and the remedy, as a document and as text, directly and through the service (which answered the unselected request under the same threshold first); the service then exits and the next request answers. Both successful `seed0 --sinks` answers, direct and the replacement service's, are decoded: exit 0, `complete`, and exactly one sink, the field `next` of the object literal at `f01.ts` line 2; the two are also byte-identical | memory check disabled in `Limits::exceeded`: the direct request exits 0. A value-flow document that writes nothing for a complete answer (the reviewer's delivery regression, which exit codes and byte equality alone let pass): the first decode fails (`r2-complete-answer-empty.log`) |
| `a_flat_array_of_40000_elements_answers_complete_under_the_default_limits` | a flat literal of 40,000 object elements answers `complete` with no limit variable set, from both ends (2.5 s in a test build) | default memory 64 MiB (`semantic_memory_limit`) and default deadline 200 ms (`semantic_deadline`): exit 1 |
| `a_long_assignment_chain_answers_complete_under_the_default_limits` | a chain of 50,000 assignment statements answers `complete` with one result whose path has more than 50,000 steps (3.1 s in a test build; 100,000 took 6.6 s) | the same two edits |
| `tests/doctor.rs`, `tests/service_startup.rs`, `tests/cli_registry.rs` (existing) | `--doctor`, `--references-status`, the invalid-variable messages and help (`docs/cli-reference.md`, generated from the registry, which `concat!`s the macros) report 8192 and 120000 | the macros back at 6144 and 60000: 7 doctor tests, 1 startup test and the reference test fail |
| `a_service_with_this_environments_limits_passes` (`tests/doctor.rs`, extended) | a service started with neither variable set reports `{"max_memory_mb": 8192, "query_timeout_ms": 120000}` in its status document and `limits: 8192 MiB, 120000 ms` in its status text | status text, or the status document, capping the timeout at 90000: this test fails while `status_reports_a_running_service_in_text_and_json` (which starts at 90000) passes (`r2-status-caps-timeout.log`, `r2-status-json-caps-timeout.log`) |
