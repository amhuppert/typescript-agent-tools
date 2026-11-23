# JSX factory heads, a `__proto__` attribute and a bare `@` (V4b-3, row 1)

The pinned emitter prints a factory entity's head as written: under
`jsxFactory: "this.h"` an element in a method is `this.h(...)`, and
`derived.tsx`'s `@jsx super.h` makes its element `super.h(...)`. `proto.tsx`'s
element passes `{ __proto__: protoHolder }`, which sets the props object's
prototype, so `props.x` is `protoHolder.x`. `bare.tsx`'s `@ @jsx h` is still
the `@jsx` pragma. The pragma files hold no tagged origin or observation.

`h` is shared by `proto.tsx` and `bare.tsx`, so `fromBare` and `inherited` may
hold `protoPayload` statically; at run time `<span />` passes `null` props and
`fromBare` is `undefined`.

The second review added `supercall.tsx` (`@jsx super`, a call of the base
constructor), `newtarget.tsx` (`@jsx new.target.h`), `meta.tsx` (`@jsxFrag
import.meta`, a host value as the tag) and `dotted.tsx` (`@jsxİmportSource
projrt`, which the compiler reads as `@jsximportsource`; Node resolves
`projrt/jsx-runtime` through `node_modules/projrt`). `meta.tsx` also holds an element: the compiler elides
the factory's import from a file whose only JSX is fragments.
