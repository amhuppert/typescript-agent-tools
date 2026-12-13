# T30-6 · Property lookup through catch bindings

2026-12-12 · [Flow plan](flow-plan.md)

Warm time to the last byte averaged **31.199 s on T30-5 and 30.850 s on
T30-6** (-0.349 s). The candidate finished sooner in 8 of 12 pairs.
Head met 30 s in 0 of 12 trials and the candidate in **0 of 12**.
On `module-const`, direct instructions fell by 1.121 G total
and 1.078 G user. Peak and settled RSS stayed within limits.
Two pairs per root on a shared machine leave the quiet-machine check
to the owner.

The fastest candidate request took 30.012 s.
Both warm `gateway-returns` pairs regressed. For `module-const`, the
candidate was slightly faster in one warm pair and slower in the other.
Package temperatures at launch ranged from 99 to 100 °C. Instructions
fell consistently, but the timing evidence is mixed. The 30 s target
remains open.

The approved change is confined to edge membership. The independent
upstream sweep and final acceptance remain with the owner. Results below
come from `.cc/temp/t30-6/` unless a path is explicitly rooted elsewhere.
`compose.py` uses `proof.py`, `studytext.py` and `costtext.py` to check
the receipts and generate this report and the plan entry.

## Study on T30-5

The frozen `module-const` study used the accepted source before any tracked
edits. `study.sha256` covers the study materials. `audit.py` checks the
four probe runs against the previous answer, receipt and source manifest.
All four returned exit 1, partial, 36 results and 228 unknowns, with the
same complete JSON. Both counter runs matched the solve and end digests,
including every component and count. `verify.cpp` matched 5,206,911
lookup records across those runs after removing timing fields.

### Which work reached caught values

`probe.py`, `trace.rs` and `probe.diff` instrumented a disposable copy.
Following [T30-0](value-flow-t30-study.md), a catch edge starts a label
on first insertion of a slot and origin. Both pending arrivals and edges
added after a value arrives propagate it on identity transfers. The actual
inserted pair must equal the intended pair. A duplicate cannot acquire
a label, and a substituted overflow marker cannot inherit the dropped
value's label. Labels reset before population. An unknown converted
to a reason marker likewise cannot label that marker. Other rules start
unlabelled. An unstepped destructuring catch does not start a label.
The 1,341,325 labelled
pairs describe one observed route through this solve. Classification
uses the operation's receiver slot and the actual receiver, even when
the candidate origin is inherited. Catch counts are **subsets**. Earlier
throw, rejection and promise work can overlap. No saving is attributed
to deleting a catch, dropping an unresolved promise, disabling a diagnostic
path or repeating T30-5's property-state improvement. As in T30-0, this
subset overlaps the work on access and the calls it makes. The old trace
was only a lead. The same counts here come from the new T30-5 probes.

`summary.py` reads the counter trace in `runs/counters/`. Times below are
instrumented elapsed seconds. Each parent timer pauses for nested access.
The precheck includes the path to the first check for successful calls too.
There were 11,234 admitted nested calls. The clock
and tracing overhead, layout and scheduling make small differences uncertain.

| Outcome | All calls | Catch calls | All precheck s | Catch precheck s | All first s | Catch first s | All after s | Catch after s |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Nullish | 62,801 | 28 | 0.0052 | 0.0000 | 0.0000 | 0.0000 | 0.0000 | 0.0000 |
| Pending | 10,171 | 0 | 0.0013 | 0.0000 | 0.0000 | 0.0000 | 0.0000 | 0.0000 |
| Iteration rejected | 26,632 | 0 | 0.0023 | 0.0000 | 0.0000 | 0.0000 | 0.0000 | 0.0000 |
| Already seen | 1,170,901 | 475,064 | 0.0455 | 0.0161 | 0.1418 | 0.0638 | 0.0000 | 0.0000 |
| Admitted | 3,936,406 | 583,077 | 0.2972 | 0.0330 | 0.5589 | 0.0741 | 8.9793 | 1.2060 |
| Total | 5,206,911 | 1,058,169 | 0.3515 | 0.0491 | 0.7007 | 0.1380 | 8.9793 | 1.2060 |

Only the admitted row is partitioned below. Timers measure the code ranges
in `probe.py`. Registration and traversal cover the ordinary and membership
paths. Store and accessor counts cover only the instrumented branches.

| After admission | All s | Catch s |
| --- | --- | --- |
| Dispatch and shared path | 1.0071 | 0.1404 |
| Special paths including private and JSON | 0.0053 | 0.0000 |
| Watch registration | 0.3772 | 0.0489 |
| Prototype traversal and enqueue | 0.2525 | 0.0725 |
| Owner read check | 0.4295 | 0.0316 |
| Owner key escape check | 0.3222 | 0.0370 |
| Inherited effect check | 0.0774 | 0.0285 |
| Key escape body | 0.2897 | 0.0171 |
| Inherited setup | 0.1157 | 0.0459 |
| Receiver transfer | 0.7540 | 0.5326 |
| Shared inherited edge body | 0.0430 | 0.0137 |
| Owner reads and effects | 2.6183 | 0.1139 |
| Dynamic lookup body | 0.4796 | 0.0000 |
| Exact classification | 0.8362 | 0.0811 |
| Other dispatch and receiver work, including stores and accessors | 1.3717 | 0.0427 |

### Why the same IDs recur

The first check belongs to `Watches`. Each row below identifies the enqueue
or direct call line in T30-5's `solve.rs`, before instrumentation. A candidate
coming from a prototype link need not equal the receiver. A wake can make
a previous triple eligible again.

| Source (line) | Seen | Catch seen | Admitted | Catch admitted | After s | Catch after s |
| --- | --- | --- | --- | --- | --- | --- |
| Receiver arrival (999) | 2,778 | 0 | 2,346,513 | 101,857 | 5.7638 | 0.2632 |
| Watched prototype arrival (1007) | 487,694 | 180,004 | 468,832 | 179,704 | 0.9452 | 0.4179 |
| Escape replay (844) | 976 | 0 | 480,926 | 96,341 | 0.9274 | 0.2751 |
| Relink replay (3794) | 1,432 | 0 | 37,842 | 0 | 0.0939 | 0.0000 |
| Whole-operation replay (1665) | 0 | 0 | 27,453 | 0 | 0.2241 | 0.0000 |
| Nested child (1939) | 1,361 | 0 | 11,234 | 0 | 0.0388 | 0.0000 |
| Membership traversal (2946) | 3,744 | 3,322 | 3,045 | 2,672 | 0.0011 | 0.0010 |
| Ordinary traversal (3041) | 672,916 | 291,738 | 501,723 | 202,295 | 0.8380 | 0.2477 |
| Resolution probe (4642) | 0 | 0 | 58,838 | 208 | 0.1469 | 0.0013 |

`census.log` shows 3,386,819 distinct admitted triples overall and 486,736
in the caught subset. The 96,341 extra caught admissions match the escape
replays. The reverse-dependency work is separate. `runs/counters/stderr`
reports 292,735 escape batches taking 0.159 s, 4,573 watched fan-outs
taking 0.011 s, 6,402 property replays taking 0.026 s and 542 relinks
taking 0.011 s, including scheduling. These spans can overlap access.
Whole-operation invalidation included 1,889 nonempty drains
totalling 29,295 records. Runtime key changes can reach this path
through `KEY_PROTO`. Private wakes, widening and relinks still use their
original owners. No private wake (line 1088) produced a lookup here.
`Watches::visited` forgets triples in watcher order and removes the
operation’s walk on the affected owner. The runtime key path instead
forgets an operation across owners. Treating a past admission as permanent would suppress
legitimate flows.

| Existing work | All | Catch |
| --- | --- | --- |
| New watches | 2,001,954 | 199,123 |
| Existing watches | 542,594 | 96,341 |
| Ordinary accesses with prototype links | 496,097 | 292,231 |
| Owner reads run | 2,237,064 | 124,001 |
| Owner reads shared | 534,154 | 168,664 |
| Key escapes run | 1,901,669 | 114,436 |
| Key escapes shared | 744,189 | 272,924 |
| Inherited effects run | 83,467 | 15,325 |
| Inherited effects shared | 888,544 | 364,930 |
| Receiver transfers | 972,011 | 380,255 |
| Fresh dynamic walks | 50,228 | 0 |
| Reused dynamic walks | 59,608 | 0 |
| Marked store branches | 72,241 | 0 |
| Marked accessor branches | 716 | 0 |

Sharing an owner read or inherited edge leaves receiver-specific transfers,
including their origin filters, to be performed. The existing dynamic walk
keeps exact children in key order and a count of names examined. The
finishing pass can resume on later keys. Neither reused walks nor already shared effects
are new savings.

### Samples and operations

`build.sh profile` built head with release line tables. `study.py` ran
`perf record --call-graph lbr -F 1999`. `analyze.sh` and `breakdown.py`
use sampled instruction pointers to correct the leaf, classify the inner
access once and retain attribution uncertainty. See `runs/profile/` and
`runs/profile-solo/` for the perf data, scripts, JSON counts and times.
Perf warned about kernel symbol relocation. The attribution here uses
user code.

| Run | Wall s | Request thread | Access | Matched | Unmatched | Ambiguous | Nested | Watch matched | Watch unmatched | Transfer matched | Of which scan |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| profile | 45.12 | 74682 | 18204 | 17658 | 546 | 38 | 78 | 240 | 364 | 1960 | 1653 |
| profile-solo | 103.90 | 172368 | 40690 | 39718 | 972 | 61 | 162 | 451 | 702 | 6048 | 5146 |

Ambiguous and nested are flags. The scan is the subset of transfer samples
on head's `edges.rs` lines 394–408. At the requested rate the first profile
suggests 0.827 CPU s within 0.980 s. It overlapped a counter build. The
second ran separately but slowed severely. Its scan fraction was similar.
Lost watch stacks make registration especially uncertain. These samples
cannot split labels or be added to the instrumented timers.

`census.cpp`, `examples.py` and `verify.cpp` identify actual operations.
Paths here are relative to the frozen reference corpus.

- The 475,064 caught seen checks were chain loads on just five candidates.
  Of the
  admissions, 475,676 were chain loads with an
  input key, taking 0.940 s after
  admission. Overall that slice was 984,654 calls
  and 1.876 s. The caught subset involved 693 receivers, 818 candidates and 1,173
  operations. Instances account for 580,487 admissions. Receiver 3012714
  is the thrown `SchemaVersionConflictError` at
  `src/lib/state-store/schema-compatibility.ts:121` with 2,874 admitted
  and 2,381 seen. ID 3012669 at line 88 is another instance.
- Three candidates are request-wide markers, one per reason.
  `Graph::marker_of` records the slot location where it first creates
  each marker. That location cannot identify which source sites account
  for the work. The `catch.o` rows in `verify.log` aggregate caught-receiver
  transfers across the request for all unknowns represented by each marker.
  - 19323 (`unsupported_semantic_form`) had 86,166 attempts, all duplicates,
    and 17,769,659 edge reads.
  - 3 (`external_code`) had 98,337 attempts, zero duplicates and
    10,387,689 edge reads.
  - 4854885 (`too_many_values`) had 97,279 attempts, zero duplicates and
    10,026,764 edge reads.
- Candidate 2494800 is the `PersistenceError` prototype at
  `src/lib/shared/errors.ts:23`. Its caught-receiver transfers accounted
  for 7,689,313 edge reads.
- The key `message` accounts for 25,465,168 caught transfer reads
  (25,650,509 overall), `code` for another 4,680,591 caught reads.
  Operation 389903, `error.message` at
  `src/lib/workflow-graph/iteration-orchestrator.ts:1983`, visits
  38 candidate origins and 255 receivers in its transfer work. Its 965
  attempts on two endpoint pairs include 455 duplicates and 180,795
  reads. Line 1982 reads `error.name` with the same counts. Candidate,
  receiver and key groupings overlap.

### Options put to the owner

The local tsz checkout was absent. The owner's public-source notes in
`../perf-investigation/{t30-6-prior-work,t30-5-tsz,tsz-survey-notes}.md`
cover [inheritance](https://github.com/tsz-org/tsz/blob/0b4641a/crates/tsz-solver/src/classes/inheritance.rs#L16-L196),
[member indexing](https://github.com/tsz-org/tsz/blob/0b4641a/crates/tsz-solver/src/intern/core/interner.rs#L1265-L1294)
and earlier survey work. The lazy member index
fits a large stable collection. Nominal inheritance order and permanent
negative answers do not fit runtime links and escaping owners. Watches
already has reverse dependencies. An append-only membership index needs
no generation or descendant invalidation.

1. Index long parallel chains. `chain.py` and `chain.diff` recorded
   edge attempts in `runs/chain/`. `chains.rs` replayed full keys by
   first edge ID, checking each duplicate decision against the trace.
   The table reports **modeled** scan reads and subsequent indexed probes.
   Access includes transfer, and catchTransfer is inside both catch and
   transfer. Only access plus outside partitions all attempts.
2. Guard key escapes using static operand presence. `model.log` found
   2,157,425 no-operand checks including 382,007 caught. A roughly
   0.48 MB table would need initialization and correct handling of late
   operations, child redirects and widening. Estimated 0.25–0.40 CPU s
   overall. The owner declined this option.

| Scope | Attempts | Duplicates | Head reads | Modeled reads | Indexed probes |
| --- | --- | --- | --- | --- | --- |
| all | 23,314,258 | 4,760,446 | 84,624,217 | 5,696,336 | 822,755 |
| access | 7,327,339 | 1,870,969 | 80,911,799 | 2,706,845 | 812,740 |
| catch | 683,487 | 223,572 | 58,531,397 | 205,268 | 359,986 |
| transfer | 972,011 | 602,325 | 77,143,565 | 1,166,915 | 769,034 |
| catchTransfer | 380,255 | 184,639 | 58,477,469 | 151,340 | 359,986 |
| outside | 15,986,919 | 2,889,477 | 3,712,418 | 2,989,491 | 10,015 |

In the model, promotion at 16 copied 88,605 existing keys in 5,907 sets and inserted
5,907 sixteenth keys in addition to the subsequent probes. The final
403,596 keys and outer map cost an estimated 6,098,816 bytes of capacity,
excluding allocator overhead and transient growth. The longest pair held
256 keys. The model excludes pair lookup and adjacency work and does
not predict end-to-end time. The pre-edit estimate of 0.35–0.65 CPU s
allowed for building and growing sets, probing, short-chain overhead and
uncertainty. T30-3's rejected circular-chain proposal would still
have required linear membership searches.

### Decision before tracked edits

`proposal.json` and `decision.txt` record the gate. The owner replied

> answer:b4ec238b-00f2-4c38-a64b-6eabc085ab56
>
> Approve the first option only. Keep the change inside Edges and its tests. On the 16th distinct edge for an ordered pair, index all 16 full (`Option<StepId>`, PackedFilter) keys under the stable first edge ID. Use the self-link marker from the replay model if it remains unambiguous. A real parallel link always points to a later edge. Preserve the full ID range, all checked conversions, the existing pair index and growth policy, and insertion order and snapshot boundaries in both adjacency lists. Never use set iteration for traversal. Leave the solver, watches, catch handling and key escapes unchanged.
>
> Verify duplicates before, at and after 15/16/17 distinct keys, including repeated attempts that must not trigger promotion. Cover old and new keys, equal filters with different steps and vice versa, first edge ID zero, different pairs, rehash and walks opened before promotion. Compare against a simple reference and seed defects. Keep work accounting honest for promotion copies and subsequent lookups. Exercise actual value flow through a long chain and replay, including a caught receiver if feasible, so a missing transfer or witness would be detected.
>
> The trace supports the choice of index. Treat 6.10 MB as modeled capacity and the CPU benefit as an estimate. Report scan reads, promotion copies and indexed probes separately. Use the original full identity, release, memory, test and stop criteria. Record this ruling in the evidence.

## Source and inputs

The worktree started at `f1b17e99fd5015142b5164d860c61dbb22d6082e`.
`head.sha256` matches `../t30-5/review/final.sha256` byte for byte. The owner release matched its adjacent SHA-256.

`build-both.py` and `build.sh` built separate offline release targets,
one with `solution-digest`. `product.sha256` covers `src`, `tests`, Cargo
metadata, Cargo configuration and the build script, excluding just the new
test file. `final.sha256` includes it. The test file changed during
the release builds. It is loaded only under `cfg(test)`. `source.sh` checked the source
against the manifests around the builds, measurements and validations
(`source.log`). `machine.log` records the toolchain, machine and run scripts.

| File | SHA-256 |
| --- | --- |
| study.sha256 | 558c9d8c26a281829bb9b6ed90604189b6b743298d33051e2b09b628d85c820d |
| decision.txt | c0690a09c5252e9349756cc89b2f90a0c07819886fcea6a1697dd82226d6a9dd |
| head.sha256 | 85a282c0a2b5ab5db48324f63d92efd17ca9bc40a5bb975c0498b2170cf35bea |
| product.sha256 | 900189cadaee4eb32287872aab3b1aee9b00b1be18e798b270134db228248114 |
| final.sha256 | 78278e70171ebb4327b9cd1283e0d32d54744c58ad8510dfb1b76252ed7c5efb |
| ../perf-investigation/t30-5-accepted-release-tsparse | 080fffa40d4c9019b6912cbc2ac328ebd5918227c2a55deeeb80f0db35bbe332 |
| after-tsparse | 179287e3c11b01be3024b95c5068254911bd46dee17b24bbad9e442d5cb8ab2f |
| after-digest-tsparse | 3dd012271ccdd0c045f91b83fe381ffee5376e5789410166375b9a85960e860b |
| fixtures/value-flow/command-center-c-v0/requests.json | 5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c |
| ../t30-4/v4d.json | 2cf39d997613fe6903428f2df61eeaeec23e174336734bc1319f7d85f2cb017d |
| ../t30-4/v4e1.json | 81e133a7154f56e548a3b6e6f8b4af3d50fed387b4f09b64ccdb3b5231762a3d |

`common.py` checks the configuration and requested files in
`.cc/temp/command-center-aa484f4-corpus` against the frozen fixture.
Each run stores the input hashes and arguments in `receipt.json`.
Every value-flow command used `--limit all`. The warm requests omitted
`--direct`. Both releases used `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`,
a 600,000 ms query timeout and a 14,000 MiB memory setting.

## Answers and solver identity

For each root, the complete `answer.json` and exit code matched across
both direct releases, both rounds on both services, the digest build and
`../t30-5/runs/digest-<root>-after/`. Each answer also matched
`../v7b/corpus-answers/accepted-<root>.json` on its recorded fields
(outcome, error, sorted result kinds and locations, and sorted unknown
reasons, locations and messages).

`runs/digest-<root>-after/stderr` matched T30-5 at both checkpoints,
including all component hashes and counts, excluding only the trailing
elapsed times. The table shows the combined hashes. The two checkpoints
for `class-returns` differ on both builds.


| Root | Outcome, results, unknowns | Exit | After solve | At request end | Answer SHA-256 |
| --- | --- | --- | --- | --- | --- |
| observe-target | complete 3 0 | 0 | e77368a02f009acf | e77368a02f009acf | f919c43b6b4260dff8d66fa2ab6575a6cf854e9b0f89579d6e91419c3302ccea |
| gateway-returns | complete 10 0 | 0 | aeb0a879fd73191e | aeb0a879fd73191e | a3bd3a9f5bf1657f1f570557d05ccae24926f2de3565876440f8ce837f9046c4 |
| predicate-mode | partial 0 1 | 1 | 177775a81263dbbb | 177775a81263dbbb | 2ce901f77cfceccc9f64534b3078535b614fb48b67cd138ed9d6659855686751 |
| factory-deps | complete 7 0 | 0 | 2f0da80b2fd01b74 | 2f0da80b2fd01b74 | b4d7af528bc66aa38ea492bf5c85577532719b3e3b08449763fc1a95eb8093da |
| class-returns | partial 37 228 | 1 | 99ec90d9435df8e8 | 6ea9714440162356 | 18d6b8bec06cf86b4e45685a433f7eafa85d81a62739994b6ec25d93441d5d41 |
| module-const | partial 36 228 | 1 | aa6a3dedb413c669 | aa6a3dedb413c669 | 6a46ff458905811c3f8b95ec44b10aeb0a4be731791c7a8c3096ba21e9a0c2ea |

`tokens.sh` used the original directories and file names in T30-4's
`v4d.json` and `v4e1.json`. This includes the archived
`../t30-4/missing/fixtures/value-flow/auto-accessors-replacement-define`.
Both directions for each token kept the original
index, exit status and output. All 9,962 records in
`token-after/<part>.jsonl` were byte-identical to `../t30-5/token-after/`.

| Part | Records | Shared SHA-256 |
| --- | --- | --- |
| v4d-part1 | 4610 | 5f30961c50ee0a57983296a45ee83b5584acf94f0562f19b9867c8124a21dc3d |
| v4d-part2 | 4608 | bbeac95ef28ddbf5f7529ad681ed913066b8869cc40aa876c8fc48f7cb2d7857 |
| v4e1 | 744 | 742cf0936241fd87cbb5b0b38c01106e449208b2b6a62c0414d46451a5fb4d0f |

## Release measurements

`cost.py` adapts T30-5's runner. Each adjacent pair used one frozen request.
The prefix in each table expands to `runs/<prefix>-head` and
`runs/<prefix>-after`. H denotes the owner's uninstrumented T30-5 release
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
| head | 2912039 | 18f0aa072fab30b3-2329a6 | .cc/f6h |
| after | 2912060 | 18f0abd41cc42de1-29f6f5 | .cc/f6a |

The runner resets VmHWM before each request to measure peak RSS.
Immediate RSS is sampled just after client exit. The runner waits for cleanup between trials,
recording RSS at 5, 8 and 10 seconds from the last byte. Settled is the
larger of the latter two. The highest settled readings were 2,340,335,616 and
2,379,337,728 bytes, both within 5,071,266,816 bytes. Maximum peaks were
6,956,621,824 and 6,992,039,936 bytes. The largest paired
peak change was +50.6 MB.

| Prefix | First | Last byte s H / C | Δ s | Peak MiB H / C | Immediate MiB H / C | Settled MiB H / C |
| --- | --- | --- | --- | --- | --- | --- |
| warm-1-observe-target | H | 32.270 / 30.329 | -1.942 | 6530.6 / 6535.2 | 6488.8 / 6496.4 | 2086.5 / 2110.6 |
| warm-1-gateway-returns | C | 31.073 / 32.075 | 1.002 | 6531.9 / 6565.9 | 6521.7 / 6555.8 | 2118.9 / 2183.2 |
| warm-1-predicate-mode | H | 30.837 / 30.012 | -0.825 | 6577.7 / 6606.8 | 6553.0 / 6591.4 | 2175.9 / 2174.1 |
| warm-1-factory-deps | C | 31.219 / 30.648 | -0.570 | 6577.8 / 6611.9 | 6573.2 / 6588.3 | 2150.4 / 2207.5 |
| warm-1-class-returns | H | 31.652 / 30.455 | -1.198 | 6605.4 / 6642.3 | 6583.0 / 6617.6 | 2205.9 / 2233.1 |
| warm-1-module-const | C | 30.890 / 30.827 | -0.063 | 6625.1 / 6628.1 | 6617.5 / 6625.8 | 2185.1 / 2242.7 |
| warm-2-observe-target | C | 31.667 / 30.525 | -1.143 | 6593.9 / 6630.3 | 6569.6 / 6615.0 | 2211.0 / 2211.6 |
| warm-2-gateway-returns | H | 31.144 / 31.281 | 0.138 | 6608.3 / 6645.6 | 6577.8 / 6617.0 | 2207.1 / 2221.2 |
| warm-2-predicate-mode | C | 30.811 / 30.748 | -0.063 | 6619.9 / 6668.1 | 6583.8 / 6644.4 | 2220.3 / 2246.2 |
| warm-2-factory-deps | H | 30.992 / 30.829 | -0.162 | 6614.8 / 6644.7 | 6578.6 / 6635.1 | 2216.6 / 2269.1 |
| warm-2-class-returns | C | 30.918 / 31.182 | 0.264 | 6619.0 / 6651.9 | 6582.5 / 6631.9 | 2214.0 / 2221.0 |
| warm-2-module-const | H | 30.921 / 31.292 | 0.371 | 6634.4 / 6653.1 | 6598.5 / 6631.1 | 2231.9 / 2219.6 |

Mean service CPU went from 37.249 to 36.969 s (-0.280 s). This sums user and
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
| direct-1-module-const | H | 296.448 / 295.328 | 286.460 / 285.382 | 37.790 / 38.210 | 37.604 / 37.993 | 50.880 / 52.020 | 6287.2 / 6241.3 |
| direct-1-class-returns | C | 296.635 / 295.348 | 286.510 / 285.363 | 37.270 / 36.710 | 37.077 / 36.513 | 51.100 / 50.200 | 6259.1 / 6216.8 |
| direct-1-factory-deps | H | 296.276 / 295.321 | 286.324 / 285.261 | 37.010 / 37.120 | 36.807 / 36.941 | 50.310 / 51.340 | 6269.6 / 6240.5 |
| direct-1-predicate-mode | C | 296.335 / 295.300 | 286.344 / 285.254 | 39.030 / 37.400 | 38.821 / 37.203 | 52.940 / 51.190 | 6243.2 / 6229.0 |
| direct-1-gateway-returns | H | 296.286 / 295.157 | 286.375 / 285.207 | 37.120 / 36.980 | 36.925 / 36.771 | 50.480 / 50.190 | 6256.6 / 6232.3 |
| direct-1-observe-target | C | 296.304 / 295.250 | 286.358 / 285.174 | 37.920 / 37.060 | 37.729 / 36.858 | 51.740 / 50.330 | 6196.4 / 6222.9 |

Mean direct CPU went from 51.242 to 50.878 s (-0.363 s). Mean direct time to
last byte went from 37.494 to 37.046 s (-0.448 s). Both instruction counters
fell on all six roots.
Mean counts were 296.381 → 295.284 G total and
286.395 → 285.273 G user.
On `module-const` the reductions were 1.121 G total
and 1.078 G user. The largest direct instruction count
was 296.635 G. The largest peaks were
6,592,610,304 and 6,544,453,632 bytes. The largest paired peak change was
+27.8 MB. Both builds stayed within
350 G instructions and 7.9 GB. Neither mode crossed the 300 MB increase
threshold.

### Machine state

The one-minute load average was 1.94–5.75. Package temperatures were
99–100 °C. Values below are snapshots immediately before launch.
MHz is the rounded mean across logical CPUs in `/proc/cpuinfo`. It cannot
establish a worker's clock while executing. Each receipt also records a
post-request snapshot. No warm clock was inferred from counters.

| Prefix | Load H / C | Package °C H / C | Mean MHz H / C |
| --- | --- | --- | --- |
| warm-1-observe-target | 2.69 / 2.36 | 99 / 99 | 2374 / 2033 |
| warm-1-gateway-returns | 2.73 / 2.69 | 100 / 100 | 1860 / 2227 |
| warm-1-predicate-mode | 2.36 / 2.14 | 100 / 99 | 2237 / 1831 |
| warm-1-factory-deps | 2.24 / 2.34 | 100 / 100 | 4110 / 1645 |
| warm-1-class-returns | 2.45 / 2.34 | 100 / 99 | 2218 / 4033 |
| warm-1-module-const | 2.37 / 2.11 | 100 / 100 | 1618 / 1616 |
| warm-2-observe-target | 2.4 / 2.51 | 100 / 99 | 2042 / 2642 |
| warm-2-gateway-returns | 2.45 / 2.14 | 100 / 100 | 2037 / 2244 |
| warm-2-predicate-mode | 2.21 / 2.31 | 100 / 100 | 2430 / 2244 |
| warm-2-factory-deps | 2.27 / 2.09 | 100 / 99 | 2032 / 1209 |
| warm-2-class-returns | 2.03 / 1.94 | 100 / 100 | 3822 / 2038 |
| warm-2-module-const | 2.24 / 2.26 | 100 / 100 | 2922 / 1830 |
| direct-1-module-const | 5.75 / 4.19 | 100 / 100 | 1608 / 1799 |
| direct-1-class-returns | 3.21 / 3.65 | 100 / 100 | 1619 / 2934 |
| direct-1-factory-deps | 2.66 / 2.61 | 100 / 100 | 2263 / 2454 |
| direct-1-predicate-mode | 3.01 / 3.16 | 100 / 100 | 1419 / 2045 |
| direct-1-gateway-returns | 2.59 / 2.8 | 100 / 100 | 2076 / 2461 |
| direct-1-observe-target | 2.44 / 2.66 | 100 / 100 | 4108 / 2250 |

## Implementation and checks

Only `src/project/semantic/value_flow/edges.rs` and the new test module
`edges/parallel_tests.rs` changed in Rust. A small pair keeps its chain.
After checking the entire chain for a duplicate, insertion of distinct key
16 builds a set from the preceding 15 keys and the new key. Each key keeps
the full optional step and packed filter. Subsequent attempts insert once
into that set. The pair index retains its growth policy and maps each pair
to the same first ID across rehash. A self-link there is unambiguous even
at zero because real parallel links increase. No ID is reserved for it.
All checked narrowing and the existing end sentinel remain in place.

Only membership uses hashing. Incoming and outgoing links, including the
saved last ID of an open walk, still determine traversal. Escape, widening,
relink and private wakes can repeat transfers. The index lives for the
append-only graph and checks the same identity on each attempt. No lookup
result is cached. Solver code, watches and key escapes are unchanged.

`focused.sh` ran the edge tests including the scaling cases. All 15 passed.
The new threshold test covers repeated duplicates through 15, 16 and 17
keys, ID zero, both snapshot boundaries and accounting. At promotion
`examined` charges 15 scan reads, 15 copy reads and 16 inserts. Thereafter
it charges one attempt, independent of internal hash probes. The reference
test compares a vector of complete identities with the index, both ordered
walks and the first IDs across growth for 32 pairs with shared steps and
filters. The replay test solves a graph and searches sinks. Twenty of 21
caught receivers share a prototype that later escapes. Each of those
twenty needs the located unknown and the two-step catch and escape
witness. The unrelated receiver must have no such unknown.

`mutate.py` seeded one change at a time on a disposable copy. The control
passed. Each selected test failed by assertion with exit 101. See
`mutations.diff`, `mutations.log` and `defect-<seed>.log`. Seeds change
promotion timing, omit old or new keys, undercount copies, overrun walk
boundaries, merge steps or filters, suppress a transfer, lose a witness or
broaden a filter. The last three lost receiver 16, left only the catch
step, and leaked an escape to the unrelated receiver respectively.

| Test | Detected seeds |
| --- | --- |
| `only_distinct_keys_promote_and_existing_walks_keep_their_end` | early, late, first, sixteenth, copies, incoming, outgoing |
| `indexed_pairs_match_a_linear_reference_across_growth` | step, filter |
| `caught_receivers_escape_on_prototype_replay_with_their_own_witnesses` | missing, witness, leak |

`validate.sh` saved the complete foreground Command Center output and
preserved failures. An initial lint run
(`vrun-01429eb0-23d0-4803-b415-69389f963498`) flagged iterator methods
in the tests. The final assertions compare ordered vectors. Format,
lint, focused tests and seeds were repeated. The full Rust suite ran
alone on the final Rust sources, followed by the registered harness for
`tools/value-flow-oracle.test.mjs` (37 passed, zero skipped).

| Check | Validation ID | Receipt |
| --- | --- | --- |
| format | vrun-c0ffebd4-a6a7-4d49-aedb-fb26832bb4e1 | format.log |
| lint | vrun-62ae5f2d-3342-4bc2-aa09-26e8e83db8c5 | lint.log |
| test | vrun-77a6fc02-a14e-4d1c-a682-5f1e86af3e17 | test.log |
| oracle | vrun-ebcc851a-e14e-42e7-8399-872c6308672e | oracle.log |

Rust reported three platform skips.

- folded\_case\_extensions\_follow\_the\_file\_system\_case\_policy: the file system is case-sensitive, so `.TSX` is unsupported input
- declaration\_files\_are\_named\_by\_their\_exact\_spelling: case-sensitive file system
- input\_extensions\_follow\_the\_file\_system\_case\_policy: case-sensitive file system
