# Built-in array method summaries (V4h-1)

An authored runtime fixture for `tools/value-flow-oracle.mjs`: the built-in
method summaries of docs/flow-design.md Part V for receivers that are arrays
the project created.

- `push` with an ordinary and a spread argument, and in a loop; elements are
  index-insensitive, so the static row of `pushed[1]` holds both pushed
  objects and execution observes one.
- `map` with an arrow, a function reference that reads its element and its
  receiver, and a method reference with `thisArg`, whose `this` is the
  `thisArg`.
- `filter`, `find`, `forEach`, `some`, `every`, `flatMap`, `slice`, `flat`
  and a `filter`-`map` chain.
- `includes`, `indexOf` and `join` carry nothing and let nothing escape.
- `outside.js`'s `ident` as a callback is external code: the element it
  returns is credited to the unknown at the call.
