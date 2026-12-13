# Array and rest-array spread arguments (V3h)

An authored runtime fixture for `tools/value-flow-oracle.mjs` and
`tests/value_flow_spread_arguments.rs` (docs/value-flow-v3h-evidence.md). It
is an explicit ES module (`export {}`), so the recorder import added to its
execution copy cannot change its module mode.

Each case passes registered `{tag: "NAME"}` payloads to an ordinary call
through spread arguments and reads them back from the parameters: an exact
argument before a spread, a spread's element and the arguments after it; an
argument after an empty spread; spreads into a fixed parameter and a rest
array, alone, twice and between ordinary arguments; an aliased array, an
array a function returns, a rest array forwarded to another call, and an
element stored after the call's text but before it runs; a callee that holds
either of two functions, and a callback loaded from an array and called
optionally, whose result is read. The arrays are never observed; the oracle
registers only the tagged payloads. Tuple annotations keep the program free
of spread type errors; types never decide the answers.

`expected.json` was written from ECMAScript ArgumentListEvaluation,
FunctionDeclarationInstantiation, call, property, assignment and return
semantics and design Part V's rule for spread arguments, before any product
or oracle run on this fixture: a spread yields its array's one
index-insensitive elements slot, never the array; arguments before the first
spread keep their exact position; and a spread's elements and every later
argument may reach each parameter from the count of ordinary arguments
before them on, plus the rest elements, because lengths are not tracked. The
static answers therefore permit more than one execution observes: `atOne`
through `atThree` report every later candidate, `rightValue` reports `after`
although the empty spread leaves it undefined at run time, `fixed`, `extra`
and the element reads of `split`'s returned rest array merge both calls, and
`leftSeen` and `rightSeen` both report `chosen`; observations are lower
bounds. Nothing is exported, external or deferred, so every answer is
complete. Negative boundaries (containers never passed, values past the
fixed parameters of a function without a rest, strings, objects and external
values iterated, array-literal and `new` spreads) are static Rust fixtures in
`tests/value_flow_spread_arguments.rs`.
