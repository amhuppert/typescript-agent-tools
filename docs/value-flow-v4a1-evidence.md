# Value flow V4a1: chained escape hubs, reason-keyed markers, marker guard (2026-11-11)

V4a1 of [the plan](flow-plan.md#v4a-located-boundaries-and-the-assumption-no-envelope-change)
changes how escape is represented, and nothing else. It is uncommitted.

The relation changes of V4a2 are not in it. `boundary_consumers` and its
state, the effect envelope and `coverage.assumptions` are unchanged. Two owner
rulings on answer `38c122a8-c899-4399-93f5-f70b0cce4443` adjust the criteria
(sections "Markers" and "Scaling tests"). Four reviews found blocking
problems; section "Review rounds" lists them. The receipts are for the final code.

## What changed

- **Chained hubs, for every exit** (`graph.rs`, `solve.rs`; uncertainty design,
  section 6). An escaped origin has an inbound and an outbound hub per
  **family** (`Graph::hub`, keyed by `HubKey`): one pair for exits that are
  boundaries, one for other exits. Other exits are a built-in member read's
  unknown, top-level `this` and an effect.
  - An origin that arrives directly at an exit is linked once to that exit's
    family (`escape_direct`). The outbound hub feeds the exit, and the exit
    feeds the inbound hub, each through an `escape` step at the exit.
  - A value that arrives at an escaped holder's outbound hub is linked once
    per pair and family, hub to hub (`escape_held`).
  - Each storage slot is linked to its owner's hubs, including slots created
    later (`escape_storage`, `link_storage`).
  - The outbound hub is a terminal like an unknown (`Graph::terminal`). An
    arrival there is an escape that the solver processes, not a copy.
  - An escaped function is entered once per family, through its own hubs
    (`Solver::enter_hub`). Its parameters, receiver and class results receive
    the inbound hub. Its return and class results feed the outbound hub.
    Captured bindings do both while no effect exists; an immutable one only
    feeds the outbound hub. An uncalled export keeps its direct entry at its
    declaration.
- **Per-exit consequences without per-exit links.** Before V4a1 each arrival
  at an exit had consequences of its own. The hubs keep them:
  - **Marks.** What reached an outbound hub through holders is a mark: an
    allocation or a function (`Solver::hold`, `held_at`). Marks spread along
    outbound links, and every exit they reach takes its consequence once.
    The graph records every new link out of an outbound hub
    (`Graph::outbound_links`), and the solver carries the hub's existing
    marks across it. This covers direct, pair, retention and store links
    made after the marks arrived.
  - **Held functions.** A held function registers an external exit as a
    boundary while no effect exists, as its entry there did.
  - **Held allocations.** A held allocation admits "an object escapes here" at
    the exit, if the exit is unsupported or the effect envelope is active.
    Exits marked before the envelope starts admit it when it starts.
  - **Retention.** A slot that held a boundary's value had an edge back to that
    boundary (`Graph::include`); other exits had none. A slot holding an
    external-code marker of a retaining hub (`Graph::retains`: a boundary hub,
    or an entered function's hub) gets one **retention hub** per family. The
    retention hub is held by each such marker's hub, and the slot feeds it.
    The slot's values are then held once, by the retention hub, however many
    markers the slot holds. A storage slot of the marker's own origin
    already feeds that origin's hub and needs none.
  - **Stores through markers.** A store into a receiver that holds markers
    sends the value out at the store (`Solver::unknown_store`). It goes
    through one **store hub** per store and family, which is held by each
    receiver marker's hub. A stored allocation admits "an object escapes
    here" at the store's location, once per reason of the exits the store
    hub reaches (`Solver::store_effects`, `Graph::out_reasons`), as the old
    arrival over the store's edge did. Exits that join the hub's reach later
    admit theirs when they join.

  An exit that becomes a boundary keeps its earlier links in the other family.
  Values that reached an object's storage from it before then never got an
  edge back, and still get none.
- **Markers.** An inbound hub holds only its own markers, one per reason
  (`Graph::marker`). An arriving unknown or marker of a reason becomes the
  hub's marker of that reason, so a reason propagates along a chain without
  copying sites. `Filter::Reason` selects the unknowns and markers of one
  reason. `unknown_read` and `conversion_receivers` are keyed by reason
  (`Candidate`).
- **Search.**
  - **Hub chains are expanded in place** (`search::neighbors`). A chain of
    hubs between two nodes is one breadth-first level, as the exchange edge it
    replaces was. An exit behind a hub therefore keeps its place among the
    unknowns a search finds first, and so keeps its message. Each (hub,
    filter) pair is expanded once per search. A second expansion would only
    yield nodes already visited under the same filters.
  - **Backward filter.** Through an inbound hub, a filter that selects one of
    the hub's markers selects that marker's reason (`Graph::backward_filter`).
  - **Markers are never reported as located unknowns.** Backward, both
    traversals continue from the marker's inbound hub under its reason
    (`Graph::marker_hub`); forward, a marker is skipped.
  - **Marker guard** (`search::guard`), for `--sources`. If the root's
    solution holds a reason that the reported unknowns lack, one backward
    traversal without call/return pairing, under the same filters and
    envelope, must reach a located unknown of that reason. Otherwise the
    request fails with `Internal`. No current request triggers it, because
    search is unpaired until V6.

## Markers keyed by hub and reason

Owner ruling 2 meets the criterion "unknown markers are keyed by reason" with
(hub, reason) keys. This departs from design section 6, which bounds a slot to
one marker per reason. A slot here holds one marker per (hub, reason) that
reaches it. L10 and L11 stay linear. A slot fed by the fields of *k* objects
that all escaped at one call now holds *k* markers, where it held one
identity before. When such a value passes through *p* slots, inclusions and
retention links grow as *p* × *k*, where the pre-change code is linear.

The recorded, unasserted test
`a_value_shared_by_many_escaped_routes_through_many_aliases_is_recorded`
shows this. One object is held by *n* escaped routes, read through a widened
key, and passed through *n* aliases:

| Code | Escape links (64 / 128 / 256) | Value inclusions | Worklist steps |
| --- | --- | --- | --- |
| pre-change (`vrun-b7ef18d0`) | 394 / 778 / 1,546 | 1,573 / 3,109 / 6,181 | 17,526 / 59,510 / 217,206 |
| V4a1 | 18,907 / 70,555 / 272,155 | 10,284 / 36,908 / 139,308 | 35,919 / 129,039 / 487,311 |

The worklist steps grow quadratically in both versions; the dynamic-key
term predates V4a1. Re-keying to one marker per reason per slot removes the
*p* × *k* term. That becomes possible once the four relations below are gone.

Four solver relations need the located origin of an unknown, which one marker
per reason cannot give. Each uses the marker's hub nodes (`Graph::inward`,
`Graph::outward`):

| Relation | What it needs | Removed by |
| --- | --- | --- |
| `Graph::include`: a slot holding a boundary's value gets an edge back to it (a marker of a retaining hub: to its outbound hub) | The exits the value came from | V4a2, with the scoped boundary state that holds `boundaries`. The design's call row makes a call's value an entry only |
| `Solver::unknown_store`: the stored value escapes into an unknown receiver (a marker: its outbound hub) | The receiver's exits | V4b, which moves unknown stores to row 13 (R13) |
| `Solver::unknown_read`, inherited case: a lookup through an unknown prototype candidate reads from that candidate (a marker: its inbound hub) | The candidate's entries | V4a2, R8a: such a lookup gets one unknown at the operation |
| `Graph::project_property`: an instance projection over a receiver that holds an unknown | The owner's entries (sources) and exits (sinks) | No planned relation change. Before re-keying, it must reach the sites through the receiver slot and the class's outbound hub |

Two more uses take the inbound hub as their source only to keep witness paths
unchanged: heritage from an unknown base, and a private read on an unknown
receiver. They need no later increment, because the re-keying can read them
from the operand slot under `Filter::Reason`.

The two families, and the retention and store hubs, exist only for the first
two relations and for the per-exit consequences. Once V4a2 removes `boundaries` and the back edge, and V4b the
envelope's effects, one family serves every exit.

## Scaling tests

Owner ruling 1 keeps R5's exposure replay unchanged in V4a1. The replay
sends every exposed slot to every boundary, including each storage slot of
an escaped object, so values held there arrive directly at all *e*
boundaries. The tests in `solve.rs` therefore assert linear growth of escape
links and value inclusions. Escape links are the edges made by escape
linking, apart from those for arrivals over a replayed exposure. The tests
record total edges, worklist steps, replay edges and the escape links made
for replayed arrivals. Linear totals move to V4a2.

All four shapes have *n* = *e* = size and a module file:

- L10 `a_chain_escaping_at_many_calls_links_each_holder_once_in_linear_work`
  and L11
  `a_container_of_methods_escaping_at_many_calls_enters_each_method_once_in_linear_work`
  use distinct `declare function` externals, each called once.
- The same shapes at exits that are not boundaries:
  - `a_chain_escaping_at_many_builtin_reads_links_each_holder_once_in_linear_work`;
  - `methods_escaping_at_many_builtin_reads_enter_each_method_once_in_linear_work`.

  These store the root or container into `(bN.toString as any).keep`. A
  property store is the only way to reach such an exit, and
  `boundary_consumers` (R8, V4a2) feeds each store's boundary identity to
  every public property read, which is quadratic in *e*. These two tests
  therefore assert linear inclusions other than boundary identities, and
  record the rest.

| Shape | Code | Escape links (64 / 128 / 256) | Value inclusions | Of boundary identities | Total edges | Worklist steps | R5 replay edges | Links for replayed arrivals |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| L10 | pre-change | 16,640 / 66,048 / 263,168 | 17,284 / 67,332 / 265,732 | 16,960 / 66,688 / 264,448 | 66,498 / 264,066 / 1,052,418 | 116,360 / 462,088 / 1,841,672 | 40,832 / 163,584 / 654,848 | 8,320 / 33,024 / 131,584 |
| L10 | round 2 | 516 / 1,028 / 2,052 | 904 / 1,800 / 3,592 | 320 / 640 / 1,280 | 66,886 / 264,838 / 1,053,958 | 108,494 / 429,966 / 1,711,886 | 49,152 / 196,608 / 786,432 | 16,512 / 65,792 / 262,656 |
| L10 | V4a1 | 1,294 / 2,574 / 5,134 | 1,164 / 2,316 / 4,620 | 320 / 640 / 1,280 | 67,404 / 265,868 / 1,056,012 | 109,078 / 431,126 / 1,714,198 | 49,152 / 196,608 / 786,432 | 16,512 / 65,792 / 262,656 |
| L11 | pre-change | 53,376 / 213,248 / 852,480 | 66,306 / 263,682 / 1,051,650 | 65,984 / 263,040 / 1,050,368 | 148,225 / 591,361 / 2,362,369 | 263,683 / 1,051,651 / 4,200,451 | 65,344 / 261,760 / 1,047,808 | 24,640 / 98,432 / 393,472 |
| L11 | round 2 | 1,218 / 2,434 / 4,866 | 1,413 / 2,821 / 5,637 | 320 / 640 / 1,280 | 133,123 / 528,387 / 2,105,347 | 215,943 / 857,863 / 3,419,655 | 98,176 / 392,960 / 1,572,352 | 32,896 / 131,328 / 524,800 |
| L11 | V4a1 | 3,399 / 6,791 / 13,575 | 2,311 / 4,615 / 9,223 | 320 / 640 / 1,280 | 134,534 / 531,206 / 2,110,982 | 217,675 / 861,323 / 3,426,571 | 98,176 / 392,960 / 1,572,352 | 32,896 / 131,328 / 524,800 |
| L10, built-in reads | pre-change | 17,024 / 66,816 / 264,704 | 42,308 / 166,532 / 660,740 | 32,960 / 131,456 / 525,056 | 87,490 / 347,010 / 1,382,146 | 150,280 / 595,464 / 2,370,568 | 24,512 / 98,176 / 392,960 | 32,512 / 130,560 / 523,264 |
| L10, built-in reads | round 2 | 1,284 / 2,564 / 5,124 | 14,412 / 53,388 / 205,068 | 12,352 / 49,280 / 196,864 | 68,426 / 267,914 / 1,060,106 | 123,348 / 484,244 / 1,918,740 | 36,800 / 147,328 / 589,568 | 16,644 / 66,052 / 263,172 |
| L10, built-in reads | V4a1 | 2,884 / 5,764 / 11,524 | 15,568 / 55,696 / 209,680 | 12,352 / 49,280 / 196,864 | 70,032 / 271,120 / 1,066,512 | 125,468 / 488,476 / 1,927,196 | 36,800 / 147,328 / 589,568 | 17,294 / 67,342 / 265,742 |
| L11, built-in reads | pre-change | 53,760 / 214,016 / 854,016 | 115,714 / 460,802 / 1,839,106 | 114,944 / 459,264 / 1,836,032 | 222,401 / 887,169 / 3,543,809 | 412,099 / 1,643,395 / 6,563,587 | 65,472 / 262,016 / 1,048,320 | 73,408 / 294,272 / 1,178,368 |
| L11, built-in reads | round 2 | 2,114 / 4,226 / 8,450 | 27,528 / 104,200 / 405,000 | 24,704 / 98,560 / 393,728 | 201,157 / 795,525 / 3,163,909 | 350,539 / 1,389,195 / 5,530,891 | 122,880 / 491,520 / 1,966,080 | 50,114 / 198,530 / 790,274 |
| L11, built-in reads | V4a1 | 4,930 / 9,858 / 19,714 | 29,834 / 108,810 / 414,218 | 24,704 / 98,560 / 393,728 | 204,232 / 801,672 / 3,176,200 | 354,639 / 1,397,391 / 5,547,279 | 122,880 / 491,520 / 1,966,080 | 51,911 / 202,119 / 797,447 |
| Alias of routes | pre-change | 1,026 / 2,050 / 4,098 | 1,989 / 3,909 / 7,749 | 996 / 1,956 / 3,876 | 2,581 / 5,077 / 10,069 | 18,428 / 61,244 / 220,604 | 600 / 1,176 / 2,328 | 514 / 1,026 / 2,050 |
| Alias of routes | round 2 | 9,284 / 34,948 / 135,428 | 1,998 / 3,918 / 7,758 | 33 / 33 / 33 | 11,936 / 40,160 / 145,760 | 23,827 / 80,211 / 291,283 | 1,186 / 2,338 / 4,642 | 644 / 1,284 / 2,564 |
| Alias of routes | V4a1 | 4,827 / 9,627 / 19,227 | 2,658 / 5,218 / 10,338 | 33 / 33 / 33 | 6,453 / 12,789 / 25,461 | 21,682 / 67,698 / 233,458 | 1,186 / 2,338 / 4,642 | 644 / 1,284 / 2,564 |
| Traversed chain | pre-change | 524 / 1,036 / 2,060 | 1,135 / 2,223 / 4,399 | 420 / 804 / 1,572 | 1,161 / 2,249 / 4,425 | 2,579 / 5,011 / 9,875 | 146 / 274 / 530 | 131 / 259 / 515 |
| Traversed chain | round 2 | 8,844 / 34,060 / 133,644 | 1,458 / 2,866 / 5,682 | 27 / 27 / 27 | 10,323 / 36,947 / 139,347 | 7,973 / 23,973 / 80,549 | 415 / 799 / 1,567 | 258 / 514 / 1,026 |
| Traversed chain | V4a1 | 3,121 / 6,193 / 12,337 | 1,734 / 3,398 / 6,726 | 27 / 27 / 27 | 3,890 / 7,666 / 15,218 | 4,874 / 9,546 / 18,890 | 415 / 799 / 1,567 | 258 / 514 / 1,026 |

The alias and traversed-chain shapes guard defects of the round-2 code
(`round 2` rows). They are linear on the pre-change code too. V4a1's
constants there are two to four times the pre-change code's: retention, store
and family hubs are extra nodes and edges. The alias shape's worklist steps
grow quadratically in every version, pre-change included, so that term is
not escape work and is not asserted. Search work for the traversed chain is
4,176 / 8,272 / 16,464 (round 2: 1,150,786 / 8,789,570 / 68,697,154;
pre-change, counted per node and incoming edge: 5,922 / 11,554 / 22,818).

With V4a1, everything else is linear: other inclusions, and edges outside
the replay and the links it causes. The quadratic remainders are exactly R5's
replay and, for the built-in-read shapes, R8's boundary identities. V4a1
shows more replay edges than the pre-change code, for a reason specific to
the replay. The old replay's edges from storage slots to the exits they had
been exchanged with duplicated those exchange edges and were dropped. Those
slots now feed an outbound hub, so the replay's edges to the boundaries are
new.

Registered runs `vrun-21061088` and `vrun-5f829926` (with the round-3
shapes) ran the same test module against the pre-change `graph.rs` and
`solve.rs`, with test-only counters added
(`.cc/temp/v4a1/red/`) and the pre-change `search.rs`; the second run adds a
work count to that search. In both, only the four L10/L11 shape tests failed
(249 and 252 passed), each on escape links, for example `escaping chain
escape links: work grew faster than linearly`. Output:
`.cc/temp/v4a1/red-21061088.txt` and `review/red-5f829926.txt`; the first
round's red run was `vrun-26cfc2c4`. The final code's counts are kept in
`.cc/temp/v4a1/review/scaling-counts.txt`.

## Tests

- `tests/value_flow_located_boundaries.rs` (new), at `Project::value_flow`:
  - the L10 answer at one size: the deepest field reports every call;
  - the L11 answer: each method's parameter reports every call;
  - the guard's `identity` case in both directions. `--sources` of `a` and
    of the parameter report the call; `--sinks` of the parameter holds the
    same marker and reports exits only;
  - seven review programs, each of whose queries must report the baseline
    binary's unknowns, in both directions.
- `search.rs` tests, both directions of the guard:
  - a marker that only pairing would exclude passes;
  - a solution entry with no edge to its unknown fails with `Internal` for
    `--sources`, not for `--sinks`;
  - a hub marker selected by identity is recovered only through its hub;
  - a marker as the root recovers its boundary through its hub and is not
    reported itself. A marker whose hub no located unknown reaches fails
    `--sources` and the guard.

## Review rounds

**Round 1.** Each program below is now a test whose expected unknowns are the
pre-change binary's answers. The four tests failed in `vrun-01383627` and pass
in `vrun-c7d941f3`.

| Finding | Program | Fix |
| --- | --- | --- |
| Envelope: a callback's returned object no longer admits the uncalled export's effect | `install(target)` stores an arrow into `target`, with a spread present | Held-allocation marks |
| Envelope: an object returned by a function stored on top-level `this` or on `o.toString` loses "an object escapes here" | `this.handler = function () { return { a: 1 }; }` | Held-allocation marks at unsupported exits and in the envelope |
| No envelope: `--sinks` gains the built-in read at `o.toString` | `m.keep = held` with `m = o.toString` | Only retaining hubs get the back edge |
| No envelope: unrelated reads lose the built-in read | the same with a method in `held` | Held-function marks register the exit |
| A marker root satisfies the guard without a located unknown | a marker as root | `Graph::marker_hub` in both traversals |

**Round 2.** Three findings:
- **Messages.** Four requests reported another same-site unknown's message,
  and the comparator had stopped comparing messages. Hub chains are now
  expanded in place, and the comparator is again exact outside `path` arrays.
  No message changes.
- **Non-boundary exits.** The first fix gave these exits per-exit exchange.
  It is replaced by the second hub family, the marks and the retention rule,
  with two counted scaling tests.
- **Wrong explanation.** The prototype-witness explanation named the wrong
  route. It is corrected below.

**Round 3.** Three findings, each now covered by a test that failed on the
round-2 code:
- **Wrong effect site.** In the envelope, `p.slot = {}` inside a callback that
  escaped into a built-in read admitted an extra effect at the read. The
  baseline admits it only at the store. The fix is the store hubs. Test:
  `a_store_through_an_escaped_callbacks_parameter_admits_its_effect_at_the_store`,
  failed in `vrun-e3a6906a`.
- **Search work.** Search of a traversed escaped chain grew cubically
  (1,150,786 / 8,789,570 / 68,697,154 at 64 / 128 / 256). Hub expansion is
  now remembered across the search, giving 4,176 / 8,272 / 16,464. Test:
  `a_traversed_escaped_chain_is_searched_in_linear_work`.
- **Alias product.** An alias slot holding many markers linked every value
  under every marker's owner. The fix is the retention hubs. Tests:
  `an_alias_of_many_escaped_routes_handlers_links_each_handler_once_in_linear_work`
  and `a_traversed_escaped_chain_is_linked_in_linear_work`.

The three solver and search tests failed in `vrun-caae2f6d` (257 passed). On
the review's programs, the release binaries now agree with the baseline
outside `path` arrays and take about the same time. Peak footprint stays
higher but grows linearly:

| Program, root | Size | Baseline | V4a1 |
| --- | --- | --- | --- |
| traversed chain, `--name v --sources` | 100 / 200 / 400 / 600 objects | 0.05 / 0.02 / 0.04 / 0.06 s; 5.4 / 10.7 / 18.2 / 27.0 MB | 0.02 / 0.03 / 0.06 / 0.09 s; 7.8 / 14.5 / 28.7 / 43.2 MB |
| routes, `--name o0 --sources` | 400 / 800 / 1,600 entries | 0.17 / 0.59 / 2.48 s; 17.0 / 34.9 / 60.2 MB | 0.20 / 0.67 / 2.42 s; 34.7 / 68.4 / 140.3 MB |

Single runs on a loaded desktop, with the V4a1 column from the final
release; programs in `.cc/temp/v4a1/scale/`.

**Round 4.** One finding: a link added to a store hub after marks had
reached it did not carry those marks. An allocation stored through
`receiver` reached the store hub during the first fixpoint. The uncalled
export's entry then gave `receiver` a second marker, and the new link to
that marker's hub missed the stored allocation, so the export's declaration
lost its effect. Every new outbound link now carries its source's existing
marks. The test
`a_receiver_that_joins_a_store_later_keeps_the_arrivals_already_stored`
failed in `vrun-d094f7f2`.

## Comparison and changed witnesses

`.cc/temp/v4a1/value-flow-v4a1-comparison.test.mjs` has three tests:
- the 818 requests of the determinism comparator;
- its 532-request extension;
- a generated extension of 1,714 requests over 125 programs.

The generated programs are:
- `extra/generate.py`, every binding and parameter in both directions, over
  seven exits, eight held shapes and two envelope states:
  - exits: an external call, two calls, a store into an external value,
    top-level `this`, a built-in member read, an uncalled export's
    parameter, an unknown receiver;
  - held shapes: a field, a method, a returned object, a captured binding, a
    class (`this` of an escaped method), an escaped prototype with a getter, a
    private name, nested holders;
- the five round-1 programs;
- the round-2 example: one chain stored into two built-in reads;
- the round-3 programs: the store through a callback's parameter, 40 routes,
  a traversed chain of 100 objects, and functions that are both uncalled
  exports and escaped, with and without the envelope;
- the round-4 programs: the late receiver, and one value shared by 20 routes
  through 20 aliases.

A request passes if status, signal, stderr and stdout apart from `path`
arrays are equal. Every path difference is listed.

Against the final debug binary `7ca64284…5117`, all 3,064 requests agree
outside `path` arrays. 3,049 are byte-identical, and 15 differ in paths only.
No message differs. Raw log `differential-1794401140272.jsonl`, SHA-256
`3ce4635e…be85a`. Summaries: `differential-summary-`,
`differential-extension-` and `differential-generated-1794401140272.json`.

The 15 requests fall into four classes. Hub edges carry no steps of their
own, and the exit's link to a hub carries `escape` at the exit. A route
through hubs is expanded to one level, so it is as short as the edge it
replaces and ties with other routes of that length. Ties go to the edge
created first.

1. **A store into a value captured by an escaped function**
   (`indexed-effect-admission/scoped`, `--name payload --sinks`, nine
   unknowns). `receiver[key] = payload` stores into the unknowns `receiver`
   holds. `receiver` is captured by the escaped `callback`, so it holds
   `callback`'s marker, and the store's edge now goes to `callback`'s
   outbound hub.
   - Where the old store edge reached a boundary directly, the path gains
     the hub link's step: `[field_store "item" at 7:1]` becomes
     `[field_store "item" at 7:1, escape at 6:16]`.
   - Where the old witness was R5's replay edge from the same slot, the hub
     route ties at the same level and its edge is older:
     `[escape at 7:1]` becomes `[field_store "item" at 7:1, escape at 7:1]`.
     The same holds for 8:1.
2. **`this` of an escaped method** (`*-class`, `--name gone --sources`, six
   requests). `[receiver at 6:14, return, initialize]` becomes `[escape at
   6:14, return, initialize]`. The receiver comes from the inbound hub. The
   exit's link to the hub carries `escape`, and the hub's edge to the
   receiver carries no `receiver` step.
3. **A read through an escaped prototype** (`*-proto`, `--name alias
   --sources`, six requests). `inst.g` finds the prototype's marker in its
   prototype links. `unknown_read`'s inherited case reads it from the
   prototype's inbound hub, through an edge with the `field_load "g"` step.
   - Where the old witness was that read's edge from the exit itself, the
     path gains the exit's `escape` hop: `[field_load "g" at 6:15,
     initialize]` becomes `[escape at 7:1, field_load "g" at 6:15,
     initialize]`.
   - Where the old witness was `boundary_consumers`' direct R8 edge from the
     exit to the read's value, the hub route ties at the same level. Its edge
     was created before R8's, so it wins: `[escape at 7:1, initialize]`
     becomes `[escape at 7:1, field_load "g" at 6:15, initialize]`.

   No relationship is lost.
4. **A function that is both an uncalled export and escaped**
   (`review-export-escape`, `--sources` of each parameter, two requests).
   `[argument at 2:1]` becomes `[escape at 2:1]`, at the function's own
   declaration. Before, R5's replay brought the function to the export's
   unknown and added a second edge, carrying `escape`, from that unknown to
   the parameter. That edge came after the export entry's `argument` edge.
   Now the parameter's edge from the function's inbound hub exists from its
   earlier escape at `ext(cb)`, and the export's unknown later links to that
   hub. Expanded at the same level, the hub route comes first in edge order.

## Receipts

- **Baseline.** Bound by `.cc/temp/v4a1/baseline-inputs.sha256` (409 inputs,
  file SHA-256 `ea5cc09f…acab`). Debug `baseline-tsparse` `8ef8619a…e0c6` and
  release `df5b084d…eab0` are the determinism increment's final binaries.
  The pre-change module is in `.cc/temp/v4a1/pre/`, the final one in `post/`.
- **Comparison.** See the section above. Earlier comparison runs are
  superseded, because their binaries failed review programs or compared less.
- **Registered checks on the final code, all passed with zero skips:**
  - library root `src/lib.rs`: `vrun-7b36ea35`;
  - 35 non-CLI `tests/value_flow_*.rs` roots, the new file included:
    `vrun-eed4f61d`;
  - `tests/value_flow_cli.rs`, run alone: `vrun-c05c71c6`;
  - harness `tools/value-flow-oracle.test.mjs` and
    `tools/value-flow-scoped-boundaries.test.mjs`, 31 of 31: `vrun-ae678421`;
  - format: `vrun-80caacf0`;
  - lint, including the unordered-hash-iteration guard: `vrun-754d63ca`;
  - release build: `vrun-ab9933fa`, binary `c6dd53f8…374d`.

  The three existing watch scaling tests and the repeated-solve fingerprint
  test pass within the library run. Receipts of earlier rounds are
  superseded.

## Corpus diagnostic

The six frozen roots of `fixtures/value-flow/command-center-c-v0/requests.json`
ran one after another on the final release `c6dd53f8…374d`, through
`.cc/temp/perf-investigation/profile-run.sh` (600000 ms, 9400 MiB, no
sampling). The desktop was in normal use. These are diagnostics, and no claim
is made about the 30 s or 2 GiB limits. Every root exits 1 (`partial`), and
stderr holds only the `/usr/bin/time` statistics.

| Root | Wall | Peak footprint | Results | `external_code` | `unsupported_semantic_form` |
| --- | --- | --- | --- | --- | --- |
| `observe-target` | 52.3 s | 8,616,738,816 B | 0 | 752,224 | 387,789 |
| `gateway-returns` | 50.4 s | 8,492,908,544 B | 8 | 752,224 | 387,789 |
| `predicate-mode` | 49.3 s | 8,513,642,496 B | 0 | 752,224 | 387,789 |
| `factory-deps` | 48.6 s | 8,556,597,248 B | 7 | 752,224 | 387,789 |
| `class-returns` | 49.0 s | 8,640,045,056 B | 25 | 752,224 | 387,789 |
| `module-const` | 48.9 s | 8,495,837,184 B | 24 | 752,224 | 387,789 |

No root reports `unrepresentable_identity`. The `observe-target` answer is
byte-identical to `.cc/temp/perf-investigation/observe-target-full/stdout.json`
(`cmp`; SHA-256 `cd531851…59be4`). The `class-returns` answer has the full
SHA-256 that the determinism evidence recorded for the pre-change binary
(`2208081d…afa3`). All six answers have the same SHA-256 as in the four
earlier rounds (`corpus-diagnostic-round1.txt` to
`corpus-diagnostic-round4.txt`, 48.3–52.6 s and 8.50–8.65 GB). The previous
increment measured `observe-target` at 48.9 s and 8.56 GB.

Every root reports the same 1,140,013 unknowns, which suggests the effect
envelope is active on the corpus. If so, escape storage is not linked there,
and the chained hubs change little of its cost. This was not checked further.

Log: `.cc/temp/v4a1/corpus-diagnostic.txt`. Run directories:
`.cc/temp/perf-investigation/v4a1-*`, with earlier rounds in
`v4a1-round1-*` to `v4a1-round4-*` (the file
`v4a1-round4.txt` there is not from this work). The answer copies were deleted after
summary.
