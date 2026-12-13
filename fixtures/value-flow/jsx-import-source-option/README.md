# A jsxImportSource option under jsx: react (V4b-3, row 1; P40)

`jsxImportSource` forces the automatic runtime even under `jsx: react`: the
pinned emitter writes `_jsx(Panel, { data: rows })` from `projrt/jsx-runtime`,
which `paths` maps to `rt-jsx-runtime.ts`.
