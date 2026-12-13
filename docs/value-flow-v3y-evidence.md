# V3y: primitive property reads

Implemented above accepted V3x tree `317a4c74c6ec76cd6a6d2cb0d95db08b6da970ae`.
Engine format/lint and the sole independent blocking review remain final gates;
no review acceptance is claimed. Accumulated work is preserved. No commit,
merge, release, additional agent, evaluator dependency or performance campaign.

## Ownership and representation

`value_flow/facts.rs` extends the existing member/terminus owner with ToObject
and StringGetOwnProperty classification. The graph retains literal primitive
kind and string UTF-16 length; `Graph::primitive` remains authoritative for
computed/symbol/literal versus RegExp/unknown identity. Known-nullish metadata
(including aliased void) excludes boxing without creating an undefined origin
or changing equality gating. The solver consumes own/external classification
through its existing per-location computed and per-property terminus identities.
InstanceofOperator retains its object-required receiver marker: its implicit
GetMethod cannot box a primitive, while an explicit hasInstance read can.
It contains no key, wrapper-inventory or string-index policy.

The scanner's already-decoded Text/Utf16 projection supplies string length;
no string is reconstructed, no replacement character is emitted. Exact string
indices reuse the number spelling owner, then require a non-negative integer
below the UTF-16 length. This is StringGetOwnProperty, not the wider array
numeric-name abstraction. Computed receivers use all five wrapper possibilities
and possible string own properties (string length is less than 2^53). Exact
missing names contribute nothing; dynamic reads can include computed own values
and external uncertainty. Calls remain external, with ordinary payload/callback
escapes and returned unknowns. No primitive receiver enters authored callback
`this` as a proven identity.

## Standard and pinned-library inventory

Edition: **ECMA-262 2026, 17th edition**, including normative-optional legacy
methods formerly in Annex B. Prototype sections: String §22.1.3, Number §21.1.3,
Boolean §20.3.3, BigInt §21.2.3, Symbol §20.4.3; shared Object §20.1.3.
Reference: <https://tc39.es/ecma262/2026/>. Tables in `facts.rs` are the closed
standard key inventory; `primitive_wrapper_inventory_matches_pinned_library`
compares the loader's TypeScript **7.0.2 lib.esnext closure** against exact sets.

| Prototype | Own text keys (in addition to constructor) | Own symbol keys |
| --- | --- | --- |
| String | at, charAt, charCodeAt, codePointAt, concat, endsWith, includes, indexOf, isWellFormed, lastIndexOf, localeCompare, match, matchAll, normalize, padEnd, padStart, repeat, replace, replaceAll, search, slice, split, startsWith, substring, toLocaleLowerCase, toLocaleUpperCase, toLowerCase, toString, toUpperCase, toWellFormed, trim, trimEnd, trimStart, valueOf; legacy anchor, big, blink, bold, fixed, fontcolor, fontsize, italics, link, small, strike, sub, substr, sup, trimLeft, trimRight | iterator |
| Number | toExponential, toFixed, toLocaleString, toPrecision, toString, valueOf | none |
| Boolean | toString, valueOf | none |
| BigInt | toLocaleString, toString, valueOf | toStringTag |
| Symbol | description, toString, valueOf | toPrimitive, toStringTag |

String's own `length` and numeric index signature are language-defined computed
values; String.prototype's empty-string length does not replace an actual
string's own length. Every wrapper also consults the existing Object.prototype
table. The library inherits `constructor` from Object and Boolean's `toString`
rather than redeclaring them; the guard records those exact exceptions.
Overloads/Intl refinements add signatures to the same keys. No proposal-only
member occurs on these five interfaces in this pinned closure. The separately
inventoried **SymbolConstructor.metadata** remains deferred (decorators proposal),
not a standard well-known symbol or a new Symbol.prototype member. Promise,
RegExp and other protocol tables remain later obligations.

## Behavior and runtime evidence

Eleven focused tests in `tests/value_flow_primitives.rs` cover each wrapper,
Object fallback, absent names, text/symbol separation, dynamic and singleton
aliases, computed unions, late mixed object/primitive/nullish/RegExp candidates,
primitive write effects, external calls and callback/payload escapes. Known
strings cover empty/boundary/out-of-range, fractional/negative/noncanonical and
nonfinite keys, numeric literal spellings, CRLF template normalization, decoded
escapes, astral pairs, lone surrogates and combining characters. Unrepresentable
keys keep their identity boundary and dynamic uncertainty. Sources/Sinks,
computed read locations and initialization witnesses, repeated queries, closing
bracket selection, and representative library/direct/service JSON parity pass.

Existing key eligibility is preserved: a signed expression such as `-0` is
still dynamic, although the runtime observation confirms its property key is
`"0"`. The textual key `"-0"` is exactly absent. An unbound `undefined` identifier
keeps its existing external boundary; known null/void aliases remain unboxable.
Primitive-only admitted reads lose the generic unsupported boundary; independent
write/conversion/external effects remain visible.

The small authored fixture added to `tools/value-flow-oracle.test.mjs` is emitted
by pinned TypeScript 7.0.2 and executed only in the test harness. It observes
string lengths, canonical/noncanonical numeric names and UTF-16 code units
(including 0xD83D/0xDE00 and lone 0xD800), plus symbol/text separation.
Its noLib emit has only TS2318 missing-global diagnostics. These observations
substantiate own-property behavior, **not** inventory completeness or exact
origins for built-in method results. Product code never executes input.

## Scoped receipts

All checks use registered commands; Rust builds/tests are serialized. Durable
receipts: `cctl validate status RUN_ID`. Receipts record paths, not content;
the hashes below identify the final scoped files.

| Check | Receipt | Result |
| --- | --- | --- |
| First focused red | `vrun-f97f68d7-a9ec-4418-a548-597b440f31ca` | Failed on final generic unsupported boundary for `'abc'.length` |
| Expanded focused green | `vrun-56ac89fe-4440-4f4b-8fc9-a5afeecd3502` | Nine tests passed |
| Eleven focused tests | `vrun-3e8d4c59-b7a9-41a7-bb2f-71f217526346` | Passed, zero skips |
| Reference generation | `vrun-f281fc95-2380-4da2-af5e-d3d75634b4e7` | Existing writer via temporary registered test root; removed afterward |
| Final oracle | `vrun-8acf203f-7268-46f2-9cde-2ce4de9632dc` | 19 executed, 19 passed, zero skips |
| Final format | `vrun-7265e615-3781-42b6-bb88-d39663527293` | Passed |
| First 24-root checkpoint | `vrun-7806c6b2-ee4c-48e6-b6c8-65ad6f702b01` | Inventory passed; four regression roots exposed changed read expectations and the instanceof interaction |
| Instanceof interaction red | `vrun-28e823e0-b8e4-4faa-b31d-de95935fb224` | Failed on missing final primitive-RHS boundary; explicit read controls remain empty |
| Final focused green | `vrun-c8396488-9ddc-44c2-9138-a45fe4f55ace` | Eleven tests passed, zero skips |
| Final 24-root checkpoint | `vrun-1a3f95f7-f162-4ff5-bcfc-6bf265914daa` | All 24 matched roots passed, zero skips; inventory, focused and affected regressions |

The reference-generation root was scaffolding, with no behavior to test first.
The source plugin is 0.1.18; its generated Codex package was not edited.
Intermediate failures corrected opening-versus-closing bracket selection and
existing key/undefined boundary expectations, plus oracle fixture quoting,
expected missing-global diagnostics and its negative-control child skip count.
These setup/expectation corrections are not claimed as product regressions.
The checkpoint did reveal a real instanceof interaction: primitive reads must
not remove its existing RHS object requirement. A focused reproduction failed
before the owner-level marker fix. The final Sinks boundary is the existing
`external_code` call effect (the deferred callee is not reported as a direct
unsupported sink). Heap/Symbol expectations now reflect admitted
reads; unknown-store dedup tests retain their deferred branch using RegExp
receivers instead of newly admitted string constructor reads.

Checkpoint roots: `src/lib.rs`, `tests/cli_registry.rs`, and `tests/value_flow_`
roots `primitives`, `symbols`, `conversions`, `updates`, `heap`, `arrays`,
`function_objects`, `dynamic_keys`, `computed_members`, `computed_selection`,
`selection`, `accessor_selection`, `accessors`, `auto_accessors`, `receivers`,
`instanceof`, `tagged_templates`, `unknown_stores`, `construction`, `classes`,
`inheritance`, `class_initializers` (each a `.rs` file).

V3/C-V0/C-N1/F and final resource gates remain open. Async, modules,
patterns/iteration, disposal, private names, primitive writes, RegExp storage,
wrapper allocation, built-in summaries and numeric/string evaluation are not
selected. No performance or final resource acceptance is claimed.

## Final scoped SHA-256

```text
77d2968458e2ce57df4a0283110e368f0262ed087ee5806863f701396b082cee  src/project/semantic/value_flow/facts.rs
02a19efd077f8640a55ed8f8154048ed704e3411094aa053acad6e20d1ae2d4e  src/project/semantic/value_flow/graph.rs
abc25d46ca0b1b41bab2327ca5bee17c4b8182d86a7bfb99498e4e31660b01b2  src/project/semantic/value_flow/solve.rs
9096e68c3c89764ed94a0ef5ec0ee5f6d4a1f3e9c8461e6b6be3be808788719f  src/cli/registry.rs
0a09a2d4e1bdd0299cd23b64f2d29b6133cc0d9dfa81a4a505fa952a5b964319  tests/value_flow_primitives.rs
bf2553ee8e01fb7656c09f65953461f1e894c6bfa9d8863ca99de24fc4b6defe  tests/value_flow_heap.rs
f86c955588862b467d83ff87054ec0ab4e96bd0230e8b138387663112b8303f0  tests/value_flow_symbols.rs
3ffcd7d683d6018676f3e8d1dd019b13913ed591b3b3646bebb1a587bee06969  tests/value_flow_unknown_stores.rs
6b89817a4d8d94aa2641551557a58911dea94597244a3473e893729c3ed90a5e  tools/value-flow-oracle.test.mjs
62fee28063f40e7ffc2f768558269d7ee3541e9c5d01dc0774e9b4358ad971c5  docs/value-flow.md
6ace0d1afea60fca130f4acd1c5b7304c66a63c09b99114aa825213817268159  docs/flow-plan.md
c4b9d38abd531041270c02c1cdf35c9068b486a012114091e9fafca6428128b6  docs/flow-design.md
7a29bcb6699f1b5f018fe9bc236107f8ad8e0b3632b04fca4ec0dadd8bc56b64  SHARED_AGENTS_BLOCK.md
2011d3e21e45d54f461928468e95615da3f1ef1e872cd9cbc56c4ee1b0311b07  plugins/tsparse/skills/tsparse/SKILL.md
9aed71b504b703ddb1476312f33704fb4f0d1d3c591c48bfd3c8c4546e918f43  plugins/tsparse/.claude-plugin/plugin.json
30d9339cab85a47828c788168f5062928341724819d6f2558d89029e64d62e5e  COMMANDS.md
6cee545cfaf758fd47f730f67e6ab8402320eec895e33709c30444d3ed5d5c3d  docs/cli-reference.md
```

## Owner acceptance

V3y owner acceptance (2026-10-30 UTC): run
`run-fb7b8e3b-5988-44b4-94cf-8ee6e08b421b` accepted candidate 1, tree
`08eec41dd02b12df4241dacc03f5ad7f923aba25`. The first reviewer was unavailable after
an archive queue failure; a fresh Astra xhigh seat completed the blocking review
with no findings or advice. The engine reused the candidate's passing format/lint
checks. The owner verified all 17 scoped hashes and the evidence against that
tree. Eleven focused tests, 24 regression roots and 19 oracle tests passed with
zero skips. Full V3/C-V0/C-N1/F and final resource gates remain open.

Hashes preserve the accepted submission snapshot; owner acceptance and
next-increment plan/design prose postdate that review.
