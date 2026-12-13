# Runtime value sources and sinks (V1–V3r)

`--value-flow` traces possible runtime identities through lexical bindings,
initializers, reassignment, live import/export bindings, ordinary function
arguments (spread arguments from modeled arrays and tagged templates included),
receivers, lexical arrow `this` and returns, class inheritance and super, ordinary construction and instance
prototype lookup, ordinary object-literal methods,
the data fields of object literals, functions and their own prototypes, and the elements
of array literals and rest-parameter arrays. It uses captured
syntax and binding identities; it does not infer call targets, receivers or
fields from types, and it does not execute project input.

```sh
tsparse --value-flow --project tsconfig.json --name value --sources
tsparse --value-flow --project tsconfig.json --name host.value --sinks
tsparse --value-flow --project tsconfig.json --at src/app.ts:8:19 --sources
tsparse --value-flow --project tsconfig.json --at 8:19 src/app.ts --sinks
tsparse --value-flow --project tsconfig.json --at src/app.ts:7:20 --sources
tsparse --value-flow --project tsconfig.json --name identity --returns --sources --json
```

Exactly one direction is required. `--sources` reports producing sites;
`--sinks` reports destination bindings, returns, invocation and construction sites. Ordinary
function selection without `--returns` addresses the function object.
`--returns` addresses the return values of the selected function declaration
itself; an overload signature addresses its implementation. Function
expressions and arrows are not selectable declarations. To see what one
returns, select a call's value with `--at` on the call's closing parenthesis,
or select the binding that call initializes. Other `--returns` selections are
refused (`UnsupportedTarget`, exit 1), including variables and parameters that
may hold functions, and setters. Ordinary object-literal methods select their
own field without `--returns`, and their own return slot with it. Ordinary
object getters support `--returns`; accessor declaration names select the
owning property’s readable value.
A decorated class is modeled with its body, so its constructor and members
select as an undecorated class's do (V4b-4). Async
functions and generators have their own return slot; an async call's value is
the function's `async_result`, whose resolution slot is that return slot
(V4c, below), and a generator call's value is a deferral at the call (V4b-2). Base-class and constructor `--returns` select
existing new-expression results; class methods/accessors use the same declaration
rules as object methods/accessors.
`--returns` on another operation is a usage error (exit 2). Type-only targets
are refused with “types have no runtime value; select a runtime declaration or
use”.

Names use the existing declaration catalog: dotted names are containment
selectors, not property expressions. Ordinary parameters use `--at`; they are
not catalog name entries. A positional file narrows name candidates. Positions
are one-based lines and UTF-16 columns. Ambiguous or missing selections expose
candidates as other semantic queries do. JSON names every file, including the
`selection` echo, relative to the configuration's directory with `/`
separators, as `--references` does; only `project` is absolute.

An answer is a may relationship over all executions. A producing site has one
identity regardless of how often it runs. Assignment, parentheses, erased type
assertions, non-null assertions and `satisfies` preserve identity. Logical and
conditional alternatives accumulate. Computation produces a new origin:
`a === b` does not transfer either operand into its result. Selected converting operators invoke the shared V3w hooks, retaining built-in
and external uncertainty; compound and update write-back uses these shared hooks.

## Thrown values and rejections

Thrown values reach `catch` bindings across calls and through `await`. A catch binding always includes an `external_code` unknown because the runtime and external code can throw. Thrown values can leave examined code at an escaped function, an uncalled export, the file top level or an async function with a possibly unhandled rejection. For these exits, `--sinks` reports one reachable `external_code` site. When an object or callable leaves this way, its storage or callable entry has an `external_code` unknown at its origin.

A catch protects its try block. A throw from the catch or finally clause goes outward. In an async function, returning a promise forwards its rejection to the caller. Use `await` inside the try block to catch that rejection there. Attaching an observer with `p.catch(…)` leaves the original project promise’s rejection available to a later `await p` or async `return p`. The calls `p.catch(…)`, `p.then(a, b)`, `Promise.all(…)` and `Promise.reject(…)` remain external. For example, a catch around `await Promise.all(xs.map(async …))` can report an unknown and omit the value thrown by a callback.

A generator body can throw when iteration advances. Its thrown values reach the located iteration deferral at the generator call. Generator parameter defaults run during the call itself. The analysis currently sends their thrown values to the same iteration deferral, so a catch around `g()` can omit an exception from a default initializer. Async generator failures can also reach the host at the generator function. Disposal, `for await` and generator protocol methods retain their existing boundaries.

Constructor calls share receiver and return slots across construction sites. If `a()` and `b()` each throw a different `new D()` for the same project error class, a catch around `a()` alone can list both allocations. The path shows which throw reaches the handler. The allocation list reflects what can flow through the shared constructor.

## Plain-object fields (V3b)

Each object literal is one allocation origin, and each of its fields is one
slot: that allocation and one exact key. Every alias of the object shares the
field, and two literals never do, even under the same key. A literal executed
many times is still one origin with one field per key. Fields are written by
literal members (`{item: value}`), shorthand members (`{value}`), and `=`,
`||=`, `&&=` and `??=` on a property access; they are read by `o.key`,
`o?.key` and `o["key"]`. Fields are flow-insensitive: a read reports every value
stored under its key anywhere, through any receiver that may hold the object,
including stores written later in the file, through parameters, through
nested objects and through self-references. A logical assignment's value is
the old field value or the new one; `=` yields the new one. A function stored
in a field and called through it (`handlers.run(x)`) is an ordinary call.

Keys are the exact runtime keys of the source names, spelled by the shared
name owners: an identifier or its escaped spelling, a quoted name with its
escapes decoded, a numeric name as JavaScript prints it (`1.50` and `0x10`
are `"1.5"` and `"16"`), a literal computed name (`["k"]`, `[-1]`; `[-0]` is
`"0"`), and a literal element key (`o["k"]`, `o[16]`). Case is exact. A key
an expression computes (`o[k]`, `{[k]: v}`, `o[-1]`) is deferred, and a
name with no exact spelling is an `unrepresentable_identity` unknown at the
name.

A plain object's lookup ends at `Object.prototype`. A read of one of its keys
(`constructor`, `hasOwnProperty`, `isPrototypeOf`, `propertyIsEnumerable`,
`toLocaleString`, `toString`, `valueOf`, `__proto__`, `__defineGetter__`,
`__defineSetter__`, `__lookupGetter__`, `__lookupSetter__`; ECMA-262 2026
§20.1.3) is an `external_code` unknown at the read, also when the object has
an own field of that name, which may not be written yet when the read runs.
Any other key that no store writes is implicitly `undefined` and adds
nothing: a complete answer stays complete. A `__proto__` write runs the
standard setter, which stores the receiver's prototype links (object values
only; nothing escapes), and the noncomputed object-literal form
`{ __proto__: p }` gives the literal those links (V4b); computed,
method/accessor and shorthand `__proto__` definitions are ordinary properties.

In `--sinks` results a field is `{"kind": "field", "key": "item", "owner":
{"kind": "object_literal", "location": …}, "location": …}`: its location is
the owning allocation's, and the key tells fields of one allocation apart.
Field steps carry the key: `{"step": "field_store", "key": "item", …}` at the
literal member or assignment, `{"step": "field_load", "key": "item", …}` at
the read. Other results and steps have neither member. Text prints
`destination main.ts:5:13 field "item" of object_literal main.ts:5:13` and
`via field_load "item" at main.ts:7:14`, with each key as a JSON string.
Results at one location are ordered by kind, then key.

Select a field's values through a binding or expression: a binding that a
read initializes, `--at` on a property read's name (the value the read
yields), or `--at` on the name or `]` of a `=` target (the value that write
assigns, whose sinks are the field and its reads). A logical assignment's
target is a read of the old value.

Select the field itself through its member declaration (V3c): `--at` on a
direct member name (`item`, `\u0061`, `"key"`, `1.50` or `0x10` in
`{item: value}` and its variants) or on a shorthand (`value` in `{value}`), or
`--name` where the declaration catalog lists the member (`box.item`; it lists
no shorthand, so `--name one.x` for `{x}` is not found). The root
is that literal's own field, `{"kind": "field", "key": …, "owner": …}`:
`--sources` reports every value stored under its key through any alias of the
object, not only the member's initializer, and `--sinks` its reads. A
shorthand selects its field, not the binding its token also reads: its sinks
exclude other uses of that binding, and a lexical use of the binding still
selects the binding. Duplicate keys of one literal (`{k: a, "k": b}`) share
one field and one catalog candidate; same-key members of different literals
are distinct fields and distinct candidates, so `--name item` is ambiguous
between them and a positional file narrows them. A member named like an
`Object.prototype` key (`{toString: v}`) is still an own field: selecting it
adds no built-in unknown, while a read of it does. Text names the root as its
results do: `value-flow sources of field "item" of object_literal
main.ts:5:13 (main.ts:5:13): complete — …`.

A computed name is selected at its brackets (V3d): `--at` on its `[` or `]`
selects the member as a direct name would, so `[` or `]` of `["item"]` in
`{["item"]: v}` answers that literal's field `"item"`, the same field as a
direct `item` or `"item"` of that literal, under the literal computed keys
above (a template without substitutions too; `[+2]` is `"2"`, `[1e21]` is
`"1e+21"`). A position inside the brackets keeps its expression question:
`"item"` there is a literal expression and `k` in `[k]` its binding. Trivia
inside the brackets, the `{` before and the `:` after select nothing. The
catalog lists no computed name, even a literal one, so only `--at` reaches
it, and `--type` asks nothing at a bracket. Ordinary object methods use these
same field anchors and support `--returns` (V3j). Admitted object accessors select
the property's readable value at these anchors (V3l). Base-class callable members
use these rules too (V3o); class fields and parameter properties are included in V3p below. Computed public declarations also use runtime entity keys and dynamic storage (V3t below). Noncomputed object-literal prototype initializers set the literal's prototype links (V4b); destructuring and unsupported class forms retain explicit uncertainty.
Type members are refused as type-only, and `--returns` on a data member is
refused even when it holds a function.

## Array elements (V3e)

Each array literal is one `array_literal` allocation origin with one
`elements` slot. Its elements initialize the slot; a hole adds nothing (it
is implicit `undefined`), and `[]` still allocates. A destructuring target
such as `[a] = xs` allocates nothing. On an array, every numeric key, one
that round-trips through Number (TypeScript `isNumericLiteralName`: `0`,
`"0"`, `1.5`, `"-1"`), addresses that slot. Indices merge: `arr[0]` reports
every value stored at any index of that allocation, by the literal or by
`=`, `||=`, `&&=` or `??=`, through any alias, flow-insensitively; two
literals never share elements. This is a may abstraction, not array-index
classification: `1.5` and `"-1"` are not array indices, yet they share the
slot. Other keys, including numeric-looking strings that do not round-trip
(`"01"`, `"1.0"`, `"-0"`, `""`), are the array's named fields, which never
meet its elements. A receiver that may hold an object and an array applies
each one's rule: `x[0]` on the object is its field `"0"`.

An array's lookup ends at `Array.prototype`, then `Object.prototype`. A read
of one of their keys (`at`, `map`, `push`, `toString`, `constructor`, …;
ECMA-262 2026 §23.1.3.1–39 and §20.1.3) is an `external_code` unknown at the
read, also beside an own field of that name; calling it is an external
call, whose effects are unknown, except for the summarized array methods
below (V4h-1, V4h-3). Other absent named keys add no origin.

**Summarized array methods (V4h-1, V4h-3).** A call of `push`, `map`,
`filter`, `find`, `forEach`, `some`, `every`, `flatMap`, `slice`, `flat()`,
`includes`, `indexOf`, `join`, and since V4h-3 `sort`, `reverse`, `at`,
`shift`, `pop`, `findLast`, `findIndex`, `findLastIndex`, `unshift`,
`splice`, `reduce` or `entries` on an array the project created (an
`array_literal`, a `rest` array, an `entry_pair`, or an
`array_method_result` one of these calls returned) carries values as the method's ECMA-262 definition does,
under `unmodified_builtins`, instead of entering external code:

- `xs.push(a, ...ys)` adds `a` and every element of `ys` to `xs`'s
  elements (`elements_store` at the call); its value is a `computed`
  number. A later `xs[0]` or `for (const x of xs)` reads them.
- `map`, `filter`, `find`, `forEach`, `some`, `every` and `flatMap` call
  their callback as an ordinary call at the method call: its parameters
  receive an element, a `computed` index and the array, its `this` the
  `thisArg` argument. An arrow, a function reference and a method reference
  are entered alike; an `async` callback returns its promise.
- `map` returns a new `array_method_result` array, one per call site, of
  what the callback returns, `flatMap` the same flattened one level,
  `filter` and `slice` a new array of the elements, and `flat()` one of the
  elements flattened one level (`flat(depth)` is not summarized). `find`
  returns an element; `some`, `every`, `includes` and `indexOf` a
  `computed` boolean or number, `join` a `computed` string, and `forEach`
  nothing. A chain (`xs.filter(f).map(g)`) follows each new array.
- Nothing escapes at these calls: `includes`, `indexOf` and `join` carry
  no project value and their arguments stay in the project.
- `sort(compare)` calls `compare` with two elements; `sort` and `reverse`
  return the array itself. `at`, `shift`, `pop` and `findLast` return an
  element; `findIndex` and `findLastIndex` call their callback and return a
  `computed` number. `unshift` stores its arguments like `push`;
  `splice(start, count, ...items)` stores its items and returns a new
  `array_method_result` of the elements. Removal is not modeled: a
  `shift`ed, `pop`ped or spliced-out element stays among the array's
  elements.
- `reduce(callback, initial)`: one accumulator per call holds `initial`
  (without it, an element) and every value the callback returns; the
  callback receives the accumulator, an element, a `computed` index and the
  array, and the call returns the accumulator.
- `entries()` returns an `array_iterator` that yields one `entry_pair`
  holding a `computed` index and the elements (positions mix, as in a Map's
  pairs).
- `Array.from(items, mapFn?, thisArg?)`, with the library's `Array`: for
  each value of `items` that is a project array, `Map`, `Set` or iterator
  (`map_iterator`, `array_iterator`), the value is a new
  `array_method_result` of what iterating it yields, or with `mapFn` of what
  `mapFn` returns, called with each yielded value, a `computed` index and
  `thisArg` as `this`. Any other `items` value (an external value, an
  array-like object such as `{ length: n }`, a string) keeps the external
  call, into which `items` escapes.

Library-global `new Map(iterable?)` and `new Set(iterable?)` create one
`map` or `set` origin per site. `Map.set(k, v)` and `Set.add(v)` return the
receiver. `Map.get(k)` reads any stored value. `Map.keys()`, `values()` and
`entries()` create a `map_iterator` that yields keys, values or an
`entry_pair` array. Direct Map iteration yields pairs and direct Set
iteration yields elements. A loop, spread, array pattern or collection
constructor consumes those yields. Array positions mix, including the two
positions of an entry. An empty Map can still contribute an entry pair.
When a Map or Set instance overrides `Symbol.iterator`, a complete iteration
answer can omit values yielded by that override. On both collections `has` and `delete` return
computed booleans, `clear` has no project value, and `size` is computed.
The `map_keys`, `map_values` and `set_elements` destinations name their
owner. Field reads and object spread use ordinary property storage. Passing a collection to external code exchanges its contents with
the unknown at the call. Other built-in calls keep their external boundary. This includes array methods such as `toSorted`, `reduceRight` and `fill`, either collection’s `forEach`, Set iterator methods and static calls such as `Array.isArray`, `Object.keys` or `Promise.all`. A receiver slot
that holds a project array beside such a value gets the summary for the
array and the external call for the rest, at which the whole receiver
escapes as before. A callback that is not a project function is a call to
external code at the method call: the elements and the array escape there,
and what it returns is that call's unknown. `arr.length` is a `computed` origin, never a stored value; a
`length` write on an actual array invokes the shared implicit-conversion hooks
on its RHS. Exact, value-resolved and unknown keys that may denote length use
the same property admission, including super data stores and late receivers.
Plain object length fields do not convert. Length reads exclude raw RHS and
hook-return identities even after unknown-key writes. Elements remain monotone
when a length write could shrink the array. An array-literal spread
(`[...xs]`), `for … of` and an array pattern iterate an array into its
elements ([V4e-2](#array-patterns-array-rest-and-spread-and-for--of-v4e-2)).
`arr[Symbol.iterator]`
and `arr[Symbol.unscopables]` read recognized symbol keys at Array.prototype's
external terminus; the string `"Symbol.iterator"` remains an ordinary field. A function loaded from elements is called
like any other (`handlers[0](x)`). Containment is not identity: an array's
sources are its literal, not its contents.

ArraySetLength performs ToUint32 then ToNumber. The analysis conservatively
calls authored Symbol.toPrimitive with one computed hint and valueOf/toString
with no arguments, using the operand as this and retaining external alternatives
and escape. It does not simulate repetition, order or early stopping. Primitive
operands invoke no hooks. Assignment results keep RHS identity; length reads
stay computed and existing element origins are never removed. DefineField data
on an array replacement can reach conversion before the retained nonconfigurable
property failure; accessor definitions have no value to convert. No numeric
evaluator, index precision or general descriptor support is claimed.

In `--sinks` results the slot is `{"kind": "elements", "owner": {"kind":
"array_literal", "location": …}, "location": …}`, located at the owning
literal, without `key`. Its steps are `elements_store`, at the element or
the assignment, and `elements_load`, at the read, also without `key`. Text
prints `destination main.ts:3:15 elements of array_literal main.ts:3:15`
and `via elements_load at main.ts:5:14`. No selector addresses the slot
itself: select a binding or an element read, as for fields.

## Rest parameters (V3g)

ECMA-262 FunctionDeclarationInstantiation binds a trailing rest parameter
to a new array of the arguments after the fixed parameters, even when there
are none. Each ordinary function declaration, expression or arrow with one
has one `rest` origin, located at the parameter (`...tail: T[]`), which is
an array with one `elements` slot as above. Every call of the function
shares it (context-insensitive), and two functions never share one, whatever
their parameters are named. The binding holds the array, never its
contents: `const items = tail` has the `rest` origin as its source, through
a `rest` step at the parameter, and returning `tail` returns the array.
Argument *i* still binds fixed parameter *i*; an erased `this` parameter
takes no position, and defaults, missing arguments and overload
implementations keep their behavior. Every extra argument of every call is
an element: `tail[0]` reports the extras of all calls, at every index,
each through an `argument` step whose `index` is its one-based position in
the call, then `elements_load`. Without a rest parameter an extra argument
binds nothing. The array is an ordinary array for numeric and named keys,
`length`, built-in reads, aliases, returns, reassignment, nesting, export
reachability and escape, and a function loaded from it is an ordinary call.

An uncalled exported function or a function that escapes receives unknown
arguments: their `external_code` unknown (at the function, or at the escape)
enters the elements, through an `argument` step without `index`, or an
`escape` step. The binding still holds only its own array, so `items` stays
complete while `tail[0]` is partial. In `--sinks` the slot is
`{"kind": "elements", "owner": {"kind": "rest", "location": …}, "location":
…}`; text prints `origin main.ts:3:30 rest`, `via rest at main.ts:3:30`,
`destination main.ts:3:30 elements of rest main.ts:3:30` and `via argument
2 at main.ts:4:1`. A rest array pattern (`...[a]`) iterates its rest
array (V4e-2), so `a` receives every argument from its position on. Async
and generator functions, and the rest forms TypeScript 7.0.2 rejects (`checkGrammarParameterList`: not last, a
trailing comma, `?` or an initializer) stay located unknowns with no `rest`
origin, and no argument becomes such a binding's value. [V3g evidence](value-flow-v3g-evidence.md) records the proof.

## Spread arguments (V3h, V3i)

ECMA-262 ArgumentListEvaluation iterates each spread argument of a call, and
each value it yields is one argument. A spread argument of an ordinary call,
optional calls and every function origin the callee may hold included,
iterates the origins its operand may hold. An `array_literal`, `rest`,
`template_strings` or `template_raw` origin yields its `elements` slot,
never itself: `f(...xs)` passes the
payloads stored in `xs`, through any alias, returned array or forwarded rest
array, including those stored after the call (the elements are
flow-insensitive). No new origin is reported, and a spread array is never an
argument through its expansion.

Lengths are not tracked, so positions after a spread are lower bounds. An
argument before the call's first spread has its exact runtime position and
binds as before: its fixed parameter, else the rest elements. A spread's
values and every argument after a spread may reach each fixed parameter at
or after the count of ordinary arguments before them, plus the rest
elements; a spread adds nothing to that count. So `f(head, ...xs, tail,
last)` passes `head` only to the first parameter, `xs`'s elements and
`tail` to every parameter from the second, and `last` to every parameter
from the third. An empty array yields nothing but still leaves later
positions uncertain. Without a rest parameter, values past the fixed
parameters bind nothing; with one, its binding still holds only its own
array.

The witness extracts at the spread and transfers at the call: `{"step":
"spread", …}` located at `...xs`, then `{"step": "argument", …}` at the call.
An `argument` step's `index` is the argument's one-based runtime position,
present only when that position is fixed, before the call's first spread. It
is not the argument's ordinal in the syntax list: a spread-dependent
transfer, fixed parameters included, has none, as an external caller's
argument has none. Text prints `via spread at main.ts:5:12`, `via argument at
main.ts:5:1` and, for the exact prefix, `via argument 1 at main.ts:5:1`.

Map, Set and the three Map iterators expand through their ordinary iteration rule.
Iterating an unmodeled value may run iterator code with writes or callbacks:
strings (in this slice), other objects, functions, primitives and unknown
values. Each is a located effect at the spread, whatever the callee's
parameters or the use of the call's result: `external_code` for an external
value (such as an uncalled export's parameter), the unknown's own reason
for another unknown, else `unsupported_semantic_form`. The yielded value reports
that site in `--sources`, and the spread operand reports it in `--sinks`.
Unrelated values stay complete. An operand that may also hold an array keeps
the array's elements. External call results and unexamined globals retain their
original call/identifier uncertainty. If used as a spread operand, their
unknown values also reach the iteration owner and retain its located effect. A
spread in an array literal (`[...xs]`), `for … of` and an array pattern use
this same iteration (V4e-2, below); a spread in a dynamic `import()` stays a
located unknown. [V3h evidence](value-flow-v3h-evidence.md) records the proof.

## Tagged templates (V3i)

ECMA-262 EvaluateCall of a tagged template passes GetTemplateObject's
strings array, then each substitution's value. A tagged template is an
ordinary call of every function its tag may hold, through aliases and
returned or stored functions as for any callee: the
tag receives the strings array as argument 1 and each substitution
unchanged as arguments 2 onward, by the fixed and rest parameter rule
above, and the call's value is what the tag returns, never the strings
array unless the tag returns it. Tagging does not convert a substitution to
a string: an object substitution reaches the parameter as that object.
Type arguments are erased. `--at` on the closing backtick selects the call's
value, as the closing parenthesis does for a call.

Each template site has two array-kind origins, `template_strings` and
`template_raw`, both located at the template (from its first backtick to
its last, without the tag or type arguments). They are distinct from each
other and from `array_literal`, shared by every execution of the site,
whichever function its tag holds, and never shared with another site,
whatever its text. The strings array's own `raw` field holds the raw array (`{"step":
"field_store", "key": "raw", …}` at the template). Each literal piece (the
head, middle and tail tokens, or a template without substitutions as a
whole) is one `computed` origin at its token, such as `` `a${ `` or
`` }b` ``, stored in both arrays' `elements` through an `elements_store`
step at the piece; indices merge, so `strings[0]` reports every piece. Its
exact text is not modeled. A piece with an invalid escape (`\unicode`,
allowed only in a tagged template) cooks to `undefined`, which has no
origin, so it is among the raw elements only. Both arrays are ordinary
arrays for the rules above: `strings.raw` is the raw array, `raw.raw` and
other absent keys add no origin, `length` is computed, `Array.prototype`
and `Object.prototype` keys are external reads, a call's spread passes
their pieces, and they escape as any array does. The arrays are frozen at
runtime, but writes to them are modeled as for any array: an
overapproximation, not a claim that the write succeeds.

Text prints `origin main.ts:4:16 template_strings`, `via argument 1 at
main.ts:4:13` (located at the whole tagged template), `origin main.ts:4:16
template_raw` and `via field_store "raw" at main.ts:4:16`. An external or
unknown tag is an external call, and a substitution's own deferred
operations keep their effects. Untagged templates with substitutions invoke the V3w conversion hooks; an untagged template without
substitutions is still a `literal`, and template literal types are erased.
A tagged template in an optional chain (`` f?.`x` ``, `` o?.f`x` ``), which
TypeScript rejects (TS1358), is a located `unsupported_semantic_form`
effect. [V3i evidence](value-flow-v3i-evidence.md) records the proof.

## Object methods and receivers (V3j)

An ordinary object-literal method is a `function` origin at its whole method
span, stored in its literal's exact keyed field. Same-spelled methods on
different literals are distinct. Aliasing a method preserves its function
identity; storing it in another object changes the receiver of a later call.
Method declaration selection addresses the field, including other stores
into it; `--returns` addresses only that method's return slot. Use its name
token, either computed-name bracket, or a catalog name such as `box.run`.
Computed names remain absent from the catalog; their interior expressions
keep their expression selections.

Property-reference calls and tags pass their actual base object, function or modeled
array to the target non-arrow function's `this` destination. This also applies
to function declarations and expressions stored in fields. Each non-arrow
function has one `this` slot, located at its whole span, so calls to one
function may merge receivers. Selecting a `this` token reports these sources;
receiver sinks expose that destination. Text witnesses include `via receiver
at FILE:LINE:COLUMN` at the call, separate from argument numbering (including
the erased TypeScript `this` parameter and a tag's strings argument).

Parentheses and erased type wrappers preserve a property reference. Comma,
assignment, logical and conditional callee values do not retain its receiver.
Optional calls preserve the same conservative transfer. Arrows have no dynamic
`this`: returned and nested arrows retain their nearest enclosing non-arrow
slot even when called freely or through another object's field. Nested
ordinary functions have their own slot. Computed method names evaluate in
their outer context. Admitted class initializers capture the construction
receiver for instance fields and the class for static fields/blocks; methods
and accessors keep their dynamic receivers.

Free-call global/strict/sloppy binding, primitive boxing, top-level `this`
and deferred containers remain located `unsupported_semantic_form` unknowns.
They never invent a global or boxed-object identity. An unused unknown `this`
binding alone is not a code-execution effect. Existing external calls and
deferred operations retain their broad effects. Escaped or uncalled-exported
ordinary functions receive external `this` alongside external arguments;
arrows retain lexical ownership. Generators and descriptor precision remain
deferred; async functions are modeled (V4c).
[V3j evidence](value-flow-v3j-evidence.md) records the focused proof and review
status; full V3 and Capability F remain incomplete.

## Function objects and own prototypes (V3m)

Examined ordinary functions keep their callable identity and own exact-key data
fields. Aliases, arguments and returns share that storage. Numeric keys remain
separate fields, unlike array elements. A call such as `f.read()` passes `f` as
`this`, so the callback can read the function's fields through ordinary receiver
and property witnesses.

Ordinary function declarations and expressions own a distinct `prototype` origin
at the whole function site, with `owner.kind: "function"` and that same location.
Its own `constructor` field holds the function. Prototype fields have a
`prototype` owner. Arrows and object methods/accessors have no automatic
prototype, but an explicit `prototype` data store is supported. Replacing
`f.prototype` retains old and new candidates under the existing inclusion policy.
These are own property values: `f.prototype.item` never becomes `f.item`.
Ordinary construction, class inheritance and super lookup are described below.

`f.name` and `f.length` yield `computed` origins at their reads. Function.prototype
string keys (`constructor`, `apply`, `bind`, `call`, `toString`, `caller`,
`arguments`) and Object.prototype keys retain external uncertainty, even with an
own shadow. The prototype object's `constructor` read therefore reports both its
function and the Object.prototype uncertainty. `call`/`apply`/`bind` remain
external calls. Symbol keys are deferred; the string `"Symbol.hasInstance"` is
an ordinary exact key. Writes to function `name`/`length` and legacy
`caller`/`arguments` are located unsupported deferrals at the store, into
which the stored value escapes; `__proto__` writes store the prototype links.
General descriptors remain deferred.

Export traversal follows function fields, prototypes and constructor cycles to
nested callbacks. Escaped functions preserve both external callable entry and
uncertainty about their owned fields under the scoped boundary rule below.
Function and `--returns` declaration roots are unchanged. Use normal property
expression anchors for field/prototype values; runtime stores add no catalog
names. [V3m evidence](value-flow-v3m-evidence.md) records the focused proof.

## Ordinary construction and instance lookup (V3n)

`new C(args)` admits examined ordinary function declarations and expressions.
Arguments use the same fixed, rest, default and spread entry as calls. The
allocated instance enters `this`, including when the callee is `holder.C`.
Arrows, object methods and accessors stay nonconstructible even after a
`prototype` store; those alternatives enter no body and produce no result.
Unknown or external constructors retain located uncertainty and effects.

Each `new` site owns one `instance` origin at the whole expression. Its fields
have that instance as owner. Different sites stay distinct; several possible
constructors at one site share the instance, which names no single constructor
owner. Constructor values reach a `constructed` destination at that site.
The solver shares a constructor’s receiver and return slots across new sites. A witness through its local slots returns to the same construction site.

The result conservatively keeps the instance plus object-valued explicit
returns, including functions, arrays and regexp literals. Primitive and null
returns never become construction-result origins or reach its sinks. Unknown
returns remain uncertain. Ordinary `--returns` still selects the explicit
return slot, including primitive values. Select the construction with `--at`
on `new` (also without parentheses) or its terminal `)`.

Internal prototype links follow object-valued candidates in `C.prototype`,
including the automatic prototype, replacements and later arrivals. They never
become instance-value origins or an own field named `prototype`. Primitive
prototype candidates use the Object.prototype fallback; unknown and unmodeled
object candidates keep explicit uncertainty. Exact-key reads include candidate
fields and existing built-in terminus uncertainty. Inherited methods, getters
and setters receive the original instance. Data stores write receiver-owned
fields; an accessor branch calls its setter or rejects a getter-only store.
Setter returns never replace the assignment value.

Candidate branches accumulate without shadow pruning. Since the automatic
prototype is retained alongside replacements, an ordinary data-store branch
can coexist with a replacement accessor branch. Chained instances and prototype
cycles terminate under the existing request controls. Export reachability follows
internal links; escaped values are partial at their own escape sites.
Decorated classes, bound/native constructors, `new.target`, general descriptor
mutation and other symbol keys remain deferred. [V3n evidence](value-flow-v3n-evidence.md)
records focused proof and review status; Capability F remains incomplete.

## Base classes and callable members (V3o)

Undecorated class declarations and expressions are modeled (inheritance is described below),
including anonymous/default exports, named expression bindings and erased
TypeScript generics, `implements`, accessibility and overload signatures. A
whole class site owns one `class` origin and a distinct `prototype` origin
whose owner is that class. Its `constructor` back-reference holds the class.
An explicit constructor shares fixed/rest/default/spread argument entry and
construction `this`; an absent constructor is the implicit empty base constructor.
Each admitted `new` retains its per-site instance and object-valued explicit
returns. Ordinary calls and tags reject class values without body entry,
results or invoked sinks; their operands still have effects.

Exact instance methods/getters/setters belong to the prototype; static ones
belong to the class. Calls and inherited accessors retain the actual instance
or class receiver, and arrows capture the enclosing callable's `this`. These
members are nonconstructible, including after a prototype store. Quoted,
numeric and supported literal-computed keys use the common property rules.
Class objects have the Function.prototype/Object.prototype boundary; their
prototypes have Object.prototype's. Own static `name`/`length` definitions
retain their data/getter/setter behavior; absent definitions read computed
values. A later write to the class's non-writable `prototype` is explicitly
deferred and adds no replacement transfer. Existing invalid-member load
failures and located collision effects stay failures or partial coverage.

A class name selects its class object. Select a constructor with `--at` at
its catalog anchor or constructor token; constructors have no catalog name.
For either declaration, `--returns` selects the existing new-expression results,
including object replacements and the conservative instance, with their source
and sink witnesses. Selection never creates construction. A local unconstructed
class has an empty result set; an uncalled exported class retains external
uncertainty. Method declaration roots select their actual field, and `--returns`
selects the method's return. Accessor roots project readable values without
calling getters; setter `--returns` is refused. Computed brackets and interior
key expressions keep their existing selection rules. Overloaded methods use
their bound implementation. Static/instance name ambiguities retain candidates.

Exports and escapes follow class construction results, instance/prototype
storage and callables. Auto-accessors, other symbol keys,
decorators and generator calls remain deferred. Modeled portions can coexist
with these located effects, so the answer is partial. This does not add general
descriptors, precision/caching or a performance claim. See [V3o evidence](value-flow-v3o-evidence.md)
for scoped checks and review status; Capability F remains incomplete.

## Base-class initialization and field roots (V3p)

Ordinary exact public-key fields (including TypeScript private/protected/readonly)
and identifier parameter properties use each actual new-site instance. Static
fields and blocks use the class object. The constructor and instance initializers
share one construction `this`, including lexical arrows; nested ordinary functions
keep their own receiver. Computed names keep their outer `this` context.

Effective `useDefineForClassFields` and target options follow TypeScript 7.0.2:
native fields define own storage; downlevel definition mode defines initialized
fields and uninitialized instance fields, but omits uninitialized static fields;
assignment mode stores only initialized ordinary fields. Optional and definite
assignment markers do not change the emitted action. Native parameter properties
first define an empty field then assign the lexical parameter; downlevel mode
replaces this with a value-bearing definition or assignment. Defaults participate.
Definitions bypass inherited setters. `__proto__` definition is an ordinary own
field; assignment follows the actual descriptors, reaching the external setter
only at the built-in terminus. Static `name`/`length` definitions replace their computed values, while writes
without such a definition stay explicit deferred effects. Built-in read
uncertainty remains. Erased `declare`/abstract fields evaluate neither names nor
initializers; ambient roots retain their external-value boundary. Implicit
undefined creates no origin.

Declaration names and either computed-name bracket project existing field
storage, including later stores. Instance roots join only owners reaching the
class construction receiver. Base replacements receiving derived initialization
are included, while unrelated final return objects are excluded;
static roots use class storage. Queries create no construction or initialization.
An instance aggregate root has no invented owner; field destinations and witnesses
retain concrete owners and exact keys. Ordinary parameter declarations and
parameter uses retain lexical values; a parameter-property declaration name
selects its field. Field `--returns` is refused even for an arrow-valued field.

Static blocks use the existing assignment/call rules and retain unsupported-body
effects. Fields and callbacks join export/escape traversal; an unconstructed
exported class retains external receiver uncertainty. Colliding descriptors,
Other symbol keys,
decorators and generator calls remain deferred. This is a flow-insensitive may
analysis, without execution-order precision or a performance claim.
[V3p evidence](value-flow-v3p-evidence.md) binds scoped checks and review status;
C-N1 and Capability F remain incomplete.

## Class inheritance and super (V3q)

Inheritance (V3q) resolves `extends` from runtime class/ordinary-function values,
including aliases and late candidates. Class-object and prototype chains stay
separate. Implicit derived constructors forward arguments; `super(...)` shares
fixed/default/rest/spread entry. Derived fields initialize the receiver supplied
by base construction, including base replacement objects. Exact class `super`
reads/calls start at the lexical home object's base while retaining actual `this`;
stores write that receiver or call the inherited setter. This includes static
initializers/blocks and lexical arrows; ordinary nested functions keep their own
context. Base field roots include subclass owners, and selection invokes nothing.
External bases retain `external_code` entries/escapes, including derived methods;
invalid heritage and null heritage/prototype chains retain an explicit unsupported
boundary.
Decorators, other symbol keys and
general descriptor/prototype mutation remain deferred. No performance claim.

Construction remains flow-insensitive: candidate receivers and explicit object
returns accumulate; conditional execution and exact replacement-return exclusion
are not modeled. Construction inputs, initialized receivers and final new results
are distinct graph slots. An unused derived constructor does not initialize fields
just because its base has a replacement return. Class `--returns` keeps its
existing new-expression selection; `super` calls do not create new sites.

[The V3q evidence](value-flow-v3q-evidence.md) records focused checks and pending
independent review. Full V3, C-V0, C-N1, Capability F and final performance/footprint
gates remain open.

<a id="own-object-accessors"></a>

## Own object accessors (V3k–V3l)

Own object-literal getters and setters at exact keys execute through ordinary
calls. Reads invoke getters with the actual receiver and return through a
`getter` witness; writes pass the assigned value to setters through `setter`
and `argument` witnesses. Definitions keep descriptor callables out of property
data, and setter returns never replace assignment values. Getter-only writes
create no field; setter-only reads have implicit undefined and no origin.
A getter has no parameters; a setter has one non-rest, non-optional parameter, an identifier or a destructuring pattern (its default and annotation use the existing rules; an object pattern reads the stored value's keys, and an array pattern iterates it), and an explicit `this` parameter is erased. An accessor TypeScript rejects (a getter with parameters, a setter without exactly one, or with an optional or rest one) is a deferral at its member that its field exchanges with. A getter/setter
pair is supported. Select an access's name or closing `]` for its result, or
an admitted getter declaration with `--returns` for its own return slot.
Setter `--returns` is refused. Accessor declaration names select the owning property's **readable value**:
`--sources` follows getter returns and `--sinks` their existing read destinations.
Both names of a pair share one exact owning field. Setter input stays separate;
inspect its parameter or assignment. Setter-only roots are empty implicit
undefined, with existing uncertainty preserved. Selection creates no call or
receiver. Computed brackets select the field, interiors the key expression;
computed names have no catalog entry. Collisions and descriptor replacement retain explicit uncertainty; existing duplicate-member load failures
remain whole failures. Built-in terminus uncertainty still applies, including
an own getter named `toString`; declaration selection alone adds no prototype
read. Exported accessor functions use existing
external entry; escaped objects retain scoped storage uncertainty or the global fallback when their domain is unbounded.

Returned functions and lexical arrows use the same dispatch and receiver owners
as ordinary calls. Later arrivals and recursive accesses converge in the same
request-local inclusion solution; definitions alone never register a call.
[V3k evidence](value-flow-v3k-evidence.md) records the checked bytes and current
review status; [V3l evidence](value-flow-v3l-evidence.md) covers readable-value
selection. Full V3, C-N1 and Capability F remain incomplete.

Implicit `undefined` is excluded: missing arguments, uninitialized bindings and
functions with no explicit return add no origin. Consequently even a complete
source answer is not an enumeration of every value the slot can hold.

Every answer declares `coverage.assumptions: ["closed_project",
"unmodified_builtins", "source_semantics"]`, and the text header ends
`closed project, unmodified built-ins, source semantics`:

- `closed_project`: code outside the universe calls into it only as modeled
  (uncalled exports, escapes).
- `unmodified_builtins`: built-in objects keep their standard properties and
  prototypes, and external code does not install accessors on, or change the
  prototypes of, project objects that never reached it. A replaced
  `Array.prototype[Symbol.iterator]` or an `Object.prototype` getter installed by
  external code is outside coverage; the repository oracle credits such
  observations to this assumption (`scoped-boundary-stop`,
  `scoped-implicit-entry`).
- `source_semantics`: the build preserves the source's semantics; lowered forms,
  emit helpers and module-format interop are not modeled.

Beside these, the analysis adopts six simplifying assumptions about code that
ordinary projects almost never contain, which results do not list
([design, Part V, "Examined universe"](flow-design.md#examined-universe)): an object's
prototype chain is fixed when it is created; getters and setters come only
from class or object-literal syntax, and a data property is never later
replaced by an accessor (nor, here, an accessor by a data property); a computed key never names a special property such
as `__proto__`, `constructor`, `then` or a well-known symbol; `delete` removes
nothing a read may still find; only real promises are awaited or returned
from async functions; and converting an object to a string, a number or a
key runs no project code. A result may be incomplete or wrong where a program
relies on one of them. Since V4p-1 the solver relies on the second,
fourth, fifth and sixth: a lookup that already ran does not see a property
deleted after it ran, an accessor and a data property replacing each other
later, or a definition on a promise after its `await` was decided. It also
sets aside accessors declared under a computed key (`get [key]()`,
`accessor [key]`), which the reference corpus does not use: a read that ran
before the key was resolved does not find them, and its answer can be
`complete` with no result.

A seventh adopted assumption, the value-set limit, does apply to ordinary
code, and answers report it ([design](flow-design.md#examined-universe)).
A slot that more than 256 distinct values reach, unknowns aside, keeps the
first 256 and becomes full. Values are counted by where they are created:
the same object passed 257 times is one value, while `flag(true)` called
from 257 places passes 257 values, one per literal. It gets one `too_many_values` unknown at its own
location, with the message `too many distinct values reach this point to
track each one; values that arrive beyond the limit are this unknown from
here on`. A value that arrives later is not stored there. It reaches that
unknown as a value reaches any exit, but under this reason, not as external
code: an object's fields are exchanged with it, and a function is entered
with it at its parameters. Flows onward from the slot carry the unknown:
- any answer whose walk passes through the slot is `partial` and names it;
- `--sinks` of a value the slot kept is followed out of it;
- `--sinks` of a value the slot turned away stops at the slot, and a value
  one full slot kept and a later one turned away stops at the later one;
- `--sources` downstream lists the values the slot kept, beside the
  unknown, and none that it turned away;
- a call through the slot, a property read or store on a value from it, a
  call spread or iteration of it, an `await` or async return of it, and a
  field initializer on it name the full slot, not the operation; a call
  through it is not a call of external code;
- an object that escaped only to such unknowns makes no lookup on it, or on
  its class, external, and its class's methods are entered with the unknown,
  since code past the slot may call them; but a turned-away class, or a
  derived class one of whose instances was turned away, makes its `super(…)`
  and the lookups and calls on its instances report `external_code`, the
  treatment of any escaped derived class;
- a key or receiver that carries only this unknown reaches no Proxy and
  spells no special key, so it adds no `external_code` unknown;
- a selection that stands for a full slot, such as a field selected by its
  name when a computed-key write reaches its object, names it.

The location is the full slot's own: a parameter or variable at its name;
an object's field, or its elements, at the owning literal, `new` or rest
parameter; a function's return at the function; `this` at its function or
class. Where an operation meets the marker through a chain the analysis
cannot trace back, the unknown is at the operation, with that operation's
message.

Very generic helpers fill: the parameters of a deep-equality helper or of a
registry that holds every callback, for example. Select a value nearer the
point of interest, such as the argument at one call rather than the
helper's parameter, or read the helper's body.

The universe
is the project's searched files. Declaration files and `declare`
declarations emit nothing: their bindings are external values, and each access
is a located unknown. An exported function called inside the universe is
answered from its in-project calls only. An uncalled exported function,
including an anonymous `export default function`, has external parameter
uncertainty (for a rest parameter, in its array's elements), external `this`
for non-arrows, and escaping
returns.

Results and unknowns are ordered by location and kind/reason, with one
breadth-first witness per site. Source paths run from origin to selected root;
sink paths run from root to destination.

A path through a project function's local parameters, receiver and bindings returns to the call it entered by. For example, the sources of `a = wrap(x)` exclude `y` from a second call `wrap(y)` when `wrap` returns its argument. A field, element or captured binding can carry values between callers. Dispatch through a parameter or field also combines possible targets. A witness shows a possible flow. It does not prove that execution took that path.

`complete` means no unknown is reached within the stated model and universe;
absence then means no modeled relationship. `partial` means at least one
located unknown was reached; an absent relationship is unknown. The
`coverage.unknowns` here represent conservative uncertainty. They differ from
`coverage.gaps` in reference/construction queries, which record failed analysis.
Resource, parse, binding and internal failures end the whole query.

Primitive property reads use the admitted own-property and built-in rules
below. A read of an external receiver retains the receiver's uncertainty and
its own located external-read unknown. Other unmodeled receiver reads retain
their unsupported uncertainty. A write through an external receiver
(V3f, [evidence](value-flow-v3f-evidence.md); V4a2) sends the stored value out
at the assignment. Select the value with `--sinks` to see the store. It changes no other object's reads. `a.__proto__[0] = f` and
`a.constructor.prototype[0] = f` may write `Array.prototype[0]`, but a change
to a built-in object is outside coverage under `unmodified_builtins`, so
`b[0]` on another array stays complete. A write to a deferred receiver (a
primitive, or another unmodeled value) escapes the stored value at the
assignment, as an `unsupported_semantic_form` unknown there, and changes no
read (V4b, R13). Ordinary exact public-key class fields, identifier parameter
properties and static blocks are modeled by V3p under the retained TypeScript
field-emission options; exact public auto-accessor backing transfers are modeled
by V3r. Other symbol keys, decorators, general descriptor mutation, the
iteration of an unmodeled iterable, async iteration and
disposal stay deferred; unsupported initializer expressions retain their
located effects.

An exported function held in a data field, an accessor callable slot or the
elements of an exported object, array or function, or of one an exported function returns, nested containers
included, is export-reachable:
if the project never calls it, its parameters and non-arrow `this` are
`external_code`, as for any
uncalled export. An object, array or function that reaches external or deferred code
(returned by an uncalled export, stored into an external value, or written
where its lookup is not modeled) escapes: external code may write its fields
or elements or call functions in them, so its escape retains located uncertainty under the boundary rule below.

Ordinary external code is located (V4a2, [evidence](value-flow-v4a2-evidence.md);
[uncertainty design](value-flow-uncertainty-design.md), section 3): an unknown is
reported only where the selected flow reaches it.

- An external call's value is an entry at the call; its arguments and receiver
  are exits there. A slot holding the value is no exit.
- A value retained by external code is reported at the call it was passed to;
  a later external call is covered by that site (R5).
- An escaped function is entered with unknown inputs, through its own escape
  hubs, at its escape sites; its captured bindings take external values only
  through its body's writes (R9). An escaped object's fields, elements,
  unknown-key field, prototype link and keys slot are exchanged at its escape
  sites.
- Each read of a binding with no examined definition (ambient and library
  globals) has its own unknown; values the project writes to such a binding
  still reach its reads, and a write escapes at the write (R16).
- Each script-global binding has one unknown at its declaration (R4): another
  script may read it and, unless it is `const`, replace it. Bindings of modules
  have none. In a script, a call of a top-level function therefore may enter
  external code, `new` of a top-level class is an external construction at the
  `new`, and objects held by top-level bindings have escaped.
- External code joins no iteration, `in` test or property read of an object that
  never reached it (R6–R8, under `unmodified_builtins`). A lookup whose chain
  visits an escaped or external origin other than the receiver sends the
  receiver, and a store's value, to one `external_code` unknown at the read or
  store, and its value takes that unknown (R8a). A get, set or `in` whose lookup
  visits an escaped or external origin, receiver included, hands the key's
  string and symbol values, with its conversion hooks' returns, to that unknown
  (a possible Proxy trap). Late escapes replay the lookups that visited the
  origin.
- The standard `__proto__` getter reads the receiver's prototype links: an
  instance's is its class's prototype, a derived class's its base, and a plain
  object's the built-in `Object.prototype`, an external value at the read. A
  dynamic read whose possible keys include `__proto__` takes the same branch.
- Possible keys: string and number literals spell themselves, well-known symbols
  are themselves, a tagged template piece is its exact text, arithmetic and
  updates give numeric strings, comparisons `"true"`/`"false"`, and other
  computed values any string. An object key gives what its conversion hooks
  return (a built-in hook any string). A dynamic store reaches the `__proto__`
  setter only when its key may spell it, so a counter-indexed store `rows[i] = v`
  does not.
- Spread arguments look up `Symbol.iterator` on each array: an own, inherited or
  accessor candidate, an unknown on its chain, an escaped array, or an
  unknown-key store whose possible keys include the symbol makes the spread a
  located deferral (the array escapes there and the yields take its unknown,
  beside its elements).
- OrdinarySet stops at an own definition only when it is guaranteed present: an
  object literal's own member, or a class method or accessor (an auto-accessor's
  redirectors included), that no `delete` may remove and whose owner never
  escaped. Fields, stores and possibly deleted members also let inherited
  setters, and the standard `__proto__` setter, receive the store.

A zero-argument call or an unused result is not purity evidence. Implicit conversions and `instanceof` retain unknown dependencies
in their computed results without copying real hook-return identities.

V4b-1 locates the solver's former effects (uncertainty design, section 5):
- a read or `delete` whose base may be nullish, or whose receiver or super base
  is uninitialized, throws a runtime TypeError and has no unknown; an
  uninitialized key makes the operation dynamic (rows 9 and 10);
- a `delete` whose receiver may be external hands its key's string and symbol
  values to an `external_code` unknown at the `delete` (row 12);
- a store into an unknown or unmodeled receiver escapes the stored value at the
  store and changes no read (row 13); `__proto__` stores and literals set
  prototype links, a `null` prototype leaves the chain empty (the getter
  yields that `null`, and it escapes wherever its owner escapes) and another
  primitive keeps the previous one, so stores still create the receiver's own
  fields (rows 14 and 15);
- `new` of, or `super(…)` to, an external constructor hands out the arguments,
  the construction receiver and the class being constructed at that site (so
  that class's `--sinks` reports it), and its result takes an unknown there;
  an implicit constructor's `super(…)` is located at the class declaration
  (row 24);
- descriptor collisions keep every candidate and exchange one unknown with the
  colliding field only (a replacement made after a lookup ran, such as a later
  data definition over an accessor, is not seen by that lookup: V4p-1), which a store onto the key also writes; a field initialized on an external receiver escapes at
  the initializer; private-element failures and rejected special writes are
  deferrals at their operation; invalid heritage feeds only the class's
  prototype links (rows 28 to 31);
- an object reaching an unsupported unknown escapes like any other (R15).

V4b-2 locates the facts-side forms other than JSX, decorators, direct `eval`
and `import()` of a module in the examined universe:
- A `using` or `await using` resource escapes at its declaration. The binding holds its initializer’s value (row 23).
- `for await` and the patterns of `for … in`, `for await` and `catch` heads
  retain their located deferrals. Their operands escape there and their targets receive
  the unknown (rows 4 and 8; V4c replaced the interim deferrals of `await`
  and async calls, V4d that of JSON module imports, V4e-1 those of object
  patterns, object rest and object spread, and V4e-2 those of array
  patterns, array spreads and `for … of`, below);
- a `for … in` key is computed; the iteration of an unmodeled iterable
  is a deferral at the iteration (row 8);
- a generator call's value is a deferral at the call; its `yield` operands
  escape at the `yield`, and its return slot (`--returns`) holds its
  returned values, which escape at each `return`; async functions and
  generators are not constructors (row 16);
- `arguments` escapes every argument of its function's calls at its site,
  and `new.target` holds the constructed class or function, forwarded by
  `super(…)` and filled by escape and uncalled-export entry (rows 20, 21);
- `import.meta`, an identifier with no examined binding (`undefined`,
  `globalThis`, an undeclared name) and a literal `import()` of a module
  outside the universe are external values at their site, and a write to
  such an identifier escapes the stored value there (rows 22, 5, 11);
- a side-effect import adds nothing (row 26); a name without an exact
  spelling relates its own unknown to its operation's value only (row 27);
  invalid forms are deferrals at their site (row 31).

V4b-3 makes each JSX element and fragment the call TypeScript's JSX transform
emits for its file (row 1):
- whether the transform runs, and with which runtime, is decided per file as
  the compiler decides it: `jsx: react` uses the classic factory (the `@jsx`
  pragma, else `jsxFactory`, else `reactNamespace.createElement`, with
  fragments tagged by `@jsxFrag`, `jsxFragmentFactory` or
  `reactNamespace.Fragment`); `react-jsx`, `react-jsxdev`, a
  `jsxImportSource` option or an `@jsxImportSource` or `@jsxRuntime
  automatic` pragma use the automatic runtime (`jsx`, `jsxs`, `jsxDEV` and
  `Fragment` from `<source>/jsx-runtime` or `jsx-dev-runtime`), and
  `@jsxRuntime classic` returns a file to the classic factory;
- the factory is an ordinary callee read at the element: a project factory or
  runtime receives the tag, one props object per element (attributes as its
  fields, a spread attribute as an object spread, children in `children` for
  the automatic runtime), the key and the children in the positions the emit
  uses, and a key after a spread calls the base's `createElement` with
  classic placement; an intrinsic tag such as `div` is a string, not a read;
  a factory written `this.h`, `super.h`, `new.target.h` or `import.meta.h`
  is read from that expression at the element, a bare `super` factory makes
  the element the base constructor's `super(…)` call, an `arguments` factory
  is the enclosing function's arguments object, and a `__proto__` attribute
  sets the props object's prototype; a factory written `eval`, `import` or
  `return`, whose emitted call is a direct eval, a dynamic `import(…)` or a
  `return`, makes the element that construct (V4b-4, below);
- a factory or runtime outside the project makes the element an external
  call: its operands escape at the element, whose value is an unknown there;
- with `jsx` unset, `preserve` or `react-native` the element is an external
  construct: its operands escape at it and its value is an `external_code`
  unknown there.

V4b-4 locates the last families that made project-wide effects (rows 11 and
17 to 19):
- a decorated class is modeled with its body, and its decorators are one
  deferral at its first decorator: every decorator's value, the class, its
  prototype, each instance it constructs and each decorated member's initial
  value escape there, and with `experimentalDecorators` and
  `emitDecoratorMetadata` so does every class the metadata of a decorated
  declaration names (a parameter, property or return type); the class
  binding receives the unknown, so a construction through it may be of a
  replacement (row 17);
- a direct `eval` (a call spelled `eval(…)`) is a deferral at the call whose
  domain is the environment of the call: every binding visible there, which
  it may read and, unless `const` or imported, write, an object any of them
  holds, and its function's `this`, `arguments`, `new.target` and home
  object; the bindings of a sibling scope, or another module, are not in it
  (row 19);
- a namespace import, `export * as` and `import = require` denote the
  module's namespace object, whose field `k` reads export `k`; an `export
  default` or `export =` expression reaches its importers' bindings;
- a literal `import()` of a module in the universe is the V4d row below
  (row 11);
- a non-literal `import()` resolves to one summary namespace, whose field `k`
  holds export `k` of every module that exports no `then` (`--sources` lists
  each module namespace it stands for), and to its own external unknown at
  the call; a promise not directly awaited lets the summary escape there, and
  a module exporting `then` escapes at that export (row 18);
- a JSX element whose factory is a bare `eval`, `import` or `return` is that
  construct at the element, with its operands as the arguments: a direct
  eval in the element's scope, a non-literal `import()`, or a deferral whose
  unknown its function returns;
- a namespace holding only types emits nothing and adds nothing; enums and
  instantiated namespaces are the V4d rows below; import attributes are a
  deferral that relates nothing; a class index signature emits nothing.

V4b-5 deletes the effect envelope: no construct relates every runtime value to
one unknown. Every unknown is located, and only the flow that reaches it is
partial. Every runtime form has a row: a model, or a located deferral that
the uncertainty design lists. Syntax that reaches the walker without a row
breaks that invariant, and the request fails with `Internal` (an `error`
document, exit 2), naming the syntax kind and its location. The V4b-5
reviews and inventories (a placement sweep of 7,940 programs, 656 fixture
and probe projects, and the 14,935 units of TypeScript's own conformance and
compiler tests) found three forms that reached it: misplaced private names
and methods in destructuring targets (review), and JSDoc type syntax in
TypeScript annotations (the upstream units). Each now has its rule. A
private name where TypeScript rejects it (row 31) is a listed deferral with
its own rules:
- as an expression, its value is the unknown at the name;
- as an element access's key (`o[#x]`), it defers the access: the access's
  value is that unknown, its receiver escapes there, and a stored value
  escapes there too;
- on an object-literal member, the member's value escapes there, the object
  may hold the unknown under any key, and no field is keyed by the name;
- as an object pattern's key, the element is a deferral at the name, into
  which the matched value and the default escape and which the element's
  target receives (V4e), also inside an array pattern (V4e-2); in the
  pattern of a `for … in`, `for await` or `catch` head, that pattern's
  deferral covers it; as an enum member's name, the member is a deferral at the name, into which
  its value and the enum object escape (V4d).

A method, getter or setter of an object literal that is an assignment
target, such as `({ m() {} } = o)` (TypeScript rejects it, "Property
assignment expected"), is a deferral at the member. Its function is modeled
and escapes there with a computed name's value and, in an object pattern,
the pattern's matched value (V4e), and it binds no name and defines no
field; the pattern, assignment, update or loop head keeps its own row. JSDoc type syntax in a TypeScript annotation (`a: string?`, `?string`,
`string!`, `!string`) is erased, as TypeScript's type eraser removes the
annotation.
V4c models async functions, `await` and resolution (rows 2 and 3; the
resolution row of `docs/flow-design.md` Part V;
[evidence](value-flow-v4c-evidence.md)):
- a call of an async function or arrow yields its `async_result` origin,
  located at the function, one per function; its resolution slot is the
  function's return slot (`--returns`), which external code holding the
  promise can read but never write;
- `await e` is PromiseResolve: an `async_result` whose `constructor` lookup
  can yield only the built-in gives its resolution without reading `then`;
  every other value is resolved by thenable resolution;
- an async `return e` is thenable resolution: a full `then` read on each
  value, getters invoked, and a returned `async_result` gives its resolution
  only when its `then` and `constructor` can yield only the built-ins;
  any other value without `then` resolves to itself, and primitives always
  do;
- a `then` or `constructor` candidate other than the built-in (own,
  inherited, accessor, or an unknown-key store whose possible keys include
  the name), an unknown, or an escaped object's fields, which external code
  may change, make the site a deferral: that value escapes there and the
  resolved value is the site's unknown (`unsupported_semantic_form` for a
  project candidate, `external_code` for an unknown or escaped one); an
  unknown operand reaches that deferral too, so its `--sinks` report it;
- a promise is standard only while its lookups reach nothing before
  `Promise.prototype`: an own `then` or `constructor` that holds only
  implicit undefined, or a prototype that a `__proto__` store replaced with
  an object or `null` (another primitive changes nothing), also makes the
  site a deferral; a `then` getter runs with the resolved
  value as `this`, and a plain object whose `then` is undefined resolves to
  itself;
- an object literal with a misplaced private member (row 31) may hold
  that deferral under any key, so resolving it is a deferral; an object
  spread or rest copy (V4e) holds the source's own `then` and
  `constructor` as fields, and a copy of an unknown or a JSON value may hold
  them under any key, so resolving such a copy is a deferral too, while a
  copy of an object without them resolves to itself; other lookups keep
  their row's answer;
- the lookups are watched, so a `then` or `constructor` defined later, also
  one that arrives through another resolution, is seen; a resolution is
  decided once the solver is otherwise idle, so it sees every candidate the
  program defines, and a candidate that arrives only after that adds the
  deferral beside the resolution already made (a sound superset);
- witnesses gain the `await` step, at the `await`; a resolution through an
  async `return` is a `return` step at that `return`;
- an awaited rejection reaches the handler around the `await`. An async
  `return p` forwards a rejection to the returning function’s thrown slot.

V4d models modules, namespaces, enums and JSON: the import/export row,
rows 11, 25 and 40 of the [uncertainty design](value-flow-uncertainty-design.md),
and the namespace and enum rows of Part V
([evidence](value-flow-v4d-evidence.md)):
- a namespace import, `export * as`, `import = require`, `export default`
  and `export =` keep V4b-4's rows; under `esModuleInterop` or not, and at
  every `module` format, imports resolve as the binder resolves them, so the
  answers are the same (`source_semantics`, row 40). `require`, the
  `exports` stores, `__esModule`, the interop helpers and the CommonJS form
  of `import()` are not modeled;
- a literal `import()` of a module in the universe is one `async_result` at
  the call, wherever its promise goes. Its resolution is thenable resolution
  of what the module evaluates to: the module's namespace, a JSON module's
  value, or, for a module with `export =`, its namespace (whose `default`
  is the value) and the value, as the binder types the import with its
  synthetic default. A namespace exporting `then` makes the import a
  deferral at the call, where the namespace and its exports escape (P20).
  Module namespace objects reject writes, so external code holding one
  cannot give it a `then`. A specifier resolved outside the universe, or
  naming no program file (an ambient `declare module`), is `external_code`
  at the call; one that resolves to nothing fails the load. Dynamic-import rejection remains deferred.
- a JSON module's value is one `json_module` origin per file, located at its
  value; its default and namespace imports, `import = require`, a re-export
  of it, and a dynamic import's resolution are that value, and a re-exported
  property, imported by name or re-exported, is an ordinary read of that
  property. Its prototype follows the ordinary rows: a `__proto__` store
  links the stored object, also through the inherited setter when the
  value is on a receiver's chain, and its reads reach the prototype's
  members, whose `then` a resolution finds. Every read of it,
  under any key, yields the value itself, its field under an exact key and
  its unknown-key field, and under a key of `Array.prototype`, the primitive
  wrapper prototypes or `Object.prototype` that built-in too; every store
  into it reaches the unknown-key field. A JSON value that escapes, such as
  the receiver of `data.items.map(cb)`, therefore yields at every read the
  unknown of each site where it escaped, also when a spread argument
  iterates it, or a `for … of`, an array spread or an array pattern (V4e-2). A JSON value
  is never callable, so as a `then` or an iterator it runs no code;
- an enum, a `const` one included, or an instantiated or const-enum-only
  namespace is one object for all its declarations (`namespace`, at the
  first), which its binding holds, or the function or class it merges with
  (`runtimesyntax.go`'s `N || (N = {})`). A namespace's exports are fields
  of it, each export's binding stored into its field and read back from
  it: an exported variable's or `import =` alias's references inside are
  that field (the emit's `N.x`), and `import a = N.f` reads `N.f`, so a
  store from outside reaches both. An `import x = A.b` alias is the emit's
  `var x = A.b`, and an exported one in a namespace stores `A.b`'s value
  into its field. What a name denotes is the binder's decision alone
  (`Bindings::value_denotation`), ported from TypeScript's name resolution
  (`resolveNameHelper` with `getSymbol`) and the emit's qualification
  (`GetReferencedExportContainer`): a binding; a field of one enum's,
  class's or namespace's object, which the emit reads as `E.A` or `N.x`
  (an enum member inside its enum, also from a nested enum; an exported
  variable or alias inside its namespace, in any declaration of it, whose
  call `f()` passes the namespace as `this`, as the emit's `N.f()` does;
  and, through imports and exports, a member of an `export =` value); the
  variable of an `import x = A.b` alias, or of `export default A.b` and
  `export = A.b`; or a JSON value. ES imports, exports and re-exports are
  live bindings the binder follows, while an `import x = A.b` alias is the
  emit's snapshot `var x = A.b`: a read through it, also through an
  import, an export or a namespace import of it, reads that evaluation of
  `A.b` (a field of `A`'s object, including a value a store put there),
  never the chain's final target; an exported one in a namespace is that
  namespace's field. A namespace's exports are looked up as `ModuleMember`,
  which an enum member or a property (a JSON value) is not, so an exported
  alias of one is invisible inside its namespace: TypeScript reports
  TS2304 and the emit reads an undeclared name, or an outer one, as the
  answer does. An import of a value the binder does not identify (a
  library member, a property of another value, a member an `export =`
  enum lacks), with no `import =` alias on its chain, is an
  `unsupported_semantic_form` deferral at the name. Selection follows the
  root table (owner ruling 5), and the selector's row for the token
  decides which root applies before any denotation is read. A member
  declaration's name (an enum member under an identifier, string or
  numeric name; a namespace's exported variable, function, class, enum,
  namespace or `import =` alias) selects the field the emit stores on its
  enum or namespace object, as an object-literal member's name does:
  sources are what is stored there, and sinks follow the solver's edges
  out of it to every load that can read it. A value that a read finds on a
  prototype, after a `delete` or a prototype rewrite, belongs to that
  prototype's field, not to the declaration. A binding's name (an import,
  an `import =` alias no namespace exports, a named JSON import, the own
  name of a namespace or enum no namespace exports) answers as a read of it (`Facts::read_denoted`, the read every use
  makes): sources at that read, sinks where the reads of its uses go (the
  read nodes the solver computed, a value a rewritten prototype supplies
  included), and an unknown that read reports at the name (an external
  owner's read, a listed deferral) is the answer's unknown in both
  directions. An identifier read keeps its pre-V4d row, the binding it
  resolves to or else that expression's own value, and an ambient
  declaration's name (a `declare enum` member) is `external_code` at the
  name in both directions. A selected name nothing reads, with no binding and no
  denotation, is refused (`UnsupportedTarget`), never answered `complete`
  with nothing. A property-access name, an element access's `]`, a call's
  `)` and `new` select that expression's value: `En.Num`, `X["A"]` and
  `KA.m()` answer the access or the call, never what `En`, `X` or `KA`
  denotes. The own name of a declaration merged in from an ambient
  namespace answers its unexamined binding (partial), while its reads give
  the namespace's
  field. Routes through two re-exports of
  one alias, joined by `export *`, are one export. A call or tagged
  template of a name the emit qualifies passes the qualifying object as
  `this`. A function's or class's own references
  stay its local binding in the emit, so for them the read-back is a sound
  superset. An enum member's field holds
  its value (a `computed` number for an auto value), which references to
  the member inside the enum read; a numeric key reads
  the reverse mapping, the member's name, `computed`; a member whose value
  is neither certainly a number nor syntactically a string stores its
  reverse mapping under its value as a runtime key, as the emit does.

V4e-1 models object patterns, object rest and object spread (rows 4 and 6;
the property-read, object-literal and destructuring rows of
`docs/flow-design.md` Part V; [evidence](value-flow-v4e1-evidence.md)):
- an object pattern element, in a declaration, a parameter (also a setter's
  or a rest parameter's) or an assignment, is a property read of its key on
  the matched value (ECMA-262 `KeyedBindingInitialization`, `[[Get]]`):
  shorthand, renamed, quoted, numeric and computed keys (a computed key is
  converted as any computed key is), nested patterns, getters called with
  the matched value as `this`, inherited properties and `__proto__`'s
  standard getter included; an assignment pattern's target may be a member,
  which the read is stored into. The read is located at the element, with a
  `field_load` step;
- a default reaches its element, through a `select` step, only where the
  read may give `undefined`. Implicit `undefined` has no origin, so the
  default is left out only when every receiver is an object whose own data
  property of that exact key is guaranteed present (no getter, collision,
  `delete` or escape), every value stored under the key is an object or
  literal written there directly, and nothing is stored under an unknown
  key. Any other read (a
  missing or later-stored key, a computed key, a primitive or unknown
  receiver) applies it, a sound superset. A parameter's own default
  (`function f({ a } = d)`) is the parameter's, as for an identifier;
- object rest (`const { a, ...rest } = o`) is a new `rest` origin, located
  at the rest element, that `CopyDataProperties` fills with the matched
  value's own properties other than the keys the pattern names exactly
  (a computed key excludes nothing, a superset), getters invoked. An object
  spread (`{ ...o }`) and a JSX spread attribute copy own properties into
  the literal or props object the same way. Copies define own data, so an
  own `"__proto__"` key is a field and never a prototype link (P42), and a
  copy inherits nothing it did not own. A copied field's witness is a
  `spread` or `rest` step with the key, then `field_store`. An array's
  elements, an object's unknown-key field and a JSON value (itself and its
  unknown-key field, under any string key, beside the fields stores gave
  it) reach the copy's unknown-key field and keys, and a string's
  characters are `computed`; an unknown value's properties are its unknown.
  Own properties a value gains later, also in source order after the copy,
  are copied (flow insensitive). A copy of an escaped object may hold what
  external code stored into it: the escape's unknown (P39);
- the answers are the same at every target (`source_semantics`): ES2015
  lowers rest and spread to `__rest` and `Object.assign`, which are not
  modeled;
- an array pattern, also inside an object pattern, and the pattern of a
  `for … of` head are modeled by V4e-2 (below); the pattern of a
  `for … in`, `for await` or `catch` head keeps row 4's interim deferral
  for the later breadth session. Non-enumerable own properties (a
  function's `prototype`) are copied too, a superset.

### Array patterns, array rest and spread, and `for … of` (V4e-2)

Rows 4, 6 and 8 for arrays. Each form reads its operand through the
iteration that spread arguments use (ECMA-262 `GetIterator` and
`IteratorStepValue`): an array literal or a rest array (`template_strings`
and `template_raw` included, and since V4h-1 the `array_method_result` a
summarized array method returns) yields its elements. A Set yields elements, a Map yields entry pairs, a Map iterator yields its keys, values or pairs, and an `array_iterator` (V4h-3) its index-element pairs. A JSON value yields itself
and its unknown-key field, and any other operand keeps that iteration's
located unknown, `external_code` for an external value, else the operand's
own reason or `unsupported_semantic_form`, into which the operand escapes.
An escaped array, or one whose `Symbol.iterator` lookup may find project
code or an unknown, keeps its elements alongside a deferral at the iteration.
If an external call such as `files.toSorted()` receives the array, an external
iterator lookup gives `external_code` at a later `for … of` over `files`.
- **Array patterns** in declarations, parameters (rest parameters
  included) and assignments, nested in other array or object patterns, and
  in the head of a `for … of`. Elements are index-insensitive: every element
  of the pattern receives every element of the array, so a tuple's positions
  mix (`const [a, b] = [x, y]` gives `a` both `x` and `y`). A hole binds
  nothing; a nested pattern destructures each yield; an assignment target
  may be a member, which receives a store.
- **Defaults** reach their element unless every iterated value is an array
  literal that always defines the element's position: a leading ordinary
  element (before the literal's first hole or spread) written from an
  object or a literal, no `delete`, no `length` store and no escape, every
  other value stored into its elements the literal's own or an object or
  literal written there directly, and nothing stored under an unknown key.
  So `const [k = d] = [{ k: 1 }]` and `const [c = "help"] = ["run", ...rest]`
  never take the default, while a value read from a variable, a shorter
  literal, a position at or past a spread or an array passed to a built-in
  method applies it. A default at a guaranteed position stays out even
  when a later element or spread yields an unknown. An element whose value
  is `undefined` (`void 0`) binds the default instead, as does a key of
  any object pattern (`const { k = d } = { k: void 0 }` binds only `d`);
  wherever a default stands in front
  of an array pattern (a parameter, an element, a key), the pattern never
  iterates the known `undefined` the default replaces (GetIterator of it
  would throw, row 9) and iterates only what replaces it; a pattern with no
  default in front keeps the iteration's located unknown for it: `function f([id] = [7])`
  called with `void 0`, or `{ ids: [id] = [7] }` over `{ ids: void 0 }`,
  iterates only `[7]`;
  without a default it binds the `undefined`.
- **A member target** of any destructuring assignment (`[a, o.p] = …`,
  `({ k: o.p } = v)`, `[{ k: o.p }] = …`, `for (o.p of xs)`) is written
  only, never read first (an array rest's member included), and selecting
  it answers what is assigned, as for a `=` target. Object and array
  patterns follow one rule here and for defaults (O1).
- **Array rest** (`[a, ...rest]`) is a new `rest` array at the element whose
  elements are the yields.
- **Array spread** (`[...xs, y]`) adds the yields to the literal's elements
  beside its ordinary elements.
- **`for … of`** binds or assigns each yield to its head: a `const`, `let`
  or `var` name, an object or array pattern, or an assignment target (a
  name, a member or a pattern).
- **Still deferred:** `for await` (a deferral at the statement), the
  patterns of `for … in` and `catch` heads (row 4's interim deferral at the
  pattern), iteration through a project `Symbol.iterator` or
  `Symbol.asyncIterator`, generators, strings and every other non-array
  operand (the iteration's located unknown), a JSX child spread (`{...xs}`,
  its interim deferral), and `using`: a `using` or `await using` head of a
  `for … of` keeps the declaration's deferral, into which each yield
  escapes, as a `using` initializer does.
- The answers are the same at every target (`source_semantics`): ES2015
  lowers patterns and `for … of` over arrays to index loops.

[V4e-2 evidence](value-flow-v4e2-evidence.md) records the tests, the
answer differences and the corpus measurement.

`with` remains a whole-project unsupported-input failure in the binder.
There is no broad fallback removal, built-in purity summary or completion of V5.
Whole-universe collection and failure behavior remain; no performance improvement
is established. Types and erased syntax do not create runtime effects.

The default route uses the project service. `--direct` asks the same question
in the CLI process; text and JSON answers agree byte for byte. Each request
examines the whole searched universe and retains no semantic graph between
requests. This is an exploratory operation, not a cheap query to issue in a
loop. On the reference corpus (Command Center, 5,325 searched files) one
request can take a minute or more under load and peak near 7 GB of resident
memory. The [final Linux trials](flow-final-validation.md#value-flow) met
the 30 s warm goal with quiet starts, cooldowns and raised limits. Some
[loaded warm requests](value-flow-t30-9-evidence.md#warm-service) exceeded
60 s. After [budget review](value-flow-budget-evidence.md) the only budget
remains the shared process watchdog, with defaults of 120,000 ms
(`TSPARSE_QUERY_TIMEOUT_MS`) and 8,192 MiB (`TSPARSE_MAX_MEMORY_MB`).
Exceeding either limit fails the request (exit 1) and names the variable
to raise. Stop a running service first because it keeps its startup limits.
No count of nodes, edges or values stops a request.
Through the service the client waits 300 seconds or,
when longer, its own `TSPARSE_QUERY_TIMEOUT_MS` plus 15 seconds, so a raised
deadline lengthens the wait and a request over the deadline reports the
deadline failure (exit 1), not `transport.timeout`. Two gaps are accepted.
A service started with other limits runs the request under its own while
the client waits by its own; `--doctor` reports the difference. And time a
request waits behind others on the same service counts against the wait
([design](flow-design.md#the-clients-wait)). On a 16 GiB machine run one
value-flow request at a time across all services. Allow cleanup before
starting one on another service. The service sends the complete answer and ends
the reply before freeing the request’s solver, graph and facts. A request
queued behind it waits for that cleanup, which can take several seconds
on a large project. This wait precedes input validation and the new query’s
watchdog. The service then asks its release thread to return free pages to
the system. That trim can overlap the next request and delay allocation
briefly (about 0.1 s on the V8b corpus). Direct mode flushes the answer
and exits, letting the OS reclaim the heap.
See the [service design](flow-design.md#memory-after-a-served-request) and
[T30-4 measurements](value-flow-t30-4-evidence.md). Service and
direct answers are byte-identical, and a served answer follows edits to the
project like any other operation's. The request deadline and supersession apply
throughout the analysis.

**Huge pages on Linux (T30-1).** With glibc, every process clears a
`PR_SET_THP_DISABLE` it inherited (Command Center sets it on everything
it starts), and the client that starts a project service gives the
service `GLIBC_TUNABLES=glibc.malloc.hugetlb=1` unless the caller's
environment sets `GLIBC_TUNABLES`, which then passes on unchanged
(`src/allocator.rs`). Under the kernel's `madvise` mode, glibc then puts
the service's heap on transparent huge pages from its start. glibc reads
the variable only at program start, so a `--direct` request, and a
`--references-serve` a supervisor starts, run on small pages unless their
caller sets `GLIBC_TUNABLES=glibc.malloc.hugetlb=1`. Answers,
instructions and peak memory are the same either way.

On a quiet machine, T30-0 measured the tunable saving 2.70 to 4.29 s of
about 44 s on a direct corpus request. T30-1's interleaved measurement
shows the same effect: a third fewer dTLB misses and three fifths fewer
page faults with 2 MB pages. In a quiet spell, warm requests after a
service's first took 34.8 to 35.5 s against head's 38.1 to 39.1 s (the
first took 39.0 s). See the [final timing comparison](flow-final-validation.md#value-flow)
for the later build. `--doctor` reports what `/proc` shows of its own
process and, with `--project`, of a running service
([evidence](value-flow-t30-1-evidence.md)).

**Display caps (V8a).** `--limit N|all` bounds what an answer shows, as for every other capped
operation (`src/cli/delivery.rs`, `Display` and `Cap`, with the defaults in
`src/cli/registry.rs`): at most 200 results, 50 unknowns and 16 steps of each
path shown, and 50 candidates of an ambiguous selection. One `--limit N` sets
every list; `--limit all` shows everything; a value that is not a positive
number or `all` is a usage error (`usage.invalid_value`, exit 2). `-o` without
`--limit` writes the whole answer, and an explicit `--limit` also bounds what
`-o` receives.

A cut is a rendering decision only. It keeps the first items in the answer's
own order: results and unknowns by location, then kind, and a path's steps
from its start (the origin for `--sources`, the root for `--sinks`). The
outcome, `coverage` (status, universe, assumptions), the header's counts and
the exit code stay the whole answer's, so a cut `partial` answer still exits 1
and a cut `complete` one 0. Text marks a cut path with `  … N more steps` and
ends with one line per cut list, steps (counted across the paths shown), then
unknowns, then results:

```text
… 5 more results; see all with: tsparse --value-flow --project tsconfig.json --name value --sinks --limit all, or write them to a file with -o FILE
```

The command is the request as given with `--limit all` and without
`--direct`; it prints the whole answer in the same form. It names no
transport, as for every capped operation, so the service's output and a
direct load's stay byte-identical, and it runs through the service like any
request without `--direct`. To continue a `--direct` request (for example
when the service directory is unusable), add `--direct` to the printed
command. JSON adds the shared
`display` member only when something is cut, naming each cut list's `total`
and `returned` and the command as `next.argv`, and marks each cut path with
`omitted_steps`:

```json
"display": {"truncated": true, "next": {"argv": ["tsparse", "--value-flow", "--project", "tsconfig.json", "--name", "value", "--sinks", "--json", "--limit", "all"]}, "results": {"total": 205, "returned": 200}, "steps": {"total": 431, "returned": 412}}
```

There are no result filters: a filter could not narrow the analysis without
changing its answer, and the caps already bound the output. The unknown list
grows with the project; for a whole answer prefer `--json -o FILE`.

Complete answers exit 0. Partial, unselected and refused outcomes exit 1.
Usage, transport and internal failures exit 2. Selected text results, including
partial results, go to stdout or `-o`; unselected/refused text is a diagnostic
on stderr and leaves `-o` untouched. JSON outcomes go to stdout or `-o`;
JSON usage errors always go to stdout. `--pretty` requires `--json`.

Expectations are independently reviewed and source/emit grounded. The
dynamic oracle, `tools/value-flow-oracle.mjs`, executes the authored fixtures
in `fixtures/value-flow` in disposable copies ([V2](value-flow-v2-evidence.md),
[V3a](value-flow-v3a-evidence.md), [V3b](value-flow-v3b-evidence.md),
[V3e](value-flow-v3e-evidence.md), [V3g](value-flow-v3g-evidence.md),
[V3h](value-flow-v3h-evidence.md), [V3i](value-flow-v3i-evidence.md) and
[V3j](value-flow-v3j-evidence.md), [V3k](value-flow-v3k-evidence.md)
evidence; [V3c](value-flow-v3c-evidence.md) and
[V3d](value-flow-v3d-evidence.md) and [V3l](value-flow-v3l-evidence.md)
member roots are static-only);
`heap-fields` stores and reads tagged payloads through fields,
`array-elements` through array elements, `rest-parameters` through rest
arrays, `spread-arguments` through spread call arguments and
`tagged-templates` through tag parameters and returns, whose arrays it never
observes; `receivers` through method calls and lexical arrows; `accessors`
through getter reads, setter writes and returned callables. It identifies each observed
object by the authored literal that allocated it, never by its properties, and
checks that every origin observed at a named slot is reported, or excused by
that fixture's declared located unknown. These observations are lower bounds
on the executed paths: they prove neither completeness nor precision. Rows
observed only as untagged values, and static-only rows such as sinks, are
checked against the hand-reviewed projections alone. The rest of V3, C-V0,
V4–V8, Capability F and C-N1 remain incomplete; see
[V1 evidence](value-flow-v1-evidence.md) and the
[approved sequencing and acceptance policy](flow-acceptance-policy.md).

## Public auto-accessor storage (V3r)

Public auto-accessors (V3r) use distinct per-declaration backing storage on
actual initialized receivers. Exact undecorated instance/static keys participate
in initialization, later assignments, inherited and class `super` access; the
initializer bypasses inherited setters. TypeScript accessibility modifiers keep
the public runtime key. Downlevel transformed static redirectors use the declaring
class. ESNext can retain native accessors with dynamic receivers; with
`useDefineForClassFields: false`, initialized ordinary instance fields can force
transformation (named classes then use their class identity, anonymous ones keep
`this`). A receiver without that declaration's initialized backing storage stays
a located unsupported boundary. Declaration roots project existing values with
public keys and real owners, without constructing or invoking anything;
function-valued fields still refuse `--returns`. Backing names and synthesized
functions are never reported. Uninitialized storage has implicit undefined;
erased declarations remain erased. Same-class conflicts rejected by the loader keep their whole, located failure.
Admitted declarations whose spellings normalize to a conflicting public key are
located unsupported cases. A data definition on a replacement receiver that
already owns an accessor descriptor is also a located unsupported case; assignment
semantics still use that accessor. Backing reads/writes wait for actual initializer
arrivals; solver scheduling alone does not create a missing-brand unknown. Decorators, other symbol keys
and descriptor mutation remain deferred. This is the existing
flow-insensitive analysis, not execution-order or performance certification.

[V3r evidence](value-flow-v3r-evidence.md) records scoped validation and the
ESNext runtime-proof boundary. Full V3 and final Capability F gates remain open.


## Value-resolved element access keys (V3s)

`const key = "item"; box[key]` uses the same fields, descriptors, receivers
and class-super lookup as `box.item`, including stores and method calls.
An identifier or property-access key with exactly one string/number literal
origin uses that origin's exact shared spelling. A second origin widens it
permanently to dynamic, even when both origins spell the same key. Other
expressions are dynamic; the analysis does not evaluate constant expressions.
Syntax-known literal names retain their existing spelling rules.

Dynamic reads join public fields, array elements and unknown-key storage along
the lookup chain, invoke possible getters, and include `external_code` for the
built-in terminus. Dynamic writes feed the actual receiver's unknown-key storage
(and an array's elements), invoke possible setters/auto-accessors, and take
the standard `__proto__` setter, which stores the receiver's prototype links,
when their key may spell `__proto__`. Every exact read
also consults unknown-key storage, including implicit prototype reads during
construction and class heritage. Late keys, receivers, fields and links remain
live. Declaration roots project relevant existing unknown stores without execution.

Unknown-key destinations are `kind: "field", role: "unknown_key"`, with their
actual `owner` and no `key`. Text prints `field unknown_key of OWNER`; witnesses
use `unknown_key_store` / `unknown_key_load` with no key. This identity is distinct
from every exact name, including `"*"` and `""`. Existing known-key JSON stays
unchanged. Dynamic public lookup never exposes descriptor callables, internal
prototype links or generated private backing as data values.

Other symbol identities remain deferred. An uninitialized key makes its operation dynamic; an uninitialized receiver or super lookup base throws and adds no unknown (V4b, row 10). Unrepresentable literal names retain a located
`unrepresentable_identity` boundary and conservative access; resource/internal
failures remain failures. V3t extends the same key policy to public definitions below. See [V3s evidence](value-flow-v3s-evidence.md).

## Computed public member definitions (V3t)

Computed public object/class data, methods, getters/setters, fields and auto-accessors use these same key rules. Definitions retain their own storage and initialization semantics; they do not become assignments. Dynamic data uses unknown-key storage, while descriptor callables and generated backing stay separate. Brackets project solved readable storage (including later alias writes), and the interior selects the key expression. Selection creates no calls or construction; method/getter returns and setter/field refusal rules remain unchanged. Computed __proto__ definitions are ordinary keys; the noncomputed object prototype-initializer form sets the prototype links. Descriptor collisions keep every candidate and exchange one unknown with the colliding field, which stores onto the key also write; definitions that may target language-created nonconfigurable properties (class/function prototype, array length and legacy function properties) install nothing and keep that unknown at the field. Other symbol identities and decorators remain deferred (array destructuring is modeled, V4e-2).

Keys and values may arrive after reads or construction. A singleton key that gains another origin widens monotonically: earlier transfers remain and later accesses consult unknown-key storage. Instance initialization uses actual construction receivers, including base replacements; static definitions use the class. Generated backing identity belongs to its declaration. Retained TypeScript field and auto-accessor emission options, erasure and lexical this rules still apply.

See [V3t evidence](value-flow-v3t-evidence.md) for scoped checks. Full V3, C-V0, C-N1, Capability F and final performance/footprint gates remain open.


Selecting the `Symbol` receiver itself still reports an external value;
the intrinsic property's exemption does not make its constructor an examined value.
Library provenance alone is insufficient: the resolved declaration must belong
to the global value scope, including a valid global augmentation.

Well-known symbol keys (V3u): a read such as `Symbol.iterator` produces one
primitive `symbol` origin only when the identifier resolves to the configured
library's global Symbol declaration. Shadows, user ambient declarations,
constructor aliases, `Symbol()` and `Symbol.for()` gain no intrinsic admission.
The closed ECMA-262 2026 inventory has 15 symbols; proposal-only `Symbol.metadata`
is outside it. Singleton symbol-valued entity keys share existing field,
descriptor, initialization and declaration-root operations; mixed candidates
widen to the existing unknown-key behavior. Symbol fields and witness steps
carry `key_kind: "symbol"` beside a canonical `key` such as `Symbol.iterator`;
text displays `[Symbol.iterator]`. String keys retain their JSON shape and
quoted text display. Identity includes the discriminator. Symbol keys on arrays
are named fields, never elements. Explicit built-in symbol-member calls remain
external, including Function.prototype[Symbol.hasInstance]. Automatic iteration,
async iteration and disposal protocols and
later V phases remain staged. See `docs/value-flow-v3u-evidence.md` for proof limits.

Implicit `instanceof` (V3v) looks up `[Symbol.hasInstance]` through each RHS
value's existing property chain and calls authored hooks with that value as
`this` and the LHS as argument zero. Fields, inherited hooks, getters,
unknown-key stores and late candidates participate. Read lookup retains inherited alternatives even beside an own definition, which may not yet have executed; stores still stop at an own definition. The operator has its own
`computed` origin; hook returns are discarded, while payload transfers and
effects remain. Only the implicit Function.prototype built-in branch transfers
and escapes nothing. Explicit built-in reads/calls stay external. External RHS,
opaque bases and escaped receiver state retain uncertainty and LHS escapes.
Primitive RHS and noncallable hook candidates retain the existing conservative
uncertainty boundary; this is not boolean evaluation or a runtime validity check.
Selection creates no calls. Disposal, iteration,
async iteration and later V phases remain staged.


Implicit conversions (V3w) share ordinary property lookup and receiver-correct
calls for `[Symbol.toPrimitive]`, `valueOf` and `toString`. All three are invoked
conservatively; only `toPrimitive` receives one `computed` hint argument.
Untagged substitutions, non-mutating arithmetic/bitwise/shift/relational
operators, unary `+`, `-`, `~`, admitted element/public-definition keys and the
`in` left operand participate. Loose `==`/`!=` converts an operand only when
its opposite may hold a non-null/undefined primitive or an unknown, including
late arrivals. Effect-free object/object
and object/null/implicit-undefined controls do not convert. Primitive origins
invoke nothing; RegExp literals use ordinary object conversion hooks. Tagged substitutions retain identity;
strict equality, logical operators, `!`, `typeof` and `void` add no conversions.
Operators keep their computed origin. A known `void` result retains that public
origin but cannot enable loose-equality conversion, including through aliases
and returns. A logical assignment shares one key conversion and hint identity
between its separate load and store. Hook returns do not refine key identity:
singleton string/number/symbol eligibility and dynamic widening stay unchanged.
Built-in termini, external calls/escapes, getters and key operand effects remain
visible. Computed object-pattern keys convert as other computed keys do (V4e); array
destructuring converts no key (V4e-2), and other protocols remain staged. Product analysis executes no
input. Full V3 and final resource/performance gates remain open.

Compound/update assignments (V3x) read admitted bindings or public properties,
convert through the shared hooks and store computed values through ordinary
assignment. All arithmetic (including exponentiation), bitwise and shift
compounds and prefix/postfix `++`/`--` are admitted through erased wrappers.
Compound and prefix results are the stored computed value. Postfix returns a
separate computed old numeric origin; its stored new origin has role
`write_back` at the same operator location. No numeric value is inferred.
Hook returns and raw operands do not become results or setter arguments.
Flow-insensitive binding/field reads may retain both original and stored
candidates. One evaluated key shares one conversion/hint across load/store;
separate evaluations remain distinct. Getter/setter, super, auto-accessor,
unknown-key and external-store behavior uses existing owners. Async
iteration, disposal and other staged protocols remain deferred.

Primitive property reads (V3y) admit known strings, numbers, booleans, bigints
and well-known symbols through their standard wrapper prototypes and
Object.prototype. Matching built-ins remain external reads/calls with ordinary
argument/callback escapes and unknown returns. Absent exact names contribute
no origin; dynamic keys retain external uncertainty. String length and in-range
canonical integer indices produce computed values at the read, never the input
string origin; indices count UTF-16 units. Computed receivers use the union of
primitive wrappers, including possible string own values, without inferring a
literal spelling or primitive type. Text and symbol keys stay distinct and
singleton/dynamic eligibility is unchanged. Reads of known null/undefined (including void aliases) throw and add no unknown (V4b, row 9); primitive writes escape the stored value at the store (row 13).
No wrapper heap, built-in summaries or numeric/string evaluator is implied.

## Authored private members (V3ab)

Authored `#private` fields, methods, getters/setters and auto-accessors in admitted undecorated classes retain lexical declaring-class identity, including nested outer names and distinct instance/static receivers. Private access consults only installed private elements on the actual receiver; it does not search public prototypes. Base private state can belong to derived instances, while a derived constructor has no base static brand. Replacement receivers and late initialization use the existing construction and replay paths. Invalid brands and private accessor operations missing a getter/setter retain located unsupported uncertainty; external receivers retain their uncertainty.

Private elements are not ECMAScript public property keys: public exact/dynamic access, unknown-key storage and public copying cannot address or enumerate them. This is language behavior, not a feature deferral. Conservative escape reachability still includes private state and callables. TypeScript `private`/`protected` modifiers remain erased public names. Private brand tests (`#name in receiver`) evaluate the operand and produce computed boolean origins without a private read or key conversion; they do not evaluate boolean constants.

Private field sites and field witnesses add `key_kind: "private"` and `key_class` (the declaring class's source location) beside the exact `key` and actual storage `owner`. Text prints the private name and declaring location. String and symbol output shapes are unchanged. Declaration selection projects existing readable storage without construction, initialization or an accessor call. Class-created private method functions and getter return slots remain readable before construction; this grants no receiver brand. Methods/getters support `--returns`; fields/auto-accessors and setters retain their existing rejection rules. The graph remains flow-insensitive: initialized receiver alternatives and earlier/later stores join, and uncalled bodies are collected. This is not temporal brand checking or runtime execution.

V3ac admits `delete` as a computed result. A property reference evaluates its
base and computed key, including conservative key-conversion hooks, without
reading the deleted property or invoking its getter/setter. Parentheses and
erased assertions preserve references; comma, conditional and other value
operands evaluate normally. Optional references are admitted with conservative
branch joining: possible key/base effects remain, not an execution prediction.
Deletion never removes stored candidates or descriptors from this monotone may
graph. Known ordinary object/array/function/class and primitive receivers need
no property transfer, including non-configurable own names; no boolean result
is inferred. A nullish base throws a runtime TypeError and adds no unknown
(V4b); private/super deletion and binding references are located deferrals
whose value is their unknown. A receiver that may be external may be a Proxy:
its `deleteProperty` trap receives the key, so a key operand's string and
symbol values escape at the `delete`.
Declaration selection adds no calls or construction. Full V3 and later gates
remain open.

Optional delete chains guard only the receiver at each `?.`; a known nullish
`obj` short-circuits its continuation, and known nullish optional callees skip
dispatch. Parentheses end the chain; erased outer wrappers preserve the
deletion reference. A continuation whose base may be nullish throws at run
time and adds no unknown (V4b, row 9).


Ordinary object methods/getters/setters support `super` properties, including
lexical arrows. Lookup starts at Object.prototype, excluding the home's and
actual receiver's own fields. A moved method keeps its lexical home; calls and
stores use its invocation `this`. Known absent base keys are implicit undefined;
built-in members stay external. Computed keys, compound/update write-back and
receiver descriptors use the ordinary property rules. `super.__proto__` stores
set the actual receiver's prototype links, and a home's `__proto__` literal or
store changes its super lookup base. Escaped homes retain uncertainty; ordinary
function-valued properties acquire no method home.
Selection and `--returns` project existing values without invoking declarations.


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
Successful data stores record candidate own-data existence. A store that ran
before that own data existed is not run again (V4p-1), so it can miss the own
field it would then have written. These candidates do not prune
alternative inherited setters; explicit definitions retain their shadowing rule. Reserving a field for a read
does not define it; getter-only rejection waits for descriptor propagation.
Own data does not exempt a write that the storage classifier still defers,
including function `name`/`length` on constructor replacement receivers.
Nonconfigurable `lastIndex` redefinition remains an explicit boundary. Delete
keeps monotone storage and a computed result, without inferring success (strict
delete of `lastIndex` throws). Construction replacements, private stamping,
conversion hooks and escape traversal use the same object owners. No matcher,
method summary or intrinsic `RegExp` constructor is admitted; Promise remains V4.
