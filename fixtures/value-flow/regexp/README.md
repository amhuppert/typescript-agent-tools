Authored RegExp literal storage and class/private replacement evidence. Payload observations must receive actual origin credit, never an unknown excuse. The companion oracle test checks initial lastIndex, writable/non-enumerable/non-configurable descriptors, getter-only prototype rejection, explicit own overrides and monotone-delete runtime differences. No built-in result is predicted by the product.

Moved object methods and class constructor replacements also exercise `super`
data stores onto RegExp receivers. Their observed payloads require actual origin
credit; inherited prototype getters do not veto the receiver’s own data store.

Distinct continuation stores through both receivers retain both authored
origins in static queries. Runtime observations credit the continuation payload
itself; removing either continuation store fails the oracle.

An inherited setter exposes its receiver for a continuation store. The automatic
prototype’s candidate data branch must not hide that setter; the observed second
payload requires actual origin credit. Removing its store fails the oracle.
