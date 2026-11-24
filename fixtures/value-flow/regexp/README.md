Authored RegExp literal storage and class/private replacement evidence. Payload observations must receive actual origin credit, never an unknown excuse. The companion oracle test checks initial lastIndex, writable/non-enumerable/non-configurable descriptors, getter-only prototype rejection, explicit own overrides and monotone-delete runtime differences. No built-in result is predicted by the product.

Moved object methods and class constructor replacements also exercise `super`
data stores onto RegExp receivers. Their observed payloads require actual origin
credit; inherited prototype getters do not veto the receiver’s own data store.

V4p-1 removed the continuation stores `movedRe.source = continuation` and
`classRe.flags = continuation`: a store that ran before the `super` store gave
its receiver own data under the key is not run again (the own-data cutoff of a
store, under adopted simplifying assumption 2).

An inherited setter exposes its receiver for a continuation store. The automatic
prototype’s candidate data branch must not hide that setter; the observed second
payload requires actual origin credit. Removing its store fails the oracle.
