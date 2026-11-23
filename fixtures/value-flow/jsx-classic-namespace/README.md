# JSX through reactNamespace and per-file pragmas (V4b-3, row 1)

Under `jsx: react` with `reactNamespace: "R"`, the pinned emitter writes
`R.createElement(Panel, null)` and `R.createElement(R.Fragment, null, child)`;
`pragma.tsx`'s `@jsx h` makes its element `h(Other, { data: rows })`, and
`source.tsx`'s `@jsxImportSource projrt` makes its element
`_jsx(Other, { data: sourced })` from `projrt/jsx-runtime`, which `paths` maps
to `rt-jsx-runtime.ts` (and `node_modules/projrt`, for Node, re-exports).
`React.Fragment` is a distinct object that no element passes.

The pragma files hold no tagged origin or observation: the oracle inserts its
recorder import as the first line of a file that uses one, which would move
the pragma out of the file's leading comments.
