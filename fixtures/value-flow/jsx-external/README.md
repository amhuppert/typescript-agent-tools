# JSX under an external automatic runtime (V4b-3, row 1)

The corpus's state: `jsx: react-jsx` with a runtime outside the program.
`ext.d.ts` declares `ext/jsx-runtime` ambiently; Node runs
`node_modules/ext/jsx-runtime.js`, which returns the props object's `data`.
The element is one external call: `rows` escapes in its props at the element,
whose value is the unknown located there, and the runtime's return of `rows`
is credited to that unknown.
