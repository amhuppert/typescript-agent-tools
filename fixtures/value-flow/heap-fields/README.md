# Plain-object data fields (V3b)

An authored runtime fixture for `tools/value-flow-oracle.mjs` and
`tests/value_flow_heap.rs` (docs/value-flow-v3b-evidence.md). It is an explicit
ES module (`export {}`), so the recorder import added to its execution copy
cannot change its module mode.

Each case stores a registered `{tag: "NAME"}` payload into a field of a plain
object literal and reads it back: through an alias, from two objects with the
same key, through a read written before its store, through a parameter, through
alternative and conditional receivers, through a nested and a self-referencing
object, through logical assignments, a shorthand property, the supported exact
name spellings, a field that holds a called function, and one allocation site
called twice. The containers are never observed; the oracle registers only the
tagged payloads.

`expected.json` was written from ECMAScript property, assignment and call
semantics, the per-site origin and `(origin, key)` field rules of design Part V,
and the runtime keys of the literal names, before any product or oracle run on
this fixture. Fields are flow-insensitive, so several static answers hold more
origins than one execution observes (`lateRead`, `fromPut`, `viaFirst`,
`fromChosen`, `unwrapA`, ...): observations are lower bounds. No read uses an
`Object.prototype` key and nothing is exported, external or deferred, so every
answer is complete. Negative boundaries (built-in keys, external and deferred
receivers, dynamic keys, exports and escapes) are static Rust fixtures in
`tests/value_flow_heap.rs`.
