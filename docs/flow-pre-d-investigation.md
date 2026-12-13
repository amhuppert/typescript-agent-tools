# Before D · Generic origins, summary recovery and switch arrays

**2026-12-12 · Investigation only.** The December 3 decision was to reproduce
first. The [plan](flow-plan.md#d-completion) and the session charter's
“Scope of new work” and “Pragmatic correctness” leave the repair decision
with the owner and user. No change to the acceptance boundary is proposed here.

| Concern | Public result today | Decision before D |
|---|---|---|
| P1a | **Reproduced on valid code.** A template index plus a named key can turn a generic property read into an internal error. | Prioritize the small generics correction. |
| P1b | **Reproduced on erroneous programs.** A computed binding name, explicit or inferred predicate, constraint or default can hide later errors. The primary refusal remains. | The signature fixes would improve diagnostics during editing. Price conditional types and reverse mapping separately. |
| P1b placeholder | **Reachable, loss at that admission unobserved.** Two bad dependencies lose a later cause *before* that branch. | No evidence to change placeholder spelling or force its skipped read. |
| N8c | **Ordinary mismatch already resolved.** All 91 successes match, 24 whole failures remain whole. Historical native failure evidence **still unverified**. | Retain the [owner's disposition](flow-plan.md#owner-disposition-before-n9-2026-10-27) for explicit closeout. No new parity claim. |

## Comparison and reading key

The clean starting commit was `642d37acf0dafc298c66dbb67d0116f60b0f15c8`,
tree `18a2adf21eb854d6f9f988272ecb8cb0f3ccc1fe`. The owner's
`.cc/temp/perf-investigation/t30-6-accepted-release-tsparse` passed its
adjacent SHA-256 check and matched `target/release/tsparse` byte for byte
(`88883421cefbcf2996c574432f00051381ad5f1743d00ccc1153912b7aa3aad1`).
These are identity checks, without a rebuild.

Following [validation](validation.md), the canonical semantic package and
native executable both reported 7.0.2. Native SHA-256
`4f2de678286401759b3fb4475bafe35b8f32b4b3a07d92642bbf37eadc9b34a4`
also matches the supplied read-only copy. The canonical checkout's HEAD
and `typescript/v7.0.2` tag resolve to
`2bd066d87f5bafd315be9f40889d0a60b9e58e0b`. The hook's pristine-source
checks passed. The source subset's REVISION and SOURCE.sha256 agree with
the execution checkout. Node v24.16.0, Go 1.26.11, linux/amd64. For the
direct probes, TYPE_SCRIPT_SEMANTIC_API and TYPE_SCRIPT_NATIVE pointed
into the canonical repository's `.cache/compiler-oracles`, respectively
`typescript-7.0.2/package` and `typescript-linux-x64-7.0.2/package/lib/tsc`.
The hook resolved the canonical `.cache/typescript-go-7.0.2` checkout.

Each P example is a separate project. Copy
[globals.d.ts](../fixtures/types/flow-families/globals.d.ts) beside
`case.ts` and use this `tsconfig.json`.

```json
{"compilerOptions":{"strict":true,"types":[],"target":"ESNext","module":"ESNext","noEmit":true,"noLib":true},"files":["globals.d.ts","case.ts"]}
```

Run the release with `--direct --type --json --project "$dir/tsconfig.json" --at "$dir/case.ts:LINE:COLUMN"`
using absolute paths. The At column gives the one-based UTF-16 start of
the **last query identifier**, including the second overload. Each selection is a value.
From [type-oracle.mjs](../tools/type-oracle.mjs), use fresh baseline
`compilerHookOracle(config, {at, singleThreadBinding:true})` and
`typeOracle(config, {at, properties:false, diagnostics:true})` with
`at = {file:"case.ts", line, column}`. Cross-check program diagnostics
separately with the pinned `tsc -p "$dir/tsconfig.json" --pretty false`.
The hook observes one checker per request. For P1b also set
`inspectExpressionAcquisitions`, `inspectDiagnosticCache`,
`inspectDiagnosticContinuation` and `inspectSignatureContinuation` true.
Turning off the last two again preserved acquisition arrays, inputs, summaries
and diagnostic codes. All P roots were non-error types with no pre-summary
hook diagnostics. TypeScript can print a useful type after a nested error.

- **Same** means exit 0, Found, identical complete summary, target kind and
  range, no issues. **Internal** means exit 2, whole `Internal/internal_failure`.
- A name list gives the entire exit 1 `InvalidSemantic` error in order,
  primary then causes, with repeats marked ×. Names denote `unresolved_symbol`.
  No omitted count was reported. **Partial** is an exit 1 type with an issue.
- Diagnostic locations are TS2304 unless explicitly numbered. They give
  program errors in source order. The separate hook evidence below gives
  acquisition order. Event numbers are zero-based indices in
  `displayAcquisitions`, counting both entries and exits. Neither the count
  of diagnostics nor every internal getter call defines a public cause count.

## P1a · Index origin reaches the worker

```ts
interface Opt<T extends string> { id: T; [k: `data-${string}`]: T }
interface Box<T extends string> { key: keyof Opt<T> }
declare const box: Box<"x">;
const query = box.key;
```

| Case | At | TypeScript summary | Diagnostics | Release |
|---|---|---|---|---|
| avalid | 4:7 | `keyof Opt<T>` | — | Internal |
| aplain | 4:7 | `keyof Opt<T>` | — | Internal |
| apure | 4:7 | `keyof Opt` | — | Internal |
| araw | 2:15 | `keyof Opt<"x">` | — | Same |
| aanon | 3:7 | `` "id" \| `data-${string}` `` | — | Same |
| afixed | 4:7 | `keyof Opt<T>` | — | Same |
| adirect | 4:7 | `"x"` | — | Same |
| acomp | 4:7 | `"x" \| Named` | — | Same |
| ainter | 3:7 | `({ a: 1; } \| { b: 2; }) & { c: "x"; }` | — | Same |
| ainvalid | 4:7 | `"id"` | 1337@1:43 | Same |

`avalid` is the example. `aplain` replaces the first interface header with
`type Opt<T extends string> =`. `apure` makes Opt non-generic, with both
values `number` and `keyof Opt`. All three fail with **“composite instantiation
has no constituents”**, null path and position, no type. No alias is needed.
In `araw`, follow the first line with `declare const query: keyof Opt<"x">;`.
In `aanon`, inline Opt's body after keyof and remove line one. In `afixed`
use a symbol index. In `adirect` give key type T. These distinguish
constructing/displaying the origin, losing the origin, skipping substitution
and actually mapping T. The native spelling `keyof Opt<T>` is intentional
in the unchanged-constituent case.

Two composite controls use the same box and query lines. In `acomp`, start
with `type Named = "a" | "b";` then `interface Box<T> { key: Named | T }`.
In `ainter` start with just
`interface Box<T> { key: ({a: 1} | {b: 2}) & {c: T} }`.
Both keep grouping and substitute the literal.

The [original advisory](flow-plan.md#p1a-review-follow-up-outside-the-delivery-split)
points to the right operation. More precisely, in
[generics.rs](../src/project/semantic/evaluation/generics.rs#L2740),
`instantiate_type_completion` delegates through the containment, limit and
mapper-cache gates to `instantiate_type_worker_completion`. The selection
at line 2970 takes any `summary_origin`. The error at 2977 is unique to the
failed union then intersection lookup. In Go `internal/checker/checker.go`
22013 and 22147–22165, `instantiateTypeWorker` starts with the type itself.
Only for a union with an origin flagged Union or Intersection does it switch
sources. An Index origin is display metadata here.

- [Model metadata](../src/project/semantic/model.rs#L2177) exposes the
  union's stored origin. Named, disjoint groups plus the remainder can make
  a denormalized union (3524–3570). Filtering can rebuild a union origin
  (4481–4535). [Distributed intersections](../src/project/semantic/evaluation/intersections.rs#L604)
  can retain an intersection when distribution increases constituent count.
- [getLiteralTypeFromProperties](../src/project/semantic/evaluation/keyof.rs#L213)
  and Go checker.go 26588 allocate an Index for included class, interface
  or reference origins, or independently for an alias. The id literal and
  admitted pattern survive as a union. The template is InstantiablePrimitive
  even with a plain string hole (Go types.go 480). The
  [containment walk](../src/project/semantic/evaluation/property_symbols.rs#L859)
  can therefore enter the worker without a free T in the key pattern. The
  symbol control has no such constituent. The worker can return the original
  type when members and alias symbol are unchanged.
- `ainvalid` changes the hole to T. TS1337 at 1:43 says “An index signature
  parameter type cannot be a literal type or generic type. Consider using a
  mapped object type instead.” The hook's query diagnostic list is empty.
  The grammar check is separate. Go `getIndexInfosOfIndexSymbol` (19539)
  and Rust `index_infos_from_recipes_completion` acquire value then key,
  flatten and [validate](../src/project/semantic/evaluation/property_names.rs#L914)
  each key before insertion. A generic template fails pattern admission
  before substituting the box argument. Only id remains, so there is no
  union to instantiate. This case cannot establish the internal error.

## P1b · Which later errors disappear

[Public reduction](flow-p1b-evidence.md) and the bounded
[diagnostic](diagnostic-continuation-implementation.md),
[property](property-summary-continuation-implementation.md),
[signature](signature-summary-continuation-implementation.md) and
[union and enum](enum-summary-continuation-implementation.md) repairs
already cover P2b–P5b's assigned paths. This checks the
[remaining admissions](flow-plan.md#p1b-review-follow-up-remaining-q4-early-admissions).
The public operation is Q4 `Project::type_of` through `present` and
[complete_summary](../src/project/semantic/presentation.rs#L136).
Its [completion contract](../src/project/semantic/model/completion.rs)
keeps the real returned value and ordered recovery through later admitted
work, then fails the request. An outer failure supplies no such value.
The expected correction is to retain the later causes, never to return
TypeScript's recovered string as a success. These are root summaries, well
inside the size limit. No graph child, omitted edge or Q5 proof is implied.

Native references below are in `internal/checker/nodebuilderimpl.go`.
`signatureToSignatureDeclarationHelper` (1786) enters scope and expands,
serializes type parameters, ordinary parameters, then any separate this
parameter (printed first), then the return. No this parameter occurs here.

### Computed binding names · reproduced

```ts
declare const key: MissingKey;
function query({ [key]: x }: any, next: Later): Last { throw 0; }
```

| Case | At | TypeScript summary | Diagnostics | Release |
|---|---|---|---|---|
| nameBad1 | 2:10 | `({ [key]: x }: any, next: Later) => Last` | 1:20 2:41 2:49 | `MissingKey` |
| nameGood1 | 2:10 | `({ [key]: x }: any, next: Later) => Last` | 2:41 2:49 | `Later, Last` |
| nameGood0 | 2:10 | `({ [key]: x }: any, next: number) => void` | — | Same |
| nameBad0 | 2:10 | `({ [key]: x }: any, next: number) => void` | 1:20 | `MissingKey` |
| nameFirst | 2:10 | `({ [key]: x }: First, next: Later) => Last` | 1:20 2:30 2:43 2:51 | `First, MissingKey` |
| nameFirstGood | 2:10 | `({ [key]: x }: First, next: Later) => Last` | 2:30 2:43 2:51 | `First, Later, Last` |
| nameInit | 2:10 | `({ x }: any, next: Later) => Last` | 1:20 2:49 2:57 | `MissingKey` |
| nameCall0 | 2:10 | `({ [key()]: x }: any, next: number) => void` | — | Partial |
| nameCall1 | 2:10 | `({ [key()]: x }: any, next: Later) => Last` | 2:43 2:51 | `Later, Last` |

Good uses `const key = "x";`, suffix 0 replaces Later/Last with number/void.
First replaces any with First. Init replaces the pattern with
`{ x = { [key]: 1 } }`. Call uses `declare function key(): "x";` and
`[key()]`.

In `nameBad1`, `symbolToParameterDeclaration` (1648) finishes the first
symbol's any at 5. `cloneBindingName` (1707) checks late bindability before
visiting children, even inside an initializer that it later removes.
MissingKey, key symbol and key expression return error types at 9–11.
The next parameter starts at 12, Later exits at 14 and Last at 17.
The [name preview](../src/project/semantic/evaluation/native_display/binding_names.rs#L37)
defers semantic work. The real clone returns a name with recovery, admitted
at line 53 inside `SummaryPart::Parameter` (presentation.rs 1032).
Fixing just the key restores both later causes. First shows the prefix
survives too. In contrast, the valid call expression hits existing unsupported
clone syntax. Its partial spelling is `(unsupported: any, next: number) => void`
with one `unsupported_semantic_form` at 2:10. The bad tail still runs.

### Predicates · reproduced

```ts
declare function query(x: unknown): x is MissingPred;
declare function query(y: Later): Last;
```

```ts
function guard(x: unknown) { return x !== missing; }
declare const query: { f: typeof guard; tail: Later };
```

| Case | At | TypeScript summary | Diagnostics | Release |
|---|---|---|---|---|
| predBad1 | 2:18 | `{ (x: unknown): x is MissingPred; (y: Later): Last; }` | 1:42 2:27 2:35 | `MissingPred` |
| predGood1 | 2:18 | `{ (x: unknown): x is string; (y: Later): Last; }` | 2:27 2:35 | `Later, Last` |
| predGood0 | 2:18 | `{ (x: unknown): x is string; (y: number): boolean; }` | — | Same |
| predBad0 | 2:18 | `{ (x: unknown): x is MissingPred; (y: number): boolean; }` | 1:42 | `MissingPred` |
| predAssert | 2:18 | `{ (x: unknown): asserts x is MissingPred; (y: Later): Last; }` | 1:50 2:27 2:35 | `MissingPred` |
| inferredEq | 2:15 | `{ f: (x: unknown) => boolean; tail: Later; }` | 1:43 2:47 | `missing ×2` |
| infRepair | 2:15 | `{ f: (x: unknown) => x is {} \| null; tail: Later; }` | 2:47 | `Later` |
| infClean | 2:15 | `{ f: (x: unknown) => x is {} \| null; tail: number; }` | — | Same |
| infSolo | 2:15 | `{ f: (x: unknown) => boolean; tail: number; }` | 1:43 | `missing ×2` |
| inferredBadLater | 2:15 | `{ f: (x: unknown) => boolean; tail: Later; }` | 1:50 2:47 | `MissingCtor, unsupported` |

Good uses string, 0 uses number/boolean, Assert adds asserts. For the second
example Repair replaces missing with undefined, Solo replaces Later with
number, Clean does both. The last row uses `x instanceof MissingCtor`.

`serializeReturnTypeForSignature` (2017) obtains the return before
`serializeInferredReturnTypeForSignature` (1739) asks for a predicate.
In `predBad1` the Boolean return annotation succeeds at 7. The separate
asserted type fails at 9. The next overload's expansion enters and exits at
offset 10, then y's Later exits at 12 and Last at 15. The public
`SignatureReturn` asks the [predicate gate](../src/project/semantic/evaluation/signatures.rs#L955)
first (presentation.rs 1127). Its immediate admission rejects the completed
predicate before the next overload. A predicate spelling has no extra
ordinary return operand. Adding a second invented failed return would be wrong.

For `inferredEq`, native return serialization spans offsets 18–30. The
missing expression returns error at 24, the comparison Boolean at 25, x is
read at 27, missing again at 29, then the sibling's Later at 32. The public
predicate admission also stops here with two causes and loses Later.
Changing just the operand reaches Later. Predicate inference depends on
existing return state, so the explicit control alone cannot prove this path.
The instanceof row includes an outer unsupported check (“native
assignment/in/instanceof checking is pending”). It supplies no proof of
predicate recovery. The valid inferred spelling in `infClean` agrees.

### Type parameters · reproduced

```ts
declare function query<T extends MissingC = MissingD>(y: Later): Last;
```

```ts
declare function query<T>(x: T extends { a: infer A extends MissingC } ? A : never, y: Later): Last;
```

| Case | At | TypeScript summary | Diagnostics | Release |
|---|---|---|---|---|
| typeBoth1 | 1:18 | `<T extends MissingC = MissingD>(y: Later) => Last` | 1:34 1:45 1:58 1:66 | `MissingC ×2` |
| typeC1 | 1:18 | `<T extends MissingC = string>(y: Later) => Last` | 1:34 1:56 1:64 | `MissingC ×2` |
| typeD1 | 1:18 | `<T extends unknown = MissingD>(y: Later) => Last` | 1:44 1:57 1:65 | `MissingD` |
| typeGood1 | 1:18 | `<T extends string = "x">(y: Later) => Last` | 1:51 1:59 | `Later, Last` |
| typeGood0 | 1:18 | `<T extends string = "x">(y: T) => T` | — | Same |
| tNext | 1:18 | `<T extends MissingC, U extends MissingU>(x: T) => U` | 1:34 1:54 | `MissingC ×2` |
| ttRest | 1:18 | `<T extends MissingC = MissingD>(...s: Rest) => Last` | 1:34 1:45 1:61 1:68 | `Rest, MissingC ×2` |
| bRepaired | 1:18 | `(p: P, ...s: S) => R` | 1:27 1:36 1:40 | `S, P, S, R` |
| inferBadLater | 1:18 | `<T>(x: T extends { a: infer A extends MissingC; } ? A : never, y: Later) => Last` | 1:61 1:88 1:96 | `MissingC ×8` |
| inferGoodLater | 1:18 | `<T>(x: T extends { a: infer A extends string; } ? A : never, y: Later) => Last` | 1:86 1:94 | `Later, Last` |
| inferGoodnumber | 1:18 | `<T>(x: T extends { a: infer A extends string; } ? A : never, y: number) => void` | — | Same |

The first seven rows substitute the type parameter and argument lists
shown in the summaries into the first declaration. `bRepaired` is
`declare function query(p: P, ...s: S): R;`. The last two controls replace
MissingC by string, then Later/Last by number/void.

- Declaration collection establishes identities lazily. Native
  `typeParameterToDeclaration` (1605) obtains the constraint and its node,
  then `typeParameterToDeclarationWithConstraint` (1323) gets modifiers,
  name and default. In `typeBoth1`, expansion ends at 2, MissingC exits at
  3, 5, 7 and 9, MissingD at 11, Later at 14, Last at 17. In `typeD1` the
  default alone fails at 7, then Later at 10 and Last at 13. In `tNext`
  MissingU starts returning errors at 11.
- [Signature parts](../src/project/semantic/presentation.rs#L1363) give
  constraint and default separate Child demands. `summary_demand` calls
  [demand](../src/project/semantic/evaluation.rs#L463), which immediately
  admits the completion. The guarded constraint can carry both base and raw
  evidence. The public two copies of MissingC versus four native annotation
  exits are a separate read-count question. The missing *distinct* default,
  next constraint, parameter and return are demonstrable independently.
  In `ttRest`, Rest is first at 4, before the constraint. The cached rest
  symbol returns error again at 17, Last at 19. P4b's ordinary control still
  gives S, P, S, R.
- Conditional infer has a different owner. Native at 3378 compares the
  constraint with what would be inferred before deciding whether to print
  it. In `inferBadLater`, MissingC exits at 9, Later at 26 and Last at 29.
  [infer_constraint_for_display](../src/project/semantic/evaluation/conditional.rs#L450)
  reaches the [guarded constraint admission](../src/project/semantic/evaluation/constraints.rs#L217)
  from presentation.rs 1089 and stops before that comparison. The eight
  existing public copies do not establish eight native reads. The missing
  tail is independently visible.

### Reverse-mapped placeholders · reached, no loss isolated there

```ts
declare const key: unique symbol;
type Deep<T> = { [K in keyof T]: Deep<T[K]> };
declare function unwrap<T>(x: Deep<T>): T;
interface Inner { [key]: { c: string } }
declare const inner: Inner;
const value = unwrap({a:inner});
declare const query: { deep: typeof value; tail: Later };
```

| Case | At | TypeScript summary | Diagnostics | Release |
|---|---|---|---|---|
| rBefore | 3:7 | `{ a: { b: { c: unknown; }; }; }` | — | Same |
| rTest | 3:7 | `{ a: { b: { c: { d: ...; }; }; }; }` | — | Same |
| rPlainnumber | 7:15 | `{ deep: { a: { b: ...; }; }; tail: number; }` | — | Same |
| rPlainLater | 7:15 | `{ deep: { a: { b: ...; }; }; tail: Later; }` | 7:50 | `Later` |
| rSymbolnumber | 7:15 | `{ deep: { a: { [key]: ...; }; }; tail: number; }` | — | Same |
| rSymbolLater | 7:15 | `{ deep: { a: { [key]: ...; }; }; tail: Later; }` | 7:50 | `Later` |
| rBad | 7:15 | `{ deep: { a: unknown; }; tail: Later; }` | 1:20 7:50 | `MissingKey ×11` |
| rBadType | 7:15 | `{ deep: { a: { b: ...; }; }; tail: Later; }` | 4:22 7:50 | `MissingB` |
| rBrokenOnly | 7:15 | `{ deep: { a: { b: ...; }; }; tail: number; }` | 4:22 | `MissingB` |
| rShallowBad | 7:15 | `{ deep: { b: unknown; }; tail: Later; }` | 4:22 7:50 | `MissingB` |

Plain uses b instead of [key]. The number suffix replaces Later. For the
first two rows use only lines 2–3 followed by `const query = unwrap({a:{b:{c:1}}});`
or `const query = unwrap({a:{b:{c:{d:{e:1}}}}});`. Bad changes unique symbol
to MissingKey. BadType uses `interface Inner { b: MissingB }`. BrokenOnly
also repairs the tail. ShallowBad passes inner directly.

`shouldUsePlaceholderForProperty` (2275) checks a repeated reverse property,
a non-anonymous prior source, or deep nesting of the same mapping.
[The product](../src/project/semantic/evaluation/property_symbols/reverse.rs#L140)
uses the same stack decisions. The examples exercise the latter two and
a shallow negative control. `addPropertyToElementList` (2459, 2571) substitutes
any, still handles the name, then emits an elision. Rust
[preparation](../src/project/semantic/evaluation/native_display.rs#L1513)
skips the value read and retains the name. The native-display branch of
`property_parts` really reaches `prepared.admit()` at presentation.rs 1669.
Both plain and unique names allow the later sibling through (Later at 162
in `rSymbolLater`). No recovered placeholder name was established.

Two earlier losses matter for attribution. In `rBadType`, Go inference.go
`resolveReverseMappedTypeMembers` stores the source symbol's type before
placeholder selection. MissingB exits at 79, b at 80 and 108, Later at 122.
Rust [create_reverse_mapped_symbol](../src/project/semantic/evaluation/property_symbols/reverse.rs#L26)
stops on the second source read through `property_raw_type` before reaching
the placeholder. Even ShallowBad loses Later (native exits 47 and 86).
In `rBad`, native drops the key, prints unknown and reads Later at 102.
Rust admits earlier in `structure.rs::single_signature` (825), called by
`inference.rs::instantiate_expression_signature_completion` while checking
the argument. Both cases show missing sibling evidence. Neither justifies
changing the placeholder. Exact repetition counts and any wider inference
effects remain unverified.

## N8c · Direct results and the transport boundary

The [historical record](flow-switch-boundary.md) describes 115 observations,
80 original matches, 11 ordinary mismatches and 24 failed native requests.
The later facts proof verified 91 positive answers separately. I checked the
[request manifest](../fixtures/types/flow-object-facts/requests.json) digest
and the 26 distinct input hashes in the
[positive goldens](../fixtures/types/flow-object-facts/expected.json),
copied those inputs to scratch and made 115 fresh **product-only** requests.
No failed native cell was queried outside the unchanged registered test.

| Profile | Same summary and target | Whole Internal |
|---|---:|---:|
| catchany | 5 | 2 |
| exact | 5 | 2 |
| implicit | 7 | 0 |
| legacy | 5 | 2 |
| loose | 7 | 0 |
| nocheck | 5 | 2 |
| nullable | 24 | 2 |
| tsconfig | 18 | 8 |
| unchecked | 5 | 2 |
| uninitialized | 5 | 2 |
| unset | 5 | 2 |

Use `<profile>.json` in [flow-switch-boundary](../fixtures/types/flow-switch-boundary/)
with its sibling flow-families files. Select the token immediately after each
`/*#name*/` marker. All profiles use seeds.ts 7:27, 14:29, 21:27 and
controls.ts 5:30, 10:32, 15:30, 20:32. Only tsconfig and nullable add
boundaries.ts 2:91, 3:110, 4:107, 5:105, 6:108, 7:102, 8:121, 9:140,
10:125, 11:125, 12:129, 14:25, 15:30, 15:64, 16:21, 19:31, 20:43,
20:82 and 21:27. These are the recorded cells. The other 171 combinations
remain outside this evidence.

- All eleven former mismatches now agree. Empty, default, host and
  empty-string typeof witnesses give `number[]` in both profiles. Nullable
  typeof branch/post give `number[]`, switchTypeof gives `(string | number)[]`.
  Nullable keeps strict inference and disables strictNullChecks. switchSelf
  there is `number[]`. Both seeds give `any[]` under loose and `never[]`
  under implicit.
- The eight profiles with failures on both seeds are tsconfig, exact,
  unchecked, nocheck, legacy, uninitialized, catchany and unset. Add
  boundaries.ts 4:107 and 10:125 in tsconfig and nullable, plus 15:64,
  16:21, 20:82 and 21:27 in tsconfig. All 24 exit 2 with the whole
  `Internal/internal_failure` “an operation inspected an evolving array
  type, which has no structure”, null path/position, no causes or type.
  This agrees with the historical product observations. There is no
  successful native type to compare in these cells.
- The [ten product regressions](../tests/type_flow_object_facts.rs#L109)
  are the eight switchTypeof failures and strict typeofBranch/Post.
  [Delivery](flow-switch-delivery-evidence.md) covered expansion, CLI,
  output and service continuity for those ten. [Consumers](flow-switch-consumer-evidence.md)
  covered independent call-result, member and construction demands and
  no-demand controls across eight profiles. Those broader checks were not
  repeated. This direct replay does not promote the other fourteen or
  identify a runtime weak-target caller. The owner accepted that limit
  on attribution before N9.

### Existing transport check only

```sh
cctl validate run harness-test --queue-if-busy --require-match -- tools/type-flow-switch-boundary-oracle.test.mjs
```

Both runs matched one file, executed one test, passed, zero skips.

| Run ID | UTC on December 13 | SHA-256 of inventory, identical before and after each run |
|---|---|---|
| `vrun-7beea908-543f-4511-962e-3b2367116d54` | 02:50:29 | `d5eb27eb7be021b8a0961c490067bf17cf433b5de22917f633288f282fdc4167` |
| `vrun-c572a9f1-c92c-4b97-b1dc-2a50e223f19e` | 02:56:03 | `03e6a14fa5efe9a4efa93aa4f5f6b3e6b24c1b2a551483653004df36f8fc83dd` |

The [test](../tools/type-flow-switch-boundary-oracle.test.mjs) uses
switchSelf at seeds.ts 21:27, baseline, singleThreadBinding true. Strict
tsconfig extends flow-families/tsconfig.json (ESNext target and module,
noLib, empty types), replacing files with globals.d.ts, seeds.ts, controls.ts
and boundaries.ts. No compiler overrides were supplied to registered
validation. A pass requires a **rejected** hook request with
status 2, null signal and errorCode, original “Unhandled case in
resolveStructuredTypeMembers” panic, no secondary invalid-memory-address
message, and matching version, commit and position. This tests failure
transport. It does not deliver a type, validate a stack attribution or
establish parity.

The manifests include the wrappers, hook sources, configs, inputs and
all cached overlay, manifest and executable bytes. Three warm entries
preceded the first test. The P signature observer added a fourth
(`d78b7e86…`) between tests. No entries changed within either bracket.
The [cache key](../tools/type-oracle-compiler.mjs) covers source, Go
environment and overlay contents. The baseline key below was independently
observed on the ordinary P1a controls with the same overlay options.
The transport test does not emit the executed path or assert a binary hash.

| Current input | SHA-256 or key |
|---|---|
| Baseline overlay identity | `2f2a264802a9b02be1c0cfbea7b2864cc6dba668b7e80c047459654642a7f461` |
| Verified cached oracle.test | `6b6a3a1f28b4f4b14f7e34a5dc1a4ce039b13aa2bff8d1d71f283b63d77eddce` |
| tools/type-oracle.mjs | `979c7e161ef639a9d005d98ebb6c544d90b31e97d7eee3def927b2616b00ed44` |
| Registered test source | `a126db171c8009074a85df9e97ee57b1d01535f359708aaeade5df5f381483fc` |
| fixtures/types/compiler-hook/oracle-test.go | `176b86a9694aca28d4e7d1b76403f6d726a46f66c3f12062be745a8abda9ac81` |
| Strict switch config | `0d22e08701a390638fc7caa6425f4dc49e3c335c30b5a3774960e378cd064ad1` |

**Historical limit.** The three source files, eleven profiles, ordinary
expectations, hook, regression and product tests survive. The local
`.cc/temp/n8c1/receipts/` archive (including capture, corrected product,
exploration and four transport records), owner audit and historical
`c9568712…` cache entry are absent here. The historical document records
two RED validations, a *failed* green-transport and one passing stable
check. The two RED inventories omitted controls.ts and boundaries.ts.
All eleven config hashes changed during green-transport. Missing termination
facts and the earlier unwind failure are
validation failures. They supply no native type. The old inputs changed,
the old build cache was unbracketed, and the executable used and serialized
requests are not authenticated by those observations. Today's config,
test and Go test fixture match the recorded stable prefixes, but the
JavaScript hook differs from the old `a22feaab…`. The two current warm
passes cannot explain that transition, certify a cold build, recover the
archive or close the interrupted experiment. Nothing was reconstructed.

## Practical impact and repair choices

Targeted text searches in the frozen `.cc/temp/command-center-aa484f4-corpus`
covered src and scripts TS/TSX excluding test/spec suffixes, tests,
`__tests__` and `node_modules`. No direct template index matching the pattern
or matching computed parameter was found. Computed-key hits included object
literals. Ordinary predicates and constrained functions exist (for example
`src/lib/mcp/discovery-command-center.ts:419` and
`src/lib/prompt-editor/reference-picker.ts:560`). No corresponding missing
dependencies were demonstrated there. The typeof switch at
`src/lib/agent-backends/cursor/worker/ipc.ts:237` handles a value after
objects have returned. It does not switch on an evolving array. **No
production impact established.** These searches cannot rule out indirect
types, other syntax or transient errors during editing. No corpus-wide
semantic run or value-flow measurement was made.

Estimates are engineering days for a focused correction and regression
tests, excluding review and broader validation. They are alternatives for
prioritization, with no acceptance decision attached.

| Owner | Estimate | Scope, risk and decisive tests |
|---|---:|---|
| Generic worker | 0.5–1 | Apply the native origin flag gate in the worker alone. Preserve alias equality, grouping, mapper caches and unchanged identity. Test the ten P1a cases at the final query, including the invalid key and both composite origins. |
| Public parameter-name formatting | 0.5–1 | Let the real clone completion reach the summary sequence. Keep preview nonforcing, removed initializer effects, prefix order and unsupported identity. Test Bad/Good, First, Init and Call with and without later errors. |
| Signature predicate and return | 1–2 | Retain the predicate completion and respect return-before-predicate acquisition, resolved-return state and cache replay. Test is/asserts, inferred and ordinary Boolean, next overload and next property. Avoid duplicate return acquisition. |
| Signature type-parameter children | 1–2 | Sequence actual constraint/default completions, preserving guarded absence, base/raw multiplicity and rest-first order. Test separate failures, both, next parameter and rest. Audit shared Child callers before widening that change. |
| Conditional infer display | 1–2 | Keep real guarded recovery through the inferred-constraint comparison and omission decision. Test explicit, omitted and equal constraints and the subsequent parameter/return. Check cache repetition separately. |
| Reverse member construction and argument inference | 2–4 combined | Trace and retain real source-property and single-signature completions at their respective owners. Test bad member with/without nesting, bad key, healthy symbol, later sibling and replay. Risks include symbol installation order, recursive inference and repeated causes. No placeholder read should be added. |

## Audit trail

Scratch under `.cc/temp/np-check/` holds the 68 P inputs, independent
checker and CLI receipts, `n.json` for 115 release requests, source
manifests and validation logs. `check.py` checks inputs, selector positions,
compiler/API agreement, program diagnostics, results, cause locations and
positive switch goldens, and generates and compares the tables above.
The P tables show the discriminating subset. `verify.py` checks the cited
locations, links, hashes, transport receipts and example text.

GDB was used only to locate branches. Release symbol traces and the
existing line-bearing debug build (SHA-256
`52aa1c7ebe6f7fe0779d9bbb7aca6a8cda7cdba92f0f5d0560f0047a9c8bef05`)
are separate from the direct release receipts. Breakpoints include the
index insertion, composite source and missing-constituents arms,
`NativeCompletion::admit`'s recovery arm, and the placeholder and source
reads. The valid index hit insertion then the worker error, the invalid
one hit neither, and both composite controls hit the worker. The admission
stacks for name, predicate and signature children lead to the sites above.
The optimized infer branch was checked separately against its disassembly
and repaired control. It returned a present constraint in both, with an
admission error only on the broken case. No product or compiler edits were
used. The debug executable is corroboration only, without a fresh build.
