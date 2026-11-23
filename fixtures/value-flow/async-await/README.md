# Await is PromiseResolve (V4c)

An authored runtime fixture for `tools/value-flow-oracle.mjs`, the
PromiseResolve half of the resolution row (docs/flow-design.md Part V; row 2
of docs/value-flow-uncertainty-design.md). Its companion `async-return` uses
the same promise `p` under an async `return`.

`p` is `make()`'s promise with an own `then` and the built-in `constructor`.
`await p` takes the promise's own resolution without reading `then` (P19), so
`awaited` and `fromAwait` hold `original`; the own `then`, which would supply
`replacement`, never runs. `return g()` in an async function and `await h()`
of a plain function's returned promise both resolve to `inner`, and `await`
of a plain object is that object. `gt`'s prototype has a `then` getter that
receives `gt` as `this` and returns undefined, so `gt` is no thenable and
resolves to itself.

`expected.json` was authored from those ECMAScript rules before any product
run on this fixture. Nothing escapes, so every answer is complete.
