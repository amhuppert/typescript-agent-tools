# Capability F continuation handoff

Prepared 2026-11-06 for the next owner of `typescript-agent-tools#1`.
This is a point-in-time handoff, not a new design approval or acceptance waiver.

## Update 2026-11-30, Linux: read this first

Development continues on a Linux machine (Intel Core i9-9980HK, 16
logical processors, 62 GB, kernel 6.8, ext4, rustc 1.97.1), on branch
`cc/capability-f-9e0a21`, which carries the old branch's commits
unchanged. The section below, "Handoff 2026-11-30: start here", still
describes the work; where it names machine figures or macOS tools, this
section governs.

- **Seats (user, 2026-11-30).** Implementer Opus 5.5 high (`claude`,
  `opus`, effort `high`); blocking reviewers GPT-6.2 Astra xhigh (`codex`)
  and Gemini 4 Neon xhigh (`antigravity`, `gemini-4-neon`, effort
  `xhigh`); Fable 5.2 xhigh consultants for hard design or performance
  questions. Memory note `capability-f-workflow-models-linux`.
- **Limits on this machine (user, 2026-11-30)**, per frozen corpus root:
  350 G instructions retired (binding; `perf stat` `instructions`, user
  and kernel), 65 s wall time as the median of three quiet runs, and
  7.9 GB peak resident memory (GNU time maximum RSS), which replaces the
  4.5 GiB growth over the freed base. 30 s remains the final gate. Memory
  note `capability-f-linux-limits`. The session charter was not yet
  re-established in Command Center when this was written; the bundle's
  copy (version 15) is the text to restore.
- **Baseline at V6 (`3904ef1`), three passes:** every root `SAME as
  recorded`; 337.9 to 338.7 G instructions, medians 58.3 to 61.2 s
  (single runs 55.7 to 69.6 s: a desktop with background load near 3 and
  frequent thermal throttling), peaks 7,146 to 7,362 MB. With
  `MALLOC_ARENA_MAX=1` `module-const` peaks at 6,401 MB with the same
  answer: glibc's per-thread arenas hold about 750 MB. Notes and receipts:
  `.cc/temp/perf-investigation/linux-baseline-notes.md`.
- **The owner's scripts are ported to Linux** (`profile-run.sh`,
  `post-accept-*.sh`, `quiet-measure.sh`, `linux-lib.sh`; macOS originals in
  `macos-originals/`). They write the same summary lines the parsers read;
  "peak memory footprint" there means peak RSS.
- **Token-differential baseline** regenerated from V6's Linux release:
  `.cc/temp/perf-investigation/v6-linux-token/`.
- **The complete Rust suite passes on Linux** at `20be776`
  (`vrun-bee8c61d-1162-4e65-aeb5-bf97f6b0a9b0`), after run `run-80ca7089`
  fixed two platform differences in tests (a probe case whose compiler
  answer depends on file-name case, and Ubuntu's apport keeping a service
  killed by `SIGXFSZ` alive for about a second). Format, lint and
  `semantic` pass.
- **Disk.** Full debug info in about 360 test binaries needs about 75 GB;
  `/home/alex/github/typescript-agent-tools/.worktrees/.cargo/config.toml`,
  outside the repository, sets `debug = "line-tables-only"` for the `dev`
  and `test` profiles, and a full suite then needs about 30 GB.
- **Corpus and compilers.** The frozen corpus was recreated from the
  `remote-ai-manager` repository at `aa484f4` with bun 1.3.14 (in
  `.cc/tools/`) and `--ignore-scripts`; every source and configuration
  checksum matches. Twelve extraneous packages of the old copy are not in
  the lockfile and no source imports them. The pinned compilers and the
  upstream TypeScript clone are under the canonical checkout's `.cache/`.
- **Default process limits fail the corpus on Linux.** Every root exceeds
  the default `TSPARSE_MAX_MEMORY_MB` of 6144 MiB, and about half exceed the
  default 60 s deadline; the measurements set both explicitly.
- **V7 re-scoped by the user (2026-11-30)**, after a Fable 5.2 consult: no
  value-flow count limits (`value_flow_entries`, `value_flow_edges` and
  `value_flow_limit` are dropped; the process watchdog is the only
  value-flow budget); default `TSPARSE_MAX_MEMORY_MB` 8192 MiB and
  `TSPARSE_QUERY_TIMEOUT_MS` 120 s for all operations, the deadline to be
  revisited with the 30 s work; `ENVELOPE.md` states one value-flow request
  at a time on a 16 GiB machine. An answer-preserving increment for glibc's
  arenas follows V7, before V8. Memory note
  `capability-f-v7-scope-decisions`.
- **V7 accepted (2026-12-01), commit `7be1ef7`.** Run `run-2bfd9017`, five
  rounds. The watchdog is value flow's only budget; defaults 8192 MiB and
  120 s. Owner's checks on the accepted bytes: six roots `SAME as
  recorded` at 338 to 339 G instructions and 7,152 to 7,216 MB peak (wall
  90 to 92 s on a throttled processor at 87 to 97 °C, not a quiet
  reading); token records identical to V6's; the upstream sweep summary
  identical to V6's on Linux (`post-v7-upstream-summary.txt` is now the
  baseline; the Mac summary differs by file-name case); the complete
  suite failed only the parse-ahead timing test
  `an_earlier_failure_stops_a_worker_building_a_large_later_file`
  (131 ms against about 108 ms), which passed alone. Follow-ups outside
  the plan: that timing test's bound on a throttled machine; the 30-minute
  server limit of the registered `harness-test`, which
  `tools/type-flow-families-oracle.test.mjs` exceeds here, and the stale
  60-minute sentence in `docs/validation.md`; a test in
  `tests/project_cli.rs` that leaves one service running per suite. V8
  owns making the service client's 300 s wait follow the configured
  deadline. Next: the glibc arena increment, then V8.
- **V7k accepted (2026-12-01), commit `6b479d5`.** Run `run-c517cc60`, three
  rounds. One `malloc_trim(0)` between fact collection and solving, owned
  by `src/allocator.rs` and doing nothing outside Linux with glibc, gives
  back about 500 MB that the background release of load-only state leaves
  free in the loading threads' arenas (an arena cap saved more but cost
  1 to 9 G instructions). Owner's checks: six roots `SAME as recorded` at
  339 G instructions with peaks of 6,608 to 6,721 MB (V7: 7,152 to
  7,216 MB); token records and the sweep summary identical to V7's. The
  service's settled memory after a value-flow request is 3,925 MB, above
  the 2,471,798,784-byte ceiling: a V8 obligation. Wall time read 91 to
  94 s on 2026-12-01 at the same instructions (user time about 50%
  higher than on 2026-11-30): the processor is throttling, so wall-time
  readings on this machine need a cool machine first.
- **V8 is split (owner, 2026-12-01).** V8a: display caps (`--limit`, 200
  results, 50 unknowns, 16 steps), the continuation command and every agent
  surface. V8b: byte identity through the service, the refresh journey, the
  client's wait following the deadline, and giving memory back after a
  served request (both obligations in the plan's V8 entry).
- **V8a accepted (2026-12-01), commit `b5804cd`.** Run `run-ceab89a4`.
  Display caps (`--limit`, 200 results, 50 unknowns, 16 steps), the
  continuation command (transport-free, owner's ruling), every agent
  surface. Whole-answer comparisons now need `--limit all`; the owner's
  scripts add it (`VF_LIMIT_ALL=0` for older binaries).
- **V8b accepted (2026-12-01), commit `e8e8225`.** Run `run-a643cfad`,
  eleven rounds. Service/direct byte identity, the refresh journey, the
  client wait max(300 s, own deadline + 15 s) with two gaps the user
  signed off (a service with other limits; queue time), and the memory
  release after a value-flow answer. A 2,000-line wait protocol from the
  first rounds was reverted by the user's decision.
- **C-V1 done (2026-12-02), commit `ee495f6`.** Run `run-ecc0985c`.
  `docs/value-flow-c-v1-evidence.md`: every root answers as recorded, all
  within 350 G, 65 s median of three and 7.9 GB on this machine; 25
  service answers byte-identical to direct; settled service RSS
  2,389,630,976 bytes, under the ceiling; unknowns identical to V5. Its
  "Recorded obligations" table is the list to settle with the user
  before D. Wall time on a cool machine is about 44 s a root; the laptop
  clamps to its base clock when hot (88 to 94 s).
- **User decisions after C-V1 (2026-12-02).** Over-approximating
  obligations accepted (V4p 1-3, V7b 1, 2, 4, V4e-2 1-2; mixed tuples not
  modeled); assumptions A and C accepted; one summaries increment; then
  C-N1. Memory notes `capability-f-obligation-decisions-2026-12-02`,
  `capability-f-cn1-linux-rules`, `capability-f-settled-gate-linux`.
- **O1 (`ecd6afe`)** fixed object-pattern member targets and void-0
  defaults (one destructuring rule) and records every C-V1 obligation's
  final state in the plan. **V4h-3 (`80ef074`)** summarized `sort`, `at`,
  `shift`, `entries`, `splice`, `pop`, `reduce`, `findIndex`, `reverse`,
  `unshift`, `findLast`, `findLastIndex` and `Array.from` of project
  collections; roots at about 341 G.
- **C-N1 on Linux.** `bcba3ba` recorded it blocked (git-lfs absent, macOS
  input paths). git-lfs is now installed (`git lfs pull` once per
  worktree). C-N1c (`746e725`) remaps captured inputs exactly and measured
  C-N0 rebuilt from `1d20353` here: every correctness, equality and timing
  gate passes; BackendModelInfo's Mac breach does not reproduce. The user
  restated the settled gate as 1.05 x C-N0's settled RSS here
  (5,071,266,816 bytes). **N-trim (`e9470dd`)** releases allocator memory
  after `--constructs`, member `--references` and loads: Q5 settles at
  2,153,058,304 bytes. Record: `docs/flow-corpus-checkpoint-linux.md`.
- **Before D, open for the user:** the 30 s value-flow final gate (today
  about 44 s a root on a cool machine), the annotated-generator refusal
  (pending, no journey reaches it), the older Part N/P follow-ups in the
  plan (P1a generics concern, P1b continuation debt, blocked native
  proof), and the tooling items left for D (harness 30-minute limit, the
  parse-ahead timing bound, the leaked test service, review-replay).

## Handoff 2026-11-30: start here (development moves to another machine)

Work paused here at the user's request, after increment V6, so that
development can move to a machine with more memory. This section is the
entry point for the next owner. Everything below it is the record that led
here: the long "Update 2026-11-10" list is in order of time, and its last
bullets are the most recent lessons.

### Where things stand

- **Branch.** All work is committed on
  `csm/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-3-746a03`,
  which branches from commit `1d20353` of `main`; its head is the commit
  that adds this section. It has never been pushed, merged or released;
  those stay the user's decisions. The working tree is clean and no run is
  active.
- **Capability F Part V (`tsparse --value-flow`) is implemented through V6.**
  Accepted this session, newest first:

  | Increment | Commit | What it is |
  | --- | --- | --- |
  | V6 | `290a6f3` | the search pairs each call with its return |
  | V5 | `95df3c8` | end-to-end proof of the unknown table, 32 cases |
  | V7j | `deaeb3f` | compact property-lookup records |
  | V4f-c | `480fdf6` | a thrown value leaves the project without a record per exit |
  | V4f | `840aaa4` | `throw`, `catch` and rejection |
  | V4h-2 | `a1c1401` | `Map` and `Set` summaries |
  | V7i | `d3d7115` | margin restored under the ceilings |
  | V4h-1 | `1115218` | array method summaries |

  Earlier increments are in "Update 2026-11-10" and in
  [the plan](flow-plan.md), which has a dated status entry for each.
- **The governing charter is version 15** (a copy is in the bundle). Its
  limits for the six frozen corpus roots: 400 G instructions retired per
  root, the binding measure; 65 s of wall time on a quiet machine as the
  median of three runs; 4.5 GiB (4,832 MB) of request growth over the loaded
  project. The 30 s limit is the final gate, judged later with
  demand-driven facts. An increment over a limit is not accepted without the
  user's decision.
- **Last measurements on the old machine** (Intel Core i9-9880H, 16 logical
  processors, 17 GB of memory, macOS 15.7.7, rustc 1.99.1):
  all six corpus roots keep their recorded
  answers on the branch head's code, in 382 to 387 G instructions and 60.5
  to 63.4 s, with peaks of 5,882 to 6,092 MB, which is 4.2 to 4.4 GB of
  request growth over a freed base of about 1.72 GB. The token differential
  and the upstream sweep are as expected. See the plan's V6 status entry.

### What was not done before the move

- **The complete Rust suite has not run on the bytes of V5 and V6.** It last
  passed on V7j (`vrun-03319d77`). V5 and V6 ran the library root, every
  `tests/value_flow_*.rs` root and the runtime oracle in their runs. Run
  `cctl validate run test --scope full --queue-if-busy --timeout 2h` first
  on the new machine; it also proves the new environment.
- **The handoff's older sections were not rewritten.** "Resume here" and
  what follows it date from 2026-11-06 and are superseded wherever this
  section or the 2026-11-10 list says otherwise.

### First steps on the new machine

1. **Get the branch.** It exists only on the old machine. The user carries
   it as a git bundle (made from `origin/main..<branch>`; fetch it into a
   clone that has `origin/main`) or pushes it.
2. **Restore the unversioned context.** Unzip the handoff bundle at the root
   of the new worktree; its paths are relative to that root, under `.cc/`,
   which this repository ignores. `.cc/handoff/README.md` lists the contents
   and the old absolute paths that scripts and token samples still contain
   and that need rewriting.
3. **Recreate the frozen corpus** with `.cc/handoff/corpus/README.md` (the
   Command Center repository at commit `aa484f4`, four overlay files,
   `bun install --frozen-lockfile`, a checksum list to verify it), and clone
   the upstream TypeScript repository at the commit that file names, for the
   sweep.
4. **Prove the environment:** `cctl validate run format`, `lint`,
   `test --scope full` and `semantic`. `docs/validation.md` says how the
   pinned TypeScript 7.0.2 compilers are found.
5. **Re-baseline before any measurement is compared.** Build a release of
   the branch head (`cctl validate run storage-benchmark-build`) and run the
   six roots with `.cc/temp/perf-investigation/post-accept-corpus.sh`. Every
   root must print `SAME as recorded` against
   `.cc/temp/v7b/corpus-answers/`. Record instructions, wall time and peak
   footprint of each root on the new machine.
6. **Put the limits to the user again.** The charter's figures are this
   machine's. On another processor the same binary retires a different
   number of instructions and takes a different time, so 400 G and 65 s mean
   nothing there until restated. Bring the user the new machine's readings
   of the branch head beside the old ones and ask for the limits in the new
   machine's terms. On the old machine the head sat about 4.5% under the
   instruction limit and about 5 s under the wall-time limit. The memory
   limit is a footprint in bytes and should carry over, but measure it: page
   size and allocator differ between processors.
7. **Regenerate what embeds this machine.** Saved release binaries and token
   records stayed behind. Token records contain absolute project paths, so
   the "previous accepted records" for the token differential must be
   produced again on the new machine from the branch head
   (`.cc/temp/perf-investigation/post-accept-all.sh` shows the commands).

### What comes next in the plan

In order, from [the plan](flow-plan.md); read each entry before briefing it:

1. **V7, the budget rule.** `Limits` gains value-flow limits with tests just
   under, at and over each. The plan's V7 gate text (30 s and 2 GiB, "stop
   phase V and return to design") is superseded by the charter's limits
   above; the measurement and the limit tests remain.
2. **V8.** Display caps (defaults 200 results, 50 unknowns, 16 steps) with a
   continuation command, identity of service and direct answers, a refresh
   journey, and every agent surface. Answers today are uncapped: one thrown
   error object has about 28,000 unknowns in its sinks.
3. **C-V1**, the corpus checkpoint through the service; V5's evidence has
   its baseline distribution of unknowns.
4. **D**, completion, with the final validation batches the plan lists.
5. **Recorded obligations** must each be closed or accepted by the user
   before D (charter, "review bound"). They are in the plan's status entries
   of V4p (deferral-reason order, a RegExp dynamic store and `flags`, a
   class-walk test), V7b (a derived class's `external_code` after a
   turn-away, two witness shapes, the dynamic-import summary), V4e-2 (a
   nested impossible default, a query rooted at an empty binding, a default
   that evaluates to `undefined`, two object-pattern defects), V4h-1 (array
   methods not summarized: `sort` 163 calls, then `at`, `shift`, `entries`,
   `splice`, `pop`, `reduce`), V4h-2 (positions in entry pairs,
   `Array.from` of a `Set`, `forEach` and the `Set` iterators) and V4f
   (`using` scopes, promise methods, a generator's parameter defaults, every
   construction site of an error class listed at a `catch`).
6. **Part N and the rest of Capability F** are as the older sections of this
   document and the plan describe; nothing in them changed this session.

Ways to buy time or memory, none measured since they were recorded:
collapsing unfiltered copy cycles in the solver; an exact optimization of
the property lookups on values that came through a `catch` binding (1.06 M
lookups, about 17 G instructions); a growth policy for the edge vector (it
reserves 940 MB for about 510 MB in use, not resident); leaving test files
out of the analyzed universe (2,200 of the corpus's 5,325 files), which
changes what `closed_project` means and has not been put to the user.

### How the work is run

- **Roles.** The run owner (this role) writes each brief, rules on the
  implementer's questions and the reviewers' findings, runs the checks on
  the accepted bytes and commits. Implementation and review happen in
  Command Center runs (`cctl run launch --file <payload>`).
- **Seats (user, 2026-11-29).** Implementer GPT-6.2 Astra at high reasoning
  (Codex backend); two blocking reviewers, GPT-6.2 Astra xhigh and Fable 5.2
  xhigh. The exact settings are in the memory note
  `capability-f-workflow-models` (exported in the bundle) and in every
  launch payload of the bundle, for example
  `.cc/temp/perf-investigation/v6-launch.json`.
- **Briefs.** The bundle has every brief of this session
  (`.cc/temp/perf-investigation/*-brief.md`, `*-launch.json`) and every
  ruling (`*-answer-*.md`). What made them work is in the 2026-11-10 list:
  measure first and stop lines with a question to the owner; three kinds of
  accepted difference with a family script; tests "shown to fail without
  the behavior they pin"; the reviewers' blocking test (a lost flow or a
  wrong `complete`, and a named place in the corpus's production code);
  have the implementer measure a release of the reviewed source whenever a
  review fix touches solver code.
- **Owner's checks on accepted bytes.**
  `.cc/temp/perf-investigation/post-accept-all.sh LABEL TREE
  PREVIOUS_TOKEN_DIR [yes|no]`: release build, the six roots on a quiet
  machine against the recorded answers, the token differential, the
  upstream sweep and, with `yes`, the complete Rust suite. A change of
  tests and documents only needs no corpus pass.
- **Commits.** The owner commits the accepted tree itself, so that the
  committed bytes are the reviewed ones. Find the accepted tree in
  `cctl run audit --view=reviews --context=<run>.agent --full --json --
  <run>` (the receipt `snapshot:git:<tree>:…` of the accepted candidate);
  verify that the working tree equals it
  (`GIT_INDEX_FILE=<tmp> git read-tree HEAD`, `git add -A`,
  `git write-tree` with the same temporary index); then
  `NEW=$(git commit-tree <tree> -p <head> -F <message file>)`,
  `git update-ref refs/heads/<branch> $NEW <head>`, `git read-tree $NEW`,
  `git update-index -q --refresh`. That bypasses the pre-commit hook, so
  regenerate the Codex package afterwards with
  `skill-sync plugin --from plugins/tsparse --to plugins/codex/tsparse
  --override` and commit it with the plan and handoff update. Messages end
  with the co-author line the session's instructions give.
- **Standing constraints.** Stay inside the session worktree. No push, merge
  or release without the user. Never a bare `git stash`. `--apply` and
  `tools/editing-flows.mjs` write files: use a disposable copy. Never edit
  `plugins/codex` by hand. Do not edit tracked files while a run is active.
  The frozen corpus directory is read-only. `~/gitlab/tsz` is read-only
  reference, never built or run, and its `AGENTS.md` is not ours. Nothing
  about the user or the project goes into requests to outside services.
- **Scope rules the user set (charter).** New work covers the constructs the
  Command Center corpus uses. A result may be wrong on code almost never
  seen in practice when that buys speed or simplicity, each such assumption
  with the user's sign-off (seven are adopted and listed in the charter).
  Existing functionality may be removed when it serves only code outside
  that scope and causes hard performance or review problems. Avoid
  redundant validation.

### What is in the bundle and what stayed behind

The bundle (`.cc/handoff/README.md` inside it has the full list): the
charter; the ticket's attachments; the documents and scripts the runs
produced; the owner's briefs, launch payloads, rulings, questions,
measurement notes and check scripts; the recorded corpus answers; the token
samples and their programs; an export of the 22 shared memory notes; and the
recipe and checksums for the frozen corpus.

Stayed on the old machine, about 41 GB under `.cc/temp/`: build directories,
saved release binaries of each accepted increment, raw answers, token
records, sweep outputs, and each run's local receipts, which the evidence
documents cite by path. None of it is needed to continue; a receipt that a
later question depends on would have to be produced again.

## Update 2026-11-10: read this before "Resume here"

Charter version 3 records two decisions approved on 2026-11-10. They replace the
next step described under "Resume here"; the rest of this document is still
accurate history.

- **Sequencing.** The C-V0 gate no longer blocks V4. First correct three solver
  complexity defects in `src/project/semantic/value_flow/solve.rs` with unchanged
  answers, then continue V4 to V8. The limits of 30 s direct and 2 GiB request
  growth are unchanged and judged on all six roots at V7. Every value-flow
  increment adds a test that fails on worse-than-linear growth of solver work.
  Whole-request corpus diagnostics with raised limits are allowed as evidence.
- **Uncertainty model.** A reviewed design revision of Part V comes before any
  implementation of it: unknowns are located where the selected flow meets
  external or unsupported code, and results state a new assumption about
  external code and prototypes.

What the 2026-11-10 whole-request investigation measured on `observe-target`
(desktop under load; diagnostics, not gate measurements):

- The request completes in about 7 minutes with about 8 GiB peak footprint. The
  answer has 0 origins and 1,140,013 unknowns (486 MB), because the corpus runs
  in global-fallback mode. All six roots report the same unknowns.
- 48% of samples are one scan of `exact_lookups` in `Solver::propagate`; 30% are
  replayed property lookups. The solved graph is small: 6.0M nodes, 3.5M edges,
  5.4M value entries.
- A scratch copy with the three defects fixed returns a byte-identical answer in
  78 s (solve 338 s to 19 s). Fact collection (about 30 s) is then the largest
  phase.
- The scoped boundary mode from C-V0l grows faster than quadratically: 500
  external calls and 500 property reads in one file take 158 s.

Artifacts are local and ignored: `.cc/temp/perf-investigation/` (profile,
counters, `scratch-solve.diff`, synthetic projects, `profile-run.sh`). The
conversation is `74adc42e-fdad-43d3-8141-bbb8b8976666`.

Progress since then:

- **Solver defects corrected (accepted 2026-11-10).** Run
  `run-d4de5eb0-90d0-4c5c-8587-ba0da9430f6a`; both reviewers passed candidate 2.
  Lookup watches now have one owner, `value_flow/solve/watches.rs`. Answers are
  unchanged on 1,350 exact comparisons and on two corpus roots; `observe-target`
  now takes about 70 s. See
  [the evidence](value-flow-solver-complexity-evidence.md). The limits are still
  not met.
- **Run-to-run variation fixed:** answers no longer depend on hash order; see [the determinism evidence](value-flow-determinism-evidence.md).
  Run `run-81134d6c-b6c8-4147-9364-e4582572fae2`, accepted 2026-11-11. The
  registered `lint` check now rejects unordered hash iteration in the
  value-flow module.
- **Open finding: `finish_descriptors` repeats passes.** On a chain of private
  stores across classes its work grows four times per doubling. The ignored
  test `chained_private_stores_finish_in_linear_work` fails today and becomes
  the regression test. It needs an incremental finishing pass and is not yet
  scheduled; the corpus does not show it.
- **Uncertainty design accepted (2026-11-11).** Run
  `run-e1d35d1d-2825-409c-aa0a-92220f1b445d`, candidate 10. Part V of
  [the design](flow-design.md) is revised in place, with the argument and 47
  runtime probes in [the companion](value-flow-uncertainty-design.md). Unknowns
  are located where the selected flow meets external or unsupported code.
  Every result states three assumptions: `closed_project`,
  `unmodified_builtins` and `source_semantics` (charter version 5). Nothing of
  it is implemented yet.
- **V4a1 accepted (2026-11-11).** Run
  `run-02821049-27f5-47f4-8014-9ada43184b71`. Escape runs through chained
  hubs; every answer is unchanged outside witness paths. See
  [the evidence](value-flow-v4a1-evidence.md).
- **V4a2 accepted (2026-11-11).** Run
  `run-68e52e66-4841-47a2-8042-1048cc9bbe20`. The pairwise boundary relations
  are gone and every result states the three assumptions. A generated file
  with 2,000 external calls and 2,000 reads of a never-escaped literal answers
  `complete` in 0.2 s; before, 500 of each took 158 s and every read reported
  every call. Corpus answers barely change yet, because the envelope stays
  until V4b. See [the evidence](value-flow-v4a2-evidence.md).
- **Owner rulings during V4a**, recorded in the plan's V4a status entries:
  tests not about script behavior became modules by a last line `export {};`;
  script-program differences are classified by a module-copy rule; four red
  cases moved to V4b; markers stay keyed by (hub, reason) until V4b re-keys
  them.
- **V4b-1 accepted (2026-11-12).** Run
  `run-bf4ce191-9ff8-4ef1-84e9-a2060cb1417e`. Solver-side sources of
  project-wide effects are local, and markers are one per reason per slot.
  Corpus unknowns per answer fell from 1,140,013 to 1,016,990. See
  [the evidence](value-flow-v4b1-evidence.md).
- **V4b-2 accepted (2026-11-12).** Run
  `run-4cb7cc2c-e902-4d25-b1f6-b4de5a2d164d`. `await`, async functions,
  patterns, spreads, iteration, `throw` and `catch`, `using`, JSON modules and
  external literal `import()` have an interim local treatment; identifier
  forms, generators, `arguments`, `new.target`, `import.meta`, side-effect
  imports, unrepresentable names and invalid forms have their final one.
  Corpus unknowns per answer are now 860,033. See
  [the evidence](value-flow-v4b2-evidence.md).
- **V4b-3 accepted (2026-11-13).** Run
  `run-e6508598-78bf-47d8-9d01-90a98e40f54a`. Every JSX element is the call the
  compiler's transform emits for its file, decided by one owner,
  `src/project/program/jsx.rs`. Corpus unknowns per answer are now 737,614. A
  factory that is a bare `eval`, `import` or `return` keeps the project-wide
  effect until the next candidate (owner ruling `451c350d`). See
  [the evidence](value-flow-v4b3-evidence.md).
- **V4b-4 accepted (2026-11-13).** Run
  `run-4b90f1f6-57ae-4e09-b48a-28c9f2dbd3ff`. Decorators, direct `eval`, both
  kinds of `import()`, module namespace objects, exported expressions, the
  special JSX factories, enums and namespaces (interim) and every accessor
  shape have a located treatment. An inventory over 652 projects and the
  corpus found no syntax kind that still reaches the catch-all; V4b-5 showed
  that inventory was incomplete. **No corpus
  root starts the envelope any more:** three roots answer `complete`,
  `predicate-mode` has 1 unknown, and `class-returns` and `module-const` have
  220 each, against 737,614 per root before. See
  [the evidence](value-flow-v4b4-evidence.md).
- **Cost after V4b-4.** The located model costs more than the envelope did on
  the corpus: the six roots need about 10.2 GB peak and 92 to 133 s, and fail
  with `SemanticMemoryLimit` at 9,400 MiB. Corpus diagnostics now need
  `TSPARSE_MAX_MEMORY_MB=14000`. The 30 s and 2 GiB limits are judged at V7.
- **V4b-5 accepted (2026-11-14); V4b is closed.** Run
  `run-58f12b76-95ba-4fbb-85bd-afb486ea1c87`, seven candidates. The envelope
  code is deleted and no code path relates every runtime value to one unknown.
  The corpus answers and the 3,144 comparison requests are byte-identical to
  V4b-4's. Answers changed only for three families of programs that
  TypeScript rejects, each from the project-wide unknown to a located one:
  misplaced private names, object-literal methods and accessors in
  destructuring targets, and JSDoc type syntax in annotations. The deletion
  saved no measurable memory. See [the evidence](value-flow-v4b5-evidence.md).
- **Syntax without a rule fails the request.** There is no generic fallback.
  Syntax that reaches the fact walker without a value-flow rule fails with
  `Internal` (exit 2), naming its kind and location (owner ruling 4). Three
  review rounds had shown that a generic deferral cannot be sound, because
  the write targets of unclassified syntax are not known. A source program
  that reaches this failure is a missing rule: give the form its own rule.
  Inventories that found none on the final code: a 7,940-program placement
  sweep, 656 fixture and probe projects, the six corpus roots, and the
  upstream TypeScript 7.0.2 test corpus (13,028 of 14,935 units had their
  facts collected; the rest fail to load). V5 decides whether to make the
  classification exhaustive at compile time.
- **Where the cost is (measured 2026-11-13 on the V4b-4 sources).** One
  corpus root ends solving with 6.7 million nodes and 9.9 million edges.
  `size_of::<Edge>()` is 232 bytes, because each edge embeds a public `Step`
  with its own strings; edges take an estimated 3 to 4.6 GB of the 10.7 GB
  peak. The duplicate-edge index, the B-tree value sets, the nodes and the
  adjacency lists take about 1 GB each. Of about 100 s, fact collection is
  about 19 s, solving 60 s and freeing the graph 9 s; inside solving, 22% is
  hashing integer keys with the default hasher and 15% is the allocator. The
  notes and the probe are in `.cc/temp/perf-investigation/census-v4b4-notes.md`.
- **Representation increment accepted (2026-11-14).** Run
  `run-70f310a8-f3d7-4960-aa36-34a07c52a6b7`, four candidates. An edge is 32
  bytes and owns no text, the duplicate-edge index allocates nothing for a
  pair joined by one edge, and integer-keyed containers use the crate's
  FxHash (`FastMap`, `FastSet`). Every comparison and corpus answer is
  byte-identical and counted solver work is unchanged. On the corpus the six
  roots now take 68 to 70 s and peak at 8.1 to 8.3 GB (before: 97 to 107 s
  and about 10.2 GB), so they fit under 9,400 MiB again. See
  [the evidence](value-flow-representation-evidence.md) and the dated entry
  at the plan's V7 section.
- **The edge estimate above was too high.** Compact edges saved 1.2 GB of
  peak, not the estimated 3 to 4.6 GB. A memory timeline of one root shows
  about 2.2 GiB resident after project load, about 5.5 GiB at the end of
  fact collection and about 7.5 GiB at the end of solving, so fact
  collection adds more than solving does. V7 must attribute memory phase by
  phase before choosing what to shrink; the evidence lists the allocations
  it saw remaining.
- **V4c accepted (2026-11-15).** Run
  `run-281c8d54-b672-414a-a6a3-d29db7ab49b2`, four candidates. Async calls
  yield the function's one `async_result`; `await` is PromiseResolve and an
  async `return` is thenable resolution with watched `then` and `constructor`
  lookups; a project `then` or `constructor`, an unknown, or a field of an
  escaped object makes a located deferral at the site. Rejection routing
  waits for V4f. Runtime oracle fixtures `async-await` and `async-return`
  show the PromiseResolve against thenable difference under Node. The six
  corpus answers are unchanged, because none of their flows passes through an
  `await` or an async call; peaks rose by about 0.1 GB. Known precision
  limits: every call of one async function shares one promise, and a value
  that escapes only through the promise it resolves counts as escaped. See
  [the evidence](value-flow-v4c-evidence.md).
- **V4d accepted (2026-11-18).** Run
  `run-ad35be00-526e-408c-804d-ebfe5834f565`, twelve candidates and thirteen
  review rounds in about 51 hours. A literal `import()` is an `async_result`
  at every use; a JSON module is one `json_module` origin per file; enums and
  namespaces are one object per merged declaration with reverse mappings;
  `import x = A.b` is a snapshot of `A.b`; answers are the same at ES-module
  and CommonJS output. The binder alone decides what a value name denotes.
  See [the evidence](value-flow-v4d-evidence.md).
- **Post-acceptance checks on V4d's accepted bytes (2026-11-22, release
  `a0e5b50b…`).** The six corpus roots give the answers recorded in
  `.cc/temp/v4d/corpus-answers/`, with peaks of 8.3 to 8.5 GB; walls were 116
  to 226 s under a machine load average near 10, so they say nothing about
  speed. The upstream TypeScript corpus sweep collected facts for all 11,657
  units that load, with no "no value-flow row" failure and no other error.
  `.cc/temp/perf-investigation/post-accept-corpus.sh` runs the corpus roots
  on one binary and compares with recorded answers.
- **Why V4d took so long, and the rules that came out of it.**
  - The increment bundled five areas, and two blocking reviewers found two to
    five new counterexamples every round. **Split later increments by
    area.**
  - Three rounds of fixes to one cause went by before a ruling named the
    cause. **Rule on a repeated cause at its second occurrence.**
  - One ruling ("a selected name answers as a read") contradicted the
    design's root table and caused later findings; another asked for an
    unbounded sweep and cost a six-hour turn. **Check a ruling against
    `docs/flow-design.md` before sending it, and give every requested job a
    size or time budget.**
  - Each fix round repeated about an hour of whole-project evidence. The
    project memory note `avoid-redundant-validation-in-runs` holds the rule:
    cheap checks per candidate, whole-project evidence once and again on the
    accepted bytes, never re-run a baseline.
  - Before resuming a halted run, read the acts in `cctl run show`; a resume
    also lifts a pause the user set.
- **Charter version 6 (2026-11-17): review bound.** Once a Part V increment
  has failed three review rounds, its owner may bound the review to the
  latest round's fixes and regressions from the pre-increment baseline. Other
  new counterexamples are recorded in the plan for a named later increment.
  Every recorded obligation must be closed or accepted by the user before D.
- **V4g. Selection roots** in [the plan](flow-plan.md) holds the obligations
  V4d's bounded review recorded: selection of a member declaration after the
  program deletes the member or rewrites its owner's prototype, the own name
  of a declaration merged in from an ambient namespace, and a direction
  check that the pre-V4d binary also fails.
- **Charter version 7 (2026-11-22): commits at logical checkpoints.** The
  run owner commits each increment's accepted bytes on the session branch
  after acceptance and its post-acceptance checks. Seats do not commit. No
  push, merge or release. Work accepted before the decision is one catch-up
  commit: build it from V4d's accepted snapshot, git tree
  `2e046198fb0f034c5d03e017fb6712776af46830`, with `git commit-tree`, then
  commit each later accepted snapshot the same way. Command Center records
  every candidate's tree; `cctl run audit --view=reviews --round=<round>
  --full --json` shows it as `"evidence":"git:<tree>"`. Do this only while no
  run is active, then move the branch with `git update-ref` and refresh the
  index with `git read-tree`.
- **V4e-1 accepted (2026-11-23), commit `1e2de1e`.** Run
  `run-088e0c06-4444-44e0-a2a0-03ef20bb1248`, three candidates, one failed
  review round. Object patterns, object rest and object spread are modeled;
  array patterns and the patterns of `for … of`, `for … in` and `catch` heads
  keep their interim deferral. The catch-up commit through V4d is `f73efa5`.
  The upstream-corpus sweep on its bytes is clean. See
  [the evidence](value-flow-v4e1-evidence.md).
- **V4e-1 made the corpus stop answering.** The root `module-const` hits the
  600 s diagnostic deadline (2.31 T instructions, 13.7 GB; V4d: 426 G,
  8.3 GB). Two causes were found, in this order.
  1. The solver carried every located unknown as its own value. **Fixed by
     the marker run, commit `a560baf`** (run
     `run-9fe029a3-3b5a-46a0-af07-7f470e83f3bf`, six candidates, bounded
     review after four failed rounds): every slot holds at most one unknown
     marker per reason, search recovers the sites with one backward walk,
     nothing is keyed by an unknown's identity, and the message at a shared
     location is the winner of a fixed precedence. See
     [the evidence](value-flow-markers-evidence.md). The corpus root still
     stops at the deadline (2.68 T instructions, 11.5 GB): unknowns are 6.5%
     of 45 million stored values.
  2. **Owner-only work repeated per receiver.** A sampled profile of the
     marker binary put 58% of the solve in `Solver::dynamic_access`. The
     owner's first reading, that dynamic lookups replay in full on every
     public change, was wrong: a run briefed on it measured first and found
     0.17 replays per lookup (run `run-a8fe0554`, cancelled with no change;
     `.cc/temp/dynamic-replay/confirming-measurement.md`). The multiplier was
     about ten receivers per (operation, owner, key), each repeating the
     owner's reads. **Fixed by commit `8608e6a`** (run
     `run-cfda0d91-8b26-46ce-852e-7920eb731e25`, four candidates): the owner
     part of a property access runs once per (operation, owner). Link calls
     at the same worklist tick fell from 89.4 M to 36.7 M, but the tick came
     only about 10% sooner, and the root still stops at the deadline (2.72 T
     instructions, 12.4 GB). See
     [the evidence](value-flow-owner-sharing-evidence.md).
  3. **What remains is spread out, not one defect.** At the deadline the
     marker binary held 45 million stored values, nearly all real origins,
     16.3 million edges and 151 million (operation, receiver, owner)
     lookups. Dynamic lookups iterate about 68 keys per run. Queued prototype
     definitions replay every dynamic lookup and store per receiver (found by
     the owner-sharing run, not changed). The post-marker upstream sweep was
     clean (11,657 units, no `Internal`).
  V4e-1 also recorded a self-spreading accumulator shape (quadratic entries,
  about cubic steps, no unknown) for V7; on the corpus root the spread and
  rest copies are about 1% of the worklist.
- **Rule for solver changes that keep answers.** Compare with the previous
  binary in layers: outcome, results, and unknowns by reason and location
  must match; messages and witness paths are listed and explained. Exact
  message equality cannot be required of a change that removes identity or
  reorders the solver; requiring it cost the marker run three rounds.
- **Reviewer 1 is GPT-6.2 Astra xhigh since the marker run** (user
  instruction of 2026-11-22).
- **Key walk accepted (2026-11-23), commit `96335f3`.** Run
  `run-535ae827-21df-41e8-b79e-51ac6c7d3273`, six candidates, bounded review
  after four failed rounds. A dynamic-key lookup walks an owner's keys once
  per (operation, owner); key visits per dynamic run fell from about 87 to
  1.7. The root still stops at the 900 s deadline (3.39 T instructions,
  12.5 GB). The upstream sweep on its bytes is clean (11,657 units, no
  `Internal`). See [the evidence](value-flow-dynamic-walk-evidence.md).
- **Charter version 8 (2026-11-23): scope and pragmatic correctness.**
  - New work supports only constructs that occur in the Command Center
    corpus; anything else is deferred to a later breadth session unless
    trivial.
  - A result may be incomplete or wrong on valid code almost never seen in
    real projects, when that buys speed or simplicity. Each such assumption
    needs the user's sign-off. In review, a counterexample built on such
    code is advice.
  - The plan's entry "Order and scope of the remaining V4 and V5 work"
    applies both to V4e-2, V4e-3, V4f, V4g and V5.
- **Charter version 9 (2026-11-23): six adopted assumptions.** Prototype
  chains are fixed at creation; accessors come only from class or
  object-literal syntax; a computed key never names a special property;
  `delete` removes nothing for the analysis; only real promises are awaited;
  conversions run no project code. Property access is to be rebuilt on them
  and the watch-and-replay machinery removed.
- **Charter version 10 (2026-11-24): removing existing functionality.**
  Existing functionality may be removed when it both serves only code
  outside pragmatic correctness that the corpus does not need, and causes
  performance problems that are hard to overcome or repeated review
  failures. It is a standing rule: the run owner decides, records the
  evidence for both conditions in the plan, lists the dropped behavior in
  the coverage documentation and reports it. First use: accessors under a
  computed key (V4p-1).
- **tsz (user, 2026-11-23).** Before designing, look for an existing
  solution in tsz (`~/gitlab/tsz`, commit `0b4641a`, read only; do not build
  or run it). `AGENTS.md` carries the instruction; the survey is the project
  memory note `tsz-survey-2026-11`. Worth taking: compact nodes with side
  tables, sorted-vector value sets, cycle collapsing, a prototype-chain
  summary, parsed trees kept across service requests, parallel per-file
  facts with an ordered merge. Its performance claims are asserted, not
  measured: treat them as hypotheses.
- **Corpus census (production code, 3,035 files; text searches, hits
  inspected).**
  - Absent: enums, namespaces, `import x =`, `export =`, `using`, private
    `#names`, static blocks, `eval`, `with`, `new.target`, `__proto__`,
    `setPrototypeOf`, `Object.create`, prototype assignment, `for … in`,
    definitions of `toString`, `valueOf`, `then` or `Symbol.toPrimitive`.
  - Rare: decorators 7, `Symbol.iterator` 4, `arguments` 4,
    `Object.defineProperty` 6 or 7, getters and setters about 70,
    `new Proxy` 1, `call`/`apply`/`bind` 43, `for await` 18, generators 32.
  - Common: `for … of` 2,020, array destructuring 881, spreads 4,634,
    `throw` 1,913, `catch` 1,556, dynamic `import()` 500, classes 243,
    `instanceof` 666, `delete` 242, computed-key access about 2,100.
- **Replays are what keeps the corpus root from answering (owner spike,
  2026-11-23).** With a throwaway switch that makes a public change replay
  no lookup, `module-const` answers: 380 s, 1.01 T instructions, 14.3 GB
  peak, V4d's 33 results plus the three destructured variables V4e-1 adds.
  Replaying only every-name watchers runs out of memory at 2.53 T
  instructions. The fixpoint holds 69.8 M values and 24.4 M edges. Notes,
  patches and binaries: `.cc/temp/perf-investigation/replay-spike-notes.md`.
- **This machine distorts corpus timings.** It has 17 GB of RAM and is in
  use. Above about 10 GB of footprint a run swaps: one replay-off run took
  902 s and did not finish, and the same request finished in 380 s an hour
  later. Compare instructions retired, not wall time, and read `user` and
  `sys` from `/usr/bin/time -l`.
- **V4p-1 accepted (2026-11-24), commit `d7e7067`.** Run
  `run-a61f82f1-6592-42fe-9b3e-7d44cb6f55e0`, eight candidates, bounded
  review after three failed rounds, three owner rulings. A public change of
  an object runs no lookup again. A dynamic-key load reads one per-owner
  union of own data fields; literal-key members are installed before
  solving; copies follow stored or defined names only. Accessors under a
  computed key are removed under charter version 10. All six corpus roots
  answer again: 716 to 725 G instructions, about 140 s and 11.6 GB peak
  each. The token differential and the upstream sweep on the accepted bytes
  are clean. See [the evidence](value-flow-property-replay-evidence.md) and
  the plan's V4p entry, which lists three obligations for V4p-2.
- **What V4p-1's review taught.**
  - An answer-changing increment needs three kinds of accepted difference
    from the baseline: an adopted assumption, a recorded removal, and a
    correction. The brief allowed only the first and lost a round to it.
  - State a ruling's requirement as the measurable property. "Examined once"
    was held literally against two constant re-examinations; "does not grow
    with later names" was what mattered.
  - The real regressions the review caught were on ordinary code (an escaped
    promise's unknowns, a spread losing an initialized field, a private
    lookup not run again on escape). Keep both blocking reviewers.
- **Where the time goes now (profile of `d7e7067`, 2026-11-24).** One root
  takes about 135 s of CPU: `Solver::propagate` 79%, fact collection 12%,
  dropping the graph 8%. Inside the solve, value-set inserts
  (`BTreeSet<Id>`), the allocator, per-arrival overhead in `propagate` and
  edge creation dominate; `Solver::access` is 21%. Notes:
  `.cc/temp/perf-investigation/v4p1-profile-notes.md`. To symbolize a
  `sample` report of the release binary, use
  `.cc/temp/perf-investigation/symbolize-sample.py`.
- **The limits are far away.** The six-root limits judged at V7 are 30 s and
  2 GiB of request growth; a root now takes about 140 s and 11.6 GB. V4d's
  bytes took 211 s and 8.3 GB with less modeled. Constant-factor work on the
  solver core will not close a gap of that size alone; whether the limits
  need a different architecture (solving on demand for the selected value,
  or a solution kept by the service) is an open design question.
- **V7a accepted (2026-11-24), commit `f96e33a`.** Run
  `run-ecfff39d-9ad7-4b87-ac25-35d02a8754dd`, five candidates, bounded
  review after four failed rounds, three owner rulings. An arrival reads
  only the per-slot tables marked for its slot (`Marks`, set only by
  `SlotTable`'s own operations) and copies no edge list; `ValueSet`
  replaces `BTreeSet<Id>` in the same order. Every output is byte-identical.
  On `module-const`: 618 G instructions and 10.4 GB peak, against 720 G and
  11.6 GB. Owner checks on the accepted bytes: all six roots give their
  recorded answers, the token differential is byte-identical, the upstream
  sweep is unchanged. Freeing the graph at exit (7 to 8 s) stays: skipping
  it needs a switch in the public session interface. See
  [the evidence](value-flow-solver-core-evidence.md).
- **Where the values sit (V7a's counter run).** 73.7 M values in 7.45 M
  slots; 5.3 M slots hold one value; 68% of all values are in the 34,215
  slots holding more than 1,024, the largest in
  `src/lib/shared/deep-equal.ts` (about 23 K each). Unfiltered cycles join
  up to 21.8 M values (450 K groups, the largest 1.24 M slots), and
  single-source chains another 7.8 M.
- **A cap on value-set size halves the cost without changing a corpus
  answer (owner spike, 2026-11-24).** Dropping values beyond 256 per slot,
  all six roots give their recorded answers in 323 to 331 G instructions,
  about 62 s and 8.5 GB each. At 1,024 `module-const` takes 476 G; at 64 it
  loses one unknown. Below 256 the remaining cost is fact collection, the
  graph's memory, load and teardown. The spike drops values silently; a
  design would leave one located unknown in a slot that fills up, which
  changes answers on ordinary code and so needs the user's sign-off. Notes:
  `.cc/temp/perf-investigation/value-cap-spike-notes.md`.
- **Charter version 11 (2026-11-25): assumption 7, the value-set cap.** A
  slot that more than a fixed number of distinct values reach is not tracked
  value by value; it holds one located unknown with its own reason. Signed
  off on the owner's silent-drop measurement.
- **V4p-2 design run cancelled (2026-11-25).** Six review rounds and 57
  blocking findings without acceptance: first against a static chain and
  constructor model the design added, then against how each plain removal
  meets other code. A paper design of solver semantics does not converge
  under adversarial review; propose, measure and review a removal as code.
  The plan's V4p entry keeps its measurement: conversions, promise probes,
  key bits and `delete` cost under 3 s together, so their removal waits;
  927 prototype link slots come from dynamic stores that might spell
  `__proto__` (cost unmeasured); the watch tables hold about 0.77 GB.
  Draft and findings: `.cc/temp/v4p2-design/`.
- **V7b accepted (2026-11-26), commit `a5ab87a`.** Run
  `run-60db485a-3dce-47a9-b34c-55b7d0b04c46`, seven candidates, bounded
  review after four failed rounds. A slot holds at most 256 distinct
  values (`Graph::admits`); the value that would exceed it gives the slot
  one `too_many_values` unknown at its own site; a later value is not
  stored and gets the existing treatment of a value reaching an unknown,
  under the new reason. Owner checks on the accepted bytes: each of the six
  roots takes 329 to 334 G instructions, about 58 s and 8.7 GB (before:
  about 620 G, 10.4 GB). Four answers are unchanged; `class-returns` and
  `module-const` keep every result and unknown and gain the same eight
  `too_many_values` unknowns. Token differential byte-identical, upstream
  sweep unchanged. New recorded answers:
  `.cc/temp/v7b/corpus-answers/accepted-*.json`. See
  [the evidence](value-flow-value-cap-evidence.md); the plan's V7b entry
  lists four obligations (over-reported `external_code` for classes turned
  away at a full slot, two witness-path shapes, a dynamic-import summary).
- **Where the time goes now (profile of `a5ab87a`).** Of about 46 s on the
  semantic thread: solving 25 s, fact collection 16 s (4 s of it re-parsing
  files), dropping the graph 5 s; project load adds about 6 s on its own
  thread. Resident memory is about 2.1 GB after load, 5.6 GB after fact
  collection and 6.8 GB after solving. Notes:
  `.cc/temp/perf-investigation/v7b-profile-notes.md`.
- **Distance to the limits.** 30 s and 2 GiB of request growth, against
  about 58 s and about 6.6 GB of growth. Candidates, none briefed: skip or
  background the teardown (5 s; needs a crate-internal path, since the
  graph is dropped inside the session call); fact collection per file in
  parallel with an ordered merge (16 s on one thread today); collapsing
  unfiltered cycles and chains (re-measure after the cap); the
  `__proto__` candidates from dynamic stores; node and table layout for
  memory, after a phase-by-phase attribution.
- **Direction (user, 2026-11-26): performance first.** Then, on the memory
  census: charter version 12 replaces the 2 GiB growth limit for value-flow
  by a ceiling of 4.5 GiB (4,832 MB) of request growth over the loaded
  project, to be met by layout work; 30 s is unchanged; building facts only
  where the selected flow goes is deferred to a later session.
- **V7c accepted (2026-11-26), commit `93926da`, documents only.** The
  memory census of one request by phase and structure
  ([evidence](value-flow-memory-evidence.md)): footprint 2.06 GB after
  load, 4.25 GB after fact collection, 8.83 GB after solving; nodes,
  edges with adjacency, storage and name maps, location-keyed maps and
  steps hold most of 7.8 GB counted. Freeing a request's data after its
  answer was tried and withdrawn; the evidence lists four faults and the
  conditions for a later attempt. The brief had gated it on one wall-time
  pair taken while the machine swapped: do not gate on wall time here.
- **V7d accepted (2026-11-27), commit `d8368db`.** Run
  `run-a5590898-1553-404b-a093-5563c28a2889`, four candidates. A node is 28
  bytes (was 88) with rare data in one side table and one shared text
  table (`value_flow/nodes.rs`). Byte-identical on the strict set, the token
  sample and all six roots; upstream sweep unchanged. Growth over the
  loaded project at the end of solving: 6,773 MB to 5,511 MB; peak
  footprint about 7.5 GB; each root about 53 s and 322 G instructions. See
  [the evidence](value-flow-node-layout-evidence.md).
- **V7e accepted (2026-11-27), commit `361a98d`.** Run
  `run-ab8170de-9865-43d1-8f15-585a262f1c29`, source unchanged through its
  review. Messages and boundary sites key on a 20-byte `Place`; messages
  are handles into the shared text table; step parts are 32 bytes and the
  step index stores ids only. Byte-identical on the strict set, the token
  sample and all six roots; upstream sweep unchanged. Requested bytes fell
  948 MB; growth over the loaded project at the end of solving is 5,052 MB,
  about 220 MB over the 4,832 MB ceiling; peak about 6.8 GB. The load
  baseline moved by more than that gap between runs, so the ceiling needs
  a clear margin and more than one run. See
  [the evidence](value-flow-map-and-step-layout-evidence.md).
- **Brief wording that cost review rounds in V7c to V7e.** Say which
  commands use the profile wrapper (only corpus requests). Ask for tests
  "shown to fail without the behavior they pin", not "written first". Do
  not gate a change on a single wall-time pair. Tell reviewers that a
  process remark that does not bear on the outputs or the measurements is
  advice.
- **V7f accepted (2026-11-27), commit `b051b26`: the memory ceiling is met.**
  Run `run-159e49ed-1919-4f32-b402-07143156e3ee`. `value_flow/edges.rs` owns
  edges, per-node lists linked through the edges (16 B per node, 28 B per
  edge) and the duplicate-edge index; a walk misses an edge added while it
  runs, as before. Byte-identical on the strict set, the token sample and
  all six roots; upstream sweep unchanged. Growth over the freed base at
  the end of solving is 4,383 to 4,417 MB on three runs, at least 415 MB
  under the 4,832 MB ceiling. Each root: 306 to 311 G instructions, about
  48 s, 5.9 to 6.1 GB peak. See
  [the evidence](value-flow-edge-layout-evidence.md). A flat store per
  direction tied on bytes and instructions; its census footprint read 113
  to 197 MB lower for reasons not found.
- **Measuring memory here.** Report growth over the freed base, from more
  than one run: the load line moves by hundreds of MB (about 621 MB is
  sometimes still live at the load marker).
- **Distance to the 30 s limit.** About 48 s per root. By the V7b profile:
  solving about 25 s, fact collection 16 s on one thread (4 s of it
  re-parsing), dropping the graph 5 s, project load 6 s on its own thread.
- **V7g accepted (2026-11-27), commit `6a77f71`.** Run
  `run-b7d51742-c3db-45d7-b29a-83323e13f051`, seven review rounds, three
  owner rulings, bounded review. Files are parsed ahead of fact collection
  on two workers with a lookahead of eight (`src/analysis/ahead.rs`),
  consumed in order; `Source::syntax` still decides what tree a request
  uses. Two shared owners changed to bound a worker's remaining work after
  a failure: the parser's UTF-16 table and `Ast::walk`. Byte-identical on
  the strict set, the token sample and all six roots; the complete Rust
  suite and the semantic check pass on the accepted bytes. Fact collection
  14.8 s to 12.4 s; a root takes 43 to 46 s. See
  [the evidence](value-flow-fact-time-evidence.md).
- **What fact collection consists of (V7g's measurement, 15.9 s before the
  change).** Parsing again 3.8 s; graph mutation about 4.1 s; walking and
  maps 2.6 s; line and column locations 2.0 s; project queries 1.2 s. Only
  parsing separates cleanly: the walk is interleaved with about 390 graph
  calls, and node ids depend on the order files are visited. Not done:
  building per-node locations with each tree (about 2 s), and finding why
  the collecting thread got about 1 s slower with trees from workers.
- **Measuring a phase.** A plain binary shows no phase boundary. Take phase
  times from marker builds with two timestamps only, on alternating pairs;
  take request figures from the shipped binaries.
- **V7h withdrawn (2026-11-27).** The answer before the free measured 1 to
  2.4 s, not 5: the layout work had made freeing fast. Doing it properly
  ran into the binary and the library being separate crates; three
  candidates touched thirty files. Cancelled after two failed rounds;
  nothing shipped. The plan's V7 section records the shape to use if it is
  resumed (a public `execute_then` with a deliver callback). Draft:
  `.cc/temp/v7h/`.
- **Where a root stands (commit `6a77f71`).** 43 to 46 s, 311 to 316 G
  instructions, about 6 GB peak, growth under the 4.5 GiB ceiling. Profile:
  solver about 18 s (property lookups about 7 s; edge creation, spread
  copies, value inserts and dispatch 1.5 to 3.5 s each), fact collection
  about 12 s, project load about 6 s on its own thread, freeing about 2 s.
  Notes: `.cc/temp/perf-investigation/v7g-profile-notes.md`; decode a
  `sample` report with `.cc/temp/perf-investigation/sample-summary.py`.
- **Charter version 13 (2026-11-27): interim time limit, back to
  features.** Until time work resumes each of the six roots must answer
  within 60 s on a quiet machine and within 400 G instructions; memory
  stays under 4.5 GiB of growth; an increment over either is not accepted
  without the user's decision. 30 s remains the final gate, judged with
  demand-driven facts in a later session.
- **Time candidates left for that later work.** Locations built with each
  parsed tree (about 2 s); collapsing unfiltered cycles (not measured since
  the cap); no prototype links from computed-key stores (assumption 3; not
  measured); the answer before the free through `execute_then`.
- **V4e-2 accepted (2026-11-28), commit `963eecb`.** Run
  `run-b133ff9a-8274-4403-b90e-f065754051c8`, seven review rounds, two
  owner rulings. Array patterns, array rest and spread, and `for … of` over
  arrays go through the iteration rule spread arguments use; elements stay
  index-insensitive; non-array operands keep their located unknown. Owner
  checks on the accepted bytes: all six roots keep their recorded answers
  in 321 to 327 G instructions, 47 to 50 s and about 6 GB peak (ceilings:
  400 G, 60 s, 4.5 GiB of growth); the strict set is byte-identical; 23 of
  9,962 token requests move from the deferral to the flow; the upstream
  sweep is unchanged; the complete Rust suite passes. See
  [the evidence](value-flow-v4e2-evidence.md); the plan's V4e-2 entry lists
  the obligations (a nested impossible default, a query rooted at an empty
  or undefined-only binding, a default that evaluates to `undefined`, and
  two V4e-1 object-pattern defects).
- **What ends contrived review findings.** "Ordinary code" did not, across
  six rounds. This did: a counterexample blocks only if a modeled form
  loses a real flow and the reviewer names a place in the corpus's
  production code with the same shape. Put it in the reviewers' focus from
  round one.
- **Leftover processes.** A mutant test run that hangs can leave test
  binaries running for hours (three were found after V7g, two at full CPU).
  Check `ps` for `target/debug/deps` binaries before measuring.
- **Built-in methods are the next limit on real-code yield.** The corpus's
  production code calls `.map(` 2,863 times, `.push(` 2,145, `.filter(`
  1,239, `.find(` 633, `Map`/`Set` `.get(` 1,512 and `.set(` 678, and has
  805 `new Set` and 635 `new Map`; each call is an `external_code`
  boundary today. 104 of 2,043 array patterns are mixed tuples (31 outside
  tests), so positional tuples matter less.
- **Charter version 14 (2026-11-28): built-in collection methods before
  V4f.** First array methods (V4h-1), then `Map` and `Set` (V4h-2), then
  `throw` and `catch`. A summary applies only to a receiver the project
  created; anything else keeps today's located unknown. The plan's V4h
  entry holds the census.
- **V4h-1 accepted (2026-11-28), commit `1115218`.** Run
  `run-440ddd35-17dd-4900-99f7-634c6fd1445a`, two review rounds. Thirteen
  array methods carry values on arrays the project created
  (`solve/array_methods.rs`: `push`, `map`, `filter`, `find`, `forEach`,
  `some`, `every`, `flatMap`, `slice`, `flat`, `includes`, `indexOf`,
  `join`); every other receiver and method keeps the external boundary.
  Owner checks on the accepted bytes: all six roots keep their recorded
  answers; 365 to 369 G instructions and 55 to 57 s (ceilings 400 G and
  60 s); peak 6,236 to 6,576 MB; strict set byte-identical; one of 9,962
  token requests differs; upstream sweep unchanged; complete Rust suite
  passes. See [the evidence](value-flow-array-methods-evidence.md).
- **V4h-1 used most of the margin.** Peak rose by about 450 MB. Over the
  freed base of about 1.72 GB, growth is now 4.5 to 4.86 GB against the
  4,832 MB ceiling; over the load line it is 4.2 to 4.5 GB. Instructions
  are within 8% of their ceiling and wall time within 5%. The cost is
  values that now keep flowing: +25% inclusions, +17.6% edges, and 6,144
  full slots where there were 3,373.
- **The reviewers' blocking test worked.** With "a lost flow and a named
  place in the corpus's production code" in their focus from round one,
  V4h-1 took two rounds.
- **Not summarized, by the run's census of `module-const`:** `sort` 163
  calls on project arrays, `at` 21, `shift` 20, `entries` 20, `splice` 19,
  `pop` 19, `reduce` 19, `findIndex` 14, `reverse` 14, `unshift` 7.
- **V7i accepted (2026-11-29), commit `d3d7115`: margin restored, answers
  unchanged.** Run `run-0a809ff6-c336-4132-ac85-687f5602cf4c`, one round of
  fixes. V4h-1's memory was mostly capacity doublings: the duplicate-edge
  index (218 MB) and three escape tables (76 MB). What shipped: the index
  at 5 B a slot (436 to 168 MB), side-table records by kind (285 to
  101 MB), a `Place` in each step instead of the steps' file table, and
  token positions recorded on the parse workers (fact collection about 2 s
  shorter). Owner checks on the accepted bytes: all six roots keep their
  recorded answers in 358 to 362 G instructions and 54 to 56 s, with peaks
  of 5,800 to 6,089 MB, so growth over the freed base is 4.1 to 4.4 GB;
  the strict set and the token sample are byte-identical, the upstream
  sweep is unchanged and the complete Rust suite passes. See
  [the evidence](value-flow-margin-evidence.md).
- **The margin a feature increment has.** 38 to 42 G instructions, 4 to
  6 s and 460 to 750 MB. V4h-1 cost 44 G and about 500 MB. Footprint moves
  by 150 to 330 MB between runs of one binary, so judge memory on more
  than one run and on the census sum (4,871,790,759 B requested at the end
  of solving on `module-const`), which does not move. The metadata records
  are at 2,042,026 of 2,097,152: the next node-adding increment doubles
  that table (+84 MB).
- **Measuring one increment's memory** needs a census of the source just
  before it; a census row is retained capacity, not how full a table is.
  Tests of the parse-worker path must build under a request's control,
  because the controlled lexer takes its own trivia path.
- **Seats from the next run onward (user, 2026-11-29).** Implementer GPT-6.2
  Astra at high reasoning (Codex, `gpt-6.2-astra`, `reasoning: high`); the
  two blocking reviewers stay GPT-6.2 Astra xhigh and Fable 5.2 xhigh.
  This replaces the Opus implementer wherever this document names it.
- **An idea not yet put to the user.** An option that leaves test files
  out of the value-flow universe (2,200 of the corpus's 5,325 files) would
  cut cost far more than a layout step, but it changes what
  `closed_project` means. Raise it if `Map` and `Set` do not fit.
- **V4h-2 accepted (2026-11-29), commit `a1c1401`: `Map` and `Set`.** Run
  `run-172621e0-ed3d-4e69-9fe3-f70a8fd08ae1`, the first with the Astra high
  implementer; it finished in about 85 minutes with one full review round.
  `new Map(…)` and `new Set(…)` of the library global are project
  collections; `set`, `add` and a constructor's iterable store; `get`,
  `keys()`, `values()`, `entries()` on a `Map` and direct iteration read;
  `has`, `delete`, `clear` and `size` carry nothing.
  `solve/builtin_methods.rs` (renamed from `array_methods.rs`) is the one
  table. Owner checks: six roots keep their answers in 364 to 366 G and 54
  to 58 s, peaks 5,995 to 6,238 MB (growth 4.3 to 4.5 GB); earlier token
  requests byte-identical; sweep unchanged; complete Rust suite passes. See
  [the evidence](value-flow-collections-evidence.md).
- **Stop lines work, and what they must count.** The brief had the
  implementer measure `module-const` as soon as the core worked and ask
  before continuing past a stop line. It asked once: the census sum rose
  484 MB, of which 470 MB was the edge vector doubling its capacity with
  half in use. Unwritten capacity of an append-only vector is not resident
  (peak footprint did not rise), so a census stop line counts such a vector
  by its length, with a footprint line (mean of two alternating pairs)
  beside it. Hash tables count in full.
- **The census decides the method list, and the acceptance criteria must
  say so.** The brief named `forEach` and the `Set` iterators before the
  census existed; the corpus's production code never calls them on a
  constructed collection, and the charter keeps uncalled methods external.
  Write criteria as "the methods the census keeps".
- **Other sessions load this machine.** A six-root pass at a load average
  of 3.5 to 8.7 read one root at 64 s and 374 G; the same binary on the
  quieter machine read 56 s and 364 G. Check `ps` and the load average
  before the corpus pass, and rerun it rather than judge a loaded one.
- **Margin after V4h-2.** 34 to 36 G instructions, 2 to 6 s and 310 to
  560 MB.
- **Left for later by V4h-2:** exact positions in entry pairs (a `[k, v]`
  pattern sees keys beside values; one corpus shape turns `partial`),
  `Array.from` of a `Set` (20 production sites), `forEach` and the `Set`
  iterators, and the edge vector's growth policy.
- **V4f, V4f-c and V7j (2026-11-30): accepted by the user's decision of the
  same day (charter version 15); commits `840aaa4`, `480fdf6`, `deaeb3f`.**
  The interim time limit now reads: 400 G instructions per root is the
  binding measure, and wall time is 65 s on a quiet machine as the median
  of three runs. The memory ceiling is unchanged.
  - *V4f* (`run-d4a4769b…`, two review rounds): a thrown value reaches the
    `catch` binding that receives it, across calls (constructors with field
    initializers, accessors, callbacks) and through `await` and async
    `return`; a `catch` binding always carries its own `external_code`
    unknown; a throw in a generator body reaches the call's iteration
    deferral; constructing a project class that directly extends `Error`
    yields the instance. `using` scopes, promise methods and generator
    methods stay as they were.
  - *V4f-c* (`run-c901be9d…`): external thrown slots share one terminal and
    each escaping object or callable has one located unknown for its storage
    or entry, in place of a link from every thrown object to every exit
    (805 objects times 22,841 exits, 6.09 M edges).
  - *V7j* (`run-7edb2b07…`): `Watches::owner_parts` records go from 56 B to
    16 B (checked 32-bit indices, 16-bit ids of distinct `OwnerRead`
    states); the table goes from 478 MB to 143 MB.
  - Owner checks on the final bytes: six roots keep their recorded answers
    in 381 to 386 G, peaks 5,846 to 6,039 MB (growth 4.1 to 4.3 GB); wall
    time 59.1 to 59.5 s on five roots and 59.0 to 60.0 s on `observe-target`
    in three quiet reruns (61.8 s on its first run after the build); token
    requests byte-identical to V4f's; sweep unchanged; complete Rust suite
    passes. Evidence: [exceptions](value-flow-exceptions-evidence.md),
    [margin](value-flow-margin-evidence.md).
- **What V4f costs and why.** About 19 G instructions and 3.5 s, nearly all
  in solving: 1.06 M of the 1.12 M extra property lookups read a value that
  came through a `catch` binding, and the corpus's 1,037 `catch` bindings
  hold about 70 values each. Measured and not adopted: a cap of 32 or 64
  values on thrown slots and `catch` bindings (about 4 to 5 G back, and a
  handler can name fewer values), and routing only decided promises (about
  13 G back, and it loses the rejection of every promise that reached
  external code, which is most of them here). One error object still has
  about 28,000 unknowns in its sinks.
- **A cost that arrives with a review fix is not in the first candidate's
  measurement.** V4f's first candidate measured cheap; review round 1's
  fix, which was right, tripled the values in thrown slots. Have the
  implementer build and measure a release of the reviewed source whenever a
  review fix touches solver code.
- **Measuring on this machine.** It throttles (`pmset -g therm`, processor
  limit under 100) after about an hour of builds and tests, and other
  sessions load it; both inflate instructions by 5 to 8% and wall time by
  far more. A pair counts only with the limit at 100 and a baseline run in
  its usual range; state an instruction stop line relative to the paired
  baseline. The first corpus run after a build reads 2 s slow. A census
  stop line counts an append-only vector by its length, a hash table in
  full. `post-accept-all.sh` waits for a quiet machine before the corpus
  pass and removes the idle service a suite run leaves.
- **Margin after the amendment.** 14 to 19 G against 400 G and about 5 s
  against 65 s. An increment that adds more than about 4% of
  solver work crosses the instruction ceiling. Recorded ways to buy time: collapsing unfiltered
  cycles (not measured since the cap), an exact optimization of
  catch-derived lookups (not measured), leaving test files out of the
  universe (2,200 of 5,325 corpus files; changes what `closed_project`
  means; not yet put to the user), and `execute_then` (1 to 2.4 s).
- **Checkpoint commits.** When a reviewed increment is over a ceiling and a
  follow-up will fix it, commit it marked as a checkpoint, so the follow-up
  is reviewed as a small diff; say in the message and the plan that it is
  not accepted, and run the owner's checks once on the final bytes.
- **V5 accepted (2026-11-30), commit `95df3c8`.** Run `run-761e426d…`, four
  review rounds. `tests/value_flow_unknowns.rs` has 32 cases, one per row
  of the design's unknown table for the forms the corpus uses, each
  asserting reason, exact location, reported direction, excluded direction
  and an unrelated `complete` value; the combined L1 to L13 scaling shape
  is a library test. No production code changed. The proof corrected stale
  text in the design's table and in the agent surfaces. Baseline for C-V1:
  `module-const --sinks` and `class-returns --sources` report 228 unknowns
  each (121 external calls, 88 property lookups, 11 external property
  reads, 8 full slots). See [the evidence](value-flow-unknowns-evidence.md).
- **A proof increment with no production change needs no corpus pass.**
  When only tests and documents change, the run's strict and token
  comparisons and test roots are the evidence; the owner verifies that the
  source diff is confined to test modules and commits.
- **V6 accepted (2026-11-30), commit `290a6f3`.** Run `run-31847eed…`, one
  full review round. The search pairs each call with its return: two modes
  in the one traversal of `search.rs`, summaries on demand with a fixpoint
  under recursion, and a release of the pending call at shared storage.
  Pairing only removes results; the six corpus answers are unchanged, and
  the cost is the search's 0.3 to 0.5 s. Two owner rulings, word for word in
  [the evidence](value-flow-matching-evidence.md): a value leaving by a
  throw is reported at the first exit the paired walk reaches, and a
  measurement pair counts only if both runs finish in under 70 s.
- **Next.** See "Handoff 2026-11-30: start here" at the top of this
  document: the move to another machine, then V7's budget rule, V8, C-V1
  and D.
- **Owner rulings during V4b**, recorded in the plan's V4b status entries:
  design section 5 and Part V are the contract and section 9 is an incomplete
  migration list; colliding definitions keep every candidate; a non-object
  prototype value is storage of its owner but no lookup candidate.
- **Disk.** Debug builds in this worktree add up to 50 GB of object files a
  day under `target/debug/deps` during a multi-candidate run. V7a halted on
  a full disk on 2026-11-24, with every tool call failing. Check `df -h .`
  before launching a run, and delete `*.rcgu.o` files there older than
  twelve hours (`-mmin +720`) when space is short; a brief should let the
  implementer prune them itself under 15 GB free.
- **Next increments**, from the amended V4 and V5 tasks in
  [the plan](flow-plan.md): V4a1 (new escape representation, answers
  unchanged), V4a2 (remove the pairwise boundary relations, add the
  assumptions to the output), V4b in several candidates (every envelope
  trigger gets its local treatment, then the envelope is deleted), V4c to V4f,
  V5. Each increment adds linear-growth shapes and a six-root corpus
  diagnostic.
- **Reviewers.** Every run or workflow context has two blocking reviewers:
  GPT-6.2 Astra xhigh (Codex, `gpt-6.2-astra`) and Fable 5.2 xhigh. The
  second reviewer was added on 2026-11-10. On 2026-11-22 the user replaced
  GPT-6 Astra with GPT-6.2 Astra for every run. This replaces "sole Astra
  xhigh reviewer" wherever this document says it. The session note
  `capability-f-workflow-models` has the exact seat settings.

## Resume here

Capability F is incomplete. The latest workflow, **C-V0q**, finished successfully
under its permitted insufficient-evidence outcome: offline analysis found no
supported removable cost in `Graph::transfer`, so production stayed unchanged.
Its sole Astra xhigh review, format and lint passed. **C-V0 remains failed and V4
remains gated.** No follow-up workflow has been launched by this conversation.

The latest actual first-root measurement, C-V0p, returned `SemanticDeadline`
after **60.707653537 seconds**. It was still running at 30.006 seconds before
sampling began. The final duration includes sampling disturbance; lifetime peak
RSS was **5,199,114,240 bytes**, which is not request memory growth. Neither the
six-root gate nor the remaining-feature projection has passed.

The next task is an owner design decision: reassess the remaining cost and choose
one concrete correction or architecture experiment with a falsifiable claim.
Do not treat another completed diagnostic as feature progress. In particular,
C-V0q does not justify replacing the transfer snapshot merely because it clones
a BTreeSet. A broader design change may be appropriate, but none is selected.

Before launching:

1. Read the authority and current evidence below; inspect the corresponding code.
2. State the engineering claim, evidence needed, and result that would reject it.
   Keep implementation correctness separate from a later performance claim.
3. Launch one bounded CC workflow with the current model preference. Preserve the
   failed gate and stop conditions. Routine authorized work needs no new user
   permission; contract or acceptance changes need the applicable Alignment path.
4. End the turn after launch. The run's question or terminal result wakes its
   owner. Do not edit its owned files while it is active.

## Workspace and authority

- Worktree: `/Users/alex/github/typescript-agent-tools/.worktrees/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-3-746a03`
- Branch: `csm/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-3-746a03`
- HEAD observed on preparation: `1d203535f29620e7c2c131ac127fafcad05e519f`.
- Session: `Ticket: Proposal: TypeScript navigation, analysis, and editing tools for agents (3)`.
- Previous owner conversation: `f0f15b70-85fc-46ce-89ae-f9f5f2975aad`.

There are extensive accumulated modified and untracked implementation files.
**The working tree, not HEAD alone, contains the accepted prerequisites.**
Preserve them. A new lane starting from committed HEAD will miss this work.
No commit, merge or release is authorized by the active Capability F decision.
Git tree IDs below are engine evidence snapshots, not claims of committed delivery.

Read these in order, using the later sections of the long plan on demand:

- [Active Alignment charter](../.cc/session-alignment/charter.md): approved
  remaining-F implementation authority and precedence over the original proposal.
- `AGENTS.md`: shared decision ownership, exact identities, failure preservation
  and behavior-level proof rules.
- [Flow design](flow-design.md) and [flow plan](flow-plan.md): reviewed contracts.
  Start at “Checkpoint C-V0,” V4–V8, and the trailing C-V0l through C-V0q entries.
- [V3 completion inventory](value-flow-v3-completion.md): implemented families
  versus later work and explicit deferrals.
- [Latest offline evidence](value-flow-c-v0q-evidence.md) and
  [latest measurement](value-flow-c-v0p-evidence.md).

The reviewed plan requires **all six frozen requests**, measured plus projected
remaining-feature cost, to fit **30 seconds direct** and **2 GiB request peak
growth above the same-process loaded baseline**. Failure returns Phase V to
design before V4. The current failure remains binding.

Other final obligations also remain: C-N1, BackendModelInfo construction-search
timing, final footprint, C-V1 and delivery validation. The charter permits
functionality development despite the old BackendModelInfo breach; it does not
declare that breach resolved. It sets warm member ceilings at 7,000 ms for
annotated/contextual and 4,000 ms for JSX, retains direct limits at 1.5× C-N0,
and retains the **2,471,798,784-byte settled-footprint ceiling**. Persistent
per-generation semantic caching remains deferred.

## Workflow settings and practice

The user's latest explicit preference (2026-11-29) is **GPT-6.2 Astra high
implementers** (Codex, `gpt-6.2-astra`, `reasoning: high`) with **two blocking
reviewers, GPT-6.2 Astra xhigh and Fable 5.2 xhigh**. This supersedes the
Claude Opus 5.5 implementer preference of 2026-11-02 and the sole Astra
reviewer. A run in flight keeps its seats. The durable session note
`capability-f-workflow-models` has the exact seat settings; check the
installed model IDs and parameter schema before launch.

Use `.agents/skills/command-center/cc-cli/SKILL.md` and
`.agents/skills/command-center/run-planning/SKILL.md`. `cctl` leaf help owns current
command and payload shapes. Delegate implementation/check/review work through
`cctl run launch` or `cctl run workflow`; historical launch payloads under
`.cc/temp/` are examples, not current policy. Do not poll a launched run.

Use registered `cctl validate run` checks. Bug fixes require a failing
behavior-level reproduction first, iterating on an explicit single test file.
Previous representation-only changes used exact baseline/final public-result
comparisons and the stated no-new-behavior test-first exception. Documentation
and offline analysis need consistency verification, not tests of prose.

Serialize Rust builds and tests within the worktree: concurrent rebuilds have
caused false build-stamp/service-startup failures. The broad harness selector can
run hundreds of expensive compiler-hook files when distribution surfaces change;
choose explicit relevant files after inspecting registered check behavior.
Preserve check tails and checked-byte hashes so later edits cannot be mistaken
for validated bytes. Read `capability-f-proportionate-workflows` for the user's
evidence-sizing agreement.

## Accepted implementation and evidence chain

The semantic implementation lives primarily in
`src/project/semantic/value_flow/{facts,graph,solve,search}.rs`; inspect actual
module names before editing. Public entry points include `src/value_flow.rs`,
`src/project/semantic/value_flow.rs` and `src/cli/value_flow.rs`. Regression roots
are `tests/value_flow_*.rs`; oracle/runtime machinery is under `tools/value-flow*`.

| Increment | Accepted result and limits | Evidence |
| --- | --- | --- |
| C-V0f | Compact Graph node representation; nominal size reduction at matching counts, not proof of physical-memory acceptance. | [Report](value-flow-c-v0f-evidence.md) |
| C-V0l | Scoped ordinary external-call boundaries, including shared-prototype implicit entry, binder-owned globals and preserved located inherited unknowns. Global fallback remains for unclosed domains. 37 Rust roots and five oracle/runtime checks passed. | [Report](value-flow-c-v0l-evidence.md) |
| C-V0m | Allocate syntax value slots through their consumer owner instead of unconditionally for every syntax node. Candidate 2 repaired computed-key consumers; 24 red/green cases, 802 exact comparisons, 35 Rust roots and five oracle/runtime checks passed. | [Report](value-flow-c-v0m-evidence.md) |
| C-V0o | Graph-owned indexed effect admission: lazy dense-ID bitset with ordered effects vector retained. 818 exact comparisons, 34 value-flow roots, library and five oracle/runtime checks passed. | [Report](value-flow-c-v0o-evidence.md) |
| C-V0p | One accepted-source release build and one frozen first-root execution; deadline failure. No production change. | [Report](value-flow-c-v0p-evidence.md) |
| C-V0q | Offline attribution only; no supported correction and no new execution. Full review and both engine checks passed. | [Report](value-flow-c-v0q-evidence.md) |

Latest production acceptance is **C-V0o candidate 1**, tree
`b7dfc5db31365278c7426451b03cd5825f5e059a`, run
`run-a2e72f5a-ea5f-4acf-90a2-2cc495bf4cf3`.
Its checked-byte manifest is `.cc/temp/c-v0o/checked-bytes.json` (6,460 files).
C-V0p and C-V0q leave production unchanged.

C-V0p candidate 1: tree `bf14fe5a2a7ee800660a2ff1f91abdba7a3b8cba`, run
`run-fb5e44e3-f1e4-4c86-b35d-5ab38c005106`.
Artifacts are under `.cc/temp/c-v0p/`; its 36-file index is
`artifact-hashes.json`. The measured release SHA-256 is
`317ced09743fd5b84cee424eaee00a3cc190f438479a9c80c2f47ce41fd6491e`.

C-V0q candidate 1: tree `ea4927f3b15d42a0454eb934e8ccacdd3410ddea`, run
`run-9f0ed495-7b24-48f6-a8ee-072f50f1e75e`.
During handoff preparation, the owner reread the full audit and verified all
11 indexed files against `.cc/temp/c-v0q/artifact-hashes.json`. There were no
mismatches. The audit records one full round, format/lint passed, and the sole
Astra xhigh reviewer passed with no findings or advice. Export receipt:
`.cc/temp/c-v0q-handoff-audit.json` (follow any artifact envelope it names).
The report and plan still say review pending because those are frozen submission
bytes. `.cc/temp/c-v0q/review-disposition.md` and the engine audit record the
later passing review; do not mistake stale submission wording for an open review.

For live review provenance, read leaf help then use:

```sh
cctl run show run-9f0ed495-7b24-48f6-a8ee-072f50f1e75e
cctl run audit run-9f0ed495-7b24-48f6-a8ee-072f50f1e75e --view reviews
```

Run completion, tested bytes, reviewer coverage and performance acceptance are
separate facts. A successful diagnostic run can accurately report a failed gate.

## What the investigations established

- Eager fact construction was initially a memory bottleneck. Node compaction and
  sparse syntax slots reduced representation cost but have not established the
  envelope. Historical nominal reductions are not physical RSS savings.
- C-V0n's instrumented capture measured facts at 33.52 s and initialization at
  1.75 s; propagation was censored. Its short sample supported indexing linear
  membership in `Graph::promote_effect`, producing C-V0o. These phase timings are
  from older instrumented bytes, not a current clean phase measurement.
- C-V0p still exceeded the deadline after that correction. Its one short sample
  showed `Graph::transfer` through call registration/dispatch. C-V0q mapped the
  offsets to required edge copies, adjacency growth, unknown-destination tests
  and replay. It did not establish a removable cost or significant transfer
  snapshot-cloning cost. Sample counts are not whole-request percentages.
- The earlier coarse file-demand prototype kept 5,160 of 5,325 files, 99.9676%
  of nodes and all edges/templates/bindings. That candidate was rejected; this
  does not prove all demand construction impossible. C-V0j's complete census
  lacked recoverable query-limit provenance, so its normal-limit performance
  remains unestablished. Preserve that qualification.
- C-V0l extracted a bounded ordinary-external-boundary prerequisite from V5.
  Remaining V5 stays after V4. Async and other unclosed domains still trigger
  global fallback; the frozen observe root contains async work. A finer demand
  scheduler was not selected after C-V0l.

For an architectural continuation, read
[residual design](value-flow-c-v0-residual-design.md),
[next-design proposal](value-flow-c-v0-next-design.md), and the C-V0h/i/j evidence
before repeating a rejected experiment. Scope a new hypothesis rather than
automatically launching another profile or another small container replacement.

## Lead for the value-set increment (V4p-1 review round 2, 2026-11-24)

Reported by the V4p-1 reviewer and not measured in this repository's
records: a program with *n* distinct `new C()` values assigned to one
`let`, and no property access, costs about 1.5 G / 5.4 G / 20.2 G
instructions at *n* = 1,024 / 2,048 / 4,096, on the key-walk bytes and on
V4p-1's candidate alike and whatever the query: fourfold per doubling,
quadratic in the origins one slot holds. It is value-set work, outside
V4p-1's scope, and it is why the V4p-1 scaling shape's whole-program cost
still grows faster than linearly in receivers at large *n* although its
lookups do not. Measure it again before the value-set increment (V7) and
treat it as one of that increment's targets.

## Measurement continuation, only if selected as the next task

The fixed requests are in
`fixtures/value-flow/command-center-c-v0/requests.json`, SHA-256
`5632a72ab7181e6429b8870ef6e77e447edba7b56dcfe7e66791e276d303467c`.
The sole approved historical command correction removed unsupported `--limit all`.
The roots are observe-target, gateway-returns, predicate-mode, factory-deps,
class-returns and module-const. Keep their selectors/directions from the manifest.

Corpus: `.cc/temp/command-center-aa484f4-corpus`, configuration
`tsconfig.native-corpus.json`. Preservation verifier:
`.cc/temp/c-n0/verify-local-corpus.mjs`. Read C-V0p's binding/capture artifacts for
exact paths, build inputs and toolchain. Ignored `.cc/temp` evidence is local:
another checkout or machine needs explicit artifact delivery, not just this doc.

First-root argv, with cwd set to the corpus:

```text
BINARY --value-flow --project tsconfig.native-corpus.json --at src/lib/specs/workflow-cleanup-port.ts:24:15 --sources --direct --json
```

For any newly authorized capture, record and assert the actual child environment
`TSPARSE_QUERY_TIMEOUT_MS=60000` and `TSPARSE_MAX_MEMORY_MB=6144`; compiled defaults
alone do not prove execution settings. Reuse the inspected bounded capture
harness with a 90-second outer timeout, process-group cleanup/reaping and
PID-matched wait4/monotonic timing. No detached processes. Keep registered build
and measurement execution serialized. Preserve the historical corpus and inputs.

A new bounded task must explicitly say how many requests/samples it permits.
C-V0q permitted none; its finish grants no automatic retry. Separate uninstrumented
timing, sample-perturbed timing, current footprint, lifetime RSS and request delta.
A request delta requires its own same-process loaded baseline. A passing first
root alone would still leave the other five and the projection unestablished.

## Remaining completion work

After the C-V0 gate is legitimately satisfied, continue the reviewed sequence:
V4 async/modules/patterns/exceptions; remaining V5 boundary/unsupported audit;
V6 paired call/return search; V7 representation/resource validation; V8 output
caps/service/distribution; C-V1 and final D/C-N1/F obligations. Consult the plan
for exact dependencies and acceptance rather than treating this list as a new
implementation specification. Current functionality and reviewed increments are
substantial, but neither whole-project completion nor final acceptance is claimed.

This handoff adds documentation only. No implementation, new benchmark, test
campaign or follow-up workflow was launched while preparing it.
