# Array literals and their elements (V3e)

An authored runtime fixture for `tools/value-flow-oracle.mjs` and
`tests/value_flow_arrays.rs` (docs/value-flow-v3e-evidence.md). It is an
explicit ES module (`export {}`), so the recorder import added to its execution
copy cannot change its module mode.

Each case stores a registered `{tag: "NAME"}` payload into an array and reads
it back: through an alias and a later numeric store, from two arrays, past
holes, from an empty array filled later, through a nested array and an object
held in an array, through a parameter, as a function called through elements,
and beside named own fields (`extra`, `"01"`) that stay separate from the
elements. `counted.length` is a computed number. The arrays are never
observed; the oracle registers only the tagged payloads.

`expected.json` was written from ECMAScript ArrayAccumulation, property,
assignment and call semantics and design Part V's one index-insensitive
elements slot per allocation, before any product or oracle run on this
fixture. Index insensitivity permits more static origins than one execution
observes: `readFirst` and `readSecond` report both `first` and `second`, and
`atZero` and `atOne` both `zeroth` and `oneth`; observations are lower bounds.
No read uses a built-in key and nothing is exported, external or deferred, so
every answer is complete. Negative boundaries (built-in keys, `length` writes,
spreads, patterns, dynamic keys, exports and escapes) are static Rust fixtures
in `tests/value_flow_arrays.rs`.
