# External code and a located unknown (V2)

An authored runtime fixture for `tools/value-flow-oracle.mjs`. `outside.d.ts`
declares `echo`; `outside.js` is the runtime behind it, which returns its
argument. The analyzed universe is `main.ts` and the declaration file, so the
`sent` literal reaches `returned` through code the analysis does not examine.

The oracle observes `sent` at `returned` and requires either its origin among
the reported results or the declared unknown: `external_code` at
`echo(sent)`, with exactly the declared witness steps. A partial outcome or
any other unknown does not excuse the missing origin. `local` holds the `kept`
literal, which must still be reported although the answer is partial.

The partial outcomes and the one-step witness follow V1's documented
project-wide effect envelope (docs/value-flow.md). The step's label, `escape`,
was taken from the product's output after the first oracle run, because the
guide does not name it. `expected.json` says what changes when V3–V5 narrow
the envelope. `outside.js` is copied beside the emitted
program only; no analysis copy contains it.

Since V3a, the oracle identifies the object observed at `returned` by the
registration of the `sent` literal that allocated it, not by its `tag`. Its
tests change only `outside.js`, in disposable copies, so the analysed program
stays fixed. An alias, a changed or deleted `tag` and a throwing `tag` getter
still observe `sent`. A spread copy, or another `{tag: "sent"}` object made by
`echo`, is an unregistered object: an identity failure, never credited.
