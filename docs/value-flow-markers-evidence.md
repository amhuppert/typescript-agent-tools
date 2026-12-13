# Value flow: one unknown marker per reason in every slot (2026-11-23)

Evidence for the marker run (`docs/flow-plan.md`, V4e obligation and V7
entry), on V4e-1's accepted bytes (`1e2de1e`, debug `c89e9a07…`).
Uncommitted. Design section 6 ("Totals") bounds a slot's solution entries by
its modeled origins plus at most one unknown marker per reason. Before this
run the implementation held to that bound only at escape hubs. This is
round 5: candidate 4's sources (debug `6f2822d8…`), unchanged since round 4,
with corrected comparison lists and evidence. It fixes review rounds 1 to 4
under owner answers `b574756f` and `ba104be7` and rulings `43bb32f2`,
`e3cbfeb6`, `848e89e6` and `0be57706`.

## What changed

- **Propagation** (`Graph::include`). A located unknown is a node, never a
  value. Every slot holds the marker of the unknown's reason
  (`external_code`, `unsupported_semantic_form`, `unrepresentable_identity`;
  `Graph::marker_of`, one per reason per request), and that includes the
  unknown's own node and the inbound hubs. So no solver table, watch or
  queued lookup built from arriving values can name a located unknown.
  Candidate 1 still let an unknown's own node hold itself. Facts that use
  that node as a relation's slot keyed `resolved` and `deferred_pairs` by
  it; one example is a classic JSX deferral returned from an async function.
- **Filters by reason.** `Graph::origin_filter` selects any unknown or
  marker by its reason. `Graph::link` asserts (debug) that no
  `Filter::Origin` names an unknown.
- **Search recovers the sites** (`search::walk`). One breadth-first walk
  serves `--sources`, the marker guard's unpaired traversal and the
  selection projections' site recovery (`search::sites`, which replaces
  `Graph::marker_sites`). Escape hub chains are expanded in place within it,
  as before. Backward, the walk carries the reasons whose marker every node
  from the root onward holds (`Graph::marker_reasons`), narrowed by each edge
  filter. It reports a located unknown only while that unknown's reason is
  still carried. The marker guard of Part V is unchanged.
- **Built-in conversion hooks** (answer `b574756f`; ruling `43bb32f2`
  point 2). The pre-change solver gave a hook callee that held a built-in
  terminus unknown (`terminus_nodes`) "any string". Any other unknown there
  gave the hook call's unknowns. That was an unknown's identity selecting a
  transfer.
  - The rule is now keyed by the hook's own lookup site (`Solver::builtin`,
    the one owner of the five terminus sites). The terminus reaches a callee
    slot of its own, a second record of the same hook call, through the
    worklist, so the hook call is entered when it was before markers. That
    slot's arrival gives a key conversion's values any string.
  - A built-in function that reaches a hook through storage is an ordinary
    unknown hook: any key.
  - `terminus_nodes` and `any_strings` are removed.
- **Two unknowns compared** (ruling `43bb32f2` point 1). `Solver::access`
  chose between R8a's inherited branch and the receiver's own branch by
  comparing the receiver with the candidate. One marker cannot tell "one
  unknown" from "two of one reason". So when a candidate taken from a
  prototype chain or a `super` base is the receiver's own marker, both
  branches apply, for reads and stores. The lookup queue carries whether its
  candidate came from a chain (`lookups`, `chain`). A receiver's own lookup
  is unchanged.
- **Messages** (ruling `e3cbfeb6`). The pre-change binary kept the message
  of whichever rule reported first at a location, so the message depended
  on solver order. Now `Graph::offer_message` is the one owner of a
  message. Every rule that reports an unknown at a location offers its
  message: each new unknown, each later caller of `Graph::boundary` or
  `boundary_at`, and each rule that reaches an existing built-in terminus
  (`Graph::offer_message_at`). The table keeps, per location and reason, the
  first offered message in `MESSAGE_PRECEDENCE` (`graph.rs`). Every unknown
  at that location and reason reports it (`Graph::message`). This holds
  whichever rule offered first and whichever unknown node a search reaches,
  so all answers report the same message there; that includes a registered
  boundary and a second unknown node at its location.

### Audit of equality tests on values

| Site | Values compared | Treatment |
| --- | --- | --- |
| `access`, R8a (`origin != receiver`) | receiver and chain candidate, both possibly unknown | both branches for a chain candidate equal to the receiver's marker |
| `access`, external read exchange and unknown-receiver branch (`origin == receiver`) | the same | the receiver's own branch, now applied together with the inherited one |
| `dynamic_access` (`receiver != owner && unknown(owner)`) | the same | falls to the receiver's own branch; the inherited one is `access`'s |
| `access` nullish receiver, iteration reads, resolution probes, JSON reads and stores, store-receiver watches | a `null`, array, JSON value, async result or allocation on one side | no unknown pair |
| `Graph::include` (`slot != origin`) | the unknown's own node | its own value is its marker |
| Tables keyed by arriving values (`resolved`, `deferred_pairs`, `decided`, `copy_registered`, `initialized`, `implicit`, `watches.first`, `prototypes`, `pending_writes`, …) | values | hold markers only |
| Tables keyed by unknown nodes (`external_supers`, `direct_escapes`, `boundary_sites`, `boundaries`) and the per-site unknowns (`terminus`, `lookup_unknowns`, `stores`, …) | exit sites | sites, not values; a second rule at a site offers its message |

## Message precedence

The order, first wins (`MESSAGE_PRECEDENCE`). A message not listed follows
every listed one, in byte order.

1. writes to function name/length or legacy caller/arguments have special descriptor semantics; their effects are deferred
2. a non-literal dynamic import may load any module, or code outside the examined universe; its resolution is the summary namespace and this unknown
3. binding has no examined runtime definition; access may invoke external code with writes or callbacks
4. binding write has no examined runtime definition; an external setter may retain the value or enter callbacks
5. runtime identifier has no examined lexical value; access may invoke external code with writes or callbacks
6. a generator call returns a generator object whose iteration is deferred; its yields are unknown
7. colliding property definitions require descriptor replacement ordering; descriptor candidates are retained
8. duplicate/colliding definitions or a nonconfigurable property definition are deferred
9. iteration of a value other than an array literal or rest array is not modeled; its iterator may run code, so the values it yields are unknown
10. the JSX factory or runtime the element calls has no examined value; the call runs external code
11. property lookup may reach external code: an escaped or external object, or a Proxy, may receive the receiver, a stored value and the key here
12. dynamic property read may reach a built-in prototype member; external code is not examined
13. call may enter external or deferred runtime code; values, writes and callback effects are unknown
14. property write to an unknown value or one without modeled own storage: the stored value escapes here
15. property read of an external value may enter external code; its value and mutations are unknown
16. built-in prototype member; external code is not examined
17. the arguments object holds every argument of its function's calls; it is not modeled
18. the iterated array's own or inherited iterator may be project or external code, which this analysis does not run; its yields are unknown
19. a class prototype property is non-writable; stores are deferred
20. data definition replaces an existing accessor descriptor on the actual receiver; descriptor replacement is deferred
21. free-call this or receiver coercion is not modeled
22. field initialization on an unexamined receiver: the initial value escapes here

**How it was chosen.** A temporary instrumented build of these rules (since
removed) recorded, for every unknown a request reports, every message
offered at its location and reason. It ran over the strict comparison's
3,144 requests and the token differential's 9,962
(`.cc/scripts-markers/message-sets.mjs`). The record,
`.cc/temp/markers/message-sets-table.jsonl`, holds 752 observations: one per
request and reported location and reason with more than one offered
message, each with the message the pre-change binary reported.
`message-pairs.py` (record `message-pairs.json`) counts the pre-change
winner of each pair. Five pairs of five messages went both ways:
- "call may enter …" over "property read of an external value …", 55 times
  against 32;
- "property lookup …" over the external read, 217 against 17;
- "property lookup …" over the call message, 169 against 10;
- "dynamic property read …" against "property lookup …", 26 against 29;
- "property lookup …" and "the iterated array's own or inherited
  iterator …", once each, in one request under two reasons
  (`.cc/temp/v4d/token-programs/ada02dee7e124f67 --at 5:13 main.ts --sinks`).

So no order gives every observation its pre-change message.

`precedence-search.py` (record `precedence-search.json`) adds the
determinism test's pinned pair (entry 1 over entry 19) as one more row. It
starts from the order `precedence.py` found (`precedence-table.txt`).
`precedence.py` permutes four messages after the others, then moves single
messages while that lowers the count. The search then tries every
permutation of six messages, the lookup, dynamic read, call, store, external
read and built-in member messages, as one block at every position among the
others: 12,240 orders. It keeps the first with the fewest rows whose winner
is not the pre-change message. That is 72, reached by 96 of those orders and
also by `precedence.py`'s order. The committed order is the one it keeps.
Ruling `848e89e6` lets the order stand; no claim is made that it is the best
by any measure.

**Measured differences for this order.** By observations, 72 of the 752. By
requests and messages, in the comparisons below: strict, 36 requests and 36
messages; token differential, 35 requests and 36 messages.

## Permitted differences from the pre-change binary

1. **A built-in stored on the key** (answer `b574756f`) is an ordinary
   unknown hook, any key. It changes no measured answer: the key escapes at
   the hook call, so it was already any key before.
2. **Both branches at a chain candidate equal to the receiver's marker**
   (ruling `43bb32f2` point 1, extended by ruling `848e89e6`). An answer may
   gain everything the added transfer reaches: located unknowns, results and
   destinations. An answer may change from `complete` to `partial` because
   of them, and nothing is lost. In
   `let proto: any; export const home = { __proto__: proto, read() { proto = import.meta; const got = super.x; return got; } };`,
   `--sources` of `got` gains the method's entry unknown. `--sinks` at the
   `super` read goes from `complete` with no destination to `partial`, with
   the `got` binding and the method's return as destinations; the `proto = this`
   variant already reported both before markers. Review round 2's set has
   81 such requests, all in its `super` read (76) and store (5) programs.
   - 22 `--sinks` requests change from `complete` to `partial`: 20 with
     full records, and two of the cut records below.
   - 11 of those also gain destinations. Nine are recorded in
     `review-r2-c4.json`; each gains the method's return, and all but one
     its binding:
     - `store/vg_class_two_reasons/app.ts:6:83`
     - `super/class_uncalled/app.ts:4:24`
     - `super/class_uncalled/app.ts:6:22` (the return only)
     - `super/compound_A/app.ts:3:130`
     - `super/dynamic_A/app.ts:4:82`
     - `super/literal_external_proto/app.ts:3:62`
     - `super/literal_external_proto/app.ts:4:62`
     - `super/read_A/app.ts:2:83` (the program above)
     - `super/reasons_A/app.ts:4:98`

     The other two are `super/nested_A/app.ts:3:83` and `3:109`. My
     replay's records of them are cut at 3,000 characters
     (`review-replay.mjs`). The reviewer's archive holds both answers
     whole: pre-change in `.cc/temp/markers-review-b/r2/pair-super.jsonl`,
     candidate 4 in `.cc/temp/markers-review-b/r4/c4.jsonl`.
     `.cc/scripts-markers/cut-records.py` compares them without running a
     binary (record `.cc/temp/markers/cut-records.jsonl`): each gains two
     destinations and three unknowns, and loses nothing.
   - The other 11 of the 22 gain unknowns only. So do 59 requests that
     were already `partial`: 57 in my replay's records, and `nested_A` at
     3:89 and 3:115, one unknown each by the same archive records.
3. **Messages** (ruling `e3cbfeb6`). Where several rules report at one
   location and reason, the message is the precedence winner, which may
   differ from the pre-change first one. Every such request is listed below.

## Comparisons

Layers (`.cc/scripts-markers/layers.mjs`):
- **Layer 1:** exit status, stderr, outcome, results, and unknowns by reason
  and location. A difference is a defect, unless it is permitted
  difference 2.
- **Layer 2:** unknowns' messages, each difference listed with both
  messages.
- **Layer 3:** witness paths, each difference listed.

The pre-change side is never re-run; its outputs are the recorded ones.

| Requests (candidate 4) | Total | Bytes identical | Layer 1 differing | Message differing | Path only | `Internal` |
| --- | --- | --- | --- | --- | --- | --- |
| Strict (V4c's requests; V4d's records = `c89e9a07…`'s outputs) | 3,144 | 3,108 | 0 | 36 | 0 | 0 |
| Token differential, V4d's sample (4,609 tokens, 2,329 programs) | 9,218 | 9,183 | 0 | 35 | 0 | 0 |
| Token differential, V4e-1's sample | 744 | 744 | 0 | 0 | 0 | 0 |
| Review round 1 (`.cc/temp/markers-review-b`, the reviewer's records) | 7,958 | 7,633 | 0 | 311 | 14 | 0 |
| Review round 2 (`…/r2`, `super` reads and stores) | 1,608 | 1,399 | 81 (permitted difference 2) | 121 | 8 | 0 |

The token differential's pre-change side ran once on `c89e9a07…`
(`.cc/temp/markers/token-baseline-*.jsonl`).

The message and path layers compare each unknown (reason and location) and
each result present in both answers. Round 4's comparator compared them by
position, and only for requests equal in layer 1, so it missed changes in a
request that also gained an unknown. For example, `nested_A/app.ts:3:179
--sinks` keeps `external_code` at 3:170, whose message changes from the
external read's to the call's, and gains an unknown at 3:173. The lists were
regenerated from the recorded outputs without running a binary:
- the token differential's from both sides' records (`token-layers.mjs`);
- review round 2's from its report (`relist-review.mjs`,
  `review-r2-c4-relisted.json`), which keeps each layer-1-differing
  request's outputs. Four of those, the `nested_A` `--sinks` requests at
  3:83, 3:89, 3:109 and 3:115, are cut at 3,000 characters there. Their
  whole answers in the reviewer's archive (`cut-records.py` above) change
  no message and no path on any unknown or result both answers share, so
  the lists are complete.

The strict and review round 1 sets have no layer-1 difference, so their
positional lists were already complete.

**Message differences** in the strict and token sets, by pair, pre-change
→ now. Each goes to the message ranked first:

| Set | Messages (requests) | Before → after |
| --- | --- | --- |
| strict | 24 (24 requests, 3 programs) | "dynamic property read may reach a built-in prototype member" → "property lookup may reach external code" |
| strict | 10 (10 requests, 5 programs) | "property read of an external value" → "call may enter external or deferred runtime code" |
| strict | 2 (2 requests, 1 program) | "call may enter external …" → "property lookup …" |
| token | 17 | "property read of an external value" → "property lookup …" |
| token | 8 | "call may enter external …" → "property lookup …" |
| token | 8 | "property read of an external value" → "call may enter external …" |
| token | 2 | "dynamic property read …" → "property lookup …" |
| token | 1 | "the iterated array's own or inherited iterator …" → "property lookup …" |

The token differential's 36 messages are in 35 requests.

Review round 1's 311 requests carry 574 messages: 289 external read →
lookup, 147 external read → call, 71 unknown-value store → lookup, 34 call →
lookup, 25 dynamic read → lookup, 6 built-in member → lookup and 2 built-in
member → external read. Review round 2's 121 requests carry 136: 72
unknown-value store → lookup, 48 external read → lookup, 13 external read →
call and 3 dynamic read → lookup. Each goes to the message ranked first.

Each request, with both messages and the location, is in
`.cc/temp/markers/strict-c4.json`, `token-layers-c4-v4d.json`,
`review-r1-c4.json` and `review-r2-c4-relisted.json` (`messageList`).

**Path differences** (`pathList` in the same files). There are three
kinds, by the witness's first step.
1. **Declaration projections:** 8 in the token differential, 22 in review
   round 1 and 2 in review round 2, each `[]` → `escape`. A projection over
   instance owners has an external owner whose unknown used to be a located
   value of the receiver, edged directly to the root without a step. It is
   now the receiver's marker. Its site is recovered through the owner slot,
   so the path gains the `escape` step at the site, and once also the
   owner's `return` step. The token differential's 8 are at `item` in four
   V4d sample programs (`.cc/temp/v4d/token-programs/{1c1d0fc8…, 2ff25d90…,
   4254e325…, c8b3004d…}/app.ts`), in both directions.
2. **`super` reads where both branches apply:** 30 in review round 2,
   `escape` → `field_load`. The witness to the shared boundary at `super.x`
   now arrives over R8a's load edge, made first, instead of the receiver
   branch's exchange edge.
3. **`super` stores where both branches apply:** 18 in review round 2,
   `field_store` → `escape`. The inherited branch sends the stored value to
   the shared boundary over its `escape` edge, made first, instead of the
   receiver branch's store edge, whose step is `field_store`. An example is
   `store/vb_this_gen_store/app.ts:3:7 --sinks`, at `external_code` 4:80.

Scripts: `.cc/scripts-markers/strict-compare.mjs`, `token-differential.mjs`
(V4e-1's), `token-layers.mjs`, `review-replay.mjs` and `relist-review.mjs`,
all on `layers.mjs`.

## Tests

The representation tests came first; no behavior change is intended beyond
the permitted ones.

- `assert_markers` (`solve.rs`) runs after every solve of the solver's
  generated-input tests. It checks that no slot, an unknown's own node
  included, holds a located unknown, and that no slot holds two markers of
  one reason. On the baseline, 40 solver tests failed on it.
  `every_slot_holds_one_marker_per_reason_and_no_located_unknown` feeds all
  three reasons into several slots.
- `an_unknown_returned_by_an_async_function_keys_resolution_by_its_marker`
  (`solve.rs`): the `@jsx return` program's resolution tables hold no
  located unknown. It fails under candidate 1's own-node rule.
- `a_built_in_hook_found_by_its_own_lookup_gives_any_string` (`solve.rs`).
- `search.rs`:
  - `an_unknown_is_reported_only_over_edges_that_carried_its_marker`.
  - `a_shared_location_reports_the_same_message_whichever_rule_comes_first`:
    a boundary and two unknown nodes at one location, in both orders.
  - `a_registered_unknown_and_a_boundary_at_its_location_share_the_winning_message`:
    `register_boundary` before and after `boundary`, from a root fed only by
    the canonical boundary.
- `graph.rs`: `every_ranked_message_is_a_reported_message`, the precedence's
  messages verbatim in the sources.
- `tests/value_flow_markers.rs`, at `Project::value_flow`:
  - The recovery rows: two reasons from three sites; a site whose edge filter
    rejects the reason; a site reached only through a hub chain, reported
    once.
  - `a_built_in_hook_on_the_key_or_stored_on_it_answers_in_both_directions`:
    a stored and a direct built-in key stored into an array that is then
    spread. The spread's `unsupported_semantic_form` unknown, the iterator
    deferral's, exists only if the key may be `Symbol.iterator`; a string
    key answers `complete`.
  - `a_conversion_of_an_object_with_an_escaped_prototype_keeps_the_lookups_message`:
    a property key, a template literal, unary `+`, `+ ""` and an array
    length. It fails on candidate 1.
  - `a_super_read_or_store_through_an_external_base_applies_both_branches`:
    the two `super` reads and five `super` stores of review rounds 2 and 3
    (a class base set to `this` or `import.meta`, a home object's prototype
    set after `this` to a generator call, `arguments` or an unrepresentable
    read). It selects `x` (or `y`) in `super.x`, and checks both directions
    with the message.
  - `a_late_dispatched_reads_shared_unknown_keeps_the_precedence_message`:
    the replayed argument on `p.x`, both directions.
  - `a_dynamic_reads_built_in_terminus_reports_the_winner_in_either_arrival_order`:
    `r = 1` then `r = {}` and the reverse, at `r[k]`. Candidate 3 reports
    the first offer.
- `search.rs`, the existing marker tests, now on markers.

**The asserted shape.** `external_results_read_through_a_destructuring_helper_are_linear_work`
replaces V4e-1's recorded test. At 64 / 128 / 256 it gives value inclusions
911 / 1,807 / 3,599 (before: 21,962 / 84,874 / 333,578), worklist steps
1,176 / 2,328 / 4,632 (before: 26,386 / 101,906 / 400,402), and total edges
970 / 1,930 / 3,850 (unchanged). The answer at 64 is unchanged: 66 unknowns
for `s0`. The self-spreading accumulator stays recorded (V7).

**Existing shapes.** All pass. Counted work changed only by merging unknowns
of one reason, and candidate 4's counts equal candidate 2's on all 155
measures (`.cc/temp/markers/shapes-c4.txt`):
- Value inclusions and worklist steps fall where several unknowns of one
  reason shared slots. At 64: every deferred family 43,800 → 42,264;
  non-literal imports 2,954 → 2,506; shared value through aliases
  1,122 → 865; construct factories 7,195 → 6,939 (edges unchanged).
  Smaller drops in about a dozen other shapes.
- The traversed chain's search work falls from 1,838 to 1,513.
- A few shapes add one inclusion and one step per reason used: the marker's
  own entry.

## Corpus diagnostic (candidate 1)

This was run on candidate 1, release `908b10f5…`, and stands as recorded
(ruling `43bb32f2` point 6). Root `module-const` ran first, at 600,000 ms,
14,000 MiB, sampling 0. It did not finish, so the other five roots were not
run.

| | V4d accepted (`a0e5b50b…`) | V4e-1 candidate 2 | Marker run, candidate 1 |
| --- | --- | --- | --- |
| outcome | partial, 33 results, 220 unknowns | `SemanticDeadline` | `SemanticDeadline` at 600 s |
| wall | 211 s | 601 s | 601 s |
| instructions retired | 426 G | 2,311 G | 2,683 G |
| peak memory footprint | 8.33 GB | 13.7 GB | 11.48 GB |
| values (solution entries) | not recorded | 14.0 M at 180 s, 5.8 M of them located unknowns | 40.9 M at 153 s; 45.0 M at 567 s |
| marker entries | not recorded | not recorded | 2.82 M at 153 s; 2.93 M at 567 s |
| located unknowns outside their own nodes | | 5.8 M at 180 s | 0 |

Candidate 1 still held each located unknown at its own node. The last row
counts located unknowns in any other slot, which was 0. The stronger
invariant, that no slot holds a located unknown at all, holds from
candidate 2. The counters come from a temporary instrumented release build
of candidate 1's sources, run once with the same limits. Its source is kept
at `.cc/temp/markers/diag-solve.rs`, its log at
`.cc/temp/perf-investigation/markers-diag-module-const/stderr.txt`, and the
build was removed.

At 567 s:
- 570 M worklist ticks: 151 M lookups, 45.0 M value arrivals (2.93 M of
  them markers), 1.96 M public changes and 44 K conversions. The other
  ~372 M are ticks counted inside property operations.
- Spread and rest copies account for 1.0% of the worklist, 21% of the edges
  and 9.9% of the values.

Unknowns no longer drive the cost. What remains is real-origin entries and
the lookups they drive, which V7 owns. No claim is made about the 30 s or
2 GiB limits. Later candidates change no counted solver work the diagnostic
depends on (above).

## Receipts

Final candidate: debug `6f2822d8…` (`.cc/temp/markers/c4-tsparse`). No source
or test file changed in round 5, so its round 4 checks stand (ruling
`848e89e6`). Ruling
`43bb32f2` point 6: no release build. All receipts are after the last
source edit. The binder and parser are unchanged, so the whole suite was
not run.

| Check | Receipt |
| --- | --- |
| format | `vrun-7d5d14bb` |
| lint, determinism guard included | `vrun-bc805dee` |
| every `tests/value_flow_*.rs` root but the CLI's (`value_flow_markers.rs` and `value_flow_determinism.rs` included) | `vrun-7fce4661` |
| `tests/value_flow_cli.rs` | `vrun-610994d5` |
| library root `src/lib.rs` | `vrun-4eac35f4` |
| runtime oracle `tools/value-flow-oracle.test.mjs` (30 of 30 executed) | `vrun-8301e0db` |
| comparisons | the table above |

## Surfaces

No flag, help text, exit code or output format changes. Answers change only
by the permitted differences. None is a contract that the agent surfaces
describe, and no message text changed, so `SKILL.md`,
`SHARED_AGENTS_BLOCK.md`, `COMMANDS.md` and `docs/cli-reference.md` are
untouched. Out of scope, and unchanged: the accumulator shape, the
duplication in `Solver::copy_key`, the container of value sets, the node
layout, fact collection, cycle collapsing, `Limits`, V4e-2 and later, and
selection roots (V4g).
