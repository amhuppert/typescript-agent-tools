# Built-in array method summaries and `Array.from` (V4h-3)

An authored runtime fixture for `tools/value-flow-oracle.mjs`: the built-in
method summaries of docs/flow-design.md Part V that V4h-3 adds, for
receivers that are arrays the project created, and `Array.from` of a project
`Set`, `Map`, array or iterator.

- `sort` with a comparator (two elements) and `reverse` return the receiver.
- `at`, `shift`, `pop` and `findLast` return an element; `findIndex` and
  `findLastIndex` call their callbacks with elements.
- `unshift` and `splice` store their items; `splice` returns the removed
  elements. Removal is not modeled, so the static rows of the spliced array
  and of the removed elements hold both objects; execution observes one.
- A `pop` empties an array, so an array pattern's default applies.
- `reduce` with and without `initialValue`.
- `entries` yields pairs of an index and an element.
- `Array.from` of a `Set`, a `Map`, an array and a Map's `values()`; with a
  `mapFn` returning another object for a `Map`, an array and an iterator
  (the array holds only the returns); and with `mapFn` and `thisArg` for a
  `Set`.
