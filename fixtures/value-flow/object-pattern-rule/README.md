# One rule for object and array patterns (O1)

An authored runtime fixture for `tools/value-flow-oracle.mjs`: rows 4 and 6
of docs/value-flow-uncertainty-design.md under O1, which closed V4e-2's
obligation 4 by giving plain object patterns the rule array patterns already
had.

- A member target of an object destructuring assignment (`({k: holder.p} =
  v)`, an element access, a setter) is written only; selecting the target
  answers what is assigned.
- A key whose value is `undefined` (`void 0`) binds its default, never the
  `undefined`, in a declaration, a parameter, an assignment, a shorthand
  and a nested pattern; a key that may also hold an object binds both.
