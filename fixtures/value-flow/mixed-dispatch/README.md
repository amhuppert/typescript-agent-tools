# Interface-typed mixed dispatch

`pick(flag).write(item)` receives an ordinary structural object or a declared
class instance. Both calls execute with the original payload. Their methods
store through `this` and return the stored value. A separately allocated
same-interface `Idle` instance never flows to `pick`.

The pinned-emitter oracle observes the two results and two receiver fields;
all four must credit the authored payload allocation, with no unknown excuse.
The Rust final-query test additionally proves parameter entry, actual receiver
inclusion (the shared call joins both flowing receiver alternatives), argument witnesses, and the absence of the idle parameter from proven
sources/sinks. This is evidence of existing dispatch, not new runtime support.
