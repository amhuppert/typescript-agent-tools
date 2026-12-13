# Ordinary tagged-template calls (V3i)

An authored runtime fixture for `tools/value-flow-oracle.mjs` and
`tests/value_flow_tagged_templates.rs` (docs/value-flow-v3i-evidence.md). It
is an explicit ES module (`export {}`), so the recorder import added to its
execution copy cannot change its module mode.

Each case calls an ordinary function as a template tag and reads back what
it received or returned: two substitutions bound to fixed parameters and the
second returned; two substitutions past the strings parameter, read from the
rest array and from the rest array the tag returns; one substitution passed
through an alias and through a binding reassigned between two functions,
whose call's value is the tag's return; the strings array, its `raw` array
and their first elements at a site whose only piece has an invalid escape
(run twice through `render`) and at a valid site; and the raw array spread
into another call. The registered `{tag: "NAME"}` payloads are observed as
objects, which shows that a substitution reaches the tag unchanged rather
than converted to a string. The template arrays are never observed; the
oracle registers only the payloads, so the array and string-piece rows are
static-only or observed only as primitives (`undefined` for the invalid
cooked piece, `string` otherwise).

`expected.json` was written from ECMAScript EvaluateCall,
ArgumentListEvaluation, GetTemplateObject, FunctionDeclarationInstantiation,
property, assignment and return semantics and design Part V's rule for
tagged templates, before any product or oracle run on this fixture: one
`template_strings` and one `template_raw` array per site, at the template's
backticks and shared by its executions, the raw array under the strings
array's `raw` field, one `computed` origin per literal piece in both arrays'
elements except an invalid escape's cooked element, and the substitutions
as arguments 2 onward. The static answers permit more than one execution
observes: `collected` and `gathered` report both rest elements, `leftSeen`
and `rightSeen` both report `shared` because `handler` may hold either
function, and `pieces`, called at two sites, reports both sites' arrays for
its parameter, its returns and its `raw` read; observations are lower
bounds. Nothing is exported, external or deferred, so every answer is
complete. Negative boundaries (external and non-function tags, optional
chains, deferred and nested untagged substitutions, escapes, and the
untagged and type controls) are static Rust fixtures in
`tests/value_flow_tagged_templates.rs`.
