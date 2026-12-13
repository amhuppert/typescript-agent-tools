# Async return is thenable resolution (V4c)

An authored runtime fixture for `tools/value-flow-oracle.mjs`, the thenable
resolution half of the resolution row (docs/flow-design.md Part V; rows 2
and 3 of docs/value-flow-uncertainty-design.md). Its companion `async-await`
awaits the same kind of promise `p` and observes `original`.

- `return p` in an async function reads `p`'s own `then` and calls it, so
  `fromReturn` is `replacement` (P19).
- `await thenable` calls the object's own `then`, so `fromThenable` is
  `value`.
- `return species`, a promise whose `constructor` is the project object
  `ctor`, lets the built-in `then` run SpeciesConstructor: the
  `Symbol.species` getter on `ctor`'s prototype receives `ctor` as `this`
  (P31), observed through `seen`.
- `outside.js` defines `then` on the escaped `o`, so `return o` and `await o`
  both resolve to the `secret` it holds (P39).
- `replaced`, a promise whose prototype a `__proto__` store replaced, has
  `Object` as its `constructor`, so `await` calls the new prototype's `then`
  (`swapped`).
- `copy`, an object spread of `thenable`, holds the copied `then`, which
  `await` calls (`value`).

Each resolution may run code the analysis does not run, so each answer is
partial with the deferral at its `return` or `await`, which credits the
observed tag. `expected.json` was authored from those rules; its witness
paths are the declared unknowns of `observations.json`.
