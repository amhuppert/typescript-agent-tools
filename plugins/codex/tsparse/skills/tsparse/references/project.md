# Questions to a project: which one, what they cost, and why they fail

A question with `--project` loads the project into a service in the background and asks it. So
do edits with `--project`. `--doctor` without `--load`, `--references-status` and
`--references-stop` only look at the service and start none. Read this when such a command is
slow, fails, or cannot find a file. The paths and names in the commands are examples.

## Which project

Pass the `tsconfig.json` that includes the files you ask about. TSParse does not look for one
in the directories above.

- `not one of the project's searched files`, exit 2: the `files`, `include` and `exclude` of that
  configuration leave the file out, or it is in `node_modules` or a declaration library. Pass
  the configuration that includes it, or read the file without `--project`.
- `Project references are not supported`, exit 1: this configuration has `references` to
  others, with or without files of its own. Pass the one of the package that you ask about, or
  a configuration that you write for the question, without `references`.
- An answer covers one project. In a repository with several, ask each that may use the
  symbol.

`--show` and `--outline` of a file that you can name need no project. Then they take
milliseconds, and work on JavaScript, on code with broken imports and on files outside every
project.

## What it costs

On a project of about 4,000 files:

| Command | Time |
| --- | --- |
| a file, without `--project` | 5 to 20 ms |
| the first question to a project | about 6 s |
| the first question after any file changed | about 4.5 s |
| the next: `--definition`, `--type`, a bare name with `--references`, `--show` | under 0.2 s |
| `--check` after an edit | about 4.5 s, the load of the changed project |
| `--apply-patch` with `--project`, or an `--edit-batch` that renames, moves or deletes | about 8 s; a refusal under 0.2 s |
| `--apply` of a rename, a move or a deletion, which is prepared again | about 15 s |
| 150 exports with `--references --summary` | about 3 s |
| a member with `--references` | about 10 s |
| `--constructs` | 15 to 25 s |
| `--value-flow`, `--call-paths` | about 60 s, and 7 GB of memory |

- Ask before you edit. Every edit makes the next question load the changed project again.
- Ask about several symbols in one call. They share one load and one state of the files.
- Let one question start the service. After that, others may run at the same time. It answers
  them one by one, so do not run `--value-flow` or `--call-paths` beside others.
- Always write the configuration the same way. The service belongs to its absolute path as
  written: `tsconfig.json` and `./tsconfig.json` share one, and `src/../tsconfig.json`, or a path
  through a symbolic link, starts another.
- `--direct` loads the whole project in the command itself, every time. Use it to find out
  whether the service is at fault, or where no service can run.
- A command that an answer prints has no `--direct`. When you work with `--direct`, add it to
  that command.

The service notices changed, new and missing files by itself. It ends after 10 minutes without a
question.

## Find the cause

```sh
tsparse --doctor --project tsconfig.json
tsparse --doctor --project tsconfig.json --load
```

The first checks the installation, the runtime directory, the configuration and the service, and
loads nothing. The second also loads the project, and says at which stage that fails and
whether answers are partial or impossible. A finding exits 1 and names the file or the setting.

## Failures in the code of the project

| Message | What to do |
| --- | --- |
| `cannot resolve "x"` | Generate the file, repair the import, or install the package. Until then `--references`, `--constructs` and `--call-paths` answer in part, and every other question answers where it does not need the module. Only `--value-flow` and edits with `--project` refuse. |
| `Cannot find type definition file` | A package that `types` or a `/// <reference types>` names is not installed. Install the dependencies of the project. Every question fails until then. |
| a syntax error with a position | Repair it. It fails every question to the project, whichever file it is in. |
| `A 'namespace' declaration should not be declared using the 'module' keyword` | TypeScript 7 rejects `module X {}`. Write `namespace X {}`. |
| `Option '…' was removed in TypeScript 7`, or another error in the configuration | The message names the setting. Correct it. If the project must keep it, use reads without `--project`. |
| `unsupported JavaScript` | See below. |
| `a duplicate copy of package` | The program reads another copy of that package. Name the file in the message. |
| `not a regular file` | A source or a configuration is a pipe, a device or a socket. Put a file there. |

If you cannot repair the cause, go on without the project. `rg -nw NAME src | tsparse --show -`
shows the code around each mention, and `--show` and `--outline` read any file. That is a text
search. It does not tell two things with one name apart, or follow a rename, so say so in your
answer.

A project with TypeScript 5 installed is read by the rules of TypeScript 5.6, and its answers
follow TypeScript 7. `tsparse --doctor --project tsconfig.json` shows this on its
`compatibility` line. Under those rules an option that only TypeScript 7 knows, such as
`libReplacement`, is an error.

`tsparse --check FILE` says whether one file parses. It reads no configuration and checks no
types.

### JavaScript

With `allowJs`, a project reads JavaScript that is written as ES modules, or with one top-level
`module.exports = name;`. Of JSDoc it reads only `@type` on a variable. `require`, `exports.x`,
a member that is added by assignment, and other JSDoc types, stop the load at the place that
uses them, also in a file that you did not ask about. If the project does not need the file, exclude it in a
configuration. Else use `rg` and reads without `--project`. JavaScript can be
edited with `--apply-patch`, as text.

## Limits

A question that needs more than 120 seconds or 8,192 MiB fails with exit 1, and its service ends.
The message names the variable to raise. A running service keeps the limits it started with, so
stop it first:

```sh
tsparse --references-stop --project tsconfig.json
TSPARSE_QUERY_TIMEOUT_MS=240000 tsparse --references --project tsconfig.json src/store.ts:createStore
```

`transport.timeout` after a long question by somebody else means that yours waited behind it. Ask
again when that is done.

## The service cannot start or be reached

These messages begin with `transport.` and exit 2. TSParse does not go on without the service by
itself. The message ends with what to do. Two things to know in a sandbox:

- The service keeps its socket in `TSPARSE_SERVICE_DIR` when set, else in `tsparse-UID` under
  `TMPDIR`, else under `/tmp`. The directory must be yours, with mode 700, and its path short, at
  most about 100 bytes with the socket. When `/tmp` cannot be written, set
  `TSPARSE_SERVICE_DIR` to a directory that can.
- A shell with another `TMPDIR` has another service, and does not see or stop this one. Set the
  same `TSPARSE_SERVICE_DIR` in both to share one.

If `tsparse --doctor --project tsconfig.json` finds nothing after such a failure, ask once
without the service, with `--references --direct`. If that works, the service is at fault. Run
`tsparse --references-serve --project tsconfig.json` in the foreground to see why it ends.
`tsparse --references-status --project tsconfig.json` says whether one is running.

## When TSParse itself is wrong

An answer that does not match the files, a message that points the wrong way, or a printed
command that fails is a defect. Say so in your final response, with the command, its output and
what you expected.
