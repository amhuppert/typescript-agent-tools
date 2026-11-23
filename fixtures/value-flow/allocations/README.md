# Repeated allocations at one site (V3a)

An authored runtime fixture for `tools/value-flow-oracle.mjs`
(docs/value-flow-v3a-evidence.md). `make` returns the one `{tag: "made"}`
literal, and its two calls allocate two distinct objects at that site.

The oracle registers each object by identity when the literal is evaluated,
with the site and its ordinal there, and never reads `tag`. `first` holds
allocation 1, `second` allocation 2, `alias` the same object as `first`, and
`latest` both in turn. Each compares as the one `made` origin, as the design
specifies: an origin is a source site, however many times it runs.

`expected.json` was written from ECMAScript call, return and object-literal
semantics before any oracle or product run on this fixture. With two callers
and no export, every answer is complete. The `--returns` row for `make` is a
static-only case: no binding holds its operand to observe.
