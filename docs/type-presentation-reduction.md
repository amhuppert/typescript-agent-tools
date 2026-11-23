# Display reduction: P0 proof, P1 design and public presentation

P1a implements the shared diagnostic preparation; its proof and historical
review dispositions remain in [flow-design-evidence.md](flow-design-evidence.md#p1a-native-display-preparation).
P1b now implements the public Q4/Q5 operation as an uncommitted candidate.
[Dedicated P1b evidence](flow-p1b-evidence.md) records the final-query REDs,
exact noLib/predicate migrations, graph/cache/Q5/boundary coverage, new compiler
controls and candidate gates. Round-one Opus review passed; its advisory
follow-up and fresh validation are recorded in that evidence.

P1b consumes the view's origin into its body and clears it from the dispatch
metadata. `summary_at` prepares each real visited node once; structural body
spelling does not re-enter for an origin. Root/Q5 and qualified graph-label
wrappers own invocation-local sequences and admit after cleanup. Existing
child boundaries retain deferred/failed-property identity through formatting;
no whole failure becomes an unsupported leaf. The reduction mechanism and
cache are unchanged, including the clean computed marker left by an
interrupted intersection walk. The earlier design and P0 observations below
remain historical proof/design material; future-tense implementation directions
are the accepted contract, with current disposition in the P1b evidence.

The existing graph source-suffix policy uses the established node's alias
provenance even when reduction changes its spelling: an aliased intersection
can therefore retain intersection identity and a label `never (file:line:column)`.
Its public summary remains `never`. The qualifier describes identity, not the
kind of the reduced spelling; omitted edges follow the same policy.

P2b now completes diagnostic preparation through the existing native serializer
using `NativeCompletion::and_then`, preserving raw/observed/cache ownership and
separate diagnostic bounds. Its [implementation record](diagnostic-continuation-implementation.md)
records both public REDs, 24 green outcomes, same-evaluator cache coverage and
final validation. Its round-one review passed; optional advice dispositions are
recorded there. It remains uncommitted. P2a remains historical accepted proof,
not the implementation's validation receipt.

The complete-summary sequence covers P1b preparation/reduction and P3b's
non-placeholder property preparation/mode continuation. P4b now also carries
expanded-list, parameter-display and return-display completions through that
sequence. P5b now carries union-formatting and diagnostic enum-spelling
completions through that sequence too, retaining the distinct native owners.
The [implementation record](enum-summary-continuation-implementation.md) records
same-expectation RED/GREEN for all seven accepted rows, staged union attribution,
and separate nominal-root graph child-label proof at depths 1 and 2. Q5 remains
compatibility coverage; omitted-edge-label recovery is not newly proved. The
[accepted P5a evidence](enum-summary-continuation-evidence.md) remains the
historical seven-row proof/design contract.
Within property display, only the separate placeholder branch retains its early
admission; no defect there is established, and a correction requires its own proof.

Diagnostic node-cache replay preserves the installing transform's acquired
locations, including the first String consumer's range. Only typed source-free
markers are attached on an observed return copy; “unobserved completion” does
not mean every cause lacks a location. The
[cache location policy](types-diagnostic-cache-evidence.md#diagnostic-node-cache-location-policy)
records the producer/cache/observer ownership and exact P2b control.

P0 is a compiler-proof and design increment, on HEAD `1d20353` plus the
preserved, uncommitted N0–N8b work. No production fix or product expectation
migration is included. Blocking Opus 5.5 xhigh review and engine format/lint
passed in round 2; its three optional documentation refinements are recorded
below and in the evidence. This is P0 proof/design approval, not production
conformance. The predecessor
`run-9efb9448-3de1-43d1-a04b-ac9b8dca604d` was cancelled only to change
the reviewer. Its first Fable review failed one finding after format/lint
passed. This continuation retains that evidence and resolves the finding and
two advisories below; earlier accepted Fable reviews are unchanged. The first
Opus review then found the incorrect satisfies admission claim and the omitted
diagnostic serializer owner. Round 2 passed both corrections.

The governing policy is already settled by `docs/types-design.md`, “Invalidity
follows data dependencies” and Q4's root/partial-child contract, reinforced by
the frozen P0 owner ruling. Display is a demand. A failed global dependency
consumed by display fails the query even when TypeScript prints a non-error
root. Initialization diagnostics alone do not invalidate unrelated queries.
The historical N3 finding is preserved in `flow-n0-n4-evidence.md`; its open
policy question is superseded by that ruling, not rewritten as historical fact.

## Envelope and chosen boundary

This is a local, single-author CLI and serialized per-project service, driven
by agents in separate worktrees. Semantic state is request-local; 4,000–8,000
inputs, roughly 460,000 declarations, 100–200 ms warm-query targets and the
existing memory ceiling make eager graph normalization inappropriate. Inputs
are hostile data; no network, persistence, concurrent checker, retry system or
new public option is needed. `ENVELOPE.md` owns these constraints.

Choose **one complete presentation operation**, using the existing evaluator's
reduction owner. Q4 presentation owns its retained node visits; the existing
`evaluation/native_display.rs` owner supplies the shared `typeToTypeNode`
entry/origin decision for both renderers. `evaluation/structure.rs` continues
to own what reduction means. The result is a spelling
of an established semantic identity, not a replacement semantic root. The
existing public `present`, `bounded_summary` and graph-label callers retain
simple interfaces. No caller must remember to reduce first or to suppress
recovery during display.

## Native operation and current call-site map

Pinned TypeScript Go 7.0.2 source is commit
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`, tag `typescript/v7.0.2`.
These line references are to that immutable source, not to a product port:

| Native operation/site | Current product owner/caller | P1 treatment |
| --- | --- | --- |
| `nodebuilderimpl.go::typeToTypeNode`, line 3198, calls `getReducedType` before primitive and alias dispatch unless `FlagsNoTypeReduction` | **P1a:** `evaluation/native_display.rs::type_display_view_completion`, called by `diagnostic_type_node` with its existing flags/admission; Q4 `presentation.rs::summary_at` now uses that preparation with reduction enabled | Extract the common node preparation in the existing native-display owner and route both serializers through it. Q4 always enables reduction; diagnostic flags retain their native meaning. No product `NoTypeReduction` mode. |
| `checker.go::getReducedType`, 21724; `getReducedUnionType`, 21749 | `evaluation/structure.rs::reduced_type_completion`; admitting `reduced_type` | Reuse the completion owner and its cache; expose only the visibility presentation requires. Do not duplicate the reduction algorithm. |
| `getPropertiesOfUnionOrIntersectionType`, 18766 → `getPropertiesOfType` → `getReducedApparentType`, 21768 → `getApparentType`, 21634 | composite property inventory, structure and global owners | Native inventory acquisition is part of reducing an intersection, including primitive apparent globals. It cannot be dropped to preserve old successful noLib answers. |
| `getGlobalType`, 1210; initialization at 1355–1356; lazy BigInt resolver at 1063 | `evaluation/globals.rs`, fixed slots and lazy global resolver | Keep producer provenance distinct from consumption. The native fallback is `emptyObjectType`, not necessarily `errorType`. |
| recursive `typeToTypeNode` children / `mapToTypeNodes` | `summary_demand[_result]` → `summary_at`; `summary_parts`, members and references | The same presentation entry handles each admitted child, then its reduced precedence. Preserve deferred-child issue identity. |
| substitution base, nodebuilder 3479–3480 | substitution arm now visits its base through `summary_at`; the independent `emitted_type_precedence` pass is removed | Base is a real new display-node visit. Reduce it through the same entry and use its emitted precedence; preserve `NoInfer` wrapping and byte rollback. |
| union display origin, nodebuilder 3409–3429 | `native_display.rs::type_display_view_completion` selects the structural body; diagnostic dispatch consumes it in-node, including Index origins. Q4 now consumes the same prepared body within its visit and derives precedence from its spelling | The same prepared display view supplies the structural body identity after alias dispatch in both renderers. Do not prepare/reduce the origin again; its constituent children are new visits. |
| root `TypeToString` | Q4 `present` and Q5 `bounded_summary`; Q5 target, instance, context and alternative callers in `constructs.rs` | One complete summary invocation, with one admission boundary. |
| type-node serialization plus product graph qualification | `graph_summary`, `Graph::node`, omitted-edge labels | Reduce label spelling only. Preserve original `TypeId` graph identity, actual node kind, edges, alias/origin metadata and existing source suffix policy. |

Native graph identity is not defined by TypeToString. The product's established
Q4 graph contract is the authority here: a node may remain an intersection
with a `never` label. Reducing a label must not merge nodes or turn an existing
graph root into a primitive. Q5's semantic enumeration and relations likewise
retain their actual types; its displayed summaries use this presentation owner.

### Same decision, separate renderers

The search for `typeToTypeNode`, `reduced_type` and `summary_origin` found the
existing diagnostic port, not just Q4's missing entry step. Under AGENTS.md's
same-question test, reducing a visited type before dispatch and replacing a
union by its origin **inside that visit** are the same native decisions.
Different output budgets do not justify duplicating those decisions.

P1a extracted a small preparation operation internal to the semantic
subsystem in `evaluation/native_display.rs`, with a doc comment naming
`typeToTypeNode`. The implemented operation is
`pub(in crate::project::semantic) fn type_display_view_completion(ty, reduce, consumer) -> NativeResult<TypeDisplayView>`;
its returned `TypeDisplayView` and `node()`, `metadata()` and `body()`
accessors have the same scoped visibility. The diagnostic caller uses all three;
P1b will use them from sibling presentation without widening model visibility.
It cannot be module-private because sibling `presentation.rs` will call it in
P1b; no crate-wide or external API visibility is needed.
Its completed value contains the actual node identity after optional reduction
and the structural-body identity (the union origin when present, otherwise that
node identity), plus the node metadata already needed by dispatch. It obtains
the native reduction completion from `evaluation/structure.rs`; computing the
body identity reads existing metadata only, never evaluates the origin. Its
contract names both phases: primitive/alias selection uses the node identity;
only structural spelling after those selections uses the body identity.
After P1b, neither renderer will inspect `summary_origin` or duplicate the
optional reduction rule independently. Each will enter the operation for real
recursive children and substitution bases and consume its body view in-node.
P1a established this contract in the diagnostic caller while Q4 retained its
copies. Its review assigned origin-free dispatch metadata to P1b: the returned
MetadataView still exposed the origin value. P1b now takes that value into
`body` and leaves the returned dispatch copy's `summary_origin` empty. Both
renderers consume `body`; the original model metadata remains unchanged.
This closes the P1a interface advisory without changing reduction or diagnostic
admission.

Both serializers now call this preparation internally. External Q4/Q5 and
graph callers still ask for a complete summary, with no reduce-first protocol.
Q4's `summary_at` uses the prepared view for dispatch; the emitted spelling
supplies precedence without another speculative reduction pass. This
remains a two-consumer extraction from an existing owner, not a common
rendering framework.

The full serializers ask different questions. Native diagnostic serialization
owns TypeFormatFlags, enclosing-symbol accessibility, unobserved completion
caches, `noErrorTruncation`, its native node builder and byte printer. Q4 owns
512-byte/32-level product bounds, partial child issues, graph labels and product
precedence. `docs/types-design.md`'s effective-option table explicitly separates
`noErrorTruncation` from Q4 budgets. Keep those operations and admission
boundaries separate; do not replace Q4 with a truncated diagnostic string or
make diagnostic checking depend on Q4 graph policy.

**Historical P1a diagnostic early-admission debt (corrected by P2b):** before
P1a, `diagnostic_type_node` called the admitting `reduced_type(ty, consumer)?`.
P1a called the shared preparation and immediately `.admit()?`, before primitive/alias dispatch
or later formatting demands. Reading established metadata within preparation
introduces no new semantic acquisition. Metadata only reads established headers;
its fallible ParameterClone header requires an established clone. Direct union
children are inspected by reduction, but that is not the only result path:
`union_with_reductions` can replace `IS_CONSTRAINED_TYPE_VARIABLE`
intersections with a variable that was only an operand. That substitution asks
`union_type_worker_completion` for the variable's base constraint; a fresh
constraint computation inspects its header, while a cached answer relies on the
existing clone-publication invariant. Signature instantiation completes its
clones before building the signature and poisons them only when the factory
returns an outer error. The second clone producer,
`constraints.rs::clone_with_reporting_constraint`, completes a fresh clone before
substituting the reporting constraint. If substitution aborts, it poisons that
identity, stores the same outer Err in `constraints.raw`, and returns Err.
`raw_constraint_completion` replays the installed Err; a fresh base-constraint
computation also rejects the poisoned header through model.get. When the union
worker consumes either failure, its sequence interrupts instead of returning a
recovered variable value. An already-installed base answer can bypass the raw
slot, so this is not a claim that every later base request must reread it.
This source argument is bounded to those admitted factory/failure paths, not a
proof about an arbitrarily retained poisoned clone graph.
If recovered reduction and an Allocating/Failed ParameterClone metadata error
could coexist, preparation would compose `recovery.append_failure(metadata_error)`
where the old admission returned bare recovery. No final-query reproduction of
that combination is established; it must not be called generally impossible.
Any reachable counterexample needs a separate pinned reproduction under the
existing diagnostic failure-identity/continuation owner. This is
not a recovery exemption or the complete sequencing required for Q4 in P1b.
P1a assigned continuation to a separate native-diagnostic-display follow-up owned by
`evaluation/native_display.rs` (`diagnostic_type_node` /
`raw_diagnostic_type_display_completion`) and `tests/type_diagnostic_display.rs`,
with a compiler-pinned final-query RED required before any repair.
P2a now supplies that bounded RED in
[diagnostic-continuation-evidence.md](diagnostic-continuation-evidence.md): an
actual missing-member diagnostic consumes recovered String reduction, then
acquires an unresolved sibling which the final product failure omits. The
record proposed owner-level P2b continuation and preserves this section's
historical P1a disposition. P2a passed round-two Opus review and format/lint;
P2b now implements that correction as recorded above. The ParameterClone
source argument and its explicit proof limits are unchanged.

**P1a origin finding:** the old non-composite re-entry was reachable. Concrete
`getLiteralTypeFromProperties` produces a fresh Index origin for a class,
interface, reference or aliased target; `getUnionKey` retains that origin with
the key union. Native `typeToTypeNode` replaces the union by that Index inside
the same visit and then visits its target in the ordinary keyof branch.
P1a does the same. The removed extra Index entry was behavior-neutral for these
admitted inputs: reduction returns that Index cleanly without cache writes,
metadata has neither alias nor origin, InTypeAlias was already cleared, and no
length, lexical scope, visited-type or serializer-depth state changes before
the keyof arm. Its six-byte length charge and genuine target/argument visits
remain. Composite-origin children and substitution bases likewise remain fresh
visits. This bounded source argument is not a claim that Index origins are
unreachable, nor a general proof about future origin kinds.

The producer audit and pinned preservation controls are recorded in the P1a
evidence. The five new controls passed before production edits, so no RED or
observable behavior correction is claimed. At the P1a boundary Q4's origin and precedence copies deliberately remained:
the delivery split assigned their removal, public reduction and complete
summary sequencing to P1b. That candidate now removes the copies, with its
behavioral evidence recorded separately. No disabled-reduction
compatibility mode was introduced for Q4.

## What the observations prove

`compilerHookOracle` already brackets display with a copied `beforeSummary`
observation and a final observation. The snapshot occurs after the baseline
prelude and selected type acquisition, before the single `TypeToString` or
`TypeToStringEx` call. With `inspectArrayElement` absent (all P0 requests), no
semantic operation intervenes. At the end only root `isErrorType`, observation
copying and JSON serialization occur. There is **no counter reset** between
initialization, prelude, type acquisition and display. P0 takes the ordered
`presentation:` suffix after `beforeSummary.counters.presentation`; it does not
mislabel all errors or diagnostics in a checker as display acquisitions.

The new `inspectPresentationReduction` option changes only the test overlay in
`tools/type-oracle.mjs`. It observes entry/exit of `getReducedType`,
`getReducedApparentType`, `getApparentType`, and `getGlobalType`, plus the actual
resolver fallback branch. It also records `globalPropertyAugment` at the
`getPropertyOfTypeEx` calls consuming initialized Object or the selected
Function/CallableFunction/NewableFunction receiver, including its name,
property key, existing type identity and fallback-sentinel equality. No
lookup is added to discover that receiver. Entries record native input identities/flags, depth,
current-node coordinates where available, and the existing acquisition-stream
index. Exits read the already-returned identity and its equality to native
fallback sentinels. The fallback event records name, arity, missing-symbol
status and reportErrors. No symbol/type getter, new compiler ID, diagnostic
pass, second serialization, cache reset or native-source edit is added.
Default requests install none of these extra observations.

Normal and `NoTypeReduction` displays use **separate fresh baseline requests**,
one checker each with single-threaded binding. Every normal answer is also
checked against a separate fresh public `typeOracle` request. Normal and
reduction-disabled replay input hashes/effective options must match. Existing
flow-family inputs, eleven profile goldens, and their `Expect::Unreduced`
product assertion are unchanged. P0 queries just the named predicate row.

The failure-producing lookup and later consumption are separate facts:

* Missing `String` and `Number` return `emptyObjectType` during checker
  initialization. Their fallback events are before display. Normal display
  consumes that very apparent global through primitive `getApparentType`.
* BigInt's resolver is lazy and uses `reportErrors=false`. On the empty-BigInt
  row, lookup **and** consumption happen during normal display; missing BigInt
  adds no diagnostic. A diagnostic-code filter would miss it.
* Compatible supplied `interface String {}`, `Number` and `BigInt` return actual
  declared types. The same display path consumes those types successfully.
  Empty interfaces are not equated with the fallback sentinel.
* The minimal failed-resolver alternatives are supplied globals of the wrong
  shape: generic `String<T>`/`BigInt<T>` and the type-alias `Number`. They reach
  the same fallback with `missingSymbol=false`. Arity/kind failures remain
  invalid dependencies; only genuine compatible declarations are healthy.
* `(1 satisfies string)` prints `1` and TS1360 in every configuration, with
  no display-stage apparent-global demand. **Only supplied.json is found.**
  During selected-type acquisition, `elaborateError` tries construct then call
  suggestions (`relater.go` 447–448); each
  `elaborateDidYouMeanToCallOrConstruct` calls `getSignaturesOfType(source)`
  (481) → `getReducedApparentType(1)` → Number. The two apparent reads occur
  before display inside checking the satisfies expression (source offsets
  367–385), with number-literal flags 2048. `tsconfig.json` consumes missing
  Number recovery and `wrong.json` consumes wrong-kind Number recovery; both
  are intended InvalidSemantic/ErrorType, in both native display modes.
  The product's existing `relations/elaboration.rs::elaborate_call_suggestion_completion`
  asks `signatures_of_type`, and `globals.rs` preserves that failure. The
  supplied control has ordinary Number reads and no observed recovery: its
  diagnostic alone does not invalidate the query.

The primitive operation path is established both by the nested operation
trace and by the intervening source calls above. The tests decode native Go
`TypeFlags`, whose numeric values differ from the JavaScript enum. Diagnostic
codes and root `errorType=false` are recorded but never used as substitutes for
producer/consumer evidence.

### Initialized global consumption and the object-row source argument

The original trace did **not** observe plain field reads of initialized
Object/Function globals. Zero primitive apparent fallbacks therefore could
not prove absence of consumed recovery. The added consumer observation closes
that specific gap at `checker.go::getPropertyOfTypeEx` (18821–18839): after an
own-member miss and the skip-augmentation check, it selects a function receiver
when appropriate, tries that receiver, then tries `c.globalObjectType`.
The trace is still not a universal dependency tracer: other plain global-field
reads are outside its instrumentation, and Function-family branches have a
source argument here, not separate missing/supplied runtime controls.

The missing/supplied Object controls keep member-bearing `String` (`length`),
empty `Number`, and all other compatible globals identical. On `U & "ready"`,
normal display visits the apparent constrained union's `length` inventory.
The Number constituent has no such property and reaches Object augmentation.
Missing Object's resolver fallback occurs **before** display, and its exact
receiver is consumed **during** display; supplying `interface Object {}` makes
the identical consumer healthy. Both compilers print `U & "ready"` in both
modes. Product admission is invalid for `augmentation-missing.json`, found for
`augmentation-supplied.json`; reduction-disabled display has no augmentation
consumption. Healthy primitive apparent globals alone are insufficient.

For the seven object rows, the stronger admission argument is bounded to their
actual inputs (`native-algebra/cases.ts` 72–78) and the pinned source:

* `getPropertiesOfUnionOrIntersectionType` (18766–18789) passes
  `skipObjectFunctionPropertyAugment=true` for an intersection's combined
  lookup. `createUnionOrIntersectionProperty` (21357 onward) forwards that
  flag to each constituent's `getPropertyOfTypeEx`, which returns on an
  own-member miss before reading any Object/Function augmentation receiver.
* `getIntersectionTypeEx` distributes the two product rows into intersections
  of object literals. The relevant constituent inventories therefore remain
  object-literal inventories, not a primitive wrapper or a constrained
  parameter's apparent union such as the control above. `getReducedUnionType`
  reduces those intersections in order. Missing members cannot fall through
  to augmentation on these combined intersection lookups.
* The array element, union member and object property rows recursively reach
  the same literal intersections. Their primitive property **types** are
  serialized directly, not enumerated as primitive intersection inventories.
  Optional properties keep that same lookup path under strict and loose mode.

The focused test now also asserts zero display augmentation events for every
object row in both modes/profiles. This corroborates the source argument; it
does not turn the trace into a proof about every possible initialized global.
IArguments/Boolean/RegExp initialization failures are not demanded by these
literal inventories. The existing primitive and lazy-global observations plus
this bounded source argument support the seven intended found outcomes.

## Outcome matrix

The focused oracle test contains exact, fixed compiler strings. This table
also gives the **intended product outcome**, derived from the existing policy;
it is not a claim that production already returns it. Both strict and loose
native-algebra profiles are independently queried.

| Existing native-algebra marker | Normal display | NoTypeReduction display | Intended product |
| --- | --- | --- | --- |
| `intersectionConflict` | `never` | `{ kind: "a"; a: number; } & { kind: "b"; b: string; }` | found, `never` |
| `intersectionProductConflict` | `never` | `({ kind: "a"; a: number; } \| { kind: "b"; b: string; }) & { kind: "c"; c: boolean; }` | found, `never` |
| `intersectionProductPartial` | `{ kind: "c"; d: string; } & { kind: "c"; c: boolean; }` | `({ kind: "a"; a: number; } \| { kind: "c"; d: string; }) & { kind: "c"; c: boolean; }` | found, normal display |
| `intersectionConflictElement` | `never[]` | `({ kind: "a"; } & { kind: "b"; })[]` | found, `never[]`; no stale parentheses |
| `intersectionConflictMember` | `string` | `string \| ({ kind: "a"; } & { kind: "b"; })` | found, `string` |
| `intersectionConflictProperty` | `{ value: never; }` | `{ value: { kind: "a"; } & { kind: "b"; }; }` | found, normal display |
| `intersectionOptionalConflict`, strict | `{ kind?: "a" \| undefined; } & { kind?: "b" \| undefined; }` | same | found, unchanged |
| `intersectionOptionalConflict`, loose | `{ kind?: "a"; } & { kind?: "b"; }` | same | found, unchanged |
| `intersectionConstrainedNarrow` | `U & "ready"` | same | invalid: consumed missing `String` |
| `intersectionLiteralEmptyString` | `{} & string` | same | invalid: consumed missing `String` |
| `intersectionLiteralEmptyNumber` | `number & {}` | same | invalid: consumed missing `Number` |
| `intersectionLiteralEmptyBigint` | `{} & bigint` | same | invalid: consumed missing `BigInt` |
| `intersectionProduct`, strict/loose noLib control | `(A \| { gamma: boolean; }) & (B \| { delta: bigint; })` | same | found; retained origin, no observed recovery in either phase |

`predicateKeyPropertyUnknownKey` has normal `never`, reduction-disabled
`Keyed & { kind: "zz"; extra: string; }`, and intended **found `never`**, in
**each** of `tsconfig`, `loose`, `exact`, `unchecked`, `nocheck`, `legacy`,
`implicit`, `nullable`, `uninitialized`, `catchany`, and `unset`. Its supplied
globals do not introduce the missing-global dependency. Unchanged goldens are
historical controls; fresh requests establish P0's result.

Separate `type-presentation-reduction` controls use identical `cases.ts` under
`tsconfig.json` (missing globals), `supplied.json` (compatible globals) and
`wrong.json` (wrong arity/kind). Their string/number/bigint/constrained outputs
are the same four strings above in both display modes. Missing and wrong-shape
normal requests are intended **InvalidSemantic / ErrorType**, located at the
actual consuming query; the existing global owner retains `UnresolvedSymbol`
for a missing-global secondary cause and the declaration-located kind/arity
cause for malformed globals. Supplied controls are **found**. There is no new
failure reason or display-only exemption.

The additional controls distinguish native branches with small inputs:

| Control | Native normal / disabled | Intended product |
| --- | --- | --- |
| nonliteral conflicting property | `{ value: string; } & { value: number; }` / same | found; a nonliteral `never` property does not make the intersection `never` |
| conflicting private symbols | `never` / `Left & Right` | found `never`; the other `isNeverReducedProperty` alternative |
| substitution base | `NoInfer<never>` / `NoInfer<{ kind: "a"; } & { kind: "b"; }>` | found `NoInfer<never>`; base is a fresh display visit |
| retained distributed origin | `(A \| { c: boolean; }) & (B \| { d: bigint; })` / same | found; preserve origin spelling and actual graph identity |
| satisfies diagnostic | `1` / `1`, TS1360 already before display | supplied found; missing/wrong-kind Number invalid from **pre-display** elaboration, not from the diagnostic code |
| `Named = {} & string` | `Named` / `Named` | noLib invalid; supplied found. Reduction precedes alias dispatch even when text is unchanged |
| `{ first: {} & string; second: MissingDisplay }` | same text in both modes | invalid in both configurations. noLib normal first consumes String, then the independent annotation recovery; supplied normal has only the latter. Keep both producers and their native order |

Native `emptyObjectType` has no error flag. This does **not** conflict with the
owner ruling: the actual failed resolver branch is the recovery producer, and
`getApparentType` is its demanded consumer. The existing product global owner
already distinguishes that provenance from ordinary canonical empty objects.

## Complete presentation operation for P1

Implement this within `presentation.rs`, retaining current external callers:

1. One private complete-summary wrapper owns a fresh `SummaryContext` and an
   invocation-local `NativeSequence`. Q4 root, Q5 bounded summary and graph
   label use that wrapper. The sequence lives only for this summary, never in
   evaluator/session state and never as a general recovery filter.
2. Inside that operation, one semantic-node entry handles root and recursive
   positions. Read the existing native-display owner's new
   `type_display_view_completion` into the same sequence; it invokes the
   unchanged `reduced_type_completion` mechanism. Use the prepared native
   identity/metadata and retain its evidence. Calling the admitting
   `reduced_type` wrapper here would stop before Q4 formatting's later demands.
   The existing diagnostic serializer does use early admission; its separate
   deferred disposition is explicit above.
3. Split the current `summary` entry from its spelling body. After reduction,
   use metadata on the prepared node type. Aliases remain before the prepared
   structural-body identity. Consuming that body view stays inside the spelling
   body, without a fresh semantic-node entry or independent origin decision.
   Normal constituent children enter the semantic-node operation. No public flag or “already reduced” caller protocol is added.
4. `summary_at` becomes the position-aware form of that same entry. Compute
   precedence from the reduced, selected spelling, then set/restore
   `in_extends` and format the body. The origin is followed for precedence
   without reduction. For a substitution, enter its base through this same
   position-aware operation, retaining the base's emitted precedence; apply
   the existing `NoInfer` wrapper/precedence and literal rollback as required.
   Keep infer-constraint precedence supplied by the emitted result. This
   prevents a separate speculative reduction/precedence pass over children.
5. Finish the invocation sequence only after existing active-type/context and
   literal cleanup. Compose a later error through `finish`, then admit once.
   A completed recovered reduction therefore continues to native formatting;
   an outer error with no native value remains an interruption. Never invent
   a native fallback for an unsupported operation. Keep typed `DemandError`
   for this composition until the existing `AnalysisError` boundary, preserving
   secondary causes and whole-operation precedence.

This is a private restructuring of the existing summary operation and a shared
preparation extracted from native display, not an intermediate rendering
framework. The existing summary context owns the sequence; its wrapper finishes it.
Recursive helpers do not establish independent admission boundaries. Pass only
completed reduction results into its `read`: return an outer reduction error
to the existing root/child classification boundary before touching that
sequence. Thus a permitted unsupported child can become a display placeholder
without trying to resume an interrupted `NativeSequence`. An unhandled error
reaches the wrapper, whose `finish` composes it with all prior evidence. Existing semantic
operations that already return outer errors stay outer errors. This increment
does not authorize converting unrelated owners to recovered completions.

### Bounds, partial children and recovery sequencing

Retain the 512-byte token/clause limit, nesting limit 32, graph limits and
existing field/collection admission. Do not reduce every graph type in advance.
A child excluded before its display-node visit is not demanded. Once a node
visit occurs, reduction is part of that visit and precedes alias/primitive
selection and that node's later truncation decisions, as native serialization
does. Reduction can enumerate properties even if the subsequent display is
short, nominal or eventually elided. Retain any encountered failure through
clause/node rollback; do not treat the returned native value as product success.
Graph depth is not a cap on reduction's semantic property traversal.

Root failures stay whole failures. For an established lazy root, route
unsupported **child** display/reduction errors through the existing
`Issues::record_failure`/`unsupported_failure` admission, using the original
`TypeDemand::Deferred` identity when present. Move the child demand **and its
formatting** into that same error handling boundary: today's
`summary_demand_result` catches the demand error but directly returns
`summary_at` errors on success. That distinction must not accidentally promote
an otherwise permitted unsupported child to a whole-query unsupported error.
Invalid recovery, resources, I/O and internal failures remain whole failures;
no partial leaf can admit them. Known root/intrinsic demands without a valid
child issue identity are not fabricated into unsupported leaves. Q5 retains
its existing conversion of unsupported summary details to a Q5 failure.

The existing reduction cache semantics must remain unchanged. Intersections
install their computed marker before property traversal; an interrupted walk
does not erase it. A non-never completion leaves the earlier clean marker;
its consumed evidence belongs to that invocation. Never-reduced results and
union results install as their existing completion owner prescribes. Union
mapping preserves constituent order, sequences recovery, and installs the
new union's self slot clean. A subsequent clean cache hit cannot erase evidence
already held by the summary invocation.

P1 must cover a repeated visit to the **same TypeId** after a permitted
unsupported child interrupts reduction, in both a summary and graph traversal.
Keep the native computed marker; do not clear it or re-walk to manufacture a
stronger cache result. The first visit records the unsupported issue/placeholder;
a later cache hit may format the retained unreduced type without replaying the
interrupted walk. The whole answer remains Partial because its earlier issue
is retained, including through clause rollback. Pin that partial result and
its issue identity; do not mistake a later clean cache hit for a wholly found
answer. This is a product partial-display contract for an unsupported operation,
not a claimed native recovery outcome. The implementation/regression owner is
P1's presentation work in `tests/type_presentation.rs`.

Whole failures override semantic causes
through `NativeSequence`, not through presentation-specific merging.

### Alternatives and design cost

Per-call-site reduction would require Q4, Q5, graph labels, recursive children,
substitution bases and precedence to remember the same rule, while remembering
not to apply it to display origins. It also invites early admission before
later formatting demands. This is concrete change amplification and cognitive
load for current callers, not hypothetical future extensibility.

The complete owner-level operation hides that ordering and origin distinction
where display already owns it. It adds a local entry/body separation and uses
an existing completion abstraction instead of exposing a protocol. This is the
Ousterhout choice: pull shared complexity into a deeper current module while
keeping reduction mechanics in their existing owner. Changing semantic
narrowing would answer the wrong question (plain non-flow declarations reproduce
the defect). A general recovery filter would contradict the governing contract
and conflate a compiler's continued native value with admitted product success.

## Proof limits and P1 handoff

Runtime evidence establishes the bounded output/acquisition matrix. Every
pair declared found now asserts no failed **String, Number or BigInt**
apparent-global consumption or failed observed initialized-global augmentation
in either phase, no observed error-type
acquisition in either phase, and no display-stage lazy-global fallback. This
is an executable check of the observed channels, not a universal provenance
tracer. `apparentGlobals` does not decode Boolean or Symbol families; it also
does not classify legitimate NonPrimitive/Unknown empty-object results as
failed primitive globals. Rechecking the hashed final matrix found only
String/Number/BigInt fallback apparent reads, so this narrower assertion does
not change any current outcome. Boolean/Symbol coverage is not claimed.
Initialization fallbacks alone still do not count as consumption.
The existing noLib `intersectionProduct` is now traced in strict and loose:
normal and disabled output are `(A | { gamma: boolean; }) & (B | { delta: bigint; })`,
with intended found admission under those assertions. Its A/B interfaces have
only primitive-valued declared properties; their inventories, like the literal
constituents, do not require augmentation during the combined intersection lookup. The
unreduced-origin bypass, cache installation rules and product graph identity
policy also require source/contract arguments; the retained-origin output alone
cannot establish the absence of an extra internal reduction. The NoInfer
control supplies a reachable substitution-base runtime observation. Ordinary
conditional-flow substitutions share the source branch, but are not separately
probed here. There are no fabricated goldens for an internal pseudo-type. P0 does not establish production
conformance, every substitution branch, every output-budget boundary, Q5
integration, cache replay under every history, or corpus performance. The
precise P1 plan in `flow-plan.md` owns the public-query RED/green loop and those
presentation regressions; P0 leaves no deliberately failing product test.

N9 vocabulary retirement, evolving-switch compiler panic/product disposition,
depth-2000 tail evidence, C-N1 (including identifier/constructor costs), all
Part V/final gates and optional prior-family controls remain with their recorded
owners. They are outside this increment's charter, not prerequisites invented
for this proof.


## P3a property continuation proof status

The dedicated [P3a evidence](property-summary-continuation-evidence.md) now proves
that Q4's property preparation/mode admission can omit later native-acquired
child and sibling failures in an entered, uncapped summary path. Six bounded
source templates produce nine genuine final-query cause assertion REDs and
nine correct controls. This is separate from accepted P2b diagnostic behavior;
production Rust remains unchanged and the temporary failing test is archived
and removed. Registered ordinary compatibility, bounded Rust, format and lint
checks pass; round-one review passed, with optional advice dispositions recorded
in the dedicated evidence.

The recommended P3b boundary is the existing complete-summary sequence: retain
actual property completions through rendering and later admitted rows, then
admit once. Preserve the retained read, placeholder no-read exception,
unsupported-property identity, raw/observed/cache ownership, product caps and
rollback. Internal helper choices remain open. Other union, signature and enum
continuation work remains separate; this proof does not claim Q4 or F complete.


The revised P3b handoff names Q4 root, Q5 bounded-summary and graph-label
invocations separately and requires caller-specific validation. Its current
one-cause-per-property expectation follows the retained-read Q4 operation and
the P3a native-only-traversal carve-out; it does not deduplicate diagnostic reads.
The separate placeholder admission stays unchanged until its own native and
final-query evidence establishes a correction.


## P3b property continuation status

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


## P4a signature continuation proof status

[Signature continuation evidence](signature-summary-continuation-evidence.md)
establishes bounded public cause omissions after recovered rest/tuple expansion,
parameter display and return display. The proposed P4b operation carries real
completions through those specific signature parts using the existing summary
sequence; fixing only ExpandedSignature leaves proved downstream gaps. P4a
changes no production Rust. Name/predicate recovery and other early admissions
remain separate; graph-label and Q5 applicability is not new caller execution
proof. P3b's final-admission literal rollback caveat still applies to any future
catching caller. Exact validation and review status lives in the dedicated record.


## P4b signature continuation implementation status

[The implementation record](signature-summary-continuation-implementation.md)
records the bounded correction in the existing presentation owner. The eight
accepted rows, optional/initialized strict and loose branches, shared signature
clauses, secondary-order discriminator and graph child labels are GREEN after
native-backed final-query REDs. A 511/512/513-byte signature boundary regression
retains acquired causes through spelling rollback. Original graph inventory,
outer unsupported identities, producer caches and final admission remain intact.
Q5 is compatibility coverage; omitted-edge-label execution under graph limits
is not claimed. Parameter-name/predicate/type-parameter and other separate
admissions remain owned separately. The implementation record owns current
validation and review status; historical P4a proof above remains unchanged.
