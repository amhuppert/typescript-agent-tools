# Receiver payloads

This authored program checks ordinary methods, a method rebound to another
object, unrelated same-named methods, returned nested arrow captures, an
ordinary function-valued field, a nested ordinary function and a member tag.
The oracle observes only the three `{tag: "NAME"}` payload allocations.
`observations.json` states runtime outcomes; `expected.json` independently
states the static inclusion solution, including the shared method's merged
receivers. Both were written before running this fixture through the product.

Free/global/boxed `this`, classes, accessors, `super`, async/generators and
dynamic keys are static-only staged controls in `tests/value_flow_receivers.rs`.
This fixture does not execute arbitrary project inputs or certify full V3/F.
