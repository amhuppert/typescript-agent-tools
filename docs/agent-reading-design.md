# Agent reading: technical design

Status: step 1 in progress since 2026-12-24, for ticket
`typescript-agent-tools#2`. Steps 2 and 3 have not started. Parts the user has
approved are marked *approved* below. This document reviews the ticket's nine
proposals against the raw transcripts and decides an interface for each.
[Step 1 in detail](#step-1-in-detail) is the contract for the work in progress and
prevails where an earlier section is less exact. The document extends [the CLI design](agent-cli-design.md) and keeps that document's contracts
except where a section below says otherwise.

## Summary

The ticket's friction is real, but its ranking and some of its remedies change
once the transcripts are read past each call.

1. **Reach comes first.** The skill the agents loaded predates `--show-batch`,
   and most of them saw only part of it. A new flag shipped the same way would
   also go unused.
2. **One selector grammar** replaces the batch helpers agents wrote:
   `FILE:NAME,NAME`, `FILE:LINE`, or a bare `FILE` for its outline.
3. **A failed read shows what its retry would have shown**, when that is short.
   Ambiguous names and position misses are together twice as common as the
   name misses the ticket lists, and the ticket treats neither as friction.
4. **Printing the source of everything a declaration uses is not worth it.**
   Agents later read 8 to 9% of it. List the selectors instead.
5. **`knip` keeps finding dead code.** TSParse answers who uses it and removes
   it safely.
6. **Fit `rg` and `jq` instead of imitating them.** Rows that survive a pipe, and
   operands that accept a search hit, give agents both tools with nothing new to
   learn.

## Evidence

Source: the ticket's `calls.jsonl`, and every shell call with its full output
from the same 141 transcripts (12,680 calls). Two of the seven Claude
transcripts are copies that share 2,572 calls, so Claude counts here are
deduplicated. "Replayed" figures resolve recorded reads against Command Center
at `5930d4215`, the revision agents compared with most often.

| Finding | Figure |
| --- | --- |
| GPT transcripts whose instructions named `--show-batch` | 0 of 134 |
| Reads of the skill that the agent's harness cut short | 99 of 117 |
| Skill size at that release, and in this repository now | 34.8 KB, 106 KB |
| `SHARED_AGENTS_BLOCK.md` at that release, and now | 8 KB, 52 KB |
| Selections found | 10,063 |
| Ambiguous names, name misses, position misses | 143, 124, 118 |
| GPT calls with a failed selection or `--depth 0` refusal | 340 of 4,228 |
| Ambiguous calls retried with a position within three calls | 110 of 122 |
| Source of all candidates together, for up to four candidates | median 37 lines; at most 100 in 119 of 134 |
| Outline filters that are alternations (`a\|b\|c`) | 80% |
| Outline calls that outline two or more files | 721 of 1,632 |
| Share of output that is absolute path prefix | 1.2% |
| Reads of something an earlier read uses directly (replayed) | 16% same file, 16% imported |
| Used declarations that were read later (replayed) | 8% same file, 9% imported |
| Cross-file reads that first outlined or searched for the declaring file | 54% |
| Claude `sed -n A,Bp FILE.ts` reads, against `--show` | 1,405 against 30 |
| Those `sed` ranges that cover a line already printed by an earlier search | 72% |

The ticket's log is mostly review seats, so the questions about query languages
and pipes use every transcript on this machine: 166,197 shell calls from 2,584
transcripts. Figures about TSParse and editing leave out work on this repository.

| Finding, all transcripts | Figure |
| --- | --- |
| Transcripts that used `sed`, `rg`, `jq` | 2,086, 1,785, 91 |
| `jq` calls that failed, and those that failed on syntax | 17 of 1,013, and 1 |
| `--outline` piped into `grep` or `rg` | 5,886 of about 15,900 |
| Such pipes, rerun, where a display cut hid a matching row | 715 of 1,194 |
| ...where it hid a function, method, class, interface or type | 303 of 1,194 |
| `sed` ranges of a TypeScript file that cover a line a search had just printed | at least 9,350 of 32,922 |
| Length of those ranges, and of the innermost declaration around a hit | median 81 and 17 lines |
| Declarations around the hits of one search | median 4, together 53 lines; at most 100 in 62% |
| Where a hit falls: named declaration, test body, import, elsewhere | 71%, 11%, 10%, 8% |
| Alternatives in search patterns that are a plain word | 61% of 151,782 |
| Searches that spanned lines (`rg -U`) | 2 of 62,598 |
| Scripts that called the TypeScript compiler | about 35 |
| Scripts that edited TypeScript, and those using exact string replacement | 3,304, and 2,915 |
| Those that searched for marker text, for any reason | 1,299 |
| Scripts that stopped on, or reported, text that did not match | 23 of 3,304 |
| Exact-replacement scripts with no check that the text matched | 1,504 of 2,915 |
| Failed `apply_patch` calls on TypeScript, failed Claude `Edit` calls | 74 of 2,772, 0 of 257 |
| `--replace-body` calls that show both body and diff | 57 |
| Body lines sent in those, and the share that was new | median 18, and 53% |
| Lines changed by one edit in a patch or script | median 1; at most 3 in 72% of 22,280 |
| Edits per call | median 3, 90th percentile 10 |
| Innermost function around such an edit | median 49 lines in patches, 45 in scripts |
| Patch calls that create a file | 286 of 2,765 |
| Type-check outputs with errors that include a syntax error | 5 of 274 |
| ...an unresolved name or missing export | 64 of 274 |
| ...only names, exports, unused or duplicate declarations | 34 of 274 |
| Calls between an edit and the next type check | median 13 |
| `tsparse --apply` | 358 |

### Corrections to the ticket

- **"`--show-batch` was never used, probably because it needs a JSON file."**
  Not supported. The skill release dates from 2026-12-12 and the flag from
  2026-12-15. Command Center's `AGENTS.md` first mentioned it on 2026-12-24.
  Operands are still the better form, because 63 transcripts invented one and
  none of them used a JSON file.
- **"In the cases checked, the file neither declared nor imported the name."**
  Incomplete. Of 79 misses without a hint, up to 44 name something declared in
  another file, and 28 closely resemble a name in the same file
  (`reviewDecisionRequestSchema` for `runReviewDecisionRequestSchema`).
- **The suggested remedy can fail.** `--show --project` refuses every name while
  any import in the project is unresolved. An export of Command Center without
  its one gitignored generated file does this.
- **The retrospective describes GPT review seats.** The Claude seats wrote code
  in the same repository and barely used TSParse. They searched with `rg`, then
  read a guessed range with `sed`.

## Reach

Do this with the first release, not last (ticket proposal 9).

- **`SKILL.md` is one page, at most 8 KB.** It holds the selector grammar, the
  read recipe below, what exit 1 means, and when to use `rg`. Editing, value
  flow, types and the service move to `references/*.md`, and the page says what
  task should make an agent open each one.
- **`SHARED_AGENTS_BLOCK.md` is at most 3 KB.** Command Center already keeps a
  hand-shortened copy of about that size, which is why it fell behind.
- **`tsparse --help` lists the read operations first.** Help is generated from
  the registry, so it is the only surface that always matches the binary. The
  skill refers to it instead of repeating flags.
- **A test in `tests/cli_registry.rs` enforces both limits.** The rule in
  `AGENTS.md` that every CLI change must update the skill and the block caused
  the growth. Change it to say what each surface owns: help owns flags, the
  skill owns habits, the block says when to use the tool.
- **Release the skill with the binary.** The seats in this evidence had the
  2026-12-12 revision. The 106 KB version was released on 2026-12-24 at 17:15, so
  agents can now learn of `--show-batch`, but a 40,000-character tool result
  holds only 38% of it. Find what triggers a release before shipping the smaller
  page.
- **Prove the release, not only the files.** After releasing, install the skill
  and binary fresh for both agent packages, open every reference the page links,
  and run each recipe exactly as written. Size tests cannot see a stale skill or a
  mismatched binary, which is how the last release failed.
- **Help states each operation's own meaning of a shared flag.** The registry has
  one summary per flag today, so `--match`, `--depth`, `--limit`, bare files and
  `-` cannot be described where they differ. Add per-operation text and test it.

The recipe the page teaches:

```sh
tsparse --show src/a.ts src/b.ts                 # what each file declares
tsparse --show src/a.ts:parseRow,toRow src/b.ts:createStore.read
tsparse --show src/c.ts:219                      # the declaration around an rg hit
tsparse --references --project tsconfig.json src/a.ts:parseRow --no-tests
```

## Contracts every new output shares

These come from a review against the agentic engineering principles. Each closes a
way for an incomplete answer to look complete.

- **Every handle returns to its own row.** A `selector`, or a command printed for
  a retry, must select exactly the declaration it was printed for. Use
  `FILE:NAME` only when that name is unique in the file, otherwise
  `FILE:LINE:COLUMN`. Two methods `static run()` and `run()` share the name
  `Both.run` today. A parameter property has two positions that find different
  uses, so its row carries the one that finds the member. Tests feed emitted rows
  back into each operation and compare the declaration.
- **A handle from an old revision keeps the revision.** With `--rev`, every
  printed command repeats it and JSON rows carry it. Resolve a moving name such as
  `HEAD~1` once per request. Project queries refuse such a row and say why.
- **Limits apply to what is shown, never to what is searched.** Matching reads the
  complete row before any name or literal is shortened, and a match always shows
  the text that matched. Each output has a default limit, and a cut gives the
  count and the command for the rest. `--all` streams everything.
- **Failures reach the end of a pipe.** With `--jsonl`, rows go to stdout, and each
  file that failed goes to stderr with exit 1. `--json` keeps its single document
  and silent stderr. A consumer that receives no selectors says so and exits 1,
  which differs from a search that found no uses. Recipes with a pipe start with
  `set -o pipefail`.
- **The deciding line sits where cutting spares it.** Reads put failures and
  omissions first. Writes and checks end with the outcome, because agents read
  those with `tail`.

## Selectors

Ticket proposal 1. One owner, `cli::selector`, parses operands for `--show`,
`--references`, `--definition`, `--type` and `--call-paths`, whose present
`NAME` or `FILE:LINE:COLUMN` parser moves into it.

| Operand | Selects |
| --- | --- |
| `FILE:NAME` | the declaration with that exact or dotted name |
| `FILE:LINE:COLUMN` | the exact position, as `--at` does |
| `FILE:LINE` | the declaration or test around that line ([details](#step-1-in-detail)) |
| `FILE:ITEM,ITEM` | several of the above in one file |
| `FILE` | with `--show`, the file's top-level outline |
| `NAME` | with `--project`, that name in any searched file |

- An operand is a file when it contains `/` or ends in a supported extension.
  FILE ends at the first `:` whose remainder is a valid item list, so
  `src/a.ts:{x,y}` also works after shell expansion.
- All 4,461 well-formed names in the log fit this grammar. `--name`, `--at`,
  `--test-path` and `--show-batch` remain for names that do not fit, for tests
  and for programs. Mixing them with selectors is a usage error.
- `FILE:LINE` is the form `rg -n` prints. For the ranges Claude seats read with
  `sed`, the enclosing declaration has a median of 24 lines, against 60 for the
  range they guessed. When a declaration exceeds the line limit, show the window
  around LINE rather than its start.
- Hits do not always fall in a declaration. In a test body, LINE selects the
  enclosing `it` or `test` by title, and in a hook such as `beforeEach` the hook.
  In a leading comment it selects the declaration below. On an import it selects
  that import, also one that binds no name (`import "./x.css"`, `export * from`).
  Other callbacks are skipped for the declaration around them. If several declarations share a line
  that none of them covers, list them.
- A bare `FILE` prints its outline because agents' own helpers did the same when
  given no names. The last line shows how to read one entry.
- Results keep request order and the highest individual exit code. With more
  than one selection the first line gives both counts and names up to five
  failures, so a harness that cuts the middle or end cannot hide that some failed.
- Text paths under the working directory print relative to it. Others stay
  absolute, and JSON is unchanged. This helps reading more than size.

## Failed reads

Ticket proposal 3, extended to ambiguous names and positions. One rule
(*approved*): **a read that fails prints what the retry would have printed, when
that is at most 100 lines, and still exits 1.** Edits keep refusing and never use
this rule.

- **Ambiguous name:** print every candidate's source under its heading. Above
  the limit, list the candidates as now.
- **Position miss:** print the enclosing declaration, labelled as containing the
  position. Above the limit, print the present suggestions.
- **Name miss:** never print a guess. List up to three close names in FILE as
  selectors, then the import hint if there is one, then a project command. The
  command names the nearest `tsconfig.json` above FILE when one exists. That
  search serves only the hint: no project is ever loaded without `--project`.
- **`--show` and `--outline` with `--project`** answer despite unresolved
  imports. Both read syntax only, so a missing module cannot change the answer.
  This narrows the policy in
  [Missing imports](references.md#why-keep-the-missing-request).
- **`--references` with a bare name that matches no lexical symbol** exits 1. If
  the members with that name are all one symbol, search it and say that the answer
  is for that member. If they are several, list each by position. Count symbols,
  not names: the present hint reports one `Both.run` where there are two. If
  nothing has the name, report `not_found`, as `--definition` does.
  A position that holds no name is the same miss: today it reports a complete search
  without occurrences and exits 0.
- **`--references` with lexical matches and same-named members** exits 0 when its
  coverage is complete, and the first line gives the number of members not
  searched. Partial coverage still exits 1. The ticket asks
  for a nonzero exit here too. About 7% of Command Center's top-level names share
  a member's name, and those searches did answer the question asked.
- **`--outline --depth 0`** means top-level only, the same as 1.

## Working with `rg` and `jq`

Replaces ticket proposal 4 (`--match`, `--kind`, `--exported`). `rg` is the tool to
fit: agents use it about 20 times as widely as `jq`, and already pipe outlines
into it. The contract is the one those tools share:
**one self-contained line per result, starting with its location.**

### Output that survives a pipe

*Approved.* Today an outline row has no file, and a nested row does not name its
parent, so a filtered outline loses both. The line announcing a display cut is
filtered out as well, and the search reads as "not declared". For example,
`tsparse --outline src/lib/runs/route-handlers.ts | rg aggregateRead` prints
nothing, though the file declares that function.

```text
34:18 interface export interface PeerMessageServiceDeps  33 lines
45:3 method PeerMessageServiceDeps.readSenderFacts(conversationId: string): Promise<SenderFacts>
```

- The kind is always the second field and the signature stays as written, although
  the two often repeat a word. 283 recorded filters test a kind word, and many
  anchor it right after the position, as in `^[0-9]+:[0-9]+ (function|class`.
  Without the kind, such a filter would silently miss `export function`.

- Rows carry the qualified name in place of indentation, and a line count when
  they span more than one line. The position is always a valid selector.
- Paths follow `rg`: rows start with `FILE:` when several files or a directory is
  given, or with `-H`.
- Import rows name their module, which they omit today. About a third of the
  compiler scripts existed to list who imports what from where. Today a row also
  drops every name after the eighth, even with every limit set to `all`, so a
  search for one of them finds nothing. `--all` prints every name, and `--jsonl`
  prints one row for each.
- `--all` means every depth and no limit. When a cut hides rows, the notice goes
  to stderr, where a filter cannot remove it. This changes
  [the channel policy](navigation.md#exit-codes-and-channels) for that notice.
- `--references` rows follow the same contract.
- `--outline --match 'lease|expir|cancel'` searches every depth and counts every
  match. `--limit` bounds only the rows shown. `|` separates literals, `\|` is a
  literal bar, case is ignored, and the whole row is tested. `--show --match`,
  a case-sensitive single literal today, takes the same rule, so that one flag has
  one meaning. There is no `--kind` or `--exported`: `rg` filters those from the
  row.

A prototype that also repeated each name was 11 to 41% larger than today's
outline on four files. The format above should cost less. Measure it.

### Input from a search

*Approved* as part of step 1. `-` reads selectors from stdin, one per line,
wherever a selector is accepted:

```sh
set -o pipefail
rg -n 'claimOne|releaseClaim' src/lib/peer-messages | tsparse --show -
rg -l 'z\.lazy\(' src | tsparse --outline -
tsc --noEmit --pretty false | tsparse --show -
```

- A line counts from its start: `FILE:LINE:`, `FILE:LINE:COLUMN:`,
  `FILE(LINE,COLUMN):` as `tsc` prints, or a whole line that is `FILE:NAME`,
  `FILE:LINE:COLUMN` or `FILE`. A pasted `rg` line works as an operand too.
- **Columns differ by tool.** `rg --column` counts bytes, and TypeScript counts
  UTF-16 units. When the text after a position is the source line itself, the line
  came from a search, so convert its column. If that text is not on that line, the
  file changed or the tools split lines differently: say so instead of selecting
  something nearby.
- `rg -o` without `-n` prints `FILE:word`, which cannot be told from a name. It is
  read as a name.
- Hits in one declaration are read once. Up to 100 lines of source are printed.
  Above that, print one row per declaration with its hit lines, up to 50 rows and
  a count of the rest.
- `rg` leaves out line numbers when piped, and the file name when it searches one
  file. Such a line is a usage error that says to add `-n` or `-H`. Separators
  and files that are not TypeScript are skipped and counted on stderr.

### Queries

*Approved:* rows piped to real `jq`. `--jsonl` prints the same rows as flat JSON,
one per line, with `file`, `line`, `column`, `end`, `kind`, `name`, `exported`,
`signature`, `module` and `selector`. `name` is for reading and `selector` for
passing on. With a directory operand that makes the project queryable:

```sh
set -o pipefail
tsparse --outline --all --jsonl src |
  jq -r 'select(.kind == "property" and (.name | endswith("Schema.promptCount"))) | .selector' |
  tsparse --show -
```

Step 2 adds `--references --summary -` as a consumer. Each release's recipes use
only what that release contains.

A prototype listed Command Center's 5,789 files (733,582 rows) in 11 seconds with
one process per file, and `jq` answered each query over them in 2 to 3.5 seconds.

- **Not a `jq`-like language.** A lookalike invites real `jq`, and every
  gap becomes a wrong guess. The authors of ast-grep
  [report that](https://ast-grep.github.io/blog/ast-grep-agent.html) for its
  rules: models borrowed syntax from Semgrep, CodeQL and jscodeshift. Syntax is
  also not the hard part. Most of the failed `jq` calls guessed the shape of the data
  wrong, which one flat row, documented in `--help`, addresses.
- **Not an embedded `jq` engine, for now.** It would give the same answers in one
  expression instead of a pipe of several commands, and could reuse these fields
  later. `jaq-core` is an MIT-licensed Rust library that supports custom value
  types and native filters, so `references` could become a filter. That
  is a new vendored dependency. The log does not ask for it, but a log of today's
  tools cannot show demand for a tool agents never had.
- **The syntax tree is already JSON,** but it does not work for this. A 19 KB file
  prints 188 KB, and `kind` is a number, so `select(.kind == "CallExpression")`
  returns nothing without an error.
- **No code patterns** such as `foo($A)`. Agents hardly search that way, and
  ast-grep's output would work as input here.

## Members of inferred types

Ticket proposal 2. Resolve a dotted name by containment first, as now. If that
finds nothing and the head names one type, look the member up on its type. `--type
--expand` already lists it and `--at` on a use already finds its symbol, so this
should need a connection rather than new analysis. Confirm that in the code first.
A union can give several symbols. Report them as groups, and name each
declaration.

A schema built from another schema (`conversationStateSchema.promptCount`) has no
such member on its own type. That is a miss, and it lists the declarations that
do contain the name (`conversationStateFieldsSchema.promptCount`).

This was rare in the log, but it ranks high because its failure reads as "no
uses" and so invites a wrong deletion.

## What a declaration uses

Ticket proposal 7, changed from source to a list. `--show --uses` prints one line
per declaration that the selection uses directly:

```text
uses:
  src/lib/a.ts:toRow function, 12 lines
  src/lib/schemas.ts:runSchema variable, 40 lines (imported)
```

- Names in the same file need no project. Imported names need `--project` to
  resolve, and print their module text without it. A name whose module cannot be
  resolved is listed as unresolved, not left out.
- The median declaration uses two others in its file and one imported. At the 90th
  percentile it uses seven and eight. The list stays short, while over 90% of
  their source would go unread.
- **To follow a Zod schema, ask for its type.** `--type --expand` resolved
  `ConversationState` in about a second but printed 95 KB. Its member table is
  5 KB. Make that table the default for `--expand`, and expand further only with
  `--depth`.

## Old revisions

Ticket proposal 6. Add `--rev REV` to file-only `--show` and `--outline`. It
applies to every operand and headings carry the revision. Agents ran
`git show REV:FILE.ts` 135 times, mostly at a single revision.
Stdin cannot carry several files and would need its language stated, so leave it
out. An unknown revision, a path absent at that revision and a failure to run
`git` are distinct errors.

## Coverage gaps

Ticket proposal 8. Group gaps by cause, not only by reason:

```text
gap: cannot resolve "src/lib/build-info/build-info.generated" (10 imports; first src/cli/transport.ts:9:28)
```

In the reproduced case all ten gap lines had this one cause. `--json` keeps every
location.

An unresolved module still makes coverage partial, whatever names are imported from
it. An earlier version of this design assumed that a named import hides only a
symbol with the imported name. That was dropped after review. Outside route files,
33 of Command Center's 616 re-exported names are renamed, while an unresolved import
appeared in only 10 of 1,059 recorded project queries. The assumption would have
saved little, and its error is a false "no uses", which invites a wrong deletion.

## Unused code

Ticket proposal 5. The evidence is one session of about 28 minutes, which used
`knip` to find candidates and wrote scripts for everything after. Build what the
scripts did, not another finder.

- **No `--unused-exports`** (*approved*). Deciding what is unused needs entry
  points and framework conventions, which `knip` owns and TSParse has no reason to
  learn.
- **`--references SELECTOR… --summary`** prints one line per symbol: its selector,
  its uses in its own file, production, tests, stories and scripts, its imports
  and re-exports counted apart from uses, and its coverage. Zero, "not searched"
  (as tests are under `--no-tests`) and "unknown" (partial coverage) print
  differently. It accepts selectors from `knip`'s report, with a tested example.
  A bare `FILE` means all its exports, which covers a project without `knip`.
  Extend `is_test_path` into one owner of file classes. `--no-tests` then also
  excludes stories.
- **`delete_declaration`** treats the whole batch as the set being removed. It
  drops imports that become unused and refuses while a use remains outside the
  set. The refusal lists each use as an entry ready to add, including the test
  statement that contains it. It never extends the set itself: the script that
  did so deleted tests of live code.
- **Applying a deletion or repointing checks the uses again.** `--apply` compares
  only the edited files today, so a caller added elsewhere after the plan was
  saved would be broken by a write that reports success. Search again before
  writing, and refuse with the command that prepares a new plan.
- **`remove_reexport`** points importers at the original module, then deletes the
  specifier.
- **`move_declaration`** carries the imports its source needs and can use the same
  step to repoint importers. Today it leaves a forwarding re-export, which is
  what the previous operation exists to remove. A dependency on an unexported
  local stays a refusal that names it.

## Text edits inside a declaration

*Approved.* Add `replace_text` to `--edit-batch`: a selector, `old` and `new`,
where `old` must occur exactly once inside the selected declaration. Preview,
plan and apply are unchanged.

The gap it fills is in TSParse, not in agents' own edit tools, which rarely fail.
Today the smallest change to an existing body resends that whole body. Agents use
body replacement for short functions they largely rewrite (median 18 lines, half
of them new) and other tools for a one-line change in a longer one. The log shows
that pattern, not their reasons. Edits outside TSParse also cover imports (14% of
the patch edits that could be placed), tests (18%) and new files, and carry
several changes per call.

Those edits are the subject of the next section. `replace_text` is for a batch
that also edits members or imports or deletes declarations. A rename or a move
still takes a batch of its own, as now.

- It is for a small change that belongs with structural edits. The skill should
  not present it as a replacement for an agent's own edit tool.
- `old` matches exactly. The tolerance for trailing whitespace belongs to patches.
- Zero matches and several matches are distinct refusals. Several matches list
  their positions.
- An edit that overlaps another in the batch is refused, as now.
- Also accept `--edit-batch -` (proposed), so that `jq` or a script can produce
  the batch. A batch from stdin cannot also read a fragment from stdin. A
  `jq`-style update (`|=`) would put source code inside shell
  quotes, so leave it out.

## Ordinary edits as patches

*Approved for step 3, first.* The aim is to handle most edits agents now make with
`apply_patch`, `Edit` and scripts, not all of them. Read the patch format Codex
agents already write, and use its `@@` line, which exists to name a function, as a
selector:

```sh
tsparse --apply-patch - --project tsconfig.json <<'EOF'
*** Begin Patch
*** Update File: src/lib/peer-messages/service.ts
@@ createPeerMessageService.withdrawPeerMessage
-    const message = await deps.messages.get(id);
+    const message = await readMessage(id);
*** End Patch
EOF
```

```text
src/lib/peer-messages/service.ts:533 createPeerMessageService.withdrawPeerMessage +1 -1
src/lib/peer-messages/service.ts:533:27 cannot find `readMessage`
applied: 1 change in 1 file; syntax ok; 1 new name problem
```

- **The outcome is the last line,** and it is one of `applied`, `unchanged`,
  `rolled_back` or `recovery_required`, with the count of files not checked. With
  the problem last, an agent reading `tail -1` would take a completed write for a
  refusal and apply the patch again. A write with name problems exits 0.

- **Same format, whole.** Update, Add, Delete and Move, several files, context
  lines, bare `@@`, and a source line after `@@`. A partial copy would be the
  lookalike this document rejects for `jq`. The only addition is that `@@` also
  takes a selector as `--show` does: a name, a line or a test title. When the text
  is both a source line and a selector for a different place, refuse it.
- **One step.** It checks everything before writing anything. If a write then
  fails it restores the files already written, as `--apply` does, and reports
  `recovery_required` if one could not be restored. `--plan PLAN` saves the change
  instead of writing it.
- **Ambiguity is refused.** The refusal lists each place with what to put after
  `@@`: the name when it is unique, otherwise the line. Several matches in one
  declaration ask for more context lines. The matching function in Codex takes the
  first match.
- **A miss shows the current source** of the closest place, up to 100 lines. All
  failing changes are reported together.
- **Matching** is exact, then ignores trailing whitespace. Whether to also ignore
  indentation, as Codex does, should follow from replaying recorded patches.
- **A new syntax error is refused.** A file that already failed to parse can still
  be patched, since that may be the repair, but not under a name, because its
  declarations cannot be located.
- **A change under a name cannot affect anything outside that declaration.** The
  existing comparison checks this.
- **Name problems are reported, not refused,** and only with `--project`.
- **Other text files** in the same patch are matched as text and reported as not
  checked, so that a patch is not split. JavaScript is included. This relaxes the
  present rule that JavaScript is never edited.

| Recorded edits | What the format covers |
| --- | --- |
| 2,829 Codex patches that touch TypeScript | all operations used: 294 add files, 21 delete, 5 move; 66 include other file types |
| 3,304 scripts | 2,915 use exact replacement, which a patch can express; computed edits stay scripts |
| Claude's `Edit` | one replacement, which a patch can express |

Scoping matters less often than it seems. With its context lines, a patch change
matched more than one place in 45 of 2,095 cases. With the changed lines alone,
107 of 1,768. All 10,303 recorded changes used a bare `@@`, so agents will learn
the name form from the refusal, not by habit.

Test it with real files: add, delete, move, mixed file types, a failed write and a
failed restore, each checked by reading the files back.

New work is the patch reader, text matching, and creating and deleting files in
plans with rollback, which the editing design currently excludes. Selection,
composition, syntax checks and guarded writes exist.

The risk is adoption: agents' own tools work and are built in. After release,
measure the share of TypeScript edits made this way before extending it.

## Checking names after an edit

*Approved for step 2.* `tsparse --check --project tsconfig.json [FILE...]` reports
names that do not resolve, imports the module does not export, and imports nothing
uses. Edits with `--project` report the same for the proposed text.

- **What it checks.** With no FILE, the files git reports as changed or untracked,
  and the files that import from them. The answer depends only on what is on disk,
  so a fresh process and a warm service agree. Outside a git checkout, FILE is
  required.
- **What counts as introduced.** After an outside edit nothing records the earlier
  state, so it reports every name problem in those files. Committed code that
  passes its type check has none, so in practice these are new. An edit through
  TSParse has both versions and reports only the difference.
- **What it says at the end.** Files checked, problems found, and names it could
  not judge because a module is missing. Exit 1 when it found a problem, and also
  when it could not judge one.

- Structural validation alone catches little: 5 of 274 failing type checks had a
  syntax error. Today a preview that introduces an undefined name exits 0.
- The resolver already knows. On a fixture `--definition` answers ``cannot find
  `missingThing` `` and `` `nope` is not exported``, and finds `parseInt` in the
  bundled library. Moves and renames already load the proposed text in memory.
- Report, do not refuse: an agent may add a use before its declaration.
- After one changed file, the service answered in about 5 seconds on Command
  Center. The native type check took about 17 seconds.
- It does not replace a type check. Wrong property names and mismatched types
  need types, and are the most common errors.

## What works and must stay

- Selection was exact and answers were trusted: about 96% of selections
  succeeded, and the ticket found no wrong answer.
- Original line numbers, which agents used to pick later ranges.
- Dotted names, used 736 times.
- Import hints. The agent followed up 42 of 45 hinted misses within six calls.
- Speed: about 5 ms for a file read and 0.1 s for a warm project lookup. Cost
  lies in turns and bytes, not in processes.
- Preview, plan and apply as separate steps for structural edits, and refusing an
  edit rather than guessing.

## Delivery

*Approved.* The first step is released before the second starts. Each step is a
series of small reviewed runs, each planned after the one before it is accepted.

1. **Reading:** selectors, failed reads, rows, `--match` and stdin for `rg`,
   `--jsonl`, relative paths. Ship with the smaller skill and block, and release both.
2. **Project answers:** inferred members, zero-match references, syntax reads
   despite missing imports, grouped gaps, `--summary`, `--uses`, the type member
   table, `--rev`, and the name check. `--definition` prints rows as `--references`
   does, so that `--show -` reads them. From the trial of step 1: `--no-tests` for
   `--outline`, one line for all files without a row in `--outline - --match` instead
   of one for each, and a next step where a type definition file is missing.
3. **Edits:** `--apply-patch` first, with `replace_text`. Then repointing, and
   `remove_reexport`, `delete_declaration` and `move_declaration`, which build on
   repointing. Check tsz for unused-import detection before designing it here.

### Step 1 in detail

Step 1 is built in five parts, in this order. Each keeps the registry, the generated
`docs/cli-reference.md`, `COMMANDS.md` and `docs/navigation.md` true. Only the last
one touches the skill and the shared block, which it rewrites.

**1. Selectors and several selections**

- `--show`, `--references`, `--definition` and `--type` take one or more selector
  operands. `--call-paths` takes them for its entry points and for `--to`.
- FILE must end in an extension that navigation reads. An operand with `/` or such
  an extension is a file; anything else is a `NAME`, which needs `--project`.
- An operand beside `--name`, `--at` or `--test-path` keeps its present meaning, one
  FILE. An operand there that is itself a selector with items is a usage error.
- One selection prints what the equivalent `--name` or `--at` request prints today,
  in text and in JSON. Several print one section each, labelled with the selector as
  given, after the line of counts. Their JSON is one document with `outcome`,
  `found` and `results`, as `--show-batch` has.
- A file is read once per request, and its declarations are listed once. Finding the
  name of a namespace on a line may parse it again. With `--project`, one call is one
  request on one captured state of the project, also with `--direct`. Its lines are
  resolved in that state, by the project's own rules for paths and membership, so
  that one answer never mixes two versions of a file.
- `FILE:LINE` starts from the innermost named declaration, test or hook that covers
  the whole line. A project operation uses that one, because a search hit on a
  property is a question about the property. It selects what the
  declaration's name selects. `--references` refuses a declaration that no reference
  can name, such as a constructor, and one whose name is computed, with exit 1. When
  several declarations share the line, neither is offered.
- `--show FILE:LINE` shows the innermost one that spans more than one line, because
  the caller has usually seen the line already. Of 4,000 recorded search hits, 34%
  fall in a declaration that is only the hit line, and more than half of those sit
  in a larger one (median 21 lines). It then shows at most 100 lines around LINE
  unless `--limit` is given. Without a larger one, it shows the line's own
  declaration.
- The line of counts also names each selection that was cut, and each partial one,
  since both are omissions that a reader may never reach.
- A failure of the whole call is reported once, exactly as for one selection, with
  its own exit code: a project that does not load, a time or memory limit, or a
  service that cannot start. There are no sections then, with the service or with
  `--direct`.
- Text paths under the working directory print relative to it, in every operation.
  The printed commands then run from that directory. A path that the caller typed
  may be repeated as typed. JSON keeps its paths.

**2. Failed reads**

- The 100 lines are the lines that the retries would display, counted together, so
  `--lines`, `--match` and `--compact` apply to each candidate first.
- When source is printed, the whole answer is a result: it goes to stdout or `-o`,
  starts with the line that says why the selection failed, and exits 1. Without
  source it stays a diagnostic on stderr. With `--json`, each candidate gains
  `range` and `source` under the same rule.
- A position miss prints the enclosing declaration. A nearest declaration that does
  not contain the position stays a suggestion.
- Close names, at most three, in this order: the same last segment under another
  parent; the same name ignoring case; TypeScript's spelling suggestion
  (`src/spelling.rs`); then one name containing the other at a word boundary
  (`reviewDecisionRequestSchema` in `runReviewDecisionRequestSchema`). Ties keep
  source order. The suggestion comes before containment because a large file has many
  names that are one word of a longer one: of 670 one-letter mistakes in Command
  Center's names, 668 then list the intended name, and 635 in the other order.
- `--outline --depth 0` equals `--depth 1`.
- `--limit` never decides whether source is printed. It cuts the lines of each printed
  declaration, or bounds the list where none is printed. More than 100 candidates are
  always listed, whatever a filter would leave of them, so that a name of thousands
  is never read. A candidate that a filter leaves no line adds none, and is listed
  beside one that has a line. Where none has, there is no source, so the answer is a
  diagnostic.
- Where `--limit` cuts printed source, the first line says so. The first line of
  `--show-batch` names the results that are cut, as that of several selections does.
- What contains a missed line contains all its tokens. A containing statement is only
  suggested, since its retry is a different question.
- Of several names in one statement (variables, a destructuring, an import or export),
  each contains its own part, and none contains what they share. A name that has a
  statement to itself contains all of it, as it does for a line.
- A close name passes the missed name's `--kind` and `--top-level`. Within a rule, names
  under the asked parent come first. A word is whole, so `read` is close to
  `readRows` and not to `reader`. Overloads are one name. JSON gives its `selector` only
  where that selects it alone.
- Without `--project`, the import hint's command names the nearest `tsconfig.json` as
  the search does, so that it runs as printed. Where one cannot be looked for, the
  line says why and keeps the placeholder.

**3. Rows**

- A row is `[FILE:]LINE:COLUMN KIND SIGNATURE`, with the declared name in the
  signature written as its qualified name. Two spaces and `N lines` follow when it
  spans several lines, and `, N more inside` when the depth hides entries in it.
- An entry without a name, such as a callback, prints its label and `in PARENT`, so
  that the text cannot be mistaken for a selector.
- An import or re-export row ends with `from "MODULE"`, so it carries no count of
  lines. `export *` and imports for side effects are not outline entries, and the
  help says so.
- The position of a row finds in every operation what the row names: the member for a
  parameter property, and the last segment for `namespace A.B`.
- A command that a notice prints shows everything that the notice says is missing,
  and loses nothing that the first answer had.
- There is no line with the file name above the rows, as in `rg`. `-H`
  (`--with-filename`) adds the prefix for one file.
- `--limit` counts rows for each operand, and a directory is one operand. The notice
  of a cut is written to stderr before the rows, and says how many rows matched, how
  many are shown, and the command for all of them.
- `--all` means `--depth all --limit all --literal-limit all`. A narrower flag given
  beside it wins. `--show --all` prints every line.
- A directory lists the TypeScript and JavaScript files that git tracks or would
  track there. Outside a repository, or when git ignores that directory itself, it
  is walked, skipping `node_modules` and names that start with a dot. No files is
  exit 1 with a message. Files are answered in path order, one file's rows at a time,
  so that memory grows with the number of paths and not with source or rows. With
  `--project` the client also holds the text of the directory's files, which the
  service captured.
- The git of the repository that tracks a file lists it. A repository that git or a
  walk meets on the way answers for its own files. What git or the file system cannot
  read inside a directory is named on stderr, with exit 1.
- `--jsonl` rows always have all ten fields, `null` where one does not apply. `file`
  and `selector` use the paths of the text output. `end` is the last line.
  `exported` is true for an `export` modifier and for a name that the file's own
  `export { … }` or `export default` lists. A selector is `FILE:NAME` when that name
  is unique in the file and fits the grammar, otherwise `FILE:LINE:COLUMN`.
- `--outline --json` takes one FILE and no `--match`. The refusal names `--jsonl`.
- `--references` rows lose their indentation and end with the symbol's name, gaps
  come before rows, and the notice of a cut goes to stderr.

**4. Input from a search**

- `-` works for `--show` and `--outline` in this step. Project operations keep
  refusing it until `--summary` exists. `--outline -` uses the file of each line.
- The tool's own rows are input too. A row of `--outline` or of a long `--show -`
  selects its declaration, and an occurrence of `--references` the code around its
  line. The other lines of such an answer are skipped and counted. Each is known by
  its whole form, since the name of a file may begin as one does.
- A line's text matches when it occurs in the source line, ignoring leading
  whitespace, because `cut` and `rg -o` shorten it. The `tsc` forms carry a message
  instead of source and are recognized by `error TS`.
- `FILE:TEXT` without a line number is the usage error that says to add `-n`.
  `LINE:TEXT` without a file is the one that says to add `-H`. Any other line that
  names nothing is skipped and counted on stderr. Input that selects nothing exits 1
  and says so.
- The flags `-n` and `-H` are named only when more lines lack a number or a file than
  name a place, so one odd line among good ones is skipped as any other is. Output of
  `rg --heading` gets `--no-heading`.
- `--all` prints the source however long it is.
- The answer to `--show -` has the form of several selections also for one, since the
  caller cannot foresee how many a search finds. A declaration inside another is not
  printed again, unless a limit cuts the outer one of source over 100 lines.
- More than 100 selections are listed as rows too, though their source may be short.
  The 100 lines and the 100 selections are counted after the filters, and without
  each declaration inside another. `--limit` plays no part in the choice between
  source and rows, so that a command which lifts it shows more of the same answer.
- A pasted line is an operand of `--show` alone until columns are converted.
- The heading of a shown declaration has its qualified name where it is inside another,
  or, where no `FILE:NAME` selects it, the nearest name around it that one does.
  In a trial on a large project, two agents asked for the line of a hit, got a small
  property, and could not tell which function to ask for next.

**5. Reach** as [described above](#reach), with the plugin version raised.

After step 1 has been in use, measure again and compare. `tsparse_usage.py` alone
cannot do it: it skips calls without `tsparse`, misses position errors, and reads
`--match 'a|b'` as a pipe. Keep the extraction scripts used here with the ticket,
and record the installed version and which skill each transcript loaded.

| Measure | Now |
| --- | --- |
| Skill reads cut short | 85% |
| GPT calls with a failed selection or refusal | 8% |
| Outlines piped into another command | 57% |
| Transcripts that write their own batch helper | 63 of 141 |
| Claude `sed` range reads per `--show` | 47 |

If Claude agents still prefer `sed` after `FILE:LINE` ships, read those
transcripts before deciding why.

## Limits of this evidence

- Nearly all of it is GPT review seats comparing a port with its original. It
  says little about writing or editing code.
- "Followed up" and "chased" are matched on names and files, so they show
  sequence, not intent.
- Replayed figures use one revision, and some transcripts read others.
- Search hits were mapped onto one later revision, so some of the 8% "elsewhere"
  are lines that moved. Stored output was cut at 7,500 characters, so the `sed`
  count is a lower bound.
- Edits were placed by finding their text in one later revision, which worked for
  5,352 of 22,280.
- "Declared in another file" matches the text of a declaration anywhere in that
  file, so 44 is an upper bound.
