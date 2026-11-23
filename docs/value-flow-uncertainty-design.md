# Value flow: located unknowns, soundness and migration

Status, 2026-11-10: proposed design support for the Part V revision authorized
by the charter decision "Capability F Part V: uncertainty model (approved
2026-11-10)". Owner answer `db5b16db-5174-408a-b746-6672eb3a776b` (charter
version 4) replaces that decision's item (2) with the assumption
`unmodified_builtins` below, and charter item 3 adds `source_semantics`.
Candidate 10: revised after the first review
(14 blocking findings, section 10), the second (10, section 11), the third
(3, section 12), the fourth (5, section 13), the fifth (1, section 14), the
sixth (4, section 15), the seventh (4, section 16), the eighth (2,
section 17) and the ninth (2, section 18). No production code,
test or fixture is changed by this revision.

The contract itself is in [Part V](flow-design.md#part-v-conservative-value-relationships),
section "External code, escape and unknowns". This document holds what
supports it: the soundness argument for each removed relation, the
family-by-family treatment of every construct that activates the global
envelope today, the runtime evidence, the cost argument and the rejected
alternatives. The V4 and V5 tasks in [the plan](flow-plan.md#v4-async-modules-patterns-and-exceptions)
sequence the implementation.

## 1. What changes

Today two mechanisms supply uncertainty beyond the located rows of Part V's
unknown table.

| Mechanism | Owner today | What it relates |
| --- | --- | --- |
| Global effect envelope | `Graph::effect`, `promote_effect`, `admit_effect`, `enveloped`, `effects`, `global_candidates` (`graph.rs`); the `envelope` join in `search.rs`; `enveloped_calls`, `enveloped_conversions`, `global_escapes` in `Solver::propagate` (`solve.rs`) | Every effect with every runtime slot, both directions. Once one effect exists, every call is an external boundary and every conversion is enabled. |
| Scoped boundary consumers (C-V0l) | `Solver::boundary_consumers`; `Graph::external_exposures`, `exposed`, `shared_bindings`, `membership_tests`; capture exposure in `Solver::external_entry`; the per-use `exchange` for bindings without an examined definition (`facts.rs`) | Every external boundary with every shared binding, every value retained at any other boundary, every iteration, every `in` test and every public property access; every escaped function's entry with each of its captured bindings. |

The revision deletes both. Every unknown is a graph node located at one
**entry site** (a value arrives from external or unsupported code) or one
**exit site** (a value flows into such code), joined to project slots only by
edges at that site. Search reports what it reaches over those edges, so no
result reports an unknown that its flow does not reach.

Results gain two assumptions beside `closed_project`: `unmodified_builtins`
(section 4) and `source_semantics` (charter item 3, Part V "Examined
universe").

## 2. The containment lemma

The argument for every removed relation rests on one property of the model.

**Lemma.** Let *E* be the escaped origins (closed over fields, elements,
unknown-key fields, private state, descriptor callables, resolutions,
prototype links and returns, as Part V defines escape), *G* the script-global
bindings, and *B* the built-in objects of section 4. Whenever external or
unsupported code runs, it can affect project values only by:

1. reading or writing the storage of an origin in *E*;
2. calling or constructing a function in *E*, with any arguments, receiver
   and `newTarget`;
3. reading or replacing a binding in *G*;
4. reading or changing an object in *B*;
5. returning or throwing a value into the project at an entry site;
6. receiving a project value at an exit site, including a property key or
   receiver handed to a possible trap or accessor, and a value a built-in
   object wraps (a `SuppressedError`).

A project object outside *E* is unreachable from external code: it was never
passed, stored, returned or thrown to it, and no built-in or global holds it.
The second clause of `unmodified_builtins` states the remaining premise, that
external code does not change such objects through some channel the model
does not see. The model covers each item:

1. the storage of each escaped owner is exchanged with that owner's escape
   unknowns (located at its escape sites);
2. an escaped function is entered with unknown arguments, `this` and
   `new.target` (located at its escape sites), and its body is modeled;
3. each script-global binding has its own unknown at its declaration;
4. `unmodified_builtins` excludes changes;
5. and 6. are the entry and exit unknowns themselves.

**The program is its source.** Under `source_semantics` (Part V) the lemma
is about the program the source denotes. Code TypeScript emits in place of
a construct (lowered forms, helpers, module conversion) is not external
code, because the analysis takes it to behave like the construct it
replaces. Where it does not, as in P41–P47, the result is outside coverage
and states so.

**The analysis is flow-insensitive.** A relation that external code
establishes at one moment is represented the same way whenever it happens.
External code that runs at a site *X*, where it receives no project value and
returns none, therefore adds no relation: everything it can touch is already
covered by items 1 to 4 at their own sites. This is why one boundary's
retained values need not be replayed at another boundary, and why running
external code (a getter, a Proxy trap, a later callback) needs no unknown at
the site where it happens to run.

**What the lemma needs from the transfer table.** Two conditions, which the
first review showed the first candidate broke in places:

- Every protocol the language runs on a project value is looked up through
  that value's own and inherited properties, never decided by allocation
  kind alone. This covers `Symbol.iterator` and `Symbol.asyncIterator`,
  `then` and `constructor` in resolution, conversion hooks, dispose methods
  and the standard `__proto__` accessor. A project-owned override is
  project code, not a built-in, so `unmodified_builtins` does not cover it
  (P18, P19, P20).
- Every value handed to possibly external code is an exit:
  - property keys reaching a possible Proxy trap (P17);
  - receivers of lookups through escaped or unknown prototypes (P5);
  - values thrown in a `using` scope, which the runtime may wrap (P24);
  - rejections nobody awaits (P23);
  - the environment of a direct `eval` (P21).

**Closure of the transfer table.** Part V's transfer table is closed: every
value-producing form either has a row or is a located deferral (section 5).
An empty slot therefore holds only implicit `undefined` or belongs to code
that never runs. The old global envelope also compensated for slots that a
deferred form might fill invisibly. With every deferral located, that
compensation is no longer needed.

## 3. Each removed relation, both directions

"Sources" means a query from a slot that may receive the value; "sinks" a
query from the origin or slot that may send it. "Discovery" means an
in-project edge the solver must still find. Every row states which located
unknown or edge keeps the answer sound, or that the assumption excludes the
case. Probe numbers refer to section 7.

| # | Removed relation | Sources | Sinks | In-project discovery that must remain |
| --- | --- | --- | --- | --- |
| R1 | Global envelope: each effect exchanged with every runtime slot (`enveloped`, the search join) | A value made by a deferred form is its deferral unknown, at the form; slots that receive it reach that node by edges | Operands of the form escape into its unknown at the form | The form's sub-expressions and nested statements are still modeled (section 5) |
| R2 | `enveloped_calls`: every call is external once an effect exists | A call's value is an unknown only where its callee may hold an unknown; that unknown is located where it entered | Arguments and receiver escape only at calls whose callee may hold an unknown | Dispatch to in-project targets is unchanged |
| R3 | `enveloped_conversions`: every conversion is enabled and converts an unknown | A conversion is enabled when the opposite operand may hold a non-nullish primitive or an unknown that reached it by edges | The operand converts through its own lookup chain; terminus `toString`/`valueOf` still make it escape at the conversion | Conversion calls to project hooks are unchanged |
| R4 | Each boundary exchanged with every script-global binding | A read of a script-global binding reaches that binding's unknown at its declaration (P16: another script replaces both `var` and `let` globals) | A value stored in it reaches the same unknown | Writes from escaped function bodies are body edges |
| R5 | Values retained at one boundary replayed at every other boundary (`external_exposures`) | A value produced later by external code is the unknown at the call or read that produces it | A retained value is reported at its own escape site: external code may hold it from then on | A retained callback is entered with unknown inputs at its escape site, so its body's writes (for example a captured `saved = input`) are found. The later `invoke()` site no longer appears; the earlier `retain(…)` site covers it |
| R6 | Each boundary with every iteration (`GetIterator` on a replaced iterator) | Under `unmodified_builtins` the array and string iterators are standard (P1 shows the excluded case). A project-owned `Symbol.iterator` or `Symbol.asyncIterator` on the iterable or its prototypes is not a built-in (P18): its lookup is a watched full property read, and any in-universe candidate or unknown makes the iteration a deferral with yields from its unknown. The standard array iterator reads `Get(O, index)` through the prototype chain, so the yields are a numeric known-key read on the operand, including another array set as its prototype and inherited getters (P30). An escaped iterable's elements are exchanged at its escape sites | The iterable escapes at a deferred iteration; otherwise it reaches external code only if it escaped, and is reported there | Iteration of non-arrays keeps its own located treatment; the existing spread-argument iteration (`Solver::iterate`) adopts the same lookups in V4a |
| R7 | Each boundary with every `in` test | `HasProperty` returns `ToBoolean` of any trap result, so the value is always the `computed` origin of the `in` (P6) | A trap receives the target and the key (P6), and `ToPropertyKey` keeps a symbol's or string's identity (P17). A trap is reachable whenever the `HasProperty` traversal visits an unknown or an escaped origin, whether receiver or prototype: a `{ __proto__: proxy }` literal (P28), or an escaped object whose prototype external code may replace. The key's string and symbol values, including its conversion hooks' returns, then escape at the `in`. Otherwise every candidate is a project origin that never reached external code, or a built-in, and neither can be a Proxy | None |
| R8 | Each boundary with every public property access (accessor entry through a shared prototype) | Built-in prototypes: changes are excluded by `unmodified_builtins` (C-V0l's `scoped-boundary-stop` fixture is the excluded case). The **standard** `__proto__` getter is not a change: it is modeled as a read of the receiver's prototype links (P25), so `first.__proto__.k = v` reaches `other.k`. A project prototype that escaped, or an unknown on the chain: its fields and unknown-key field are exchanged with its escape unknowns, so reads through it reach those | Built-in prototypes: excluded; `inst.__proto__` reaches the prototype origin's sinks through the links. An escaped or unknown prototype: R8a | Accessors defined by project code are modeled |
| R8a | *(kept, narrowed)* | — | A property load or store whose lookup visits an escaped origin, or an unknown or external value, other than the receiver sends the receiver, and for a store the stored value, to one unknown at that operation (P5: a getter installed on an escaped class prototype receives an instance that was never passed). The same holds for a prototype link set from `{ __proto__: ext }`. When the lookup visits such a candidate, receiver included, the key escapes there too (P28) | The receiver then escapes by the ordinary rule, linked once to its prototype's hubs |
| R9 | Each escaped function's captured bindings exchanged at its entry | The body's reads of captures are body edges; a captured binding receives external values only through body writes of unknown inputs | Values the body reads from captures flow out only through modeled edges, such as returns, which escape at the entry | None beyond the body. Direct `eval` is the only construct that reaches an environment beyond its operands. Emitted helpers that read the file's own globals (P47) are not modeled, under `source_semantics`. Its domain is the complete `PerformEval` environment (Part V): visible bindings, the this-container's `this`, arguments and `new.target`, and the home object (P21). Private names reach only objects already exchanged |
| R10 | Nullish-base reads as effects (`finish_references`, 120,142 corpus sites) | The read throws a runtime-created `TypeError` (P11). No project value is produced. A `catch` binding keeps its own unknown, which covers runtime errors | Nothing leaves | None |
| R11 | Deletions on unknown receivers as effects | Result: the `computed` boolean (P9: a `deleteProperty` trap returning an object still yields `true`) | The trap receives target and key; the key's string and symbol values escape at the `delete` when the base may hold an unknown (P17) | None |
| R12 | Uninitialized keys, receivers or super bases as effects (2,288 sites) | Empty means implicit `undefined`: a receiver or base throws, as in R10. A key becomes the dynamic key, a superset that keeps the dynamic read's terminus unknown | A store with an empty receiver throws; nothing leaves | None |
| R13 | Stores through unknown receivers as effects on every later read (V3f) | The receiver is external. If it is a project object that escaped and returned, its storage is already exchanged at its escape site. If it is a built-in object, the store is excluded by `unmodified_builtins` (P4). Any other external object is observed only by reads of external values, which are unknowns at those reads | The stored value escapes at the store | None |
| R14 | `__proto__` setter writes as effects (today raised by every dynamic store on a modeled receiver) | The standard Annex B setter changes only the receiver's prototype (P15). It is modeled as a store into the receiver's prototype links, and literal `__proto__` as the literal's links, both final in V4b. A dynamic-key store or read whose key slot may hold the string `__proto__` also takes that branch, keeping dynamic keys a superset of known keys (P32). An own `__proto__` definition suppresses the setter only when it is **guaranteed present** (Part V): a deleted or merely possible own property keeps the setter branch (P37). Lookups through the receiver then follow the stored candidates; an unknown candidate is covered by R8a | Nothing leaves: the standard setter runs no project-visible code. A store into an external receiver escapes the stored value there | None beyond the links |
| R15 | `cross` adding an "object escapes here" effect for unsupported unknowns | An object reaching any unknown escapes by the ordinary rule: its storage is exchanged with that unknown | Same | None |
| R16 | One binding with no examined definition: each use's unknown exchanged through the shared slot, so every read reports every other use | Each read reaches its own unknown, plus the values project writes store in the slot | Each write escapes at its own site; the slot carries project writes to project reads | Project write-then-read stays an edge |
| R17 | Heritage, descriptor, initialization and private-receiver domains as global effects | Bounded to the class's prototype links, the colliding `(owner, key)` field, the stored value, or the single operation (section 5) | Same | None |
| R18 | The single global thrown slot: every thrown value escapes, and every `catch` receives every throw | Per-function thrown slots with handlers (Part V `throw` row). A `catch` receives the values thrown in its `try` block, by its callees, and by rejections routed to it: PromiseResolve at `await`, `for await` and `await using`, and an async `return` into the function's thrown slot (P23, the `relay` case). It also has its own unknown | A thrown value escapes wherever it can leave the project: an escaped function's or uncalled export's entry, a module top level, **every async function** (an unawaited rejection reaches the host's `unhandledRejection`, P23), and a `using` scope's first declaration (the runtime wraps values in a `SuppressedError`, P24) | Callee-to-handler edges per dispatch. Owners for class code: initializers belong to the constructor, so they reach the `new` site (P27); static code, computed keys and decorators belong to the class definition's surroundings |

### Cases that could have made a `complete` result wrong

These were checked against the lemma. Each is covered by a located unknown or
excluded by the assumption.

- **A data property added to a built-in prototype** (P3), a **replaced
  iterator** (P1), **`Object.prototype.then`** (P2), a **replaced
  `Promise.prototype.then`** reached by an async `return g()` (P10), and
  **project code storing into a built-in through a received value** (P4).
  The first approved wording did not exclude any of them. Each is excluded by
  `unmodified_builtins`, which the owner adopted for this reason (owner answer
  `db5b16db`).
- **An accessor installed on an escaped project prototype** (P5): not
  excluded, because the prototype reached external code. It is covered by
  R8a and by the escaped prototype's storage exchange.
- **A non-literal `import()`** (P12) can return any project module's
  namespace. It is covered by the summary namespace of Part V (section 5,
  row 18). The module loader is part of the language, not external code that
  reads exports, so `closed_project` would not be the honest cover.
- **`new.target`** (P14) receives an in-project class, so it is modeled as a
  slot (section 5, row 21). A local unknown alone would leave sinks of the
  class `complete` without that destination. External code can construct an
  escaped function with itself or any other constructor as `newTarget`
  (P22: `new f()`, and `Reflect.construct(F, [], Other)` with a project
  `Other`). Escape and uncalled-export entry therefore store the function and
  the entry's unknown. Arrows use their enclosing function's slot (P22).
- **`arguments`** (P8) holds every argument; TypeScript 7.0.2 emits strict
  code, so the object is unmapped. It needs a Function-owned target fed by
  dispatch (section 5, row 20).
- **Direct `eval`** (P13, P21, strict) assigns any visible binding, and reads
  `this`, `arguments`, `new.target` and `super` of its this-container. It
  cannot create bindings outside itself. Its domain is that whole
  environment (section 5, row 19).
- **Script-global bindings** (P16) are shared with every other script in the
  realm. Covered by R4's per-binding unknown.
- **Symbol and string keys reaching a Proxy trap** (P17). Covered by the key
  escape at operations whose receiver may hold an unknown (R7, R11; Part V
  escape rules). This applies to get, set and definition as well as `in`
  and `delete`.
- **Project-owned protocol overrides.** An own `Symbol.iterator` on an array
  (P18), or `Symbol.asyncIterator` for `for await`, replaces the standard
  protocol. So does an own `then` on an `async_result` assimilated by an
  async `return` (P19), as does an own `constructor` that makes `await`
  assimilate it (P19), or a module exporting `then` assimilated by
  `import()` (P20). Covered by the protocol lookups of the iteration and
  resolution rows. An own `then` with the standard `constructor` is **not**
  consulted by `await` (P19), so `await` keeps the precise resolution there.
- **Rejections** reaching a handler only through an async `return`, or
  reaching the host unawaited (P23). Covered by rejection routing and the
  async thrown slot's escape (R18).
- **Values wrapped by `using` disposal** in a runtime `SuppressedError`
  (P24). Covered by the `using` scope's escape (R18).
- **The standard `__proto__` getter** returning a project prototype (P25).
  Covered by modeling it as a read of prototype links (R8).
- **Decorators** whose `addInitializer` callbacks receive each instance
  (P26). Covered by the decorator domain (section 5, row 17).
- **Second review.** The following cases are all covered with no further
  assumption:
  - keys reaching a Proxy prototype of a known object (P28), covered by key
    escape over the lookup chain;
  - key identities retained by an escaped object and handed out by
    `Object.getOwnPropertySymbols` (P29), covered by the keys slot in escape
    closure;
  - inherited elements and getters reached by the standard array iterator
    (P30), covered by the numeric read in the iteration row;
  - a project `constructor` whose `Symbol.species` getter the built-in
    `then` invokes (P31), covered by the standard-promise guard;
  - a dynamic key that may be `__proto__` (P32), covered by the
    getter/setter branch for dynamic keys;
  - a class named only in a type that `emitDecoratorMetadata` hands to
    external code (P33), covered by the decorator domain.
- **Fourth review.** The following cases are all covered with no further
  assumption:
  - a deleted own `__proto__` (or any deleted own property) that no longer
    shadows the inherited setter (P37), covered by guaranteed presence;
  - a tagged-template piece `"__proto__"` used as a key (P38), covered by
    the total possible-keys classes;
  - external code defining `then` on an escaped object, or extending an
    escaped JSON array (P39), covered by escape-aware protocol lookups and
    JSON storage;
  - the automatic runtime's `createElement` fallback, the fragment default
    through `reactNamespace`, and per-file runtime pragmas (P40), covered by
    the emitted call shape.
- **Fifth review.** A module that declares its own `Object`, so that the
  ES2015 emit `h(Panel, Object.assign({}, attrs))` or `Object.assign({},
  source)` calls project code, and an inline `__rest` that uses the shadowed
  `Object` (P41). Candidate 6 covered it by a lowering rule. It is now the
  boundary of `source_semantics` (row 39).
- **Sixth review.** These lowered cases are the boundary of
  `source_semantics` (row 39). Candidate 7 had modeled them as emitted
  code; charter item 3 replaced that:
  - an ES2015 `Object.assign` spread that reaches the standard `__proto__`
    setter;
  - an ES2015 `__awaiter` that calls an own `then` which native `await`
    bypasses (P42);
  - a `noEmitHelpers` build calling a project `__rest` (P43);
  - a script's inline helper supplied by another script (P44).
- **Seventh review.** These cases are also the boundary of
  `source_semantics` (rows 39 and 40). Candidate 8 had covered them by
  helper domains and interop exceptions:
  - a module's own `Object`, whose method an inline `__rest` calls with
    `source` (P47);
  - CommonJS output (P46): the import/export row applies to every format,
    and interop differences are outside coverage.

No case needs an assumption beyond `closed_project`, `unmodified_builtins` and `source_semantics`. The sixth and seventh review cases (lowered constructs, helper sources and CommonJS conversion) are outside coverage under `source_semantics`, not covered by located unknowns.

## 4. Which objects are built-in

For `unmodified_builtins`, a **built-in object** is an object that the
ECMAScript implementation or the host creates before project code runs, and
whose standard properties the modeled semantics consult without reporting an
unknown:

- the prototypes of the built-in terminus table (`Object.prototype`,
  `Function.prototype`, `Array.prototype`, `Promise.prototype`, the `String`,
  `Number`, `Boolean`, `BigInt` and `Symbol` prototypes, `RegExp.prototype`);
- the iteration intrinsics the iteration, spread and pattern rows rely on:
  %IteratorPrototype%, %ArrayIteratorPrototype%, %StringIteratorPrototype%,
  %AsyncIteratorPrototype% and %AsyncFromSyncIteratorPrototype%;
- %Promise%, whose identity `PromiseResolve` tests through `constructor`;
- the configured library's global `Symbol` and its well-known symbol
  properties.

"Standard" means as ECMA-262 2026 and Annex B define them, and as the
terminus key table records. Every other host or library object is an
external value. That includes `globalThis` and its other properties,
`window`, `process`, DOM objects and library modules, and also library
globals such as `Object`, `Reflect` and `TypeError`, with their methods.
The intrinsic %Promise% and `Promise.prototype` stay built-in (above), but
calls of `Promise`'s methods are external calls, like any built-in method. The analysis relies on none of their properties, so changing one
stays inside coverage:

- a read of one is already an unknown at the read;
- a call of one in the source is an external call;
- a store into one is an escape at the store.

For example, `globalThis.cache = map` reports `map` escaping at that store.
Under `source_semantics` (Part V), no construct is modeled as an emitted call
of a library global such as `Object.assign`, so no answer depends on those
globals' properties.

**What a result reports at a store that violates the assumption.** A project
store into a built-in object always goes through a value the project received
from external code (`Object.getPrototypeOf(o)`, `o.__proto__`, `Array.prototype`
read from the library global). It is therefore a store into an external value:
the stored value escapes there, as an `external_code` unknown at the store in
`--sinks`. Reads of the same key on other objects do not report it; the
assumption excludes the change.

## 5. Families: local treatment of every envelope trigger

The counts are corpus sites from the 2026-11-10 investigation. "Precise"
means a transfer-table row that V4 implements; "deferral" means a located
unknown that stays.

**The located-deferral rule** applies to every construct listed as a
deferral, unless its row says otherwise. For a construct *X* with evaluated
operands *e₁…eₙ* and written targets *t₁…tₘ*:

- each operand's value escapes into one unknown *U_X* at *X* (step `escape`);
- *X*'s own value and each target receive *U_X*;
- every sub-expression and nested statement of *X* is still modeled, with its
  own rows;
- an origin reaching *U_X* escapes by the ordinary rule, so functions
  reachable from the operands are entered with unknown inputs and their
  storage is exchanged with *U_X*.

The rule is sound for any construct whose effect is bounded by its operands,
what is reachable from them, its targets and the shared world. That shared
world (escaped values, script globals, built-ins) is covered by the lemma.
Constructs that reach further get their own domain below:

- direct `eval` (its environment);
- `arguments` and `new.target` (their callers);
- decorators (later construction of the class, whose initializers receive
  each instance, P26);
- non-literal `import()` (every module);
- implicit protocols (iteration and resolution, whose project-owned hooks
  are looked up first).

| # | Family (corpus sites) | Treatment | Final or interim | Increment |
| --- | --- | --- | --- | --- |
| 1 | JSX elements and attributes (≈45% of 225,199 catch-all sites) | A call: the facts owner lowers each element to exactly the call TypeScript's JSX transform emits (Part V JSX row). `CompilerOptions.GetJSXTransformEnabled` decides whether the transform runs, and `ast.GetJSXImplicitImportBase` picks classic or automatic **per file**: `@jsxRuntime classic` forces classic, while `@jsxImportSource`, `@jsxRuntime automatic` or a `jsxImportSource` option forces automatic under `jsx: react` (P40). Classic calls `jsxFactory`/`@jsx` or `reactNamespace.createElement`, with fragments through `jsxFragmentFactory`/`@jsxFrag` or `reactNamespace.Fragment` (P40). Automatic imports `_jsx`/`_jsxs`/`_jsxDEV`/`Fragment` from the runtime path of the base. A key after a spread falls back to `createElement` from the base with classic argument placement (P40). Props are the object literal `transformJsxAttributesToObjectProps` builds, one origin per element, with spread attributes copied as object spread at every target (`source_semantics`; the ES2015 `Object.assign` form, P41, is down-leveling). An in-universe factory is entered (P35, P36); an external one is an external call whose arguments escape and whose value is the element's unknown. With `jsx` unset, `preserve` or `react-native`, the element is an external construct: its operands escape and its value is an `external_code` unknown | Final | V4b |
| 2 | `await` (≈18%) | Precise: **PromiseResolve**. An `async_result` whose `constructor` lookup can yield only the built-in gives its resolution slot without consulting `then` (P19). Every other value goes through thenable resolution: a watched full `then` read, where any in-universe candidate or unknown makes a deferral at the `await`. Rejection routes the function's thrown slot to the `await`'s handler | Interim: deferral rule | Interim V4b, precise V4c (rejection routing V4f) |
| 3 | Async functions and arrows (25,191) | Precise: `async_result` and its resolution slot. Async `return e` uses **thenable resolution**: a returned `async_result` gives its resolution slot only when it is **standard** (`then` and `constructor` can yield only the built-ins). An own `then` (P19), or a project `constructor` whose `Symbol.species` getter the built-in `then` runs (P31), makes a deferral at the `return`. Rejection routes into the function's own thrown slot (P23 `relay`), which escapes at the function | Interim: body and parameters modeled as an ordinary function; the call value is the deferral unknown at the function; returns escape into it | Interim V4b, precise V4c (rejection routing V4f) |
| 4 | Object patterns and shorthand (≈14%), destructuring (7,987), binding patterns (3,096), assignment patterns | Precise: property reads (getters invoked), element iteration under the iteration protocol check (row 8), rests, defaults | Interim: the initializer escapes; every bound name receives the pattern's unknown | Interim V4b, precise V4e |
| 5 | Identifiers counted by the catch-all (≈10%) | An expression identifier is a binding read under the identifier rules (lexical slot; external read with its own unknown, row 32; `arguments`, row 20). A non-expression identifier (JSX name, label) carries nothing. V4b starts with a census of this bucket by parent kind, and each parent kind takes its own row | Final | V4b |
| 6 | Spread (≈6%) and array spread (2,914) | Precise: array spread iterates under the protocol check (row 8); object spread copies own storage (getters invoked) at every target, defining own data properties, so an own `__proto__` key stays a field (`source_semantics`; the lowered `Object.assign` behavior of P42 is outside coverage). The implemented spread arguments (V3h) adopt the protocol check in V4a | Interim: the operand escapes; an array literal's elements, or an object literal's unknown-key field, receive the unknown. The literal keeps its identity | Interim V4b, precise V4e; spread arguments V4a |
| 7 | `throw` (≈2%) | Precise: per-function thrown slots and handlers (Part V `throw` row): handlers owned by function bodies, by constructors (initializers, P27) and by class surroundings (static code, computed keys, decorators). Callee → call-site handler per dispatch; rejection routed wherever an `async_result` is resolved. `using` scopes are handlers that also escape their values at the first declaration (P24). Thrown slots escape at entry sites, files and every async function (P23). A `catch` binding receives its handler's values and its own `external_code` unknown | Interim: thrown values escape at the `throw`; the `catch` binding is its own unknown | Interim V4b, precise V4f |
| 8 | `for` statements (≈1.5%) | `for (;;)` transfers nothing; its parts are modeled. `for…in`: key is `computed`. `for…of`, `for await`, spreads and array patterns use the **iteration protocol check**: a watched full read of `Symbol.iterator`, preceded by `Symbol.asyncIterator` for `for await`, on each operand origin. Unknown-key fields count when the origin escaped (external code may store under any key, P39), and otherwise only if the possible keys (row 38) of some dynamic store on the origin include the protocol's symbol, which an object key's conversion hook can return (P34). An index-filled array (`rows[i] = row`, counter `i`) has only numeric possible keys, so it iterates to its own elements only. If the read can yield only built-in termini, the standard array iterator's yields are one numeric known-key read on the operand through the ordinary lookup row: own elements, an array prototype's elements and inherited getters (P30). Otherwise the iteration is a deferral with the operand escaping, keeping that read as well (P18) | Iteration interim: deferral rule for every operand | Interim V4b, precise V4e |
| 9 | Property reads on a possibly nullish base (120,142) | No unknown. The thrown `TypeError` is runtime-created (P11) and covered by the `catch` unknown | Final | V4b |
| 10 | Uninitialized keys, receivers or super bases (2,288) | Receiver or base: as row 9. Key: the dynamic key | Final | V4b |
| 11 | Dynamic `import()` (659) | Literal specifier resolved in the universe: precise, an `async_result` whose resolution is **thenable resolution** of the namespace (a namespace exporting `then` makes a deferral at the import, P20), whose rejection is the module's top-level thrown slot. Resolved outside, or unresolved: `external_code` at the call. Non-literal: row 18 | Interim (literal): deferral rule | V4b interim, V4d precise |
| 12 | `delete` (hundreds) | Result `computed`; key conversion modeled. When the base may hold an unknown, the key's string and symbol values escape at the `delete` (P17). `delete` of an identifier, super reference or private name is invalid or throws: a deferral with no operands | Final | V4b |
| 13 | Stores through unknown receivers (hundreds) | The stored value escapes at the store. No relation to other reads (R13) | Final | V4b |
| 14 | `__proto__` writes (hundreds) | Standard setter (Part V property-write row): the receiver's prototype links receive the stored object values (`null` adds the empty chain; other primitives change nothing). An own `__proto__` suppresses the setter only when guaranteed present (P37). A dynamic-key store or read whose **possible keys** (row 38) include `__proto__` takes the same setter or getter branch (P32), including an object key whose conversion hook returns `"__proto__"` (P34). Nothing escapes, except a store into an external receiver. The standard getter (row 35) is modeled at the same time as the removal of R8 | Final | V4b (getter, including its dynamic-key branch, V4a) |
| 15 | `{__proto__: e}` in literals | Part V object-literal row: the literal's prototype links receive `e`'s object values; no field is created | Final | V4b |
| 16 | Generators and `yield` | Stays deferred: the call binds arguments normally; the call's value is the deferral unknown at the call; `yield` and `yield*` operands and returns escape at their sites; `yield`'s value receives the unknown at the `yield`; thrown values escape at the call | Final | V4b |
| 17 | Decorators, including decorated classes | Stays deferred, with a class domain at its first decorator (Part V). These escape there: every decorator value, the class origin, its prototype, and the construction receiver of every construction of the class (`addInitializer` callbacks and field initializer replacements receive each instance, P26). Each decorated member's initial value escapes too, and with `emitDecoratorMetadata`, every class or value the metadata serializer emits for a decorated declaration (P33). TypeScript's `tstransforms/metadata.go` decides which declarations carry metadata, and `tstransforms/typeserializer.go` which type references become values. The class binding and decorated members' slots receive the unknown. Class and member bodies are modeled | Final | V4b |
| 18 | Non-literal `import()` | One **summary namespace** origin for the program. Its field `k` is fed by export `k` of every in-universe module whose namespace exports no `then`: one edge per export. Its unknown-key field stays empty (namespaces reject writes), so a known-key read finds only the modules exporting that name, and a dynamic read unions every field. Each non-literal import's resolution receives the summary and its own `external_code` unknown. A namespace exporting `then` escapes at that export's declaration (dynamic import may assimilate it, P20). Search reports the namespaces the summary stands for through report-only edges. The specifier converts | Final | V4b |
| 19 | Direct `eval` | Strict code (P13, P21). The domain is the complete `PerformEval` environment: every lexically visible binding except script globals (already shared, R4); the this-container's `this`, all-arguments and `new.target` slots (an arrow's are its enclosing non-arrow function's or class initializer's); and the home object for `super`. It is reached through per-scope directed environment hubs (a terminal read hub fed by the scope's bindings and its parent's read hub; a marker-only write hub feeding its mutable bindings and its parent's write hub), so *b* bindings and *e* eval sites cost *O(b + e)*. The argument escapes; the call's value is the unknown. `with` stays a whole-input binder refusal | Final | V4b |
| 20 | `arguments` | `Function` owns an all-arguments target that dispatch and external entry fill with every argument at every position. It escapes into the unknown at each `arguments` site, and the expression's value is that unknown | Final | V4b |
| 21 | `new.target` | Precise slot per function: construction dispatch stores the constructed callee, `super(…)` forwards the incoming value, an ordinary call stores nothing, and arrows read their this-container's slot. Escape and uncalled-export entry of a constructible function or class store the function itself and the entry's unknown (P22: external `new f()` and `Reflect.construct(F, [], Other)`) | Final | V4b |
| 22 | `import.meta` | An `external_code` unknown at the site (a host object) | Final | V4b |
| 23 | `using`, `await using` | Precise: the dispose calls of the table; `await using` awaits through PromiseResolve. Thrown values of the scope and its dispose calls escape at the first declaration (row 7) | Interim: the binding holds the initializer's identity; the resource escapes at the declaration | Interim V4b, precise V4e (its handler V4f) |
| 24 | External construction (`new Ext()`, `super(…)` to an external base, implicit derived constructors) | Bounded domain: arguments, the construction receiver (the site's `instance` origin), and the constructed callee (the derived class, as `newTarget`) escape at the `new`, `super(…)` or class declaration. The construction result and post-`super` `this` also receive an `external_code` unknown there. The derived prototype escapes with the class, so its methods are entered with unknown inputs | Final | V4b |
| 25 | JSON modules | Precise: one `json_module` origin per file. Its reads yield itself and its unknown-key field, which receives every store into it, so a JSON value that escapes and is mutated externally yields that unknown, also under iteration (P39) | Interim: an import of one binds a deferral unknown at the import | Interim V4b, precise V4d |
| 26 | Side-effect-only imports | Nothing: an in-universe module's top level is already examined; an external module's code is covered by the lemma | Final | V4b |
| 27 | Unrepresentable property names | The key is dynamic; the `unrepresentable_identity` unknown exchanges with that operation's value (load) or stored value (store) only | Final | V4b |
| 28 | Descriptor collisions, nonconfigurable redefinition, data replacing an accessor | Candidates stay unioned (a may-superset of every ordering); one unknown at the definition exchanges with the colliding `(owner, key)` field only | Final | V4b |
| 29 | Field initialization on an unexamined receiver | A store into an external value: the value escapes at the initializer | Final | V4b |
| 30 | Invalid private brand, missing private accessor half, auto-accessor without backing, private method write | The operation throws. A deferral at the operation: the load's value receives it, the stored value escapes into it | Final | V4b |
| 31 | Invalid or `null` heritage, invalid `super`, private names without a declaration, rejected rest parameters and parameter properties, TS1358 tagged templates, deferred operators | Deferral rule at the site. For heritage, the class's prototype links receive the unknown, so only lookups through that class reach it | Final | V4b |
| 32 | Reads and writes of a binding with no examined definition (226,572 in envelope mode) | Per use (R16): a read receives its own `external_code` unknown and the slot; a write stores into the slot and escapes at its own site | Final | V4a |
| 33 | Every call as an external boundary (503,651 in envelope mode) | Only calls whose callee may hold an unknown are external | Final | V4b (envelope removal) |
| 34 | Top-level `this` | Unchanged: an ES module's top-level `this` is implicit `undefined`; a script's is an external value at the site | Final | — |
| 35 | The standard `__proto__` getter (part of R8's removal) | A read reaching `Object.prototype.__proto__` yields the receiver's prototype links. For a built-in terminus, that is an `external_code` unknown at the read (P25) | Final | V4a |
| 36 | Keys reaching possible Proxy traps (part of R7 and R11) | The key's string and symbol values, including returns of its conversion hooks, escape at a get, set or `in` whose lookup visits an unknown or escaped origin (receiver or prototype, late arrivals included, P28), and at a `delete` or definition whose receiver may hold an unknown (P17) | Final | V4a |
| 37 | Key identities retained by objects (part of escape closure) | Each origin's keys slot holds the string and symbol values under which properties are defined or stored on it by computed or dynamic keys; it is storage, so it escapes with its owner (P29) | Final | V4a |
| 38 | Possible keys (one operation for every special-key decision) | `ToPropertyKey` over every value a key slot may hold. Literals give their spelling, symbols themselves. Tagged-template pieces and JSX intrinsic tags give their exact value (P38). Other `computed` origins are classified by producing operator: any string for string-capable `+`, templates and `for … in`; a fixed set for `typeof` and string iteration; numeric strings for arithmetic and updates; `"true"`/`"false"` for comparisons. Any producer without a narrower class gives any string, which covers accessor results, `name`, enum reverse mappings, string index reads and JSON values. Objects give the primitive returns of their conversion hooks, with a built-in terminus hook giving any string. Unknowns give any key. Late arrivals replay. Used by the `__proto__` branch, the protocol lookups' unknown-key counting, the keys slot and key escape (P34) | Final | V4a |
| 39 | Constructs that TypeScript lowers for an older target, through emit helpers or plain emitted code: spreads, rest, async functions, async generators, `for await`, private elements, auto-accessors and `using` | Modeled by their ECMAScript rows at every target, under `source_semantics` (charter item 3). Emitted helpers, where they come from (inline, `tslib`, `noEmitHelpers`) and the globals their bodies read are not modeled. P41–P47 record where helper behavior differs from the construct: a shadowed `Object.assign`, `[[Set]]` reaching the `__proto__` setter, `__awaiter` calling an own `then`, a project `__rest` under `noEmitHelpers`, a script helper from another script, ES2021 private and define emit, and a shadowed `Object` read by inline `__rest`. Those cases are the assumption's boundary | Final | V4a2 (the assumption in output); no lowering work |
| 40 | Module format: CommonJS output (`module: commonjs`, `.cts`, `node16`/`nodenext` CommonJS files) | The import/export row at every module format, under `source_semantics`. `require`, the `exports` stores, `__esModule`, the interop helpers and `Promise.resolve().then(…)` for `import()` are not modeled. Imports resolve as the binder resolves them under `esModuleInterop`. Under `resolveJsonModule`, a JSON module's namespace and default imports are its `json_module` value. P46 shows the conversion preserving these values for ordinary in-universe modules; a shadowed `Promise` or `Object`, a project `__importStar` under `noEmitHelpers`, or a `tslib` mapped into the project is outside coverage | Final | V4d (both formats give the same answers) |

**C-V0l's global domains** are now all bounded:

- direct `eval`: row 19;
- "unresolved capture domains": with every deferral located, an escaped
  function's environment is reached only by its modeled body or by a direct
  `eval` inside it (row 19), so none remain (R9);
- external construction: row 24;
- the reference domain: rows 9, 10 and 12;
- the descriptor and initialization domains: rows 28 to 30.

## 6. Cost

Notation:

- *N*: the examined program (syntax nodes and modeled transfers);
- *X* and *Y*: the exit and entry sites;
- *O*: the escaped origins, and *S* their storage slots;
- *C*: the (escaped holder, held origin) pairs, that is, origins found in
  escaped storage, counted once per holder;
- *P*: the property operations;
- *D*: the dispatched `(call, target)` pairs;
- *M*: the in-universe modules, and *E* their exports.

The solver is an inclusion solver: its unavoidable work is the solution's
entries. The relations below add no term that multiplies two project-wide
sets.

**Escape (chained hubs).** Each escaped origin *o* has an inbound hub
*in(o)* and an outbound hub *out(o)*. Neither carries real origins: *in(o)*
carries at most one unknown marker per reason, and *out(o)* is a terminal
like an unknown node, so arrivals there are escapes processed by the solver,
not copies.

1. An exit site *U* at which origin *x* arrives directly: one edge from
   *out(x)* to *U*, one from *U* to *in(x)*. Work: one per (exit edge,
   arriving origin), a solution entry of the exit's source slot.
2. Each storage slot *s* of *o*, including slots created later: one edge from
   *in(o)* to *s*, one from *s* to *out(o)*. Work *O(S)*.
3. A value *x* arriving in a storage slot of escaped *o*: if the pair
   *(o, x)* is new, one edge from *in(o)* to *in(x)*, one from *out(x)* to
   *out(o)*, and *x* is escaped if it was not already. Work *O(C)*. The pair is
   linked once, however many escape sites *o* has; the reported sites of *x*
   are found by search through the chain.
4. An escaped function *f*: its parameters, `this`, all-arguments and
   `new.target` slots receive *in(f)*, and its return and thrown slots feed
   *out(f)*. A constant number of edges per function, entered once.

Hence a container with *f* object-valued fields escaping at *e* sites costs
*O(e + f)*, not *e × f*. A chain of *n* objects linked by a field, whose root
escapes at *e* sites, costs *O(n + e)*.

**R8a.** One unknown per property operation whose lookup first visits an
escaped or unknown non-receiver candidate (two edges). The receiver *r*
escapes there by rule 1, and its prototype link makes the prototype a held
origin of *r* by rule 3: one pair *(r, P)* per receiver, not per operation or
escape site. *n* reads on *k* fresh instances of a class whose prototype
escaped cost *O(n + k)*.

**Keys at possible traps.** One edge from the key operand, and from each
conversion hook's return, to the operation's unknown: *O(P)*.

**Protocol lookups.** Iteration and resolution add one watched property
read per (operation, arriving operand origin), a solution entry of the
operand slot, and replay through `solve/watches.rs` only on a change to the
looked-up name.

**Summary namespace.** One origin for the program. One edge per export into
its named field (*O(E)*), and one origin inclusion per non-literal import
site, never one per module. Its unknown-key field stays empty, because
namespace objects reject writes, so a known-key read never receives other
names' exports. Report-only edges (*O(M)*)
let search name the namespaces.

The scheme does not make reads cheaper than their answers. A read `m.k` of
an import result takes one edge from the summary's field `k`, which holds
every module's export `k`. If *M_k* modules export `k` and *r_k* reads take
it, the inclusion solution holds *M_k × r_k* entries. That is the summed
size of those reads' answers, since each read may yield any of those
exports, and every inclusion solution that lists them per slot pays it. The
bound therefore carries an explicit answer term *A* = Σ_k *M_k · r_k*. A
dynamic read contributes all *E* exports, its own answer. With distinct
export names every *M_k* is 1, so *A* is the number of reads. Non-literal imports are rare (the
corpus has 659 dynamic `import()` sites in all, literal ones included). V7
may represent such shared sets once, but this design does not assume it.

**Eval environment.** Per-scope directed hubs (Part V): each binding of a
scope containing a direct `eval` adds one edge into the scope's read hub, or
one from its write hub if mutable; each scope adds two to its parent; each
eval site adds two; each this-container adds a constant number. *O(B + scopes
+ eval sites)*, where *B* counts the bindings of scopes holding an eval.

**Possible keys.** One classification per (keyed operation, arriving key
value), plus one per arriving conversion-hook return: solution entries of
the key slot and the hook return slots.

**JSX.** Each element adds one call, one props origin with one edge per
attribute, and one edge per child: *O(N)*. The factory is an ordinary
callee.

**Keys slot.** One edge from a computed or dynamic key operand, and from its
conversion hooks' returns, into the keys slot of each receiver origin the
operation reaches: a solution entry of the receiver slot.

**Throw routing.** One edge per throw site, per dispatch (callee thrown slot
→ handler), per resolution of an `async_result` (rejection) and per `using`
scope: *O(N + D)*.

**Totals.** Nodes are *O(N + X + Y + P + O + M + scopes)*. Edges are
*O(N + X + Y + S + C + P + D + E + B)*. Solver work is *O(edges + solution
entries)*. Solution entries are the modeled origins per slot, *A*
included, plus at most one unknown marker per reason (`external_code`,
`unsupported_semantic_form`, `unrepresentable_identity`) per slot. *C* and
the per-arrival terms are bounded by solution entries.

Two contract properties support this:

- **An unknown's identity never selects a solver transfer; only its reason
  does.** Search recovers the located sites by following edges. Today
  `unknown_read`'s `Filter::Origin(owner)` for unknown owners and
  `conversion_receivers` keyed by unknown identity break this property;
  V4a re-keys them by reason.
- **Search guards the markers over unpaired reachability** (Part V). The
  guard runs only when the root holds a marker of a reason that the
  reported answer lacks. It then traverses backward without call/return
  pairing, under the same filters. It fails with `Internal` only when that
  traversal finds no located unknown of the reason. A marker excluded only
  by V6's pairing is legitimate: `a = identity({})` beside
  `identity(external())` keeps `a` `complete`.

The old products are gone: boundaries × properties, boundaries ×
boundaries, boundaries × shared bindings, effects × slots, and escape sites
× transitively escaped storage.

**Generated shapes whose solver work must grow linearly.** Counted work
(edges, value inclusions, worklist steps, escape pairs, lookups and watch
replays) at three sizes, asserted linear as the existing `assert_linear`
scaling tests are. Search work for a query is its answer size and is not
counted as solver work.

| Shape | Sizes vary | Answer also asserted |
| --- | --- | --- |
| L1 | *c* calls of a declared external function and *r* reads `o.a` of an object literal never passed anywhere (the `c250_p250` project) | `--sources` of one read: exactly the literal, `complete` |
| L2 | One object escaping at *e* call sites, with *f* fields read in the project | Each field read: the *e* escape sites |
| L3 | *k* callbacks each retained at its own external call, then *n* later external calls | Each callback parameter: only its own escape site |
| L4 | *s* script-global bindings and *c* external calls | A read of one binding: only its own declaration unknown |
| L5 | *d* deferred or external constructs (JSX elements under an external runtime, generator calls, decorated classes) and *r* unrelated reads | The reads: `complete` |
| L6 | *t* throws and *h* catches across *f* functions with call chains, including async functions awaited and returned | One catch: its own unknown and the throws its callees and awaited results can reach |
| L7 | *i* array iterations and *c* external calls | The yields: the arrays' elements, `complete` |
| L8 | *n* reads on *k* fresh instances of a class whose prototype escaped once | Work linear in *n + k*; each read keeps its own R8a site |
| L9 | *m* non-literal imports and *M* modules exporting distinct names (each name exported by one module), each import result read for one name | Work linear in *m + M*, since *A* = *m* and the summary's unknown-key field stays empty; a read reports the one module exporting that name. The shape where *M* modules share a name read *m* times is not a linearity test: its work is *A* = *M · m*, the answers' size |
| L10 | A chain of *n* objects linked through a field, whose root is passed to *e* external call sites | Work linear in *n + e*; the deepest field reports all *e* sites |
| L11 | One container with *f* object-valued fields, each holding a method, passed to *e* external call sites | Work linear in *f + e*; each method's parameter reports all *e* sites |
| L12 | One function with *b* local bindings and *e* direct `eval` sites, plus nested blocks holding further evals | Work linear in *b + e*; an eval in one block does not reach a sibling block's bindings |
| L13 | *j* JSX elements under an in-universe classic factory and *j* under an external automatic runtime, beside *r* unrelated reads | Work linear in *j + r*; the reads stay `complete`, and the factory's parameters report each element's props origin |

Every V4 and V5 increment adds the shapes its families touch (plan tasks).

## 7. Runtime evidence

Throwaway probes, not committed oracle tests: `.cc/temp/uncertainty-probes/`,
`run.sh` and `results.txt`, manifest `manifest.sha256` (SHA-256
`a3eb08c35d0cef4ec57293f0f8e78dd5329113ddc4d38396c1b9e0a01ed8f052`, 47 probes;
P17–P27 were added for the first review, P28–P33 for the second, P34–P36
for the third, P37–P40 for the fourth, P41 for the fifth, P42–P44 for the
sixth and P45–P47 for the seventh). Each probe compiles `main.ts` with
the pinned TypeScript 7.0.2 native compiler
(`.cache/compiler-oracles/typescript-darwin-x64-7.0.2`, "Version 7.0.2") with
no diagnostics (target ESNext; P26 uses ES2022 because Node 24 does not run
native decorator syntax, so its decorators are the emitted `__esDecorate` and
`__runInitializers` helpers; P33 uses ES2022 with `experimentalDecorators`
and `emitDecoratorMetadata`, with a minimal external `Reflect.metadata`), and runs the emit on Node v24.16.0, with plain-JavaScript
`outside.js` as the external code. The committed dynamic oracle
(`tools/value-flow-oracle.mjs`) runs only authored fixtures. This revision
changes none, so its existing roots `scoped-boundary-stop` (shared-prototype
getter) and `scoped-implicit-entry` (replaced iterator, Proxy `has`, later
retained callback) are cited as committed evidence.

| Probe | Observation | Used by |
| --- | --- | --- |
| P1 | `Array.prototype[Symbol.iterator]` is a writable, configurable data property; replacing it by a plain write makes `take(...list)` call a callback held only in a never-passed array | Section 4; reason the first wording was insufficient |
| P2 | `Object.prototype.then = f` (data) makes `await local` pass a never-passed literal to `f` | Same |
| P3 | `Object.prototype.handler = cb` inside `register(cb)` makes an empty project object's `handler` read return the project's `cb` | Same |
| P4 | Project code: `Object.getPrototypeOf({}).tag = v` makes `({}).tag === v` | Same; section 4 store reporting |
| P10 | A replaced `Promise.prototype.then` is called 0 times by `await g()` and once by an async `return g()` | Same; V4c resolution |
| P5 | A getter installed through `Object.getPrototypeOf(inspected)` on an escaped class prototype receives a second, never-passed instance | R8, R8a |
| P6 | A Proxy `has` trap receives 2 arguments (target, key); `"probe" in o` is the boolean `true` though the trap returned an object | R7 |
| P7 | `Function.prototype[Symbol.hasInstance]` is non-writable and non-configurable | V3v's language-defined terminus |
| P8 | Emit begins `"use strict"`; `arguments[0]` keeps the original argument after the parameter is reassigned; `arguments` is not an array | Row 20 |
| P9 | A `deleteProperty` trap receives 2 arguments (target, string key); `delete` yields `true` for an object trap result | R11 |
| P11 | A nullish property read throws a `TypeError` that is no project value | R10, row 9 |
| P12 | `import(names[0])` returns the same export object as the static import of that project module | Row 18 |
| P13 | Strict direct `eval` assigns an enclosing `let`; its own `var` does not leak to the global object | Row 19 |
| P14 | `new.target` in a base constructor is the derived class `D` for `new D()` | Row 21 |
| P15 | `{__proto__: p}` and `o.__proto__ = p` both make `p`'s fields inherited | Rows 14, 15 |
| P16 | A classic script's `var` and `let` globals are replaced by another script in the same realm (`node:vm`); the emit begins `"use strict"` | R4 |
| P17 | Proxy `has`, `deleteProperty` and `get` traps each receive the same `Symbol.iterator` value used as the key | R7, R11, row 36 |
| P18 | An own `xs[Symbol.iterator]` on an empty array literal supplies the value seen by array destructuring, array spread and argument spread; an own `Symbol.asyncIterator` wins in `for await` | R6, rows 6 and 8 |
| P19 | With an own `then` on an `async_result` and the standard `constructor`, `await p` yields the original resolution, while `async function f() { return p; }` yields the replacement; with an own `constructor` too, `await q` yields the replacement | Resolution row, rows 2 and 3 |
| P20 | `await import("./thenable.js")` of a module exporting `then(resolve)` yields the object `then` resolves with | Rows 11 and 18 |
| P21 | Strict direct `eval` reads the method's `this`, `arguments[1]` (an unnamed extra argument), `super.m()` and `new.target` | Row 19, R9 |
| P22 | External `new f()` and `Reflect.construct(F, [], Other)` give `new.target` the values `F` and the project class `Other`; an arrow inside a constructor reads the constructor's `new.target`. TypeScript rejects `new.target` in a field initializer (TS17013) | Row 21 |
| P23 | An unawaited rejection of an async function reaches `process.on("unhandledRejection")` as the thrown project object; a rejection adopted by `async function relay() { return p; }` reaches the `catch` around `await relay()` | R18, rows 3 and 7 |
| P24 | When both the block and the dispose method throw, the `catch` receives a runtime `SuppressedError` whose `suppressed` is the block's value and `error` the dispose method's | R18, rows 7 and 23 |
| P25 | `first.__proto__.k = v` makes `other.k === v` for a second instance; `inst.__proto__` is the project object assigned to `F.prototype`; `Der.__proto__` is `Base` | R8, row 35 |
| P26 | A field decorator's `addInitializer` callback receives the constructed instance; the emit calls `__runInitializers(this, …)` in the constructor | Row 17 |
| P27 | A field initializer's throw reaches the `catch` around `new C()`, not the one around the class expression | R18, handler owners |
| P28 | `{ __proto__: proxy }` on a known literal: the prototype Proxy's `has`, `get` and `set` traps receive `Symbol.iterator` and `"probe"` used as keys of the literal | R7, R8a, row 36 |
| P29 | `Object.getOwnPropertySymbols` on `{ [key]: 0 }` and on an object given `later[sym] = 1` returns those project symbols | Row 37, escape closure |
| P30 | An empty-slot array whose `__proto__` is set to `[payload]`, or to an array with a getter at index 0, yields `payload` to an array pattern and to `for … of` | R6, row 8 |
| P31 | An async `return p`, where `p.constructor` is a project object with a `Symbol.species` getter, runs that getter with the project object as `this` | Row 3, resolution row |
| P32 | `t[k] = v` with `k = "__proto__"` sets `o`'s prototype, so `o.m` is `payload`; `t[k]` with `k = "__proto__"` yields the object assigned to `F.prototype` | R14, row 14 |
| P33 | With `emitDecoratorMetadata`, the emit includes `__metadata("design:paramtypes", [Dep])`, and external code constructs `Dep` with a value the project handed it, though `Dep` appears in the source only as a type | Row 17 |
| P34 | An object key whose `Symbol.toPrimitive` returns `"__proto__"` makes `object[key] = prototype` set the prototype; one returning `Symbol.iterator` installs an iterator that array destructuring uses | Possible keys (row 38), rows 8 and 14 |
| P35 | With `"jsx": "react"` and `"jsxFactory": "h"`, the emit is `h(Panel, { data: rows })`, and the project's `h` receives `rows` | Row 1, Part V JSX row |
| P36 | With `"jsx": "react-jsx"` and a `jsxImportSource` that `paths` maps to a project file, the emit imports `jsx as _jsx` from it and the project `jsx` receives `rows` | Row 1, Part V JSX row |
| P37 | After `delete object.__proto__` on `{ ["__proto__"]: 0 }`, `object.__proto__ = prototype` sets the prototype; after `delete child.x`, `child.x = v` calls the inherited setter | Part V guaranteed presence, R14, row 14 |
| P38 | ``first`__proto__` `` (a function returning `parts[0]`) used as a key sets the prototype | Row 38 |
| P39 | External code that defines `then` on an escaped `o` makes both `return o` in an async function and `await o` yield a held project value; external code that pushes into an escaped imported JSON array makes `for … of` yield it | Rows 2, 3, 8 and 25 |
| P40 | Under `jsx: react` with `reactNamespace: "R"`: a file with `@jsxImportSource projrt` emits `_jsx(Panel, …)` from `projrt/jsx-runtime`, and a key after a spread emits `_createElement(Panel, { ...props, key: "k" }, payload)` from `projrt`, whose project `createElement` receives the child as its third argument; a fragment is `R.createElement(R.Fragment, null, 1)`. Under `jsx: react-jsx`, a file with `@jsxRuntime classic` and `@jsx h` emits `h(Panel, { data: rows })` | Row 1, Part V JSX row |
| P41 | At target ES2015, with a module-level `const Object` whose `assign` returns a project object: the JSX spread emits `h(Panel, Object.assign({}, attrs))` and the props are that object; an object spread emits `Object.assign({}, source)` with the same result; an inline `__rest` calls the shadowed `Object.prototype.hasOwnProperty.call` | Row 39: boundary evidence of `source_semantics` |
| P42 | At ES2015, `{ ...source }` with an own `"__proto__"` data key emits `Object.assign({}, source)`, whose `[[Set]]` reaches the standard setter, so the copy inherits from that value; `observed = await p`, with an own `then` on an `async_result` and the standard `constructor`, emits `__awaiter(…, function* () { observed = yield p; })`, and the helper's explicit `p.then` call makes `observed` the replacement | Row 39: boundary evidence of `source_semantics` |
| P43 | Under `noEmitHelpers` at ES2015, object rest emits `__rest(source, ["secret"])` with no helper definition, and a module's own `function __rest` receives `source` and supplies the result | Row 39: boundary evidence of `source_semantics` |
| P44 | A script compiled at ES2015 emits `var __rest = (this && this.__rest) \|\| function …`; when another script in the realm defines `__rest` first, that function receives `source` and supplies the result | Row 39: boundary evidence of `source_semantics` |
| P45 | At ES2021 with `useDefineForClassFields`, a class with `#x`, `static #s`, `accessor y` and a field `z` emits `__classPrivateFieldGet`/`Set`/`In` over `new WeakMap()` state and `Object.defineProperty(this, "z", …)` | Row 39: boundary evidence of `source_semantics` (the ES2021 tests keep their native answers) |
| P46 | Under `module: commonjs` with `esModuleInterop`, `__importStar(require("./m"))` returns the exports object itself (`ns === require("./m")`), `ns.f(v)` and a re-exported `f(v)` reach `f`, and `import * as` of an `export =` module gives a fresh wrapper whose `default` is the exported function | Row 40: the conversion preserves values for ordinary in-universe modules; the `export =` wrapper is boundary evidence of `source_semantics` |
| P47 | At ES2015, an inline `__rest` for `const { ...copy } = source` calls the module's own `Object.prototype.hasOwnProperty.call` with `source` | Row 39: boundary evidence of `source_semantics` |

## 8. Alternatives considered

| Alternative | Assessment |
| --- | --- |
| Keep the global envelope and make it cheaper | Rejected by the charter decision: each corpus root would still list all 1,140,013 unknowns. |
| Keep C-V0l's scoped consumers with an indexed algorithm | Rejected. The relation itself pairs every boundary with every property access and with every other boundary's retained values, and by the lemma it adds nothing a located unknown does not already cover. |
| Accessors and prototype changes only (the first wording) | Rejected by the owner (answer `db5b16db`): P1 to P4 and P10 would leave `complete` answers that omit real origins, unless every iteration, `await` and property read became an entry, which makes nearly every answer partial. |
| Assume only external code leaves built-ins unchanged, and link project stores through received values to every read of the same key | Rejected by the owner: one `req.user = user` makes every `.user` read partial, and one `target[key] = value` every read. |
| Per-key hubs for stores through unknown receivers | Unnecessary under `unmodified_builtins` (R13). |
| Locate R8a at the escaped prototype's escape sites instead of the operation | Rejected: the receiver leaves at the operation, where a getter would run. Reporting there satisfies "located where the selected flow leaves". |
| `closed_project` for non-literal `import()` | Rejected: the module loader is language behavior invoked by project code, not outside code reading exports. The summary namespace is linear and honest. |
| A deferral unknown for `new.target` and `arguments` | Rejected: their inputs come from callers, so a local unknown alone leaves sinks of a constructed class, or of an argument, `complete` without a real destination. |
| One global thrown slot (the existing row) | Rejected: it makes every `catch` report every throw in the project, and every thrown value an escape. Per-function slots are linear and local. |
| Connect every escape site to every transitively escaped origin's hubs | Rejected after the first review: a container with *f* object fields escaping at *e* sites costs *e × f*. Chained hubs give the same reported sites by search at *O(e + f)*. |
| Feed every module namespace into every non-literal import result | Rejected after the first review: *M × I* origin inclusions. One summary namespace origin gives the same answers at *O(E + I)*. |
| Decide iteration and resolution by allocation kind (`array_literal` → elements, `async_result` → resolution) | Rejected after the first review: project-owned `Symbol.iterator`, `then` and `constructor` overrides change the protocol (P18–P20), and `unmodified_builtins` does not cover project objects. |
| Treat the standard `__proto__` getter as an opaque terminus read | Rejected after the first review: it returns project prototypes (P25), so removing R8 would leave `complete` answers that miss them. |
| Interim escapes for `__proto__` writes until V5 | Rejected: the precise setter and literal are as cheap as the interim and land in V4b, where the setter's global effect is removed. |
| Reuse a construct's native row when its lowering is "standard" (candidate 6) | Rejected after the sixth review: the helpers' semantics differ from native ones. `Object.assign` uses `[[Set]]` and reaches the `__proto__` setter, and `__awaiter` calls an own `then` that `await` bypasses (P42). Treating library globals as built-ins to justify the reuse would also have changed what `unmodified_builtins` means. History: candidate 7 replaced this rule by modeling lowered constructs as their emitted code, and charter item 3 (`source_semantics`) then superseded both (next row). |
| Model lowered constructs and CommonJS conversion as their emitted code (candidates 7 and 8) | Superseded by charter item 3 (`source_semantics`). It meant porting the compiler's lowering rules, helper list and helper sources, plus the globals each helper reads in the file's scope. It made answers depend on the target and module format, and still left gaps in CommonJS conversion (the eighth review's `Promise`, `__importStar` and JSON cases). The implemented value-flow already treats lowered private members as native, and the corpus project sets `noEmit`. |
| Collapse unknowns into one node per reason in the graph | Rejected: results must name each located site. Only propagation collapses them, as markers. |
| Summaries of built-in methods | Out of scope (deferred to C-V1, unchanged). |

## 9. Migration

### Owners

| Owner | Change |
| --- | --- |
| `value_flow/graph.rs` | Delete `effects`, `effect_membership`, `promote_effect`, `admit_effect`, `effect`, `enveloped`, `effects()`, `global_candidates`, `external_exposures`, `exposed`, the exposure recording in `transfer`, the envelope loop in `project_property`, and the `effects.is_empty()` guards in `include`, `exchange` and `boundary`. Add one located-deferral operation (operands → unknown → results, one unknown per site and reason). `escape_storage` becomes the chained-hub owner of section 6 (holder–held pairs, terminal outbound hubs). Add the summary namespace and its report-only edges. Prototype links accept `__proto__` stores. `boundary` stays canonical by location. Selection views stay outside every relation. |
| `value_flow/solve.rs` | Delete `boundary_consumers`, `boundary_properties`, `enveloped_calls`, `enveloped_conversions`, `global_escapes` and the envelope clause of `reference_required`. `external_entry` drops capture exposure, enters through the function's own hubs and fills `new.target`; `enter_external` gives constructions the row-24 domain instead of promotion; `cross` treats every unknown alike (escape storage, no new effect). `finish_references` adds nothing for nullish reads and external deletions; `finish_keys`, `unknown_store`, `initialize_value`, `finish_descriptors`, `heritage_boundary`, `private_access` and the `__proto__` arms use their bounded domains or the precise links. New: the `OrdinarySet` cutoff in `access` (today any `graph.defined` own definition) narrowed to guaranteed presence; R8a and key escape in `access` and `dynamic_access`; the iteration protocol lookup in `iterate`; PromiseResolve and thenable resolution with watched `constructor` and `then` lookups; per-function thrown routing, rejection routing and `using` handlers in `dispatch` and resolution; the all-arguments and `new.target` targets in dispatch and entry; the decorator domain; markers keyed by reason. |
| `value_flow/solve/watches.rs` | Two new change events: an owner becoming escaped replays only the lookups that visited it as a non-receiver candidate (R8a), and protocol lookups (`Symbol.iterator`, `Symbol.asyncIterator`, `then`, `constructor`) replay on a change to their name, so later definitions are not missed. |
| `value_flow/search.rs` | Delete the envelope join. Every relation is an edge, apart from the summary namespace's report-only edges. Add the marker guard (an `Internal` failure when a marked root reaches no located unknown of that reason). |
| `value_flow/facts.rs` | Replace every `graph.effect` call and the catch-all with its section 5 row; one unknown per script-global binding at its declaration; per-use unknowns for bindings with no examined definition, without the slot exchange; `catch` unknowns; handlers and their owners for throws, call sites and `using` scopes; `arguments`, `new.target` and `eval` environment facts (this-container, home object, visible bindings); JSX lowered to the factory call `jsxtransforms/jsx.go` emits (factory read, props origin, children); decorator class domains; literal `__proto__`; no target- or module-format-dependent lowering (`source_semantics`). |
| `value_flow.rs`, `cli/value_flow.rs` | `coverage.assumptions` becomes `["closed_project", "unmodified_builtins", "source_semantics"]`; the text header names all three (`closed project, unmodified built-ins, source semantics`). Agent surfaces and `docs/value-flow.md` change with the implementation, not here. |

### Expected changes to existing tests

Directions: **narrower** means unknowns the flow does not reach disappear, and
a result can turn `complete`; **moved** means the same uncertainty at a
different site; **assumption** means the case is now excluded; **deleted**
means the test proves a removed mechanism.

| File | Tests | Direction |
| --- | --- | --- |
| `tests/value_flow_scoped_boundaries.rs` | `shared_prototype_mutation_retains_the_original_boundary`, `shared_prototype_consumers_include_dynamic_keys_arrays_and_implicit_conversion`, `shared_array_iteration_and_membership_are_implicit_consumers` | assumption: `complete` with modeled origins |
| | `later_external_calls_can_enter_previously_escaped_callbacks`, `late_alias_key_receiver_and_callable_arrivals_replay_every_escape_site` | moved and narrower: each value's own escape site |
| | `external_reads_and_script_shared_bindings_keep_their_own_sites`, `truly_uncalled_exported_callback_containers_enter_captures`, `immutable_shared_and_captured_bindings_keep_their_value_identity` | moved: script-binding unknown at the declaration; captures through bodies only |
| | `deferred_forms_and_unresolved_capture_domains_retain_global_activation`, `a_late_global_effect_promotes_earlier_external_read_and_call_sites`, `indexed_admission_histories_preserve_ordered_answers_and_replay` | deleted, replaced by locality tests for the same forms |
| `tests/value_flow_unknown_stores.rs` | `prototype_writes_leave_reads_of_other_objects_and_arrays_partial_at_the_store`, `external_and_deferred_receivers_make_their_stores_effects_with_the_receiver_reason`, `a_mixed_receiver_keeps_its_modeled_transfer_and_the_unknown_store_effect` | assumption for other objects' reads; the stored value's sinks stay partial at the store |
| `tests/value_flow_basics.rs` | `deferred_forms_include_unused_effects_and_callback_writes_as_located_unknowns` | narrower: unrelated forms leave `value` complete; the external callback's literal write is a reported origin |
| | `a_json_module_in_the_universe_is_explicit_deferred_uncertainty` | narrower: local to the import |
| | `unexamined_global_reads_and_stores_expose_possible_accessor_effects` | moved: its fixture is a script, so `value` is a mutable script global and stays `partial`; the unknown moves from the use on line 3 to the declaration on line 2 |
| `tests/value_flow_delete.rs` | `receiver_dispositions_and_invalid_forms_are_located`, `optional_chains_calls_and_late_external_receivers_keep_effects`, `optional_guard_does_not_guard_a_nullish_continuation`, `optional_continuation_boundary_has_public_path_parity`, `later_optional_guard_preserves_required_intermediate_read_boundary`, `intermediate_read_boundaries_require_callable_or_initialization_entry`, `called_empty_receiver_and_initializers_keep_their_entry_ownership` | narrower: nullish and external-delete unknowns disappear; invalid forms stay local |
| `tests/value_flow_spread_arguments.rs`, `tests/value_flow_tagged_templates.rs` | `unmodeled_iteration_is_a_located_effect_whatever_the_callee_consumes`, `other_iteration_and_spread_forms_stay_located_deferred_effects`, `untagged_templates_external_tags_deferred_substitutions_and_escapes_stay_located`, `a_tagged_template_in_an_optional_chain_stays_deferred_as_typescript_rejects_it` | narrower: local deferrals; precise at V4e |
| `tests/value_flow_heap.rs` | `deferred_keys_and_unrepresentable_names_stay_explicit_at_their_sites`, `deferred_function_families_keep_effects_when_functions_travel_through_fields`, `primitive_reads_preserve_their_unsupported_write_effects` | narrower: local |
| `tests/value_flow_accessor_selection.rs`, `tests/value_flow_class_initializers.rs` | The setter-only root test (the "global effect envelope" comment); `an_empty_instance_field_projection_keeps_the_existing_effect_envelope` | narrower: an empty root is `complete` unless a reached unknown exists |
| `tests/value_flow_construction.rs`, `tests/value_flow_inheritance.rs` | External-base and external-constructor cases | narrower: the row-24 domain at the same sites |
| `tests/value_flow_private.rs`, `tests/value_flow_auto_accessors.rs`, `tests/value_flow_computed_members.rs`, `tests/value_flow_dynamic_keys.rs`, `tests/value_flow_primitives.rs`, `tests/value_flow_regexp.rs`, `tests/value_flow_receivers.rs`, `tests/value_flow_object_super.rs`, `tests/value_flow_function_objects.rs`, `tests/value_flow_classes.rs`, `tests/value_flow_arrays.rs`, `tests/value_flow_rest_parameters.rs`, `tests/value_flow_conversions.rs`, `tests/value_flow_updates.rs`, `tests/value_flow_instanceof.rs`, `tests/value_flow_computed_selection.rs`, `tests/value_flow_selection.rs`, `tests/value_flow_accessors.rs` | Assertions of deferred or boundary unknowns | narrower where the asserted unknown is not on the flow; reached unknowns keep their site |
| `tests/value_flow_cli.rs`, `tests/value_flow_basics.rs`, `tests/value_flow_selection.rs`, `tests/value_flow_computed_selection.rs` | `assumptions == ["closed_project"]` and the text header | three assumptions: `closed_project`, `unmodified_builtins`, `source_semantics` |
| `tests/value_flow_heap.rs`, `tests/value_flow_unknown_stores.rs` | `proto_writes_are_external_setter_escapes_and_proto_literals_stay_deferred`; the `__proto__` routes of `prototype_writes_leave_reads_of_other_objects_and_arrays_partial_at_the_store` | heap test, precise (V4b): `o.__proto__ = p`, `{__proto__: p}` and `{"__proto__": p}` store prototype links, so `--sinks` of `p` and the reads of `item` become `complete`. unknown-stores routes: `a.__proto__` on an array or plain literal reads a built-in prototype, which the getter yields as an external value (V4a), so the store stays an escape of the stored value at the store, and `b`'s read is excluded by `unmodified_builtins` (assumption) |
| `tests/value_flow_accessors.rs`, `tests/value_flow_inheritance.rs`, `tests/value_flow_auto_accessors.rs` | Store cases whose own definition is possible but not guaranteed (an instance field, a prior store, a deleted member) beside an inherited setter | wider, but sound: the inherited setter now also receives the stored value. Guaranteed literal and class-method definitions keep the cutoff |
| New: `tests/value_flow_located_boundaries.rs` (V4a), `tests/value_flow_located_deferrals.rs` (V4b), `tests/value_flow_async_modules.rs` (V4c, V4d), `tests/value_flow_patterns.rs` (V4e), `tests/value_flow_exceptions.rs` (V4f), `tests/value_flow_unknowns.rs` (V5) | — | V4c, V4e and V4f change only the interim expectations that V4b put in `tests/value_flow_located_deferrals.rs` for their families, from deferral unknowns to their precise answers |
| `src/project/semantic/value_flow/graph.rs`, `solve.rs` unit tests | `effect_admission_backfills_once_and_retains_first_admission_order`, `runtime_fields_and_elements_join_the_envelope_but_selection_views_do_not`, `a_store_has_one_effect_per_receiver_reason_however_many_receivers_arrive` | deleted; the three watch scaling tests stay |
| `tools/value-flow-oracle.test.mjs` and fixtures `scoped-boundary-stop`, `scoped-implicit-entry`, `partial` | Their runtime installs a getter on `Object.prototype`, a replaced iterator and a Proxy prototype on `Array.prototype` | The first two become assumption controls: the observation is credited to the stated assumption, and the static answer is `complete`. The retained-callback slot moves to `retain(…)`. Fixture edits happen with V4a, not here |
| `tools/value-flow-scoped-boundaries.test.mjs` | Script strict and non-strict replacement | unchanged premise; the expected site becomes the declaration |
| `tests/value_flow_mixed_dispatch.rs`, `tests/value_flow_symbols.rs`, `tests/value_flow_provenance.rs`, `tests/value_flow_array_length.rs`, and the tests of the files above that this table does not name | — | expected unchanged; a change there is a regression to explain |

Every changed expectation keeps the rule of the plan: it comes from this
contract, is checked by the dynamic oracle where a fixture exists, and is
never copied from this tool's output.

## 10. First review dispositions

The first review of candidate 1 (2026-11-10) raised 14 blocking findings.
Each is accepted. The table names the counterexample's probe and where the
fix now stands.

| Finding | Probe | Fix |
| --- | --- | --- |
| Symbol and string keys reach `in` and `delete` traps | P17 | Part V escape rules: a key passed to an operation whose receiver may hold an unknown escapes there (get, set, definition, `in`, `delete`); R7, R11, family rows 12 and 36 |
| Array iteration ignored project-owned `Symbol.iterator` and `Symbol.asyncIterator` | P18 | Part V iteration rows: a watched protocol lookup gives the standard elements only when no in-universe candidate or unknown exists, otherwise a deferral with the iterable escaping; R6, rows 6 and 8; spread arguments adopt it in V4a |
| Resolution shortcuts bypassed own `then`; thenable modules | P19, P20 | Part V resolution row: PromiseResolve (`await`; constructor-sensitive, own `then` not consulted) is distinct from thenable resolution (async `return`, `import()`), with watched lookups and late arrivals; rows 2, 3, 11 and 18 |
| Direct `eval` omitted implicit function state (`this` through a method call) | P21 | Part V eval domain: the full `PerformEval` environment, meaning visible bindings, the this-container's `this`, all-arguments and `new.target`, and the home object, with arrows using their this-container; R9, row 19 |
| External construction left `new.target` empty; arrow forwarding | P22 | Part V `new.target` row and escape rules: escape and uncalled-export entry store the function and the entry unknown; arrows read the this-container's slot; unknown table rows; row 21 |
| Linear edges did not establish linear solver work (summary of imports, transitive escape) | — | Section 6: chained hubs counted per (holder, held) pair, a summary namespace origin, explicit totals, shapes L9–L11; Part V growth paragraph |
| `__proto__` contract and migration disagreed | P15, P25 | Part V property-write and object-literal rows give the final setter and literal behavior, both in V4b; the getter is in V4a; rows 14, 15 and 35; plan V4a, V4b, V4e and V5 aligned |
| Rejections not routed through async `return`, or unawaited ones to the host | P23 | Part V `throw` row: rejection routing at every resolution, and every async function's thrown slot escaping at the function; R18, rows 3 and 7 |
| `using` disposal wraps thrown values in `SuppressedError` | P24 | Part V `throw` row: `using` scopes are handlers whose values also escape at the first declaration; unknown table row; rows 7 and 23 |
| The standard `__proto__` getter returns a project prototype | P25 | Part V terminus rule: the getter is a read of prototype links; R8, row 35, in V4a with R8's removal |
| The decorator row was not bounded by its operands | P26 | Part V decorator domain covering the class, its prototype, its instances and decorated initial values; row 17 |
| The direct `eval` domain omitted `this`, arguments and `new.target` | P21 | As the fourth finding above |
| `new.target` not filled on external entry (unknown-table entry missing) | P22 | As the fifth finding above; unknown table rows for escaped functions and uncalled exports include `new.target` |
| The edge bound did not follow from the escape relations (chain of *n* objects at *e* sites) | — | Section 6 chained hubs; shape L10, and R8a's per-receiver pairing |
| V4f named no test file | — | Plan V4b names `tests/value_flow_located_deferrals.rs`; V4c, V4e and V4f change only its interim cases |

The review's optional advice was also taken. Unknown and external values on
a lookup chain are named in R8a. Handler owners for class code are in the
`throw` row (P27). The direction of
`unexamined_global_reads_and_stores_expose_possible_accessor_effects` is now
"moved". The search marker guard is in Part V and section 6.

No fix needed an assumption beyond `unmodified_builtins` and `closed_project`.

## 11. Second review dispositions

The second review of candidate 2 raised ten blocking findings, several of
them overlapping. Each is accepted.

| Finding | Probe | Fix |
| --- | --- | --- |
| Key escapes missed Proxy traps reached through prototypes; a key escapes only when the receiver may be unknown | P28 | Part V key rule: a key escapes at a get, set or `in` whose lookup visits an unknown or escaped origin (receiver or prototype, late arrivals included), and at a `delete` or definition on a possibly unknown receiver; R7 and R8a rewritten, and R7's claim that no trap exists otherwise is now argued from the candidates; row 36 |
| Escape closure omitted property-key identities | P29 | Part V escape rules: each origin's keys slot holds computed and dynamic key values under which properties are defined or stored on it, later definitions included, and escapes with it; row 37 |
| The standard array iterator needs ordinary element lookup, and holes read through the chain | P30 | Part V iteration row: the standard yields are one numeric known-key read on the operand through the ordinary lookup row (inherited elements, numeric fields, getters, unknown candidates); R6, row 8 |
| The standard `then` can run a project `Symbol.species` getter | P31 | Part V resolution row: an `async_result` is standard only when both `then` and `constructor` can yield only built-ins; otherwise a deferral, with late arrivals watched; row 3 |
| Cost: summary-namespace reads and eval bindings were products | — | Section 6: the namespace's read term *A* stated as the answers' size, with L9 restated; eval through per-scope directed environment hubs at *O(B + scopes + eval sites)*, with shape L12; Part V growth paragraph |
| The marker guard conflicted with call/return matching | — | Part V and section 6: the guard checks unpaired reachability under the same filters and runs only when the reported answer lacks the reason |
| Dynamic keys that may be `__proto__` | P32 | Part V read and write rows: a dynamic key that may be `__proto__` takes the standard getter or setter branch; R14, row 14; red cases in V4a and V4b |
| `emitDecoratorMetadata` hands classes named only in types to external code | P33 | Part V decorator domain: metadata-serialized values escape at the decorator, with `tstransforms/metadata.go` and `tstransforms/typeserializer.go` as owners; row 17 |

The optional advice was also taken:

- The guard is defined over unpaired reachability, so V6 needs no change.
- Unknown-key fields count in protocol lookups only when a dynamic store's
  key may be a symbol or an unknown.
- The plan now says rows 1–37.
- The interim `__proto__` wording is removed from V4b.
- Part V's remaining exclusions no longer list `__proto__` literals or
  `new.target`.

No fix needed an assumption beyond `unmodified_builtins` and
`closed_project`.

## 12. Third review dispositions

The third review of candidate 3 raised three blocking findings. Each is
accepted.

| Finding | Probe | Fix |
| --- | --- | --- |
| Special-key checks omitted object-key coercion results | P34 | Part V **possible keys**: one operation, `ToPropertyKey` over every value a key slot may hold. Objects contribute their conversion hooks' primitive returns as they arrive; `computed` origins are classed by producing operator; unknowns give any key. It now decides the `__proto__` branch, the protocol lookups' unknown-key counting, the keys slot and key escape; row 38, rows 8 and 14 |
| The summary namespace made L9 quadratic with distinct names | — | Part V and row 18: known exports feed only their named fields, and the summary's unknown-key field stays empty (namespaces reject writes). Dynamic reads union the fields; section 6 and L9 reconciled |
| The JSX row assumed the runtime is external | P35, P36 | Part V JSX transfer row: elements lower to the call `jsxtransforms/jsx.go` emits for each `jsx` option and pragma, and an in-universe factory is entered. Only `preserve` and `react-native` stay external constructs; row 1, shape L13, V4b red cases for each option state |

The optional advice was also taken:

- `computed` origins are classified by producing operator, with the
  index-filled-array red case.
- An origin arriving at an eval scope's read hub is a held origin of that
  scope's hubs.
- V4a is split into a representation-only V4a1 and the relation changes in
  V4a2.

No fix needed an assumption beyond `unmodified_builtins` and
`closed_project`.

## 13. Fourth review dispositions

The fourth review of candidate 4 raised five blocking findings. Each is
accepted.

| Finding | Probe | Fix |
| --- | --- | --- |
| A deleted own property could suppress the standard `__proto__` setter | P37 | Part V **possible and guaranteed presence**: `OrdinarySet` stops at an own definition, skipping inherited and `__proto__` setters, only when it is guaranteed present. That means an object-literal member or class method/accessor on its own allocation, never possibly deleted, never escaped. Otherwise every branch is kept. This also corrects the same cutoff for ordinary inherited setters; R14, row 14 |
| The JSX row contradicted the fallback and fragment rules | P40 | Part V JSX row: the emitted call shape is authoritative and ported from `jsx.go`. The `shouldUseCreateElement` fallback uses `createElement` from the base with classic placement; the default fragment is `reactNamespace.Fragment` through `createJsxFragmentFactoryExpression`; the props paths are named |
| Possible-key classification was not total | P38 | Part V possible keys: tagged-template pieces and JSX intrinsic tags give their exact value, and any producer without a narrower class gives any string; row 38 |
| The runtime choice is per file, not per option | P40 | Part V JSX row: `CompilerOptions.GetJSXTransformEnabled` gates the transform (unset `jsx` behaves like `preserve`), and `ast.GetJSXImplicitImportBase` picks classic or automatic per file, pragmas included; row 1; V4b red cases for both pragma states |
| Unknown-key counting ignored escape | P39 | Part V iteration and resolution rows: an escaped origin's unknown-key field always counts. A `json_module` origin gains its unknown-key field as storage, so an escaped JSON value mutated externally yields that unknown; rows 2, 3, 8 and 25; V4c and V4e red cases |

The optional advice was also taken:

- Producers without a narrower class give any string.
- The JSX props paths (flattened inline spreads, and the assign helper
  below ES2018) are named.
- V4a1 now requires the same outcomes, origins, destinations and unknown
  sites, with witness-path changes allowed where each is explained, instead
  of byte identity.

No fix needed an assumption beyond `unmodified_builtins` and
`closed_project`.

## 14. Fifth review dispositions

The fifth review of candidate 5 raised one blocking finding. It is accepted.

| Finding | Probe | Fix |
| --- | --- | --- |
| Lowered spread helpers can call project code and replace the result | P41 | Part V **lowered constructs and emit helpers**. A row describes a lowered construct only when its lowering is standard: the emitted globals are the library's, and the helper is inline. Otherwise the construct is its emitted call: a project callee is dispatched and its return is the value, a helper using a shadowed global is a deferral, and a `tslib` import is an ordinary import. The JSX props and object-spread rows no longer claim a fresh result. Row 39; V4b red cases, and V4c–V4f for their families' lowerings |

The optional advice was also taken:

- The iterator check counts an unknown-key field on escape, and otherwise
  by possible keys; an unknown stored value no longer counts.
- The thenable-resolution sentence repeats the escape clause that the P39
  red case tests.
- The plan lets each facts-side family of V4b land as its own reviewed
  candidate.

No fix needed an assumption beyond `unmodified_builtins` and
`closed_project`.

## 15. Sixth review dispositions

The sixth review of candidate 6 raised four blocking findings. Each is
accepted. Together they retire candidate 6's "standard lowering" rule:
section 14 records it, and it is superseded here.

| Finding | Probe | Fix |
| --- | --- | --- |
| A standard `Object.assign` lowering is not native spread: `[[Set]]` reaches the `__proto__` setter | P42 | Part V lowering rule: a lowered construct is always modeled as its emitted code, never by the native row. `Object.assign` is a library-global method, so the spread is an external call (operands escape, value unknown) unless a project binding is dispatched. The native object-spread row now says it defines own data properties; rows 6 and 39 |
| A standard `__awaiter` is not native `await`: it calls an own `then` | P42 | Same rule: a lowered async function returns an `__awaiter` call, its body is the emitted generator, entered as an escaped function, and each lowered `await` is a `yield` deferral; row 39; V4c red case |
| The rule missed `noEmitHelpers` and scripts | P43, P44 | Row 39 and Part V name `Printer.emitHelpers` and `createExternalHelpersImportDeclarationIfNeeded`. Under `noEmitHelpers` the free name is read lexically (project binding dispatched, otherwise external); in a script the inline helper is a script-global binding, so other scripts' definitions and the binding's unknown are callees; `importHelpers` leaves scripts inline; V4b red cases for both |
| The built-in definition contradicted the lowering rule | — | The lowering rule no longer relies on library globals. Part V's "Examined universe" and section 4 now list library globals such as `Object`, `Reflect`, `Promise` and `TypeError` as external values: their calls, emitted ones included, are external calls. So "the analysis relies on none of their properties" holds, and the assumption keeps one meaning |

No fix needed an assumption beyond `unmodified_builtins` and
`closed_project`.

## 16. Seventh review dispositions

The seventh review of candidate 7 raised four blocking findings (two of
them the same gap). Each is accepted.

| Finding | Probe | Fix |
| --- | --- | --- |
| Inline helpers reach the file's bindings of the globals their text names; candidate 7 dropped candidate 6's shadowing clause (two findings) | P47 | Part V lowering rule: an inline helper's captured domain is the free identifiers of its text in `printer/helpers.go`, resolved at the file's top level. Each project binding among them escapes at every construct calling the helper, late arrivals included. R9 now names inline helpers beside direct `eval`; row 39; the V4b red case is restored |
| The migration omitted existing ES2021 expectations | P45 | Section 9 names the ES2021 variants in `tests/value_flow_private.rs`, `tests/value_flow_auto_accessors.rs` and `tests/value_flow_class_initializers.rs` and their change in V4b: wider, with located helper unknowns and the instance escaping at `Object.defineProperty`, while the ES2022+ variants keep their answers. The plan's native-target claim is corrected |
| Module format was unstated and contradicted the import/export row | P46 | Part V: module format is not a lowering, so the import/export row applies to every format. The bounded exceptions are the `export =` wrapper deferral under `esModuleInterop`, external modules, and a top-level `Object` in CommonJS output. Row 40; V4d red cases for ES-module and CommonJS output |

The optional advice was also taken. The intrinsic %Promise% stays
built-in, and calls of `Promise`'s methods are stated to be external.

No fix needed an assumption beyond `unmodified_builtins` and
`closed_project`.

## 17. Eighth review dispositions and `source_semantics`

The eighth review of candidate 8 raised two blocking findings. Both are
accepted. The first applies charter item 3, decided on 2026-11-10 after
candidate 8 was written, and retires the rules that sections 15 and 16
added.

| Finding | Fix |
| --- | --- |
| Incorporate the active `source_semantics` decision | Part V "Examined universe" defines `source_semantics` with the charter's wording. It appears in JSON (`coverage.assumptions` gains `"source_semantics"`) and in the text header (`source semantics`). Part V says what is and is not modeled: ECMAScript semantics for ECMAScript syntax, and TypeScript's semantics for TypeScript-only syntax under the options, but no emitted helpers, lowered forms or module-format interop. The lowering rule, the helper captured domains and the CommonJS exceptions are removed; the object-spread and JSX props rows hold at every target; R9 names only direct `eval`; rows 39 and 40 record the boundary. The ES2021 private, auto-accessor and define-field tests keep their expectations, and the plan drops the lowering obligations. P41–P47 are preserved as boundary evidence |
| Row 40's CommonJS exceptions were incomplete | Under `source_semantics` CommonJS conversion is not modeled, so the reviewer's three states are outside coverage, recorded as boundary evidence (not separately probed here). They are: `import()` lowered to `Promise.resolve().then(…)` with a shadowed or imported `Promise`; a project `__importStar` under `noEmitHelpers`, or `tslib` mapped into the project; and a JSON module wrapped by `__importStar`. For the JSON case Part V now states the source semantics: a JSON module's namespace and default imports are its `json_module` value, whose reads yield itself, so `data.items` is not `complete` with no origin. V4d's red cases cover the JSON namespace import and the same answers under both module formats |

No fix needed an assumption beyond `closed_project`, `unmodified_builtins`
and `source_semantics`.

## 18. Ninth review dispositions

The ninth review of candidate 9 raised two blocking findings about leftover
two-assumption and lowering statements. Both are accepted.

| Finding | Fix |
| --- | --- |
| The migration instructions still named two assumptions | Section 9's owner row for `value_flow.rs` and `cli/value_flow.rs` now requires `["closed_project", "unmodified_builtins", "source_semantics"]`, and a text header naming all three. V5's export case in the plan expects all three assumptions |
| Three statements contradicted `source_semantics` | Part V's built-in bullet no longer calls a lowering's `Object.assign` an external call; only calls written in the source are. Section 9's owner row is corrected (above). Section 8's candidate-6 row is marked as history that candidate 7 and then charter item 3 superseded |

The optional advice was also taken:

- P4 is no longer labelled boundary evidence of `source_semantics`; it is
  one of the probes behind `unmodified_builtins`' wording.
- Part V says that `useDefineForClassFields` is decided by its effective
  value, including its target-dependent default.
- Section 1 names both added assumptions.

No fix needed an assumption beyond `closed_project`, `unmodified_builtins`
and `source_semantics`.
