# Value flow C-V1: the corpus after V8

Checkpoint C-V1 of `docs/flow-plan.md`, run on 2026-12-01 against a release
of `e8e8225` (V8b, the last increment), on the Linux machine named in
`docs/capability-f-handoff.md` (Intel Core i9-9980HK in a Dell laptop, 16
logical processors, 62 GB, Linux 6.8, rustc 1.97.1). It measures and
inspects; no product or test code changed. Receipts are under
`.cc/temp/cv1/` (local, not committed).

**Result.** Every run of every root gives the recorded answer
(`.cc/temp/v7b/corpus-answers/`): 32 profiled direct runs, 24 direct runs
under default limits in four output forms, and 25 service answers. Every
root is inside 350 G instructions (337.9 to 339.1 G) and 7.9 GB peak
(6,596 to 6,742 MB). Every root is inside 65 s as the median of its
three passes: 43.6 to 44.1 s. Passes 2 and 3 were quiet throughout; pass 1
was throttled for `factory-deps`, `class-returns` and `module-const`, whose
medians are still 43.6, 44.0 and 44.0 s, since a throttled reading can only
raise a median. No third quiet pass was possible: from about 19:35 the
laptop's platform clamped the processor to its base clock on every run
(see "The machine"; owner ruling, `cv1-answer-1.md`).
Through one service with default limits, all 25 answers are byte-identical
to the direct ones, and the service settles at 2,389,630,976 bytes,
82,167,808 bytes under the 2,471,798,784-byte ceiling. The unknown
distribution is V5's exactly. None of the six roots has an unknown at an
`instanceof`; a supplementary root (a thrown error's sinks) has 139 against
library constructors, all `Error`-family but one. Of four hand-inspected
results, three are real and one (`null` behind a guard) is the documented
flow-insensitive approximation.

## Binary and method

- Release: `CARGO_TARGET_DIR=.cc/temp/cv1/target cargo build --release
  --offline --bin tsparse` at `e8e8225` (clean tree), binary sha256
  `80d60df4…`, build stamp `18ed46290064ec87-2f33b2`.
- Direct passes: `.cc/temp/cv1/pass.sh` and `pass-cool.sh`, copies of
  `post-accept-corpus.sh` that run each root through the Linux
  `profile-run.sh` exactly as it does (600,000 ms, 14,000 MiB, `--direct
  --json --limit all`, `perf stat` instructions, GNU time), reduce the JSON
  the same way and compare with `accepted-<root>.json`, keep the stdout, and
  write `linux-lib.sh`'s `state` before each pass and each root.
- Output forms and the service: `.cc/temp/cv1/forms.py`, default limits
  (no `TSPARSE_*` variable but the service directory).
- One binary ran everything: `.cc/temp/cv1/tsparse-e8e8225`, sha256 in
  `binary-sha256.txt`. The pass and forms logs record its hash; the two
  standalone `profile-run.sh` runs (`class-sources/`, `thrown-421/`) do
  not, because that script does not log it (their commands are in
  `drive3.sh` and this session's commands).

## The machine

The processor is clamped to its 2.4 GHz base clock at times; a clamped run
takes 88 to 94 s with 103 to 113 s of user time at the same instructions,
against 43 to 45 s and 52 to 54 s at full speed. Load stayed under 3
throughout (0.7 to 2.8). What clamps it:

- `thermald`'s only rule here is the skin sensor `TSKN` at 55 °C
  (`/etc/thermald/thermal-conf.xml`, sequential control). At idle `TSKN`
  falls about 1 °C per 30 s at idle, from 56 °C at 19:08:49 to 47 °C at
  19:13:25 and 45 °C at 19:13:45 (`idle-skin.txt`). A package-temperature cool-down (to 80 °C, then to
  70 °C after 60 s) did not prevent the clamp.
- With a cool-down before each root (load under 3 and `TSKN` at or below
  48 °C, at most 15 minutes; `pass-cool.sh`), passes 2 and 3 ran every root
  at full speed (19:14 to 19:33).
- From about 19:35 every run was clamped whatever the cool-down: after 25
  s, after 385 to 430 s of idling to `TSKN` 48 °C, and after a 360 s wait
  aimed at 44 °C (the sensor read 49 °C when the run started), runs took 88
  to 90 s. Two later attempts after the review (pass 6, 21:46 to 22:11)
  were clamped too: `module-const` after 185 s of cooling to 48 °C (92.8 s),
  and `class-returns` after the full 15-minute wait for 45 °C, during which
  `TSKN` did not fall below 49 °C (90.1 s). No RAPL limit had changed (200 W / 107 W) and no `thermald` cooling
  device was active; both fans were at maximum; the laptop was on mains with
  a full battery. The clamp then is the platform's, below what software
  reports. (The RAPL figures were read from sysfs during the session, not
  saved; the cool-down limit is logged on each `before` line from pass 6
  on, and was 48 °C before it except pass 5's `class-returns`, run with 44 °C.)

Runs are classed quiet when the load was under 3 and the user time under
60 s (full speed); every other run is listed as throttled. The wall-time
judgment is the median of passes 1 to 3, throttled readings included (owner
ruling, `cv1-answer-1.md`); later passes are extra readings. Two sessions ended while passes ran in the
background: pass 3's first attempt stopped after four roots
(`pass3-cut-by-session-end.txt`, all four quiet and `SAME`, kept as
readings), and three earlier pass-2 attempts were stopped by hand: one
before any root finished, to add the cool-down, and two after their first
root throttled under the package-temperature rules (kept as
`pass2-*aborted*.txt`; their raw `perf`, `time` and stdout files were
overwritten when the clean pass 2 reused the same directory, so only their
summary lines remain). Pass 4 stopped by hand after
four roots (one quiet, three throttled), and pass 5 after two (both
throttled).

## Direct: the gate on this machine

Machine state before each complete pass (`state`: time, mean MHz, throttle
events, load):

- Pass 1, 18:53:25: 3,582 MHz, load 1.20 2.50 2.52; roots 1 to 3 quiet,
  `factory-deps` partly clamped (53.5 s, 61.8 s user), `class-returns` and
  `module-const` clamped.
- Pass 2, 19:14:09: 2,717 MHz, load 0.84 1.69 2.11, `TSKN` 44 °C; every
  root quiet, each preceded by 0 to 35 s of cool-down to 48 °C.
- Pass 3, 19:26:24: 2,946 MHz, load 0.74 1.16 1.58, `TSKN` 47 °C; every
  root quiet, 0 to 40 s of cool-down each.

Each root's line in `pass{1,2,3}.txt` carries the same state before it.

| Root | Instructions (all runs) | Wall, passes 1 / 2 / 3 | Median of passes 1 to 3 | Quiet readings (median) | User time, quiet | Peak RSS (all runs) | Verdict |
| --- | --- | --- | ---: | --- | --- | --- | --- |
| `observe-target` | 337.9–338.9 G | 44.1 / 43.2 / 43.8 | 43.8 s | 5: 43.2–44.2 (43.8) | 51.9–53.0 s | 6,599–6,714 MB | inside all three |
| `gateway-returns` | 338.0–338.7 G | 44.6 / 43.9 / 44.1 | 44.1 s | 4: 43.9–44.6 (44.2) | 52.5–53.6 s | 6,596–6,626 MB | inside all three |
| `predicate-mode` | 337.9–338.8 G | 45.5 / 43.8 / 43.7 | 43.8 s | 4: 43.7–45.5 (43.8) | 52.5–54.0 s | 6,612–6,637 MB | inside all three |
| `factory-deps` | 338.0–338.8 G | 53.5\* / 43.6 / 43.3 | 43.6 s | 3: 43.3–43.6 (43.3) | 52.1 s | 6,607–6,742 MB | inside all three |
| `class-returns` | 338.3–338.9 G | 91.3\* / 44.0 / 43.9 | 44.0 s | 2: 43.9, 44.0 | 52.7 s | 6,631–6,711 MB | inside all three |
| `module-const` | 338.2–339.1 G | 93.6\* / 43.4 / 44.0 | 44.0 s | 2: 43.4, 44.0 | 52.1–52.8 s | 6,606–6,643 MB | inside all three |

\* throttled. "All runs" covers every profiled run of the root (passes 1 to
6, the cut pass 3 and the aborted pass-2 attempts; `gate-table.txt`, and
`pass6.txt` for the two runs after the review). Every one is `SAME as
recorded`. The "median of passes 1 to 3" column is the gate's median; for
`factory-deps`, `class-returns` and `module-const` it includes pass 1's
throttled run.

- **350 G instructions (binding): inside** for every root and every run,
  clamped or not, with 11 to 12 G to spare. The spread across runs is under
  1.2 G; clamped runs read about 0.7 G more (kernel time).
- **7.9 GB peak RSS: inside**, 6,596 to 6,742 MB, about 1.2 GB to spare;
  V7k's 6,609 to 6,734 MB.
- **65 s, median of three: inside for every root**, medians 43.6 to
  44.1 s over passes 1 to 3. Passes 2 and 3 were quiet for every root.
  Pass 1 was quiet for `observe-target`, `gateway-returns` and
  `predicate-mode`, and throttled for `factory-deps` (53.5 s),
  `class-returns` (91.3 s) and `module-const` (93.6 s). A throttled reading
  can only raise a median, so their medians (43.6, 44.0 and 44.0 s) hold;
  this closes the rule by owner ruling (`cv1-answer-1.md`, 2026-12-01). No
  third quiet pass was possible: every attempt after 19:35 (passes 4 to 6)
  was clamped to the base clock (88 to 94 s), and the owner ruled no more
  runs. Every clamped reading is over 65 s: the limit is met only at full
  speed.

The 24 direct runs under default limits (below) also all answered, each
clamped at 92 to 95 s, 25 to 28 s inside the default 120 s deadline.

## Through the service

One service, its own `TSPARSE_SERVICE_DIR` (`/tmp/cv1-svc`, mode 0700),
default limits: `--doctor` before the first request reported no service
and limits 8192 MiB and 120,000 ms from the environment; after it, pid
3114826, generation 1, build `18ed46290064ec87-2f33b2`, "as in this
environment". The first request (`observe-target`, JSON, `--limit all`)
started it cold. Then each root in each form, warm, in the order JSON
`--limit all`, JSON default caps, text `--limit all`, text default caps (24
requests, four per root). The same four forms ran `--direct` under default
limits for the comparison. The processor was clamped throughout (from
20:35), so these times compare with each other, not with the gate's.

| Root | Cold (s) | Warm: JSON all / JSON default / text all / text default (s) | Direct, same forms (s) |
| --- | ---: | --- | --- |
| `observe-target` | 91.11 | 80.34 / 79.35 / 80.52 / 81.01 | 92.04 / 92.57 / 94.38 / 92.53 |
| `gateway-returns` | — | 79.75 / 80.26 / 80.02 / 80.84 | 93.03 / 91.99 / 92.31 / 92.88 |
| `predicate-mode` | — | 80.36 / 80.26 / 80.96 / 81.53 | 93.91 / 94.15 / 94.48 / 93.03 |
| `factory-deps` | — | 80.51 / 79.59 / 80.75 / 82.50 | 92.59 / 94.28 / 95.25 / 94.76 |
| `class-returns` | — | 80.28 / 79.69 / 80.33 / 80.68 | 94.20 / 94.15 / 93.05 / 93.56 |
| `module-const` | — | 80.09 / 79.67 / 80.23 / 82.02 | 92.84 / 94.03 / 92.68 / 93.89 |

A warm request saves 10 to 15 s of the clamped direct time (the load); the
cold request costs about what a direct run does.

**Byte identity.** All 25 service answers (the cold one included) equal
the direct answer of the same root and form in stdout, stderr (empty
throughout) and exit code: 50 stream comparisons, no difference. The
direct JSON `--limit all` answers also equal the profiled passes' stdout
byte for byte, and `module-const`'s is V7k's and V8b's (sha256
`6a46ff45…`). Sizes with default caps against `--limit all`:
`module-const` JSON 46,152 / 146,827 bytes and text 21,888 / 75,976 (V8a's
figures); `class-returns` JSON 41,999 / 120,556 and text 19,988 / 64,294;
the other four roots fit their caps (same bytes either way). Exit codes:
0 for the complete roots, 1 for the three partial ones, capped or not.

**Settled memory**, read as V8b read it (V7k's method: `VmRSS` of the
service at 0, 5, 10, 20 and 30 s after the last value-flow answer, here
`module-const`'s text with default caps, the 25th request):

| After the last answer | VmRSS |
| --- | ---: |
| 0 s | 3,201,929,216 B (3,202 MB) |
| 5, 10, 20 and 30 s | 2,389,630,976 B (2,390 MB) |

**2,389,630,976 bytes, 82,167,808 bytes (82 MB) under the
2,471,798,784-byte ceiling.** V8b measured 2,151 to 2,185 MB after a single
cold request; after 25 requests the service holds about 205 to 240 MB
more. Its peak (`VmHWM`) was 7,283,388,416 bytes, under its 8192 MiB
limit; no swap. The service was then stopped (`--references-stop`:
"stopped: pid 3114826"), its process was gone 2 s later and its directory
was removed.

## Answers

From pass 1's `--limit all` JSON (every pass gave the same reduced answer;
`module-const`'s output is byte-identical to the V7k and V8b service answer,
sha256 `6a46ff45…`).

| Root | Direction | Outcome (exit) | Results | Unknowns |
| --- | --- | --- | ---: | ---: |
| `observe-target` | `--sources` | complete (0) | 3: 1 literal, 2 object literals | 0 |
| `gateway-returns` | `--sinks --returns` | complete (0) | 10: 8 variables, 2 `this` | 0 |
| `predicate-mode` | `--sources` | partial (1) | 0 | 1 (`external_code`) |
| `factory-deps` | `--sources` | complete (0) | 7 object literals | 0 |
| `class-returns` | `--sinks --returns` | partial (1) | 37: 25 variables, 7 fields, 5 `this` | 228 (220 `external_code`, 8 `too_many_values`) |
| `module-const` | `--sinks` | partial (1) | 36: 24 variables, 7 fields, 5 `this` | 228 (220 `external_code`, 8 `too_many_values`) |

`class-returns` and `module-const` have the same 228 unknowns (reason,
location and message); `class-returns` has one result more, the
`defaultGitClient` binding itself (`src/lib/git/client.ts:58:14`), which the
class's construction reaches.

For V5's comparison, `--returns --sources` on the class (V5's class column)
ran once (`class-sources/`): partial, 1 result (the `instance` at
`src/lib/git/client.ts:58:44`), 228 unknowns, the same 228 as below.

## Unknown distribution

Over the six roots: 457 unknowns, 441 `external_code` and 16
`too_many_values`; by root, 228 each for `class-returns` and `module-const`
(the same set), 1 for `predicate-mode`.

| Reason | V5 `module-const` sinks | C-V1 `module-const` sinks | V5 class `--returns --sources` | C-V1 class `--returns --sources` | C-V1 `class-returns` (`--sinks --returns`) | C-V1 `predicate-mode` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| external_code | 220 | 220 | 220 | 220 | 220 | 1 |
| unsupported_semantic_form | 0 | 0 | 0 | 0 | 0 | 0 |
| unrepresentable_identity | 0 | 0 | 0 | 0 | 0 | 0 |
| too_many_values | 8 | 8 | 8 | 8 | 8 | 0 |
| **Total** | **228** | **228** | **228** | **228** | **228** | **1** |

| Exact message | V5 (each column) | C-V1 `module-const`, class sources, `class-returns` |
| --- | ---: | ---: |
| `call may enter external or deferred runtime code; …` | 121 | 121 (+1 in `predicate-mode`) |
| `property lookup may reach external code: …` | 88 | 88 |
| `property read of an external value may enter external code; …` | 11 | 11 |
| `too many distinct values reach this point …` | 8 | 8 |

**No change, so nothing to attribute.** The counts by reason and by message
equal V5's baseline (run on `deaeb3f`). The site sets cannot be compared
with V5's raw JSON, which was not kept, but the reduced answers (every
unknown's reason, location and message) are the same in the owner's check after V7j
(`post-v7j-answers`), after V6 (`post-v6-answers`) and in
the recorded answers C-V1 matched: V6's call/return pairing, V7k, V8a and
V8b changed no unknown on these roots, as expected.

**By external callee.** The callee is the source text of the unknown's span
(for a call, the text before its argument list). Counts are summed per root
over the six roots, so each `module-const` site counts twice (once more in
`class-returns`). For a call through a dependency object (`deps.X`), the
last column names what the production default binds there: the text alone
does not say whether the callee is project or library code. Sites are in
`module-const`'s answer (`.cc/temp/cv1/pass2-module-const/stdout.json`).

| # | Callee | Unknowns (lookup + call / read) | Sites | Production default of the callee |
| ---: | --- | ---: | --- | --- |
| 1 | `defaultGitClient.git` | 204 (102 + 102) | 51 | project: `ExecFileGitClient.git` (`src/lib/git/client.ts:42`) |
| 2 | `deps.gitClient.git` | 64 (32 + 32) | 16 | project: the same method, through `deps.gitClient` |
| 3 | `client.git` | 60 (30 + 30) | 15 | project: the same method |
| 4 | `gitClient.git` | 24 (12 + 12) | 6 | project: the same method |
| 5 | `deps.gitClient` | 22 (read) | 11 | project: `defaultGitClient` |
| 6 | `deps.resolveMergeTarget` | 6 | 3 (`git/route-handlers.ts:544`, 581, 721) | project: `resolveMergeTarget` from `./merge-target` (`git/route-handlers.ts:8`, 181) |
| 7 | `deps.dispatchMergeJob` | 6 | 3 (`git/route-handlers.ts:550`, 727, 778) | project: `dispatchMergeJob` from `@/lib/jobs` (route-handlers 183) |
| 8 | `deps.getJob` | 4 | 2 (`git/route-handlers.ts:286`, 591) | project: `getJob` (route-handlers 185) |
| 9 | `deps.findLatestJobRecordForSession` | 4 | 2 (`git/route-handlers.ts:289`, 594) | project: an arrow over `createJobsRepo(getStateDb())` (route-handlers 186-190) |
| 10 | `deps.computeDiff` | 4 | 2 (`git/route-handlers.ts:375`, 411) | project: `computeDiff` from `./diff` (route-handlers 7, 178) |
| 11 | `deps.resolveProjectPath` | 4 | 2 (`shared/route-resolution.ts:197`, `projects/command-center-project.ts:103`) | project: `resolveProjectPath` from `@/lib/projects/resolver` |
| 12 | `deps.getSession` | 2 | 1 (`conversations/route-resolution.ts:73`) | project (the caller's session lookup) |
| 13 | `deps.unlink` | 2 | 1 (`git/diff.ts:264`) | **Node: `node:fs/promises` `unlink`** (`diff.ts:4` import, `diff.ts:25` default) |
| 14 | `deps.getCommitLog` | 2 | 1 (`git/route-handlers.ts:429`) | project: `getCommitLog` from `./commits` (route-handlers 179) |
| 15 | `deps.getCommitDiff` | 2 | 1 (`git/route-handlers.ts:456`) | project: `getCommitDiff` from `./commits` (route-handlers 180) |
| 16 | `deps.dispatchCommitJob` | 2 | 1 (`git/route-handlers.ts:485`) | project (route-handlers 182) |
| 17 | `deps.getMergePolicy` | 2 | 1 (`git/route-handlers.ts:508`) | project: `getProductionWorkflowComposition` (route-handlers 174) |
| 18 | `deps.dispatchResolveConflictsJob` | 2 | 1 (`git/route-handlers.ts:610`) | project (route-handlers 184) |
| 19 | `deps.abortSessionJob` | 2 | 1 (`git/route-handlers.ts:666`) | project (route-handlers 191) |
| 20 | `deps.existsSync` | 2 | 1 (`git/worktree-fast-remove.ts:103`) | **Node: `node:fs` `existsSync`** (`worktree-fast-remove.ts:1` import, 63 default, 99 parameter default) |

Below the top 20, two unknowns each (one site in `module-const`):
`deps.mkdir` (`worktree-fast-remove.ts:117`), `deps.rename` (118) and
`deps.rm` (127), **Node `node:fs/promises`** (`worktree-fast-remove.ts:2-6`,
defaults 64-66); `deps.realpath` (`projects/command-center-project.ts:35`),
**Node `node:fs/promises` `realpath`** (`command-center-project.ts:1`,
default 70); `deps.now` (`worktree-fast-remove.ts:113`, a project arrow
calling `Date.now()`, 69), `deps.randomSuffix` (113, a project arrow calling
`crypto.randomBytes`, 70), `deps.backgroundRm` (141, the project's
`defaultBackgroundRm`, 49 and 67), `deps.readConfig`
(`command-center-project.ts:100`, project `@/lib/config/loader`),
`deps.discoverProjects` (120, project `./discovery`) and
`deps.serverWorkingDirectory` (139, a project method returning
`process.cwd()`); and `modes.filter` (1, `predicate-mode`). 31 distinct
callees.

What this shows. Per `module-const` (and `class-returns`) answer, the 220
`external_code` unknowns break down by message and by what the callee's
production default is:

| Message | Unknowns | Callee or read by production default |
| --- | ---: | --- |
| `call may enter external or deferred runtime code; …` | 115 | project code: 88 calls of `ExecFileGitClient.git` (through `defaultGitClient`, `client`, `gitClient`, `deps.gitClient`) and 27 calls of project functions held by dependency objects |
| `call may enter …` | 6 | Node library: `deps.existsSync` (`node:fs`), `deps.mkdir`, `deps.rename`, `deps.rm`, `deps.unlink`, `deps.realpath` (`node:fs/promises`) |
| `property lookup may reach external code: an escaped or external object, or a Proxy, …` | 88 | the `.git` lookups on the git client |
| `property read of an external value may enter external code; …` | 11 | reads of `deps.gitClient` |

Each message names the solver's condition, not which object met it:

- The lookup message is issued when an escaped or unknown candidate is on
  the looked-up chain, not only the receiver
  (`src/project/semantic/value_flow/solve.rs`, R8a, about line 2872).
- The read message is issued when the receiver's origin is itself an
  `external_code` value (`solve.rs`, about line 2949): at
  `src/lib/git/diff.ts:53:24`, for example, the inner `deps.gitClient` read
  is on a receiver that may be external, which does not establish that the
  project's own dependency object escaped.
- The call message means the callee value may be external or deferred code.
- One location and reason keep one message, chosen by precedence
  (`MESSAGE_PRECEDENCE`, `graph.rs`), so a location may meet more than one
  condition.

So the counts give the default-binding breakdown (214 records whose
production default is project code, 6 whose default is a Node `fs`
function); they do not establish why each record is external, and this
checkpoint makes no claim about which change would remove them.

The one library callee with a receiver of its own is `predicate-mode`'s
`modes.filter((mode) => …)` at `src/lib/notepads/service.ts:389:10`, whose
receiver is `Object.keys(AGENT_ALLOWED_OPERATIONS)` (line 388), an array the
project did not create, so V4h-1's array summaries do not apply.

Observation for the owner (not a defect under this checkpoint's rules: no
answer changed and service and direct agree): 98 of `module-const`'s 228
unknowns, and 8,240 of the supplementary root's 10,776 below, carry a
witness of one step, an `escape` at the unknown's own location; for
`module-const`'s `src/lib/git/client.test.ts:12:11` the root is in
`client.ts`, and the witness shows no import or load. The search has
`throw` and `catch` steps (`src/project/semantic/value_flow/graph.rs`), but
none of the thrown error's one-step witnesses uses them. Whether a one-step
witness is the intended form for an unknown reached through an escaped
receiver was not investigated.

## `instanceof` against library constructors

**On the six roots: none.** No unknown of any root is located at an
`instanceof` expression (checked on the source text of every unknown's
span). The roots follow a git client, dependency objects and plain
values, and none reaches `x instanceof C` as `x`, which is where the design
places this unknown (`docs/flow-design.md`: an external right operand makes
the `[Symbol.hasInstance]` call external, so `x` escapes).

**Corpus-wide, by text** (`instanceof C` in the corpus's `src` and
`scripts`, `.ts` and `.tsx`, `grep -a` so that files with a NUL byte are
read; scope by the rule below, `.cc/temp/cv1/scope.py`): production code has
`Error` 308, `Element` 12, `HTMLElement` 11, `DOMException` 5, `Node` 5,
`Response` 5, `File` 4, `ArrayBuffer` 2, `Promise` 2, `Request` 2, `URL` 2,
and `FormData`, `HTMLInputElement`, `HTMLTextAreaElement`, `SyntaxError`
and `TypeError` 1 each. Scripts add `Error` 15 and `URL` 1; tests and
fixtures add `Error` 22, `HTMLElement` 21, `FormData` 4, `HTMLButtonElement`
3 and a few others. There is no `instanceof Date` anywhere.

**Scope rule** (one rule for both censuses): a path under `scripts/` is
"scripts"; a file named `*.test.*` or `*.spec.*`, under a `__tests__/` or
`testing/` directory, or whose name contains `fixture` or `fake` (for
example `src/lib/specs/spine-test-fixture.ts`,
`src/lib/agent-backends/testing/testfake-backend.ts`) is "tests and
fixtures"; everything else under `src/` is "production".

**Supplementary root**, to give counts and sites: `--sinks` of the thrown
`new PersistenceError({…})` at
`src/lib/state-store/memory-telemetry-repo.ts:421:17` (`thrown-421/`,
`--direct --json --limit all`, partial, 349.3 G instructions, 98.8 s
clamped (GNU time), 6,626 MB: 0.7 G under 350 G, though not a gate root). It is not V4f's line-421 query, which was at
`src/lib/state-store/sessions-repo.ts:421:9`. It has 0 results and 10,776
unknowns (8,182 `external_code`, 2,576 `too_many_values`, 18
`unsupported_semantic_form`). No project destination is consistent with
the code: the `throw` is inside the callback passed to `db.transaction(…)`
(line 399), so the error leaves through external code (the unknown at
421:17, "this value can leave examined code through a thrown slot"), and
what external code does with it is unknown.
Unknowns located at an `instanceof`, by the right operand, scoped by the
rule above (`.cc/temp/cv1/instanceof-421-v3.txt`). Every site has one
unknown.

| Right operand | Production / scripts / tests and fixtures | Sites | Reported message |
| --- | ---: | ---: | --- |
| `Error` family: `Error` 136, `SyntaxError` 1, `TypeError` 1 | 129 / 2 / 7 | 138 | `call may enter external or deferred runtime code; …` |
| DOM: `DOMException` | 1 / 0 / 0 | 1 | `call may enter …` |
| `Date`, `Promise` | 0 | 0 | — |
| third party: `z.ZodError` | 8 / 0 / 0 | 8 | `call may enter …` |
| project error classes defined with `class` (`PersistenceError`, `BackendAdmissionError`, …) | 138 / 0 / 9 (the 9 include `testing/testfake-backend.ts:494`) | 147 | `property lookup may reach external code: …` |
| project error classes created by `getGlobalSingleton`: three constructors at six sites (`StaleLoopFenceError` 4, `ExecutionTurnoverError` 1, `LaneBindingTurnoverError` 1) | 6 / 0 / 0 | 6 | `call may enter …` |

**139 unknowns at 139 sites have a library constructor on the right**
(130 in production code), 1.3% of this answer's unknowns, all but one
against the `Error` family. Their reported message is the external call,
which is what an external right operand makes of the implicit
`[Symbol.hasInstance]` call (`docs/flow-design.md`, `a instanceof C`). A
summary of `Function.prototype[Symbol.hasInstance]` for library
constructors would remove that cause. The answer cannot show whether
another rule also reports at the same location: one location and reason
keep a single message, chosen by precedence (`MESSAGE_PRECEDENCE`,
`src/project/semantic/value_flow/graph.rs`). So **at most 139** would
disappear.

The project classes' unknowns do not share one established cause:

- The six external-call sites (`src/lib/workflow-graph/execution-loop.ts:2360:17`
  and 3505:11, `execution-repository.ts:940:15`,
  `iteration-orchestrator.ts:1111:13`, `mutation-guard.ts:280:9` and
  304:11) use three constructors: `StaleLoopFenceError` at the first four,
  `LaneBindingTurnoverError` at `mutation-guard.ts:280:9` and
  `ExecutionTurnoverError` at 304:11. Each is a value that
  `getGlobalSingleton(key, factory)` returns (`workflow-graph/loop-fence.ts:47`,
  `principal-fence.ts:52` and 78), and that is `globalThis[key]`
  (`src/lib/shared/global-singleton.ts:17`), a value external code may have
  set, so the operand is not only the project class.
- The 147 lookup messages say a lookup on the operand "may reach external
  code: an escaped or external object, or a Proxy". The solver issues that
  for an escaped or unknown candidate anywhere on the looked-up chain, not
  only the receiver (`src/project/semantic/value_flow/solve.rs`, R8a, about
  line 2872), and keeps one message per location and reason, so these
  messages do not establish which candidate caused each one.

Whether any of the 153 would remain after a library summary was not
determined. Since the thrown value already leaves examined code at its own
`throw`, the summary would not make this answer complete.

Two sites:

- `src/lib/shared/errors.ts:8:7-8:27`, `err instanceof Error` in
  `getErrorMessage(err: unknown)` (`if (err instanceof Error) return
  err.message;`), where `getErrorMessage(` appears on 519 lines of the corpus's `.ts` and `.tsx` files (`grep -a`; 729 lines name it): `external_code`,
  "call may enter external or deferred runtime code; values, writes and
  callback effects are unknown". The `err.message` read at 8:36 has its
  own lookup unknown.
- `src/lib/git/rebase.ts:45:7-45:27`, `err instanceof Error` in
  `errText(err: unknown)` (`if (err instanceof Error) {`): the same
  unknown.

Both witnesses are one `escape` step at the site (see the observation
above). Adding the summary is out of scope here.

## Hand inspection

Four results traced by hand against the corpus source
(`.cc/temp/command-center-aa484f4-corpus/src`, read only). Paths are the
answers' `--limit all` JSON. A `--sources` path is printed from the origin
towards the root; a `--sinks` path from the root towards the destination.
Field steps record stores and loads of the value; how the object holding a
field reaches the code that reads it is not a step (`docs/value-flow.md`,
fields).

### `observe-target` (`--sources` of `target`, `src/lib/specs/workflow-cleanup-port.ts:24:15`)

The root is the parameter of the `observe` arrow in the port that
`createProductionSpecWorkflowCleanupPort` returns (`workflow-cleanup-port.ts:22-24`).

**Result 1: `literal` at `src/lib/specs/execution-service.ts:1818:12` (`null`).**
Path: `return` 1818:5 → `initialize` 1390:9 → `argument` index 1 at 1410:21.

| Step | Source | What the code does | Agrees |
| --- | --- | --- | --- |
| origin | `execution-service.ts:1818:12` | `return null;` in `cleanupTarget`, taken when `linked_workflow_execution_id` or `session_name` is null (1816-1818) | yes |
| `return` | `execution-service.ts:1818:5` | `cleanupTarget`'s return | yes |
| `initialize` | `execution-service.ts:1390:9` | `const target = cleanupTarget(current, spec.projectPath);` | yes |
| `argument` 1 | `execution-service.ts:1410:21` | `deps.workflowCleanup.observe(target)`, first argument (indexes are one-based) | yes |
| callee | `production-workflow-composition.ts:181`, `service-factory.ts:321` | `workflowCleanup: createProductionSpecWorkflowCleanupPort()`, whose `observe` is the arrow at `workflow-cleanup-port.ts:24` | yes |

Every step is what the code does, but **`null` never reaches `observe` at
run time**: the call is the false branch of `target === null ||
deps.workflowCleanup === undefined ? { kind: "never_launched" } : …`
(`execution-service.ts:1406-1412`). The result is not a real origin. This
is the documented approximation (`docs/value-flow.md`: "a flow-insensitive
may analysis, without execution-order precision"; a guard does not narrow
the values that reach a call), so it
is recorded as a precision finding, not a defect: a narrowing of value flow
by `=== null` guards would remove it.

**Result 3: `object_literal` at `src/lib/specs/export.ts:1312:56`.**
Path: `argument` index 1 at 1312:29.

| Step | Source | What the code does | Agrees |
| --- | --- | --- | --- |
| origin | `export.ts:1312:56-1316:4` | `{ projectPath, sessionName: execution.session_name, workflowExecutionId }` | yes |
| `argument` 1 | `export.ts:1312:29` | `await deps.observeLinkedWorkflow({ … })` in `observeLinkedWorkflow` (1302) | yes |
| callee | `tickets/bundle-production.ts:246-253` | `loadSpecExportState({ …, observeLinkedWorkflow: createProductionSpecWorkflowCleanupPort().observe }, id)`; `loadSpecExportState(deps, …)` (`export.ts:1248-1249`) passes `deps` to `observeLinkedWorkflow(deps, …)` (1270-1271) | yes |

A real origin: the production bundle passes the port's `observe` arrow
itself, so this literal enters `target` directly, as printed, on a path the
guard at 1309 does not exclude (it returns early only when an id or the
session name is null; the literal is built after it). The third result,
`object_literal` at `execution-service.ts:1820:10` (`cleanupTarget`'s
non-null return, same path as result 1), is real too.

### `module-const` (`--sinks` of `defaultGitClient`, `src/lib/git/client.ts:58:14`)

The root is `export const defaultGitClient: GitClient = new ExecFileGitClient();`.

**Result: `variable` `defaultGitClient` at `src/lib/workflows/merge/actors.ts:847:11`.**
Path: `field_store "defaultGitClient"` at `client.ts:58:14` → `field_load "defaultGitClient"` at `actors.ts:847:11` → `initialize` at 847:11.

| Step | Source | What the code does | Agrees |
| --- | --- | --- | --- |
| `field_store` | `client.ts:58:14` | the export binding, a field of the module's namespace | yes |
| `field_load` | `actors.ts:847:11` | `const { defaultGitClient } = await import("@/lib/git/client");` reads the namespace's field | yes |
| `initialize` | `actors.ts:847:11` | the destructured `const` binding in `discardParkedRefActor` (843-847) | yes |

A real destination: the binding holds the module's client, which line 851
calls (`defaultGitClient.git(["update-ref", "-d", …])`).

**Result: `field` `"gitClient"` of `object_literal` at `src/lib/projects/command-center-project.ts:134:53`.**
Path: `field_store "gitClient"` at 71:3 → `field_load "gitClient"` at 135:20 → `field_store "gitClient"` at 135:9.

| Step | Source | What the code does | Agrees |
| --- | --- | --- | --- |
| `field_store` | `command-center-project.ts:71:3` | `gitClient: defaultGitClient,` in `const defaultDeps` (67-) | yes |
| (holder) | `command-center-project.ts:93-94`, `183` | `createCommandCenterProjectResolver(deps = defaultDeps)`, called with no argument at 183 (`const defaultResolver = createCommandCenterProjectResolver();`) | yes (not a step, as documented) |
| `field_load` | `command-center-project.ts:135:20` | `deps.gitClient` | yes |
| `field_store` | `command-center-project.ts:135:9` | `gitClient: deps.gitClient,` in `const commonDirDeps: GitCommonDirectoryDeps = {` (134:53) | yes |

A real destination: `commonDirDeps.gitClient` holds the module's client and
is passed to `resolveGitCommonDirectory(…, commonDirDeps)` (138-140), which
calls `deps.gitClient.git(…)` (line 23).

**Disagreements.** None between a printed step and the code. One result
(`observe-target`'s `null`) is not a real origin because the analysis does
not narrow by the guard before the call; this is the documented
flow-insensitive behavior.

## Recorded obligations

Input for the owner's list to the user before D (charter, "review bound":
each recorded obligation is closed or accepted by the user before D). This
checkpoint closes none. "Open" means no later status entry closes it and no
change since touched it, as far as the plan records. The list covers each
increment's status entries and what other entries assign to it: V4b's
closing list ("V4b is closed"), V4b-3's obligation of V4f, the "V7 still
owns" list after the representation changes, V7a's "Left for later V7
increments", and the "Left for V7" items of the owner-sharing
and dynamic-walk corrections (found by
searching the plan for obligations and work left for, assigned to or owned
by these increments).

| Increment | Obligation (where recorded) | State on 2026-12-01 |
| --- | --- | --- |
| V4p (V4p-1 entry, "Obligations for V4p-2") | 1. Deferral-reason order: when two deferral reasons reach one (`await` site, object) pair, `Solver::defer_resolution` keeps only the first reason's escape, and V4p-1 can change which arrives first (`external_code` versus `unsupported_semantic_form` at one site). | Open. V4p-2 was cancelled as a design run (2026-11-25); its entry says the three obligations stay open. |
| | 2. A dynamic store into a RegExp that a later read of a special name (`flags`) reaches turns `complete` into `partial`; decide whether an unknown key reaches a getter-only built-in accessor. | Open (same). |
| | 3. Pin the class-walk test's setup: assert `name` and `length` explicitly in `a_class_walk_does_not_examine_again_the_names_its_reads_reserved`. | Open (same). |
| V7b ("Obligations from review round 4", owner ruling 1, point 3) | 1. A witness can report an unknown that only a turned-away root value reaches on its path (an extra unknown). | Open. |
| | 2. A class a full slot turned away, or a derived class one of whose instances was, makes `super(…)`, lookups and calls on it report `external_code` (the wrong reason). | Open. |
| | 3. A dynamic `import()` summary a full slot kept loses the namespaces it stands for in `--sources` downstream. | Open. |
| | 4. A witness through a join can show a path that did not carry the reported value. | Open. |
| | Also "left for later" in the same entry: a relay none of whose operands holds the marker is reported at its operation; programs that fill slots cost two to five times the pre-change instructions on the review's shapes. | Open (recorded as later work, not as obligations). |
| V4e-2 ("Obligations", review rounds 4 and 6, rulings `876e78d2` and `32c931ef`) | 1. A default nested inside a defaulted object pattern still lists the inner default as a possible source (an extra source). | Open. |
| | 2. A `--sinks` query rooted at a binding whose slot is empty, or holds only `undefined`, is pruned or not on a defaulted element by the root's own values. | Open. |
| | 3. A parameter default that evaluates to `undefined` behind a non-null assertion answers `complete` with no origin. | Open. |
| | 4. V4e-1's plain object patterns: a member target's selection in `({ k: o.p } = v)` holds nothing, and `{ k = d } = { k: void 0 }` binds both `undefined` and `d` ("a separate small increment"). | Open. |
| | Mixed tuples (104 of 2,043 array patterns): counted, not modeled; "whether positional tuples are worth modeling is the user's decision". | Open (a user decision). |
| V4e (V4b's closing list: rows 4, 6, 8 and 23) | Rows 4, 6 and 8 (patterns, spreads, iteration) went to V4e-1 and V4e-2; row 23, `using` and `await using`. | Row 23 deferred: V4e-3 keeps "nothing" in the cut table and the construct goes to the later breadth session; disposal keeps its located deferral. |
| V4h-1 (status and acceptance entries; evidence) | Array methods not summarized: `sort` 163 project-array calls, `at` 21, `shift` 20, `entries` 20, `splice` 19, `pop` 19, `reduce` 19, `findIndex` 14, `reverse` 14, `unshift` 7, `findLast` 5, `findLastIndex` 3; "the mutating ones are left for the run owner's decision". Three review advice items recorded in the evidence: a primitive `thisArg`, an empty array's callback, an ambient scalar through `flat()`. | Open. |
| V4h-2 (acceptance entry, "Left for later") | Positions in entry pairs (`src/lib/workflow-graph/lane-lifecycle.ts:204` turns `partial`); an empty `Map`'s extra pair; `Array.from` of a `Set` (20 production sites); the edge vector's 940 MB reservation for 473 MB in use. By the census ruling, `forEach` on both collections and the `Set` iterator methods stay external. | Open. |
| V4f (scope table; [exceptions evidence](value-flow-exceptions-evidence.md), "Deferred forms") | Deferred to the breadth session: `using` scopes as handlers (P24, disposal keeps its located deferral), `for await` beyond an array of async results, dynamic-import rejection, promise methods and statics, generator protocol methods; a catch whose head is a destructuring pattern keeps the pattern boundary; caught values are not narrowed by type, so a `catch` lists every error construction its `try` can reach (the handoff's list adds a generator's parameter defaults). | Open (deferred, not scheduled). |
| V4f (V4b's closing list; V4b-3's entry, "Obligation of V4f") | Row 7 (`throw`, `catch`) and rejection routing for V4c's rows. | Delivered by V4f and V4f-c (`840aaa4`, `480fdf6`, accepted with V7j). |
| | V4b-3's `throw` JSX factory: its deferral at the element is sound only while every `catch` binding is its own unknown; once V4f routes thrown values to handlers, "the element must become a throw site of its last argument". | Open: no status entry records it. In today's source a factory spelled `throw` is a reserved word, `Head::Invalid` (`src/project/program/jsx.rs:136-139`), not a throw site; what value flow then does at the element was not checked. |
| V7 (V4b's closing list) | Corpus memory: after V4b-4 the six roots needed more than 9,400 MiB (peak about 10.2 GB); "the 30 s and 2 GiB limits stay open". | Memory: the 2 GiB limit was superseded, first by 4.5 GiB of request growth (charter amendment of 2026-11-26, `.cc/session-alignment/charter.md`, "Value-flow memory limit"), then on this machine by 7.9 GB peak RSS (user, 2026-11-30, `docs/capability-f-handoff.md`, "Limits on this machine"); met (6,596 to 6,742 MB here). The 30 s final time limit remains open (D). |
| | V4b-1's forwarding dispatches of many constructions with distinct arguments through one implicit-constructor class, which grow as on the baseline. | Open: no later entry measures or closes it. |
| | L9's shared-name cost O(*A* + *n*). | Open: no later entry measures or closes it. |
| | The `finish_descriptors` quadratic finding. | Open: `chained_private_stores_finish_in_linear_work` is still `#[ignore = "finding: finish_descriptors passes grow with a chain of private stores"]` (`src/project/semantic/value_flow/solve.rs`, about line 8580). |
| V7 ("V7 still owns", after the representation changes, 2026-11-14) | Its measurement and gate; the `Limits` fields and budget rule; the plain-representation decision (sorted `u32` value sets with difference propagation) and cycle collapsing; the node layout and the width of ids outside edges; attributing the remaining peak by phase; the evidence's leftovers (text hashing in step and node interning, location-keyed table lookups, whole-chain walks on duplicate edges, value-set clones per new edge, 8-byte adjacency ids, the 16-byte filter). | Measurement and gate: V7 closed and measured; this checkpoint measures again. `Limits` fields and budget rule: dropped by the user's re-scope ("V7 closed"). Representation: recorded as shipped in `docs/value-flow-budget-evidence.md` ("The shipped representation": 32-bit `ValueSet`s with difference propagation; 28-byte edges of seven 32-bit fields, adjacency links and filter included; compact nodes with interned text); cycle collapsing not applied. Node layout: V7d. Peak by phase: V7c (`docs/value-flow-memory-evidence.md`). Location-keyed maps: V7e. The three remaining leftovers, traced in the source at `e8e8225`: **text hashing in step and node interning, open**: `Graph::step_id` still interns a step's key text and looks up its file text (`src/project/semantic/value_flow/graph.rs`, about line 3207), and node construction still interns kind and file text through hash maps (`Nodes::kind_of` and `place_of`, `nodes.rs`, about line 378); **whole-chain walks on duplicate edges, kept by design**: `Edges::add` walks a pair's whole parallel chain, documented there as deliberate because pairs mostly have one edge (`edges.rs`, `add`), with V7f's duplicate-edge index unchanged in behavior; **value-set clones per new edge, open**: for a new edge to an ordinary destination, `Graph::link` clones the source's value set (`self.values[from].clone()`, `graph.rs`, about line 3333); for a new edge to a terminal destination, `link` queues the edge in `into_unknowns` and returns (`graph.rs`, about line 3327), and the solver clones the source's values when it processes that queue (`solve.rs`, lines 1087 to 1089); another value-set clone is at about `graph.rs:2398`. V7a's entry carries this item forward ("Left for later V7 increments", below); no entry after it records the other two or this one. |
| V7 ("Left for later V7 increments", V7a's entry, 2026-11-24) | 68% of values in the 34 K slots that hold more than 1,024. | Addressed for solver slots by V7b (`a5ab87a`): while solving, a slot keeps at most 256 values that are not unknown markers, and markers are always stored beside them (`Graph::admits`, `graph.rs`, about line 2951; 256 objects and two markers in `docs/value-flow-value-cap-evidence.md`, "Markers"). It is not an unconditional bound: after solving, a view or projection a search builds holds what it is given, and a solved slot that did not fill takes replayed values without filling. |
| | Unfiltered cycles joining up to 21.8 M values; single-source chains adding 7.8 M. | Open: cycle collapsing was not applied, because V7's gate did not fail ("V7 closed"); the handoff lists it among unmeasured ways to buy time. |
| | Teardown at exit. | Withdrawn: measured and reverted in V7a; freeing after the answer withdrawn by V7c's owner ruling 1, and V7h withdrawn (2026-11-27). |
| | Value-set clones per new edge and per snapshot. | Open: a new edge to an ordinary destination clones the source's value set in `Graph::link` (`graph.rs`, about line 3333); one to a terminal destination is queued in `into_unknowns` (`graph.rs`, about line 3327) and the solver clones the source's values when it processes that queue (`solve.rs`, lines 1087 to 1089); another clone is at about `graph.rs:2398`. No entry after V7a's records it. (V7a stopped cloning edge and table lists, which is a different copy.) |
| | Node layout and adjacency width. | Addressed by V7d (compact graph nodes, `d8368db`) and V7f (edges and adjacency lists behind one compact owner, `b051b26`). |
| | A variable assigned *n* times costs about *n*² (third review); no scaling test named it. | Closed in effect by V7b: `a_variable_assigned_more_values_than_the_limit_costs_linear_work` measures linear work (`docs/value-flow-value-cap-evidence.md`, about line 290). |
| | Inline the mark check of `initialize` (fourth review; owner ruling 3 left it for the next solver-core increment). | Open: `initialize` still begins with the guard inside its out-of-line body (`src/project/semantic/value_flow/solve.rs`, about line 2382); no later entry records it. |
| V7 ("Left for V7", owner-sharing and dynamic-walk corrections, 2026-11-23) | The receiver part of each started exact access (`first`, watch registration); the dynamic key iteration; the replay schedule. | Replay schedule: removed in effect by V4p-1 ("a public change replays no lookup", `d7e7067`). The other two: no later entry closes them; their cost is inside today's 338 G and 44 s. |
| | Review advice (not blocking): `a_change_on_a_shared_prototype_after_its_receivers_reaches_every_read` awaits one async function three times, so its key may not be late. | Moot: no test of that name is in the tree today. |
| V7 | For V8: the service client's 300 s wait follows the configured deadline. | Closed by V8b in the ruled form (`Wait`: max(300 s, the client's own deadline + 15 s)), with two accepted gaps (a service started with other limits; time queued). |
| | Handed to V7 by the marker run (2026-11-23, ruling `848e89e6`): 1. the `MESSAGE_PRECEDENCE` doc comment should state the measured 72 of 752 observations; 2. `review-replay.mjs` should keep whole outputs; 3. the self-spreading accumulator (copy work about n³, no unknown) must be bounded; 4. the real-origin solution and lookup cost that kept `module-const` past 600 s. | 1: the comment states it (`src/project/semantic/value_flow/graph.rs`, since `8608e6a`); 2: open, `.cc/scripts-markers/review-replay.mjs:37` still cuts at 3,000 characters; 3: not bounded by any count (V7's re-scope makes the watchdog the only budget); 4: met in effect, `module-const` answers in about 338 G and 43 to 94 s here. None is marked closed in the plan. |
| | V7's follow-ups outside the plan (handoff): the parse-ahead timing test's bound on a throttled machine; the registered `harness-test`'s 30-minute server limit and the stale 60-minute sentence in `docs/validation.md` (still at line 190); a `tests/project_cli.rs` test that leaves one service running per suite. | Open, as recorded (not rechecked here except the sentence). |
| V7k | For V8 and C-V1: give the C allocator's free memory back after a served request, off the reply path, and measure the settled footprint against 2,471,798,784 bytes. | Closed by V8b (release thread); C-V1 measured it: 2,389,630,976 bytes settled, under the ceiling ("Through the service"). |
| V8a | None recorded. | — |
| V8b | None recorded. Under ruling `51227961`, two gaps are accepted and are not obligations (above). Its evidence notes a release after a reload, which would capture about 279 MB after the cold load, as not done; and round 10's optional advice (a lower bound in the open-connection test) was not taken. | — |
