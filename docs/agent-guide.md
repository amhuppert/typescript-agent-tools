# What agents are told

Agents learn to use `tsparse` from the pages that ship with it. This file does not
repeat them. It says which page owns what, and keeps what only this repository
needs: the measurements behind the costs that the pages state, and which friction
is the design and which is a defect.

| Page | Read by | Owns |
| --- | --- | --- |
| [`SHARED_AGENTS_BLOCK.md`](../SHARED_AGENTS_BLOCK.md) | every agent of a repository that copies it into its `AGENTS.md` | when to use the tool, the first commands, how to load the skill |
| [`SKILL.md`](../plugins/tsparse/skills/tsparse/SKILL.md) | an agent that is about to read TypeScript | the habits: what to run first, selectors, use with `rg` and `jq`, what exit 1 means, when to use each operation |
| [`references/`](../plugins/tsparse/skills/tsparse/references) | an agent with one task | that task: [long reads and structure](../plugins/tsparse/skills/tsparse/references/reading.md), [uses](../plugins/tsparse/skills/tsparse/references/uses.md), [types](../plugins/tsparse/skills/tsparse/references/types.md), [value flow and call paths](../plugins/tsparse/skills/tsparse/references/value-flow.md), [editing](../plugins/tsparse/skills/tsparse/references/editing.md), [projects and failures](../plugins/tsparse/skills/tsparse/references/project.md) |
| `tsparse --help`, `tsparse --OP --help` | an agent that needs a flag, a limit or a failure | flags, limits, exit codes; generated from the registry, as the [CLI reference](cli-reference.md) is |

An agent outside this repository has the binary and the skill, not `docs/`. So a rule
that changes what an agent does stands in a page or in help, and the reason for it here
or in the document of its operation. `tests/agent_pages.rs` holds the pages to their
sizes, their links, the registry's names, and commands that run as written. The
[evidence](agent-reading-design.md#evidence) for the habits is in the design.

## Cost model

Measured on Command Center, a Next.js application whose configuration
searches 4,160 files, with this repository at `2a59e7c` (release build,
2026-10-17, on a shared host at a load average of about 4;
[single-thread work](performance-single-thread-opportunities.md#implementation-status),
which records this repository's revision but not Command Center's):

| Request | Time | Memory |
| --- | ---: | ---: |
| Warm project query: references, type, or outline | 124–155 ms, about 110 ms of it checking that no input changed | |
| First project query, which starts the service | 5.9–6.4 s | service holds 1,563–1,591 MB |
| First project query after a one-file edit | 4.2–4.5 s | service holds 1,310–1,435 MB |
| Warm member search (`--name AgentTaskRunner.run`) | 9.5–9.6 s | |
| `--direct` project load, every time | 6.05–6.3 s | peak 1.94–1.95 GiB |

Commands that load no project take milliseconds: `--check` of a small file
5 ms, an outline of the largest file 20 ms, and `--references-status` 4.5–4.6 ms
(2026-10-17: the release build of the performance work's final working tree,
binary `53cc1fe9d6fc2e0b…`, measured beside baseline `76e6b61`, whose
file-only times were the same;
[Command Center performance](performance-command-center.md#current-state-2026-10-17-after-the-performance-work)).
A service exits after 10 idle minutes, the default of
`TSPARSE_SERVICE_IDLE_SECS` ([references-serve](cli-reference.md#references-serve)),
and the next project query starts it again.

The rules for agents that follow from these times are in
`plugins/tsparse/skills/tsparse/references/project.md`, which gives rounded
values. Correct it when a new measurement changes one of them.

## Friction

### Designed friction: absorb it

These constraints are the design, not defects.

| Friction | Why | Do instead |
| --- | --- | --- |
| Exact names | `--name` selects declarations spelled exactly NAME, never a near match, so a typo cannot select another symbol. | Find the spelling with `--outline` or text search. |
| No partial batches | A batch is selected in the original files and validated together; it is prepared completely or rejected, and no subset is offered. | Fix what the failure names (an invalid batch lists every issue) and run the whole batch again. |
| No ancestor `tsconfig.json` search | `--project` names the configuration, so an answer is never about a project you did not name. | Pass the configuration's path. |
| No fallback from the service to a direct load | A transport failure exits 2 and never becomes a direct load, so a broken service is reported rather than hidden. | Run the `--doctor` command the failure prints, or add `--direct` yourself. |
| Project references rejected | A configuration with non-empty `references` is rejected rather than searched partially. | Pass the configuration of the referenced project you mean. |
| Exit 1 on partial results | A partial answer must not pass for a complete one; it is delivered with its gaps or issues. | Use what it covers, and read the gaps. |
| New-file-only outputs | An editing command writes `--plan` and `--output` only as new files: no outcome may replace a file the command read or edits. | Choose another path. |
| One writer during apply | `--apply` checks every file's bytes and identity, then replaces them; another writer makes the plan stale (exit 1, nothing changed) or can leave files to recover (exit 2). | Keep other writers away while applying; prepare a stale plan again. |

### Incidental friction: report it

These are defects. The block asks agents to report each with the command, its
output, and what they needed.

- **Silent truncation:** output that withholds items without saying so: text
  without a line that counts them and names the command that shows them,
  or a JSON document without a `display` entry that counts them and gives
  `next.argv`.
- **A message that misleads:** a failure, remedy, or printed command that
  points the wrong way, or a printed command that fails when run as printed.
- **A missing verb:** a question about declarations, symbols, or types that
  you had to answer by text search or by reading files because no operation
  asks it.
- **A read that answers from the wrong state:** an answer that does not
  match the files as they are now, such as a project query after an edit that
  still shows the old text.
