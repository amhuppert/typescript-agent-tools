# Array patterns, array rest and spread, and `for … of` (V4e-2)

An authored runtime fixture for `tools/value-flow-oracle.mjs`: rows 4, 6
and 8 of docs/value-flow-uncertainty-design.md, the destructuring and
iteration rows of docs/flow-design.md Part V.

- Array patterns in a declaration (with a hole), a parameter and an
  assignment with a member target, nested array and object patterns, and an
  array pattern inside an object pattern. Elements are index-insensitive, so
  the static rows hold every element of the iterated array; execution
  observes one.
- A default runs only when the step gives `undefined`: `missing` is
  `fallback`; `present`, which the literal defines with an object literal,
  is the `present` literal.
- An array rest is a new array of the remaining elements; an array spread
  adds the operand's elements to the literal.
- `for … of` over an array with a plain, an object-pattern, an
  array-pattern and an assignment head; a tuple a function returns,
  destructured by its caller.
- `outside.js` returns an array holding the object `give` received; the
  iteration of that external value is a located unknown at the pattern.
