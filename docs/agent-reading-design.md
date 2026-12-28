# Agent reading: technical design

Status, for ticket `typescript-agent-tools#2`: step 1 was released on 2026-12-25
and step 2 on 2026-12-27. Step 3 is built and waits for its release. Parts the user has
approved are marked *approved* below. This document reviews the ticket's nine
proposals against the raw transcripts and decides an interface for each.
[Step 1](#step-1-in-detail), [Step 2](#step-2-in-detail) and
[Step 3 in detail](#step-3-in-detail) are the contracts of those steps and prevail
where an earlier section is less exact. The document extends
[the CLI design](agent-cli-design.md) and keeps that document's contracts except
where a section below says otherwise.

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
per declaration that the selection uses directly, a row of `--outline`:

```text
uses:
src/lib/a.ts:30:10 function function toRow(cells: string[]): Row  12 lines
src/lib/schemas.ts:8:14 variable export const runSchema = z.object({ … })  40 lines
```

- Names in the same file need no project. Imported names need `--project` to
  resolve, and are the row of their import without it. A name whose module cannot be
  resolved is listed as unresolved, not left out.
- The median declaration uses two others in its file and one imported. At the 90th
  percentile it uses seven and eight. The list stays short, while over 90% of
  their source would go unread.
- **To follow a Zod schema, ask for its type.** `--type --expand` resolved
  `ConversationState` in about a second but printed 95 KB. Its member table is
  5 KB. Make that table the default for `--expand`, and expand further only with
  `--depth`.

## Old revisions

Ticket proposal 6, implemented as [navigation](navigation.md#old-revisions) describes.
Agents ran `git show REV:FILE.ts` 135 times, mostly at a single revision, so `--rev REV`
gives file-only `--show` and `--outline` the reading that they have on disk, for every
operand of a call. A source on stdin is left out: it cannot carry several files and would
need its language stated.

## Coverage gaps

Ticket proposal 8. Group gaps by cause, not only by reason:

```text
gap: cannot resolve "src/lib/build-info/build-info.generated" (10 imports: src/cli/transport.ts:9:28, src/cli/version.ts:3:28, src/lib/about.ts:5:28, …)
```

In the reproduced case all ten gap lines had this one cause. `--json` keeps every
location. [Step 2](#step-2-in-detail) settles the form.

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
- **Matching** is exact, then ignores trailing whitespace. It does not ignore
  indentation, as Codex does: 5 of 991 replayed changes would need it.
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

*Approved.* Each step is released before the next one starts. A step is built in
parts, each planned after the one before it is accepted. Reviews and full test runs come
at its milestones, which are named when the step is planned
([scope and effort](../AGENTS.md#scope-and-effort)).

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

### Step 2 in detail

Step 2 is built in seven parts, in this order. Each keeps the registry, the generated
`docs/cli-reference.md`, `COMMANDS.md`, `docs/navigation.md` and `docs/references.md`
true. Only the last one touches the skill and the shared block. The
[contracts every output shares](#contracts-every-new-output-shares) hold for each.

"The project" below is Command Center at the revision of the transcripts, with its
dependencies installed: about 5,800 TypeScript files, TypeScript 5.9.3, `lib` `esnext`. Its
type check is clean apart from one property error.

**1. Member searches that answer**

Measured before the design was settled, on 13 members of one Zod schema:

- 5 of 13 `--references` searches ended with exit 2 and an internal message, `required
  declaration has no native symbol` or `canonical semantic declaration association is
  not retained`. One candidate that the search cannot place must not end it. Find what
  TypeScript answers for such a declaration and answer that. Where this tool does not
  support the form, the candidate is a gap of a partial answer.
- The project's `lib.esnext.d.ts` refers to `es2024`, a name that TypeScript 5.6.3's
  table does not have. The reference was dropped in silence, and with it every library
  from ES2021 to ES2024. A library reference in a file of the installed compiler's own
  `lib` directory names a file of that directory. It is followed also where 5.6.3's
  table lacks the name, and fails as any missing library does if the file is absent.
  The `lib` and `target` options keep their present values and refusal.
- With that one change in a scratch build, a search for `source` that printed 2,874
  lines for 21 occurrences printed 923, and the whole project had no unresolved name.
  Before it, there were ten, all of them false.

**2. Misses and gaps**

- `--references NAME` that matches no declaration, import or export, and
  `--references` at a position that holds no name, exit 1 with outcome `not_found`.
  - If the members with that name are one symbol, the answer is that member's, and the
    first line says so. If they are several symbols, the outcome is `ambiguous`, and each
    is listed by a position that selects it. A symbol is what TypeScript calls one, so
    `static run()` and `run()` are two, and overloads are one. Only the list is cut at
    the limit of candidates, and the count is exact: the binder holds the symbol of every
    declaration, so no type is asked for. In the project, `id` has 9,563 members, and its
    search takes as long as before.
  - If nothing declares the name but a searched file spells it, as with a member of a
    library type, the miss gives the number of places and the command that searches the
    symbol at the first that has one, of at most 50 tried. When there are more and none
    of the 50 has one, it says so. A miss never reads as "no uses".
  - `FILE:NAME` that misses in FILE, where another file declares the name, gives the
    command without FILE.
- With lexical matches and members of the same name, the first line gives the number of
  members not searched. The exit code is 0 when coverage is complete. Shorthand
  properties are among them. No command searches one, because its name is a use of the
  value, so the text gives its place and says that a position on a use searches it.
- Gaps with one cause are one line in text, in every operation that prints gaps. A
  missing module is one cause however its importers spell it, and is named by the path
  that could not be found, or as `package "NAME"`. Any other gaps are one cause when their reason and
  message are the same. A line gives the number of its places and names the first three,
  because a gap is a place that spells the name and could not be judged, and an agent
  checks a few of them by hand:

  ```text
  gap: cannot resolve "src/lib/build-info/build-info.generated" (14 imports: scripts/bind-editor-fixtures.ts:27:28, scripts/build-agentd.test.ts:19:28, scripts/build-agentd.ts:5:28, …)
  gap: jsx_typing_required: JSX result types require deferred JSX typing (122 places: src/a.tsx:3:5, src/b.tsx:9:1, src/c.tsx:4:2, …)
  gap: error_type: MESSAGE (src/a.ts:3:5)
  ```

  Missing modules come first, and then the lines with the most places. A cause is not
  repeated below a gap that says the same. At most 10 lines are shown, one notice on
  stderr gives the command that shows the lines and places left out, and `--limit` sets
  both numbers: `--limit all` prints every line and every place. JSON keeps every gap.
- A row of `--definition` is `FILE:LINE:COLUMN declaration NAME`, as `--references`
  prints it, so that `--show -` reads it.
- `--show` and `--outline` with `--project` answer despite unresolved imports, exit 0 and
  print no note, because a missing module cannot change what they read.
- `--type` answers there too. A type that needs nothing of the missing module is complete,
  exit 0, without a word about it, since a type is no claim about the whole project. Where
  the type or one member needs it, that part is a located failure that names the module: in
  a table the row keeps its place with the reason and the answer is partial, else the answer
  fails, exit 1. Neither `any` nor `unknown` stands for a missing module, although
  TypeScript has its error type there. A name that may come through a missing `export *`
  needs that module. One that an ambient `declare module` provides lacks nothing.
- `--constructs` asks about the whole project, so a missing module is a gap there, in the
  grouped lines of `--references`, and the answer is partial. `--value-flow` and edits
  still refuse the project.
- `--doctor --load` says what to do where a type definition file is missing: install the
  project's packages if the package that should provide it is absent, change `typeRoots`
  or the entry where an installed one has the file outside the type roots, and otherwise
  correct what names it.
- `--outline - --match` gives one line on stderr for all files without a matching row.
- `--show -` keeps recognizing each line that is about an answer by its whole form,
  in the new forms too, and looks for a row before it. A line whose text is on its line
  is a hit, whatever it looks like. The line below `[SELECTOR] failed` belongs to that
  failure. Any other failure in free words reads as a hit that is out of date, since a
  false one costs little and a hidden hit costs a lot.

**3. Members through a type**

Implemented, as [references](references.md#members-through-a-type) and
[types](types.md#the-members-of-a-type) describe it.

- `--references` and `--type` accept a dotted name whose last segments are found through
  a type. `HEAD.a.b` is the property `b` of the type of the property `a` of the type that
  `HEAD` names. Containment decides first, as now, and for the whole name. Otherwise the
  head is the longest prefix that containment finds, or in `FILE:NAME` a name that FILE
  imports, and gives a type, declared by an interface, a class, an alias or an
  enum, or that of a value. Each remaining segment is a property of it, or an export of a
  module. The type that a name declares comes first, then the exports of a namespace and
  then its value, so for a class the instance side comes before the static side. A miss
  tells of the side that was asked first. An inherited member is found. Null and undefined
  are removed between two segments. Arrays, promises and return types are not entered.
- A name asks for all that it names, and a position for one thing. Where a name is both a
  type and a value, `NAME`, `FILE:NAME` and `ns.NAME` give the groups of both: whoever
  deletes it needs both. The answer by name is that of the declaration's own `FILE:NAME`,
  and the union of the groups at its uses. `--type`, a member below the name and a miss
  keep the type first.
- An export of a module or a namespace is followed as a use of `ns.name` follows it, in the
  binder and with every import and re-export that leads to it. The checker finds only the
  members of types and values. So a default, renamed or starred export has the answer of
  its uses, and an export that may come from a missing module is a failure.
- Where the type of the longest prefix has no such member, the next shorter one is tried,
  down to the first segment, before the name is a miss. A prefix whose type cannot be
  established ends the search as a located failure. The miss tells of the longest one.
- Where a union has no such property, those of its alternatives that have it answer, and
  the first line says how many: `` `Shape.r` in 1 of 2 alternatives ``. The same holds for
  a middle segment. Null and undefined are no alternatives.
- The answer names the member's declarations as for a position on a use of it, with the
  same groups, coverage and exit code, also for an export of a package. Once the symbol
  of the member is known, the search starts where that of a position on a use does, so
  that no kind of member has a rule of its own. The property that a union has is
  TypeScript's, whose declarations are those of each member. `--type` prints the type
  that the member has through the head, at the member's declaration.
- Each declaration of the head gives its member. One member from several is one answer.
  Different ones are ambiguous, each listed by the position that selects it, or by the
  `FILE:NAME` that does where none can: a shorthand property has no such position
  (K8), a position on a name that is a type and a value selects one of the two, and one
  member may have another type through each head. What is printed selects all that its row
  stands for.
- A type with an unsupported part, or one that needs a missing module, is a located
  failure, also when it is that of one declaration of the head among several. It is never
  a missing member. A property that an assignment gives a function is such a part, by
  every name and position that leads to it, and a type made from all members of the
  function, as `Readonly<typeof f>`, fails for each of its names. Its places are no uses
  of another member, and no gaps in the search of one. `any`, `unknown` and `never` have
  no members to find, and the miss says which it is.
- A miss names the head that was found, with the command that lists its members, and up
  to three declarations whose last segment is the name asked for:
  `conversationStateSchema.promptCount` lists
  `conversationStateFieldsSchema.promptCount`. Those in the file of the head come first,
  and then those whose container shares the most words with the one asked for. Their
  count is of members.
- A miss in FILE says that a search without FILE finds nothing either only where that is
  established. Where that search fails, the miss prints it.
- What a miss, an ambiguous answer or a suggestion prints to select something works in
  the operation that prints it. A name that `FILE:NAME` cannot hold is printed as `--name
  NAME FILE`, and what nothing selects has its place alone.
- `--show --project` with such a name stays a miss, since it reads syntax only. It gives
  the `--references` command that asks the type, and does not say that there is such a
  member.
- Where an answer tells of a shorthand property, it gives the search by the name of its
  object, `FILE:api.launch`, once that is known to select it.
- `--type --expand` without `--depth` prints the selection and then one row for each
  property that TypeScript gives the type: `FILE:LINE:COLUMN KIND NAME: TYPE`. Those that
  only a library declares follow the others, each of the two in TypeScript's order, and in
  a union so within each alternative. A list cut at 200 rows otherwise hides what the
  project declares: the props of a component have hundreds of a library's before
  their own. A row needs no other, and there are no `tN` references. KIND is the word of
  `--outline`, with `getter` and `setter` for accessors.
- The position is that of the member's declaration, which `--references --at` and `--show
  -` take. A member without one in the project's files has `-` in its place. That of a
  shorthand property is a use of its value (K8), and stderr has the search by name.
- Call, construct and index signatures are rows. A union has a row for each alternative
  with its members below it, and an enum one for each member. What has no members of its
  own, as a primitive or an array, is its first line.
- A member whose type cannot be established keeps its row, with the reason in place of the
  type, and the answer is partial. So is one where a base class, or a part of an
  intersection or a union, cannot be established: the first row says that members may be
  missing.
- A row whose member is no longer at its position fails in `--show -`, and never selects
  another declaration.
- At most 200 rows are printed, and TYPE ends with `…` after 200 characters. stderr says
  what was cut, with the command that prints it, and what no command prints: a type without
  a name that contains itself.
- `--depth N` prints the graph as before. It starts from the type that plain `--type` of the
  same name gives, so that a member of `Builder` whose type is `this` has `Builder` there.
  JSON has only the graph, by default of depth 1, with the position of each member.

**4. Who uses these**

- One owner decides a file's class from its path, for every operation: `tests` as
  `--no-tests` decides now; then `stories`, a name that ends in `.stories` or `.story`
  before the extension, or a `.storybook` directory; then `scripts`, a `scripts`
  directory; otherwise `production`.
  `src/file_class.rs` is that owner. The path is relative to the project, or without one
  to the working directory, and one outside it counts by its last segments. A directory
  counts at any depth, and the case is exact. `x.stories.d.ts` is `production`, as
  `x.test.d.ts` was. The classes are a choice of this tool; TypeScript has none.
- `--no-tests` leaves out tests and stories everywhere. `--outline` takes it too, for a
  directory and for the files that `-` names, and says on stderr how many it left out. A
  file that is named itself is an answer in any case. A symbol that a test or a story
  declares is found, and its uses there are left out. The first line says
  `filtered by --no-tests (tests and stories)`, and JSON has `excludeStories` beside
  `excludeTests`.
- `--references --summary` prints one row for each symbol instead of its occurrences:

  ```text
  src/a.ts:9:17 toRow  6 uses: 2 own, 3 production, 1 tests; 2 imports, 1 re-export
  src/a.ts:3:17 parseRow  no uses; 1 import
  src/a.ts:30:17 old  no uses found, partial
  ```

  `own` is the declaring file. An import, a re-export and an `export { … }` are not
  uses. A class without a use is left out of the list, and one that `--no-tests` did not
  search is named as not searched: `no uses; tests, stories not searched`.
- A bare FILE operand means the names that the file exports, its re-exports included.
  `export *` has no row, and a notice counts them.
- `-` is accepted by `--references`, with and without `--summary`, for selectors and for
  the lines that `--show -` reads. A symbol that several lines name has one row.
  Without `--summary`:
  - One reader serves `--show -`, `--outline -` and `--references -`. It also reads the
    frames of a stack trace now, but for those in `node_modules`.
  - A line with a column on a name selects the name, a row what it is printed for, and any
    other line what `FILE:LINE` does. A line that imports several names lists them.
  - An answer has the label of the first line that names its symbol and the number of the
    others, `[src/a.ts:9 and 3 more] found`; JSON lists those in `others`. For a line with a
    column the label is the position that was searched, so it selects the same symbol.
  - Which symbols a selection stands for has one owner, which the search, the list and the
    counts ask. The symbols are merged one by one, in the order of first mention: a name
    of a type and a value after a position on the value has a row for the type alone, and
    is one of the others of the value's.
  - A whole FILE in a list fails with exit 2 without `--summary`.
  - A limit of the process keeps the answers that are finished, for operands too. The
    others are `not searched`, and one notice names the limit and the command that
    searches them. Exit 1. The search that the limit interrupted is one of these, unless
    it was the first: then it needs more than the limit by itself, and fails with it.
  - The searches run in the order of how many places have the name of the member, the
    fewest first, so a limit costs the fewest answers. The answer keeps the order of the
    list.
  - Each search has its own checker, which is dropped at its end, so nothing grows with
    the length of a list. One checker for 39 members took 67 s and 10.3 GB, separate ones
    303 s and 8.0 GB. But what a checker resolved before changes what it finds: four of
    the 39 answers had one use more. (That one lost a use, as this said before, was wrong:
    the use more had pushed it below the display limit.) That order dependence is a fault
    by itself, and until it is found the checkers stay apart.
  - A checker starts when a search first asks for a type, which most lexical searches never
    do. That is the evaluator itself, held behind an owner that starts it (`Lazy`), so no
    search can use one that has not started. It took 65 ms for each selection.
  - Measured in a project of the ticket with `--direct` (load 7 s, 3.1 GB): `--summary` of
    158 selections took 17.5 s when each started a checker, and takes 10.2 s; from a warm
    service it took 9.2 s and takes 2.9 s. The peak is that of the load. Of
    the rows of `--type --expand` for a type of 43 members, 30 of 44 are answered within
    the default 120 s at 5.0 GB, and 41 after the commands that the notices print. The
    last three, `id`, `name` and `status`, need more than 8 GB each.
- The first line counts the symbols, those without a use and the failures. `--jsonl`
  prints one flat object for each row, for `jq`. Exit 0 needs every selection found and
  complete coverage. A symbol without a use is no failure.
- The project is loaded once, and one coverage statement serves all rows that share it.
- A recipe turns `knip`'s JSON report into selectors, and a test runs it.
- Settled for `--summary` ([references.md](references.md#counts) describes the result):
  - Each occurrence of the search is counted once, and the sum is that of the search
    without `--summary`. A declaration of the symbol is not counted. An occurrence that is
    only an import is an import, one of an `export { … }` a re-export, and an object
    literal that gives a member its value a literal, since deleting the member breaks it.
    Everything else is a use. `own` is the declaring file, whatever its class is.
  - There are three kinds of none, in text and in JSON: `no uses`, `no uses found,
    partial`, and `no uses; tests, stories not searched`. A class that was not searched is
    `null` and never 0. `--calls` says `calls`, since no call is not no use. A package's
    files are never searched, so a symbol that one declares has `own file not searched`.
  - A row starts with a position and a name that together select the symbol it counts, in a
    searched file. The first of these that does is taken, each tried by reading it back:
    the export in the file that was asked about, the declaration, an import, a use. Where
    that is not the declaration, the row ends in `re-exports PLACE` or `declared at PLACE`.
    The counts of a re-export are of the whole project.
  - The name is needed because one position can denote two symbols: a shorthand property and
    its value, a parameter property and its parameter. A member has its name through the
    object, class or type. One owner reads a position with a name, for the printer and for
    the reader.
  - A symbol that no searched file names has `-` for its position, as in the member table,
    and the row selects nothing. So has a type or a value that a package declares by one
    name, where no position selects one of them alone, and the row says so.
  - A row says what the first line of the plain search says of members with the same name:
    how many there are, and what searches one.
  - Where two filters leave no file, the row says which one left out the named file, and
    has no count.
  - A failed selection has a row with the reason, or with `--jsonl` a line on stderr. The
    order is that of the selections, and `--limit` counts rows.
  - The first line states the coverage that the most rows have. A row with another says so.
  - `--summary` is an output, so it combines with every way to select and to filter, and
    not with `--json`.
  - A bare FILE in a list without `--summary` still fails with exit 2, and the message
    names `--summary`.
- Uses through a module object, such as `const { run } = await import("./a")`, were in no
  search before: a lexical answer said `complete` without them. The real project of the
  ticket has 560 dynamic imports of its own files, so `no uses` would have been wrong.
  The search asks the checker about such names now, with and without `--summary`. An
  object is followed only where the text says what is read of it, and every other use of it
  is a gap of each export of the module, so that a form nobody thought of is no `no uses`.
  In the real project that made none of 99 complete `no uses` partial, and 21 of 42 rows
  with uses.
- An export has one identity: a position on a use that is read from a module object, and one
  on a property that a mapped, a spread or an instantiated type makes of a member, select
  what the declaration does. A property that an object literal declares, and a variable that
  a pattern does, are symbols of their own at their position.
- `no uses` with complete coverage says that the declaration can go, so the test is a
  deletion: without the declaration the pinned compiler has no new error in the project.
  The language server is no measure of that. It does not find a key of an assignment
  pattern that reads a property of an object literal, a key in quotes of a declared
  pattern, one of `api?.["live"]`, or a named import of a property of `export = api`, and
  each breaks. This tool finds the first three, and the last is a gap. A name in a string,
  as in `Pick`, stays unseen by both, and
  [references.md](references.md#unused-exports-from-knip) says how to look for it.
- `fixtures/symbol-uses.json` holds this: each kind of declaration with every use that the
  pinned language server finds, asked about by name, by each use, alone and in lists, and
  what a deletion of it breaks.

**5. What it uses, and older revisions**

Implemented, as navigation describes [what a declaration
uses](navigation.md#what-a-declaration-uses) and [old revisions](navigation.md#old-revisions).

- `--show --uses` prints the source and then one outline row for each declaration that
  the selection uses directly, in the order of first use. Its own members and what it
  declares inside are left out. An imported name is the row of its import, and with
  `--project` the row of its declaration. A name that does not resolve is listed as
  unresolved. Library names are left out.
  - The heading `uses:` stands once for a selection, after its source, and `uses: nothing
    outside itself` where there is none. The rows are those of `--outline`, so `--show -`
    and `--references -` take them.
  - A use is a name, of a value or a type, whose declaration is at the top level of the file
    or in an enclosing scope. `this.x` is none, because that needs types. Overloads and
    merged declarations are the first of them. What surrounds a nested declaration counts,
    its locals too. A parameter or a type parameter there has no row, so the row is that of
    the declaration whose header has it.
  - With `--project` an import is followed through re-exports. The row stays that of the
    import for a name of a package, for one that names a whole module, and for what no row
    declares.
  - Names that the file does not declare are the last line, `not declared in this file:
    fetch`. With `--project` that line is `unresolved: NAME`, the import of a missing module
    or export ends with `unresolved`, and globals of the project's own files are rows.
  - With `--lines` or `--match` the rows are of what those lines use. A line inside a long
    declaration has the list of all of it. `--uses` is refused for a whole FILE, which
    prints no source, and for `-` with `--project`, since hits are read from their files
    alone.
  - 50 rows are shown for a selection, a cut is on stderr with the command, and `--limit`
    sets the number. The rows do not count as lines of the source. JSON has `uses` with the
    fields of `--outline --jsonl`, and `undeclared`. The exit code is that of the source.
  - A file that the binder refuses fails, and so does a declaration of JavaScript that has,
    or whose names may come from, JSDoc that the binder does not read. No list says less
    than it seems to.
- Names are resolved by the binder that project queries use, not by a second rule. Without
  `--project` it binds the one file as a program without a library, in which every import
  leads nowhere.
- `--rev REV` works for `--show` and `--outline` on files, without `--project`. A
  directory is a usage error that names `git ls-tree`, whose list `-` takes.
- FILE is a path as on disk, relative to the working directory or absolute, and need not
  exist there. The repository is that of the nearest directory around the first file.
- REV is any name of a commit, resolved once for the call and never read as an option.
- Text names a file of that revision as `git grep` does, `COMMIT:FILE:LINE:COLUMN`, with
  the abbreviated commit and FILE from the working directory, so that it cannot be taken
  for the file on disk. So a row of a single file names it too, without `-H`. Every printed
  command repeats `--rev` with that commit. JSON has it whole as `rev`, and a row of
  `--jsonl` has `rev` without the flag too, as `null`.
- `-` with `--rev` takes rows of that commit, by any of its names, or without one. Another
  commit is a refusal. Without the flag, such a row, or `REV:FILE` as an operand, is refused
  with the command that has it. An operation on a project refuses it and says why.
- No git, no repository, an unknown revision, a path absent at it and a path outside the
  repository are different messages, and any other failure of git has its own words. An
  absent path names those near it at the commit, or how to ask git for its old name. A miss
  on disk names none.
- A file is read as `git show` prints it, but for a link, which is followed as on disk. One
  process reads all files of a call.

**6. Checking names after an edit**

- `tsparse --check --project CONFIG [FILE…]` prints one row for each problem:

  ```text
  src/app.ts:12:9 unresolved_name retryPolicy; exported by src/lib/retry.ts:4:14
  src/app.ts:2:10 not_exported checkRun from "./index"
  src/app.ts:4:10 unused_import Job from "./types"
  src/app.ts:5:21 missing_module "./draft"
  ```

  Up to three files that export an unresolved name are named, since the missing import is
  the usual next edit. Where TypeScript suggests a name, the row says `did you mean X`, and
  no other guess is made.
- Checked are the files given, or without any those that git reports as changed or
  untracked, and in both cases the files that import from them, also through re-exports.
  If one was deleted or renamed, every file with an import that does not resolve is
  checked, and after a change of a global declaration every file. Changed files that are not
  in the project are counted, and a FILE that is not is exit 1. Outside a repository a FILE
  is required.
- A checked file that does not parse is reported as `--check` reports it, and no name is
  checked then.
- The last line gives the files checked, the problems and the names not judged because
  their module is missing, and the problems elsewhere in the project that the change
  does not reach.
- Exit 1 for a problem and for a name not judged. An unused import is a problem where the
  project sets `noUnusedLocals`. Otherwise it is printed and does not change the exit
  code.
- A problem is reported exactly where TypeScript 7.0.2 reports one of the codes in the
  table of [Checking names](navigation.md#checking-names) for a name or an import. A
  directive that suppresses the error, `skipLibCheck`, and JavaScript that is not
  checked are respected. The project has 68,843 imports, and none of its names has a row,
  as `tsc` has none of the codes for it. 37 edits that break or leave over names gave the
  same 110 places and codes as `tsc`, which also reported one import for side effects that
  the dialect of the project's own compiler allows.
- The linker finds the problems of all searched files when the project loads, so that a
  request only selects those of its files, and the count elsewhere costs nothing more.
- Places of one file with the same kind, name and module are one row, at the first of
  them, which ends in `; 5 places`. The last line and `--limit` count rows. `--json` and
  `--jsonl` keep every place.
- An edit with `--project` reports the problems of the proposed text that the original
  did not have, before the line `validated: …`, and does not refuse. The exit code stays
  0. A plan stores nothing about them.
  - Compared are the results of this same check, over the files that the edit changes and
    those that import from them, in the captured project and in the proposed text loaded in
    memory. A problem is the same if file, kind, name and module are the same; of three
    where there were two, one is new. A project with a missing import is refused as before.
  - `new name problems: 2` is followed by at most 50 rows with places in the proposed text,
    a cut announced on stderr. Solved problems are not printed, and names that the edit
    puts behind a missing module are one line. `validated: …` says that names were
    checked, or a line before it why they could not be. JSON has `nameProblems`.
  - A move or rename loaded the proposed text already and takes no longer. Every other edit
    with `--project` did not, and now takes a load of the project, about 7 s instead of
    0.1 s on the reference project. An edit of a named file without `--project` is as quick
    as before.

**7. Reach.** The page and the references gain only what changes a habit: the summary
before a deletion, the check after an edit, `--rev` in place of `git show`, and members of
inferred types. The plugin version is raised, and two agents try the build on a large
project before release.

### Step 3 in detail

Step 3 has two milestones, each reviewed once when it is complete, and a last part that
reaches the agents:

- **Patches**, parts 1 and 2: ordinary edits of any text file, in one command.
- **Edits of a project**, parts 3 and 4: move and remove declarations and re-exports, with
  every file that imports them.
- **Reach**, part 5: the pages, a trial and the release. It has no review.

Each part keeps the registry, the generated `docs/cli-reference.md`, `COMMANDS.md` and
`docs/editing.md` true, and corrects `docs/editing-design.md` where it says that files are
not created or deleted. Only part 5 touches the skill and the shared block. The counts below
are of the reference project ([scope and effort](../AGENTS.md#scope-and-effort)).

**1. `--apply-patch`**

`tsparse --apply-patch PATCH`, where PATCH is a file or `-`, applies a patch in the format
of Codex's `apply_patch`. It checks every change, then writes all of them or none.

- **The format** is read as `codex-rs/apply-patch` reads it: Begin, End, Add File, Delete
  File, Update File, Move to, `@@`, `@@ TEXT`, End of File, several files, and white space
  around the file markers. A space before `@@` makes the line context. Lines outside of a
  patch, such as a heredoc's own, are not part of it. A patch that does not parse is refused with the line of the patch and what was expected
  there. Paths are relative to the working directory, or absolute.
- **Where a change goes.** Its context and removed lines are looked for in the original
  file: exact lines, else lines that differ in trailing white space only. Of 991 recorded
  changes whose file version could be found, 986 match exactly, none needs the second rule and
  5 match only without their indentation, so indentation is not ignored.
  - A unique match fixes the place, even for changes listed bottom to top. Order breaks a
    tie only when the changes with unique matches are in source order and the rest fit
    between their neighbours in just one way for that change. Otherwise the match is
    ambiguous. Overlaps are refused with the number of the conflicting change.
  - `@@ TEXT` narrows the search. TEXT is a selector as after `FILE:` in `--show`, a name, a
    line or the title of a test, or a line of the source, without its indentation.
    A line number that selects nothing else selects the one `--test-outline` entry
    starting there, including a suite. A selector or the opening line of a declaration
    confines the change to that declaration, including the comments directly above it.
    The change may not affect anything outside. Each further header looks inside the
    preceding selection. Any other source line
    means the lines after it. Where TEXT is a selector and a source line of
    different places, it is refused.
  - Lines to add without any line to find go to the end of the file with a bare `@@`, as in
    Codex. After `@@ TEXT` they are refused: one line of context says where.
- **Files.** Add refuses a path that exists. Codex overwrites it, which loses a file that the
  agent did not read. Update, Delete and Move need a regular file, and Move a new path. Missing
  directories are created, and removed again if the write fails. Two sections for one file
  are one section. The byte order mark, the line breaks and the state of the final line break stay.
- **What is checked.** A changed or added TypeScript file must parse. One that did not parse
  before may be patched, but not by a name. Every other text file is matched as text and
  counted as not checked, and a name in it is refused. A file that is not UTF-8 is refused.
  Nothing else is: a patch may break the relations that structural edits protect, because it
  is text that the agent wrote.
- **What it prints.** One row for each change, with the first changed place in the new text
  and the innermost declaration around it, which `--show -` reads back, and at the end the
  outcome:

  ```text
  src/lib/peer-messages/service.ts:533:21 createPeerMessageService.withdrawPeerMessage +1 -1
  src/lib/peer-messages/read-message.ts added +12
  docs/messages.md:40:1 +2 -2 not checked
  applied: 3 changes in 3 files; syntax ok; 1 file not checked
  ```

  A deleted file is `FILE deleted -30`, a moved one `FILE moved to NEW +1 -1`. No diff is
  printed, since the agent has just written it. JSON has the changes and the diffs.
- **Refusals** are complete: every change that does not apply is reported in one answer, and
  the last line is `unchanged: 2 of 5 changes do not apply; nothing was written`. Exit 1.
  - *Ambiguous*: give each place a row. Offer a name or line as `@@ TEXT` only if it places
    that change uniquely and accepts it inside the declaration. Try the enclosing declaration
    if needed, then ask for more context.
  - For a change *outside the declaration*, suggest a bare `@@` only if it places the change
    uniquely. On a miss with one match elsewhere, give its line instead of the closest source.
  - For *other misses*, show the source around the closest place, at most 100 numbered lines
    for the whole answer. The closest place matches the most lines in order, ignoring
    indentation for this search alone. Mark differences, including indentation. Say that
    the new text is already there and give its line only when it occurs exactly once in
    the searched range.
  - *Syntax*: the place in the proposed text, with the change that caused it.
- **Outcomes and exit codes** are those of `--apply`: `applied`, `unchanged`, `rolled_back`,
  `recovery_required`, and `no change` where the text is the same.
- **`--plan PLAN`** saves the patch for `--apply` and writes nothing else. Plans record files that
  are created, deleted and moved. `--apply` checks them as it checks the others: a file to
  create must still be absent, one to delete unchanged. The version of the plan format is raised.
- **One owner writes files.** `editing::apply` stages, installs and restores created, deleted and
  moved files as it does replaced ones, with the same injected failures in its tests.

**2. Patches in a project, and text in a batch**

- **`--apply-patch … --project CONFIG`** adds the new name problems before the last line, in the
  rows and with the comparison of [Checking names](#checking-names-after-an-edit), and
  their count in it: `applied: …; syntax ok; 1 new name problem`. The exit code stays 0. A
  created, deleted or moved file counts: an import that led to it is a `missing_module`.
  - Changing the selected configuration or one it extends compares the whole project.
    Count changed TypeScript paths outside both versions of the project on the last line,
    as in `1 changed file not in the project`. Omit `0 new name problems` when no changed
    TypeScript file was in the project.
  - The names before the patch come from the project's service. After the write the
    service is asked again, so the agent's next question finds the project loaded. Where the
    names cannot be checked the last line says so and why, and the patch stays applied.
  - With `--plan` nothing is written, so the proposed text is loaded in memory, as for the other
    edits. `program::disk` learns there which files a proposal creates and deletes: its
    five reads answer as if the proposal were on disk.
  - A project with an import that leads nowhere can be patched, since the patch may be the
    repair. New problems are still those that were not there before.
- **`replace_text`** in `--edit-batch`: `{"operation": "replace_text", "file": "src/a.ts",
  "name": "run", "old": "…", "new": "…"}`, by `name` or `at`. `old` must occur exactly once in the
  text of the declaration that `--show` prints. None and several are different refusals, and
  several list their positions. It obeys the boundary of its declaration as other structural
  edits do, and conflicts with an edit that overlaps it.
- **`--edit-batch -`** reads the batch from stdin. An edit in it with `"from": "-"` is a usage error.

**3. Moving declarations and removing re-exports**

- **Repointing** is one step with one owner. Given an export that will come from another
  module, it changes every importer that the binder finds, tests included:
  - `import { … }`, `import type`, `export { … } from` (360) and `import("…").Name`. A
    statement that also imports other names is split, and one that already imports from the new
    module takes the name in. Local names and `type` stay.
  - `const { name } = await import("…")` (131), where all names of the pattern move, and
    `(await import("…")).name` (224).
  - The new specifier comes from `module_specifiers`, in the style of the one that it replaces:
    relative (9,991) stays relative, and the alias (14,971) stays the alias.
  - An import list that is written anew is on one line up to 80 columns, else it has one name
    on each line, as Prettier has it. A formatter then has nothing to change in ordinary files.
  - Any other importer is a refusal that lists the place: a namespace import or a module
    object whose member is used (29 `import * as`), and a pattern with other names.
  - The proposed project is loaded, and each repointed import must lead to the declaration.
- **`move_declaration`** moves to `to`, which may be a file that does not exist yet.
  - Several moves in one batch from one file to one other are one move. A name selects among
    the declarations at the top level, since no other can move.
  - A new file starts with the directives of the old one, as in TypeScript: 514 files
    start with `"use client"`. An existing file keeps its own.
  - It carries the imports that the moved source needs, imports from the old file what
    is exported there, and drops the imports that the old file no longer needs.
  - A local that is not exported and that only the moved source uses moves along. One that the
    old file also uses stays, gets `export` and is imported, as in TypeScript. Of 30 random
    exports of the reference project 8 need such a local, and for 7 of them it is shared,
    such as `IconProps` in a file of icons. Each is a row: `src/a.ts:12:10 rowKey moves along`,
    `src/a.ts:4:6 IconProps is now exported`.
  - The comments directly above a declaration belong to it (670 `//` comments), here as in a
    patch and in a deletion. The header of a file stays when the first import goes.
  - A path in the moved source, as in `import("./handlers")`, is written anew for the new file.
  - What the compiler does not see is a row: two modules that now import values from each
    other, and an import for side effects (34) that stays in the old file.
  - **Importers are repointed and no re-export stays**, as TypeScript's own "Move to file"
    does it. `"reexport": true` leaves the old module exporting the name and changes
    no importer, so it needs no complete list of them. A refusal to repoint offers it. That
    matters where a module is used as a whole, as `scripts/ocaml-shapes.ts` uses the schemas.
  - A mock names its module in a string (269 calls such as `vi.mock("./a")`), which no compiler
    checks. After the edit, each call of `vi` or `jest` with a path of the old module, whose
    factory has the moved name or that has no factory, is a row: `src/a.test.ts:4:1
    vi.mock("./a") still names the old module`. It is reported and not changed.
- **`remove_reexport`**: `{"operation": "remove_reexport", "file": "src/index.ts", "name":
  "toRow"}`, by the exported name. It repoints the importers of that name at the module that
  declares it, then deletes the specifier, or the statement with its last one. An import that served
  only the re-export goes too. Mocks of the module are rows, as after a move. The row says how
  many importers it changed, also `0 importers`:
  a framework may load the name, as Next.js loads `GET` of a `route.ts`. The name of an
  `export *` (0) is refused.

**4. Deleting declarations, and writes that stay true**

- **`delete_declaration`**: `{"operation": "delete_declaration", "file": "src/a.ts", "name":
  "toRow"}`, by `name` or `at`, with `--project`. A name stands for all declarations of its
  symbol, such as overloads. `at` on a statement, such as a test, deletes that statement.
  - The whole batch is one set, which may hold any other edit. A use is gone when the batch
    deletes or replaces the text it stands in, or removes its re-export.
  - It refuses while a use remains, and lists each declaration or statement that has one. An
    agent then changes those, in the same batch or before, or deletes them too, for which each
    row has the entry. The words must not make the deletion of a caller look like the advice.
  - A printed entry is accepted when it is added. It selects the smallest declaration or
    statement around the use, and an entry inside another one is part of it.
  - Coverage that is not complete is a refusal that prints the gaps that could hide a use.
  - The imports of what is deleted go, in every file, and so do imports that only the
    deleted source used.
  - Afterwards it lists, as rows that `--show -` reads, declarations that the deleted ones used
    and that nothing uses now, exports that lost their last use outside their own file,
    and files that have no declaration left. A `not judged` row locates the gap.
    After a move or deletion the file's row gives `*** Delete File: PATH` for `--apply-patch`.
- **`rename_symbol`** accounts for every use that `--references` finds. A destructured
  `await import()` becomes `{ launch: run }`, and a member of a module object, as in
  `(await import("./a")).run` and `module.run`, takes the new name. A use that it cannot
  rewrite is a refusal that lists the places. Today such a consumer is left behind in silence,
  with the answer `validated`. A `{@link run}` (298) that means the symbol is renamed too.
- **A refusal has a next step.** Where a module is used as a whole (`import * as`, 29), a rename
  and a deletion cannot account for each use. The refusal names the places once and says that
  `--apply-patch --project` makes the change after they have been read.
- **The answers of parts 3 and 4 are bounded.** `cn` is used in 205 files, and its rename printed
  392 KB. The answer has the counts, a row for each changed file with its number of places, at
  most 50, and at most 400 lines of diff in all, first of the files from which and to
  which source moves. `--limit all` prints everything, and `git diff` after `--apply`.
- **`--apply` of a plan that depends on who uses what**, which are the operations of parts 3 and
  4, prepares the recorded request again in the project as it is now. If that gives another
  result, such as a new caller elsewhere, it writes nothing and prints the command that prepares
  a new plan. Other plans apply as before.

**5. Reach.** `SKILL.md` gains one habit at most: a change of several places or files goes
into one patch, checked with `--project`. `references/editing.md` teaches the patch first, then
what only the structural edits can do. Two agents try the build on ordinary edits of the reference
project. The plugin version is raised.

**6. Who writes it, and shorter test rows**

Both were found in the trials and approved after part 5.

- **`--references … --writes`** keeps the places that give the symbol a value, as `--calls` keeps
  its calls. The base is what TypeScript marks as a write for editors
  (`isWriteAccessForReference`), with these rules:
  - *An assignment*: `x.state = v`, `+=`, `??=`, `++`, a target in a destructuring assignment,
    and also `x["state"] = v` (291 in the reference project) and `delete x.state` (112), which
    TypeScript calls reads.
  - *A key that gives a member its value*: in an object literal, also as shorthand or as a method,
    which are the `literals` of `--summary`. A JSX attribute sets a prop, but no search types
    the props of a tag, so it stays the located gap that it is without the filter.
  - *Its own declaration*, where that gives a value: a variable or property with an initializer,
    a parameter, a name that a pattern declares, a function, a class, an enum and its members. A
    type, a member of a type and an ambient declaration give none.
  - Names in imports and exports are left out.
  - One token can write one symbol and read another. In `{ state }` the shorthand writes the
    member and reads the variable, and in `const { state } = x` it is the other way round. The
    symbol that is searched decides.
- What names no member is not found, and the reference page says so: a spread, `Object.assign`,
  and a change inside the value, such as `x.items.push(v)`, which reads `items`.
- Coverage, gaps, exit codes and the other filters stay as they are, and printed commands repeat
  the filter. With `--calls` it is a usage error, since no call is a write.
- With `--summary` a row counts writes in the words of `--calls`: `3 writes: 1 own, 2 production`,
  `no writes`, `no_writes`. Keys count in the class of their file, so `literals`
  is `null`. As with uses, the declaration is not counted.
- **`--test-outline`** prints `LINE:COLUMN call name` and no longer the test path, which more than
  doubled the output: 122 recorded calls list tests, 6 read one by its path, and an agent cut the
  path off with `cut`. JSON keeps `test_path`, and `--show --test-path` stays for a test
  whose lines have moved. Texts that said to copy the path from the rows name the JSON field.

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
