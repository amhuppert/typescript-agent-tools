# Value flow T30-1: huge pages for the service and a reusable solution digest

Increment T30-1 of `docs/flow-plan.md`, the first of the order-preserving
increments toward value flow's 30 s gate that the user chose on
2026-12-03. It takes the one lever T30-0 measured as a gain, huge pages
([T30-0, section 1](value-flow-t30-study.md#1-huge-pages)), into the
product. It also turns T30-0's throwaway solution digest
([section 5](value-flow-t30-study.md#5-solution-digest)) into a gated
diagnostic that later increments run to prove their solution identical.

Built on 2026-12-03 and, after review 1 and the owner's rulings, rebuilt
and measured on 2026-12-04 under `.cc/temp/t30-1/`. The machine is T30-0's
Linux machine: i9-9980HK, Linux 6.8, glibc 2.39, THP `always [madvise]
never`, defrag `madvise`, `vm.nr_hugepages` 0. The owner's quiet-machine
checkpoint decides the absolute timings before the 30 s gate. The final
round's runs happened to fall in a quiet spell, and their times are
indicative (section 3).

## 1. Huge pages

**Design, after the owner's ruling of 2026-12-04** (answer `00488503`,
on review 1). The first design re-executed a project-loading process with
glibc's tunable. Review 1 found that a failed re-execution reached no
operator, that the variable alone could not bound re-execution, and that
an explicit loader launch re-executed the loader. It also found that
duplicate and malformed `GLIBC_TUNABLES` entries were mishandled. The
owner ruled: drop re-execution. Now:
1. **Every process** clears an inherited `PR_SET_THP_DISABLE` at start,
   in-process (`allocator::start`, first thing in `main`).
   - The kernel keeps that flag across `fork` and `execve`. Command Center
     sets it on everything it starts, and with it set the kernel ignores
     `MADV_HUGEPAGE` (T30-0: 0 kB of `AnonHugePages` under the tunable).
   - A failing `prctl` is kept as `HugePages::Failed`, and the process
     goes on with identical answers, on small pages. In a doctor it is a
     finding with the errno. A foreground `--references-serve` prints it
     on stderr at start, the channel its startup causes already use (a
     client-started service's stderr is null). And `--doctor --project`
     reports a running service of this build whose `/proc` status still
     shows THP disabled as a finding: every process of this build clears
     the flag, so that service failed to. Its remedy is the foreground
     run, which prints the errno (review 2), as a command rendered by
     `command_line::render`, so a configuration path that needs quoting
     round-trips through a shell (review 4).
2. **A client that starts the project service** gives it
   `GLIBC_TUNABLES=glibc.malloc.hugetlb=1` when the caller's environment
   does not set `GLIBC_TUNABLES` (`allocator::service_tunables`, used by
   the service's spawn in `src/service/mod.rs`).
   - A value the caller set, empty included, passes on unchanged and is
     never parsed.
   - **The caller's environment passes unchanged** (ruling `40e01c3f`,
     review 2). Setting any variable on a `std::process::Command` makes
     the standard library rebuild the child's environment from a map of
     names. That keeps one entry per name and drops an entry without `=`
     after its first byte. Without a change, it passes the process's
     `environ` through untouched. So:
     - the tunable is added only when every entry of `environ` would
       survive that rebuild: no name twice, no entry without `=`
       (`ServiceTunables`: `Add`, `CallerSet` or `EnvironmentKept`);
     - the spawn no longer sets `TSPARSE_SERVICE_DIR` when the service
       finds the same directory itself from the environment and working
       directory it inherits (`runtime_directory`). Only an endpoint made
       for another directory, as in unit tests, still names it.
     - a lookup of that directory that fails, for example after the
       client's working directory is removed while it waits, is that
       failure (`transport.directory`). It is never a reason to set the
       variable and rebuild the environment (review 4).
     - all of this is Linux with glibc only, declarations included. On
       other platforms the spawn sets `TSPARSE_SERVICE_DIR` as before
       this increment.

     With duplicates, for example two `GLIBC_TUNABLES` entries, the
     service gets every entry in order and glibc applies each, as it
     would have.
   - A failing spawn is the existing `transport.startup` failure.
   - glibc reads the variable once, at program start, and offers no
     `mallopt` for it. So the service gets it from its environment, and
     under the kernel's `madvise` mode glibc advises its heap onto huge
     pages from its first allocation. That covers the main heap's `sbrk`
     growth, rounded to 2 MB, each arena heap, and large `mmap` chunks.
3. **A direct request, and a `--references-serve` a supervisor starts**,
   run on small pages unless their caller sets
   `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`. `docs/value-flow.md` and the
   skill's cost note say so.

The way is T30-0's tunable itself, so the same glibc code advises the same
regions. Section 4 measures the service path, and the direct path with
and without the variable.

**What the doctor reports** (owner's ruling `40e01c3f`, after review 1):
the observed state, read from `/proc` (`allocator::observe`), never what
a setting asked for, so it cannot claim advice glibc rejected.
- **The `build:` line** ends with this process's state and what a service
  it starts is given. For example: `huge pages: THP allowed, heap not
  advised, 0 kB on huge pages; a service this starts is given
  glibc.malloc.hugetlb=1`, or `... keeps GLIBC_TUNABLES as this
  environment sets it`, or, for an environment with a name twice or an
  entry without `=`, `... is not given glibc.malloc.hugetlb=1 and stays
  on small pages: this environment has a name twice or an entry without
  '=', which passes on unchanged only if nothing is added` (review 4). The fields come from `THP_enabled` in `status`,
  `hg` in the `VmFlags` of the mapping whose pathname field is exactly
  `[heap]`, and `AnonHugePages` in `smaps_rollup`. A mapping whose path
  merely contains `[heap]`, such as an executable under `/tmp/[heap]/`,
  is not the heap (review 2).
- **With `--project` and a running service**, a further check, `service
  huge pages`, shows the same three of the service's own process. The
  owner's corpus service, for example, shows `THP allowed, heap advised,
  … kB on huge pages`.
- **Findings.** These are findings (exit 1) whose `why` names the cost:
  - this process's flag could not be cleared;
  - a running service's flag is still set;
  - a state cannot be read.

  A heap on small pages with THP allowed passes, since the caller may
  have chosen it.
- **macOS** builds have no clause and no check, and do nothing:
  `allocator::start`, `observe` and `service_tunables` are no-ops there.

**Tests.** `tests/huge_pages.rs` (Linux with glibc) starts real
processes with `PR_SET_THP_DISABLE` set, as Command Center does, and reads
`/proc`. On this machine (`madvise` mode) it checks:
- `--check -`, waiting on its input, has THP allowed, no tunable and no
  advised heap, and then parses its input;
- a service a client starts, with the caller's `GLIBC_TUNABLES` unset,
  has THP allowed, `GLIBC_TUNABLES=glibc.malloc.hugetlb=1` and `hg` on
  its `[heap]` mapping;
- with the caller's variable set to `glibc.malloc.arena_max=4`, or empty,
  the service has exactly that value and no advised heap;
- a supervisor-started `--references-serve` has THP allowed and an
  advised heap only when the supervisor set the tunable;
- each service answers an outline and stops;
- a client started with exactly the environment `PATH`,
  `TSPARSE_SERVICE_DIR`, a test variable, a name twice with another entry
  between, through `posix_spawn` (which `Command` cannot express), starts
  a service whose `/proc/PID/environ` is that list, in order, with no
  tunable added. The duplicated name is a test variable once and
  `GLIBC_TUNABLES` once;
- the doctor reports observed state: its own heap is not advised
  without the tunable and advised with it, it names what a started
  service is given, and with `--project` it reports the running
  service's own state.

With the `start` call and the spawn's tunable removed, the four
start-up tests fail. With the spawn setting `TSPARSE_SERVICE_DIR` always,
as before review 2, the duplicates test fails. The test expects an
advised heap only where glibc can give one: the `madvise` mode and glibc
2.35 or later. Unit tests cover:
- the tunable decision (`allocator`): a set value of any kind, a name
  twice, or a malformed entry adds nothing;
- the `[heap]` mapping (`allocator`);
- the `build:` line's wording for each reason, and the quoting of a
  configuration path with a space in the service finding's command
  (`doctor`);
- the doctor's findings, a service with THP disabled included
  (`doctor`).
`tests/doctor.rs` expects the clause for a doctor run without
`GLIBC_TUNABLES`.

## 2. The solution digest as a tool

`src/project/semantic/value_flow/graph/digest.rs`, compiled for tests and
under the cargo feature `solution-digest`; a build without the feature has
none of it. `Graph::digest` is T30-0's `t30_digest`, with the same tags, lengths,
presence bytes, component order and `DefaultHasher::new()`, except for lib
file names (below). It returns the four component hashes and their
combination instead of printing. Coverage is T30-0's: nodes, edges,
values and the 28 Graph fields search can reach
([section 5](value-flow-t30-study.md#5-solution-digest)).

**One change from T30-0: names of default library files.** A source's
display name is relative to the configuration's directory
(`program::Program::display`), and the bundled declarations' directory is
the build's checkout (`program/libraries.rs`, `directory`, from
`CARGO_MANIFEST_DIR`). So a lib declaration's node site names its file
differently for each checkout a binary was built in: from the corpus,
`../../../vendor/typescript-7.0.2-lib/…` for the worktree and
`../t30-1/head-digest-src/vendor/typescript-7.0.2-lib/…` for the head
copy. T30-0 compared runs of one binary, where the name is fixed. Here,
the first round of digests (receipts `.cc/temp/t30-1/superseded/`) gave
every root equal edges, values and search tables on head and on the final
source but different nodes components, and T30-0's own binary a third.
Diagnostics on `observe-target` traced the difference to the binary, not
to huge pages or the code. Three runs each gave their own binary's nodes
hash, with byte-identical answers:
- head again;
- head under huge pages (T30-0's `thp-on.py` with the tunable);
- the final source with huge pages declined (`glibc.malloc.hugetlb=0`).

A second round that replaced the absolute library directory changed
nothing, since names are relative.

**What `Lib` maps.** `Graph::digest` now takes `Lib`: the project's
bundled library files, each display name mapped to `Lib::TOKEN`
(`\0lib/`, a NUL byte first) and its file name.
- **Which files.** A bundled file is a default library (the binder's
  `is_source_file_default_library`, TypeScript's
  `isSourceFileDefaultLibrary`) whose path lies in the build's library
  directory (`program::library_directory`, compiled only with the
  digest).
- **Where the name is replaced.** In the typed values before they are
  serialized: a site's own, owner and key-class locations, an unknown's
  location and its path's steps, and a step's locations. Also in call
  locations, in exception-handler files and in the message table.
  Review 2 found that the earlier scan of the serialized JSON misread an
  escaped quote in a checkout path; nothing is scanned now.
- **No project file can hash as a bundled one.** The token starts with a
  NUL byte, which no path contains. Review 2 found that the earlier
  `<lib>/` prefix let a project file literally named
  `<lib>/lib.es5.d.ts` hash as the bundled ES5 file.
- **Replacement packages.** With `libReplacement`, an installed
  `@typescript/lib-*` package's file is a default library too, but its
  name does not depend on the build. It is hashed exactly, as every other
  name is, so two packages' `index.d.ts` stay apart, as in T30-0. Review 1
  found that an earlier mapping of every default library merged them.
- **A checkout behind a symbolic link** reads its libraries by another
  path. Its lib names then stay exact, and two checkouts' digests differ
  visibly; names never merge.

Tests:
- `library_files_hash_apart_from_their_checkout` pins the mapping. It
  covers two checkouts, one with a quote and a backslash in its path,
  which hash alike; project files named `<lib>/lib.es5.d.ts`,
  `lib/lib.es5.d.ts` and `lib.es5.d.ts`, which hash apart from the
  bundled one; and every location in a site;
- `replacement_libraries_keep_their_names` loads a project with two
  replacement packages;
- the fixture test checks that the project's ES5 library is found under a
  `../` name.

Everything else is hashed as T30-0 hashed it, so the digests below are
not comparable with T30-0's own hashes.

In a build with the feature, `TSPARSE_VALUE_FLOW_DIGEST` set to any value
makes each value-flow request answered in that process (`--direct`) print
two lines on stderr, after solving and at the request end:

```
value-flow digest after solve: all … nodes … edges … values … search … (nodes N edges N entries N full N steps N); T s
value-flow digest at request end: …
```

**Scope of the switch** (ruling `40e01c3f`):
- **Requested per request, never inherited.** The binary reads the
  variable only for a request it answers itself
  (`value_flow::honor_digest_switch`, called in `main` for every request
  but `--references-serve`). So only a direct request honors it, and a
  service ignores it in its own environment, whoever started the service.
  A shared service never digests one caller's requests for another, and
  a caller who wants a digest uses `--direct`.
- **A digest that cannot be written** fails the request with that I/O
  failure, named (`Io`: `cannot write the value-flow digest to stderr:
  …`), never a panic or `Internal`. The caller asked for the digest, and
  an answer without it would hide that it is missing. With `--json` the
  error document reaches stdout.
  - The line is written with `write(2)` on descriptor 2 directly. The
    standard library's `Stderr` reports `EBADF` as success, so with `2<
    /dev/null`, a read-only descriptor 2, both digests vanished from a
    successful answer (review 2).
  - In text mode the failure is delivered as text failures are: on
    stderr, the same descriptor that just failed. The delivery owner
    (`cli::delivery::to_stderr`) writes a text diagnostic without
    `eprintln!`, which panics on a full stderr. A stderr that cannot be
    written loses only the text, and the exit code (2) carries the outcome
    (review 4).

`verify-digest-fixes.sh` checks all of these on a digest build of the
source after review 4's fixes (section 4).

**How a later increment proves identity.** Build the commit before the
change and the change, each with `--features solution-digest` and its own
target directory. Run the six roots `--direct` on each with the variable
set. Then compare each root's two lines between the binaries, up to the
elapsed seconds that end each line (`; T s`): equal lines per root mean
every table search reads is equal. The digest differs between roots
by design (T30-0), so the comparison is root by root.
`.cc/temp/t30-1/digests.sh VARIANT...` runs it through the owner's
`profile-run.sh`.

**Test.** `the_digest_tells_solutions_apart` (in the module): a small
program solved twice gives equal digests; the same program with one value
changed (`b` receives `c` instead of `a`) gives a different `all` and
`values`; one value added to one slot of a solved graph changes `values`
and `all` and leaves nodes, edges and search tables equal.

## 3. Binaries, source and machine state

Release builds of 2026-12-04, each source tree in its own target
directory under `.cc/temp/t30-1/target/` (`build-all.sh`;
`binaries.sha256`).

| Binary | sha256 | Source |
| --- | --- | --- |
| `head-tsparse` | `53d6de4a…` | branch head `dda813e` (`git archive`), shipped release profile |
| `after-tsparse` | `484d3866…` | the final source |
| `head-digest-tsparse` | `95eb8757…` | head plus only the digest module, its hooks, the switch, the library-directory accessor and the feature (`head-digest-vs-head.diff`), `--features solution-digest` |
| `after-digest-tsparse` | `ff759333…` | the final source, `--features solution-digest` |
| `after-digest-r5-tsparse` | `d6e76781…` | the source after review 4's fixes, `--features solution-digest`; used only by `verify-digest-fixes.sh` |

**The measured source** is the worktree as `final-source/` records it:
the tracked diff, and the sha256 of every file under `src/` and `tests/`,
`Cargo.toml` and `build.rs`. `sha256sum -c` passed against it after the
build and at the end of the measurement chain (`chain-r4.log`).

**Review 4's fixes** came afterwards, and `final-source-r5/` records the
source as it is now. They changed:
- `src/allocator.rs`: the tunable decision as a Linux-only enum with its
  reasons;
- `src/service/mod.rs`: the spawn's environment handling, now
  Linux-only, with the directory lookup's failure propagated;
- `src/cli/doctor.rs`: wording and quoting;
- `src/cli/delivery.rs`: stderr writes;
- `src/process_limits.rs`: a comment;
- the unit tests in those files.

None touches the allocator's measured path: the `prctl` at start, and the
tunable a client adds in the measured environment. The owner directed not
to re-measure (decision 1 of `run-b44acccb`); the receipts below are the
measured source's. Every figure below comes from this
round (review 2), and `evidence-tables.py` computes each table from its
receipt.

**Machine state** (owner's answer `3bdcb2ae`). Through the night of
2026-12-03 to 04, other sessions on this machine kept the 1-minute load
at 1 to 20 and the package at up to 100 °C (receipts in `superseded/`).
The owner ruled:
- **Measure under load, interleaved,** and judge the change by the
  counters contention does not move: instructions, dTLB misses, page
  faults, `AnonHugePages`, and the processes' THP state.
- **Wall and cycle ratios** are indicative only.
- **The absolute timings** belong to a quiet-machine checkpoint the owner
  will run before the 30 s gate is judged.

Every request below therefore waited at most 20 s at a gate on the
package temperature (below 60 °C) and the 1-minute load (below 2.5), and
logged both and its effective clock. This round, from 04:58 to 05:42,
happened to run in a quieter spell:
- the warm service launched at load 0.75–1.62 and 55–62 °C;
- the direct pairs launched at load 0.79–1.40 and 56–69 °C;
- effective clocks within each pair were within 2.1%.

Its wall times are therefore close to quiet measurements. They are
reported as measured, and the owner's quiet-machine checkpoint still
decides the absolute figures.

## 4. Measurements

### Warm service, interleaved (`service-pairs.sh`)

Head's and the final source's services ran side by side, each in its own
private service directory and with an idle time of 14,400 s, so neither
expired during the other's requests. Each was started by a client as
Command Center starts processes, with THP disabled and `GLIBC_TUNABLES`
unset:
- head's stayed with THP disabled and small pages;
- the final source's client gave its service `glibc.malloc.hugetlb=1`,
  and the service cleared its flag.

Each root ran twice per service, without `--direct`. In each pair the
two services run back to back, head first in one round and final first
in the other. Per request the log has:
- the counters of the service's process over the request (`perf stat
  -p`);
- RSS and `AnonHugePages` 5, 10, … 30 s after the answer, and the
  service's `THP_enabled`.

| Service | Load (cold `--type`) | Settled after load | Warm `--type`, median of 20 | Peak (VmHWM) |
| --- | --- | --- | --- | --- |
| head (`THP_enabled: 0`, no `GLIBC_TUNABLES`) | 6.37 s | 2,142 MB, 0 MB on huge pages | 128.4 ms | 7,120 MB |
| final (`THP_enabled: 1`, `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`) | 5.82 s | 2,136 MB, 57–86 MB on huge pages | 122.5 ms | 7,158 MB |

| Request | Gate (waited, °C, load) | Wall s | User s | Instr G user / kernel | Cycles G user | Clock GHz | dTLB load / store M | Page faults M | AnonHugePages MB at 30 s | Settled RSS MB 5–30 s | THP | Answer |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` r1 head | 5 s, 58, 1.13 | 38.73 | 42.17 | 245.3 / 10.98 | 185.4 | 4.398 | 244 / 60.7 | 1.38 | 0 | 2,219–2,219 | 0 | same as recorded |
| `observe-target` r1 after | 5 s, 57, 1.11 | 39.01 | 40.46 | 245.3 / 22.48 | 178.2 | 4.405 | 191 / 49.3 | 0.87 | 237 | 2,212–2,212 | 1 | same as recorded |
| `gateway-returns` r1 after | 5 s, 57, 1.24 | 35.49 | 39.21 | 245.3 / 10.16 | 171.6 | 4.378 | 161 / 44.3 | 0.62 | 298 | 2,253–2,256 | 1 | same as recorded |
| `gateway-returns` r1 head | 5 s, 57, 1.15 | 39.07 | 42.79 | 245.3 / 9.90 | 190.1 | 4.442 | 247 / 62.6 | 1.29 | 0 | 2,261–2,261 | 0 | same as recorded |
| `predicate-mode` r1 head | 5 s, 58, 1.15 | 38.68 | 42.19 | 245.4 / 9.78 | 185.9 | 4.407 | 247 / 62.7 | 1.28 | 0 | 2,308–2,308 | 0 | same as recorded |
| `predicate-mode` r1 after | 10 s, 56, 0.89 | 35.54 | 39.49 | 245.4 / 7.07 | 173.5 | 4.393 | 163 / 39.0 | 0.52 | 294 | 2,257–2,257 | 1 | same as recorded |
| `factory-deps` r1 after | 10 s, 56, 1.00 | 34.90 | 39.11 | 245.5 / 5.98 | 172.3 | 4.405 | 166 / 39.2 | 0.51 | 300 | 2,322–2,328 | 1 | same as recorded |
| `factory-deps` r1 head | 5 s, 56, 0.87 | 38.63 | 42.43 | 245.4 / 9.77 | 187.0 | 4.406 | 247 / 62.6 | 1.28 | 0 | 2,353–2,353 | 0 | same as recorded |
| `class-returns` r1 head | 5 s, 56, 0.90 | 38.67 | 42.27 | 245.5 / 9.72 | 186.4 | 4.41 | 248 / 62.8 | 1.27 | 0 | 2,342–2,342 | 0 | same as recorded |
| `class-returns` r1 after | 5 s, 56, 0.75 | 35.27 | 39.52 | 245.6 / 5.51 | 172.6 | 4.368 | 164 / 39.3 | 0.48 | 296 | 2,320–2,322 | 1 | same as recorded |
| `module-const` r1 after | 5 s, 56, 1.52 | 35.10 | 39.53 | 245.6 / 4.97 | 174.3 | 4.408 | 165 / 39.2 | 0.47 | 300 | 2,324–2,328 | 1 | same as recorded |
| `module-const` r1 head | 5 s, 56, 1.62 | 38.49 | 42.22 | 245.6 / 9.81 | 186.6 | 4.419 | 248 / 62.9 | 1.28 | 0 | 2,344–2,344 | 0 | same as recorded |
| `observe-target` r2 after | 5 s, 57, 1.20 | 34.88 | 39.27 | 245.4 / 5.04 | 173.3 | 4.413 | 164 / 39.5 | 0.48 | 294 | 2,320–2,320 | 1 | same as recorded |
| `observe-target` r2 head | 5 s, 57, 1.59 | 38.20 | 41.83 | 245.4 / 9.78 | 184.8 | 4.419 | 247 / 62.7 | 1.28 | 0 | 2,343–2,343 | 0 | same as recorded |
| `gateway-returns` r2 head | 5 s, 56, 1.03 | 38.31 | 41.85 | 245.4 / 9.80 | 185.2 | 4.425 | 247 / 62.7 | 1.28 | 0 | 2,328–2,328 | 0 | same as recorded |
| `gateway-returns` r2 after | 5 s, 56, 0.75 | 35.40 | 39.66 | 245.4 / 5.01 | 176.0 | 4.438 | 164 / 39.1 | 0.48 | 298 | 2,329–2,333 | 1 | same as recorded |
| `predicate-mode` r2 after | 10 s, 55, 0.99 | 34.79 | 39.05 | 245.4 / 4.96 | 172.8 | 4.426 | 167 / 39.0 | 0.47 | 294 | 2,356–2,356 | 1 | same as recorded |
| `predicate-mode` r2 head | 5 s, 56, 1.02 | 38.11 | 41.76 | 245.4 / 9.82 | 185.1 | 4.431 | 247 / 62.8 | 1.29 | 0 | 2,349–2,349 | 0 | same as recorded |
| `factory-deps` r2 head | 5 s, 56, 1.05 | 38.64 | 42.26 | 245.3 / 9.81 | 186.1 | 4.404 | 247 / 62.6 | 1.29 | 0 | 2,346–2,346 | 0 | same as recorded |
| `factory-deps` r2 after | 5 s, 55, 0.86 | 35.12 | 39.41 | 245.4 / 5.04 | 173.1 | 4.393 | 161 / 39.2 | 0.48 | 302 | 2,363–2,365 | 1 | same as recorded |
| `class-returns` r2 after | 5 s, 62, 0.94 | 34.90 | 39.35 | 245.6 / 5.04 | 174.1 | 4.425 | 163 / 38.9 | 0.48 | 294 | 2,371–2,371 | 1 | same as recorded |
| `class-returns` r2 head | 5 s, 56, 0.78 | 38.43 | 42.16 | 245.6 / 9.83 | 186.3 | 4.419 | 248 / 62.9 | 1.29 | 0 | 2,358–2,358 | 0 | same as recorded |
| `module-const` r2 head | 5 s, 56, 0.79 | 38.42 | 42.14 | 245.5 / 9.81 | 186.4 | 4.423 | 248 / 62.7 | 1.28 | 0 | 2,349–2,349 | 0 | same as recorded |
| `module-const` r2 after | 5 s, 57, 0.99 | 35.11 | 39.42 | 245.6 / 5.05 | 173.4 | 4.398 | 166 / 39.7 | 0.48 | 298 | 2,372–2,377 | 1 | same as recorded |

`AnonHugePages` is the 30 s sample, and the 5–30 s samples are in the
log. The final service's first value-flow request (`observe-target` r1) spent 22.48 G kernel instructions and 0.87 M page faults, against 4.96–10.16 G and 0.47–0.62 M over its 11 later requests. That is consistent with the
kernel assembling huge pages for its first large heap growth (defrag
`madvise`), as T30-0's first `module-const` run showed.

**Final ÷ head within each interleaved pair:**

| Pair | Wall | User cycles | User instructions | dTLB load misses | dTLB store misses | Page faults | Clock head / final GHz |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` r1 | 1.007 | 0.961 | 1.0000 | 0.780 | 0.812 | 0.629 | 4.398 / 4.405 |
| `gateway-returns` r1 | 0.908 | 0.903 | 1.0000 | 0.654 | 0.707 | 0.480 | 4.442 / 4.378 |
| `predicate-mode` r1 | 0.919 | 0.933 | 1.0001 | 0.662 | 0.621 | 0.406 | 4.407 / 4.393 |
| `factory-deps` r1 | 0.903 | 0.922 | 1.0004 | 0.672 | 0.626 | 0.402 | 4.406 / 4.405 |
| `class-returns` r1 | 0.912 | 0.926 | 1.0003 | 0.661 | 0.627 | 0.374 | 4.41 / 4.368 |
| `module-const` r1 | 0.912 | 0.934 | 1.0001 | 0.666 | 0.623 | 0.366 | 4.419 / 4.408 |
| `observe-target` r2 | 0.913 | 0.938 | 1.0002 | 0.665 | 0.631 | 0.375 | 4.419 / 4.413 |
| `gateway-returns` r2 | 0.924 | 0.951 | 1.0000 | 0.663 | 0.624 | 0.371 | 4.425 / 4.438 |
| `predicate-mode` r2 | 0.913 | 0.934 | 1.0002 | 0.678 | 0.621 | 0.366 | 4.431 / 4.426 |
| `factory-deps` r2 | 0.909 | 0.930 | 1.0001 | 0.655 | 0.625 | 0.375 | 4.404 / 4.393 |
| `class-returns` r2 | 0.908 | 0.935 | 0.9999 | 0.657 | 0.619 | 0.376 | 4.419 / 4.425 |
| `module-const` r2 | 0.914 | 0.930 | 1.0002 | 0.669 | 0.633 | 0.376 | 4.423 / 4.398 |

Result:
- **User instructions:** equal, 245.3–245.6 G on head and 245.3–245.6 G on the final source.
- **dTLB misses:** load misses 244–248 M on head against 161–191 M; store misses 60.7–62.9 M against 38.9–49.3 M.
- **Page faults:** 1.27–1.38 M on head against 0.47–0.87 M. Kernel instructions: 9.72–10.98 G against 4.96–22.48 G, the high end being the first request.
- **Huge pages.** The final service holds 237–302 MB on huge pages 30 s after each answer, with `THP_enabled: 1`. Head's holds 0, with `THP_enabled: 0`.
- **Memory.** Settled RSS 5–30 s after each answer: head 2,219–2,358 MB, final 2,212–2,377 MB, both under the settled gate of 5,071,266,816 bytes.
- **Answers.** All 24 answers are the recorded ones.
- **Time, measured in the quiet spell.** Indicative until the owner's checkpoint:
  - head took 38.11–39.07 s per warm request, and the final source 34.79–39.01 s;
  - after its first request, the final source took 34.79–35.54 s;
  - wall ratios are 0.903–0.924 in 11 of the 12 pairs, and 1.007 for the first;
  - the means are 38.53 s against 35.46 s, 3.07 s apart.

### Direct, interleaved pairs (`pairs.sh`)

Head against the final source run with
`GLIBC_TUNABLES=glibc.malloc.hugetlb=1` (`after-hp`), as a user sets it
for a direct request, in A-B then B-A order per root. Then one pair per
root of head against the final source without the variable (`after`).
Every run goes through the owner's `profile-run.sh` (600,000 ms,
14,000 MiB, `--limit all`), with `perf stat -p` for cycles, dTLB misses
and page faults, and `smaps_rollup` sampled every 2 s.

| Run | °C / load before (waited) | Wall s | User s | Sys s | Instr G user / kernel | Cycles G user / kernel | Clock GHz | dTLB load / store M | Page faults M | Peak MB | AnonHugePages MB | THP_enabled samples |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `module-const` head | 56 / 0.79 (5 s) | 45.93 | 54.73 | 3.68 | 323.6 / 17.2 | 233.1 / 14.3 | 4.259 | 259 / 69.1 | 2.12 | 6,696 | 0 | 23 THP_enabled:0 |
| `module-const` after-hp | 63 / 1.05 (20 s) | 40.96 | 50.68 | 2.50 | 323.5 / 10.3 | 213.2 / 9.7 | 4.206 | 144 / 34.3 | 0.94 | 6,698 | 2,196 | 20 THP_enabled:1 |
| `observe-target` head | 63 / 1.18 (20 s) | 45.20 | 53.72 | 3.62 | 323.2 / 17.0 | 228.6 / 13.7 | 4.256 | 258 / 67.0 | 2.09 | 6,669 | 0 | 22 THP_enabled:0 |
| `observe-target` after-hp | 62 / 1.40 (20 s) | 40.83 | 50.10 | 2.51 | 323.3 / 10.4 | 215.4 / 9.7 | 4.299 | 145 / 33.7 | 0.93 | 6,670 | 2,133 | 20 THP_enabled:1 |
| `module-const` after-hp | 59 / 1.09 (20 s) | 40.56 | 49.57 | 2.53 | 323.4 / 10.5 | 215.0 / 9.7 | 4.337 | 146 / 34.5 | 0.93 | 6,658 | 2,095 | 20 THP_enabled:1 |
| `module-const` head | 62 / 0.88 (20 s) | 44.59 | 52.58 | 3.50 | 323.5 / 16.7 | 227.4 / 13.8 | 4.326 | 258 / 68.7 | 2.10 | 6,658 | 0 | 22 THP_enabled:0 |
| `observe-target` after-hp | 61 / 0.96 (20 s) | 40.03 | 49.48 | 2.61 | 323.5 / 10.5 | 212.0 / 9.8 | 4.284 | 144 / 30.9 | 0.94 | 6,771 | 2,368 | 20 THP_enabled:1 |
| `observe-target` head | 69 / 0.84 (20 s) | 44.52 | 52.92 | 3.58 | 323.5 / 17.0 | 226.1 / 13.9 | 4.273 | 257 / 69.1 | 2.12 | 6,689 | 0 | 22 THP_enabled:0 |
| `module-const` head | 62 / 0.83 (20 s) | 44.51 | 53.18 | 3.54 | 323.5 / 17.0 | 227.3 / 14.0 | 4.274 | 259 / 68.7 | 2.09 | 6,657 | 0 | 22 THP_enabled:0 |
| `module-const` after | 63 / 1.20 (20 s) | 44.80 | 52.94 | 3.53 | 323.7 / 16.8 | 231.2 / 14.1 | 4.367 | 260 / 69.0 | 2.09 | 6,644 | 0 | 22 THP_enabled:1 |
| `observe-target` after | 60 / 1.27 (20 s) | 43.91 | 51.74 | 3.52 | 323.4 / 17.4 | 225.4 / 14.1 | 4.356 | 256 / 69.5 | 2.13 | 6,752 | 0 | 22 THP_enabled:1 |
| `observe-target` head | 59 / 1.04 (20 s) | 44.60 | 52.49 | 3.61 | 323.6 / 16.9 | 228.4 / 14.1 | 4.352 | 257 / 69.3 | 2.12 | 6,742 | 0 | 22 THP_enabled:0 |

| Pair (order) | Wall gain s | User gain s | Clock difference |
| --- | --- | --- | --- |
| `module-const` head → after-hp | 4.97 | 4.05 | 1.2% |
| `observe-target` head → after-hp | 4.37 | 3.62 | 1.0% |
| `module-const` after-hp → head | 4.03 | 3.01 | 0.3% |
| `observe-target` after-hp → head | 4.49 | 3.44 | 0.3% |
| `module-const` head → after | -0.29 | 0.24 | 2.1% |
| `observe-target` after → head | 0.69 | 0.75 | 0.1% |

Result:
- **With the tunable,** the four pairs, two in each order, gain 4.03–4.97
  s of wall time and 3.01–4.05 s of user time, at clocks within 1.2%.
  T30-0 measured 2.70–4.29 s on a quiet machine.
  - dTLB load misses fall from 257–259 M to 144–146 M, and store misses
    from 67.0–69.1 M to 30.9–34.5 M;
  - page faults fall from 2.09–2.12 M to 0.93–0.94 M, and kernel
    instructions from 16.7–17.2 G to 10.3–10.5 G;
  - 2,095–2,368 MB of the heap is on 2 MB pages (T30-0: 1,837–2,305 MB);
  - user instructions (323.2–323.6 G) and peak RSS (6,658–6,771 MB) are
    unchanged.
- **Without the variable** the final source clears its flag
  (`THP_enabled: 1` in every sample), but its heap stays on small pages:
  0 MB on huge pages and head's counters, and wall differences of −0.29
  and +0.69 s. That is the ruling's design for direct requests.
- **Answers.** Every run's answer bytes equal its root's recorded hash
  (`pairs.out`).

### The six roots, final source (`post-accept-corpus.sh`)

Against `.cc/temp/v7b/corpus-answers`, direct, `GLIBC_TUNABLES` unset:
all six give their recorded answers.

| Root | Wall s | Instructions G (user) | Peak MB | Answer |
| --- | --- | --- | --- | --- |
| `observe-target` | 44.14 | 339.93 (323.44) | 6,661 | complete results 3 unknowns 0; same as recorded |
| `gateway-returns` | 43.55 | 339.96 (323.42) | 6,703 | complete results 10 unknowns 0; same as recorded |
| `predicate-mode` | 44.84 | 339.51 (323.48) | 6,533 | partial results 0 unknowns 1; same as recorded |
| `factory-deps` | 44.56 | 339.86 (323.46) | 6,672 | complete results 7 unknowns 0; same as recorded |
| `class-returns` | 44.56 | 340.05 (323.56) | 6,736 | partial results 37 unknowns 228; same as recorded |
| `module-const` | 44.45 | 340.11 (323.63) | 6,648 | partial results 36 unknowns 228; same as recorded |

All are within the 350 G and 7.9 GB limits: 339.51–340.11 G and 6,533–6,736 MB.

### Solution digest, each root before and after

`digests.sh head-digest after-digest`: each root once on each digest
build, `--direct`, `TSPARSE_VALUE_FLOW_DIGEST=1`, through
`profile-run.sh` (`digests.out`; receipts `runs/d-*`). The comparison
ignores only the elapsed seconds that end each line. Every root's two
lines, after solving and at the request end, are **equal before and
after**, and its answer bytes are identical:

| Root | Equal | All (after solve) | Nodes | Edges | Values | Search tables | At the request end | Answer sha |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `observe-target` | yes | `e77368a02f009acf` | `831693d0…` | `3b42537d…` | `99800c54…` | `9f24c948…` | the same | `f919c43b6b4260df` |
| `gateway-returns` | yes | `aeb0a879fd73191e` | `e0c0fd23…` | `1c42f970…` | `e3ff0835…` | `1cf3b056…` | the same | `a3bd3a9f5bf1657f` |
| `predicate-mode` | yes | `177775a81263dbbb` | `78319ab9…` | `c386a6ac…` | `7a890acd…` | `263eef61…` | the same | `2ce901f77cfceccc` |
| `factory-deps` | yes | `2f0da80b2fd01b74` | `e71a59da…` | `1c42f970…` | `e3ff0835…` | `1cf3b056…` | the same | `b4d7af528bc66aa3` |
| `class-returns` | yes | `99ec90d9435df8e8` | `ce62e4ba…` | `fe518f7d…` | `f5f8ecb5…` | `f1925c6d…` | `6ea9714440162356` | `18d6b8bec06cf86b` |
| `module-const` | yes | `aa6a3dedb413c669` | `ac008891…` | `fe518f7d…` | `f5f8ecb5…` | `f1925c6d…` | the same | `6a46ff458905811c` |

Each graph has 7,843,584 nodes, 18,553,812 edges, 26,824,175 entries,
7,589 full slots and 3,353,358 steps. `class-returns` has one more edge
and two more entries at its end, since its root setup adds a view, as in
T30-0. The edge, value and search-table hashes equal T30-0's on every
root. The 24 digest calls took 9.3–10.2 s each.

`verify-digest-fixes.sh` on `after-digest-r5-tsparse`, the digest build of
the source after review 4's fixes (`verify-digest-fixes-r5.out`):
- **Direct, digest written.** A request with the variable printed two
  digest lines, and its answer was identical to one without it.
- **stderr on `/dev/full`.** The request exited 2 with `{"error":{"kind":"Io","message":"cannot
  write the value-flow digest to stderr: No space left on device (os
  error 28)",…},"outcome":"error",…}` on stdout.
- **stderr read-only** (`2</dev/null`). The request exited 2 with the
  same document naming `Bad file descriptor (os error 9)`.
- **Text mode** (no `--json`). With stderr on `/dev/full` the request
  exited 2, not with a panic (101), and so it did with stderr read-only.
  The failure's text goes to that same broken stderr, so the exit code
  carries the outcome (review 4).
- **Service.** A supervisor-started service with the variable set
  answered a value-flow request through the client identically and wrote
  no digest line.

### Small requests (`small-requests.py`, `small-gated.sh`)

80 interleaved rounds of each request from the corpus directory, the
first 5 dropped; wall time per process. Raw timings, binary hashes and
machine state are in `small-requests.json` (its 20 s gate ended at 59 °C and load 1.11).

| Request | Head | Final |
| --- | --- | --- |
| `--outline src/lib/git/client.ts` | 6.37 ms (p10–p90 1.49–6.53) | 6.36 ms (1.46–6.52) |
| `--version` | 3.92 ms (0.92–4.00) | 3.95 ms (0.93–4.03) |

Every process clears its flag with one system call, and no process
re-executes. A client that starts a service reads `environ` once more to
decide its environment. Small requests are as fast as head's within the
spread. The doctor's finding text says "about 10% slower", near the top
of T30-0's quiet 6–10% (2.70–4.29 s of about 44 s).

## 5. Verdict

- **Service.** A service a client starts has its heap on huge pages:
  - dTLB misses fall by about a third (load) and two fifths (store);
  - page faults fall by about three fifths, and kernel instructions by
    half;
  - instructions, answers and settled memory are unchanged.
  In this round's quiet spell its warm requests took 34.8–35.5 s against
  head's 38.1–39.1 s, after its first request.
- **Direct.** A direct request gets the same with
  `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`: 4.03–4.97 s in this round's
  pairs, against T30-0's 2.70–4.29 s. Without the variable it stays on
  small pages and has head's counters and time.
- **Absolute timings.** The owner's quiet-machine checkpoint before the
  30 s gate decides them; the figures here are indicative.
- **Small requests:** unchanged.
- **Digests:** equal on all six roots.

## 6. Receipts

Under `.cc/temp/t30-1/`:
- **Scripts:** `build-all.sh`, `chain-r4.sh` (this round's whole chain),
  `service-pairs.sh`, `pairs.sh`, `digests.sh`, `verify-digest-fixes.sh`,
  `small-requests.py`, `small-gated.sh`, and `evidence-tables.py` and
  `compose-evidence.py`, which compute these sections from the receipts
  (`evidence-tables.out`).
- **Logs and outputs:**
  - `chain-r4.log`;
  - `service.log` and `runs/svc-*`;
  - `pairs.out`, `pairs.log` and `runs/p-*`;
  - `digests.out` and `runs/d-*`;
  - `corpus-after.out` and `corpus-after-*`;
  - `verify-digest-fixes-r5.out`, `small-requests.txt`,
    `small-requests.json`, `binaries.sha256`, `final-source/` and
    `final-source-r5/`.
- **`superseded/`:** every earlier round, its binaries voided by review
  or its runs by load:
  - `candidate-1/` and `review-1/` (the re-execution designs);
  - `review-2-premature/`, `review-2-contended/`, `review-3-load17/` and
    `review-3/` (the runs before review 2's fixes);
  - `diag/`, `runs-first` and `round2/` (the digest's lib-name
    diagnosis).
