# V1 authored runtime fixture

`expected.json` was authored from runtime semantics before implementation.
Objects carry origin tags; observation slots are bare identifier bindings.
No project input is executed in V1.

Assignments accumulate possible identities; `===` computes a new value and
never transfers its operands. Type wrappers erase. Imports address live
bindings. The identity function intentionally has two callers: V1 requires
each caller's own origin, while V6 will require matched-return precision.
Uninitialized bindings and missing returns contribute no implicit undefined
origin. The in-project call to `usedExport` enables the closed-project rule.

## V2 dynamic oracle

`observations.json` names the slots `tools/value-flow-oracle.mjs` observes
(docs/value-flow-v2-evidence.md): the top-level `const`, the `let` before and
after its reassignment, the live import, the erased wrapper, the conditional,
both identity-wrapper results and the exported function's result. Each slot
lists the tags the program must hold there. The oracle executes a disposable
copy with `/*@slot name*/` comments, `observe("name", identifier); // @observe`
lines and, since V3a (docs/value-flow-v3a-evidence.md), each tagged literal
wrapped in a call that registers the object it allocates. A tag is only the
literal's label: an observed object is identified by that registration. The
oracle analyzes a copy without the lines and wrappers. The files above,
including `expected.json`, stay byte-identical; `tests/value_flow_basics.rs`
reads them uninstrumented. The `basis` of `expected.json` dates from V1, so its
"V2 dynamic certification pending" is the status when it was written. The parameter at `main.ts:8:19`, `computed`, `empty`,
`absentReturn`, the sinks of `first` and the returns of `identity` remain
static controls.
