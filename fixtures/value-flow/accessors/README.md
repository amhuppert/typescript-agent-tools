# Accessor payloads

Authored runtime proof for own getter reads, setter writes, their assignment
value, returned lexical arrows and ordinary callbacks, a setter-only read and
an unrelated same-key getter. Only two payload allocations are observed.
`observations.json` states runtime outcomes; `expected.json` states the static
inclusion overapproximation. Both precede product execution. This fixture does
not execute arbitrary project code or certify full V3 or Capability F.

V3l adds three **static-only** selection rows to `expected.json`: the catalog
getter name and paired setter anchor both project the getter's merged
first/second payloads; the setter-only declaration has no read origin. They
observe no new runtime slot and extend neither execution nor instrumentation.
