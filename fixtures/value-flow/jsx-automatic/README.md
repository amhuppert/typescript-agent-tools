# JSX under a project automatic runtime (V4b-3, row 1; P36, P40)

Under `jsx: react-jsx` with `jsxImportSource: "projrt"`, which `paths` maps
to `rt-index.ts` and `rt-jsx-runtime.ts`, the pinned emitter imports `jsx`,
`jsxs` and `Fragment` from `projrt/jsx-runtime`, and `createElement` from
`projrt` for the element with a key after a spread. Node resolves the bare
specifiers through `node_modules/projrt`, which re-exports the emitted
project modules, so the project functions receive the arguments.
`classic.tsx` overrides the runtime with `@jsxRuntime classic` and `@jsx h`.

A field read of an array that holds `a` and `b` yields either (`staticFirst`),
so both are origins; at run time it is `a`.
