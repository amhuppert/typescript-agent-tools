# JSX under the classic factory (V4b-3, row 1)

An authored runtime fixture for `tools/value-flow-oracle.mjs`. Under `jsx:
react` with `jsxFactory: "h"` and `jsxFragmentFactory: "Frag"`, the pinned
emitter writes `h(Panel, { data: rows })`, `h("div", { id: rows })` and
`h(Frag, null, child)`. Node runs that emit, so each of `h`'s parameters is
observed with what the element passes in that position.

`expected.json` was authored from that emit: `named` holds the tag (only an
object tag is observed, as a function or a string has no authored origin), and
`passed`, `first` and the element's value hold the props field, the first child
and `h`'s result.
