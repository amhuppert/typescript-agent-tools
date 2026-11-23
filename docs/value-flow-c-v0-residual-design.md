# C-V0g: residual decision after compact nodes

**Retain the compact Graph; select one residual-allocation diagnostic before
another production correction or a demand-discovery prototype.** Neither a
particular eager correction nor affordable demand closure is supported yet.
The next run must distinguish retained facts and graph costs, Solver startup,
and propagation growth on the unchanged first request. It must stop after that
single discriminator, including on an inconclusive result.

This is a proposed next experiment and design assessment, not an implemented
architecture or permission to advance V4. C-V0 remains failed. The operating
envelope is the local macOS/Linux CLI/service, one large project per request,
several worktrees, two services on a 16 GiB machine. No persistent graph/checker
cache, new dependency, reduced universe, type-based runtime dispatch, CLI
change, uncertainty reduction or relaxed limit is proposed.

## Basis and limits of this checkpoint

Reviewed AGENTS, active Alignment, ENVELOPE, Part V of `flow-design.md`, C-V0g
and V4–V8 of `flow-plan.md`, the accepted [C-V0d checkpoint](value-flow-c-v0-design-checkpoint.md),
[C-V0e attribution](value-flow-c-v0e-evidence.md), and
[C-V0f evidence and owner acceptance](value-flow-c-v0f-evidence.md#owner-acceptance-2026-11-01).
Applied the post-implementation-review and Ousterhout review skills. The
implementation basis is accepted C-V0f candidate 1, tree
`ffdcbb8e06a5b179f9297b7be6d40ed13851a98b`. Owner verification covered 84
artifacts, 1,014 production build inputs and 651 checked source/test/fixture
inputs. Its 33 integration roots/library checks, 26 runtime oracle tests and
694 exact CLI comparisons remain credited; none were rerun here.

Raw evidence was read first from `.cc/temp/c-v0/20261101-v0f-01/`:
`diagnostic/observe-target.stderr`, `production/observe-target.stdout`, the
captured storage records and their evidence definitions. C-V0e's raw
`observe-target.stderr` supplies the older broader census. These are different
processes and different sampled extents; they cannot be combined as one memory
trace. No new request, compiler build or profiling campaign ran here.

The unchanged uninstrumented observe-target failed SemanticMemoryLimit after
32.967607546 s, with no answer. Its termination phase and allocation attribution
are unknown. The diagnostic reached `facts.end` and `solve.begin`, not
`solve.end`; that does not distinguish `Solver::new` from propagation or later
finalization. Neither shorter time to failure nor lifetime peak differences
prove speedup or physical saving.

## What remains after the correction

Source anchors below are in `src/project/semantic/value_flow/` unless qualified.

| Category | Actual owner and existing evidence | Consequence |
| --- | --- | --- |
| Removed wide node payload | `graph.rs::Node`, `Graph::node`, `site`, `compare_sites`: 448 to 88 inline bytes; sparse metadata, Unknowns and text pool included in C-V0f accounting. At 3,968 files, 4,834,038 nodes/capacity 8,388,608, new total 934,986,581 versus old node vector alone 3,758,096,384 bytes. | At least 75.12% nominal reduction at matching counts. Retain it. This category no longer justifies another speculative compaction; physical benefit remains unmeasured. |
| Per-slot containers | `Graph::node` still pushes incoming/outgoing Vec headers and a BTreeSet header for every node, including Internal nodes. C-V0e recorded three outer capacities of 8,388,608 at 24 bytes each. | 603,979,776 nominal capacity bytes at that historical boundary, excluding adjacency and set allocations. Internal does not mean dispensable: selection, transfers and effects use these slots. |
| Edges and adjacency | `Graph::transfer` owns filtered-edge deduplication, parallel map and replay. C-V0e: 1,051,522 edges, capacity 2,097,152 × 232 = 486,539,264 bytes; adjacency payload capacity 6,938,920 × 8 = 55,511,360. | Wide witnesses and nested strings remain; no residual physical attribution or lossless cheaper representation has been demonstrated. |
| Syntax-derived facts and templates | `Facts::collect/file/properties`: all searched files in display order, every non-erased walked node gets a slot. `expressions`, bindings, members, uses persist alongside Graph. C-V0e: 3,644,916 expression entries, capacity 3,670,016, inline entry 32; 137,782 bindings/use keys; 246,977 members. Calls/properties/functions have 307,956/293,188/50,085 entries; their vector capacities alone total 210,239,488 bytes. | These historical counts establish substantial non-node work, not current completed counts. Hash buckets, nested argument/parameter/key/location storage and retained map payloads are not fully accounted. Releasing file syntax does not free these products. |
| Values and solver indexes | `Graph::include` deduplicates `(slot, origin)` and queues arrivals. C-V0e already has 1,066,843 memberships and pending arrivals during collection. `Solver::new` builds dependency maps from collected vectors, resolves keys, initializes static definitions and registers calls, which can dispatch immediately. | Collection already allocates values; startup is not merely an index build. BTree allocations, cloned replay sets, generated fields/edges, lookup watches, dispatch/escape sets and work queues may grow substantially. No final solution count or attributed solver allocation is captured. |
| Loaded-project floor | C-V0f diagnostic load: 9.125652383 s, RSS 2,116,853,760 and footprint 1,987,928,064 bytes. Source text/bindings and semantic loading survive the request. C-V0e sampled retained syntax counts were zero after release. | Demand does not remove project loading. Zero sampled syntax is not proof of zero transient syntax cost. No uninstrumented loaded baseline exists. |
| Residual before solving | C-V0f final sampled file boundary: 5,248 files, 7,228,152 nodes, 1,608,220 edges, nominal node representation 1,020,515,037; RSS 5,060,796,416, footprint 4,901,228,544. | Same diagnostic RSS delta is 2,943,942,656 bytes (about 2.74 GiB) before facts completion. Therefore solver-only improvement cannot by itself establish fit from this evidence. This is a perturbed current sample, not production peak growth or a gate measurement. |
| Search and public reconstruction | `search.rs::search` walks filtered edges in either direction, orders by Graph sites, reconstructs results/unknown witnesses. Root mapping in `semantic/value_flow.rs` follows solve. | Search was not reached by the diagnostic. Its allocations and remaining V6 pairing must not be budgeted as zero. |

C-V0f did not recapture the whole C-V0e census at completion. Applying older
counts to the new Node size yields only a hypothetical layout calculation.
Subtracting nominal categories from RSS would not identify the remainder:
allocator slack, resident/compressed pages, other live owners and instrumentation
differ. The pre-solve delta and unmeasured solve growth are separate problems.

## Reassessment of the two designs

Eager collection retains a useful deep boundary: Facts owns syntax meaning,
Graph owns identities/storage, Solver owns runtime dispatch and closure, and
Search owns witnesses. The public operation does not coordinate these details.
C-V0f is an implementation correction within this boundary; it does not rescue
the eager design's envelope claim. There is positive evidence of several large
residual categories, but none yet identifies a bounded correction sufficient
to make measured-plus-projected costs plausible. Removing Internal slots or
changing all sets now would be another unproved optimization chain.

Demand expansion could avoid both irrelevant fact materialization and irrelevant
solution work. It adds a completeness protocol across the very boundary eager
collection currently makes simple. Ousterhout's information-hiding criterion
requires one owner for admission/closure, not discovery tests scattered through
every caller. The global effect envelope makes the hoped-for locality especially
uncertain. Prefer the diagnostic below over adding this protocol on an assumed
sparse import neighborhood.

### Concrete fallback boundary, if subsequently justified

The smallest expansion unit that can reuse the current emitter intact is **one
searched file**, including its callable/class bodies. `Facts::file` allocates
all runtime slots before connecting syntax; `properties` resolves pending
metadata before syntax release. A function-body unit would first require
splitting declaration shells, captures, initializers and body transfers. That
is a different, larger design and is not smuggled into this fallback.

A request-local discovery table, owned beside Facts, would enumerate **every
admitted searched file**, using the existing searched-file predicate, Source,
binder identities, final-tree traversal, erasure and exact-name owners. Records
would contain file/span/role identities, canonical binding reads and writes,
exports, declarations, and candidate operation sites. Keep reverse postings
from bindings to both producers and consumers; keep conservative buckets for
property operations, calls/constructions, conversions/iterations, external and
unsupported effects. A site whose runtime relationship cannot be statically
excluded goes into the appropriate universe-wide bucket. Uncertainty must
broaden discovery, never remove a candidate.

This requires a full syntax scan before pruning: at least O(total admitted
syntax + postings), plus the loaded project. The current binder occurrence
index supplies lexical aliases, not property receiver targets or all implicit
calls. Reuse it but do not claim it supplies the missing discovery index.
Obtaining exact semantic descriptors may require the same Source metadata work
as Facts. Expanded files are then reparsed unless syntax is retained; retention
adds another cost and is not this proposal. No bytes/file, build time, posting
count or sparse closure has been measured. A lightweight scan that duplicates
Facts' semantic classifications is unacceptable: a future implementation must
factor emission/discovery under that owner, or conservatively flag the whole
file. This is an explicit migration cost, not a free preliminary pass.

Expansion means materializing the file once through Facts, with obligations
queued for every newly relevant relationship. Both query directions need
operand producers to decide runtime transfers; sinks additionally need all
potential consumers. The selected file and binder producers/consumers seed the
queue, not its outbound import closure. For each active dependency:

| Relationship | Required conservative discovery obligation |
| --- | --- |
| Lexical binding/alias/capture | All defining and using files of the canonical binder identity, including reverse importers, global-script writers and closure captures; ambiguous identities retain every candidate. |
| Field/elements, unknown or computed key | All possible writer and reader files, definitions and key-expression producers. Without an exclusion proved by runtime ownership, scan/expand the entire property bucket. Exact text, symbols and private class identity stay distinct; dynamic public keys cannot reach private storage. |
| Calls, returned functions/classes | All possible callers and callee-value producers, plus arguments, actual receivers, returns and construction results; unresolved dispatch expands the call/construction bucket. Binding names or asserted types cannot exclude runtime targets. Returning a callable/class can create new dependencies after the first pass. |
| Prototypes, accessors, initialization | Include heritage/prototype-link producers, descriptor definitions and stores, lexical super home and actual receiver producers separately. Getter/setter dispatch, constructor replacements and private stamping go through existing Solver owners. |
| Implicit operations | Conversion hooks, ArraySetLength conversion, tagged calls, spread iteration, delete operand effects and optional-reference boundaries participate even without a CallExpression. Unknown eligibility forces the containing file to expand. |
| Escape/effect/export | Expand every file that might contribute a located effect and every dependency needed to determine that effect; exports need container fields/elements, function returns and class results transitively. Never decide an export is uncalled before all potential incoming callers are exhausted. |

There is a sound, deliberately costly completeness backstop: if a descriptor
cannot exclude a relationship, expand every file in its bucket; if the bucket
cannot be classified without transfer semantics, expand all remaining files.
This yields the eager examined universe, not an incomplete successful answer.
Excluding a file requires proof that none of its transfers, effects, declarations
or candidates can alter the query, its unknown set, or a dispatch/absence
classification used by it. A wholly unused pure literal file can plausibly be
excluded; a file containing an unrelated external call generally cannot.

### Why effects may defeat this fallback

`Graph::effect/effects/enveloped` and `Search::search` implicitly join every
runtime slot to **all** located effects in both directions. Selection views
are excluded, but their runtime constituents are not. `Solver::propagate`
uses a nonempty envelope to enable conversions and to `enter_external` for
every examined call; `cross` propagates escaped objects and functions. Thus
an omitted call in an unrelated file can omit a publicly reported unknown,
and omitting its receiver/arguments can omit escapes and callbacks. A synthetic
catch-all unknown would change exact current output and is not permitted.

The discovery table must therefore retain every effect candidate and expand
its producer dependencies, including dormant-body sites the eager collector
examines. It cannot interpret runtime reachability more narrowly than the
current owners. A syntactic effect site is not always enough: external-call,
getter, receiver and conversion effects can depend on solved values. If all
such sites require full files, the closure can approach the full universe and
cost more than eager collection. Existing captures establish neither the
fraction nor affordable indexing. A later V5 refinement cannot be assumed here.

### Registration, identity and closure obligations

Appending Facts vectors after `Solver::new` is unsound: its properties,
initializations, iterations, functions, runtime keys and heritage indexes are
built once. A future demand implementation needs one Solver-owned operation
that registers a completed file batch before normal propagation resumes:
install all watches, then replay already-present values and definition changes,
then drain queued work. `register_call` already combines watch installation
with replay, and `registered_conversions`, `public_changes`, `into_unknowns`
and prototype lookup watches demonstrate narrower existing mechanisms to reuse.
They are not a general registration API. Newly registered functions must also
revisit existing callee values; new properties/keys/initializations must see
old receivers; new effects must revisit earlier conversions/calls. Register
class/definition metadata before dispatch can observe incomplete shapes.

The discovery owner alone decides whether a batch is complete and whether
another file is required; Solver alone decides transfer and late dispatch.
Do not build a general incremental framework. For an initial correctness-only
prototype, reconstructing and re-solving the accumulated files in canonical
order between rounds is a simpler reference, but its repeated work cannot be
presented as the viable resource design.

Stable syntax identities should be `(file display rank, exact span, semantic
role, local ordinal)`; generated storage identities include canonical owner,
exact Key/private class identity and operation role. Graph keeps compact dense
IDs behind this mapping. No syntax pointer survives release. Merely assigning
IDs in discovery order is insufficient: tie-breaking and equal-site witness
order can change. Before promotion, canonical batch/replay order and generated
identity ordering must reproduce eager tie order, including equal-site edges;
shuffle-order differential tests are required. Exact byte-compatible witness
ordering is an open implementation proof, not satisfied by sorted results.
Keep Graph's compact reconstruction and public Site/Unknown fields intact.

Close all discovery and registration queues together with value, lookup,
public-change and escape queues. Only then compute the existing in-project
export closure and uncalled classification. If classification inputs still have
unexpanded candidates, expand and resume first; never insert an uncalled unknown
and later retract it. Inject external entries only after that barrier, using the
current pseudo-origin invariant, then propagate. Run `finish_keys`,
`finish_descriptors` and the `finish_references` loop only after their incoming
possibilities are closed. New work from a finalizer reopens the appropriate
queues; absence cannot be final while discovery remains. Unknown keys,
getter-only rejection and nullish/private absence are especially sensitive.
The easiest sound initial implementation may have to finish the entire global
closure before these barriers, eliminating most hoped-for saving.

Parse/binding/I/O, exact-name, depth, watchdog, supersession and internal failures
remain distinct whole-query failures. An unclassified discovery record expands
or fails; it never becomes an empty set or a replacement unsupported unknown.
Existing genuinely unsupported forms retain their located reasons. No partial
closure is returned as a successful complete or partial answer.

## The selected next experiment: one bounded residual census

**Discriminator:** is the remaining cost concentrated in an identifiable
owner-local retained representation/startup category, or does actual propagation
produce enough new memberships/dynamic constraints that avoiding materialization
needs a separate closure prototype? Also measure the pre-solve floor; a solver
answer alone cannot explain away the already observed pre-solve excess.

This is the smallest missing diagnostic, not a request to repeat the known
uninstrumented failure. Scope a separate run as follows:

1. Bind the accepted current source and all build inputs; save exact bytes for
   temporary instrumentation. Keep historical artifacts immutable. Build one
   throwaway diagnostic image through the registered build command, recording
   its patch, toolchain, inputs and executable hash; restore production bytes
   before runtime. No new uninstrumented release build or baseline rerun is
   necessary for this discriminator.
2. Execute **one** unchanged `observe-target` from the frozen manifest, normal
   limits and existing PID-matched 90-second kill/reap capture. No other roots,
   concurrent builds/verifiers, sampling subprocess or larger-limit retry.
3. Capture current RSS and footprint at load end, facts end, Solver startup
   begin/end and each existing solve/finalization phase boundary. Separate
   startup sub-boundaries after dependency-index construction, runtime-key
   resolution, static initialization and call registration: these last three
   can already generate graph work. Use one monotonic request timeline.
4. At facts end and startup end, record lengths/capacities and nominal payload
   accounting for Facts maps; Graph nodes/metadata/pool; edges/adjacency/parallel
   index; calls/properties/functions and nested payloads; values/pending; storage,
   descriptors and runtime-key/reference maps; Solver dependency/watch/dedup
   collections. Report BTree/table backing estimates separately with their
   accounting basis, never as physical attribution. Include retained Source
   syntax counts. Do not silently omit an unaccounted category.
5. During solve maintain temporary O(1) counters at owner insertion points for
   admitted memberships, edges, nodes, explicit/implicit calls, fields, effects,
   successful dispatches and lookup replay. Include insertion counts versus
   live counts and peak queue lengths. Emit at most 16 progress snapshots at
   geometrically increasing work counts (2^16, 2^17, …), plus at most 16 boundary
   records. Progress snapshots read counters/capacities and process memory;
   they must not walk every value set. Full retained-size scans run only at
   facts end and startup end, with their elapsed overhead separately recorded.
   A missing end snapshot is an explicit censored interval, not zero growth.
6. Produce a table separating pre-solve retained state, indexes created at
   startup, graph growth during startup and later propagation. Preserve raw
   stdout/stderr, all records, environment/load, wait4 and timeout status.
   Verify exact source/test/fixture restoration and artifact preservation.
   Stop; do not implement a correction inside this diagnostic run.

For the diagnostic's own correctness, compare counter totals with direct
container enumeration on small supported fixtures and prove that enabling it
leaves final public outputs unchanged. Use explicit single-file registered test
roots for any instrumentation behavior changes. No new product telemetry or
allocator framework is warranted. If counters/scans perturb completion or a
phase ends before a record can be written, report the limitation; the run is
still bounded and cannot justify a production fix by itself.

**Decision rule for its report:** recommend a bounded eager correction only if
an identified removable category has a conservative byte/work bound large
enough to cover the observed excess, with other categories and later-feature
projection left explicit. A large vector alone is not proof that it can be
removed. If startup/propagation growth dominates and no such correction is
supported, scope the file-closure prototype above next, starting with small
adversarial equality proofs and then an upfront-index/mandatory-closure census.
If measurements leave the attribution unresolved, stop with that specific gap;
no automatic second build, repeated campaign, finer unit or optimization chain.
Neither outcome certifies a fit; nominal totals cannot pass a physical gate.

A future demand prototype's falsifiable premise is: after charging the complete
universe scan/index and mandatory effect/export closure, enough facts and
solution work remain unexpanded to offset that new cost and make the fixed
budget plausible. If its conservative bucket closure is the universe, if its
index duplicates the avoided graph cost, if exclusion requires types as runtime
targets, or if finalization needs unregistered facts, reject that prototype.
No favorable closure fraction is assumed or assigned an arbitrary acceptance
percentage. A later resource claim requires measured cost plus projection.

## Small adversarial proof matrix for a future scheduling change

These are final-query obligations drawn from current supported semantics, not
new fixtures or tests executed here. Compare both sources and sinks, complete
Site/Unknown records and witnesses against current eager behavior; use pinned
TypeScript-emitted runtime fixtures as lower-bound semantic evidence where
applicable. Equality alone cannot establish semantic correctness.

| Case | Failure it must detect / existing proof family |
| --- | --- |
| A reverse importer calls a selected exported parameter; a third file aliases and writes its object field | Missing incoming callers/writers; `value_flow_selection`, `value_flow_mixed_dispatch`. Include a same-shaped idle target that must not dispatch. |
| Late computed string/symbol key and dynamic public store beside private storage | Missing key producer or unsound key merging; runtime-key/private tests. Preserve exact Unicode, empty/absent keys and provenance fields (`value_flow_provenance`). |
| Moved super method, inherited getter/setter, constructor returning a replacement receiver | Confusing lookup owner with actual receiver, or missing descriptor replay; super/RegExp/class coverage. Include setter arriving after an attempted data store. |
| Returned closure/class in exported nested object/array, with a caller in the last discovered file | Premature uncalled classification, missing return/container closure; calls, classes, exports and escapes. Pair with truly uncalled export control. |
| Unrelated external call, escaped callback/object, late effect enabling conversion | Dropped global unknown, external entry or implicit call; unknowns, conversions, ArraySetLength. Preserve every located reason, not merely partial status. |
| Empty/nullish optional chain, delete key conversion and deferred getter-only/private rejection | Premature absence/finalization or invented getter invocation; delete/private/descriptor tests, including late receiver arrival. |
| Same-span generated nodes and shuffled discovery order; mutual recursion | Unstable IDs/witness ties or nontermination; compare exact output across schedules and direct/service. |
| Parse/I/O/depth/resource failure in an otherwise unexpanded file | Hidden failure or truncated success. Exercise just-under/at/over any introduced internal bound and a long flat shallow input; preserve existing refusal kinds. |

## Migration and remaining gates

The selected diagnostic changes no production architecture. No cleanup beyond
current plan/inventory alignment is justified. A future demand migration is high
risk at registration and negative classification barriers; keep an eager
reference on small fixtures until equality and runtime coverage pass. Do not
add a public switch or retain two production engines. Moving to finer units
requires a fresh bounded decision if whole-file closure fails; it is not an
implicit extension of this proposal.

V4 remains gated by **all six** frozen roots: observe-target, gateway-returns,
predicate-mode, factory-deps, class-returns and module-const. C-V0 keeps ≤30 s
direct and ≤2 GiB measured-plus-projected request memory above the same loaded
process, with RSS/footprint reported distinctly. A favorable first root is only
permission to resume the staged gate, never a pass. V4/V5 site counts and
measured propagation-cost projection remain required; demand would also need
to charge discovery/registration for those forms. V5 cannot narrow the present
effect contract incidentally. V6 call/return pairing remains unimplemented by
this checkpoint and must survive any canonical identity change. V7/C-V1 still
owe full root/direction measurements and justified entry/edge limits; V8 still
owes display/service/refresh/distribution proof. C-N1/F, BackendModelInfo and the
2,471,798,784-byte final settled-footprint obligation remain open.

## Delivery status

Documentation/read-only analysis has no changed behavior to pin, so no test-first
loop or semantic rerun was appropriate. Format is the engine check. Only this
proposal and current plan/inventory links change; production/test/fixture bytes
and old indexed evidence are preserved. The preservation manifest and check
are under `.cc/temp/c-v0/20261101-v0g-01/`. Sole engine Astra xhigh review remains
pending at submission; no additional agent, commit, merge or release is claimed.
Completion certifies this residual design decision only.

Registered full format passed: `vrun-2e1ec380-1a6e-47c3-87d2-08ab25d3968e`.
The read-only preservation check verified 6,149 source/test/fixture and historical
C-V0 artifact files with zero mismatches. Separate checks against C-V0f's
accepted manifests verified all 1,014 production build inputs and all 651
checked inputs unchanged. These checks establish byte preservation, not a new
semantic or resource pass.

## Owner acceptance and diagnostic scope (2026-11-01)

Run `run-f958699f-9cc6-4809-8b40-9bdea2c04d86` accepted candidate 1,
tree `f6681c1e79b0ef15e9d9c70f1f78b81a93141590`, with format and full sole
Astra xhigh review passed. The owner verified the delivered documents against
that tree, 6,149 preserved inputs, 1,014 production build inputs and 651 checked
inputs. Acceptance selects the bounded residual diagnostic, not a new
production architecture or a passing C-V0 gate.

Keep that diagnostic proportionate: retain the proposed boundary/progress caps,
use existing owners and directly observable lengths/capacities, and label
unaccounted categories rather than building an exhaustive allocator model.
Validate temporary counters and output preservation on small existing fixtures.
One diagnostic build and one frozen-corpus capture suffice; an inconclusive
result ends the task with its precise gap. No production optimization follows
inside that run. V4 stays gated.
