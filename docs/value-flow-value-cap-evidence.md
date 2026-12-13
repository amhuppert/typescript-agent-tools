# Value flow: the value-set limit (V7b)

Status, 2026-11-25: evidence for plan increment V7b, which implements
adopted simplifying assumption 7 (charter, "Adopted simplifying
assumptions", signed off 2026-11-24). The rule is in
[the design](flow-design.md#examined-universe); the agent-facing account
is in [the guide](value-flow.md). Pre-change binary:
`.cc/temp/perf-investigation/v7a-accepted-release-tsparse`, commit
`f96e33a` (`HEAD`, `23c704d`, adds documents only).

This records candidate 6, the second attempt at the fourth review (owner
ruling 1, "Review round 4" below; the earlier reviews' are in "Review round
1" to "Review round 3"). Candidate 6 is candidate 4 with two changes, both
to the witness search's alive values: candidate 5 keyed its visited states
by their union, and candidate 6 carries only the root's own values. The measurement before the change ran on a throwaway build
before candidate 1, as its section says.

## Measurement before the change

The owner's spike (`.cc/temp/perf-investigation/value-cap-spike-notes.md`)
dropped values beyond 256 per slot silently. The honest treatment adds the
cost of what that spike left out: a value that arrives at a full slot
reaches the slot's unknown, as a value reaching an exit does, so an object
turned away escapes there and a function turned away is entered with the
unknown.

A throwaway build of rules 1 to 3 (`.cc/temp/v7b/spike1.diff`, release
`spike1-release-tsparse`, `31fae37e…`) read the limit from an environment
variable and printed two counts at the end of the solve. It ran
`module-const` once per limit through `profile-run.sh` (600,000 ms,
14,000 MiB, sampling 0), one run at a time
(`.cc/temp/v7b/run-mc.sh`, outputs
`.cc/temp/perf-investigation/v7b-honest-*-module-const`). "Turned away"
counts arrivals refused at a full slot, repeats of a value at the same slot
included.

| Limit | Instructions | User | Sys | Peak | Full slots | Turned away | Answer against `accepted-module-const.json` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| silent drop at 256 (spike) | 321.3 G | 61.3 s | 10.6 s | 8.51 GB | – | – | identical |
| 128 | 346.6 G | 87.3 s | 29.8 s | 8.66 GB | 4,817 | 1,821,249 | two new `too_many_values` unknowns |
| **256** | **337.6 G** | 79.8 s | 18.8 s | 8.60 GB | 2,365 | 1,347,360 | **identical** |
| 512 | 392.7 G | 143.9 s | 32.7 s | 8.87 GB | 1,296 | 2,797,731 | identical |
| 1,024 | 476.9 G | 143.2 s | 23.8 s | 10.13 GB | 1,172 | 2,354,182 | identical |

The machine was not quiet (load average about 3.5), so user, sys and wall
times vary between runs; compare instructions.

**The gate.** At 256 the honest treatment took 337.6 G instructions, 5.1%
more than the silent drop's 321.3 G, inside the brief's 20%, and the
answer is the recorded one, byte for byte in the reduced form. The
increment went on.

**The limit: 256.** It is the cheapest of the four. That is the reason that
stands: the answers compared here are the throwaway build's, which named a
full slot only where the root's own value was turned away. Under the final
reporting rule (any walk through a full slot names it, and a relay names
every full slot behind it), 256 adds `too_many_values` unknowns to
`module-const`; "The corpus root" gives the final candidate's count and
locations, the only corpus result that stands. Whether 512 or 1,024 would
add them was not measured. Under the throwaway build's rule:
- 128 costs more, not less (346.6 G): twice as many slots fill, and every
  value turned away escapes, with its storage linked to the slot's unknown.
  It also adds two `too_many_values` unknowns to the answer
  (`src/lib/projects/resolver.ts:90:1`, `src/lib/state-store/accessors.ts:87:3`).
- 512 and 1,024 change nothing in the answer and cost 16% and 41% more:
  their full slots are fewer, but each holds and passes on more values.

## The change

- **One owner.** `Graph::admits` (`graph.rs`) holds the limit,
  `VALUE_LIMIT` = 256, and the test of fullness; `Graph::include`, the one
  place a value enters a slot, asks it. A slot counts the values it holds
  other than unknown markers. Up to the limit it admits every value, and it
  always admits a marker.
- **Full.** The value that would exceed the limit makes the slot full
  (`Graph::fill`): one unknown with the new reason `too_many_values`,
  located at the slot's own location, with an edge into the slot whose step
  is `escape` at the unknown, so the slot holds the unknown's marker and
  every flow onward carries it. The values the slot holds stay.
- **Turned away.** That value, and every later one the slot does not hold,
  is not stored. It is queued (`Graph::turned_away`), and the solver sends
  it to the slot's unknown through `Solver::reach`, the code an edge into an
  exit unknown already took (`Solver::cross` now calls it): an object
  escapes there, its storage exchanged with the unknown; a function is
  entered with the unknown at its parameters, receiver and returns; a
  constructor gets its `new.target`.
- **Under the new reason.** Each escape records the reasons of the exits it
  reached, and a holder's reasons pass to what it holds
  (`Graph::add_escape_reasons`). An object that escaped only to
  `too_many_values` unknowns is not external (`Graph::escaped_externally`):
  a lookup on it adds no `external_code` unknown, since accessors come only
  from syntax (assumption 2), and its own fields already carry the marker
  through the exchange. Its prototype escapes with it, as on any escape, so
  the methods it reaches through its chain are entered with the unknown:
  code past the full slot may call them. If it later escapes externally,
  the lookups that visited it run again, as at a first escape.
- **Operations.** An operation that meets a `too_many_values` marker in an
  operand makes a relay (`Graph::reason_unknown`) that records the operand
  slots: property reads and stores (the receiver slot, and for a chain
  candidate the receiver's prototype link), iterations and call spreads
  (the operand, and the protocol read that found the marker), resolutions
  (`await`, async return; the operand, and the `then` or `constructor`
  probe that found it, for instance on a turned-away promise) and field
  initializers, computed ones included (the receiver). A call whose callee holds the marker relays
  the same way at the call (`Solver::enter_relay`): its value takes the
  relay, its arguments and receiver escape to it, and it is not a call of
  external code. A chain candidate that is the marker sends the receiver
  and a stored value to the relay, not to an `external_code` unknown. A
  receiver of a read, store or `delete` that is the marker sends no key to
  a possible Proxy trap, and
  the marker as a key spells no special name (`Graph::possible_key`;
  assumption 3).
- **Search.** `search::walk`, one breadth-first walk:
  - any walk that reaches a full slot, or starts at a view that stands for
    one (`Graph::standing`), reports the slot's unknown, in both
    directions;
  - a path carries the values still alive on it, interned (`Alive`), and a
    node keeps, per filter and reasons, the union of the values alive on the
    paths that reached it: a path visits it again only if it brings a new
    one, so a node is visited at most once per root value (candidate 5). At
    each full slot a path crosses, `--sinks` keeps the root's values, markers
    included, that the slot holds, and stops if none is left; `--sources`
    keeps the root's values that the slot holds and the walk's restriction
    admits (candidate 6; candidate 5 kept every value the slot held). Past
    a full slot, `--sinks` lists a
    destination only if it holds a value still alive, and `--sources` an
    origin only if it is still alive and the root holds it;
  - a relay whose operands hold the marker stands for the full slots behind
    them: `--sources` continues into the operands within the same walk, and
    `--sinks` collects the relays it meets and walks back from all their
    operands once, after the forward walk, each witness continuing from its
    relay's. A relay none of whose operands holds the marker is reported at
    its operation;
  - each located unknown is pushed once per walk, with the first witness,
    the one an answer keeps.
- **Views.** `copy_outgoing`, through which every view or projection that
  stands for a slot copies it, records the full slots the view stands for.
- **After solving.** `Graph::settle` records the first node made after the
  solver. A full slot made before keeps turning values away and queues
  nothing; a slot that did not fill takes what a view replays into it, as
  before the limit, and never fills, so a query cannot fill a slot. Views
  made after hold what they are given.
- **Reasons.** `Reason` gains `TooManyValues`; the reason-indexed tables
  have `REASONS` = 4 entries.

## Tests

`tests/value_flow_value_limit.rs` has 29 rows on `Project::value_flow` and
the CLI, all passing on candidate 6 (in the roots run below). The rows of candidate 1 and of the first two reviews were written
first and run red before the fixes; the third review's were not (below).
- Candidate 1's seven rows ran red on `HEAD` (`vrun-f6c96854`).
- The first review's rows ran red on candidate 1 (`c2.diff`,
  `vrun-6dca1c3f`): twelve failed on their assertions; the four that passed
  there cover behavior candidate 1 already had (answers under and at the
  limit, over the limit, the two marker rows).
- The second review's seven rows ran red on candidate 2
  (`round1/r2.diff`, `vrun-501b13ba`), each on its assertion; the other
  sixteen passed there.
- The third review's six rows were added after their fixes, not first.
  They passed on candidate 4 (`vrun-c900f2bc`), and were then shown to fail
  on candidate 3 restored (`round2/r3.diff`, `vrun-d3a2b00b`), each on its
  assertion; the other 23 passed there. That shows they detect the
  regressions; it does not make them test-first.
- **The helper `pass(value)` with 259 objects.**
  - `--sinks` of `o0`, kept: `partial` with `too_many_values` at `value`,
    and `r0` among its results (candidate 1 said `complete`).
  - `--sinks` of `o258`, turned away: `partial` with that unknown and no
    result (candidate 1 listed 261 destinations).
  - `--sources` of `r0` and `r258`: that unknown and 256 origins, `o0`'s
    literal among them and `o258`'s not (candidate 1 listed 259).
- **Under and at the limit, byte for byte.** Two checked-in projects,
  `fixtures/value-flow/value-limit/{under,at}`, hold the helper with 255
  and 256 objects. Six requests each (`requests.json`: `--sinks` of `o0` and
  of the last object, `--sources` of `r0` and of the last result, `--sinks`
  of the parameter, `--sources` of the return) have the pre-change binary's
  whole answers in `expected/`, its project path written `<project>`. The
  test runs the CLI on each and compares bytes and exit codes. Written by
  `.cc/temp/v7b/round1/gen-boundary.py`.
- **Over the limit**, 257 objects: both directions `partial` with the
  unknown at `value`.
- **Markers.** 256 objects and two markers give `external_code` and
  `unsupported_semantic_form` only; 257 and the same markers give all three
  reasons.
- **A registry field with 258 callbacks**, called once: the last callback's
  parameter has `too_many_values` at the registry's literal and no result;
  the first's has `"tick"` and the same unknown, and no `external_code`
  (candidate 1 had an `external_code` boundary at the call).
- **Operations name the slot:** a call `f()` through a full parameter `f`
  (the result lists the 256 functions' `shared` value and names `f`; the
  257th function's `other` is not listed); a store `o.x = payload` into a
  full parameter `o` (`--sinks` of `payload` names `o`, not the store); a
  call spread `first(...items)` of a full parameter (names `items`, not
  the spread); an `await p` of a full parameter (names `p`, not the
  `await`).
- **Views:** a field with a computed-key write, assigned from 256 more
  sites, selected by its name (`partial`, the unknown at its literal); an
  `import R = Color.Red` alias passed to a full `log(message)`
  (`partial`, the unknown at `message`); the bracket of a full computed
  field `{ [key]: 0 }` (`partial`, the unknown at the literal; the
  pre-change binary said `complete`).
- **A class instantiated 259 times**: `--sources` of `b0.v` and of
  `b0.get()` lists `c0`'s literal and only `too_many_values` unknowns
  (candidate 1: 1,301 unknowns, 1,297 of them `external_code`; the
  pre-change binary: `complete`).

- **The second review's rows** (each failed on candidate 2 as noted):
  - a module object with 128 values in `a`, 128 in `b` and one computed
    key: `--sinks` of `a` is `complete`, listing `readA` and `readB`
    (candidate 2: the query filled `box.b`'s read);
  - a getter on the first object a full `read(o)` kept, saving `this`:
    `--sources` of `seen` lists it and names `o` (candidate 2:
    `complete`);
  - one call through a callee two full identity helpers feed: names both
    helpers' parameters (candidate 2: one);
  - a binding holding a kept and a refused object, passed to the full
    `pass(value)`: `--sources` downstream lists 256 origins, not the
    refused one (candidate 2: 257);
  - a binding holding an external value and a refused object: `--sinks`
    still lists `res`, which receives the external value (candidate 2:
    nothing);
  - `o[key]` on a full parameter of 257 literals: `--sinks` of `key` is
    `complete` (candidate 2: `external_code` at the read);
  - `await p` of a promise `take(p)` turned away: names `take`'s parameter
    (candidate 2: the `await`).
- The class row still has only `too_many_values` unknowns.
- **The third review's rows** (each failed on candidate 3 as noted):
  - `run(x)` calls `x.handle("tick")` on 256 objects with an own `handle`,
    then on `new Late()`: `--sources` inside `Late.handle` names `x`
    (candidate 3: `complete` with nothing);
  - a registry field of 257 handler objects, each of its own class, called
    once: the last class's method parameter names the registry's literal
    (candidate 3: `complete` with nothing);
  - the same handlers through `run(h, e)`: `this` in the last class's
    method names `h`, and the object it returns stops at `h`, named
    (candidate 3: both `complete`);
  - `a` keeps `x` and turns `y` away, `b` the reverse: `--sinks` of a
    binding holding both names `a`'s and `b`'s parameters and does not list
    `out = b(a(mixed))` (candidate 3 listed it);
  - `delete o[key]` on a full parameter: `--sinks` of `key` is `complete`
    (candidate 3: `external_code` at the `delete`);
  - `class Box { [key] = payload }` constructed at 257 sites: `--sinks` of
    `payload` names the class, where its construction receiver filled
    (candidate 3: the initializer).

Counted tests in `solve.rs`, at 512, 1,024 and 2,048 values:
- `a_full_slot_passes_on_no_more_values_as_more_arrive`: an array literal
  of *n* objects whose element is read through eight copies. Constant at
  all three sizes: 5,421 values held by the full slot and every slot its
  edges reach, 5,163 arrivals processed beyond it, 8,239 values offered
  beyond it (test-only counters `Solver::arrivals` and `Graph::offered`).
  Linear: values offered to the full slot (516, 1,028, 2,052), worklist
  steps (12,357, 18,501, 30,789) and edges. A temporary change that replayed
  the full slot's values onward at each turned-away arrival made the test
  fail ("values offered beyond the full slot grew: [140335, 404527,
  932911]"); it was removed.
- `searches_through_branching_full_slots_take_linear_work_in_depth` (the
  fourth review's shape, owner ruling 1, written first and run red on
  candidate 4): `depth` stages, each a direct assignment and a path through
  a full identity helper that turned away a different one of the root's
  256 values, rejoining at a binding that keeps all 256 (257 objects; the
  helper path carries ten copies so that the join receives the direct
  value first). At depths 4, 8 and 16 the search work of `--sinks` of the
  root was 9,187, 147,907 and 11,784,131 on candidate 4, and of
  `--sources` of the last join 37,094, 605,894 and 9,713,074
  (`round4/red-branching-c4.txt`): one state per set of surviving values.
  On candidates 5 and 6, 2,801, 5,085 and 9,653, and 4,858, 8,166 and
  14,779: linear.
- `a_one_value_search_through_full_slots_carries_only_the_roots_values`
  (the second attempt's finding, written first and run red on candidate 5):
  an object `shared` whose getter saves `this` into `seen`, passed to 2, 4
  and 8 readers whose full parameters keep `shared` and 255 objects of
  their own. On candidate 5 the alive sets of `--sources` of `seen` held
  1,023, 3,322 and 10,980 values (`round4/red-one-value-c5.txt`), because
  past a full slot the search carried every value the slot held. On
  candidate 6 they hold 1 at every size, and search work is 542, 1,074 and
  2,138. The values are counted by a test-only counter
  (`search::alive_interned`), and the test asserts exactly one at every
  size, so a set that also kept one unrelated value per reader would fail
  it.
- `searches_through_full_slots_and_relays_take_linear_work`: the second
  review's registry shape (callbacks stored into one field, each building a
  class instance, dispatched and unwrapped), at 512, 1,024 and 2,048
  callbacks. Search work (nodes taken and edges examined,
  `search_counted`): `--sources` of `u0` 809,057, 1,612,897 and 3,220,577;
  `--sinks` of `p0` 807,000, 1,609,816 and 3,215,448 (candidate 4: two
  steps more each; candidate 3, which
  did not expose turned-away prototypes: 539,446 to 2,144,566). Linear, and
  both answers name a full slot. On candidate 2 it did not finish in 15
  minutes and was stopped.
- `a_variable_assigned_more_values_than_the_limit_costs_linear_work`: the
  third V7a review's shape. Values held 140,081, 275,761 and 547,121;
  worklist steps 144,957, 283,709 and 561,213. Linear. On `HEAD` the
  first version of the test held 271,889, 1,068,049 and 4,233,233 values
  beyond one per slot, quadratic. Every assignment's target reads the
  variable, so values held grow with *n*, each slot at most the limit's
  values plus a marker.

### Existing scaling shapes

`cargo test --lib value_flow -- --include-ignored --nocapture` on
candidate 6 (`.cc/temp/v7b/round4/counts-r6.txt`, 140 tests; candidate 5
gives the same lines but the newest test's, and candidates 2 to 4 the same
again but two search counts),
compared with V7a's
record `.cc/temp/v7a/counts-c4.txt` line by line as a multiset
(`.cc/temp/v7b/count-lines.py`): all pass.
- With `SIZES` at 64, 128 and 256, fourteen tests failed on candidate 1.
  Thirteen funnel every receiver into one slot (`let o: any = {}; o = i0;
  …`), or read every receiver and every field at once (`x[key]`), so at
  their largest size the slot holds 257 or more values and fills. That is
  the cap working, not what the shapes measure.
- Eleven of them run at 32, 64 and 128 (`below_limit`). The two whose read
  takes receivers and fields together, about twice the size, run at 16, 32
  and 64 (`below_half_limit`): the dynamic read and the fixed static
  accessors. The guard sets the sizes for the test's thread; a closure the
  solver's worker runs reads sizes taken before it.
- Every line these shapes print at 64 and at 128 is identical to V7a's
  record (41 and 37 lines), except one at 64 for a pair of sizes V7a never
  ran (64 receivers and 32 fields). The 16 and 32 lines are new.
- `one_slot_receiving_many_values_takes_linear_steps` drives one slot
  directly with 2,048 to 8,192 values. It asserts that the slot keeps the
  first 256 arrivals and the marker. Its set steps are 33,412 at every size
  (V7a: 36,992, 41,088 and 49,280), because turned-away values are never
  inserted.
- `traversed chain`, at 64, 128 and 256, changes at 256 only: `cur` takes
  `o0` to `o256`, 257 objects, so it fills and turns one away (all had
  already escaped at `ext`). Value inclusions 3,612 to 3,618, worklist steps
  5,415 to 5,422, search work 5,929 to 6,441. All linear.
- Every other line is identical, apart from lines the interleaved output
  splits and the new tests' lines.

## Comparisons

Pre-change binary `v7a-accepted-release-tsparse` (`6d442bbd…`, commit
`f96e33a`); candidate 6's release `r6-release-tsparse` (`b5f811f5…`),
built by `storage-benchmark-build` (`vrun-bde51e79`) after the last source
edit. Candidate 5's release (`r5-release-tsparse`, `f5f8360c…`) gave the
same results on every comparison below.
- **Strict set, 3,144 requests** (`.cc/scripts-v4p1/compare-pre.mjs`,
  `round4/compare-pre-r6.json`): 3,144 byte-identical, none `Internal` on
  either side. No strict request fills a slot, so no request differs. The
  two requests in `fixtures/value-flow/auto-accessors-replacement-define`,
  which V4p-1 deleted, ran with that directory restored from `d7e7067^` for
  the run and removed afterwards, as in V7a.
- **Token sample, 9,962 requests**: not rerun on candidates 5 and 6 (owner ruling
  1, point 5; the owner runs it on the accepted bytes). On candidate 4
  (`r4-release-tsparse`, `318240ea…`), `round3/token-r4-v4d.jsonl` and
  `token-r4-v4e1.jsonl` are byte-identical to the pre-change records
  (`2a053087…`, 9,218 records; `71a76d92…`, 744 records), none `Internal`.
- **Candidates 5 and 6 against candidate 4** on the 31 filling requests
  below (`round4/compare45.py`): all 31 byte-identical, and each the same
  on two runs of each.
- **Programs that fill a slot**, each request run twice on the candidate
  (same bytes every time) and once on the pre-change binary
  (`round1/determinism2.py` for the first review's twelve, and
  `round3/timing-new.py`, outputs `round3/timing-r4.txt` and
  `round3/timing-r4-new.txt`):

  | Program | Request | Candidate 4 (= candidates 5 and 6) | Pre-change |
  | --- | --- | --- | --- |
  | review 2, view | `--sinks a` | `complete`, 0.1 G | `complete`, 0.1 G |
  | review 2, getter | `--sources seen` | `partial`, 1 slot, 0.2 G | `complete`, 0.2 G |
  | review 2, merged callee | `--sources result` | `partial`, 2 slots, 0.2 G | `complete`, 0.2 G |
  | review 2, mixed argument | `--sources out` | `partial`, 256 results, 0.2 G | `complete`, 257, 0.2 G |
  | review 2, marker beside a refused value | `--sinks mix` | `partial`, 3 results, 0.1 G | `complete`, 3, 0.1 G |
  | review 2, key | `--sinks key` | `complete`, 0.2 G | `complete`, 0.2 G |
  | review 2, await | `--sources got` | `partial`, 1 slot, 0.2 G | `complete`, 0.2 G |
  | review 3, method of a refused instance | `--sources seen` | `partial`, 1 slot, 0.1 G | `complete`, 0.1 G |
  | review 3, two full slots in a row | `--sinks mixed` | `partial`, 2 slots, 2 results, 0.3 G | `complete`, 0.2 G |
  | review 3, computed `delete` | `--sinks key` | `complete`, 0.1 G | `complete`, 0.1 G |
  | review 3, computed field | `--sinks payload` | `partial`, 1 slot, 0.1 G | `complete`, 0.1 G |
  | review 3, handler registry, 257 | `--sources e256` | `partial`, 1 slot, 0.4 G | `complete`, 0.3 G |
  | review 3, handler helper, 257 | `--sources this` | `partial`, 1 slot, 0.7 G | `complete`, 0.6 G |
  | same | `--sinks made256` | `partial`, 1 slot, 0.7 G | `complete`, 0.6 G |
  | registry and class, 256 callbacks (`bisect3`) | `--sources u0` | `partial`, 7.6 G, 1.0 s | `complete`, 1.5 G, 0.23 s |
  | same | `--sinks p0` | `partial`, 7.6 G, 1.1 s | `complete`, 1.6 G, 0.26 s |
  | two classes and a registry, 257 (`bisect2`) | `--sources u0` | `partial`, 7 slots, 15.0 G, 2.2 s | `complete`, 3.0 G, 0.53 s |
  | same | `--sinks p0` | `partial`, 7 slots, 15.1 G, 2.4 s | `complete`, 3.0 G, 0.50 s |
  | mixed 1,830 lines, 259 (`stress`) | `--sources u0` | `partial`, 29.3 G, 3.8 s | `partial`, 15.6 G, 2.1 s |

  The class programs cost about five times the pre-change instructions and
  the mixed one about twice: the escape treatment of turned-away instances
  and of their classes' prototypes, which candidate 3 had skipped and the
  third review's first finding requires. On candidate 2, the reviewer
  measured `bisect3` at more than 60 s (stopped at 244 G), `bisect2` at
  232 s and `stress` at 370 s. Sixty-two requests sampled over `stress` and
  over `bisect2` (`round2/sample62.py`) all answered on candidate 3; on
  candidate 4 the same samples were not rerun.

## The corpus root

`module-const` on candidate 6 (`v7b-r6-module-const`, `profile-run.sh`,
600,000 ms, 14,000 MiB, sampling 0, alone, load average about 3.7):
**356.8 G instructions, 65.2 s user, 19.5 s sys, 8.82 GB peak
footprint**, 80.4 s wall. Against V7a's accepted 618 G and 10.37 GB, 42%
fewer instructions and 1.55 GB less. Its reduced answer is byte-identical
to candidate 4's. Candidate 5 measured 331.2 G, 57.1 s user, 11.1 s sys and
8.69 GB, and candidate 4 342.8 G. The 7.7% over candidate 5 is not
attributed by these runs. `module-const` is a `--sinks` request, but the
backward walk from the relays it meets (`deps.getSession(…)`) runs the code
candidate 6 changed, where candidate 6 does less work than candidate 5, not
more; and its run had nearly twice candidate 5's sys time, consistent with
load on the machine. One run (owner ruling 1, point 5) cannot settle it.
The reviewer of candidate 6 measured interleaved runs of candidates 5 and
6: 332 to 338 G for both, with identical output; this document has no run
of its own that repeats that. This is the final result; the counts earlier
candidates gave are in the review sections.

Its answer keeps all 36 results and all 220 unknowns of the recorded one
(`accepted-module-const.json`) and adds eight `too_many_values` unknowns
(identical to candidates 3 and 4). Each is a full slot on
the selected flow, as its witness shows. Every witness starts at the
`gitClient` field store of `defaultGitClient`
(`src/lib/git/route-handlers.ts:192:5`):
- `src/lib/shared/route-resolution.ts:194:3`, the parameter `deps` of
  `resolveProjectOr404`, which every route's dependencies object reaches;
- the deps object is the receiver of `deps.getSession(…)`
  (`src/lib/conversations/route-resolution.ts:73:25`), whose callee read
  carries a full slot's marker, so the call is a relay. Walking back from
  it, through the unknown-key loads of escaped deps objects, reaches full
  slots located at `resolveProjectPath` (`src/lib/projects/resolver.ts:90:1`
  and at the test stubs `src/cli/commands/memory.contract.test.ts:244:5`,
  `src/cli/commands/ticket.contract.test.ts:70:1`,
  `src/lib/memory/route-handlers.test.ts:163:5` and
  `src/lib/tickets/route-handlers.test.ts:99:1`), at
  `resolveAvailableProjectPath` (`src/lib/tickets/route-handlers.test.ts:111:1`)
  and `getSession` (`src/lib/state-store/accessors.ts:87:3`).

No claim is made about the 30 s or 2 GiB limits. The other five roots are
the owner's to run after acceptance. Each may gain `too_many_values`
unknowns for full slots its walk crosses or its relays stand for.

## Receipts

The final source's `git diff -- src` is `.cc/temp/v7b/round4/r6.diff`
(`a8e5affc…`). Every check below ran once, after the last source edit
(owner ruling 1, point 5).

| Check | Result |
| --- | --- |
| format | `vrun-7dc4df80` |
| lint | `vrun-feb52f0a` |
| library root (with both search tests of round 4) | `vrun-de85f28b` |
| `tests/value_flow_*.rs` roots, 40 files with `value_flow_value_limit.rs` | `vrun-38df28a1` |
| `tests/value_flow_cli.rs` alone | `vrun-e96f5548` |
| release build | `vrun-bde51e79`, `b5f811f5…` |
| strict comparison | 3,144 of 3,144 byte-identical (`round4/compare-pre-r6.json`) |
| filling requests against candidate 4 | 31 of 31 the same bytes, and on two runs |
| `module-const` | above |
| counted work | above, "Existing scaling shapes"; `round4/counts-r6.txt` |

After the review's advice, the getter test's assertion became exact (one
alive value at every size). That edit is inside `solve.rs`'s test module
only, so the release binary and every comparison above stand; after it,
lint `vrun-e307eced`, format `vrun-c2f58e36` and the library root
`vrun-81de5456` passed.

The token differential, the runtime oracle and the registry contract test
were not rerun on candidates 5 and 6, by owner ruling 1 (point 5); no CLI
text, flag or registry entry changed in round 4. On candidate 4 they passed
(oracle `vrun-4addabed`, 30 of 30; registry `vrun-1b6fd0cb`).

## Surfaces

The new reason is output, so the change documents it where agents read:
the value-flow guide (`docs/value-flow.md`), the skill
(`plugins/tsparse/skills/tsparse/SKILL.md`, plugin version 0.1.28), the
shared agents block, `COMMANDS.md`, and the registry's value-flow details,
from which `docs/cli-reference.md` is regenerated
(`cargo test --test cli_registry -- --ignored write_reference`). Each says
what a `too_many_values` unknown means, where it is located and what to
do: select a value nearer the point of interest, or read the helper. The
reason is `snake_case`, as every unknown reason is; no flag, exit code or
channel changed. `plugins/codex` is left to the pre-commit hook.

## Review round 1 (2026-11-25)

Seven blocking findings, each fixed and covered by a test that failed on
candidate 1:
1. **Witnesses crossed the cap both ways.** A turned-away value's
   `--sinks` went on past the slot, `--sources` downstream listed
   turned-away origins, and a kept value's `--sinks` was `complete`. Fixed
   by the search rules above.
2. **A call through a full callee lost the reason.** It was a call of
   external code. Fixed by `enter_relay`.
3. **A selected full field could answer `complete`.** Its projection did
   not know the field was full. Fixed by `standing`.
4. **Stores, spreads and `await` named themselves.** Each made a fresh
   unknown at the operation. Fixed by relays.
5. **Under and at the limit, equality was not checked.** Fixed by the
   byte-for-byte fixtures.
6. **The scaling test allowed replay beyond the full slot.** Fixed by the
   counters beyond it.
7. **Views of full slots, and views built after solving.** A view
   answered `complete`, and a view's edges, built after solving, stored a
   turned-away value into a full slot. Fixed by `standing` and by keeping
   the limit on solved slots after solving.

From the advice: lookups through objects that escaped only to the new
reason no longer report `external_code` (`escaped_externally`), and a chain
candidate that is the marker no longer sends the receiver to an
`external_code` unknown; the eleven shapes that allow it run at 32, 64 and
128; the guide and skill say where the unknown is located for slots without
a name. Still as before: a call, read or key whose operand carries another
reason's marker reports that reason, as it did before V7b.

A first version of the relays expanded each relay along every operand and
passed relays found inside up the chain. On the class probe that grew to
more than 6 GiB, and then to more than 60 s on the debug build. The nearest
full slot per operand, cached, took the probe to about 6 s on the debug
build.

Candidate 1, for the record: release `c1-release-tsparse` (`bd5695aa…`),
source `c2.diff`; `module-const` 330.7 G, 80.7 s user, 16.9 s sys, 8.61 GB,
the recorded answer; strict set and token sample byte-identical.

## Review round 2 (2026-11-25)

Eight blocking findings on candidate 2, each fixed in candidate 3 with a
test that failed on candidate 2:
1. **A query could fill a solved slot.** A view's replay through a
   computed-key field's edges gave a 129-value read 257. Fixed: after
   solving, a slot that did not fill never fills.
2. **A getter's receiver could cross a full parameter unnamed**, because the
   accessor edge's identity filter cleared the marker reasons. Fixed: a walk
   names every full slot it passes, in both directions.
3. **One call could hide an independent full slot**: a relay's walk stopped
   at its first unknown. Fixed: relays continue inline and name every full
   slot behind their operands.
4. **A mixed argument restored a refused origin downstream.** Fixed: past a
   full slot, `--sources` lists only origins the root holds.
5. **A marker the slot took was stopped with a refused value.** Fixed: the
   `--sinks` stop and filter count markers.
6. **A computed key on a full receiver reached a false Proxy trap.** Fixed:
   a receiver that is the cap's marker sends no key out, and the marker as a
   key spells no special name.
7. **`await` of a refused promise named the `await`**: the relay traced the
   await's operand, not the `then` probe that met the marker. Fixed: the
   probe slot, and a protocol read's, are relay operands.
8. **Search cost exploded once a slot filled**: relays expanded inside
   relays, 17 deep; one request went from 0.4 s to a 60 s deadline. Fixed:
   no nested walks (`--sources` continues into relay operands, `--sinks`
   walks back from all its relays once), with a counted test of search work
   on that shape.

From the advice:
- A turned-away object's prototype was no longer exposed (assumption 1).
  This removed most of the cost of the review's class programs, but the
  third review showed it lost methods only that prototype reaches, and
  candidate 4 reverted it.
- Keys carrying the marker spell no special name (above).
- The guide and skill say values are counted by where they are created.
- The limit's reason is stated as its cost (above).

Candidate 2, for the record: release `r2-release-tsparse` (`60e091cd…`),
source `round1/r2.diff`; `module-const` 351.8 G, 63.5 s user, 14.3 s sys,
8.68 GB, two new unknowns; strict set and token sample byte-identical.

## Review round 3 (2026-11-25)

Six blocking findings on candidate 3, each fixed in candidate 4 with a
test that failed on candidate 3:
- **Methods of turned-away instances** (two findings): a method on a
  refused instance answered `complete` with nothing, and a class whose only
  instances were turned away never had its methods entered. Candidate 3 did
  not link a turned-away object's prototype to its hubs. Fixed by linking
  it again, as on any escape: assumption 1 fixes the chain, but code past
  the slot may still call through it. The cost comes back with it (the
  class programs above).
- **Two full slots could report a sink neither selected value reaches**:
  each slot was tested against the root's original values. Fixed: a path
  carries the values still alive on it.
- **A computed `delete` invented an external Proxy boundary.** Fixed as
  for reads and stores.
- **A computed field initializer named itself.** Its relay now has the
  construction receiver as operand.
- **The evidence gave two final corpus counts.** The limit section now
  points to "The corpus root", the only final count.

From the advice, not done: a `super(…)` call whose base slot carries the
marker is still a call of external code, and a dynamic `import()` summary
a full slot kept may lose its namespaces in `--sources` downstream; both
are listed in the plan.

Candidate 3, for the record: release `r3-release-tsparse` (`d89bcfe2…`),
source `round2/r3.diff`; `module-const` 354.3 G, 86.9 s user, 23.8 s sys,
8.72 GB under load, the same eight unknowns.

## Review round 4 (2026-11-25)

**Owner ruling 1** (`d824ef58-3a3d-49ca-b945-bcc498b4d33c`, 2026-11-25):
two attempts are granted to close round 4; four rounds have failed, so the
review is bounded from here (charter, "Capability F Part V: review
bound"). The ruling decided:
1. **Fix the witness search's growth** (finding 3): the visited state may
   not be keyed by the exact set of the root's values still alive. Done:
   per node, filter and reasons, the search keeps the union of the alive
   values that have arrived and visits the node again only when the union
   grows (`search::admit`), so work is bounded by slots times root values.
   The scaling test with the reviewer's shape was written first and failed
   on candidate 4 (above). No existing test's answer changed: the library
   root, the value-flow roots and the counted lines are as on candidate 4
   apart from two search counts, two steps lower each, and the 31 filling
   requests give the same bytes.
2. **Correct the evidence on the round-3 tests** (finding 4): done, in
   "Tests".
3. **Record as obligations, not fixed in this run**: a witness reporting
   an unknown only a turned-away root value reaches (finding 1); a class a
   full slot turned away, or a derived class one of whose instances was,
   making `super(…)`, lookups and calls report `external_code` (finding 2
   and the advice); a kept dynamic-import summary losing its namespaces
   downstream (advice). Done, each with its program, in the plan's V7b
   entry.
4. **Fix the surfaces**: the guide and the skill now say that a
   turned-away class, or a derived class one of whose instances was turned
   away, makes `super(…)`, lookups and calls on it report `external_code`;
   the plan's timing sentence gives the measured 2.2 s and 2.4 s.
5. **Checks once after the last source edit**: format, lint, the test
   files touched, the `tests/value_flow_*.rs` roots, the library root, the
   strict comparison and `module-const` on a release build; no token
   differential.
6. **Review scope**: points 1, 2 and 4 and regressions against candidate 4;
   otherwise only a query that answers `complete`, or omits the
   `too_many_values` unknown, where a full slot cut its selected flow.

Candidate 4, for the record: release `r4-release-tsparse` (`318240ea…`),
source `round3/r4.diff`; `module-const` 342.8 G, 61.0 s user, 14.8 s sys,
8.69 GB, the same eight unknowns.

**The second attempt.** The review of candidate 5 found one blocking
problem: past a full slot, `--sources` carried every value the slot held,
not only the root's, so a one-value root reached through several full
readers gathered all their values at a shared binding (1 + 255k values for
k readers, quadratically many stored). Candidate 6 carries only the root's
values that the walk's restriction admits. The test
`a_one_value_search_through_full_slots_carries_only_the_roots_values` was
written first and failed on candidate 5. No answer changed: the library
root, the value-flow roots, the counted lines, the strict set and the 31
filling requests are as on candidate 5. The review's advice, that a
witness through a join can show a path that did not carry its value, is in
the plan's obligations. Candidate 5, for the record: release
`r5-release-tsparse` (`f5f8360c…`), source `round4/r5.diff`;
`module-const` 331.2 G, 57.1 s user, 11.1 s sys, 8.69 GB.
