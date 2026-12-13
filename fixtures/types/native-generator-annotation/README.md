# Annotated generator signatures

`matrix.json` selects independent public type requests, one Rust test per
(name, profile) row. As in `native-async-annotation`, most rows use a comma
expression that forces the left expression's signature check but returns
literal `1`, so the public summary cannot supply the annotation's
dependencies. `value-sync` and `value-async` query the generator function
itself. Undefined names in generator bodies show that bodies stay deferred.

Profiles:

| Profile | Inputs | Purpose |
| --- | --- | --- |
| `lib` | `lib: ["es2018"]` | Healthy `Generator`/`AsyncGenerator` globals; failed relations whose diagnostic displays a merged lib global such as `Promise` |
| `loose-functions` | `lib` plus `strictFunctionTypes: false` | The other half of the `async-function-variance` pair |
| `nocheck` | `lib` plus `noCheck` | The demanded check under `noCheck` |
| `protocol` | `noLib`, `globals.d.ts`, `protocol.d.ts`, `iterable.d.ts`, `iterable-iterator.d.ts`, `generator.d.ts` | The same globals as small declarations |
| `no-iterable` | `protocol` without `iterable.d.ts` | A for-await whose sync lookup runs without an error node |
| `no-generator` | `protocol` without `generator.d.ts` | The `IterableIterator`/`AsyncIterableIterator` fallback |
| `none` | `protocol` without `generator.d.ts` and `iterable-iterator.d.ts` | The checked lookup and `emptyObjectType` |
| `nolib` | `noLib`, `globals.d.ts` | A local iterator annotation with no iteration globals; `void` annotations, which must stop before any global lookup |

`protocol.d.ts` maps `Symbol.iterator` and `Symbol.asyncIterator` to the string
keys `iter` and `asyncIter`, as `native-iteration-protocol` does.

`expected-types.json` holds fresh TypeScript 7.0.2 compiler captures from
`tools/type-native-generator-annotation-oracle.test.mjs` (raw captures go to
`.cc/temp/n-gen/native`). `product-failures.json` applies the existing
admission policy: a consumed checked global is recovery, so the three rows
that reach the checked `IterableIterator` lookup fail with that global's cause.
`tests/type_generator_annotation.rs` runs every row through `Project::type_of`.
