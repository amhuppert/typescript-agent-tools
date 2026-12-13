# T30-10 · Pending arrivals in the live value-flow solver

2026-12-13 · [Flow plan](flow-plan.md)

**Keep FIFO. LIFO loses a real flow and says the answer is complete on
valid TypeScript, even with zero full slots.** In another program it
loses a possible prototype transfer while still reporting partial
coverage. Neither loss buys an equivalent answer for less work. The
experiment changes no shipped code, test, option or assumption.

Neither release met 30 s on any of four warm requests. LIFO saved
about half a percent of direct instructions but took longer in all
four direct pairs. The two warm wins coincided with a change in
host load. Stop here. Any future scheduling proposal needs a separate
owner decision about answer changes, including losses below the cap.

[Token accounting](#token-accounting) · [Limit](#what-256-changes) ·
[Frozen answers](#six-frozen-roots) · [Work](#what-changed-in-the-graph) ·
[Trials](#measuring-the-two-releases) · [Audit](#audit-in-this-worktree)

## What changed

[Study directory](../.cc/temp/t30-10/) in this worktree, abbreviated
below by relative paths. [Patch](../.cc/temp/t30-10/lifo.diff) at
`Solver::propagate`, `src/project/semantic/value_flow/solve.rs:876`

```diff
-            } else if let Some((slot, origin)) = graph.pending.pop_front() {
+            } else if let Some((slot, origin)) = graph.pending.pop_back() {
```

F is the accepted FIFO release. L takes the newest pair first, testing
whether related work still has data in cache. [T30-9](value-flow-t30-9-evidence.md)
reordered recorded probes after the solver made its decisions. Here
the order can change those decisions. The supplied tsz survey
(`../perf-investigation/t30-10-tsz.md`, revision `0b4641a`) suggested
the stack order. Its visited and stopping rules would lose work here.

Both use one constant-time pop per arrival from the same deque.
No sort, extra state, extra pass or queue membership test. Same peak
pending length in the counted solve. The measured difference includes
the resulting work, code generation and memory effects. It cannot
isolate nanoseconds per pop.

`Graph::include` still appends only a successful insertion. Terminal
treatment, marker conversion and `Graph::admits` stay in place.
Outbound links and escapes, conversion registration and lookup work
still precede pending pairs. Each pair ticks cancellation, walks the
outgoing edges present at its start with the same filters and crosses
terminals as before. Public and private changes, refused arrivals,
late edges into unknowns and finishing work keep their priorities.
`Solver::reach` still handles refusals. The in-project fixpoint,
export classification and injection, further propagation, completion,
settling and search stay in order. No solver or service limits changed.

**Test caveat.** Both release and diagnostic builds exclude the
`#[cfg(test)]` hook at `solve.rs:877–886`. If the popped slot is
delayed and a non-delayed slot remains pending, the hook pushes the
pair back with `push_back` and continues before the next tick. With
`pop_back` the same pair would be selected indefinitely, preventing
the non-delayed work from running. The patch cannot be used unchanged
with that test schedule.

## A complete answer that loses its only source

V4d index 48, `--sources` at `app.ts:4:7` in
`../v4d/token-programs/00a959c812539c97`

```ts
function payload() {}
const key = Symbol.match;
class Box {accessor [key] = payload;} const box = new Box();
const result = box[key];
export {};
```

F returns `payload` via initialization, symbol field store, symbol field
load and initialization. L returns nothing. Both exit 0, complete, with
no unknowns. Token 47 loses the sink in the reverse direction. The
pinned TypeScript 7.0.2 native compiler accepted the original project
(exit 0). Node ran its emission with an appended identity check and
printed `true` for `result === payload` (`native/48/`).

The edge creation order in `trace48.log` explains the break. Local IDs
are meaningful **within one dump**. F edge 28 puts the initializer in
slot 44, edge 32 loads from it into the read at 4:16, then the existing
edge 14 carries it to the result. L edges 27–30 already link the read
to empty instance and prototype fields before edge 32 stores into
backing slot 48. There is no edge from 48 to that read. In L, slots 43
and 48 even have the same public instance, key kind, spelling and
location. The incoming store and outgoing loads distinguish their jobs.
Both graphs have 33 edges. F has 35 entries, L 33. No refusals.

This is the [V4p-1 removal](flow-design.md#examined-universe),
[ledger L3/L4](value-flow-property-replay-evidence.md). A lookup
does not rerun when a computed accessor is installed later. The owner
in ruling `36635f3e-5c13-40ab-8fbd-c0cf11c3a355` allowed further
measurement after checking all changes against that existing scope.
This is a regression. The ruling grants no new exclusion or release
approval. I reviewed the 55 non-path changes before starting the
timing pairs or extending to the last four roots. I tried no second
schedule and made no repairs.

## Token accounting

A copy of the archived runner with `VF_LIMIT_ALL=1` made 9,218 V4d
and 744 V4e-1 requests. `token.diff` adds raw stream, invocation and
signal capture. The archived F token records give status and stdout
for each index and direction. The new runs also keep stderr, exact bytes and signal fields.

**9,876 identical, 86 different**, all differences in V4d.
Every exit, selection, outcome and coverage status stayed the same.
The 8 exit-2 records are the same `InvalidPosition` errors on
4367, 4368, 4544 and 4545 in both directions. No signals or
experimental stderr. Of the 86, 31 differ only in the checkout path
of a bundled library declaration. For example, 250 reports
`Symbol.iterator` at `lib.es2015.symbol.d.ts:44:13`. I normalized only
location files in each build's vendored library directory after
checking identical bytes against the tracked copy. Raw records and
diffs remain in `token/` and `diff/token/`. All 55 other differences
repeated on ordinary releases and
matched the respective diagnostic answers. Each had zero full slots
at both stages. No ordering-only changes.

All 35 complete answers with removals, including the 11 with additions,
involve the affected computed accessor, its backing, or an earlier
overapproximation through that accessor. I found no unexplained
potentially in-scope loss from a complete answer in this sample.

| Change from F to L | Complete | Partial |
| --- | ---: | ---: |
| Results removed only | 24 | 3 |
| Results removed and added | 11 | 0 |
| Results added only | 6 | 0 |
| One result witness changed | 2 | 0 |
| Collision unknown moved | 0 | 8 |
| Collision unknown moved and a result disappeared | 0 | 1 |

### Which operations changed

V4d indices below count both directions where both changed. See
[ledger](../.cc/temp/t30-10/ledger.log) for the 55 individual
selectors with removed, added and changed-witness counts for results
and unknowns respectively. `programs`, `affected.log`, `diff/normalized/`,
`related.log` and `controls.log` give source context, paths and companion
queries. These are observations about the affected operations. The
presence of an accessor elsewhere in a file gives no exemption.

| Indices | Requests | Assessment |
| --- | ---: | --- |
| 47–48, 442–444, 862–863, 3085–3086, 3371–3372, 3895–3896, 4588 | 14 | Computed auto-accessor, getter or inherited getter through `super[key]`. Lost payload on the read. The symbol and string cases include actual misses. At 4588 the payload is an object literal. |
| 1114–1115, 3475–3476 | 4 | Computed setter missed. A plain field write can appear instead. Receiver or argument, `this.value` and downstream result losses. Companion reads lose the actual payload. |
| 747–748, 1213–1214, 3188–3189 | 6 | Boolean key widened to arbitrary descriptor. The emitted accessors on `true` do not handle `item`. Removing these setter, getter and auto-accessor flows prunes overapproximation in those executions. |
| 782, 3910 | 2 | Getter on computed 16 followed by data or another getter on the same spelling. The first function loses the sink. Emission yields the second. Its source is also lost at 3910 in a **partial** companion read. |
| 1924 | 1 | Widened computed getter loses the possible `instanceof` hook call. The emitted key is actually `Symbol.iterator` and the operation throws. |
| 710 | 1 | Computed auto-accessor backing changes from unknown to symbol iterator. The lost match read was conservative in this execution. |
| 1658, 3150–3151, 3604 | 4 | Auto-accessor backing labels change from unknown to `item` or `other` on the same owners. Aggregate bracket queries still report unknown key and payload. No evidence of lost initialization. |
| 4357, 4360 | 2 | `computed-members` loses computed accessor receivers and getter return, initial payload at getter and auto reads after reassignment, and the actual `dynamicGetter` flow. The ordinary dynamic data definition adds `other`. Its read keeps the payload. |
| 4584–4585 | 2 | `symbols` loses the actual computed getter result. The separate data definition adds symbol iterator. Data, method, static field, direct symbol auto-accessor and unknown store reads retain the payload. |
| 409, 1035–1036, 2973, 3443, 3473 | 6 | Ordinary data. Exact field added alongside unknown storage at object, instance or replacement receiver. No loss. At 3443 the new public field is separate from the private getter. |
| 243, 245–246, 2894–2895, 2998 | 8 | Different computed definition trips the descriptor collision. Same reason, new location and path. For example, 245 moves from 7:52 to 7:21. The literal getter on line 3 is unaffected. |
| 248 | 1 | Static collision moves from 11:49 to 11:11 and the computed getter candidate `second` disappears. Emission yields `stored3`. |
| 3318 | 1 | Literal bracket data followed by a computed getter. Losing `second` misses the emitted value. Collision still partial. |
| 3049 | 1 | Dynamic `super[k]` loses a real prototype transfer. Details below. |
| 3719, 3721 | 2 | Same public value destination. Witness changes from an unknown-key load to an exact `ordinary` load. |

`Solver::resolve_key` may see one exact value before widening, or see
several immediately. Previously installed transfers remain. For a
backing, `Graph::backing_key` reuses the first slot per owner and
identity, including its original label. A more specific label does
not prove the key is always exact. In 3150 the emitted backing is private
and the returned replacement lacks the public getter on the class
prototype. The direct `replacement.other === payload` probe is false.
For the ordinary data additions the unknown-key destination remains
available. Neither a new exact result nor a shorter answer establishes
a general correction.

At 409, TypeScript accepts the project and Node confirms
`box[Symbol.iterator] === payload`. L names that field explicitly.
The extra destination here agrees with the concrete store. Both retain
the conservative payload path to the separate match read.

`native.log` uses original projects. `extra-native.log` uses separate
ES2022/ESNext emission of individual sampled files. For these additional
probes only 710, 862, 3150 and 4584 compiled cleanly. Several generated
samples have typing errors or duplicate definitions. Node outcomes
on their emitted JavaScript illustrate the particular paths above,
without implying compiler acceptance or proving all possible flows.
See each `check.mjs` for the observation. 1924 catches the thrown
exception. All oracle writes are private.

**An in-scope partial loss.** At 3049 a borrowed method runs
`super[k] = v` on `receiver`, another returns `super[k]`. With the ambient
key supplied as `"__proto__"`, Node reports `base === p` on the emission.
Both graphs store `p` into the receiver's prototype links. F has edge
81 from those links to the read. L has no corresponding edge, only a
load from the other link slot carrying an unknown marker. Compare the
edges into expression 3:73 in `related.log` and
`Solver::proto_getter`'s conditional use of existing links. The dump
cannot reconstruct the exact watch sequence. L loses the return and
`base` sinks and the reverse source at `base`. Both directions stay
partial. The ordinary `got` flow survives, `absent` stays complete and
empty. This is independent of computed-accessor installation.

**Adoption conflicts.** Compare the payload assertions in
`tests/value_flow_symbols.rs` (`symbol_definitions_share_receivers_fields_descriptors_and_backing`
and `mixed_late_keys_receivers_and_unknown_stores_retain_symbol_payloads`),
and `tests/value_flow_computed_members.rs` (computed fields and
descriptors, arbitrary-key auto-accessors and collision candidates).
For instance 48, 710, 3189, 3372 and the companion reads for 782,
2895 and 3910 contradict expectations on corresponding shapes.
There is also a direct fixture conflict. In
`authored_runtime_fixture_payloads_have_no_unexplained_effects`
(`tests/value_flow_symbols.rs:484`), `getter` must have one object
literal and no unknowns. The same fixture queried at 10:7 has one
in F and none in L, both complete (`related/4584-getter/`).
This is a barrier to adoption even within the removal's scope.
`tests/value_flow_object_super.rs:309` describes the 3049 transfer
but checks only partiality and that every result at `base` is an object
literal. An empty list satisfies that predicate. The separate literal
getter, setter, auto-accessor and two computed data controls in
`plain/` all return the payload on both builds. These are public CLI
checks and inspection of assertions. No Rust tests were modified or run.

## What 256 changes

[Assumption 7](flow-design.md#examined-universe) counts distinct
non-markers. First refusal creates one located `too_many_values`,
the existing entries keep flowing and each turned-away function or
object gets escape treatment. Markers always fit. A retained function's
parameter can receive a known argument without the argument path itself
traversing the full callee. A rejected callback still receives the
unknown. A full slot keeps its chosen values during search.

`cases.py` runs 124 public queries per build. The 12 under/at requests
in the copied `fixtures/value-flow/value-limit` agree with their recorded
answers after project path substitution. For the other 112, distinct
arrow sites feed a shared variable `chosen`. One arrow captures the
argument as `caught` and returns `other` instead of `shared`.
Put it first or last. Repeat with an external marker from `outside()`.
A subsequent `got[key]` reads dynamically. The distributed controls
put the special arrow in `chosen` and the other 256 in separate
variables. Compare both directions and an independent `separate`
source. See `queries.json`, `small/`, `small-check.log` and `diff/small/`.

| Distinct functions | F holds | L holds | Turned away |
| --- | --- | --- | --- |
| 255 | 0–254 | 0–254 | None |
| 256 | 0–255 | 0–255 | None |
| 257 into one slot | 0–255 | 1–256 | F refuses 256, L refuses 0 |
| 257 distributed | Only special at chosen | Same | None |

These are source indices, checked against every stored and refused
function site and the query rows. In the one-slot cases arrow *i* is
on line `12 + 2i`, or `13 + 2i` with the marker. In each over-limit
solve exactly one refusal, at `chosen` (11:5). With the external and
overflow markers it holds 258 entries. The independent binding stays
complete with only the object at 9:15 in every variant.

In `257-early-plain` (query 76, `arrival.log`), edges 13 and 1805
in both builds feed `chosen` from singleton expressions on lines 13
and 525. Their sources are functions on lines 12 and 524. The
refusal record changes from the last to the first of those functions.
F links the line 12 return to the call on line 526 (edge 1841).
L links the line 524 return instead (edge 1840).
In F, `caught` names the line 8 object via argument 1 at line 526. L refuses
that function. The only source evidence left at `caught` is the
11:5 overflow via escape and initialization. Exit changes from 0 to 1.
The non-full `got` loses the line 7 object, `looked` loses its nested
`different` object, and both still name the overflow. From `token`,
L loses that parameter and `caught`, adds the line 524 parameter and
reports 256 results instead of 257. From `other`, L keeps the return,
loses the call result and names the overflow. Reversing special
placement reverses which schedule exposes the effect. In these
examples the disappearing path has a located unknown. There is no
general quality ordering of the two retained subsets.

For the two 257 plain files, TypeScript 7.0.2 compiled the same
source bytes under strict ES2022 with standard libraries (instead of
the query fixture's `noLib`). Node ran the emission with ambient
`key` set to `"different"`. The last assignment wins.
`got === other` and `looked === other.different` both returned false
with the special callback first and true with it last
([`observed.log`](../.cc/temp/t30-10/observed.log)). Thus the lost
special return in L's early case was conservative in this execution.
F's late case loses the actual return. Both keep partial coverage at
the call result and dynamic read.

92 answers match byte for byte. 28 changes at 257 concern these
choices. Four more changes are **below or at the limit**, all
witness-only on marked dynamic reads. For example query 23 at 255
uses the graph also dumped for 20. Two external unknowns enter the
read at 524:16. F edge 2601 has no step, then 2606 has one. L edge
1833 has the step before the bare edge 2611. The first witness wins
for a location and reason (`search.rs`), so L adds an `escape` before
initialization (`inspect-small.log`, `diff/small/23.diff`). No result,
reason, location or exit changes below or at the cap.

## Six frozen roots

[Full diffs](../.cc/temp/t30-10/diff/), [paths](../.cc/temp/t30-10/paths.log)
and [comparison](../.cc/temp/t30-10/compare.py). Compare the entire
header, including root, selection and coverage metadata. Match each
row on every field except its path, including owner, role, key kind,
full location and message where present. Compare path multisets
separately and check order. No ambiguous row matches here. Result
rows, witnesses and order all agree. Common unknowns retain their
order. No unknown disappears. The last four answers are byte-identical.

| Root | Both | Exit | Results | F unknowns | L unknowns | Changed unknown witnesses |
| --- | --- | --- | --- | --- | --- | --- |
| module-const | partial | 1 | 36 | 220 external_code, 8 too_many_values | 220 external_code, 9 too_many_values | 4 |
| class-returns | partial | 1 | 37 | 220 external_code, 8 too_many_values | 220 external_code, 9 too_many_values | 4 |
| factory-deps | complete | 0 | 7 | 0 | 0 | 0 |
| predicate-mode | partial | 1 | 0 | 1 external_code | 1 external_code | 0 |
| gateway-returns | complete | 0 | 10 | 0 | 0 | 0 |
| observe-target | complete | 0 | 3 | 0 | 0 | 0 |

The single unknown in `predicate-mode` is still an escape at
`src/lib/notepads/service.ts:389:10`. Both changed requests still
expose all 220 `external_code` paths.
The new `too_many_values` points to the `this` slot of
`resolveProjectPath` in `src/lib/workflow-graph/lane-route-handlers.test.ts:251:5`.
The public module path starts with `field_store` at
`src/lib/git/route-handlers.ts:192:5`. The class path starts at the
next step. Both have `escape` and `unknown_key_load` at
`src/lib/shared/route-resolution.ts:197:29` and then the same pair at
`src/lib/workflow-graph/lane-route-handlers.ts:226:24`
(`deps.loadLaneToolContext`), then escape at the test method.

The four changed witnesses end at

- `src/lib/tickets/route-handlers.test.ts:99:1` and `111:1`
- `src/lib/memory/route-handlers.test.ts:163:5`
- `src/cli/commands/memory.contract.test.ts:244:5`

The middle escape and unknown-key load change from the shared
`deps.resolveProjectPath` at 197:29 to `deps.getSession` at
`src/lib/conversations/route-resolution.ts:73:25`. The endpoint,
reason, message and any initial store stay the same. The witnesses
identify the chosen paths. They do not establish whether an alternative
is still reachable.

### How one more location becomes visible

The after-solve module dump separates the witness from the refusal
that caused it ([lane](../.cc/temp/t30-10/lane.log),
[edges](../.cc/temp/t30-10/links.log)). The relevant object literal
is `src/cli/commands/workflow/lane.contract.test.ts:176:31`, the
dependencies created by `laneRouteHost`. This origin and the following
slots pair uniquely.

1. The shared route resolver's `deps` parameter at 194:3 holds 256
   non-markers and two markers and refuses 33 distinct values on each
   build. Same offers, 31 substitutions. F retains the object and
   L refuses it (refusal indices 2,825,163 and 2,825,164).
2. An unfiltered edge carries the retained set to the receiver
   expression at 197:29. It has no refusals. The separate receiver
   at `lane-route-handlers.ts:578:33` has the same 11 entries on
   both builds, including this object.
3. The test method's `this` takes both receiver inputs. In F those
   11 are already represented in the shared set. In L just this object
   lies outside it. The union matches the actual offers. L refuses
   this one object at index 2,825,166. Each schedule retains the
   corresponding shared set at `this`, including the external and
   overflow markers. F already had an upstream overflow marker,
   but only L has a **local** refusal and located unknown here.

The first identified change along this chain is retention at the shared
parameter. The dumps do not log the full arrival sequence upstream
or prove a unique first event for the four witness choices. No loss
of an unrelated result or false claim of completeness was visible on
the six roots. This is limited to these selections.

## What changed in the graph

Counters are for separate diagnostics on `module-const`. All six L
solves have the same counter vector. `audit.json`
covers construction through the solved snapshot. Store includes
duplicates that reach insertion. Held is the fast duplicate decision
at the limit. Refuse counts attempts, including repeats. Turns processed
equal refusals. Steps in the digest count interned witness records,
whereas ticks count solver work between cancellation checks.

| Quantity | F | L |
| --- | ---: | ---: |
| Nodes before solver initialization | 4,680,888 | 4,680,888 |
| Nodes after solve | 7,843,584 | 7,869,984 |
| Edges | 18,553,812 | 18,804,424 |
| Interned steps | 3,353,358 | 3,365,566 |
| Entries / successful inserts / pending pops | 26,824,175 | 26,501,061 |
| Maximum pending length | 2,359,143 | 2,359,143 |
| Solver ticks | 48,171,670 | 47,535,756 |
| Outgoing edges visited by pending arrivals before filtering | 106,088,478 | 94,459,501 |
| Store | 114,798,308 | 110,381,775 |
| Held | 24,594,881 | 24,965,596 |
| Refuse | 3,599,990 | 3,183,431 |
| Distinct refused pairs | 822,184 | 764,231 |
| Full slots | 7,589 | 6,861 |

Fewer pending walks (−11,628,977 edge visits) coexist with 250,612
more graph edges. The walks exclude immediate replay when adding
links, terminal queues and other solver tables. Saving 11% of this
one count does not save 11% of the solver.

### Retention versus different offers

`census.cpp` joins the two after-solve dumps by exact serialized site,
including key kind, private declaring class, owner, role and both ends
of the span, plus report, internal role, reason and original unknown
message. Bundled files use the digest's library names. Markers match
by reason and marker message independent of the creating site. An origin
can have the same public description as another. The counts below
use multisets of those descriptions and keep only uniquely paired
**slots**. They measure differences visible at that resolution.
They cannot prove equality where descriptions coincide.

| Full in | Paired slots | Different stored values | Different non-marker offers or markers |
| --- | ---: | ---: | ---: |
| Both | 5,059 | 5,048 | 4,820 |
| F only | 807 | 807 | 807 |
| L only | 243 | 243 | 243 |
| Neither | 6,803,548 | 92,847 | 92,847 |

An offer here is held or refused, distinct by local ID within a slot.
Among slots full in both, 228 have equal offered multisets but
different retention. 160,560 removed held occurrences match a
refusal in L and 152,069 new ones match a refusal in F. These are
description matches. Across the dumps 16,882 origin descriptions
identify multiple origins on at least one side. Of the changed
non-full slots, 11,978 have such an ambiguity in their differences.
We could pair 6,809,657 slots. The rest include 1,011,756 F and
1,030,866 L slots in non-unique matches plus 22,171 F and 29,461 L
with no counterpart. This leaves 1,723 F and 1,559 L full slots
outside the table. `slots.tsv` records the changed paired slots and
`unmatched.tsv` the unmatched or ambiguous groups.

### Where propagation diverged

[Links](../.cc/temp/t30-10/links.log) compares insertion order
by endpoint descriptions and the all-values bit. The first differing
edge by that test (zero-based 2,762,315) associates an external
property-read unknown with `.storybook/browser-aliases.ts:32:62`
in F and `src/lib/workflow-graph/execution-events.test.ts:3297:13`
in L. Both allocate ID 4896497 for the unknown. Even the same number
can refer to different code. Refusal 81 is the first different refused
pair. Both are for `module` at `src/lib/logging/logger.ts:528:30`.
F refuses a literal at `src/lib/workflow-graph/plan-repair/agent-runner.ts:40:29`,
L one at `src/lib/state-store/spec-review-repo.ts:19:3`. This is
an order observation. A pair can be refused repeatedly. Neither event
establishes the first cause of a particular public path change.

For a concrete downstream effect, the computed origin at
`scripts/workflow-audit/core.test.ts:19:38` reaches the full
`fields[key]` at `scripts/workflow-audit/core.ts:553:17` in both
solves. F retains it and L refuses it. Each refuses 24 distinct
values, with the same offers but 22 held values exchanged on each
side. The binding `value` at 553:9 has a single incoming unfiltered
edge from that expression. It gets the corresponding 22 changes
without any refusal of its own (slots 78428 and 76511 in `slots.tsv`).
`links.cpp` finds 150 such edge examples with a uniquely matched
lost origin, same offered descriptions, changed retention and a
single unfiltered incoming edge copying the held set. These are
internal transfers. They need not change a selected result.

### Both digest stages

[Components and counts](../.cc/temp/t30-10/verify.log) and
[stage comparison](../.cc/temp/t30-10/stages.log). These are the
overall hashes. Compare both full lines after stripping only elapsed
seconds. Within a schedule, instrumented and ordinary answers and
exits agree on all six roots. For F, compare the archived digest
answers with the accepted release, then repeat both stages on
`module-const` with the scratch F diagnostic. L repeats both
diagnostic lines and all counters on that same input. The other
five use one diagnostic run per schedule. The first two roots also
repeat ordinary answers across both direct and service orders.
No instability, crashes, signals or timeouts observed.

All four components and all counts differ between schedules at each
stage. Only `class-returns` changes during the request after solve,
adding an edge and two entries on both builds. Its edge and value
hashes change while node and search hashes stay fixed. The hashes
test repeatability and indicate graph changes. Inspect the public
diffs to judge their effects.

| Root | Build | After solve | Request end |
| --- | --- | --- | --- |
| module-const | F | aa6a3dedb413c669 | aa6a3dedb413c669 |
| module-const | L | 06cf7519d40db20c | 06cf7519d40db20c |
| class-returns | F | 99ec90d9435df8e8 | 6ea9714440162356 |
| class-returns | L | 2a636fc07cb0efc8 | 886ed62da33dbc7e |
| factory-deps | F | 2f0da80b2fd01b74 | 2f0da80b2fd01b74 |
| factory-deps | L | fa7a3252b52903b2 | fa7a3252b52903b2 |
| predicate-mode | F | 177775a81263dbbb | 177775a81263dbbb |
| predicate-mode | L | 15129fe4e474e3d3 | 15129fe4e474e3d3 |
| gateway-returns | F | aeb0a879fd73191e | aeb0a879fd73191e |
| gateway-returns | L | 810a79f49c79bc40 | 810a79f49c79bc40 |
| observe-target | F | e77368a02f009acf | e77368a02f009acf |
| observe-target | L | c25f33f48b97608c | c25f33f48b97608c |

## Measuring the two releases

[Driver](../.cc/temp/t30-10/driver.py), [raw trials](../.cc/temp/t30-10/runs/),
[calculations](../.cc/temp/t30-10/tables.py). All primary attempts
appear in chronological order within each table. Each pass has
adjacent F and L trials for each root. The next pass reverses the order.
The start is just before launching the process. Last is the monotonic
time through the last nonempty read of stdout, including the launcher
and pipe, in seconds. The receipts also have first byte, EOF and exit.
Only ordinary builds enter these tables.

Direct runs include the launch of `perf stat` around GNU time. Wall
is GNU time through process exit. User and Sys are CPU seconds.
Peak is maximum RSS in decimal MB. G means billions of events,
including the time wrapper for perf. Total includes kernel instructions,
User G excludes them. Miss is the generic hardware cache-miss event.
All four events ran at 100% reported coverage. They cover the process
tree, so they only indicate locality indirectly.

Same i9-9980HK host, 16 logical CPUs, Linux 6.8, powersave,
`GLIBC_TUNABLES=glibc.malloc.hugetlb=1`, THP madvise.
Load (one minute), package and TSKN temperatures (°C) and mean
reported logical CPU MHz are snapshots before/after. They cannot measure
effective clock during execution. Throttle is the increase in summed logical
CPU core throttle counters. It can count a shared event more than once.
TSKN read 59.05 throughout the direct pairs. Host load, clock and
throttling vary. No corrections or quiet-time projections.

### Direct pairs

| Root | Pass | Build | Last s | Wall s | User | Sys | Peak | Total G | User G | Cycles G | Miss G | Load | Pkg | TSKN | MHz | Throttle |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| module-const | 1 | F | 78.266 | 78.65 | 102.33 | 5.85 | 6489.0 | 293.086 | 282.507 | 319.758 | 3.522 | 2.34/3.29 | 87/84 | 59.05/59.05 | 2750/2956 | 220 |
| module-const | 1 | L | 80.194 | 80.59 | 104.46 | 5.96 | 6474.0 | 291.625 | 281.112 | 323.173 | 3.548 | 3.29/3.49 | 98/86 | 59.05/59.05 | 3510/2669 | 58 |
| class-returns | 1 | L | 82.166 | 82.58 | 107.46 | 6.05 | 6434.7 | 291.695 | 281.055 | 329.653 | 3.642 | 3.61/3.83 | 93/83 | 59.05/59.05 | 2823/2525 | 102 |
| class-returns | 1 | F | 81.458 | 81.93 | 105.94 | 6.01 | 6473.2 | 293.380 | 282.534 | 331.177 | 3.667 | 3.83/3.81 | 94/82 | 59.05/59.05 | 3263/2365 | 1426 |
| module-const | 2 | L | 82.269 | 82.64 | 106.03 | 5.85 | 6460.8 | 291.604 | 281.047 | 336.752 | 3.625 | 3.81/3.81 | 97/83 | 59.05/59.05 | 3229/2094 | 42 |
| module-const | 2 | F | 79.150 | 79.52 | 103.91 | 5.84 | 6484.4 | 293.040 | 282.523 | 328.310 | 3.559 | 3.81/4.03 | 97/85 | 59.05/59.05 | 3028/2587 | 4336 |
| class-returns | 2 | F | 84.912 | 85.35 | 109.61 | 6.06 | 6498.3 | 293.247 | 282.509 | 324.419 | 3.620 | 4.03/4.41 | 93/83 | 59.05/59.05 | 2981/2463 | 0 |
| class-returns | 2 | L | 90.695 | 91.12 | 117.84 | 6.58 | 6462.4 | 291.684 | 281.038 | 330.751 | 3.750 | 4.41/4.58 | 85/84 | 59.05/59.05 | 2506/2375 | 0 |

L took longer through the last byte in all four pairs (+1.929, +0.708,
+3.120 and +5.784 s). Mean CPU rose 3.67 s. Peak RSS fell by 28.25 MB
on average. Every pair saved instructions, averaging 1.536 G total
and 1.455 G user (0.52%). Cycles and cache misses both rose in three
pairs. Means went from 325.92 to 330.08 G cycles and from 3.592 to
3.641 G misses. There is no persuasive locality win here. With different
work even a lower count would need explanation.

All eight direct trials fit 350 G total instructions and 7.9 GB peak.
Six recorded throttling. No three quiet runs per root to test the 65 s
median. This comparison cannot certify the Linux timing gate.

### Warm service pairs

One foreground `--references-serve` per release with a private
`TSPARSE_SERVICE_DIR` under the study directory via the driver's
`/proc/<pid>/cwd` to fit the socket path. The same spelling of
`tsconfig.native-corpus.json` and a cold `--type` preload at
`src/lib/git/client.ts:58:14` for both. The measured requests omit
only `--direct`. Both services stayed resident during the pairs.
The watchdogs were 600000 ms and 14000 MiB, idle timeout 14400 s.

Check `--doctor`, `--references-status`, live executable, environment,
THP and build before and after requests. Generation 1 throughout.
Only these private services were stopped. See `runs/primary-fifo/`
and `runs/primary-lifo/`, including stop and exit receipts.

The driver saved the preload reply in `cold.json` and post-preload
server RSS in `start.json` (2,306.3 MB F, 2,370.0 MB L). Preload
duration and CPU are unavailable. Warm User and Sys measure server
ticks from before client launch through client exit, possibly including
some cleanup. The driver overwrote the client's `wait4` CPU fields
with those server times, so warm client CPU is unavailable.
The eight warm `receipt.json` files retain
`client_peak` in KiB, equivalent to 33.7–34.3 MB peak client RSS.
Future drivers should time the preload and preserve separate client
and server CPU measurements for both cold and warm requests.

No service hardware counters. The driver reset each server's high
water mark per request. Peak includes the settling interval.
Reply is server RSS immediately after client exit. Sample again
5, 8 and 10 s after the last byte and take the larger of 8 and 10
for settled RSS. Memory columns are decimal MB.

| Root | Pass | Build | Last s | ≤30 | User | Sys | Peak | Reply | Settled | Load | Pkg | TSKN | MHz | Throttle |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| module-const | 1 | F | 75.335 | miss | 83.91 | 3.16 | 6781.2 | 6749.1 | 2198.6 | 4.31/4.23 | 88/82 | 59.05/59.05 | 2582/2600 | 72 |
| module-const | 1 | L | 79.977 | miss | 89.78 | 3.12 | 6779.4 | 6747.4 | 2203.0 | 4.12/4.72 | 100/83 | 59.05/59.05 | 3156/2800 | 34 |
| class-returns | 1 | L | 85.028 | miss | 95.49 | 3.30 | 6786.9 | 6786.9 | 2290.2 | 4.83/4.95 | 83/99 | 59.05/59.05 | 2344/3799 | 214 |
| class-returns | 1 | F | 81.387 | miss | 91.81 | 3.06 | 6776.7 | 6776.7 | 2228.9 | 5.03/4.91 | 98/83 | 59.05/59.05 | 3145/2463 | 0 |
| module-const | 2 | L | 82.151 | miss | 91.35 | 3.00 | 6791.8 | 6791.8 | 2290.8 | 4.71/4.61 | 91/92 | 59.05/59.05 | 2425/3163 | 176 |
| module-const | 2 | F | 102.994 | miss | 113.09 | 3.55 | 6806.5 | 6806.5 | 4443.1 | 4.67/12.16 | 88/81 | 59.05/59.05 | 2344/1900 | 46 |
| class-returns | 2 | F | 85.854 | miss | 95.71 | 3.60 | 6812.3 | 6812.3 | 2259.3 | 13.67/7.35 | 87/84 | 59.05/59.05 | 2400/2375 | 0 |
| class-returns | 2 | L | 82.026 | miss | 92.45 | 3.09 | 6817.4 | 6817.4 | 2326.3 | 7.14/4.98 | 84/83 | 59.05/59.05 | 2375/2582 | 204 |

F PID 2779645, build `18f0c94142dd8b5c-212908`. L PID 2779667,
build `18f0ca9470b89b2d-27e2e2`. All ten checks per service passed.
Live `AnonHugePages` readings ranged from 49,152 to 280,576 KiB
for F and 67,584 to 323,584 KiB for L. Every settled RSS was below
the per-service limit of 5,071,266,816 bytes. The highest settled
RSS for L was 2,326,319,104 bytes.

L settled higher by 4.4 MB on the first `module-const` pair and by
61.3 and 67.0 MB on the two `class-returns` pairs. Load was falling
during the last pair. The second `module-const` pair reversed the
trend (L minus F −2,152.3 MB). During the load spike F measured
4,443,115,520 bytes at +8 s, then 2,877,083,648 at +10 s and
2,279.8 MB at the subsequent `primary-warm-2-module-const-fifo-after.json`
check.

For context, the two idle server readings in the first `module-const`
pair's `*-after.json` checks sum to 4.40 GB RSS, both with zero
`VmSwap`. These separate samples can count shared pages twice and
cannot establish simultaneous unique memory use.

**0/4 F and 0/4 L hit 30 s.** L lost both first pairs (+4.643
and +3.640 s) and won both second pairs (−20.842 and −3.828 s).
The means, 86.392 s F and 82.296 s L, are dominated by one F trial.
Its load climbed from 4.67 to 12.16 with the ending clock reading
at 1900 MHz. In the last pair load fell from 13.67 through 7.35
and then from 7.14 to 4.98. Six warm requests saw throttling.
The load shift coincides with the sign change. There is no clean
estimate of its contribution.

Neither root shows a repeatable benefit across orders. The direct
pairs, cycles and misses also give no reason to extend warm timing
to the other four roots. This says nothing about quiet warm times
on those roots.

### Other ordinary requests

For completeness, these are the L direct validation requests for
the other four answers. They ran concurrently with one another,
overlapping some graph analysis. Their host counters overlap too.
There are no adjacent F trials here. Exclude these observations
from speed comparisons.

| Root | Last s | Wall s | User | Sys | Peak | Total G | User G | Cycles G | Miss G | Load | Pkg | TSKN | MHz | Throttle |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| factory-deps | 145.501 | 146.22 | 182.26 | 13.40 | 6435.8 | 298.284 | 280.997 | 458.727 | 4.164 | 4.68/7.72 | 85/83 | 59.05/59.05 | 2500/2112 | 0 |
| predicate-mode | 145.596 | 146.30 | 179.43 | 14.32 | 6469.2 | 299.375 | 280.974 | 455.096 | 4.132 | 4.68/7.72 | 84/82 | 59.05/59.05 | 2500/2113 | 0 |
| gateway-returns | 148.000 | 148.42 | 184.79 | 13.91 | 6437.1 | 299.374 | 280.828 | 467.180 | 4.298 | 4.68/7.42 | 85/93 | 59.05/59.05 | 2500/2912 | 0 |
| observe-target | 145.401 | 146.13 | 181.49 | 13.85 | 6457.7 | 299.606 | 280.953 | 457.842 | 4.148 | 4.68/7.72 | 85/83 | 59.05/59.05 | 2500/2200 | 0 |

## Audit in this worktree

Use the existing receipts for review. From the repository root run

```sh
cd .cc/temp/t30-10
bash audit.sh
```

[Audit](../.cc/temp/t30-10/audit.sh) verifies checksums and redoes
comparisons without launching the solver or a service.
The [receipt manifest](../.cc/temp/t30-10/delivery.sha256) has
9,644 entries, excluding disposable build and temporary directories.
Its SHA-256 is `416f2928a10b533bb1c19cd490beac4682efc8bd7e6863a19b2ae95f7b66de0e`.

[Inputs](../.cc/temp/t30-10/inputs.sha256) covers 11,377 entries,
including the corpus files, config, samples and token projects.
Its SHA-256 is `b6813d28698b807373e77e908d1e41673332cdc5a9afa5c460f7a6ae6bf08879`.
`inputs.py` checks commit `aa484f422f00dfb64967d2008fac3c4f9a92538e`,
the frozen requests and their source hashes, the two T30-4 samples,
and the accepted T30-9 records. The control lives in
`../perf-investigation/{t30-9-accepted-release-tsparse,post-t30-9-*}`
with diagnostic records in `../t30-9/runs/digest-*-after`.
[Verification log](../.cc/temp/t30-10/verify.log) includes answer hashes
and both complete digest lines without elapsed time.

Base `71d336160995b94fe083bb58e732c186f6bf8f26`, tree
`4ed1b77e9d1a92b953ce710411c0d251739d1fa8`. The 1,010 accepted
source hashes match both the checkout and the tracked snapshot.
`fifo.sha256` describes the snapshot including benches. Use the
owner's archived F release and its adjacent checksum. L uses
`cargo build --release --locked --offline --bin tsparse` on
the patched copy (thin LTO, one codegen unit). Rust 1.97.1. See
`machine`, `build.sh`, `lifo.log` and the per-copy manifests and diffs.

| Binary | SHA-256 |
| --- | --- |
| F | `6ea365774be57a1e5f390e23cb65e4a4a223bea979cb321d8c5f64c1328098f4` |
| L | `67d3675f061f068f234bda4b1c740e71d269ab43d4be31373bc46abc0164f3a6` |
| F diagnostic | `b88b6fec4fda187d0b67ed814b16d47c5f1f36747e1987db219fefec7ab9940b` |
| L diagnostic | `9befb347e76f25a483642c233c754eea9b8a7a67c5618c20efcd46ed0febc540` |

`probe.py` applies the same counters and dump writer to each copy.
Diagnostic builds use `solution-digest`, opt level 2, 32 codegen units,
LTO off. An initial patch assertion stopped preparation before compile
(`prep-incomplete`). Cargo then reused the L diagnostic for an intended
F build sharing its target directory. This was caught before use as F
(`unused-cache-hit`). Separate target directories isolate the builds.
`verify.py` checks all four source manifests and the single change
within each pair. The audit checks each binary by its own hash.

To recompute the large dump comparisons separately, run
`bash refold.sh` in the study directory. It compiles the two readers
and checks the logs and both TSVs in a new scratch subdirectory
(`refold.log`). In `audit.json`, array positions 0–9 are Store, Held,
Refuse, inserts, pending peak, pops, visits, turns, ticks and initial
nodes. Dump rows in `sites` are indexed from zero. The remaining
files contain little-endian u32s. `held` is length-prefixed per site,
`refused` contains slot and origin pairs in order and `edges` contains
source, destination, step handle and all-values bit.

For a fresh reproduction use an empty sibling directory under
`.cc/temp`, copy the scripts and C++ sources, and run there. The
following commands launch new trials and write new outputs. Use the
recorded commands in each receipt for individual cases. Preserve
`--limit all` on every value-flow request. Stop for any crash,
instability, nontermination, in-scope false completeness or unexplained
potentially in-scope loss in a complete answer.

```sh
bash build.sh lifo > lifo.log 2>&1
(cd fifo && find . -type f -print0 | sort -z | xargs -0 sha256sum) > fifo.sha256
python3 inputs.py --seal
python3 probe.py
bash diag.sh lifo-digest fifo-digest
mkdir -p runs
python3 identity.py module compare
python3 cases.py generate fifo lifo lifo-digest fifo-digest
python3 small.py
python3 small-check.py
python3 arrival.py
python3 inspect-small.py
python3 tokens.py run
python3 groups.py
python3 program.py
python3 replay.py run
python3 trace48.py
python3 related.py run
python3 controls.py run
python3 ledger.py
python3 native.py
python3 more-native.py
python3 observed.py
# Inspect losses against the ledger, emitted probes and owner ruling first.
python3 driver.py direct primary module-const class-returns
python3 finish.py warm
python3 finish.py rest
python3 compare.py
python3 paths.py
python3 stages.py
python3 roots.py
python3 lane.py
python3 tables.py
python3 validation.py
python3 verify.py
python3 extras.py
export TMPDIR=$PWD/tmp
g++ -std=c++20 -O2 census.cpp -o census
./census runs/dump-module-const-{fifo,lifo}
g++ -std=c++20 -O2 links.cpp -o links
./links
```
