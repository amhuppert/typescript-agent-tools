# Capability F: control flow and value relationships — technical design

**2026-12-13 · Validated locally on Linux, unreleased.** Part N refines
types at uses. Part V traces possible runtime values under the
[model assumptions](#examined-universe). The [current plan](flow-plan.md#current-status)
and [final validation](flow-final-validation.md) record the retained FIFO
solver, measured limits and remaining caveats. The dated directions below
are historical.

## Design history

Current direction, 2026-10-28: the user approved resuming Phase V with the V1
library/CLI vertical slice. The separate [acceptance policy amendment](flow-acceptance-policy.md)
sets the remaining checkpoints' warm member-reference ceilings to 7,000 ms for
annotated-member and contextual-member, and 4,000 ms for jsx-member; direct
member limits, non-member requirements and the settled-footprint ceiling stay
unchanged. Historical failures remain failures. The BackendModelInfo construction
timing breach remains a final-validation obligation but no longer blocks
development. The current plan governs sequencing; the status history below
does not override the amendment. Capability F remains incomplete.

Current V1 implementation status, 2026-10-28: the bounded runtime library and
CLI slice is implemented, uncommitted and validated on its final bytes. Its
first review's three blocking findings, the second review's surface correction
and the third review's relative selection echo are fixed. Blocking Opus 5.5
xhigh review round 4 passed with no findings and accepted candidate 4 on
2026-10-28; the owner acceptance receipt is recorded in the V1 evidence.
This status update postdates the review. `--returns` selects
function declarations only, matching the selection table below. Global-script functions are not yet export entry points; that is a
design gap for V5. It uses request-local Source/binding facts, conservative
located unknowns and the existing service/delivery owners. Its V1 effect
envelope is one implicit relation between effects and examined slots, solved by
difference propagation, as Part V's algorithm specifies. It is sound but
coarse: one deferred site makes every answer partial, and V3–V5 narrow it.
[V1 evidence](value-flow-v1-evidence.md) records the actual proof and limits.
V2 dynamic certification and V3–V8/D remain open; this does not complete
Part V, C-N1 or Capability F.

Current V2 status, 2026-10-28: the dynamic oracle of Part V's plan is
implemented in the test harness and uncommitted. It passed its blocking review
(round 1); the optional advice addressed afterward is validated on final bytes
but not re-reviewed. It executes only authored
fixtures in disposable copies and checks, as lower bounds, that every observed
origin is reported or excused by a declared located unknown with its witness.
It changes no production semantics. [V2 evidence](value-flow-v2-evidence.md)
records its contract and limits. V3–V8/D remain open; this does not complete
Part V, C-N1 or Capability F.

Current V3a status, 2026-10-28: the oracle now identifies an observed object
by the authored literal site that allocated it, as this Part's origin
contract requires: one origin per site however often it runs, independent of
the object's properties. It is implemented in the test harness and
uncommitted. It passed blocking review round 1; its optional advice was
addressed or deferred, and those changes are validated but not re-reviewed. An observed object that
no authored literal allocated is refused rather than credited. It changes no
production semantics. [V3a evidence](value-flow-v3a-evidence.md) records its
contract and limits. V3's production heap/call work, C-V0 and V4–V8/D remain
open; this does not complete Part V, C-N1 or Capability F.

Current V3b status, 2026-10-28: plain object-literal data fields are
implemented through the library, the direct CLI and the service, uncommitted.
Candidate 2 passed blocking review round 2 after its round 1 findings were
fixed. Candidate 3's documentation-only advice correction passed checks and
was accepted without a new review; the evidence records that distinction.
A field is this Part's `(origin, key)`
slot for object-literal origins under keys the shared name owners spell
exactly; reads end at the `Object.prototype` terminus table of the facts
owner, and export reachability follows fields. Two runtime naming
distinctions became owner operations: the runtime key of a literal name
(`[-0]` defines "0"; an identifier is unescaped) and of a dot name. An
object's escape into an unknown is a located effect in the existing envelope,
which now covers every runtime slot, solver-created fields included, and
excludes only selection views. Dynamic keys, other receiver kinds' tables,
member roots and the rest of the transfer table stay located unknowns.
[V3b evidence](value-flow-v3b-evidence.md) records the proof and limits. The
rest of V3, C-V0 and V4–V8/D remain open; this does not complete Part V, C-N1
or Capability F.

Selected slice V3c: connect direct object-literal data-member names
and shorthand declaration names to those existing field slots. Computed-name
expressions retain their current expression selection; broader declaration
roots remain staged by the plan. This is selection work under Part V's
root table, not new heap transfer semantics or a completed V3 checkpoint.
Current V3c status, 2026-10-28: implemented through the library, the direct
CLI and the service, uncommitted; focused registered checks passed. It
passed blocking review round 1; four of its five optional advice items were
applied and passed checks without a new review. The facts owner records each literal member's own
`(origin, key)` field, `Source::select` gives a shorthand name its own role
(Q4 keeps its pending answer there), and the selection owner roots a data
member at that field. [V3c evidence](value-flow-v3c-evidence.md) records the
coverage and limits. Computed declaration roots (V3d now selects them at
their brackets; see Selection and roots), the rest of V3, C-V0 and
V4–V8/D remain open; this does not complete Part V, C-N1 or Capability F.

Selected slice V3e, after accepted V3d: array literals and their
index-insensitive elements, known-key access, and array-specific built-in
lookup. Elements participate in export reachability and the existing coarse
escape envelope. Spreads, iteration, patterns, dynamic keys and the remaining
transfer families remain staged. The plan defines this increment; it does not
complete V3 or its C-V0 checkpoint. The elements slot already required below
is explicitly named in the slot and output tables for this implementation.
Current V3e status, 2026-10-28: implemented through the library, the direct
CLI and the service, uncommitted above V3d tree
`f7070df0f3e180bf82988868b5592cdb6b8fbc8b`; focused registered checks
passed. It passed blocking review round 1; five optional advice items were
applied and passed checks, and the run's review then passed those final
bytes. Its inherited unsound store into built-in prototype values is now
selected for immediate correction in V3f, including plain objects: writes
through an unknown receiver must preserve uncertainty about later reads,
regardless of the stored value's kind. Use the existing conservative effect
envelope; no prototype-model expansion is required. `value_flow/graph.rs`
keeps one private storage map per allocation (a named field or the one
elements slot, which no key can name) and records each origin's allocation
kind; `value_flow/facts.rs` allocates array literals, classifies each exact
key for both kinds through `numbers.rs` and the `Object.prototype` and
`Array.prototype` tables; `value_flow/solve.rs` resolves each operation by
the arriving receiver's kind and extends escape and export reachability to
arrays. [V3e evidence](value-flow-v3e-evidence.md) records the proof and
limits. Spreads, iteration, patterns, dynamic keys, the rest of V3, C-V0 and
V4–V8/D remain open; this does not complete Part V, C-N1 or Capability F.
Current V3f status, 2026-10-29: implemented and uncommitted above accepted
V3e tree `52afb404e3fd34f2af4e372ab7bedb128a95baea`; focused registered
checks passed. It passed the engine's blocking review (round 1); four
optional advice items were applied and passed checks without re-review, and
one docs item was deferred. `value_flow/solve.rs::access`
owns the correction: a known-key store whose arriving receiver is an
unknown, or a value whose lookup is deferred, is one located effect at the
store per receiver reason, whatever value it stores or whether one has
arrived; the value still escapes into the receiver (or, for a deferred one,
that effect). Reads stay local unknowns, and modeled fields and elements
stay complete transfers. No prototype model was added. [V3f
evidence](value-flow-v3f-evidence.md) records the original counterexample and
the proof. The rest of V3, C-V0 and V4–V8/D remain open; this does not
complete Part V, C-N1 or Capability F.

Selected slice V3g: ordinary trailing identifier rest parameters, using
one array-kind `rest` origin per function and the existing elements storage.
Extra call arguments populate elements; external entries likewise supply
unknown element values while the parameter denotes its allocated array.
Spreads and pattern rests remain staged. See the plan for the bounded proof.
Current V3g status, 2026-10-29: implemented through the library, the direct
CLI and the service, uncommitted above accepted V3f tree
`e41e60b9df405e17540beecb80f928373ed7fecc`; focused registered checks and
the oracle passed. It passed the engine's blocking review (round 1); three
optional advice items were applied and passed checks without re-review, and
one was declined. `value_flow/graph.rs::Function` now owns where arguments go: fixed
parameters by runtime position, then the elements of the rest parameter's
own array; dispatch, uncalled-export entries and escapes all bind through
it. `value_flow/facts.rs` allocates one array-kind `rest` origin at each
parameter that the rest arm of TypeScript `checkGrammarParameterList`
admits, whose binding holds it; the trailing-comma question became the shared
`syntax::has_trailing_comma` owner. Array storage, lookup, export
reachability and escape are reused unchanged. [V3g
evidence](value-flow-v3g-evidence.md) records the proof and limits. The rest
of V3, C-V0 and V4–V8/D remain open; this does not complete Part V, C-N1 or
Capability F.

Selected slice V3h: ordinary calls with spread arguments whose values are
modeled arrays or rest arrays. Their elements supply possible arguments;
their containers never become arguments merely because they are spread.
After the first spread, runtime positions are uncertain: distribute each
operand from its lower bound, the number of preceding ordinary arguments.
Spreads contribute zero to this bound. Argument witnesses omit `index`
where it is not fixed; a `spread` step locates the expansion. Non-array
iteration remains a located effect in this slice, even if the callee takes
no parameters. Array-literal spreads, patterns and other iteration remain
V4 work. This is selected work, not an implementation or completion claim.

V3h status, 2026-10-29: implemented and uncommitted above accepted V3g tree
`e5a5023fe553de0e6f385ab884450c9f95fee6e8`; focused registered checks and the
oracle passed; blocking review round 1 passed, and its three advice items
were applied and checked, not re-reviewed. `graph.rs` owns the
position rule (`Call::positions`: `Position::Exact` before the first spread,
`Position::AtLeast` after) and `Function::targets(Position)` the fixed/rest
range, which external entries and escapes ask with `AtLeast(0)`. `facts.rs`
records each call argument as ordinary or spread and each admitted spread as
an `Iteration` whose yields are the spread's own slot. `solve.rs::iterate`
classifies each arriving operand origin: an `Allocation::Array` yields its
elements through a `spread` step; anything else is one located effect per
iteration and reason. [V3h evidence](value-flow-v3h-evidence.md) records the
proof and limits. This does not complete V3, Part V, C-N1 or Capability F.

Selected slice V3i: tagged templates dispatched to the ordinary function
kinds already modeled. `GetTemplateObject` supplies distinct
`template_strings` and `template_raw` array-kind origins per template site,
at the template's span; the first has an own `raw` field holding the second.
The strings array is argument 1 and substitutions are arguments 2 onward,
unchanged by string conversion. Cooked and raw string pieces use `computed`
origins at their literal-token sites; an invalid escape's cooked
`undefined` contributes no origin, while its raw piece still does. Existing
call, array, spread and escape owners handle the rest. This is selected work,
not an implementation or completion claim; other function/receiver families
and untagged substitution conversions remain staged.

V3i status, 2026-10-29: implemented and uncommitted above accepted V3h tree
`7b1bf0919ab8c57cb83cb15f4c4eab2c47c17dcd`; focused registered checks and
the oracle passed. The Claude blocking reviewer exhausted its usage limit
without a verdict; submitted tree
`44857df01bb0bae6ad635826709d9453d4165320` remains unaccepted. The Astra
continuation reconciled the tree and all fourteen checked-file hashes,
preserving the existing code and proof. Astra's independent round 1 review
of the full V3i delta at `756957ec11bd94a9646a6f4ddd7ef2597758def7`
found one blocker: spread guidance omitted the template arrays. That
guidance is corrected. Independent Astra full review round 2 passed without
findings or advisories; format and lint passed. Candidate 2 tree
`b43e3c4d78d32c35fdfd5a8b0f482695ae9719e9` was accepted at
2026-10-29T05:52:20.728Z. The owner verified the nineteen latest checked-file
hashes against current files and that tree. This status note postdates the
snapshot. No manual review was added.
`facts.rs` lowers each tagged template into the existing `Call`, its own
template slot the `template_strings` allocation and a second node the
`template_raw` allocation under `raw`; `solve.rs` is unchanged, so dispatch,
array lookup, spread iteration and escape apply as for any array.
`syntax::template_parts` owns pieces and substitutions for both the facts and
the checker; `syntax::template_cooked` (`createTemplateCooked`) decides the
invalid-escape case; a tagged template in an optional chain
(`checkGrammarTaggedTemplateChain`, TS1358) stays a located deferred effect.
[V3i evidence](value-flow-v3i-evidence.md) records the proof and limits. This
does not complete V3, Part V, C-N1 or Capability F.

Selected slice V3j: ordinary object-literal methods and call receivers. Reuse
function origins and own fields, with one `this` destination per non-arrow
ordinary function. Member calls and member tags send their reference receiver
to that destination; arrows capture their enclosing non-arrow `this` rather
than accepting a new receiver. Method declaration roots expose their literal's
field and `--returns` exposes their return slot through existing selectors.
Native reference-wrapper and this-container owners retain their decisions.
Free-call global/strict/sloppy behavior, top-level `this` and primitive boxing
remain explicit unknowns when reached in this intermediate slice; class
construction, accessors, `super`, async/generators and remaining V3 families
remain staged.

V3j implementation status, 2026-10-29: the shared Function/Call owners now
transfer receivers and retain lexical arrow `this`; ordinary object methods
join the existing keyed field and return-root paths. The shared syntax
`getThisArgumentOfCall` question serves checker and value callers, and native
`GetThisContainer` owns capture boundaries. Receiver identity edges exclude
staged boxing in propagation and witnesses; local unknown `this` bindings do
not become arbitrary effects. Focused library/direct/service and authored
runtime proof, checked hashes and independent Astra review are recorded in
[V3j evidence](value-flow-v3j-evidence.md). Uncommitted above accepted V3i;
reviewed candidate 2 is `7e3d2c5759277eba66a944d637ea6d602db8e9af`, and
accepted candidate 3 is `f458a386e0471f49cb9c6184473cdb68c233bf8e`.
Only evidence prose changed after review; all thirty listed files match both
trees and current bytes. This status update postdates acceptance. Full V3,
C-V0, V4–V8/D, C-N1 and Capability F remain open.

Selected slice V3k: ordinary object-literal getter/setter execution at exact
own keys. Property reads call getters with the receiver; writes call setters
with receiver and assigned value. The getter's return reaches the read, while
the setter's return never replaces the assignment value. Accessor definitions
do not call their bodies, and callable descriptor storage does not become a
property's data value. Shared function dispatch, lexical `this`, external entry
and exported-object reachability own these relationships. Getter `--returns`
roots are included; V3l below addresses accessor declaration field roots. Class accessors, descriptor replacement/collisions,
dynamic keys and the remaining staged families are outside this execution
slice and retain located uncertainty. The selected plan and frozen handoff
bound the proof; this is not an implementation or milestone acceptance claim.

V3k implementation status, 2026-10-29: own object getter reads and setter writes
now use shared function facts and call registration; descriptor callable slots
remain separate from data storage and participate in exported reachability.
Getter `--returns` and ordinary access-expression results reach library, direct
CLI and service. Accessor declaration field roots were deferred at the V3k
handoff; V3l below implements that selection. Other frozen non-goals remain open. Focused tests and the authored payload oracle passed (zero skips), recorded
in [V3k evidence](value-flow-v3k-evidence.md). After the test-only lint repair,
engine format/lint and independent Astra review passed candidate 2 tree
`116886b09cefa69f75f69340de43b37ae7c270fc`, accepted at
2026-10-29T07:49:30.054Z with no findings or advice. The owner verified all
24 listed final file hashes against the accepted tree and current bytes;
this status update postdates acceptance. V3, C-V0, V4–V8/D, C-N1, final
performance/footprint and BackendModelInfo obligations remain open.
No commit, merge or release.


Status: reviewed 2026-10-25 at revision `1d20353`, for capability F of
typescript-agent-tools#1; partly implemented and uncommitted. Part N's steps 1
and 2 below are done (plan tasks N0, N1 and N2: compiler goldens, the parity
audit, the admission gate's removal and the `for … in` port), and step 3 has
ported the predicate family (N3, its review follow-up's coverage included),
the `instanceof`/`in` family (N4) and the automatic/evolving family (N5:
compiler proof N5a, implementation N5b). N6 proved that every non-top-level
logical expression binds with its enclosing conditional targets and removed
the binder's `Pending` node. In the property family, N7a answers a property
read before assignment with its declared type, and N7b infers an unannotated
property's type from its class's constructor or static blocks, which removed
the last `flow_required` producer. N8a now proves the existing semantic
reference and construction queries against all eleven flow-family profiles;
its baseline passed without production changes. N8b now proves CLI/service
freshness and delivery with shared strict/loose compiler inputs, observed
generations 1→2→3, unchanged reuse and located JSX refusal followed by a
healthy query. The three remaining consumer type reads also match all eleven
goldens. Both single-file baselines and the six-file batch passed without
production changes. N8b passed round-one engine format/lint and Fable
xhigh review; all three optional refinements are addressed and the refined
CLI test plus six-file batch passed with zero skips. N8a passed both Fable review rounds and engine
format/lint; its optional test/evidence refinements and final comment-only
inclusion note are recorded in the evidence. The earlier display difference
was assigned to P0/P1: summaries omitted `getReducedType`, so
`predicateKeyPropertyUnknownKey` showed the compiler's unreduced display.
P1b now implements the public-summary correction through the shared native
preparation owner, preserving graph identity, completion sequencing and bounds.
Its [dedicated evidence](flow-p1b-evidence.md) records the exact migrations and
passing Rust/compiler validation and the successful round-one Opus 5.5 xhigh
review. Advisory follow-up validation is recorded separately there.
P2a's [diagnostic continuation evidence](diagnostic-continuation-evidence.md)
now proves a final-query cause omission after recovered diagnostic reduction.
P2a passed round-two Opus review and format/lint. P2b now implements the bounded
node-entry continuation correction, uncommitted, with both exact witnesses and
all 24 outcomes green. Its [implementation record](diagnostic-continuation-implementation.md)
records same-evaluator cache coverage, the fresh six-file ordinary batch, isolated
full Rust pass (three platform skips), format/lint, and source/runtime limits.
P2b passed round-one review; optional advice dispositions are in its record.
Other F owners and Part V remain open.
P0 now proves the display-stage global acquisitions and specifies the complete
presentation operation in [type-presentation-reduction.md](type-presentation-reduction.md).
Its predecessor failed one Fable finding about initialized-global observation;
the continuation adds that consumer proof and records the source-only limits.
The first Opus review then identified pre-display Number recovery in the
satisfies control and the existing diagnostic serializer owner. The revised
proof corrects admission and plans shared entry/origin preparation, with
diagnostic continuation then deferred to the now implemented P2b. The P0 candidate
passed round-two blocking Opus 5.5 xhigh review and engine format/lint; its
three optional documentation refinements are recorded in the evidence. P1a now extracts the diagnostic `typeToTypeNode` preparation owner, preserving
its admission and flags; its evidence records the round-two/three Opus passes and optional-advice dispositions.
P1b owns the implemented public-summary correction and expectation migrations before N9. No production
change is included in P0. N9's bounded unused-vocabulary retirement and guidance
updates are implemented and validated, uncommitted; part V is not started. N8c1 remains unaccepted after its
provider-blocked run was cancelled; the
[switch evidence record](flow-switch-boundary.md) separates historical saved
observations from the now implemented, verified and uncommitted N8c-facts
ordinary correction. Its existing facts owner dispatches objects by flags and
mask before structural inspection: all 91 positive final queries and ten
product-only whole-failure controls pass, as do the explicit compatibility
batches and full Rust gate. The formatting acceptance finding is fixed,
with registered format and the 102-test regression rerun passing without
production changes. Round-two Opus 5.5 xhigh review passed; its optional
advice adds one comment exposing the dependency on `Model::flags`, with
registered format and full Rust passing again. Runtime failure relocation
remains unmeasured; the current owner disposition accepts that attribution
limit for N9. Blocked transport/native-failure proof remains unfinished and
unaccepted; this correction does not certify it. N8d1's
[historical evidence](flow-identifier-tail-evidence.md) confirmed the bounded
identifier-tail cause omission under ordinary depth-2000 recovery and passed
round-one evidence review. **N8d2 now implements the correction**, with explicit
resolved attachment absence, genuine final-query RED/GREEN and serial validation
in its [implementation record](flow-identifier-tail-implementation.md). The
shared flow-reference owner decides disabled recovery before attachment lookup
or absent-flow fallback; identifier completion consumes that result and runs its
unchanged tail. Whole failure admission and initializer/receiver/index cause
order remain exact. The original oracle's writable evidence is now test-owned;
N8d1 receipts stay immutable. P retains the separate later-cause wording advisory.
N8d2 passed round-one review, as reported by the run owner. Its implementation
record corrects the added disabled-attachment case's classification, qualifies
what alias and non-automatic controls distinguish, and assigns optional binder
proof and test-service cleanup follow-ups to their existing owners.
The current owner disposition in [the plan](flow-plan.md#owner-disposition-before-n9-2026-10-27)
accepts N0–N8b, N8d2, P0/P1 and the bounded P2b–P5b and N8c product
proofs for N9. The unmeasured weak-target caller/phase is an attribution limit,
not a retirement prerequisite. Blocked native-failure captures, transport
reproducibility and partial oracle changes remain unaccepted; no broad native
parity is claimed. Implemented use-site narrowing now supersedes the old Flow
exclusion in the [T profile](types-design.md#proposed-semantic-profile).
N9's [retirement record](flow-retirement-evidence.md) records comparator
RED/GREEN, final Rust/engine passes and preservation;
C-N1 is the next checkpoint. Part V would add one project query and is not
implemented; F remains incomplete. The
[evidence](flow-design-evidence.md) records the live-code audit, the pinned
compiler facts and the throwaway probes this design rests on (its N0–N4
implementation sections are archived in
[flow-n0-n4-evidence.md](flow-n0-n4-evidence.md)); the
[plan](flow-plan.md) sequences the work.


## Purpose and operating envelope

The ticket defines F as "control-flow and conservative value-flow analysis,
including narrowing and relationships through calls/returns". An agent asks
two different questions that this one capability must answer:

1. **What is the type of this expression here?** TypeScript narrows a read by
   its guards, assignments and calls. The type, member and construction
   queries use the implemented narrowing owners for this question. At the
   historical pre-F baseline, the checker refused changed reads and reads
   crossing `instanceof`, `in` or `asserts x is T` (`flow_required`); one
   read was wrong rather than refused (evidence, probe 1b; baseline
   `reads.rs:731,1833-1838`). Those observations motivated Part N; they are
   not current exclusions or newly measured results.
2. **Where can this value come from, and where can it go?** Which object
   literal becomes a factory's `deps` parameter, which values a method's
   callers pass, where a function's result is stored, which call sites invoke
   a callback. No existing query answers this; `--references` deliberately
   reports a symbol's occurrences, not values (`const copy = run` creates no
   alias, [references.md](references.md#binding-model)).

Envelope assumed (from `ENVELOPE.md` and `docs/types.md`; no further user
input was available in this unattended run): one author driving coding agents,
several worktrees each with its own per-configuration service, files edited
between queries, projects of 4,000–8,000 program inputs, about 2 GB retained
per service as the working ceiling, a request-local checker per query, the
6,144 MiB / 60 s process limits (8,192 MiB / 120 s from 2026-11-30), TypeScript 7.0.2 as the behavior oracle and
never a production dependency, and no execution of application code by the
product. Nothing persistent, concurrent or versioned is added.

## Two analyses, deliberately separate

| | N: use-site refinement | V: value relationships |
| --- | --- | --- |
| Question | The type TypeScript 7.0.2 gives a reference at a site (`getTypeAtLocation`). | The runtime values that may be observed at a slot, and where they come from or go. |
| Semantics owner | The compiler's checker (`internal/checker/flow.go`), already ported in `evaluation/reads*`. | ECMAScript runtime semantics of the program as TypeScript 7.0.2 emits it. |
| Calls | Exactly as the checker: only assertion signatures and `never` returns affect a read; arbitrary side effects are deliberately ignored (`if (o.p) { mutate(o); o.p }` stays narrowed). This is a compatibility requirement, not a soundness claim. | Every call is a transfer: arguments to parameters, receivers to `this`, returns to results, through any target the values allow. |
| Types | The answer is a type. | Never consulted. A type, an annotation or an assertion is not evidence of value identity or of a call target. |
| Incompleteness | None of its own after F; dependencies keep their existing reasons. | Located unknowns (external code, unsupported runtime forms, unrepresentable property names), reported with the existing reasons `external_code`, `unsupported_semantic_form` and `unrepresentable_identity`. |
| Consumers | Existing `--type`, `--references` (member receivers) and `--constructs`. | A new `--value-flow` query (and its library operation). |

Merging them would force one of two errors: either types would follow runtime
aliasing and stop matching TypeScript, or value answers would inherit the
checker's deliberate blindness to mutation. Neither analysis calls the other.
They share only binding (lexical meanings, module resolution) and the
captured source.

---

# Part N: TypeScript-compatible use-site refinement

## Contract

After F, every existing request that asks the checker for the type of a
reference at a site receives TypeScript 7.0.2's answer, including:
condition narrowing (truthiness, equality, `typeof`, discriminants,
`instanceof`, `in`, private `#x in`), switch narrowing, assignment and
initializer refinement (union declared types), compound and logical
assignment, loops and joins, aliased conditions and correlated destructuring,
declared `is`/`this is` predicates in conditions, `asserts` signatures with and
without a type, `never`-returning calls, inferred type predicates
(`getTypePredicateFromBody`), automatic types and evolving arrays, captured
reads and definite-assignment recovery for identifiers and `this` properties,
constructor/static-block inference of unannotated properties, the
non-null-parent rule, and `for … in` non-null refinement, all under the
effective compiler options.

Observable changes, with no new flag or output field:

The table compares the historical pre-F baseline with implemented Part N
behavior. It does not promise success when a genuine dependency or whole
failure is reached; deliberate no-demand paths and bounded display/identity
distinctions remain unchanged.

| Consumer | Pre-F baseline | Implemented behavior |
| --- | --- | --- |
| `--type --at` on an expression anchor | `error` with reason `flow_required`, exit 1 (or, for `for … in`, a wrong `found`) | `found` with the narrowed type, `target.kind: expression`, exit 0; or another existing failure reason the narrowed computation genuinely reaches |
| `--type --name` / declaration anchors | `getTypeOfSymbol` | Unchanged (not a use-site read). |
| `--references` member search | Candidate whose receiver typing narrows is a `flow_required` gap | The candidate is an occurrence or not, exactly as TypeScript's symbol at that location says; the outcome may become `complete`. |
| `--constructs` | Literal whose context needs a narrowed read is a `flow_required` gap | The context is established; the site is reported or the literal is not a construction. |
| Type expansion | A narrowed child leaf is an unsupported issue | The child is expanded normally. |

N7b removed the last `flow_required` producer. N9 deletes the unused
`SemanticFailureReason::FlowRequired` from the shared closed vocabulary and
the corpus comparator allowance, with agent distribution updates in the same
increment. Its bounded validation is recorded separately; this does not close F.
A narrowed computation that reaches another excluded dependency
reports that dependency's existing reason (`jsx_typing_required`,
`generator_inference_required`, `unsupported_semantic_form`, …) at its own
site, exactly as a non-flow demand would.

Reference semantics are unchanged. Q3 still asks, for each candidate,
TypeScript's symbol at that location through the existing matching rules;
narrowing only removes the refusal to type the receiver. No spelling, type
compatibility or value relationship enters reference matching.

### Failure distinctions preserved

| Condition | Outcome (unchanged) |
| --- | --- |
| Native flow recursion reaches 2,000 (`getTypeAtFlowNode`) | `InvalidSemantic`/`error_type`; flow analysis is disabled for the rest of the request, as the checker does (`flowAnalysisDisabled`). |
| A compiler recovery value (error type, overload-failure candidate, compiler-limit result) consumed by a narrowing operation | The result carries the recovery dependency; it never becomes an exact answer. |
| Product resources: `Control` depth, deadline, memory, output | Existing whole-operation failures. |
| Source/I/O or binding capture failures | Existing kinds; never mapped to an unsupported reason. |
| Unsupported dependencies reached by a narrowing operation | Their existing unsupported reasons, located where reached. |

## The decision: remove the admission gate, then close every compiler branch

This subsection and its ownership table preserve the implementation sequence
from the pre-F baseline, not a current refusal inventory. N0–N8/P acceptance
and N9 status are recorded above.

At that baseline the interpreter already followed the compiler's flow-node dispatch,
caching, recursion depth and reduction order; it computes narrowed types and
then refuses them at one gate (`reads.rs:1235-1263`) unless the final type
equals the admitted identity. F removes that gate and the `admitted`,
`literal_base_admission`, `regular_expression` and `admitted_literal_base`
plumbing it needs (`ReadState`, `FlowReferenceQuestion`, `ReadInvocations`).
The completed read is then exactly `getFlowTypeOfReferenceEx`'s result.

The gate was also a backstop. Any arm that skipped a compiler branch could
only produce a false refusal while the gate existed; without it the same skip
is a wrong answer. Four such skips are known (evidence, "Divergences the
admission gate masks"); one already produces a wrong answer today because its
result happens to be unchanged. So removing the gate is not one edit. The
order is:

1. A per-arm parity audit closes every *silent* skip: an arm either follows
   its compiler function completely or refuses explicitly at the branch it
   does not implement. `containsMatchingReference` and the non-null parent are
   ported here (their answers are the declared types the gate already admits),
   and inline ports get their compiler names. The `for … in` branch refuses
   here (`for_in_non_null_target_completion`, every profile): once the
   non-null parent rule answers the declared type before the gate, a nullable
   antecedent left by the skipped branch would otherwise become an admitted
   wrong answer.
2. The gate is removed, and the `for … in` branch is ported in place of its
   refusal; its answer is a changed type and so is observable only now. The
   auto default arm is ported with automatic types (step 3), the only reads
   that reach it.
   The operations not yet ported (predicate narrowing,
   `instanceof`/`in`, evolving arrays and auto types, property inference) keep
   their existing explicit refusals, so between steps they can only refuse a
   read, never answer it wrongly.
3. Each family is then ported behind those refusals, one at a time, until none
   remains and the reason is retired.

No intermediate state returns a narrowed type from an arm the audit has not
verified. Between steps 1 and 2 the `for … in` refusal also withholds answers
that are already right (an iterated reference that is not nullable, and
every profile without `strictNullChecks`); nothing is merged between those
steps, and step 2 must replace the refusal with the port.

### Ownership: compiler operation to native owner

Each owner names the TypeScript function it ports in a doc comment
(`AGENTS.md`). "Extend" means the existing owner gains the missing branch; no
second owner is created. Files are under `src/project/semantic/evaluation/`
unless noted.

| TypeScript 7.0.2 operation | Native owner | Change |
| --- | --- | --- |
| `getFlowTypeOfReferenceEx` | `reads/reference.rs` `flow_type_of_reference_with_admission_completion` → renamed `flow_type_of_reference_completion`; final steps in `reads.rs` `read_flow_completion` | Remove admission. Port the end exactly: evolving-array operation target → `autoArrayType`, otherwise `finalizeEvolvingArrayType`; the unreachable sentinel **or** a `NonNullExpression` parent whose non-never result becomes `never` under `NEUndefinedOrNull` → declared type. |
| `getTypeAtFlowNode` | `reads.rs` `read_flow_inner_completion` | The default (unreachable) arm returns `convertAutoToAny(declared)` (`members.rs` `convert_auto_to_any`). |
| `getTypeAtFlowAssignment` | `reads.rs` `Node::Assignment` arm (name it) | Port the auto branch (`isEmptyArrayAssignment` → evolving `never`; otherwise the initial/assigned type (`reads/assignments.rs` `initial_or_assigned_type_completion`) widened by `getWidenedLiteralType` (`unions.rs` `widened_literal_type_completion`, which keeps `null` and regular literals) if assignable to the auto declared type, else `anyArrayType` (`globals.rs` `installed_any_array_type`)). Port `containsMatchingReference` (unreachable → sentinel; a variable declaration that `isVarConstLike` admits — `const`, `using`, `await using`, through the existing `syntax::is_var_const_like_flags` owner — or that is in a JavaScript file (refused by the input profile), initialized by a function or arrow expression, continues to the antecedent; otherwise, including `var` and `let`, declared). Port the `for (… in ref)` non-null branch (`getNonNullableTypeIfNeeded(finalizeEvolvingArrayType(antecedent))`), including its optional-chain containment form. |
| `containsMatchingReference`, `getReferenceRoot` | `reads.rs`: `contains_matching_reference_completion` (ported in N1, over `matching_reference_completion`); `getReferenceRoot` new, beside `reference_candidate` (`getReferenceCandidate`), the existing downward walk through the same wrappers | `getReferenceRoot` is a syntax walk upward through parentheses, an `=` (not a logical assignment, which `getReferenceCandidate` also follows) whose left operand is the node and a comma whose right operand is the node; its only caller is `isEvolvingArrayOperationTarget`, so it is ported with the evolving family (plan N5b). |
| `getTypeAtFlowCall`, `narrowTypeByAssertion` | `reads.rs` `Node::Call` arm, `ReadWork::Assertion`, `narrow_assertion_completion` (name them) | An asserts predicate with a type calls `narrowTypeByTypePredicate(assumeTrue)` instead of refusing. |
| `narrowTypeByCallExpression` | `reads.rs` `narrow_call_condition_completion` | `is`/`this is` predicates call `narrowTypeByTypePredicate`. |
| `narrowTypeByTypePredicate` | new `reads/predicate_narrowing.rs` | Port exactly: the `any` with global `Object`/`Function` exception, `getTypePredicateArgument` (existing `source/effects.rs`), matching → `getNarrowedType(checkDerived=false)`, the strict optional-chain adjustment, and the discriminant-access branch through the existing `narrow_discriminant_completion`. |
| `getNarrowedType`, `getNarrowedTypeWorker` | new `reads/predicate_narrowing.rs` | Port exactly, with the request-local `narrowedTypes` cache keyed by `(type, candidate, assumeTrue, checkDerived)` and used only for union inputs, as the compiler does. Uses existing owners: `getKeyPropertyName`/`getConstituentTypeForKeyType`, `isTypeDerivedFrom` (`unions.rs`), relations (`StrictSubtype`, `Subtype`, `Assignable`), `filterType`/`mapType`, intersections, base constraints, `recombineUnknownType` and the unknown-union identity. |
| `narrowTypeByBinaryExpression` | `reads.rs` `narrow_condition_completion` | Replace the early `instanceof`/`in` refusal with the compiler's dispatch, in its order: matching checks precede any type demand. |
| `narrowTypeByInstanceof`, `getInstanceType` | new `reads/instanceof.rs` | Port exactly: reference candidate and optional-chain containment first; `getTypeOfExpression(right)`; `isTypeDerivedFrom` global `Object`/`Function`; `[Symbol.hasInstance]` predicates through the existing `getEffectsSignature` binary path (`effects.rs`); `mapType(getInstanceType)` (prototype property, erased construct-signature returns, empty object type); the `any`/false-branch exceptions. |
| `narrowTypeByInKeyword`, `isTypePresencePossible`, `narrowTypeByPrivateIdentifierInInExpression`, the `in` missing-type branch | new `reads/in_keyword.rs` | Port exactly. Private names use `access/private.rs` (`getSymbolForPrivateIdentifierExpression` is added there beside `lookupSymbolForPrivateIdentifierDeclaration`). The unknown-property case intersects with `Record<K, unknown>` through the globals owner's `getGlobalRecordSymbol` (new, `globals.rs`) and the existing alias instantiation; a missing global `Record` returns the input type, as the compiler does. |
| Evolving arrays: `getEvolvingArrayType`, `getElementTypeOfEvolvingArrayType`, `isEvolvingArrayTypeList`, `addEvolvingArrayElementType`, `finalizeEvolvingArrayType`, `getFinalArrayType`, `createFinalArrayType`, `isEvolvingArrayOperationTarget`, `isEmptyArrayAssignment`, `getTypeAtFlowArrayMutation`, the evolving branch of `getUnionOrEvolvingArrayType` | new `reads/evolving.rs`; the type record in `model.rs` | The model gains an evolving-array object type (`ObjectFlags::EVOLVING_ARRAY` already exists) holding its element type and a lazily created final array type, interned by element `TypeId` like the compiler's `cachedTypes`. Array construction uses the existing array owner (`globals.rs` `array_type`), an empty final element type the installed `autoArrayType` (`members.rs` `automatic_array_type`); subtype reduction the existing union owner; `getContextFreeTypeOfExpression` (`expression.rs` `context_free_expression_type_completion`), `getBaseTypeOfLiteralType` (`unions.rs`), `getRegularTypeOfObjectLiteral` (`structure.rs`), `isTypeSubsetOf` (`enums.rs`) and `isTypeAssignableToKind` (`relations.rs`) already exist. The `getTypeAtFlowArrayMutation` index check uses the context-free type, as the compiler does, while `isEvolvingArrayOperationTarget` asks `getTypeOfExpression` (`expression.rs` `type_of_expression_completion`); the two answer differently for a generic call index (evidence, N5a). Ported in N5b: the record is `model.rs` `Type::EvolvingArray` (element, published final completion), `isEmptyArrayLiteral` is `syntax::is_empty_array_literal`, and the syntax half of `isEvolvingArrayOperationTarget` is `source/reads.rs` `array_operation_syntax` (evidence, N5b). |
| `checkIdentifier` (automatic tail) | `reads.rs` `check_identifier_completion` | Replace the refusal with the compiler's tail: for an auto declared type outside an evolving-array operation target, a flow result that is still auto acquires the `noImplicitAny` diagnostic prerequisites (symbol and type display) and returns `convertAutoToAny` (`members.rs` `convert_auto_to_any`), and any other flow result skips the used-before-assignment branch; that branch is asked only for a non-auto declared type or an operation target (`let v; v.length` answers the auto declared type, TS2454). Then the literal-base conversion for a compound target. Ported in N5b; as in the compiler, the operation-target question is asked first for every identifier read, so an `x[i] = v` read of any declared type demands the type of `i`. |
| `getFlowTypeOfAccessExpression` (used before assignment) | `access.rs` | Acquire the diagnostic symbol display (already done) and return the declared property type instead of refusing, mirroring the identifier branch. Done in N7a (`flow_type_of_access_completion`): the return precedes the compound target's literal-base conversion, as in the compiler. The second `assumeUninitialized` gate (a `BinaryExpression` declaration) needs an expando assignment, which the admitted profile does not bind (evidence, N7a). |
| `getFlowTypeInConstructor`, `getFlowTypeInStaticBlocks` | `access.rs` `flow_type_in_constructor_completion`, `flow_type_in_static_blocks_completion` and their per-container step `inferred_property_type_completion`, called from `variables.rs`'s `noImplicitAny` property arm; references via `reads/reference.rs` `new_this_created_property_reference` | Port exactly: a synthetic `this.name` (private names keep their `#` form) attached to the constructor's or each static block's `return_flow`; `getFlowTypeOfProperty` (existing `flow_type_of_property_completion`); the `noImplicitAny` auto diagnostic prerequisites; an all-nullable result yields no type, and every static block is tried in order; otherwise `convertAutoToAny`. As in `getTypeForVariableLikeDeclaration`, a found type passes `addOptionalityEx(t, isProperty=true, isOptional)` and no type returns none, exactly as the existing base-class arm does. Done in N7b: `source/variables.rs` `property_inference` returns the constructor, the ordered static blocks or the base-class fallback; `variables.rs` reads the raw `declaration.Symbol` once for all three; `access.rs` `flow_type_in_constructor_completion`, `flow_type_in_static_blocks_completion` and their shared per-container step beside `flow_type_of_property_completion`, which now takes a created reference; the name is `binding/ordering.rs` `NativePropertyKey::created_access_name` (text, not private identity) and the access `reads/reference.rs` `new_this_created_property_reference`; `everyType(t, IsNullableType)` moved to `facts.rs`. Compiler facts the port keeps: a static block's return flow continues back through earlier module code (the binder treats blocks as immediately invoked), a private name matches any access spelled `#name`, and a computed name keeps the binder's internal name, which no access matches (evidence, N7b). |
| `getTypePredicateFromBody`, `checkIfExpressionRefinesAnyParameter` | `signatures/predicates.rs` | No new logic: the gate removal lets its existing synthetic true/false reads return their types. |
| `bindLogicalLikeExpression` (`Node::Pending`) | `binding/flow.rs` `bind_logical` | Prove the branch unreachable and replace it with an internal invariant failure, or port the parent that reaches it (plan N6). `Node::Pending` and its two interpreter arms are then deleted. Done in N6: no parent reached it, so a non-top-level expression now requires the enclosing pair (`expect`), and the node and both arms are gone; `isTopLevelLogicalExpression` stays with `flow/syntax.rs` `top_level_logical` (evidence, N6). |
| Inline ports without names | `getTypeAtFlowAssignment`, `getTypeAtFlowCall`, `narrowTypeByAssertion`, `narrowTypeByOptionality`, `narrowTypeBySwitchOnTrue`, `narrowTypeBySwitchOptionalChainContainment`, `eachTypeContainedIn`, the assigned-type recipes | Attach the compiler names to their existing code so the next search finds them. |

No other flow operation is missing (evidence, parity table). Diagnostic-only
operations (`isPostSuperFlowNode`, `reportFlowControlError`) stay unported;
their type prerequisites are already consumed where the checker consumes them.

### Option distinctions

Options are snapshot inputs from the existing configuration owner. Each row
names where an option changes a flow answer; every row is a required oracle
variant.

| Option | Flow effect |
| --- | --- |
| `strictNullChecks` | Initial types (`getOptionalType`), definite-assignment and `assumeInitialized`, truthiness facts, optional-chain containment in predicates, `instanceof` and switches, the non-null-parent rule, `this` property `assumeUninitialized`. |
| `noImplicitAny` | Whether `let x;` / `let x = []` are automatic. Otherwise `let x;` is `any`, and `let x = []` is the empty array literal's widened type: `never[]` under `strictNullChecks` (so a later `push` reports TS2345), `any[]` without it (N0 `implicit` and `loose` goldens). Also the auto diagnostics' prerequisites and constructor/static-block property inference. |
| `strictPropertyInitialization` | Constructor `this.p` uninitialized reads. |
| `exactOptionalPropertyTypes` | Missing-type checks in the `hasOwnProperty` and `in` branches. |
| `noUncheckedIndexedAccess` | Declared types of element-access references. |
| `useUnknownInCatchVariables` | Declared type of catch bindings that later narrow. |
| `useDefineForClassFields`, `target` | Before-use questions in static initializers (existing owner). |
| `strict` unset/true/false and per-option overrides | Resolved by the configuration owner; tests cover inherited and explicit forms. |

### Caches, ordering and resources

All new state is request-local evaluator state: the `narrowedTypes` map
(`ReadCache`), evolving-array interning and final types (`Model`). Existing
native schedules are kept: Shared-node caching within a reference invocation,
loop caches keyed by flow reference key, `flowTypeCache` save/clear inside
loops, the five-level constant-condition inline scope, and
`flowAnalysisDisabled`. No cache outlives the request; the retained binder
graph (157 MiB on Command Center) is unchanged. Narrowed reads may acquire
more types than identity reads did; that cost is measured on the corpus
before and after (plan checkpoints C-N0 and C-N1).

---

Accepted V3s: value-resolved string/number element-access keys and
conservative dynamic storage use the existing property owners. Implicit prototype
reads for construction and class heritage share exact/unknown storage transfers. Exact literal
metadata is retained before syntax release; unknown-key fields have no exact key
and carry the `unknown_key` role. V3t extends these owners to computed public definitions; V3u extends them to
standard well-known symbols. Destructuring, other symbol/private identities and
implicit conversion calls remain deferred.
[V3s evidence](value-flow-v3s-evidence.md) records scoped proof. Run
`run-8e468b22-52b2-41ec-ba0d-9bfb6654a815` accepted candidate 2 tree
`e0f8cc6e122cd42dedd0531d78653af9fb05ac47` after the prototype-read correction;
engine format/lint and blocking Astra xhigh rereview passed without remaining
findings or advice. All 24 scoped hashes and the evidence file matched that
candidate before this owner status update. Full V3, C-V0, C-N1, Capability F
and performance/footprint gates remain open.

# Part V: conservative value relationships

**Revision status, 2026-11-10 (located unknowns), proposed and not yet
reviewed.** This Part is revised under the charter decision "Capability F
Part V: uncertainty model (approved 2026-11-10)". Its item (2) was replaced
by owner answer `db5b16db-5174-408a-b746-6672eb3a776b` (charter version 4)
with the assumption `unmodified_builtins` defined under "Examined universe".
The revised contract is in "External code, escape and unknowns" below:

- every unknown is located at a site where the selected flow enters or leaves
  external or unsupported code;
- the global effect envelope and C-V0l's scoped boundary consumers are
  removed;
- every result states `unmodified_builtins` and `source_semantics` (charter
  item 3) beside `closed_project`.

Candidate 10 of this revision answers the first review's 14 blocking
findings, the second review's 10, the third review's 3, the fourth
review's 5, the fifth review's 1, the sixth review's 4, the seventh
review's 4, the eighth review's 2 and the ninth review's 2, and adopts
charter item 3 (`source_semantics`); [sections 10 to 18 of the uncertainty
design](value-flow-uncertainty-design.md#10-first-review-dispositions)
record where each is fixed.

[value-flow-uncertainty-design.md](value-flow-uncertainty-design.md) holds the
soundness argument for each removed relation, the treatment of every family
that activates the envelope today, the runtime evidence, the cost argument
and the migration; the V4 and V5 tasks of the plan sequence it. Until those
increments land, the implemented behavior is the one described by the
V1–V3 and C-V0l status notes in this Part and by
[value-flow.md](value-flow.md), including the envelope. Where those notes
describe the envelope or the scoped consumers, they record implemented
history, not the target contract.

C-V0l implements the owner-selected ordinary-call prerequisite through explicit
retained-state/entry/escape/storage and shared-prototype consumer relations.
Unclosed domains retain the original global fallback and solver activation.
The first review corrections use binding-owned global declaration scopes and
preserve inherited lookup unknowns separately from actual receivers. Focused,
regression and oracle/runtime checks pass; sole engine re-review remains pending. See
[C-V0l evidence](value-flow-c-v0l-evidence.md). C-V0 remains failed and V4 gated;
this scoped behavior proves no performance recovery or completion of V5.

## Contract

For a selected value **slot**, report every **origin** whose values may be
observed there (`--sources`), or every **destination** the slot's values may
reach (`--sinks`), each with one witness path, within a stated examined
universe, together with every located **unknown** through which another origin
or destination could exist. A result is `complete` only when no unknown was
reached.

- Absence from a `complete` result means *no relationship* within the
  universe and the modeled semantics. Absence from a `partial` result means
  *unknown*. There is no third reading.
- An origin is a site that produces values; a slot is a place that holds
  them. Relationships are value identity: the same runtime value can be
  observed at both places. A computation (`a + b`, a template, a comparison)
  produces a new value; its operands are not its sources.
- The relationship is a *may* relationship over all executions. Several
  reported origins never imply that all occur together, and one reported
  witness path is an explanation, not the only route.

### Examined universe

The universe is the project's **searched files** (the predicate Q3 and Q5
already use). Code with no examined body — standard and DOM libraries,
declaration files, dependencies, ambient (`declare`) declarations, program
files outside the searched set — is **external**.

Exported bindings raise one more question: code outside the project (a
framework, another package) may call or read them. The analysis assumes it
does not **where the project itself uses the export**, and reports an unknown
where it does not:

- An origin is **export-reachable** when an export may hold it, or it is
  reachable from an export-reachable origin through fields, unknown-key
  fields, elements, prototype links (a class origin to its prototype origin
  and on to its bases) or the returns of export-reachable functions.
- An export-reachable `function` origin (including a method or accessor on
  an export-reachable prototype) that no in-universe call site dispatches
  to, and an export-reachable `class` origin that no in-universe `new`
  constructs, is an **uncalled export**: its parameters and `this` (for a
  class, its constructor's parameters and construction `this`) are
  `external_code` unknowns ("exported and not called inside the project;
  callers outside the project are not examined"), and its return or instances
  escape. This covers framework entry points such as route handlers, pages,
  server actions, controller classes and exported handler arrays, which only
  the framework calls.
- For a rest parameter, the external arguments enter its array's elements;
  the parameter binding still denotes its own allocated `rest` origin. It
  does not hold the arguments themselves or an externally allocated array.
- For every other export, outside use is not considered. This closed-project
  assumption is stated in every result as `coverage.assumptions:
  ["closed_project"]` and in the text header, so an agent can see that an
  export called both inside and outside the project is answered from its
  in-project uses only.

A second assumption, `unmodified_builtins`, bounds what code outside the
examined semantics can change. Its wording, stated exactly in every result:

> Built-in objects keep their standard properties and prototypes, and
> external code does not install accessors on, or change the prototypes of,
> project objects that never reached it.

- **Built-in objects** are those the implementation or host creates before
  project code runs and whose standard properties the modeled semantics
  consult without an unknown:
  - the prototypes of the built-in terminus table below;
  - %IteratorPrototype%, %ArrayIteratorPrototype%, %StringIteratorPrototype%,
    %AsyncIteratorPrototype% and %AsyncFromSyncIteratorPrototype%;
  - %Promise%;
  - the configured library's global `Symbol` with its well-known symbols.

  "Standard" means as ECMA-262 2026 and Annex B define them. Other host and
  library objects (`globalThis` and its other properties, `window`,
  `process`, DOM objects, and library globals such as `Object` and `Reflect`
  with their methods) are external values. The intrinsic %Promise% and
  `Promise.prototype` stay built-in, but calls of `Promise`'s methods
  (`Promise.all`, `Promise.resolve`) are external calls, like any built-in
  method. The analysis relies
  on none of their properties: a read of one is an external read, a call of
  one written in the source is an external call, and a store into one is an
  ordinary escape at the store.
- The assumption covers every change to a built-in object, whoever makes it,
  project code included. A project store into a built-in goes through a value
  received from external code (`Object.getPrototypeOf(o).k = v`,
  `Array.prototype.k = v`), so the result still reports the stored value
  escaping at that store (`--sinks`). Reads of the same key on other objects
  do not report it.
- A project object that **did** reach external code is not covered by the
  assumption's second clause. Its storage is exchanged with its escape
  unknowns, and an operation whose lookup passes it as a prototype reports
  the receiver leaving at that operation (unknown table below).
- The assumption removes these implemented relations:
  - entry through accessors installed on shared prototypes at every public
    property access;
  - a replaced iteration protocol at every iteration;
  - `in` through a changed prototype;
  - stores through unknown receivers changing every later read (V3f);
  - the `__proto__` setter changing later lookups;
  - and, as the assumption's basis, `then` and `constructor` on built-in
    prototypes during resolution.

  [The uncertainty design](value-flow-uncertainty-design.md#3-each-removed-relation-both-directions)
  gives the argument for each.

A third assumption, `source_semantics` (charter decision "Capability F Part
V: uncertainty model", item 3), bounds what the analysis takes the program
to be. Its wording, stated exactly in every result:

> The build preserves the semantics of the source, so down-leveling,
> module-format conversion and emit helpers behave like the constructs they
> replace.

- **What is modeled.** ECMAScript semantics for ECMAScript syntax, and
  TypeScript's semantics for TypeScript-only syntax under the project's
  options. That covers enums, namespaces, parameter properties,
  `export =` and `import x = require()`, JSX under the `jsx` options and
  pragmas, decorators under `experimentalDecorators` and
  `emitDecoratorMetadata`, JSON modules under `resolveJsonModule`, and
  imports as the binder resolves them under `esModuleInterop`. Apart from
  options that define semantics (the last bullet), the answer for a
  construct does not depend on the target or the module format.
- **What is not modeled.** The code TypeScript emits in place of a
  construct for an older target or another module format:
  - helper calls, such as `Object.assign` for a spread below ES2018,
    `__rest`, `__awaiter`, `__classPrivateFieldGet` and the module interop
    helpers;
  - where those helpers come from: inline, from `tslib`, or under
    `noEmitHelpers`;
  - the globals their bodies read in the file's own scope;
  - CommonJS conversion: `require`, the `exports` stores, `__esModule` and
    `Promise.resolve().then(…)` for `import()`.

  If a build changes behavior through those paths, for example because a
  module's own `Object` or `Promise` shadows the global that emitted code
  reads, the result is outside coverage. The
  [uncertainty design](value-flow-uncertainty-design.md#7-runtime-evidence)
  records such cases (P41–P47) as the boundary of the assumption.
- **What it adds and removes.** It adds no implemented relation and removes
  none: the implemented value-flow already treats lowered private members
  as native. It keeps the revision from adding the target-dependent
  relations that candidates 7 and 8 specified:
  - emitted-code modeling of lowered constructs;
  - captured-global domains of inline helpers;
  - module-format interop deferrals;
  - the resulting precision losses below each construct's native target.
- **Options that define semantics.** `useDefineForClassFields`, which
  decides between define and assignment semantics for class fields, is
  modeled as V3p implements it. What decides is the option's effective
  value, including its target-dependent default (define semantics when unset
  at ES2022 or later, assignment below). TypeScript defines it as the semantics of
  the source's fields, not as a down-leveling.

All three assumptions appear in every result, whatever the flow reaches, as
`coverage.assumptions: ["closed_project", "unmodified_builtins",
"source_semantics"]` in JSON, and as `closed project, unmodified built-ins,
source semantics` after the universe in the text header.

**Adopted simplifying assumptions (note of 2026-11-23, V4p-1).** Beside the
three coverage assumptions, the charter ("Pragmatic correctness", "Adopted
simplifying assumptions") adopts six about code that ordinary projects
almost never contain. Where they and this Part disagree, they govern. A
result may be incomplete or wrong where a program relies on one; results do
not list them.

1. An object's prototype chain is fixed when it is created: a class
   instance follows its class's `extends` chain, and an object literal or an
   array has only built-in prototypes.
2. Getters and setters come only from class or object-literal syntax, and a
   data property is never later replaced by an accessor.
3. A computed key reads or writes the object's own properties, its elements
   and its class's members; it never names a special property such as
   `__proto__`, `constructor`, `then` or a well-known symbol.
4. `delete` does not remove a property for the analysis: a deleted property
   may still be read.
5. Only real promises are awaited or returned from async functions, so an
   object's own `then` is never called by `await` or by an async `return`.
6. Converting an object to a string, a number or a property key runs no
   project code.

Since V4p-1 the solver relies on assumptions 2, 4, 5 and 6, and not on 1
or 3. A public change of an object runs no lookup again
([evidence](value-flow-property-replay-evidence.md)), so a lookup does not
see:
- a data definition that later replaces an accessor, or own data that
  later shadows the inherited accessor or special write a store reached,
  including own data a computed-key member defines after the store
  traversed its owner (assumption 2 read in both directions, as the V4p-1
  brief's dropped list does: the charter's text names only data replaced
  by an accessor);
- a `delete` that ran after it (4);
- an `async_result` definition after its resolution was decided (5);
- a conversion hook installed as an accessor later (2, 6).

A `then`, `constructor` or iterator that a computed key may spell after the
probe or protocol read ran, including through external code after an
escape, still reaches it: a waiting list completes it without running it
again (`Solver::keys_arrived`), so nothing here relies on assumption 3.

One drop is a **removal under the charter's rule**, not an assumption: an
accessor declared under a computed key (`get [key]()`, `set [key](v)`,
`accessor [key]`) is installed when its key is resolved, while solving, and
a lookup that visited its owner before then does not find it. Assumption 2
does not cover it, since such an accessor is class or object-literal
syntax. It meets both conditions of the rule for removing existing
behavior: the reference corpus's `src` has no accessor under a computed key
(text search, 2026-11-24), and supplying it needs the replay of lookups
that V4p-1 removes. Its effect is silent: a read can be `complete` with no
result.

A prototype link made by a `__proto__` store still runs the lookups that
visited the object again, as an escape does; assumption 1 removes that in a
later increment.

**Assumption 7, the value-set limit (signed off 2026-11-24; relied on since
V7b, 2026-11-25).** Unlike 1 to 6, it affects ordinary code and is reported
in the answer:

7. A slot that more than a fixed number of distinct values reach is not
   tracked value by value. Once it holds that many, it takes no more and
   holds one located unknown with its own reason, `too_many_values`. Flows
   onward from the slot carry that unknown, and an answer whose selected
   flow passes through it is `partial` and names its location.

The rule, with one owner (`Graph::admits`):
- **Count.** A slot counts the distinct values it holds other than unknown
  markers, against one constant, `VALUE_LIMIT` = 256, chosen by
  measurement on the reference corpus
  ([evidence](value-flow-value-cap-evidence.md)). It is not an option.
- **Full.** A value that arrives at a slot already holding the limit makes
  the slot full: one `too_many_values` unknown located at the slot's own
  site, whose marker the slot holds like any other unknown's. The values
  it already holds stay and keep flowing. Markers are always taken.
- **Turned away.** A value that arrives at a full slot is not stored. It
  reaches the slot's unknown with the treatment a value reaching any exit
  unknown gets (`Solver::reach`): an object's storage is exchanged with it,
  and a function is entered with it at its parameters and receiver. So a
  callback dropped at a full slot has the unknown at its parameters. The
  escape is under the new reason (`Graph::escaped_externally`): an object
  that escaped only to such unknowns is not external, so a lookup on it
  adds no `external_code` unknown, since accessors come only from syntax
  (assumption 2). Its prototype escapes with it, as on any escape: code
  past the slot may call the methods it reaches through its fixed chain,
  so those methods are entered with the unknown.
- **Operations.** An operation that meets the slot's marker in an operand
  (a call through the slot, a property read or store on it, an iteration
  or call spread of it, an `await` or async return of it, a field
  initializer on it, a computed one included) makes a relay of the new
  reason rather than an unknown of its own (`Graph::reason_unknown`,
  `Solver::enter_relay`). Its operands are the slots where the operation
  met the marker: the receiver, the receiver's prototype link, the iterated
  or awaited value, or the protocol or `then` read that found it. A call through it is not a call of
  external code. A key, or a receiver of a read, store or `delete`, that
  carries only this marker reaches no Proxy trap and spells no special key
  (assumption 3).
- **Answers.** Any walk that passes through a full slot, or starts at a
  view that stands for one (`Graph::standing`), reports its unknown. A path
  carries the values still alive on it: past the full slots it crossed,
  `--sinks` lists a destination only if it holds one of the root's values
  that every one of those slots held, markers included, and stops at a full
  slot that holds none; `--sources` lists an origin only if every one of
  those slots held it and the root holds it. The values carried are only
  the root's own, as the walk's restriction admits them. A node keeps the
  union of the values alive on the paths that reached it and is visited
  again only when that union grows, so a search visits each node at most
  once per root value. A relay is
  reported as the full slots whose marker reached its operands: `--sources`
  walks on into the operands, and `--sinks` walks back from the operands of
  every relay it met, once, after the forward walk. A relay none of whose
  operands holds the marker is reported at its operation. An answer that
  reaches no full slot is unchanged.
- **After solving**, a slot that did not fill takes what a search's view
  replays into it, as before the limit, and never fills; a full slot keeps
  turning values away, which are not sent anywhere again. Views hold what
  they are given.

Which values a full slot keeps follows the order of arrival, which is the
same from run to run.

**Known imprecisions accepted by the user (2026-12-02, recorded by O1).**
Each arises on a rare shape and was recorded as a review obligation; the
user accepted it as a pragmatic-correctness assumption. Results do not
list them. Plan: "O1 status", which also lists the obligations closed or
still open.
- **Deferral-reason order** (V4p 1): when two deferral reasons reach one
  (`await` site, object) pair, `Solver::defer_resolution` keeps the first
  reason's escape, so the reported reason (`external_code` or
  `unsupported_semantic_form`) depends on arrival order.
- **A dynamic store into a RegExp** (V4p 2) that a later read of a special
  name (`flags`) reaches makes a `complete` answer `partial`.
- **The class-walk test's setup** (V4p 3) leaves `name` and `length`
  implicit in `a_class_walk_does_not_examine_again_the_names_its_reads_reserved`.
- **An extra unknown past a full slot** (V7b 1): a witness can report an
  unknown that only a value the slot turned away reaches on its path.
- **The wrong reason for a turned-away class** (V7b 2): a class a full slot
  turned away, or a derived class one of whose instances was, makes
  `super(…)`, lookups and calls on it report `external_code`.
- **A witness through a join** (V7b 4) can show a path that did not carry
  the reported value.
- **An extra inner default** (V4e-2 1): a default nested in a defaulted
  object pattern whose outer default defines the inner position is still
  listed as a possible source.
- **`--sinks` pruning at a defaulted element** (V4e-2 2): from a root whose
  slot is empty or holds only a known `undefined`, the search prunes or not
  at a `Defined` edge by the root's own values, so an ambient root later
  cleared with `void 0` misses the element and an uninitialized one keeps
  it. Since O1 this applies at a defaulted object key as well as at an
  array element.
- **A default in front of an array pattern that is itself `undefined`**
  (V4e-2 3, accepted with O1's shape A): an array pattern behind a default
  never iterates a known `undefined`, the default's own included, so
  `function first([id]: number[] = cachedIds()!)` called without an
  argument, where `cachedIds()` returns `undefined`, answers `complete` with
  no origin although JavaScript throws at `[id]`. The reference corpus has
  no array pattern with a default in front of it.
- **A non-literal `import()` past a full slot** (V7b 3, accepted with O1's
  shape C): the summary namespace stands for every module namespace only
  until a full slot keeps it; past that slot `--sources` names the slot's
  `too_many_values` and the import's own unknown but not the namespaces.
  Every `import()` in the reference corpus has a string-literal specifier.
- **Mixed positional tuples are not modeled**: array elements are
  index-insensitive, so `const [a, b] = [x, y]` gives `a` and `b` both
  values (104 of the corpus's 2,043 array patterns iterate such a literal).

The universe and the assumptions are part of every result's coverage.

### Values and slots

V3u review corrections (2026-10-29): library provenance is paired with the
resolved declaration's global scope, excluding ambient-module and namespace
exports. Selecting the intrinsic receiver retains a local external-value unknown
without adding an ambient effect to the admitted property read. Public guidance
qualifies the remaining non-well-known symbol deferrals. The rereview passed;
see owner acceptance below.

V3u implementation status (2026-10-29): the working tree now admits the
ECMA-262 2026 well-known symbol inventory through the configured library's
lexical global Symbol binding. Source owns dot/literal-element key spelling;
the binder owns declaration identity and Program library provenance. Runtime
symbol values are request-local primitives with canonical names, located at the
library global declaration (the earliest retained declaration in program order).
Typed text/symbol keys flow through the existing property and watcher owners.
Public symbol fields and steps add `key_kind: "symbol"`; text-key documents and
V3s unknown-key fields retain their shape. Explicit built-in symbol-member calls,
including Function.prototype[Symbol.hasInstance], stay external. The implicit
instanceof exemption is implemented in V3v below, pending engine review. `Symbol.metadata` is a proposal-only
library entry and remains external. Other protocols/private names/later V work
remain staged. [V3u evidence](value-flow-v3u-evidence.md) records scoped checks
and limits.

V3u owner acceptance (2026-10-29): run
`run-09d922dd-8812-4596-b28a-fc8317306c69` accepted candidate 2, tree
`915b92eebdd0dab55eed0608f4b63885e82affe7`, after engine format/lint
and blocking Astra xhigh rereview passed with no findings or advice. The owner
verified all 22 scoped hashes and the evidence against that tree. The final
16-test symbol suite, nine-root regression/inventory check and 15-test oracle
passed with zero skips. Full V3, C-V0, C-N1, Capability F and final resource
gates remain open.


V3v first-review correction (2026-10-29): the blocking finding exposed an
own-definition cutoff that dropped an inherited hook before a later static
field executes. Shared OrdinaryGet lookup now retains inherited candidates
beside own definitions, including distinct data/getter alternatives. Only
OrdinarySet retains the cutoff. The implicit built-in exemption is unchanged.
A distinct-hook Sources/Sinks reproduction failed before the fix; the authored
emitter fixture observes the inherited payload before the own field exists.
See the updated V3v evidence for final receipts and owner acceptance.

V3v implementation status (2026-10-29): the InstanceofOperator row now uses
shared property and call operations, with only its implicit Function.prototype
terminus suppressed in the member-classification owner. The operator keeps a
separate computed origin. Authored alternatives, getters, unknown storage,
late bases, effects and external uncertainty remain on the existing paths.
Primitive/noncallable candidates keep existing uncertainty rather than gaining
runtime execution semantics. Scoped proof and limits are recorded in
[value-flow-v3v-evidence.md](value-flow-v3v-evidence.md).

V3v owner acceptance (2026-10-29): run
`run-51a167a7-39d6-42be-af93-d4d5cda4694a` accepted candidate 2, tree
`fb3b1703e7af12b8bc5bed5888f1506d64730408`. Engine format/lint and blocking
Astra xhigh rereview passed with no findings or advice. The owner verified all
28 scoped hashes and the evidence against that tree. Final proof comprises
14 focused tests, 20 regression roots and 16 oracle tests, all with zero skips.
The shared-read correction retains inherited candidates beside own definitions;
stores keep their cutoff. Full V3/C-V0/C-N1/F and final resource gates remain open.

Value identity is the producing site, one per site regardless of how many
times it executes (context-insensitive origins).

| Origin kind | Produced by |
| --- | --- |
| `object_literal` | `{ … }`, including methods' and accessors' containing object |
| `array_literal` | `[ … ]` |
| `template_strings`, `template_raw` | the strings array and its separate raw array from `GetTemplateObject`, one of each per tagged-template site, both located at the template span. These are array-kind origins, distinct from authored array literals and each other. |
| `function` | function declaration or expression, arrow function, method, accessor, object-literal method |
| `prototype` | the own prototype object of a constructible ordinary function or class, with its owning function/class allocation identity; distinct from that callable object and from every instance. V3m selects ordinary function prototypes first. |
| `class` | class declaration or expression: the constructor object, whose fields are the static members. Each class origin also owns a distinct **prototype** origin (reported as "prototype of class C") holding the instance methods and accessors, so `static m()` and `m()` never share a slot. |
| `instance` | a `new` site, one per site; its prototype links come from the `prototype` property values of the constructible function/class origins its callee may hold (an object replacement is a candidate too; a primitive value uses the ordinary built-in fallback) |
| `async_result` | an async function or arrow (the promise its calls return) |
| `namespace` | a module namespace object (`import * as`, dynamic `import()`), a TypeScript namespace object (one per merged namespace), an enum object (one per merged enum). When a namespace or enum merges with a function or class, it has no origin of its own: its exported members are fields of that function's or class's origin, as the emit assigns them (`f.x = …`). |
| `rest` | a rest parameter's array (per function), an object or array rest pattern (per site) |
| `literal` | a string, number, bigint, boolean, `null`, `undefined`, regular-expression or substitution-free template literal |
| `symbol` | a well-known symbol (ECMA-262's Well-Known Symbols table: `Symbol.iterator`, `Symbol.asyncIterator`, `Symbol.toPrimitive`, `Symbol.hasInstance`, `Symbol.dispose`, `Symbol.asyncDispose` and the others), one origin per symbol, produced by reading that property of the global `Symbol`: an identifier whose lexical meaning, through binding, is the configured library's global `Symbol` declaration. The well-known symbols are fixed by the language, so this read is not an external read and reports no unknown. |
| `computed` | any other value-producing operator: arithmetic, comparison, `typeof`, `instanceof`, `in`, `void`, `delete`, `!`, untagged templates with substitutions, `for … in` keys, string iteration elements; also a RegExp literal's initial `lastIndex` at its allocation site, or a tagged template's raw/cooked string piece at its literal-token site (an invalid cooked escape is implicit `undefined`, not an origin) |
| `json_module` | a JSON module's value (one per JSON file); every property read from it yields the same origin and the origin's unknown-key field. That field receives every store into the value, so a JSON object or array mutated by the project, or by external code after it escapes, is still modeled |

Implicit `undefined` (a missing argument, an absent property, an uninitialized
binding, a function completing without `return`) is not reported as an origin.
Object identity questions do not depend on it, and narrowing (part N) owns
`undefined` at the type level.

| Slot kind | Identity |
| --- | --- |
| `variable` | One per binding symbol, by the lexical symbol identity `--references` uses: `var`/`let`/`const`, parameters, binding elements, catch and `for` bindings, function and class name bindings, enum and namespace names. An import or re-export is the same slot as its resolved target (live binding). |
| `field` | `(origin, key)`. A key is **known** when it is (a) a literal property name or literal element-access key, spelled by the existing owners `Source::effective_property_name_syntax` (`source/property_names.rs`, porting `getEffectivePropertyNameForPropertyNameNode`, signed numeric computed names included) and `Source::element_access_name_syntax` (`source/access.rs`, the syntax half of `tryGetElementAccessExpressionName`); (b) an identifier or property-access key expression whose value in the solution is exactly one string or number `literal` origin (the key is that literal's spelling, by the same owners) or exactly one `symbol` origin; or (c) a private name, by its declaring class. Any other key is **dynamic**. A literal name those owners refuse as unrepresentable (an unpaired surrogate, `UnrepresentableIdentity`) is also dynamic, with a located `unrepresentable_identity` unknown at the site; their other failures (internal, resource) stay whole-query failures, and none is discarded. No `ToPropertyKey` or constant evaluation is reimplemented. Numeric names are classified by `numbers.rs` (`isNumericLiteralName`): on array origins a numeric known key addresses the one index-insensitive **elements** slot instead of a field. Each origin also has one **unknown-key** field: it may hold a value written under any public property key. A (b) key whose slot later gains a second origin becomes dynamic; dynamic public reads include every public field and dynamic public writes go to the unknown-key field every known public-key read consults, so the solution only grows. |
| `elements` | One per array-kind origin, shared by all numeric keys under the field row's classification. It is distinct from every named field; its identity and location are its owning allocation, with no property key. |
| `return` | One per function origin. For an async function it is the **resolution** slot of its `async_result`. |
| `this` | One per non-arrow function origin, and one **construction `this`** per class (the instance being constructed, shared by its constructor, its instance field and `accessor` initializers, and arrows inside them). Static field initializers and static blocks use the class origin as `this`. |

Internal slots (expression values, the **thrown** slot of each function
origin and of each module or script top level, the all-arguments and
`new.target` slots of a function, each origin's keys slot, escape and
environment hubs) are never reported. A slot is **local** to a function when it is that function's
expression slot or synchronous return, or an uncaptured parameter, `this`
or binding declared in it. An arrow that uses `this` captures its enclosing
function's receiver. A nested write also captures a binding. Every other slot (module-level and captured bindings,
fields, elements including rest arrays', resolutions, thrown slots) is **global**.
The distinction drives call/return matching only.

### Authored private elements (V3ab)

Authored `#private` fields, methods, getters/setters and auto-accessors in admitted undecorated classes retain lexical declaring-class identity, including nested outer names and distinct instance/static receivers. Private access consults only installed private elements on the actual receiver; it does not search public prototypes. Base private state can belong to derived instances, while a derived constructor has no base static brand. Replacement receivers and late initialization use the existing construction and replay paths. Invalid brands and private accessor operations missing a getter/setter retain located unsupported uncertainty; external receivers retain their uncertainty. After propagation, an entered callable or initialized instance with an empty private receiver retains a located implicit-undefined boundary. Static initializers, static blocks and computed member names use the class definition’s surrounding execution entry, independent of explicit versus implicit constructors. Only callable bodies/parameters and instance initializer expressions require their own call/construction entry. This check does not enter an uncalled declaration or construct an unused class.

Private elements are not ECMAScript public property keys: public exact/dynamic access, unknown-key storage and public copying cannot address or enumerate them. This is language behavior, not a feature deferral. Conservative escape reachability still includes private state and callables. TypeScript `private`/`protected` modifiers remain erased public names. Private brand tests (`#name in receiver`) evaluate the operand and produce computed boolean origins without a private read or key conversion; they do not evaluate boolean constants.

Private field sites and field witnesses add `key_kind: "private"` and `key_class` (the declaring class's source location) beside the exact `key` and actual storage `owner`. Text prints the private name and declaring location. String and symbol output shapes are unchanged. Declaration selection projects existing readable storage without construction, initialization or an accessor call. Class-created private method functions and getter return slots remain readable before construction; this grants no receiver brand. Methods/getters support `--returns`; fields/auto-accessors and setters retain their existing rejection rules. The graph remains flow-insensitive: initialized receiver alternatives and earlier/later stores join, and uncalled bodies are collected. This is not temporal brand checking or runtime execution.

Lexical resolution is shared by the checker and runtime facts through Source's
`lookupSymbolForPrivateIdentifierDeclaration` operation and the binder's
`NativePropertyKey::private` / `GetSymbolNameForPrivateIdentifier`. Runtime
transfer does not instantiate the evaluator or inspect receiver types.
Private definitions reuse receiver initialization and the exact-name replay
watch; ordinary accessors and calls retain their existing argument/this edges.
Generated backing remains a different storage identity from any authored name.

### Transfers

Each row is one runtime rule; its owner is the ECMAScript operation or the
TypeScript emit transformer that defines it. The table is closed: the
operators listed under `computed` produce new values, statements without a
value transfer nothing, and **any other value-producing form is a located
deferral**: an `unsupported_semantic_form` unknown at its site, under the
located-deferral rule of "External code, escape and unknowns". The facts
owner has no silent default, so an implementation that has not yet handled
a form reports it instead of dropping its values. Code the language runs implicitly
(conversions, `instanceof`, disposal, getters and setters) has rows of its
own: no operator that can invoke code counts as `computed` without its row.

**Source semantics.** Each row gives a construct's ECMAScript semantics,
or TypeScript's for TypeScript-only syntax, under `source_semantics`
("Examined universe"). A row applies at every target and in every module
format. The analysis does not consult how TypeScript lowers a construct for
an older target, which helpers it emits, or how it converts modules. So an
ES2015 object spread is the spread row, an ES2016 async function is the
async rows, a private element at ES2021 is the private-element rules, and
`import * as ns from "./m"` in a CommonJS-output file is the import row.
Under `resolveJsonModule` a JSON module's namespace import and default
import are its `json_module` value, as the binder resolves them.


| Syntax | Transfer | Defining rule |
| --- | --- | --- |
| Initializer, `=`, `\|\|=`, `&&=`, `??=` | right value → target slot (logical forms keep the old value) | ECMA-262 assignment and logical assignment |
| `( )`, `as`, `!`, `satisfies`, `<T>e`, comma (right), simple/logical assignment expression | identity | TS type eraser (`tstransforms/typeeraser.go`); ECMA-262 |
| Arithmetic/bitwise/shift compound assignment, prefix/postfix `++`/`--` | read the admitted reference, convert its old value (and compound RHS), then store a new `computed` origin through ordinary binding/property assignment. Compound/prefix results share the stored origin. Postfix returns a separate converted-old `computed` origin; the stored new origin has role `write_back` at the same operator site. No numeric evaluation; no raw operand/hook-return identity flows into these results. | ECMA-262 Assignment Operators, Update Expressions, `GetValue`, `PutValue`, `ToNumeric` |
| `a ?? b`, `a \|\| b`, `a && b`, `c ? a : b` | both operands → the expression (no truthiness pruning) | ECMA-262 |
| `o.p`, `o?.p`, `o[k]` with a known key, `super.p` | for each origin on the in-universe lookup chain (the receiver's origins, then every candidate prototype origin): its field `p` **and its unknown-key field**; then the chain's **built-in terminus** (the table after this one). `super.p` starts at the home object's base link: the bases' prototype origins for instance members, the base class origins for static members, the built-in terminus for object-literal methods. An accessor calls its getter with `this` = the receiver (for `super.p`, the enclosing function's `this`) | ECMA-262 `[[Get]]`, `OrdinaryGet`, `MakeSuperPropertyReference` |
| `o[k]` with a dynamic key | union of every field, the elements slot and the unknown-key field, along the same chain, plus an `external_code` unknown for the built-in terminus. A dynamic key is a superset of every known key, so when its **possible keys** (below) include the string `__proto__`, the read also takes the standard `__proto__` getter branch below and yields the receiver's prototype links | same |
| Property write | own field of each receiver origin, with admitted array length handled by ArraySetLength conversion below; a setter on the chain receives a call instead; a dynamic key writes the unknown-key field (and the elements slot of array origins). `super.p = v` writes the receiver (`this`): its own field, or a setter found from the home object's base link, called with `this`. A write under `__proto__`, or under a dynamic key whose possible keys include the string `__proto__`, that may reach the **standard Annex B setter** (unless a definition of `__proto__` is **guaranteed present** on the receiver or its chain, below) stores into the receiver's **prototype links**: each object value of the right side becomes a prototype candidate, `null` adds the empty chain, other primitives change nothing. The setter is a built-in object's standard behavior, so it calls no project code and nothing escapes; on an external receiver it is a store into an external value, whose stored value escapes at the store. Later lookups on the receiver, and on objects inheriting from it, follow the new candidates | ECMA-262 `[[Set]]`, `OrdinarySet`, `MakeSuperPropertyReference`; Annex B `Object.prototype.__proto__` set |
| Object literal | members → fields; methods/accessors → `function` origins; `{...e}` copies every own field, the elements slot and the unknown-key field of `e`'s origins into the literal (getters invoked), at every target (`CopyDataProperties` creates own data properties, so an own `__proto__` key is a field, never a prototype link); computed literal keys → fields, dynamic keys → unknown-key field; a non-computed, non-shorthand `__proto__: e` member (Annex B) is no field: the literal's prototype links receive `e`'s object values, `null` adds the empty chain, other primitives keep `Object.prototype` | ECMA-262 `PropertyDefinitionEvaluation`, `CopyDataProperties`; Annex B `__proto__` property names in object initializers |
| Array literal | elements → elements slot; `[...e]` iterates `e` | ECMA-262 `ArrayAccumulation` |
| Call `f(a…)`, `o.m(a…)`, optional calls, tagged templates | for each `function` origin the callee may hold: argument *i* → parameter *i*; extra arguments → the rest origin's elements. A spread iterates its operand; its yielded values and every ordinary argument following a spread may reach each parameter at or after their minimum runtime position, plus rest elements. That minimum counts preceding ordinary arguments, with each spread contributing zero; array lengths and element indices are not tracked. Receiver → `this` (method calls; for `super.m(…)` the enclosing function's `this`, not the base prototype); return → the call's value. A tagged template passes its template strings array (one array-kind origin per tag site, elements `computed`, with an own `raw` field holding a second such array) then the substitutions. | ECMA-262 `ArgumentListEvaluation`, `EvaluateCall`, `GetTemplateObject`, `FunctionDeclarationInstantiation`, `MakeSuperPropertyReference` |
| JSX element, self-closing element, fragment | **The emitted call is authoritative.** The facts owner ports the call shape that TypeScript's JSX transform emits for the element and lowers it to that call, which is then dispatched as any call; it does not restate the layout. **Whether the transform runs:** `CompilerOptions.GetJSXTransformEnabled` (`jsx` set to `react`, `react-jsx` or `react-jsxdev`, in a JSX file). With `jsx` unset, `preserve` or `react-native`, the later toolchain is external: tag, attribute values, spread attributes and children escape at the element, and its value is an `external_code` unknown. **Classic or automatic, per file:** `ast.GetJSXImplicitImportBase`. A `@jsxRuntime classic` pragma gives classic. Otherwise automatic applies if `jsx` is `react-jsx` or `react-jsxdev`, if `jsxImportSource` is set, or if the file has an `@jsxImportSource` or `@jsxRuntime automatic` pragma; the base is the pragma's source, else `jsxImportSource`, else `react`. Everything else is classic, whatever the `jsx` option says. **Classic** (`visitJsxOpeningLikeElementCreateElement`): `factory(tag, props or null, ...children)`. The factory is `createJsxFactoryExpression`: the `jsxFactory` entity or `@jsx` pragma, else `reactNamespace` (default `React`) `.createElement`. A fragment's tag is `createJsxFragmentFactoryExpression`: the `jsxFragmentFactory` entity or `@jsxFrag` pragma, else `reactNamespace.Fragment`. Each name is read at the element by its lexical meaning. **Automatic** (`visitJsxOpeningLikeElementOrFragmentJSX`): `_jsx`/`_jsxs`/`_jsxDEV` and `Fragment` are imported, as `getImplicitImportForName` emits, from `ast.GetJSXRuntimeImport(base)` (`/jsx-runtime`, or `/jsx-dev-runtime` for `react-jsxdev`), resolved by the program resolver like an import declaration. Children go in a `children` property and `key` is a separate argument; the dev form adds the emitted source-location object and the enclosing `this`. When `shouldUseCreateElement` holds (a `key` after a spread), the element instead uses `createElement` imported from the base itself, with **classic** argument placement: `createElement(tag, { ...props, key }, ...children)`. **Arguments:** an intrinsic tag is a `computed` string; a component tag is its expression's value. Props is the object literal `transformJsxAttributesToObjectProps` builds, one `object_literal` origin per element at the opening element's attributes. Its attributes are fields, its spread attributes are copied as in `{...e}`, and inline object-literal spreads are flattened into it, so their getters become the props object's and run later with it as `this`. The `Object.assign` form that `transformJsxAttributesToExpression` emits below ES2018 is down-leveling, which `source_semantics` covers. Children are their expressions' values, with multiple automatic-runtime children in one `array_literal` origin at the children. An in-universe factory is entered with these arguments; an external one is an external call | TypeScript `jsxtransforms/jsx.go` (`visitJsxOpeningLikeElementOrFragmentJSX`, `visitJsxOpeningLikeElementCreateElement`, `createJsxFactoryExpression`, `createJsxFragmentFactoryExpression`, `getImplicitImportForName`, `shouldUseCreateElement`, `transformJsxAttributesToObjectProps`, `transformJsxAttributesToExpression`); `ast.GetJSXImplicitImportBase`, `ast.GetJSXRuntimeImport`; `CompilerOptions.GetJSXTransformEnabled` |
| Implicit conversion: admitted ArraySetLength values; template substitutions; binary `+` and every other arithmetic, bitwise and shift operator, with their compound assignments; unary `+`, `-`, `~`, `++`, `--`; relational operators; loose equality and inequality when the other operand may hold a primitive other than `null` and `undefined` (an external or unknown operand may, so the conversion is emitted for it); every dynamic key (computed property names, element access, the `in` left operand, computed destructuring keys) | for each non-primitive origin the operand may hold: implicit calls of the methods its lookup chain gives for `[Symbol.toPrimitive]` (one `computed` hint argument), `valueOf` and `toString` (zero arguments), with `this` = the operand, exactly as an explicit `o.toString()` (so a terminus key also makes the call external and the operand escapes). All three are called: the order in which they stop is not modeled. The operator's own value stays `computed`. Primitive origins (`computed`, `symbol`, and every `literal` except a regular expression, which is an object) invoke nothing. | ECMA-262 `ToPrimitive`, `OrdinaryToPrimitive`, `ToNumeric`, `ToPropertyKey`, `IsLooselyEqual` |
| `a instanceof C` | for each origin `C` may hold: an implicit call `C[Symbol.hasInstance](a)` through `C`'s lookup chain, `this` = that origin. The terminus `Function.prototype[Symbol.hasInstance]` is language-defined (`OrdinaryHasInstance` reads `C.prototype` and `a`'s prototype links and runs no code), so it transfers and escapes nothing. An external or unknown `C` makes the call external: `a` escapes. | ECMA-262 `InstanceofOperator`, `OrdinaryHasInstance` |
| `using x = e`, `await using x = e` | at the end of the scope, an implicit zero-argument call `x[Symbol.dispose]()` through each origin's lookup chain, `this` = that origin. For `await using`, both `x[Symbol.asyncDispose]()` and `x[Symbol.dispose]()` are called (the latter is the fallback when the former is absent, its result awaited), and the results are resolved; which one runs is not modeled | ECMA-262 `AddDisposableResource`, `GetDisposeMethod`, `DisposeResources` |
| `new C(a…)` | for each `class` origin: the site's `instance` origin → the class's construction `this`; arguments → constructor parameters; instance field initializers → instance fields; parameter properties → instance fields (`tstransforms/runtimesyntax.go`); an implicit derived constructor forwards its arguments to the base; `super(a…)` enters the base with the incoming construction receiver; its receiver/result candidates (including base object replacements) bind derived construction `this` and receive derived initialization. A class’s own explicit object return reaches the new-expression result, without becoming that class’s initialization receiver. A `function` origin under `new` behaves the same with its own instance. | ECMA-262 `EvaluateNew`, `[[Construct]]`; TS parameter-property emit |
| Class body | the class origin's field `prototype` holds its prototype origin, whose field `constructor` holds the class origin; methods/accessors → prototype-origin fields; static members → class-origin fields; static blocks and static initializers run with `this` = class; `accessor` fields → fields; the base class (the prototype origin's and class origin's own prototype links) from the `extends` expression's values; the class name inside its body → the class origin | ECMA-262 `ClassDefinitionEvaluation`; `estransforms/classfields.go` |
| `return e`, arrow expression body | value → the function's return slot (through **resolution** below for an async function) | ECMA-262 |
| Async function call; `await e`; async `return e`; `import()` resolution | the call's value is the function's `async_result`. Two resolution operations differ and are not merged. An `async_result` is **standard** when its `then` and `constructor` lookups, both watched full property reads, can yield only the built-in `Promise.prototype` members (no own, inherited, unknown-key or accessor candidate in the universe, and no unknown, later arrivals included; an escaped origin's fields and unknown-key field always count, because external code may define `then` or `constructor` on it). **PromiseResolve**, used by `await e`, `for await` over a synchronous iterable and the awaited results of `await using`: an `async_result` whose `constructor` lookup yields only the built-in contributes its own resolution slot without consulting `then` (the engine uses the internal `then`); otherwise the value goes through thenable resolution below. Every other value is resolved by thenable resolution. **Thenable resolution**, used by an async function's `return e` (into its resolution slot), by `import()` (the namespace) and by PromiseResolve's fallback, performs `Get(v, "then")` as a full property read on each origin (getters invoked). An escaped origin's `then` field and unknown-key field always count in that read, because external code may define `then` on it. If that read may yield any in-universe candidate (an own `then` on an `async_result`, a module namespace exporting `then`, an inherited, unknown-key or accessor `then`) or an unknown, the operation is a deferral at the site: the value escapes and the result receives the unknown (`unsupported_semantic_form` for in-universe candidates, `external_code` for unknowns). Otherwise a **standard** `async_result` contributes its resolution slot, and any other non-thenable origin contributes itself. An `async_result` whose `then` is the built-in but whose `constructor` may be a project value is a deferral at the site: the built-in `then` performs `SpeciesConstructor`, which reads `constructor` and its `Symbol.species` and may run project getters with that object as receiver. No built-in terminus other than `Promise.prototype` has `then`, and `unmodified_builtins` keeps it standard. All lookups are watched, so later candidates replay. Rejections follow the `throw` row | ECMA-262 `AsyncBlockStart`, `Promise Resolve Functions`, `NewPromiseResolveThenableJob`, `PromiseResolve`, `Await`, `ContinueDynamicImport` |
| `throw e`; `catch (x)`; rejection | V4f implements synchronous throws across calls and rejection through `await` and async `return`. A known project promise contributes its possible rejection even when external code holding it makes the fulfillment lookup a deferral. A generator body’s thrown slot reaches the generator call’s row-16 iteration deferral; an async generator also has the async host exit. Disposal scopes, `for await` and dynamic-import rejection remain deferred. The full design sends the value → the **handler** of the throw site. That is the catch binding of the innermost enclosing `try … catch` whose **try block** contains the site in the same function; else the innermost enclosing `using` scope (below); else the thrown slot of the site's owner. **Owners:** a function body and its parameter defaults belong to that function; instance field and `accessor` initializers belong to the class's constructor (explicit or implicit, so they reach the `new` or `super(…)` site); static blocks, static initializers, computed member names, decorators and the `extends` expression belong to the code around the class definition; module or script top-level code belongs to its top level. Every dispatched call (implicit calls included) adds callee thrown slot → handler of the call or operation site. **Rejection** is the thrown slot of an `async_result`'s function, routed wherever that `async_result` is resolved: PromiseResolve at `await`, `for await` or `await using` → handler of that site; thenable resolution in an async `return` → the returning function's thrown slot (a `try` around `return p` does not catch it); `import()` resolution → the module's top-level thrown slot → handler of the awaiting site. **`using` scopes:** a block, function body or module with a `using` or `await using` declaration is a handler of its own. Values thrown inside it, and by its dispose calls, go to the next handler outward, and also escape at the scope's first such declaration, because the runtime may wrap them in a `SuppressedError` (a built-in object whose `error` and `suppressed` fields hold them). `x` ← its handler's values and its own `external_code` unknown at the `catch` (the runtime and code outside the project may throw, including the `TypeError` of a nullish read). The thrown slots of escaped functions, uncalled exports, files and every async function feed a shared external terminal. A sinks walk reports one reachable exit at the function or file, including an async function whose rejection may reach the host. An object or callable reaching that terminal gets one external storage or entry unknown at its origin, shared across these exits | ECMA-262 `ThrowStatement`, `TryStatement`, `Await`, `Promise Resolve Functions`, `DisposeResources`, `HostPromiseRejectionTracker` |
| `new.target` | the **`new.target` slot** of the expression's this-container (`GetThisEnvironment`: an arrow uses its enclosing non-arrow function's slot). Construction dispatch stores the constructed callee there; `super(…)` forwards the incoming value to the base constructor's slot; an ordinary call stores nothing (implicit `undefined`). External entry of a constructible function or class (escape, or an uncalled export) stores the function itself and the entry's unknown (external code may construct it with any `newTarget`, for example through `Reflect.construct`). TypeScript rejects `new.target` in field initializers and static blocks (TS17013) | ECMA-262 `EvaluateNew`, `[[Construct]]`, `GetNewTarget`, `SuperCall` |
| `for (… of e)`, `[...e]`, array patterns, spread arguments | A project Map yields one index-insensitive entry pair per iteration site. A project Set yields elements. An iterator returned by a Map summary yields the keys, values or pair from that call site. Collection constructor arguments use this same iteration. For array protocol lookup, each operand origin first looks up `Symbol.iterator` as a full property read. When that read can yield only the built-in terminus (no own, inherited or accessor candidate in the universe, later arrivals included; an unknown-key field counts when the origin escaped, since external code may store under any key, and otherwise only if the possible keys of some dynamic store on that origin include that symbol), the **standard protocol** applies. For `array_literal`, `rest` and template strings array origins the standard array iterator performs `Get(O, index)`, so the yields are one numeric known-key read on the operand through the ordinary lookup row: its own elements, then along its prototype chain each candidate's elements or numeric fields, unknown-key fields, getters (called with the operand) and the read's unknowns at unknown or escaped candidates. An array whose prototype was set to another array therefore yields that array's elements too. A `json_module` origin yields itself and its unknown-key field (an escaped JSON array that external code extends therefore yields that code's unknown), and characters of strings are `computed`. When it may yield an in-universe candidate or an unknown, the iteration is a deferral at its site: the operand escapes, and the yields receive the unknown (the elements of an array operand are kept as well, because the standard branch may also run) | ECMA-262 `GetIterator`, `CreateArrayIterator`, `%ArrayIteratorPrototype%.next`, `CreateStringIterator` |
| `for await (… of e)` | as `for … of`, with `Symbol.asyncIterator` looked up first: the standard protocol applies only when both lookups can yield only built-in termini (an array has no built-in `Symbol.asyncIterator`). Then, for `array_literal` and `rest` origins, PromiseResolve of each element (the sync-to-async iterator awaits each value); otherwise a deferral as for `for … of` | ECMA-262 `GetIterator` (async), `CreateAsyncFromSyncIterator` |
| `for (k in e)` | `k` ← `computed` | ECMA-262 |
| Destructuring patterns (declarations, parameters, assignments) | property → field read; element → elements; rest → a new `rest` origin with copied fields or elements; defaults → also the default's value | ECMA-262 `BindingInitialization`, `DestructuringAssignmentEvaluation` |
| Parameter default | default value → parameter | ECMA-262 |
| Closures | a captured binding is its declaring slot | ECMA-262 environments |
| `import`/`export`, `import x = N.y`, `import x = require()`, `export =`, `export default e` | the binder's alias resolution (exact cross-file identity); `export default e` → a default-export slot; `import * as ns` → the module `namespace` origin whose fields are the export slots; `import("literal")` resolved by the program resolver → an `async_result` resolving to that namespace | ECMA-262 module records; TS module emit |
| TypeScript namespace, enum | `namespace` origin (or the merged function's or class's origin); exported members are its fields (emit rewrites them to property accesses); enum members' values → fields; numeric enums' reverse mappings → `computed` | `tstransforms/runtimesyntax.go` namespace and enum emit |
| Overloads, generics, type arguments | none: calls bind to the implementation's parameters; overload signatures and type parameters are erased | TS type eraser |

**Possible and guaranteed presence.** The graph is flow-insensitive, so an
own property definition is in general only *possibly* present: a `delete`
may have removed it, or the store may run before it exists. A definition is
**guaranteed present** only when all three of these hold:

- an object literal's own member made it on that literal's allocation, or a
  class's method or accessor definition made it on that class's prototype or
  constructor (both exist before any code can reach the object);
- no `delete` whose possible keys include its key may reach the owner;
- the owner never escaped, since external code may delete it.

Stores, instance field and `accessor` initializations, and definitions
through descriptors give only possible presence.

`OrdinarySet` stops at an own definition, which means it skips inherited
setters and the standard `__proto__` setter, only when that definition is
guaranteed present. Otherwise the store keeps the own branch together with
every inherited branch. With `{ ["__proto__"]: 0 }`, then
`delete o.__proto__` and `o.__proto__ = p`, the store therefore reaches the
standard setter, and `o`'s later reads find `p`'s fields. Reads keep own
and inherited candidates as before (V3v).

**Possible keys.** One operation decides which property keys an
operation's key may produce. It is `ToPropertyKey` applied to every value
the key slot may hold, later arrivals included, and it serves:
- the `__proto__` getter and setter branch of dynamic reads and writes;
- the protocol lookups (`Symbol.iterator`, `Symbol.asyncIterator`, `then`,
  `constructor`), when they decide whether an unknown-key field counts;
- the keys slot and key escape below.

No other owner decides these questions. Its outcome per value:

- **A string `literal`:** its exact spelling. **A number literal:** a
  canonical numeric string. **`null`, `undefined` and booleans:** their
  names.
- **A `symbol` origin:** that symbol.
- **A tagged template's string piece** (cooked or raw, a `computed` origin
  at its literal token): its exact value, as `syntax::template_cooked`
  decides. **A JSX intrinsic tag string:** its exact tag name.
- **A `computed` origin:** by its producing operator.
  - *Any string*: binary `+` and `+=` when an operand may be a string, an
    object or an unknown, untagged templates with substitutions, and
    `for … in` keys.
  - *A fixed set*: the eight `typeof` names, and single-character strings
    for string iteration.
  - *A canonical numeric string*: every other arithmetic, bitwise, shift,
    unary, update and compound result.
  - *`"true"`/`"false"`*: comparisons, `!`, `in`, `instanceof` and `delete`.
  - *`"undefined"`*: `void`.
  - *Any string*, the fallback: every other producer of a `computed` or
    primitive value. That includes standard accessor results such as a
    RegExp's `source` and `flags`, a function's or class's `name`, string
    index reads and string own properties, enum reverse mappings,
    `json_module` values, and any producer added later without its own
    class. Only `symbol` origins and unknowns can be symbols.
- **An object origin:** the possible keys of the primitive values its
  `ToPropertyKey` hooks return. The hooks are the implicit
  `[Symbol.toPrimitive]`, `toString` and `valueOf` calls the conversion row
  already makes, and their return slots feed this operation as values
  arrive. A hook found on a built-in terminus returns *any string*. An
  object therefore never counts as "no key": `{ [Symbol.toPrimitive]() {
  return "__proto__"; } }` used as a key may be `__proto__`, and one
  returning `Symbol.iterator` may install an iterator.
- **An unknown:** any string or symbol.

An index filled by `rows[i] = row` with a counter `i` has only numeric
possible keys, so it is neither a prototype store nor an iterator
installation.

Every in-universe lookup chain ends at an **external built-in prototype**
fixed by the origin kind:

| Origin kind | Built-in terminus |
| --- | --- |
| `object_literal`, `instance`, prototype origins, TypeScript namespace and enum objects | `Object.prototype` |
| `json_module` (any JSON value: object, array or primitive) | the union of `Array.prototype`, the primitive wrapper prototypes and `Object.prototype` |
| `array_literal`, array `rest`, `template_strings`, `template_raw` | `Array.prototype`, then `Object.prototype` |
| object `rest` | `Object.prototype` |
| `function`, `class` | `Function.prototype`, then `Object.prototype` |
| `async_result` | `Promise.prototype`, then `Object.prototype` |
| module `namespace` | none (null prototype) |
| `literal` | a non-null primitive's wrapper prototype (`String`, `Number`, `Boolean`, `BigInt`), then `Object.prototype`; null/undefined cannot be boxed. RegExp literals are objects with own storage and `RegExp.prototype`, then `Object.prototype` lookup; built-in execution remains external. |
| `computed` | the union of the primitive wrapper prototypes, then `Object.prototype` |
| `symbol` | `Symbol.prototype`, then `Object.prototype` |

- For each receiver origin, a key that is an **own key of its terminus**
  also reads the terminus, even when an in-universe field has that key (a
  flow-insensitive write under it may not have run yet): an `external_code`
  read at the site ("built-in member; external code is not examined"). So
  `p.then(cb)`, `m.get(k)` and `items.map(cb)` on an array the project did
  not create are calls to external callees: their receivers and arguments
  escape, `cb`'s parameter is an unknown at the call, and a later read of
  the receiver's elements is an unknown at that escape. The one exception
  is a summarized method call on an array or collection the project created (next item).
- **Built-in method summaries (V4h-1, V4h-2 and V4h-3).** Under `unmodified_builtins`,
  each receiver origin selects a summary by its allocation kind and method
  name. Project `map` and `set` origins use the collection rules below.
  Array summaries apply to `array_literal`, array `rest`, `array_method_result`
  and `entry_pair` origins. Template strings arrays and JSON values retain the
  external terminus. Such a call has a callee slot of its own, which every result
  of the member's read reaches; once solved, the read's slot also takes
  every relation leaving the callee, so the read's `--sinks` are the
  callee's whatever the receiver. The read itself still yields the terminus
  for every receiver (selecting `xs.map` reports it), but for such a
  receiver the terminus does not reach the call's callee; for every other
  receiver of the same call it does, and the call then enters external
  code as above (its receiver slot, arrays included, escapes as a whole, as
  before). The table, its one owner
  `value_flow/solve/builtin_methods.rs`, covers methods observed on these
  receivers in production. The array rows follow the
  [V4h-1 census](value-flow-array-methods-evidence.md) and the
  [V4h-3 census](value-flow-summaries-v4h3-evidence.md). The collection rows
  follow the [V4h-2 census](value-flow-collections-evidence.md).

  | Method | ECMA-262 definition | Summary |
  | --- | --- | --- |
  | `push` | `Array.prototype.push` | each argument, and each value a spread argument's iteration yields, joins the receiver's elements; the value is a `computed` number |
  | `map` | `Array.prototype.map` | the callback is called; the value is a new array of what it returns |
  | `flatMap` | `Array.prototype.flatMap`, `FlattenIntoArray` | the callback is called; the value is a new array of what it returns, flattened one level |
  | `filter` | `Array.prototype.filter` | the callback is called; the value is a new array of the receiver's elements |
  | `find` | `Array.prototype.find` | the callback is called; the value is one of the receiver's elements |
  | `forEach` | `Array.prototype.forEach` | the callback is called; the value is `undefined`, no origin |
  | `some`, `every` | `Array.prototype.some`, `Array.prototype.every` | the callback is called; the value is a `computed` boolean |
  | `slice` | `Array.prototype.slice` | a new array of the receiver's elements |
  | `flat` | `Array.prototype.flat`, `FlattenIntoArray` | without an argument: a new array of the receiver's elements flattened one level; `flat(depth)` is not summarized |
  | `includes`, `indexOf`, `join` | `Array.prototype.includes`, `Array.prototype.indexOf`, `Array.prototype.join` | a `computed` boolean, number or string; no project value flows and no argument escapes |
  | `unshift` (V4h-3) | `Array.prototype.unshift` | as `push`: each argument joins the receiver's elements; the value is a `computed` number |
  | `splice` (V4h-3) | `Array.prototype.splice` | each item (an argument from position 2 on, and every value a spread argument yields) joins the receiver's elements; the value is a new array of the receiver's elements |
  | `sort` (V4h-3) | `Array.prototype.sort`, `SortIndexedProperties`, `CompareArrayElements` | with a comparator, it is called with two elements, `Call(comparefn, undefined, « x, y »)`; the value is the receiver |
  | `reverse` (V4h-3) | `Array.prototype.reverse` | the value is the receiver |
  | `at`, `shift`, `pop` (V4h-3) | `Array.prototype.at`, `.shift`, `.pop` | the value is one of the receiver's elements |
  | `findLast` (V4h-3) | `Array.prototype.findLast` | the callback is called; the value is one of the receiver's elements |
  | `findIndex`, `findLastIndex` (V4h-3) | `Array.prototype.findIndex`, `.findLastIndex` | the callback is called; the value is a `computed` number |
  | `reduce` (V4h-3) | `Array.prototype.reduce` | one accumulator per call: `initialValue`, or without it an element, and every callback return; the callback is called with the accumulator, an element, a `computed` index and the receiver, `Call(callbackfn, undefined, « accumulator, kValue, 𝔽(k), O »)`; the value is the accumulator |
  | `entries` (V4h-3) | `Array.prototype.entries`, `CreateArrayIterator` | one `array_iterator` per call site, which yields one `entry_pair` holding a `computed` index and the receiver's elements |

  Library-global `new Map(iterable?)` and `new Set(iterable?)` create one
  `map` or `set` origin per site. `Map.set(k, v)` and `Set.add(v)` return the
  receiver. `Map.get(k)` reads any stored value. `Map.keys()`, `values()` and
  `entries()` create a `map_iterator` that yields keys, values or an
  `entry_pair` array. Direct Map iteration yields pairs and direct Set
  iteration yields elements. A loop, spread, array pattern or collection
  constructor consumes those yields. Array positions mix, including the two
  positions of an entry. On both collections `has` and `delete` return
  computed booleans, `clear` has no project value, and `size` is computed.
  The `map_keys`, `map_values` and `set_elements` destinations name their
  owner. Field reads and object spread use ordinary property storage. Passing a collection to external code exchanges its contents with
  the unknown at the call. Other built-in calls keep their external boundary.

  A callback method performs `Call(callbackfn, thisArg, « kValue, 𝔽(k),
  O »)`: one call record per method call, dispatched by the call row like
  any call, whose arguments are the receivers' elements, a `computed`
  index and the receivers, and whose `this` is the `thisArg` argument (a
  free call's receiver without one). A project callback is entered there
  (an `async` one returns its `async_result`); any other callback value is
  a call to external code at the method call, into which the elements and
  the receivers escape. A summary applies only to a call whose callback
  and `thisArg` are not spread arguments. Flattening one level
  (`FlattenIntoArray`, depth 1) gives an array's elements, a JSON value
  and its unknown-key field (as its iteration does) and any other value
  itself. A new array is one `array_method_result` origin per call site,
  shared by every receiver, and is itself a receiver the summaries apply
  to. Elements stay index-insensitive. `join`'s `ToString` and `slice`'s
  `ToIntegerOrInfinity` run no project code (adopted assumption 6). A read
  that is not a method call's callee (`const m = xs.map`) is the terminus
  as before, and so is calling it later. Removal (`shift`, `pop`,
  `splice`) is not modeled: a removed element stays among the receiver's
  elements. `reduceRight`, `toSorted`, `toReversed`, `fill`, `copyWithin`
  and the other array methods keep their external boundary (V4h-3's census:
  `reduceRight` is not called in production, `toSorted` and `toReversed`
  less often than the least frequent summarized method).

  **`Array.from` (V4h-3).** A call `Array.from(items, mapfn?, thisArg?)`
  whose `Array` is the library global (`library_global_at`) and whose one to
  three arguments are not spreads is decided per value of `items`
  (ECMA-262 `Array.from`). A project iterable (an array origin the array
  summaries apply to, a `map`, a `set`, a `map_iterator` or an
  `array_iterator`) is iterated by the one iteration owner
  (`Solver::iterate`, as a `for … of` is), and the call's value is one
  `array_method_result` per call site holding what it yields, or with
  `mapfn` what `Call(mapfn, thisArg, « nextValue, 𝔽(k) »)` returns, the
  callback called through the call machinery like an array method's. Any
  other value of `items` (an unknown, an array-like object, a string, a
  template strings array or a JSON value), or none at all, makes the call
  today's external call: its callee slot is its own, reached from the read
  of `Array.from` only then, and its arguments, `items` as a whole, escape
  there. The summary lives in the same owner as the method table.
- The **standard `__proto__` getter** (Annex B `Object.prototype.__proto__`) is the one terminus accessor whose standard result can be a project value. A read of `__proto__` that reaches it yields the receiver's prototype links: a class or prototype origin, the base class of a class origin, a replacement prototype, or, for a built-in terminus, an `external_code` unknown at the read (the built-in prototype is an external value). Every other standard terminus accessor returns a primitive (`computed`) or throws, and is unchanged.
- Own properties the language defines on built-in kinds are not terminus
  reads: an array's `length`, a function's or class's `length` and `name`,
  and a string's `length` and indices are `computed`; a template strings
  array's `raw` is its second array origin; a class's or constructible
  function's `prototype` is its prototype origin (a function declaration or
  expression owns one, as a class does). `Function.prototype[Symbol.hasInstance]`
  read by `instanceof` is the one language-defined built-in behavior: it runs
  no code, so that read is not an `external_code` read.
- ArraySetLength admitted on an actual array receiver converts its incoming
  value through shared ToPrimitive dispatch (ToUint32 then ToNumber). Exact,
  value-resolved and arbitrary keys, super data stores and late receivers use
  ordinary property admission. An array on the lookup chain does not make a
  plain receiver an array; inherited setters retain their separate branch.
  Both numeric conversions use the existing may-call abstraction: no execution
  counts, stopping order, numeric evaluation or destructive element removal.
  Assignment keeps RHS identity; length reads remain computed, excluding raw
  unknown-key storage and hook returns. DefineField data can convert before
  the nonconfigurable descriptor failure; definitions without a value do not.
  See [V3af evidence](value-flow-v3af-evidence.md), including the native Node
  class-field versus downlevel-emitter observation. Final review is pending.
- RegExpAlloc creates writable, non-enumerable, non-configurable own
  `lastIndex`: one stable computed initial value at the literal plus every
  ordinary stored candidate. It is not a terminus. RegExp prototype accessors
  are getter-only; ordinary writes cannot create own data through them.
  Explicit class definitions can shadow configurable prototype properties.
  Nonconfigurable own-property redefinition keeps a located boundary.
- V3y implements reads for known string/number/boolean/bigint/well-known
  symbol primitives and the union of those wrappers for computed origins.
  Known-nullish metadata (including aliased void) prevents boxing. Nullish receivers and primitive stores keep explicit located boundaries.
  String indices use StringGetOwnProperty's canonical non-negative integral
  names below the decoded UTF-16 length, not array numeric-name abstraction.
  Computed origins may have string own length/indices without assuming a
  particular primitive type or literal spelling. Dynamic reads include possible
  computed string own values and external prototype uncertainty. No wrapper
  allocations, evaluator dependency or built-in method summary is introduced.
  See [V3y evidence](value-flow-v3y-evidence.md); independent review passed.
- Any other key found on no in-universe origin of the chain is implicit
  `undefined` (unreported), which keeps reads of absent optional properties
  quiet.
- The terminus key lists are one table in `value_flow/facts.rs`, taken from
  the current ECMA-262 edition and Annex B and recorded with that edition. A
  test checks the table against every member of the corresponding interfaces
  in the vendored TypeScript 7.0.2 libraries (`vendor/typescript-7.0.2-lib/`,
  the `lib.esnext` closure): every declared member must be a terminus key or
  one of the language-defined own properties above, or the test fails.

Dispatch is by value. A call's targets are the `function` and `class` origins
its callee expression may hold, so a call through an interface-typed receiver
reaches each implementation whose instance actually flows there, including an
object literal that matches only structurally, and nothing that merely has the
right type. A callee that may hold a non-callable origin contributes nothing
for it (the call would throw).

V3m implements ordinary function objects and their own prototype objects as an
accepted bounded increment under this contract. [V3m evidence](value-flow-v3m-evidence.md)
records focused checks and independent blocking Astra review of candidate 1.
Candidate 2 changed only a guide anchor and evidence prose, passed engine checks
and was accepted; that documentation follow-up was not independently re-reviewed.
Already examined functions gain exact own
fields and Function.prototype terminus classification; ordinary declarations
and expressions own a distinct prototype with a constructor back-reference.
Arrows and object methods/accessors do not gain an automatic prototype.
Prototype replacement remains a flow-insensitive own-field store. Neither new
instances nor class inheritance is included. The plan and frozen V3m handoff
retain explicit deferred effects for writes to non-writable name/length and
legacy caller/arguments; this does not claim general descriptor support or
milestone acceptance. Existing unknown symbol keys and __proto__ handling remain.

V3n is accepted within its bounded scope: ordinary function construction and
instance prototype lookup, with class syntax and `super` still deferred. It implements
the ordinary-function part of the `new` row, using the shared argument/receiver
entry and exact property/accessor owners. A construction site owns one
`instance`; the expression also includes object-valued explicit returns, never
primitive returns. Constructibility is a creation fact, not inferred from a
property named `prototype`. Internal prototype links follow the constructor's
candidate prototype values (including replacements and late arrivals), and
lookup keeps the original receiver through inherited methods/accessors.
The plan and frozen V3n handoff bound this work; [V3n evidence](value-flow-v3n-evidence.md)
records validation, independent blocking Astra review and acceptance. A later
instance-only export test and evidence prose passed checks; production bytes
retain their original review coverage, without claiming a new independent
review of the advisory changes.

V3o implements non-derived, undecorated class objects, explicit/implicit base
construction, and exact instance/static methods and accessors. The class origin
owns its prototype and the prototype constructor back-reference. Class calls
without new do not enter the body; ordinary methods remain callable and
nonconstructible. Shared construction this, binding, property, dispatch and
root owners implement this bounded portion of the class-body row.
Field initialization, parameter-property stores, static blocks, auto-accessors,
private/dynamic/symbol keys and derived/decorated classes remain explicit deferred
cases for subsequent increments. The V3o plan/handoff govern the slice;
[V3o evidence](value-flow-v3o-evidence.md) binds the focused checks. Independent
blocking Astra review passed with no findings or advice; the reviewed and
accepted tree is `478b928f66f43203dbff2977605c880185434fe5`. The owner verified
all 31 scoped hashes against that tree and current files.

V3p is implemented and accepted after independent blocking Astra review: ordinary exact public-key base-class fields,
identifier parameter properties and static blocks. It extends shared creation,
property and selection owners with receiver-aware initialization and field
projections. Class construction `this` owns instance fields even if the
constructor returns a replacement object; static initialization uses the class
origin. TypeScript's retained `useDefineForClassFields` and standard-field emit
options govern definitions versus assignments, erased/uninitialized fields and
parameter-property emit. The pinned emitter and authored runtime fixtures own
expected behavior; the analysis remains flow-insensitive. V3p does not add
inheritance, private names, auto-accessors or general descriptor mutation.
[V3p evidence](value-flow-v3p-evidence.md) binds the scoped tested bytes and
review coverage. Continuation run `run-1bfb2a89-d760-4ef0-a39c-f985918871ab`
accepted candidate 2 tree `26c1afed395e8d9176793ced8dcf8c6d870689e3` after
correcting stale guidance; format/lint and blocking Astra xhigh review passed
with no remaining findings or advice. The owner verified all 36 scoped hashes
and the evidence file against that candidate before this status update.
C-N1 and Capability F remain incomplete.

V3q extends the runtime graph with value-resolved class inheritance, implicit
forwarding, explicit super construction and exact class super property operations.
Lexical lookup bases and actual receivers remain distinct, as do construction
inputs, initialized receivers and final new results. Base replacements initialize
derived fields, while unrelated final returns do not become field owners. Null
heritage/prototype chains and invalid heritage stay explicit unsupported boundaries;
external bases retain the existing broad external entry/escape envelope. Selection
adds no execution. [V3q evidence](value-flow-v3q-evidence.md) records submission
checks and hashes. Review corrections establish inheritance-link slots before
lookup and preserve opaque replacement object identity in construction results;
opaque field initialization retains a located boundary. Run
`run-0a1e52e2-1f49-4ebe-81a1-ef7a0b33a874` accepted candidate 2 tree
`df735fdb9e21c1c20837f2a2bf4e917aa53e544c` with passing format/lint and
independent blocking Astra xhigh rereview, no remaining findings or advice.
The owner verified all 36 scoped hashes and the evidence file against that tree
before this status update. Full V3, C-V0, C-N1, Capability F and final
performance/footprint gates remain open.


V3r is accepted in run `run-c88ede1a-e1bd-46ad-ace6-1ae45b62a3a5`, candidate 2
tree `1e65870c770b849eed35fffd9c83537f829047ac`. Engine round 1 identified three
blockers: normalized-key descriptor collisions, late backing arrivals, and data
definitions replacing accessors on replacement receivers. Round 2 passed after
failing reproductions and corrections, with no remaining findings or advice;
engine format/lint passed. The owner verified all 58 scoped hashes and the
evidence file against the accepted tree before this status update.
[V3r evidence](value-flow-v3r-evidence.md) records 21 focused tests, nine regression
files and oracle 12/12 with zero skips. Full V3, C-V0, C-N1, Capability F and final
performance/footprint obligations remain open.

V3t extends the shared key, definition, descriptor, initialization and projection
owners to computed public members. Entity keys use the V3s singleton literal
rule and widen monotonically; dynamic data and descriptors remain separate.
Actual construction receivers own instance initialization and declaration-specific
backing; static members use the class. Brackets borrow solved readable storage
and returns without execution. Collisions retain candidates and explicit
uncertainty. [V3t evidence](value-flow-v3t-evidence.md) records scoped proof.
Run `run-ef41aa22-be90-49f0-8880-13d9c97b9213` accepted candidate 3 tree
`65eb0c6de0ed8b86670b21ac60aaa7666e5e1c31` after projection and guidance fixes.
Engine format/lint and blocking Astra xhigh review passed with no remaining
findings or advice. The owner verified all 38 scoped hashes and the evidence
file against that tree before this prose update. Full V3, C-V0, C-N1,
Capability F and final performance/footprint gates remain open.

### External code, escape and unknowns

Values leave the universe and re-enter it. The boundary is modeled soundly,
without describing what external code does, and **locally**: every unknown is
one graph node at one site where values cross between the project and code
outside the examined semantics (external code, or a construct this Part does
not model). It is joined to project slots only by edges at that site, and a
result reports exactly the unknowns its search reaches over those edges.
**No result reports an unknown that the selected flow does not reach.**

- An **entry site** is where a value arrives from outside: a read of an
  external value, the value of an external call or construction, a
  parameter or `this` of an escaped function or uncalled export, a field of
  an escaped origin, a `catch`, a script-global binding, or a deferred
  construct's result.
- An **exit site** is where a project value is handed out: an argument or
  receiver of a call whose callee may be external or unknown, a store into
  an external value or binding, a deferred construct's operand, the return
  or thrown slot of an escaped function, storage of an escaped origin, or a
  lookup that runs through an escaped prototype.
- `--sources` reports the entry unknowns reached backward from the root
  ("values may come from external code"); `--sinks` reports the exit unknowns
  reached forward ("may flow into external code"). Where external code shares
  a writable slot (an escaped field, a mutable script-global binding, an exchanged binding),
  its unknown is both an entry and an exit of that slot and is reported in
  both directions.

Escape:

- An origin **escapes** when it reaches an exit site. Escape is transitive
  over fields, elements, unknown-key fields, private state, descriptor
  callables, resolutions, prototype links, returns and **keys**.
- Each origin's internal **keys** slot holds every string and symbol value
  under which a public property is defined or stored on it by a computed or
  dynamic key: the key operand's values and its `ToPropertyKey` hooks'
  returns, for every receiver the operation reaches, later definitions
  included. External code can enumerate an escaped object's keys
  (`Object.getOwnPropertySymbols`), so the keys slot is storage like any
  other and escapes with its owner.
- **Escape is recorded by chained hubs.** Each escaped origin owns one
  inbound and one outbound hub; neither carries real origins, so neither
  joins two of its fields.
  - An ordinary exit site connects only to the hubs of the origins that
    reach it directly. For a thrown-slot exit, the slot points to a shared
    terminal with a witness at the exit. Each escaping object or callable
    links its hubs to one unknown at its origin. Its fields and held values
    share that unknown through the same hub chain.
  - An origin escaping because an escaped origin holds it is linked hub to
    hub with that holder, once per (holder, held origin) pair. It is never
    linked to each of the holder's escape sites.
  - Each writable storage slot of an escaped origin, including storage created
    later, connects to both of its origin's hubs. A promise's resolution slot
    is read-only and connects only to the outbound hub. External code can
    observe the value with which the promise settles.

  An origin's reported escape sites are therefore its own and, through the
  chain, those of every escaped origin that holds it. For a field of an
  escaped origin, `--sources` reaches them backward and `--sinks` forward.
- An escaped function is entered through its own hubs: its parameters,
  `this` and all-arguments slot receive the inbound hub. If it is
  constructible, its `new.target` slot receives the function itself and the
  inbound hub. Its return feeds the outbound hub and its thrown slot feeds
  the shared external terminal. Its body
  is modeled, so its writes to captured bindings are ordinary edges.
- An external or unknown value is itself escaped. A value stored into its
  field, element or unknown-key field escapes at the store, and so does a value
  assigned to a binding declared outside the universe: `req.user = user` on an
  external request, `globalThis.cache = map`, `window.state = s`,
  `process.env.KEY = v`, `module.exports = f`. Such a store says nothing about
  reads of other objects: a store into a built-in object is excluded by
  `unmodified_builtins`, and every other external object is read only as an
  external value.
- **A key passed to possible external code escapes.** A Proxy trap
  receives the property key. A trap is reachable in two cases:
  - a get, set or `in` whose lookup visits an unknown or an escaped origin,
    receiver or prototype candidate alike: external code may have given an
    escaped object a Proxy prototype, and `{ __proto__: ext }` gives a
    project object one directly;
  - a `delete` or definition, which does not traverse prototypes, whose
    receiver may hold an unknown.

  At that operation, the key operand's string and symbol values escape, as
  do those returned by its `ToPropertyKey` hooks; `ToPropertyKey` keeps the
  identity of strings and symbols. Late prototype arrivals and late escapes
  replay through the lookup watch. The result of `in` and `delete` stays
  `computed`.
- A `new` or `super(…)` whose constructor may be external, including the
  implicit constructor of a class whose `extends` value may be external, is an
  external construction with a bounded domain. Its arguments, the
  construction receiver (the site's `instance` origin) and the constructed
  callee (`newTarget`, the derived class) escape there. Its result, and
  `this` after `super(…)`, also receive an `external_code` unknown there.
  Through prototype links the derived class's prototype origin escapes too,
  so its methods are escaped functions whose parameters and `this` are
  unknowns (an external base may call them: an `EventEmitter` subclass,
  `stream.Transform` calling `_transform`, `React.Component` lifecycle
  methods, `Error` calling an overridden `toString`). A read that misses the
  in-universe chain of such an instance or class reaches the external base:
  an `external_code` read.
- **Lookup through escaped prototypes.** Consider a property load or store
  whose lookup visits, as a candidate other than the receiver, either an
  escaped origin or an unknown or external value. Examples are a prototype
  that reached external code, or a prototype link set from
  `{ __proto__: ext }`; external code may have installed an accessor there,
  or changed its prototype. The operation sends the receiver, and for a store
  the stored value, to one `external_code` unknown at that operation. Late
  escapes replay only the lookups that visited the origin.
- Thrown slots escape where the `throw` row says: at entry sites, at files,
  and at every async function.

**Located deferral.** A construct this Part does not model (a deferral) is
local. Its evaluated operands escape into one unknown at the construct
(step `escape`). Its own value, and every binding or target it writes,
receive that unknown. Every sub-expression and nested statement is still
modeled by its own rows. Constructs that reach more than their operands have
their own bounded domains:

- **Direct `eval`** can reach the whole environment of its call (ECMA-262
  `PerformEval`), and its domain is all of it:
  - every binding lexically visible at the call: imports, module and
    function scopes and catch bindings (script globals are already shared);
  - for its this-container (`GetThisEnvironment`, so an arrow's
    surrounding non-arrow function or class initializer, or the top level):
    the `this` slot, all-arguments slot and `new.target` slot;
  - the home object of a method, which escapes for `super` access.

  The domain is shared, not paired. Each scope that contains a direct
  `eval`, directly or in a nested scope, owns two directed **environment
  hubs**:
  - a *read* hub, a terminal like an outbound escape hub, fed by each of its
    own bindings and by its parent scope's read hub;
  - a *write* hub, carrying only unknown markers, which feeds each of its
    own mutable bindings and its parent's write hub.

  Each eval site links its unknown to its innermost scope's hubs (two
  edges), and a this-container's `this`, arguments, `new.target` and home
  object link once to the hubs of the container's body scope. An eval in
  one scope therefore never reaches a sibling scope's bindings. An origin
  arriving at a scope's read hub is linked to that scope's hub pair as a
  held origin (escape rule 3 of the uncertainty design), so an object held
  even by a `const` receives the write hub's markers in its storage
  (`eval("cfg.a = v")`). Edges are
  *O(bindings + scopes + eval sites)*, not their product. Private names in
  scope reach only objects already exchanged. The argument escapes, and
  the call's value is the unknown.
- **`arguments`** reads a function-owned slot that dispatch and entry fill
  with every argument.
- **Decorators.** A class with any decorator (on the class, a member, an
  accessor or a parameter) has one domain at its first decorator. The
  following escape there:
  - every decorator expression's value;
  - the class origin and its prototype origin;
  - the construction receiver of every construction of the class, since
    `addInitializer` callbacks and field initializer replacements receive
    each instance;
  - each decorated member's initial value;
  - with `experimentalDecorators` and `emitDecoratorMetadata`, every value
    that the metadata transformer serializes for a decorated declaration
    (`design:type`, `design:paramtypes`, `design:returntype`). TypeScript's
    `tstransforms/metadata.go` decides which declarations carry metadata, and
    `tstransforms/typeserializer.go` which type references become runtime
    values. Each such reference is a value read at the decorator, such as
    the class `Dep` named only in a constructor parameter's type.

  The class binding and each decorated member's slot receive the unknown.
  The class body is still modeled.
- **A non-literal `import()`** resolves to one **summary namespace** for the
  program, as well as its own `external_code` unknown at the call.
  - Field `k` of the summary is fed by export `k` of every in-universe module
    whose namespace has no `then` export. Its unknown-key field stays empty,
    because module namespace objects reject writes. A known-key read
    therefore finds only the modules exporting that name, and a dynamic read
    takes the union of every field, as any dynamic read does.
  - When the promise is not directly awaited, the summary escapes at the
    import call. A value held by one of its exports reaches that call in
    `--sinks`, even when the promise is unused.
  - A namespace exporting `then` is not fed in. Dynamic import may
    assimilate it, so it escapes at its `then` export's declaration.
  - Search reports the module namespaces the summary stands for, as origins,
    through report-only edges from each namespace to the summary.

The [uncertainty design](value-flow-uncertainty-design.md#5-families-local-treatment-of-every-envelope-trigger)
gives the treatment of each family, and which ones V4 replaces with
transfer rows.

| Unknown | Reason | Located at | Reported in |
| --- | --- | --- | --- |
| A read of an external value (a library global, an ambient declaration, an import resolving outside the universe or not at all, a binding with no examined definition, a host object such as `import.meta`) | `external_code` | the read (each use has its own; values the project writes to such a binding still reach its later reads through the binding) | `--sources` of the read's value |
| A property read on an external receiver | `external_code` | the property read | both for the property expression itself. Its value also receives the receiver’s unknown. A local binding initialized from the read reaches these entries in `--sources` |
| A write to an external binding or one with no examined definition | `external_code` | the write | `--sinks` of the written value |
| A call whose callee may be external or unknown, including a literal `import()` resolving outside the universe or to no program file | `external_code` | the call | `--sources` of the value; `--sinks` of each argument and the receiver |
| A read of a built-in member (a key of the origin's built-in terminus, or any dynamic key) | `external_code` | the read | `--sources` of the read's value |
| A value stored into a field, element or unknown-key field of an external value (an escape) | `external_code` | the store | `--sinks` of the stored value |
| External construction (arguments, construction receiver, constructed callee; result and post-`super` `this`) | `external_code` | the `new`, `super(…)` or class declaration | `--sinks` of the escaping values; `--sources` of the result and `this` |
| Storage of an escaped origin | `external_code` | ordinary escape sites and one unknown at the origin for external thrown-slot exits, including those reached through holders. The thrown-slot reason is `external_code` whichever exit the throwing function escaped through | both for writable fields, elements and the unknown-key field. Only `--sinks` reports the escape of a promise’s read-only resolution. Its `--returns --sources` still follows the values returned by the async function |
| A parameter, `this`, `new.target` or the arguments of an escaped function; its return | `external_code` | its escape sites (as for storage) | `--sources` of the parameters, `this` and `new.target`; `--sinks` of returned values |
| A parameter, `this` or `new.target` of an uncalled export, function or class (see "Examined universe"); its return or instances | `external_code` | the function or class declaration | `--sources` of the parameters, `this` and `new.target`; `--sinks` of the escaping values |
| A lookup that visits an escaped origin, or an unknown or external value, other than the receiver | `external_code` for exits, candidate’s reason for a load | the property operation | `--sinks` of the receiver and of a stored value. A load also takes an unknown of the candidate’s reason there in `--sources`, alongside the prototype’s escape sites. A value stored through an escaped prototype also reaches its escape sites in `--sinks` |
| A key passed to a possible trap: a get, set or `in` whose lookup visits an unknown or escaped origin, or a `delete` or definition on a possibly unknown receiver | `external_code` | the property operation | `--sinks` of the key's string and symbol values |
| A script-global binding (shared with every script in the realm) | `external_code` | the binding's declaration | both for a mutable binding; `--sinks` only for an immutable one |
| A `catch` binding (V4f, including its own unknown when no examined value is thrown) | `external_code` | the `catch` | `--sources` of the binding |
| External thrown slots of a file, async function, uncalled export or escaped function (V4f-c) | `external_code` | one reachable file or function exit per sinks walk through the shared terminal | `--sinks` of values thrown there |
| Deferred beyond V4f: values thrown in a `using` scope or by its dispose calls (the runtime may wrap them in a `SuppressedError`) | `external_code` | the scope's first `using` or `await using` declaration | `--sinks` of those values |
| A resolution (`await`, async `return`, `import()`) of an unknown, or a thenable resolution whose `then` lookup may find an in-universe candidate (including an own `then` on an `async_result` or a namespace exporting `then`, and PromiseResolve of an `async_result` whose `constructor` may be a project value) | `external_code` / `unsupported_semantic_form` | the `await`, `return` or `import()` | `--sources` of its value; `--sinks` of the resolved value |
| Synchronous iteration (`for … of`, spread, array pattern) of an unmodeled iterable, including a string. Arrays, JSON values, project Maps and Sets and modeled Map iterators have transfers. An array whose iterator lookup may find project code or an unknown also has an iteration boundary | the reason of the unknown operand or iterator lookup, including `external_code` for a project array whose iterator lookup reaches an external unknown. A known unsupported operand or project iterator candidate gives `unsupported_semantic_form` | the iteration | `--sources` of the yields; `--sinks` of the iterable |
| A located deferral: generators and `yield`, and other forms not yet modeled | `unsupported_semantic_form` | the construct | `--sinks` of its operands; `--sources` of its value and targets |
| A `for await` statement (interim) | `unsupported_semantic_form` | the statement | `--sinks` of the iterable and `--sources` of the loop target |
| A `using` or `await using` resource (interim) | `unsupported_semantic_form` | the resource declaration | `--sinks` of the resource. The binding retains its initializer’s identity |
| Decorators: the domain above | `unsupported_semantic_form` | the class's first decorator | `--sinks` of decorator values, the class, its prototype, its instances, decorated initial values and metadata-serialized classes; `--sources` of the class binding and the decorated members |
| Direct `eval`: the environment domain above, through its scopes' environment hubs | `unsupported_semantic_form` | the call | both, for each visible binding and the this-container's `this`, arguments and `new.target`; `--sinks` of the home object |
| `arguments` | `unsupported_semantic_form` | the expression | `--sinks` of every argument of every call to its function; `--sources` of the expression |
| A non-literal `import()` may load external code. Its summary namespace escapes if the promise is not directly awaited. A namespace exporting `then` may be assimilated | `external_code` | the call for the external resolution and the escaping summary, the `then` export for assimilation | `--sources` of the resolution at the call, alongside the summary’s in-universe namespace origins. `--sinks` of the summary’s exports at the call when the summary escapes. The namespace with a `then` export and its exports reach that declaration in `--sinks` |
| A JSX element whose factory is external (an external call: tag, props and children escape), and every element where the transform is off (`jsx` unset, `preserve` or `react-native`) | `external_code` | the element | `--sinks` of the arguments or operands; `--sources` of the element |
| A property name with no exact spelling (an unpaired surrogate); the key is treated as dynamic | `unrepresentable_identity` | the name | `--sources` of the load’s value or `--sinks` of the stored value |
| A full slot (adopted assumption 7) | `too_many_values` | the slot | either direction when the walk crosses it. Earlier values continue and later arrivals stop there |

`with` stays a whole-input binder refusal. `new.target` is a slot (transfer
table), whose entry values are the rows above.

**No longer reported.** These implemented relations are removed. Each is
covered by a row above, excluded by `unmodified_builtins`, or reports
nothing because no project value crosses; the
[argument](value-flow-uncertainty-design.md#3-each-removed-relation-both-directions)
covers each in both directions:

- JSX as an unexamined external call: an element now reads its factory as
  TypeScript emits it, and an in-universe factory is entered;
- the global effect envelope (every effect at every runtime slot, every call
  as an external boundary, every conversion enabled once an effect exists);
- C-V0l's scoped consumers, which joined every external boundary to:
  - every script-global binding;
  - every value retained at another boundary;
  - every iteration (an iterable whose own or inherited protocol is a
    project value is now a deferral at its iteration);
  - every `in` test (the result is `computed`; a key that may reach a trap
    escapes at the operation);
  - every public property access (accessors through escaped or unknown
    prototypes are reported at the operation; the standard `__proto__`
    getter reads prototype links);
- capture exposure on entry of an escaped function;
- one use's unknown at every other use of a binding with no examined
  definition;
- nullish-base property reads (the `TypeError` is covered by the `catch`
  unknown);
- deletions through unknown receivers as effects (the result is `computed`;
  the key escapes at the operation);
- uninitialized keys and receivers (implicit `undefined` throws, or is the
  dynamic key);
- stores through unknown receivers acting on later reads of other objects;
- the `__proto__` setter as an external call (it now writes the
  receiver's prototype links);
- descriptor, heritage, initialization and private-receiver failures beyond
  their own field, class or operation;
- every throw reaching every `catch` (handlers, rejection routing and the
  escapes of the `throw` row replace it).

Built-in methods are external
like any other bodiless code: `p.then(cb)` escapes `p` and `cb`, so
`cb`'s parameter reports an `external_code` unknown at that call. The
exception is the built-in method summaries (V4h-1, "Built-in method
summaries" above): the array methods the reference corpus calls most,
on project arrays, and the V4h-2 methods on project collections, carry their values. Other built-in calls keep their external boundary. The likeliest first candidate is `x instanceof Error` (and `Date`,
`Promise`, `HTMLElement`, …): an external right operand makes its
`[Symbol.hasInstance]` call external, so `x` escapes, although the built-in
constructors inherit `Function.prototype[Symbol.hasInstance]`, which runs no
code. This is sound but expected to be a large source of `partial` results.

Uncertainty composes by propagation: unknowns are pseudo-origins in the same
graph. Propagation needs only an unknown's reason, never its identity, so a
slot carries at most one unknown marker per reason; the search recovers the
located sites from the edges. Each unknown is reported once per
`(reason, location)` with the witness path from the root, sorted by
location; a result that reaches any unknown is `partial`. Search checks
this representation over **unpaired** reachability. Suppose the root's
solution holds a marker of some reason and the reported `--sources` answer
has no unknown of that reason. Search then runs one backward traversal over
the same edges and filters, without call/return pairing. If that traversal
also reaches no located unknown of the reason, the query fails with
`Internal` (exit 2) instead of answering `complete`. A marker that only
paired matching excludes (V6: `a = identity({})` beside
`identity(external())`) is legitimate, and `a` stays `complete`.

### Call/return matching

Dispatch and aliasing use a context-insensitive solution, but reported paths
pair each call with its own return: a path that enters a function through call
site *c* and reaches that function's return continues only at *c*. Without
this, every caller of `wrap(v) { return v }` would receive every other caller's
argument (evidence, probe 2: `wrap({tag:"A"})` reaches only `a`).

That is the whole guarantee. Which functions a call dispatches to is still
decided by the context-insensitive solution, so dispatch through a parameter or
field can combine callers: with `function F(cb) { return cb(1) }`, `F(a)` and
`F(b)`, the result of `F(a)` also reports `b`'s return. Such a path is a sound
over-approximation, not a proven execution; results never call paths
"realizable".

The search therefore runs in two modes over the value graph. A state is
`(slot, mode)`:

- **Free**: no pending call. Reaching a return continues at every call site
  that dispatches to the function.
- **Inside**: entered through a call edge. Reaching the return of the entered
  function stops; the call's continuation is supplied by a **summary**.

A summary of function origin *F* is the set of entries (each parameter and
`this`) from which *F*'s return is reachable through local slots and nested
summaries. Traversing a call edge in either mode adds the callee entry in
Inside mode and, when the summary holds, the call's value in the current
mode. Summaries are computed on demand and memoized
for the request; recursion resolves by fixpoint. Any path through a global
slot (a field, a captured or module binding) switches to Free, which is the
sound loss of context. Backward search is the mirror image.

The witness search matches ordinary project calls, methods, constructors and
project callbacks invoked by a modeled array method. It recognizes arguments
and receivers by the call step and the target entry, and a return by the
call's result slot. Async resolutions and `await`, thrown slots and handlers,
generators, escaped functions, implicit accessor and conversion calls, and
base construction through a derived class’s shared receiver retain Free traversal. An ambiguous call boundary also stays Free. A shared thrown
terminal reports its first reachable exit under pairing.

## Selection and roots

V3d anchor decision, 2026-10-28: for a computed property name, either bracket
selects its member declaration for value-flow; positions inside the brackets
keep their existing expression question. The shared Source owner identifies
the name and enclosing declaration, while Q4 retains its current selection
behavior. This supplies an anchor for the field-root row without new catalog
names: computed names remain absent from `--name`. V3d maps only existing
object-literal data fields; other runtime forms remain explicitly deferred.
Current V3d status, 2026-10-28: implemented through the library, the direct
CLI and the service, uncommitted; focused registered checks passed. It passed
blocking review round 1; all five optional advice items were applied and
passed checks without a new review. [V3d evidence](value-flow-v3d-evidence.md) records coverage
and limits. The rest of V3, C-V0 and V4–V8/D remain open; this does not
complete Part V, C-N1 or Capability F.

| Selection | Root |
| --- | --- |
| A declaration name of a variable, parameter, binding element, catch or `for` binding (by `--at`, or by `--name` where `--show`'s catalog has it) | its `variable` slot |
| An identifier in an expression, an import/export specifier name | the `variable` slot its lexical meaning resolves to (functions, classes, enums and namespaces included: their binding slot) |
| A function, method or authored accessor declaration, with `--returns` | its `return` slot (a getter's is its read value; a setter has none and is refused) |
| A class or constructor declaration, with `--returns` | the values of every `new` expression whose callee may hold that class |
| A function, method or class declaration without `--returns` | the slot holding the function or class object (its binding; for a method, its prototype-origin or class-origin field), whose sinks include the calls that invoke it and the `new` sites that construct it |
| A class field (auto-accessors included), parameter property, object-literal member or accessor name | its `field` slot over the origins that own it (a class member: every instance of that class and its subclasses, or the class itself for static members) |
| A property-access name, an element access's `]`, a call's `)`, `new`, `this` | that expression's value |
| A type position, interface or type-literal member, type alias, interface, type parameter | refused: `UnsupportedTarget`, "types have no runtime value; select a runtime declaration or use" |
| A JSON module position | not selectable (as `--type`) |

V3l selects the remaining ordinary object-accessor declaration roots. For an
admitted own descriptor, its field root denotes the **readable property value**:
`--sources` follows its getter's return origins and `--sinks` follows where those
returned values go on existing graph paths. Getter and setter names of a pair
identify the same owning field. A setter-only property's read is implicit
undefined; it contributes no origin or destination by itself. Setter inputs
remain separate, available at parameter/assignment roots. The field projection
retains existing uncertainty and supplies no invented invocation or receiver.
This refines the accessor row without changing data fields, function return
roots, normal runtime access or the current broad effect policy. The V3l plan
bounds implementation and proof. The implementation borrows the solved getter
return slot with owning-field metadata; a setter-only property has an empty
runtime root inside the effect envelope. It changes neither dispatch nor the
solved slot's receiver values. See [V3l evidence](value-flow-v3l-evidence.md)
for checked bytes. Round-2 independent Astra review and engine checks passed
candidate 2 tree `72d578bb73b91394e914f17e8f999d64bcc9bbb4`, accepted at
2026-10-29T08:34:38.678Z. All 22 latest scoped hashes match the accepted tree
and current bytes; this status update postdates acceptance.

`--at` reuses the shared syntax classification (`Source::select`) and the
lexical occurrence index. `--name` reuses the declaration catalog owner
`Project::declaration_name_sites` (`navigation.rs`), with the same FILE
narrowing, deduplication and candidate shape (`TypeCandidate`) that
`--type --name` reports, so the two operations agree on what is absent or
ambiguous. The checker-based `selection::select` is not used: it needs an
`Evaluator`, and a value root is a slot, not a type question. The mapping
above is the value-flow selection owner's only decision.

## Interface

```sh
tsparse --value-flow --project TSCONFIG (--name NAME [FILE] | --at [FILE:]LINE:COLUMN [FILE]) (--sources | --sinks) [--returns] [--direct] [--limit N|all] [--json [--pretty]] [-o OUTPUT]
```

- Exactly one of `--sources` and `--sinks` (usage error otherwise); `--returns`
  only with a callable or class selection (`UnsupportedTarget` otherwise).
- `--limit N|all` caps displayed results (default 200), unknowns (default 50)
  and steps per path (default 16), as a rendering decision only; JSON reports
  what was withheld under `display`. A cut keeps the first items in the
  answer's order and a path's first steps (`omitted_steps` marks a cut path).
  An ambiguous selection's candidates take the shared candidate cap (default
  50), as in every other selecting operation (V8a).
- No result filters in this delivery. A filter could not narrow the analysis
  without changing its answer, and the agent-facing display caps already
  bound output.

Text form: one block per result. A path lists its steps from the origin to
the root (`--sources`) or from the root to the destination (`--sinks`).

```text
value-flow sources of parameter deps (src/host.ts:12:28): partial — 2 origins, 1 unknown; universe: 4,275 searched files, closed project, unmodified built-ins, source semantics
origin src/app.ts:40:28 object_literal
  via argument 1 of src/app.ts:40:14 createRunHost(…)
origin src/test/host.test.ts:9:31 object_literal
  via argument 1 of src/test/host.test.ts:9:17 createRunHost(…)
unknown src/main.ts:5:3 external_code: createRunHost escapes to external code (argument 1 of register(…)); its parameters may receive external values
```

JSON (`--json`), one document, failures included as for other queries:

```json
{
  "operation": "value-flow",
  "outcome": "partial",
  "project": "/work/tsconfig.json",
  "selection": {"at": {"file": "src/host.ts", "line": 12, "column": 28}, "direction": "sources", "returns": false},
  "root": {"kind": "variable", "role": "parameter", "name": "deps", "location": {"file": "src/host.ts", "start": {"line": 12, "column": 28}, "end": {"line": 12, "column": 32}}},
  "results": [
    {"kind": "object_literal", "location": {"file": "src/app.ts", "start": {"line": 40, "column": 28}, "end": {"line": 40, "column": 52}},
     "path": [{"step": "argument", "index": 1, "location": {"file": "src/app.ts", "start": {"line": 40, "column": 14}, "end": {"line": 40, "column": 53}}}]}
  ],
  "coverage": {
    "universe": {"files": 4275},
    "assumptions": ["closed_project", "unmodified_builtins", "source_semantics"],
    "status": "partial",
    "unknowns": [{"reason": "external_code", "location": {"file": "src/main.ts", "start": {"line": 5, "column": 3}, "end": {"line": 5, "column": 29}}, "message": "createRunHost escapes to external code (argument 1 of register(…)); its parameters may receive external values", "path": [{"step": "escape", "location": {"file": "src/main.ts", "start": {"line": 5, "column": 3}, "end": {"line": 5, "column": 29}}}]}]
  }
}
```

- `results[].kind` for sources: an origin kind. For sinks: `variable` (with
  `role`), `field` (with `key` and the owning origin's kind and location),
  `elements` (with the owning origin's kind and location, without `key`),
  `return`, `this`, `invoked` (a call site that dispatches to a function in
  the flow) and `constructed` (a `new` site that constructs a function or class in the
  flow).
- `path[].step`: `assign`, `initialize`, `argument` (with a one-based runtime
  `index` only when fixed; omitted for spread-dependent positions and
  external entries),
  `parameter_default`, `receiver`, `return`, `field_store`, `field_load`
  (with `key`), `elements_store`, `elements_load`, `spread`, `destructure`,
  `rest`, `await`, `select` (a logical or conditional operand), `parameter_property`,
  `getter`, `setter`, `throw`, `catch`, `escape`. Each step is located at its
  syntax site.
- Ordering: results and unknowns by location, then kind; one result per
  origin or destination (the first witness in breadth-first order, ties by
  location). Service and direct answers are byte-identical.
- Exit codes through `cli::delivery::failure_code`: `complete` 0; `partial`,
  unselected (not found or ambiguous, with candidates), refused targets and
  the process watchdog's deadline and memory failures 1; usage, transport and
  internal failures 2.

Library: `Project::value_flow(ValueFlowRequest) -> Result<ValueFlowAnswer,
AnalysisError>` with `ProjectRequest::ValueFlow` / `ProjectResponse::ValueFlow`,
public types in `src/value_flow.rs`. The service carries it through the
existing `Action::Query`; no protocol change.

## Algorithm, resources and failure semantics

1. **Facts.** For each searched file in display order, the facts owner walks
   the file's captured syntax once (through `Source`'s syntax access) and
   emits its transfer facts (origins, slots, transfers, call and property
   sites, unknowns), resolving identifiers through binding. Syntax is released
   after each file unless an earlier demand holds it, as Q5 does; no tree
   outlives its file's pass.
2. **Solve.** An inclusion-constraint solution over the whole universe
   (Andersen-style) computes, for every slot, the origins it may hold;
   dynamic constraints (calls, field and prototype lookups, iteration,
   `await`, spreads) are added as values arrive; escape is propagated with it.
   A FIFO worklist with difference propagation and origins numbered by
   `(file display order, position)` makes the solution deterministic.
   Escapes and unknowns are added in a fixed order so that nothing is ever
   retracted: (i) solve the in-universe constraints with their escapes and
   external entries; (ii) from that solution, compute the export-reachable
   closure and the uncalled exports; (iii) inject the uncalled exports'
   unknowns and return or instance escapes; (iv) propagate to a fixpoint.
   Injected unknowns are pseudo-origins: they never create in-universe
   dispatch and never make an in-universe origin export-reachable, so step
   (ii)'s classification stays valid after (iv).
   **Growth.** Every entry, exit and deferral adds a constant number of
   nodes and edges at its site. Transitive escape is processed once per
   (escaped holder, held origin) pair through the hub chain. It is never
   repeated per escape site, so *C*, the number of such pairs, is bounded by
   the solution entries of escaped storage, which the solution holds anyway.
   Non-literal imports share one summary namespace, so an import adds one
   origin to its slot, not one per module. A read of field `k` through it
   receives every module's export `k`, which is the read's answer: that
   term is *A*, the summed sizes of those reads' answers. Direct `eval`
   reaches its domain through per-scope environment hubs, and each origin's
   keys slot receives one edge per keyed operation and receiver.

   Nodes are *O(N + X + Y + P + O + M)* and edges
   *O(N + X + Y + S + C + P + D + E + B)*, with *B* the bindings of scopes
   holding a direct `eval`. Here *N* is the examined program,
   *X* and *Y* the exit and entry sites, *P* the property operations, *O*
   the escaped origins with storage slots *S*, *D* the dispatch pairs, *M*
   the modules and *E* their exports. Solver work is the same order plus
   the solution's entries, including *A*; unknowns add at most one marker
   per reason per slot. No relation pairs every member of one project-wide set with every
   member of another. The plan names the generated shapes whose counted
   solver work must grow linearly
   ([uncertainty design, section 6](value-flow-uncertainty-design.md#6-cost)).
3. **Search.** A breadth-first, call/return-paired search from the root,
   forward or backward over the solved graph. Each `(slot, mode)` is visited
   once; summaries are computed per function on demand and memoized, so the
   search costs the part of the graph it touches plus the summaries of the
   functions it enters.

Every phase is request-local. The session keeps no graph or solver for
reuse. The response can arrive while that state is still resident. See
[Memory after a served request](#memory-after-a-served-request) for when
it is freed. Rejected alternatives that retain the graph are below.

Cost class: a value query examines the whole universe, so on the largest
projects it costs like `--constructs` (tens of seconds; measured 13.8–30.8 s
there), not like a warm `--type` (the envelope's 100–200 ms). That is
accepted for an exploratory question asked a few times per task; the
measurement gates (plan C-V0 and V7) bound it, and the skill documents it so agents do
not issue it in loops.

| Condition | Outcome |
| --- | --- |
| Deadline or memory threshold (the process watchdog, value flow's only budget) | The watchdog ends the process that ran the query: `semantic_deadline` or `semantic_memory_limit`, exit 1, whose remedy names the variable to raise (`TSPARSE_QUERY_TIMEOUT_MS` or `TSPARSE_MAX_MEMORY_MB`). Never a partial result: a truncated solution cannot support any claim. Through the service the client waits 300 s or, when longer, its own deadline plus 15 s, so a service with the client's deadline delivers its failure first (see "The client's wait" for the two accepted gaps). |
| Superseded request (the service answers while it checks its inputs, and an input changed) | `control.check()`, per file and every 65,536 worklist steps, stops the speculative answer (`Stop::Superseded`, reported as `Internal` and discarded); the caller receives the answer of the reloaded generation, never the stopped one. |
| Reparse failure of a searched file, binding capture failure | Existing input and binding failure kinds, whole-query. |
| An unsupported runtime form | A located unknown (`unsupported_semantic_form`), never a failure and never absence. |
| An internal invariant (a fact referring to a missing slot) | `Internal`, exit 2. |

There is no native recursion limit in V (no checker work), and no
"incomplete search" partial outcome: the only partiality is unknowns.

**Budget (user decision 2026-11-30, plan V7).** The process watchdog
(`src/process_limits.rs`: `TSPARSE_MAX_MEMORY_MB`, default 8,192 MiB, and
`TSPARSE_QUERY_TIMEOUT_MS`, default 120,000 ms, for every operation) is the
only value-flow budget. There are no count limits: the limits on solution
entries and edges, with their own failure kind, that this section once
listed were dropped before they were built (the plan's V7 entry keeps their
history). At four times the
corpus counts the watchdog would fire long before such a limit, and near the
corpus a count limit would refuse a slightly larger project even after its
user raised the memory variable. `crate::resources` keeps only
request-local depth. The graph's representation bounds stay: a slot holds
at most 256 values other than unknown markers, which are stored beside
them (adopted assumption 7, plan V7b; `Graph::admits`), and graph ids are
32-bit, a checked `Internal` failure past their range (`graph::narrow`). The cost on the
reference corpus and the measurements are in the
[budget evidence](value-flow-budget-evidence.md).

### The client's wait

(Plan V8b; owner ruling `51227961`.) Through the project service the client
waits for an answer 300 s or, when longer, its own environment's
`TSPARSE_QUERY_TIMEOUT_MS` plus 15 s. The one owner is `Wait` in
`src/service/mod.rs`, which reads the deadline through the watchdog's owner
of that variable (`Environment`, `Limits::deadline`).

The 15 s margin is for a service whose deadline fired to write that failure:
its watchdog notices within its 25 ms poll and writes within the 5 s socket
wait. So a client whose service runs with the same deadline receives
`semantic_deadline` (exit 1), never `transport.timeout`. A raised deadline
lengthens the wait: under `TSPARSE_QUERY_TIMEOUT_MS=600000` the client waits
615 s. Status and stop run no query and wait 300 s.

Two gaps were accepted as the owner signed them off:

- **A service started with other limits.** A service runs every request
  under the limits it started with, while its client waits by its own
  environment. When the two differ, `--doctor` reports it, and the remedy
  is to stop the service. A client whose deadline is shorter than the
  service's can then report `transport.timeout` for a request the service
  was still allowed to answer.
- **Time queued.** A service answers one request at a time. Time a request
  waits behind others on the same service counts against its client's
  wait.

### Memory after a served request

The service handles one request at a time. For value flow,
`ProjectSession::execute_then` delivers the validated answer while the
request still owns its solver and facts, including the graph. An obsolete
attempt is discarded before a retry. The watchdog stops and joins before
the service writes the response and shuts down the socket’s write side.
The client can read through EOF at that point. The serving thread then
drops the request state before returning to the loop, including on a failed
write. A cleanup panic goes to the service’s standard error. The session
retains no solver or graph. In direct mode the CLI flushes and exits and
the OS reclaims the heap.

Once cleanup finishes, `serve_connection` asks the release thread
(`tsparse-trim`) to return free pages to the system with
`allocator::release_free_memory`. glibc can otherwise keep pages in the
allocating thread’s arena. The service takes the next connection without
waiting for that trim.

- **After which requests** (`Answered::after`, the one owner).
  - A value-flow answer, a construction search (`--constructs`) and a
    reference search (`--references`). On the corpus these leave about
    1.7 GB, 1.5 to 2.1 GB and, for a member search, 0.4 to 0.6 GB free.
  - Any request that loaded a new generation: the first, and a refresh
    after an input changed. The release thread first waits until the state
    only loading used, which the load frees on a thread of its own, has been
    freed. The serving thread marks, without waiting, which of those frees
    had begun when it asks (`project::LoadsFreeing`), and the ask carries
    the mark to the release thread, which waits for those frees and no
    later one: a refresh that begins freeing before the release thread
    takes the ask does not put the release off. The release thread makes
    one release per distinct mark it holds, in order, so each queued load
    or refresh is given back once its own free ends. An ask that could not
    be delivered, because no release thread could start, keeps its mark
    until the next served connection delivers it. That free took 0.24 s on the corpus and outlasts a short first
    request: a trim at the answer gave back 188 to 219 MB, and a second
    one after the free ended 98 to 111 MB more.
  - Not after `--type` or outline requests, which left about 100 MB at
    most, reused by the next request. Show and edit requests were not
    measured; they do not ask for a release either.
- **Who waits** (T30-4 and owner ruling `01735c32`, option A).
  - The value-flow caller waits for neither step. A following request
    can queue for several seconds while the service drops the graph and
    solver. This counts toward the client wait. Validation and the next
    query’s watchdog start only after the drop. See the
    [T30-4 measurements](value-flow-t30-4-evidence.md).
  - A request that runs during the subsequent trim may also wait for an
    arena lock. The measurements below predate T30-4 and cover only
    the trim overlap. Trims took 106 to 137 ms after value flow (`module-const`),
    125 to 152 ms after a construction search, 71 to 91 ms after a member
    search, 8 ms after a search by name. After a load the probe made two
    trims, 32 to 35 ms at the answer and 33 ms once the load's free had
    ended (about 0.07 s together); the single trim the service makes after
    the wait was not timed on its own. An outline sent as a value-flow
    answer arrived took 107 to 155 ms, against 46 to 50 ms without a
    release; the figures after a construction search are in the
    [Linux checkpoint](flow-corpus-checkpoint-linux.md#n-trim-memory-given-back-after-construction-searches-reference-searches-and-loads-2026-12-02).
  - The cause is glibc: `malloc_trim` holds each arena's lock while it trims
    that arena, and the next request's answering thread can be handed the
    arena the previous request used.
- **Startup.** The release thread starts before the service binds its
  socket, so a failure to start it is recorded as a startup failure.

The measurements are in the
[arena evidence](value-flow-arena-evidence.md#after-a-served-request) and,
for the requests N-trim added, the
[Linux checkpoint](flow-corpus-checkpoint-linux.md#n-trim-memory-given-back-after-construction-searches-reference-searches-and-loads-2026-12-02).

## Ownership

| Owner | Hidden decision | Must not know |
| --- | --- | --- |
| `project/semantic/value_flow/facts.rs` | The runtime transfer of every syntax form (the table above), origin and slot identity at sites, unknown classification at sites. The one owner of "what this syntax does to values". It takes `&mut Source` for syntax access only; `Source` stays the checker-facing syntax owner and gains one read-only accessor to a file's captured tree and parents. Property-key spelling is not its decision: it calls `Source::effective_property_name_syntax`, `Source::element_access_name_syntax` and `numbers.rs`; lexical meanings (including the global `Symbol`) come from binding. | Solving, matching, output, checker semantics. |
| `project/semantic/value_flow/graph.rs` | Global ids for origins and slots, edge storage, the 256-value slot bound. | Syntax, presentation. |
| `project/semantic/value_flow/solve.rs` | Inclusion solution, dynamic dispatch, prototype lookup, escape propagation. | Selection, paths, output. |
| `project/semantic/value_flow/search.rs` | Local/global classification use, summaries, call/return-paired paths, witnesses, unknown collection. | Syntax kinds, rendering. |
| `project/semantic/value_flow.rs` | Root selection mapping (over `Source::select`, the lexical occurrence index and `Project::declaration_name_sites`, sharing their ambiguity and candidate rules), result assembly, ordering, outcome and coverage. | Transfer rules. |
| `src/value_flow.rs` | Public request/answer types. | Analysis. |
| `cli/value_flow.rs` and the registry entry | Text rendering, caps, flags. | Analysis. |
| Binding (existing) | Lexical meanings, alias and module resolution, searched-file policy. | Values. |

Composition: `Project::value_flow` → `semantic::value_flow` (the existing
`worker`, with `Source::new(CheckerInputs::from_project(..))` and no
`Evaluator`) → `value_flow::search`. Part N's owners are listed in its
ownership table.

## Examples

**Ordinary, complete.**

```ts
// clock.ts
export function systemClock() { return { now: () => Date.now() }; }
// host.ts
import type { Clock } from "./clock-types";
export class RunHost { constructor(private clock: Clock) {} }
export function createRunHost(deps: { clock: Clock }) { return new RunHost(deps.clock); }
// app.ts
import { systemClock } from "./clock"; import { createRunHost } from "./host";
export const host = createRunHost({ clock: systemClock() });
```

`--sources` at `deps`: one origin, the object literal in `app.ts`, by argument
1 of `createRunHost(…)`; `complete` (no other caller, nothing escapes). The
`Date.now()` inside the arrow is external, but it is not on any path to `deps`.
`--sinks --returns --name systemClock`: the field `clock` of that literal, the
parameter `clock` of `RunHost`'s constructor (by `deps.clock` and argument 1),
the field `clock` of the `instance` at `new RunHost(…)` (parameter property);
`complete`.

**Wrappers are matched.** With `wrap(v) { return v }`, `const a = wrap(x)` and
`const b = wrap(y)`, `--sources` of `a` reports `x`'s origins only.

**Several targets, no guess.** `function pick(t: boolean): Sink { return t ? new
MemorySink() : new FileSink(); }` then `pick(flag).write(item)`: `--sources` of
the parameter of `FileSink.write` reports `item`'s origin, and so does
`MemorySink.write`'s. Both targets are reported because both instances may
reach the receiver; `flag` is not evaluated, and no single target is chosen.

**Types are not identity.** `const h = JSON.parse(text) as Host;` `--sources` of
`h`: one `external_code` unknown at `JSON.parse(text)`; `partial`. The assertion
relates `h` to nothing. `--sinks` of a `new RunHost()` never reaches a slot
because it is typed `Host`.

**External boundary.** `items.map((x) => send(x))`: `--sources` of `x`:
`external_code` at `items.map(…)` (the arrow escapes to `Array.prototype.map`);
`partial`, and the elements of `items` are not listed as proven sources.

**Escape-induced uncertainty.** `const opts = { mode: "a" }; configure(opts);
use(opts.mode)` with an external `configure`: `--sources` of `opts.mode`: the
literal `"a"` and an `external_code` unknown at `configure(opts)` (external code
may write `mode`); `partial`.

**An escaped object's field read later.** With `declare function register(o:
any): void;`, `const settings = { retry: { count: 3 } }`, `register(settings)`
at line 5 and, many lines later, `const policy = settings.retry`:
`--sources` of `policy` reports the inner literal (`field_store` `retry`,
`field_load` `retry`). It also reports one `external_code` unknown at
`register(settings)`, with witness `escape` at that call then `field_load`
`retry`, because external code may hold `settings` and replace `retry` at any
time. `partial`. `--sinks` of the inner literal reports `policy` and the same
unknown (it escapes with its container). Calls of `register` or other
external functions elsewhere in the file add nothing to either answer.

**Unrelated external calls stay out of the answer.** The generated file of
250 statements `ext(i)` (a `declare function ext(x: unknown): unknown`) and
250 reads `export const vN = o.a` of `export const o = { a: 1, b: 2 }`, which
is never passed anywhere: `--sources` of one read reports the literal `1`
(`field_store` `a`, `field_load` `a`, `initialize`); `complete`. Each
`ext(i)` call has its own unknown, which only a query reaching that call's
arguments or value reports. The implemented C-V0l model reports 500 unknowns
here (the read of `ext` and the call, for each statement) and builds 880,255
edges; the revised graph grows linearly with the statements.

**A retained callback is reported where it escaped.** `retain(callback)`
then `invoke()`, both external, where `callback(input) { saved = input; }`:
`--sources` of `saved` reports one `external_code` unknown at `retain(…)`
(witness `escape` there, then the assignment). External code may call
`callback` at any later time, including inside `invoke()`; the earlier
escape site covers every such call, so `invoke()` is not reported.

**An unrelated external call is local.** A JSX element `<Panel data={rows} />`
under an external runtime (React's `jsx` from `node_modules`) elsewhere in the
project makes `--sinks` of `rows` partial at that element
and nothing else partial. `--sources` of a local literal's field in another
function stays `complete`. With an in-universe factory (`"jsxFactory": "h"`
resolving to a project `h`), the element is a call of `h`: `--sources` of
`h`'s `props.data` reports `rows`.

**Unsupported form.** With `function* gen()`, `--sources` of `v` in
`for (const v of gen()) { … }` is `partial`. It reports
`unsupported_semantic_form` at the whole loop. Selecting the generator call’s
value reports its own deferral at `gen()`.
`gen`'s body is still modeled: its parameters receive the arguments of
`gen()`, and the values it yields escape at each `yield`.

**Built-in prototypes are assumed unmodified.** A library function `install()`
that installs a getter on `Object.prototype` (C-V0l's `scoped-boundary-stop`
runtime) or replaces `Array.prototype[Symbol.iterator]` can reach objects the
project never passed to it. The analysis does not report these:
`unmodified_builtins` excludes them, and every result states that
assumption. `--sources` of a literal's field read beside `install()` is
`complete`.

**A prototype that reached external code is not assumed.** With `class A {}`,
`inspect(new A())` external and a second `const a2 = new A()` never passed
anywhere, `--sinks` of `a2`'s instance reports an `external_code` unknown at
each read `a2.x` (external code may have installed a getter on `A.prototype`,
which escaped with the first instance), and `--sources` of `a2.x` reports the
unknown at `inspect(…)`.

**A read that may throw adds nothing.** `if (cfg) {} const p = cfg.path;`
with `cfg` possibly `undefined`: `--sources` of `p` reports `cfg.path`'s
stored values only. The `TypeError` the read may throw is no project value;
a `catch (e)` around it reports its own `external_code` unknown at the
`catch`.

**Implicit calls are calls.** With `class Id { constructor(private v: string) {}
toString() { return this.v; } }`, `const id = new Id("x")` and
``const label = `${id}` ``, the template converts `id`. `--sinks` of the `new
Id(…)` instance reports the binding `id` and `this` of `Id.prototype.toString`
(by the template's implicit `toString` call), and an `external_code` unknown
at the template: `valueOf` and `toString` are also keys of the
`Object.prototype` terminus, so the conversion also calls built-ins and the
instance escapes there. `--sources` of `this` inside `toString` reports the
instance and the same unknown; both results are `partial`, never `complete`
with the template's call missing.

**Stores into external objects escape.** In Express middleware,
`req.user = user` with an external `req`: `--sinks` of `user` reports an
`external_code` unknown at the store, not a `complete` field destination on
`req`.

**Async results resolve through promises.** With `async function g() { return
{ tag: "A" }; }`, `async function f() { return g(); }` and `const r = await
f();`, `--sources` of `r` reports the literal in `g` (via `g`'s return, its
resolution into `f`'s return, and the `await`), never `g`'s promise.

**A framework entry point is not complete by default.** For `export async
function GET(req: Request)` with no caller in the project, `--sources` of
`req` reports one `external_code` unknown at `GET` ("exported and not called
inside the project"); `partial`, not a `complete` answer with no origins.

**No path versus unknown.** If `--sinks` of `token` is `complete` and does not
list `logger.secret`, the token cannot reach it within the universe. If the
result is `partial` with an escape at `send(token)`, whether it can is unknown.

## Alternatives considered

### Part N

| Alternative | Assessment |
| --- | --- |
| Keep the gate and admit families one at a time | Rejected. The gate refuses reads that merely cross unrelated guards, and per-family admission would be a second owner of "which narrowing is safe", duplicating the compiler's own dispatch. |
| **Remove the gate after a parity audit and port every missing branch** | Chosen. One owner per compiler operation; the remaining work is enumerable from `flow.go`. |
| A syntax-only guard screen | Rejected: not TypeScript's semantics, and a second decision owner. |
| TypeScript 7 as a production backend for narrowing | Rejected: the native backend is retained; TypeScript stays the oracle. |

### Part V boundary and precision

| Alternative | Ordinary caller's burden and hidden decisions | Coverage of current uses | Fit to the envelope | Decision |
| --- | --- | --- | --- | --- |
| No query; an internal helper for later features | None today, but nothing exercises the contract | None | — | Rejected: an unused helper proves nothing. |
| Add value aliases to `--references` | Agents could not tell an occurrence from a value relation | Partial | — | Rejected: changes exact reference semantics. |
| Target resolution by types (member relations, class hierarchy) | Simple | Misses structural implementations and anything cast or `any` | Cheap | Rejected: types are not evidence of identity or targets; silently incomplete. |
| Field slots by property name only | Simplest solver | Conflates same-named members across unrelated objects, the ticket's motivating problem | Cheap | Rejected. |
| **Allocation site × property key, inclusion solution with escape, call/return-paired search, request-local whole universe** | One query; one owner per rule | Callbacks, dynamic targets, fields, closures, async, modules | Request-local; measured before the representation is fixed | **Chosen.** |
| Demand-driven expansion (generate files only as the search needs them) | Same interface | Same, if every trigger is correct | Faster for local questions; a missed trigger silently drops a path | Deferred: only if measurement C-V0 or V7 fails its gate, as a separate design decision. |
| Keep the solved graph in the service per generation | Same interface | Same | Adds retained memory near the 2 GB ceiling and invalidation on every edit; no measured need | Rejected. |
| Call-site context sensitivity (k-CFA) for the solution | Same interface | More precise dispatch | Multiplies graph size | Rejected; matching in the search covers the common wrapper case. |
| Flow-sensitive reaching definitions for locals | A slot answer would vary by read position | `let` reassignment precision | Moderate | Deferred: most bindings in the target projects are `const`. |
| Summaries of built-in methods | Same interface | Fewer unknowns | Each summary is a hand-written model to prove | Taken for the array methods the corpus calls most on project arrays (V4h-1); project `Map` and `Set` (V4h-2); the rest deferred. |
| A global effect envelope, or C-V0l's scoped consumers relating every external boundary to every property access, shared binding, iteration, `in` test and other boundary's retained values | Same interface | Sound, but each corpus root listed all 1,140,013 unknowns; the scoped form took 19 s for 250 calls and 250 reads | Grows with the product of project-wide sets | Rejected 2026-11-10 (charter decision "Capability F Part V: uncertainty model"): **located unknowns under `unmodified_builtins`** chosen; [rejected variants of the assumption and the rest](value-flow-uncertainty-design.md#8-alternatives-considered). |

## Why this fulfills F and keeps downstream work separate

F is satisfied when (a) every type consumer gets TypeScript's flow-sensitive
answer, and (b) value relationships through assignments, calls, returns,
fields and closures are available with honest completeness. Part N delivers
(a) through the existing operations, with no new surface. Part V delivers (b)
through one query whose library operation later features can call. Q6
`narrows` (listing narrowing sites and handled union members), E4 dependency
threading (which needs routes, edits and import handling) and Q8 `tests-for`
(which needs test reachability policy) are not implemented and gain no flags
here. Exact reference semantics are untouched.

## Remaining exclusions

- Part N: none of its own. Existing T exclusions (JSX typing, generator
  inference, decorators, JavaScript and expando semantics) keep their reasons.
- Part V: external code's behavior (built-in summaries only for the array
  methods of V4h-1), generators,
  decorators, `eval`/`with`/`arguments`/`import.meta`, non-literal dynamic
  imports beyond the summary namespace, the behavior of external JSX
  runtimes, flow
  sensitivity of values, call-site context in the solution, and use of
  exported bindings by code outside the project. Each is reported as an
  unknown where the selected flow reaches it (an export that the project
  never calls is such an unknown). Three cases are assumptions instead, all
  stated in every result: outside use of exports the project does call
  (`closed_project`); changes to built-in objects, or external changes to
  project objects that never reached external code (`unmodified_builtins`);
  and behavior that down-leveling, module-format conversion or emit helpers
  add to the source (`source_semantics`).


## P3b public property continuation

P3b now carries completed property preparation/mode recovery through the
existing invocation-local public-summary sequence. The six-row root regression
and separate nominal-root/child-label reproduction passed after genuine
missing-cause REDs. Outer unsupported classification and the placeholder branch
remain unchanged; shared native read/name/mode operations and caps are untouched.
The [implementation record](property-summary-continuation-implementation.md)
records the pre-change cause audit, exact caller coverage, validation and review
status. No existing expectation migration was needed. Q5 validation is
compatibility coverage; new graph proof covers node labels at depths 1 and 2,
not omitted-edge labels. Other Q4 admissions and remaining F obligations retain
their separate owners; this uncommitted correction does not complete F.

### V3w implementation status


Implicit conversions (V3w) share ordinary property lookup and receiver-correct
calls for `[Symbol.toPrimitive]`, `valueOf` and `toString`. All three are invoked
conservatively; only `toPrimitive` receives one `computed` hint argument.
Untagged substitutions, non-mutating arithmetic/bitwise/shift/relational
operators, unary `+`, `-`, `~`, admitted element/public-definition keys and the
`in` left operand participate. Loose `==`/`!=` converts an operand only when
its opposite may hold a non-null/undefined primitive or an unknown, including
late arrivals and the existing global effect envelope. Effect-free object/object
and object/null/implicit-undefined controls do not convert. Primitive origins
invoke nothing; RegExp literals use ordinary object conversion hooks. Tagged substitutions retain identity;
strict equality, logical operators, `!`, `typeof` and `void` add no conversions.
Operators keep their computed origin. A known `void` result retains that public
origin but cannot enable loose-equality conversion, including through aliases
and returns. A logical assignment shares one key conversion and hint identity
between its separate load and store. Hook returns do not refine key identity:
singleton string/number/symbol eligibility and dynamic widening stay unchanged.
Built-in termini, external calls/escapes, getters and key operand effects remain
visible. Compound assignments, increment/decrement write-back, computed
destructuring and other protocols remain staged. Product analysis executes no
input. Full V3 and final resource/performance gates remain open.

Scoped evidence is in [value-flow-v3w-evidence.md](value-flow-v3w-evidence.md). The first blocking review returned three findings: known-undefined gating, conversion-site identity, and stale template help prose. Those corrections passed the independent blocking rereview.

V3w owner acceptance (2026-10-30 UTC): run
`run-46878b28-0252-435a-b510-4992238f345a` accepted candidate 2, tree
`489e7473f4230e545cb661cfb435d35ce5400e9a`. Engine format/lint and blocking
Astra xhigh rereview passed with no findings or advice. The owner verified all
21 scoped hashes and the evidence against that tree. The final 18 focused
tests, 16 regression roots and 17 oracle tests passed with zero skips.
Full V3/C-V0/C-N1/F and final resource gates remain open.

### V3x implementation status

Compound and update operators now share reference stores and V3w conversions.
Postfix has separate computed old/new origins at one site; the stored new
origin carries role `write_back`. Key evaluation identity and property effects
remain with existing owners. Focused proof is recorded in
[value-flow-v3x-evidence.md](value-flow-v3x-evidence.md). Engine format/lint and
sole independent blocking review passed; see owner acceptance below. Full V3/C-V0/C-N1/F and final resource gates remain open. No commit,
merge, release or performance campaign is included.

V3x owner acceptance (2026-10-30 UTC): run
`run-6a410510-c445-4598-9bef-dddbc5e3164a` accepted candidate 1, tree
`317a4c74c6ec76cd6a6d2cb0d95db08b6da970ae`. Engine format/lint and blocking
Astra xhigh review passed with no findings or advice. The owner verified all
20 scoped hashes and the evidence against that tree. The final 13 focused
tests, 20 regression roots and 18 oracle tests passed with zero skips.
Full V3/C-V0/C-N1/F and final resource gates remain open.

V3y owner acceptance (2026-10-30 UTC): run
`run-fb7b8e3b-5988-44b4-94cf-8ee6e08b421b` accepted candidate 1, tree
`08eec41dd02b12df4241dacc03f5ad7f923aba25`. The first reviewer was unavailable after
an archive queue failure; a fresh Astra xhigh seat completed the blocking review
with no findings or advice. The engine reused the candidate's passing format/lint
checks. The owner verified all 17 scoped hashes and the evidence against that
tree. Eleven focused tests, 24 regression roots and 19 oracle tests passed with
zero skips. Full V3/C-V0/C-N1/F and final resource gates remain open.

### Delete references (V3ac)

`delete` creates its own computed origin. ECMA-262 DeleteExpression evaluates
reference bases and computed keys (ToPropertyKey through the existing V3w
conversion owner) without GetValue of the target. Inner property reads remain
ordinary reads: `delete obj.p.q` can invoke `p`'s getter, but not `q`'s.
TypeScript-erased wrappers and parentheses preserve reference identity;
optional references differ from write targets and use a separate syntax
operation. The checker’s parenthesis-only `isDeleteTarget` and
`checkDeleteExpression` diagnostic questions remain unchanged.

Ordinary admitted object, array, function, class and primitive bases require no
payload transfer. Non-configurable own names may return false or throw under
strictness; neither outcome transfers a value from storage. Stored candidates
and descriptors remain as a flow-insensitive may approximation. Optional
chains join possible branches, including key effects, without predicting
short-circuit execution. Nonoptional nullish receivers retain a located throwing
boundary; implicit undefined requires the enclosing callable/initialization
entry, shared with private access. Private-name and super deletion retain an
invalid/throwing boundary and operand effects without private/prototype reads.
Binding-reference deletion retains its strict/environment boundary.
External or opaque receivers retain possible Proxy deleteProperty effects via
the existing escape envelope, without proxy simulation. No boolean execution,
evaluator dispatch, destructive storage update or new solver is introduced.

Optional delete chains guard only the receiver at each `?.`. An unguarded
continuation such as `delete obj?.p.q` retains a located nullish boundary when
`obj` may be non-null and `p` is nullish; a known nullish `obj` short-circuits
that continuation. Parentheses end the chain; erased outer wrappers preserve
the deletion reference. Known nullish optional callees skip dispatch, while a
non-null callable returning nullish leaves its continuation unguarded. The
existing conservative key-effect joining remains. Each required intermediate
read retains its own boundary before later guards: with `obj = {}`,
`delete obj?.p.q?.r` is partial at `.q`, while `delete obj?.p?.q.r` short-circuits.


### V3ad object-literal super properties

Ordinary object methods/accessors and lexical arrows now use the shared
GetSuperContainer/this-container and super-property facts. Base classes and
object methods share an empty internal lookup-only terminus; the existing
property owner classifies its keys. Object homes end at Object.prototype,
independently of their own fields and the invocation receiver's fields. Moving
a method preserves this lookup while call/property operations retain actual
`this`. Known absent keys contribute no origin; built-in reads/calls and the
`__proto__` setter retain external uncertainty and escape effects.

Keys, conversions, dynamic storage, logical/compound/update writes, actual
receiver descriptors, late values and declaration projections use existing
owners. Function-valued properties gain no home. Invalid super construction,
super-private and delete-super boundaries remain. Escaped homes and authored
prototype initializers/mutation keep the existing broad uncertainty envelope;
there is no modeled prototype mutation or external built-in summary.
[Scoped evidence](value-flow-v3ad-evidence.md) records the proof and limits.
Full V3/C-V0/C-N1/F and final resource gates remain open.


RegExp literals (V3ae) retain `literal` identity with ordinary object fields,
including exact numeric and well-known symbol keys. Own `lastIndex` starts as
one stable `computed` origin at the literal (`role: initial_value`, name
`lastIndex`); ordinary stores retain it alongside stored values without
conversion. Dynamic public operations share existing storage and private
isolation. RegExp/Object prototype reads and calls remain external even beside
an authored property. Getter-only prototype accessors such as `source` cannot
be replaced by direct assignment; class own definitions can shadow them.
A resolved `super` data store checks only the actual receiver’s own descriptor:
it can create an own field despite that receiver’s inherited RegExp accessor.
Successful data stores record candidate own-data existence and replay dependent
stores, retaining earlier and later candidates. These candidates do not prune
alternative inherited setters; explicit definitions retain their shadowing rule. Reserving a field for a read
does not define it; getter-only rejection waits for descriptor propagation.
Own data does not exempt a write that the storage classifier still defers,
including function `name`/`length` on constructor replacement receivers.
Nonconfigurable `lastIndex` redefinition remains an explicit boundary. Delete
keeps monotone storage and a computed result, without inferring success (strict
delete of `lastIndex` throws). Construction replacements, private stamping,
conversion hooks and escape traversal use the same object owners. No matcher,
method summary or intrinsic `RegExp` constructor is admitted; Promise remains V4.
