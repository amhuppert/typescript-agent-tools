# C-V0k: boundary prerequisite before demand construction

**Proposal for owner decision; not an approved sequencing amendment.** Retain
C-V0f. Recommend extracting a bounded boundary-refinement prerequisite from V5
before building a dependency-directed fact scheduler. Do not build that scheduler
against the V1 all-slots envelope, and do not claim that boundary refinement
alone repairs fact memory. The concrete decision is whether to permit the
prerequisite below before C-V0 passes, with explicitly changed uncertainty
expectations. If permission is withheld, retain production and the failed gate;
neither another coarse scan nor V4 follows automatically.

This checkpoint applies the Ousterhout and post-implementation-review skills to
the local, request-local CLI/service envelope: thousands of searched files, two
services on a 16 GiB machine, no persistent semantic cache. It retains the deep
Facts/Graph/Solver/Search boundaries. A scheduler earns its added completeness
protocol only by avoiding materialization after paying for complete discovery.
This document is source analysis, not feasibility or performance evidence.

## Evidence and the actual dependency

[Residual design](value-flow-c-v0-residual-design.md), [C-V0h](value-flow-c-v0h-evidence.md),
[C-V0i](value-flow-c-v0i-evidence.md) and [C-V0j](value-flow-c-v0j-evidence.md)
remain historical records. Accepted C-V0f reduced nominal node representation
by at least 75.12%; production observe-target still failed SemanticMemoryLimit
at 32.967607546 s. C-V0h facts alone added 2.557 GiB RSS above its loaded baseline,
before startup/propagation. Its full solution and search were never measured.
C-V0j candidate 2, tree `b66b5748225e57beb7966ebb8f77569549027914`, is accepted
for reporting repair, complete census and structural rejection only: historical
query-limit settings were not recorded. Its closure retains 5,160/5,325 files,
all isolated edges/bindings/templates and 99.9676% of isolated nodes, paying an
extra full scan with transient emission. This rejects that policy, not all
demand strategies, nor even every possible file-level policy.

Source anchors below are under `src/project/semantic/`:

| Owner | Actual dependency |
| --- | --- |
| `value_flow.rs:121–122` | Calls `Facts::collect` and `solve` before constructing the graph root; selection alone currently cannot suppress facts. |
| `value_flow/facts.rs::collect/file/properties` | Visits all searched files in display order. `file` allocates a slot and expression-map entry for every non-erased walked node before transfers. `properties` finishes Source-dependent metadata before syntax release. `default_exports` and undefined-binding uses finalize across files. This unconditional allocation is the fact-memory coupling, independent of precision in Solve. |
| `value_flow/graph.rs::effect/enveloped/effects` (1563 onward) | Explicitly labels the all-runtime-slot relation a V1 approximation to narrow in V5. Selection views are excluded; generated runtime fields are not. Located effects remain individual unknown terminals. |
| `value_flow/solve.rs::propagate` (506–542) | A nonempty envelope enables every conversion and external entry for every examined call. `enter_external` itself adds an effect; `cross` adds effects for escaped objects while entering escaped functions. Thus an unrelated deferred site can create additional call/escape unknowns elsewhere. |
| `value_flow/solve.rs::reference_required/finish_references` | The envelope supplies non-nullish alternatives and possible external Proxy deletion. Removing only the Search join leaves different solving semantics; removing the solver checks without scoped replacement loses behavior. |
| `value_flow/solve.rs::new/register_call/solve` | Startup indexes all templates, resolves keys, installs static definitions, then registers calls with replay. After propagation, export closure and uncalled classification precede external-entry injection and key/descriptor/reference finalization. Appending facts without extending these indexes/replaying old values is unsound. |
| `value_flow/search.rs::search` (22–24, 86–92) | First reached runtime slot adds every located effect in either direction, with an escape witness. Global output equality therefore requires all effect-producing dependencies even when they cannot carry the selected value. |

Three contracts must remain distinct:

1. **Final semantics:** [Part V](flow-design.md#part-v-conservative-value-relationships)
   requires all may-origins/destinations and reached uncertainty, with exact
   identities, `(reason, location)` unknowns and witnesses. Its external-boundary
   table specifies escaped objects, callbacks, uncalled exports and external
   entries; it does not require every unrelated unknown in every answer.
   Whole searched-universe coverage and whole-query failures remain required.
2. **Temporary conservatism:** the current design status expressly says one
   deferred site makes every answer partial and V3–V5 narrow it. The global
   envelope compensates for missing writes/capture/callback modeling. It is
   sound extra uncertainty, not proof of a real relationship between all slots.
   Removing it requires replacing every relied-on effect, not filtering output.
3. **Experiment equality:** C-V0h/i/j compared exact outputs against C-V0f to
   certify diagnostics/avoidance without semantic change. Those obligations
   remain true for those experiments. They are not a perpetual final precision
   requirement. A new approved boundary slice needs explicit semantic expected
   results; unchanged cases still require equality. Historical fixtures/captures
   must not be rewritten to make the earlier experiments appear more precise.

The sequence is currently C-V0 → V4 → V5
([plan](flow-plan.md#checkpoint-c-v0-envelope-gate-after-the-first-dynamic-constraints)).
Demand need not logically require V5: preserving the global approximation is
possible, but forces broad effect discovery and often emission. Conversely,
localization cannot remove `Facts::file` allocations. These are two dependencies,
not a circular proof that completing V5 will pass C-V0.

## Credible alternatives

| Path | Mechanism and assessment |
| --- | --- |
| Keep eager collection; compact adjacency storage | Replace per-node incoming/outgoing Vec headers with head indexes and per-edge links behind Graph, preserving traversal order, replay and edge filters. C-V0h identifies 402,653,184 bytes of outer headers plus 86,062,400 inner capacity bytes; replacement indexes/links still cost space. Even deleting that entire nominal category would not cover the 0.557 GiB facts excess, let alone startup, propagation, search or V4/V5. This is a plausible local storage improvement, not a justified envelope recovery plan; do not select another compaction chain on nominal arithmetic. |
| Dependency-directed construction with complete cheap discovery | Avoid creating expression slots, edges, values and templates for excluded units. Can address facts memory as well as solve growth, unlike precision alone. Requires a new discovery/emission split and complete reverse dependencies; the existing binder is insufficient for heap/implicit-call relationships. C-V0i's emitter-per-file scan is expressly disallowed as the cheap discovery implementation. Viability is unmeasured. |
| Extract minimal boundary prerequisite, then reconsider demand admission | Makes uncertainty domains explicit once, in the existing owners, before a scheduler has to reproduce the global approximation. Adds useful final-contract behavior even if demand remains uneconomic. Selected recommendation for owner approval; it is not permission to implement all V5 or start V4. |

## Proposed prerequisite and its proof boundary

The smallest next implementation slice is **scoped ordinary external-call
escape**, on the eager collector, with the existing global fallback retained.
One Solver-owned operation must handle an external call's result entry,
argument/actual-receiver escapes, transitive storage/return/prototype escapes,
and callback parameter/receiver entries, including writes through captured
bindings. Reuse `external_entry`, dispatch, storage lookup and `cross`; do not
introduce a second interpreter. Facts classifies syntax and boundary sites;
Graph stores scoped unknown relations; Search follows those relations and the
remaining global envelope. Solver decides whether a boundary's affected domain
is closed. A bare call result is never its entire effect domain.

Start with ordinary synchronous calls and the already-supported storage and
callable forms. A scope includes externally writable shared bindings, escaped
heap storage and reachable callback captures. Escaped callbacks execute their
existing body constraints with unknown inputs; their transitive callees and
writes cannot be omitted. Unknown receivers/keys/targets broaden the scope.
If a complete affected domain cannot be established, keep the original located
global effect for that site. Do not infer purity from a type or a missing call.
A discovered global effect retains the old global behavior, including solver
activation, rather than becoming a synthetic summary at the selected root.

Unsupported V4 syntax does **not inherently require** universe-wide unknowns:
a JSON value has no executable callbacks; a deferred value result can be local
if all writes and implicit calls are accounted for. But current async/generator
handling (`facts.rs:1591`), binding patterns (`1616`), side-effect imports and
the catch-all (`2910–2940`) do not establish those bounds. Patterns can invoke
getters/iterators/defaults, await can call thenables, module initialization can
write globals, and exception/control effects can expose other transfers.
Keep those sites global in this slice. Direct eval/with or unresolved callback
capture domains also require a conservative global fallback until a narrower
sound domain is proved. This proposal does not assert that the remaining global
sites will be rare enough for demand to help the corpus.

**Acceptance for a separately authorized implementation:** use red-green
end-to-end tests in one new focused test file before changing behavior. An
unrelated local literal must stay complete beside a bounded external call;
its actual result, escaped object fields, callback parameters and captured
writes must remain partial with the call's exact location/witness. Cover both
directions, ignored call results, aliases/reverse writers, nested containers,
function-owned storage, late receiver/key/target arrivals, callback returns,
private/public key separation and multiple escape locations. Include a deferred
V4 operation and an unresolved capture case that keep global uncertainty.
Test external globals and an uncalled exported container of callbacks so the
locality example cannot hide them. Preserve parse/binding/I/O/resource failures
in unrelated files. Check library and direct/service final answers, not only
scope membership. Use existing pinned-compiler/runtime evidence where applicable;
new oracle expectations must follow Part V, not C-V0f's accidental uncertainty.
No such tests or captures run in C-V0k.

**Bounded stop:** implement only that ordinary-call slice; if its domain cannot
be closed using existing binding/storage/call owners without implementing V4
or a general effect interpreter, stop and return the counterexample to the
owner. Do not silently widen the slice or remove global fallback. At its end,
review semantic proof before authorizing demand construction. No automatic
corpus campaign or performance pass follows, even if all tests pass.

## Subsequent demand architecture, conditional on a separate selection

This is the concrete cost mechanism the prerequisite would enable, not an
approved finer-unit experiment. Use callable bodies and module-initialization
regions as units, with declaration/class shells independently available.
Nested functions' captures, parameter defaults, computed names, heritage and
initializers belong to explicit dependencies, not whichever body happens to be
requested first. If shell/body separation cannot be proved, coarsen that unit.

Facts owns one complete syntax discovery pass and the shared classification
used by emission. Retain only unit spans/roles, canonical binding read/write
postings, declaration/export shells and conservative operation/effect candidate
postings. Reuse Source, final-tree traversal, erasure, exact property-name and
binder owners. Do not allocate a Graph, expressions map, memberships, transfer
edges or executable template per scanned expression. Release syntax per file;
charge reparsing on later admission. Discovery remains O(all searched syntax
plus postings), with real memory for the index and transient Source. A postings
index that reproduces every transfer is eager emission under another name.

One request-local admission owner beside Facts hides closure from the public
operation. Seed selection and required shells; in **both** directions include
operand producers, reverse callers/writers, alias/capture dependencies and
potential consumers needed to establish dispatch/absence. Heap accesses require
candidate readers/writers, key producers, prototype/descriptor definitions and
actual receivers. Returned callables/classes and implicit conversion/iteration
calls reopen obligations. Exact symbols/private-class identities stay distinct;
unresolved public keys or targets admit whole relevant buckets. A global
boundary admits every potentially affected unit and its dependencies; if that
cannot be bounded cheaply, admit the entire universe. All uncalled-export
classification inputs, including reverse callers and nested export storage,
must close even when disconnected from the selected slot. Do not declare an
export uncalled merely because its callers have not been admitted.

Solver owns one atomic batch-registration operation: install shells, definitions
and all dependency watches before dispatch; replay old values against new
functions/keys/properties/receivers and new values against old watches; then drain
work. Stable identities are file/display rank, exact span, semantic role and
ordinal, with generated storage keyed by canonical owner and exact key. Dense
Graph IDs stay private. Preserve deterministic equal-site witness ties across
batch orders; sorting rendered results alone is insufficient.

Finalization requires joint quiescence of admission, registration, propagation,
lookup, public-change and escape queues. Only then classify exports and inject
external entries using the existing pseudo-origin rule. Key/descriptor/reference
absence finalizers must reopen dependencies when they create work; no irreversible
absence or uncalled decision while candidate producers remain. Failures from
complete discovery of any searched file remain whole-query failures, even for
units never emitted. Resource exhaustion is never a partial closure answer.

A later implementation must prove shuffled-admission equivalence to the approved
**refined eager** semantics, including all unknown locations/witnesses and global
fallback cases. Its first bounded acceptance must charge discovery, emitted facts,
registration and solve together and demonstrate material avoided emission; if
closure again includes essentially all weighted facts or the index replicates
them, stop that candidate. No fit percentage or projected speedup is asserted.
All six frozen roots still owe measured plus projected ≤30 s direct and ≤2 GiB
request delta; projection, search, loading and finalization are not free.

## Disposition

Owner decision requested through this reviewable proposal: **permit the bounded
ordinary external-call boundary prerequisite before C-V0, accepting explicitly
proved reductions of V1 uncertainty while retaining global fallback and all final
semantics?** This delegated context does not ask the user or adopt the amendment.
V4 stays gated; remaining V5, V6–V8/D, V7/C-V1, C-N1/F, BackendModelInfo and the
2,471,798,784-byte settled-footprint obligation remain unchanged. C-V0 is failed.
Only this proposal and plan/inventory status links change. No implementation,
test/fixture edit, compiler capture, build, corpus request, diagnostic, cache,
public switch, commit, merge or release occurred. Sole Astra xhigh engine review
is pending; submit and stop.


## Owner acceptance and bounded prerequisite (2026-11-01)

Run `run-c3f5c3e8-bb4e-465c-b7bd-e3cabebbca99` accepted candidate 1,
tree `d7d6cfe4136409d80ef9e24035863bd61b33b87b`, with full sole Astra
xhigh review and format passed. The owner verified all three delivered
documents against that tree. This status and decision postdate review.

Within the authorized Capability F redesign, the owner selects the proposed
bounded ordinary external-call prerequisite for the next increment, C-V0l.
Extract this part of V5 before retrying C-V0; retain the rest of V5 after V4.
This is an explicit internal sequencing adjustment, not a waiver of the
C-V0 gate or authority to start V4. The final Part V contract already requires
reached uncertainty; its temporary V1 all-slot approximation may narrow only
with end-to-end proof of the complete affected domain and retained global
fallback. Historical diagnostic equality obligations remain historical.

Implement only the prerequisite and its proof/stop boundary above. No demand
scheduler, corpus measurement or further optimization is selected. If existing
owners cannot close the domain without V4 or a general effect interpreter,
return the concrete counterexample and stop this slice. Boundary precision
alone does not establish memory recovery. All six C-V0 measured/projected
limits, V4 gating and remaining final obligations stay unchanged.

### C-V0l: review corrections implemented; sole review pending

The first sole review identified omitted script function bindings and lost
inherited lookup unknowns. Corrections use retained declaring scopes and a
shared exact/dynamic unknown-read operation. Focused, affected regression and
oracle/runtime checks pass; correction receipts are tracked in the evidence.
The existing CLI deadline is preserved; gates remain unchanged.

Owner answer `a6b6777d-73d4-4add-a619-c2fd802bf7e2` supersedes the premature
stop disposition. The shared-prototype runtime counterexample remains pinned.
The implementation closes ordinary boundaries through retained external state,
storage/entry/captures and shared-prototype property/iteration/membership
consumers, including late arrivals. Unclosed domains retain the original global
fallback and solver activation. Focused red/green, all value-flow integration
roots, library tests and bounded dynamic-oracle roots pass; sole Astra xhigh
engine review remains pending. See
[value-flow-c-v0l-evidence.md](value-flow-c-v0l-evidence.md) for admitted limits,
receipts, changed expectations and checked bytes. C-V0 remains failed, V4 gated,
and remaining V5 stays after V4. All six measured/projected C-V0 limits and final
footprint/C-N1/F obligations remain open. No scheduler, corpus measurement or
performance benefit is claimed.
