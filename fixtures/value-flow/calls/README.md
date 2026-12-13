# Direct call parameters and returns (V2)

An authored runtime fixture for `tools/value-flow-oracle.mjs`. `relay` spans
several lines so its parameters, a local, a computed value and its return can
be observed inside the body without rewriting basics' one-line function. Its
one caller passes two tagged objects and omits the third argument.

`expected.json` was authored from ECMAScript call semantics before any oracle
or product run on this fixture: argument *i* initializes parameter *i*, so
`input` holds only `request` and `spare` only `backup`; the omitted argument
leaves `absent` implicitly `undefined`, which contributes no origin; `===`
computes a new value; the return passes `kept` to `relayed`. With one caller
and no export, every answer is complete.

`observations.json` gives each slot's runtime requirement: the tags it must
hold, or the untagged `undefined` and `boolean` that need no origin. The
`relay.returns` slot is the `--returns` root of `relay`, observed on the
operand of its only `return`.
