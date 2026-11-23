# Ordinary rest-parameter arrays (V3g)

An authored runtime fixture for `tools/value-flow-oracle.mjs` and
`tests/value_flow_rest_parameters.rs` (docs/value-flow-v3g-evidence.md). It is
an explicit ES module (`export {}`), so the recorder import added to its
execution copy cannot change its module mode.

Each case passes registered `{tag: "NAME"}` payloads to a function with a
trailing rest parameter and reads them back: a fixed argument through its
parameter and extra ones through the rest array, from inside the function and
from its returned array, with a call that passes no extra argument; two calls
of one function and a same-named parameter of another; after an erased `this`
parameter and a defaulted fixed parameter; from an arrow and a function
expression; after the rest binding is reassigned; through a rest array passed
as another call's extra argument; and as a callback held in a rest array and
called through it. The rest arrays are never observed; the oracle registers
only the tagged payloads.

`expected.json` was written from ECMAScript FunctionDeclarationInstantiation,
call, property, assignment and return semantics and design Part V's one `rest`
origin per function, which owns one index-insensitive elements slot, before
any product or oracle run on this fixture. The origin is context-insensitive,
so the static answers permit more than one execution observes: `extra`,
`fromAll`, `fromOne` and `fromTwo` report every payload any call stored,
`swapped` both arrays its binding may hold, and `deep` both elements of
`wrap`'s array, `nested` and the array itself; observations are lower bounds.
`all` is a static-only row: the container is its rest origin, never a payload.
Nothing is exported, external or deferred, so every answer is complete.
Negative boundaries (uncalled exports, escapes, rest patterns, spread calls,
invalid rest forms, other function kinds, built-in keys) are static Rust
fixtures in `tests/value_flow_rest_parameters.rs`.
