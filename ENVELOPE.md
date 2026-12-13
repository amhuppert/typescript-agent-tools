# Operating envelope

`tsparse` is a local CLI and a per-project background service that one author runs on their own machines, macOS and Linux, almost always through coding agents (Claude Code, Codex) that read its text or JSON output. Several agents run at once in separate git worktrees, each with its own service, and they edit files between queries. A failure costs the author's time; edited source lives in git. Nearest archetype: single-operator tool, daemon variant, driven by agents. It departs from the archetype in scale: it must answer quickly and within memory on very large TypeScript projects, so memory compaction, parallel freshness validation, and cross-generation reuse are inside the envelope.

| Dimension | Condition |
|---|---|
| Users | The author, through coding agents acting on the author's behalf. The author operates it at a terminal and is the only reader of its errors. A misbehavior affects only the author's checkouts. |
| Trust | Callers are trusted local processes of the same user. Everything parsed (sources, `tsconfig.json`, `package.json`, `node_modules`, saved plans, batch files) is hostile data: parsed strictly under depth budgets, never executed. Filesystem layout is benign: git checkouts, no other users on the machine. |
| Concurrency | Several agents at once in separate worktrees, each with its own service. Several CLI invocations against one service, which serializes them. Files edited by the author or an agent between two queries, never during an apply. |
| Topology | One machine. The CLI, one background service per configuration over a Unix socket, and a child process to start the service. macOS and Linux. No network. |
| Lifetime | A CLI run lasts milliseconds to seconds; a service lives until ten idle minutes pass. A saved plan is applied in the same session with the same build. The tool owns no durable state: runtime sockets and locks, saved plans, and harness pass-trees are all disposable. |
| Failure cost | The author's time. A wrong edit is recovered from git; a wrong answer misleads one agent step. A service killed by a limit rebuilds on the next query. |
| Compatibility | The author's agents, through the plugin skill and the shared `AGENTS.md` block. The Node harness and Command Center validation depend on exit codes 0/1/2. Its own plan format within one build. No external consumers: nothing is published or tagged. |
| Scale | One very large TypeScript project at a time, on the order of 4,000 to 8,000 program inputs and 460,000 declarations. Two services resident on a 16 GiB machine, except that such a machine runs one value-flow request at a time (below). General warm-query expectation: 100 to 200 ms, with the explicit Capability F member-search exception below. Retained memory per service is about 2 GB today, which is the working ceiling. |

### Capability F member-search exception, approved 2026-10-28

For the existing fixed-corpus member-reference journeys, the warm per-request
ceilings are 7,000 ms for annotated-member and contextual-member, and 4,000 ms
for jsx-member. These multi-second budgets supersede the general 100–200 ms
expectation for these large-project member searches. Direct member limits remain
1.5× the corresponding C-N0 observations; cold initialization remains separately
reported. This exception leaves non-member requirements and request limits
unchanged. The [acceptance policy](docs/flow-acceptance-policy.md) retained
the original 2,471,798,784-byte settled-footprint ceiling. The later
[Linux checkpoint](docs/flow-corpus-checkpoint-linux.md#the-restated-gate)
uses 5,071,266,816 bytes of settled RSS per service on that machine.
Per-generation semantic caching remains deferred.

### Capability F value-flow exception, approved 2026-11-30

A value-flow request (`--value-flow`) examines the whole searched universe.
On the reference corpus (5,325 searched files), allow a minute or
more under load and about 7 GB of peak resident memory. On a 16 GiB
machine run one value-flow request at a time, including across separate
services. A single service queues the next request during
[cleanup](docs/flow-design.md#memory-after-a-served-request). Separate
services do not share that queue. The first service can still hold its
graph at client exit, so allow it to free that memory before starting
value flow on another service.

The [final Linux trials](docs/flow-final-validation.md#value-flow) met the
30 s warm goal with quiet starts, cooldowns and raised limits. Under load
even [warm requests](docs/value-flow-t30-9-evidence.md#warm-service) exceeded
60 s. After review the process watchdog remains the only budget, with shared
defaults of 8,192 MiB (`TSPARSE_MAX_MEMORY_MB`) and 120,000 ms
(`TSPARSE_QUERY_TIMEOUT_MS`). Larger projects may need higher limits.

The client waits 300 s or, when longer, its own deadline plus 15 s. The
service keeps the limits it started with. To raise them, stop the service
started with lower limits (`--doctor` reports the difference). The next
request starts one with the new environment. Time queued behind other
requests on the same service counts against the client's wait. The
[budget evidence](docs/value-flow-budget-evidence.md) records the
measurements.

## Outside the envelope

Conditions this code will not meet, so no mechanism is added for them:

- Other users on the machine, hostile callers, authentication.
- A second machine, network transport, container or cloud deployment.
- Operating systems other than macOS and Linux: never Windows, FreeBSD, iOS, or Android.
- External consumers of the library API, the plan format, or the batch format. A client and a service of different builds are refused, not bridged.
- A writer that changes a file's contents while leaving its size, modification time, and inode unchanged.
- Files whose ACLs, extended attributes, flags, group, or ownership must survive an edit.

## Accepted inputs

Refused with a plain error, never classified or recovered from:

- Non-regular files (pipes, devices, sockets) where a source, configuration, manifest, or runtime file is expected.
- Hard links, immutable or hidden flags, and files owned by another user, as edit targets.
- Paths and names that are not valid Unicode; UTF-16 sources; invalid UTF-8.
- Source files longer than `u32::MAX` bytes, and files whose control flow has more than `u32::MAX` nodes or containers.
- Configurations with project references.
- Plans whose build identifier or recorded bytes no longer match.

## Recovery

A failed query costs a rerun. A service that a limit discards rebuilds on the next query. Edited sources live in git: a half-applied batch is restored by the tool when the files are still its own, otherwise reported with its backup paths, and `git checkout` is the last resort. No partial-progress state is kept or reported. The one non-regenerable artifact is a saved plan, which is written as a new file only.

## Current scope and deferrals

This tree supports parsing and syntax checks, outline and show,
references and member references, types, construction sites, body replacement,
statement insertion, batch editing with plans and apply, service administration
and doctor.

[Capability F](docs/flow-plan.md#current-status) was validated locally on Linux
and remains unreleased. Part N narrows types at uses, including member
receivers and construction dependencies. Part V traces possible runtime
sources or destinations across searched files. A complete answer is bounded
by the [model](docs/flow-design.md#examined-universe). Located unknowns,
including overflow beyond 256 distinct values per slot, make affected answers
partial. [Display limits](docs/cli-reference.md#value-flow) only hide output.

Deferred work includes the following improvements.

- A semantic cache per generation: repeated type and member queries on an unchanged snapshot stop repaying checker initialization and reparse.
- Incremental rebinding after an edit: the first query after a change stops costing a full rebind.
