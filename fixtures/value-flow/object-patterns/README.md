# Object patterns, object rest and object spread (V4e-1)

An authored runtime fixture for `tools/value-flow-oracle.mjs`: rows 4 and 6
of docs/value-flow-uncertainty-design.md, the property-read, object-literal
and destructuring rows of docs/flow-design.md Part V.

- Pattern elements read their keys on the matched value, getters invoked:
  shorthand, renamed, nested, computed and getter keys in a declaration, a
  parameter pattern, and an assignment pattern with a member target.
- A default runs only when the read gives `undefined`: `missing` is
  `fallback`; `present`, which the matched literal defines, is `kept`.
- Object rest holds the other own properties, a getter's value included,
  and never the named key (`noSecret` is `undefined`).
- Object spread defines own data, so an own `"__proto__"` key is a field and
  the copy still inherits `Object.prototype` (`viaInherited` is
  `undefined`, P42).
- `outside.js` stores the object it holds into the escaped `escaped`, which a
  spread copy and a rest copy then hold under `added` (P39), credited to the
  unknown at `store(escaped)`.
