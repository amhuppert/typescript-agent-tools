# Capability F V3b evidence: plain-object data fields

V3b is the bounded production field slice of
[plan task V3](flow-plan.md#v3b-plain-object-data-fields). It replaces V1's
terminal field unknown with Part V's `(origin, key)` field slots for object
literals, through the existing library, direct CLI and service.

Status: implemented and uncommitted above
`1d203535f29620e7c2c131ac127fafcad05e519f`, on accepted V1, V2 and V3a
(candidate 2, snapshot `4982a970c0fd8743751c1499121ba7965064ac27`). Blocking
review round 1 found two problems; both are fixed
([review round 1](#review-round-1)). Candidate 2 passed blocking review round 2
with no findings. Candidate 3 added the review's optional documentation
clarification and passed format/lint in a checks-only round; it was accepted
on 2026-10-28 at snapshot `1554f7a82204bd0a697553cf41fddb085d97a05f`.
The documentation clarification was not re-reviewed. Nothing was committed,
merged or released.
The rest of V3, C-V0, V4–V8 and D remain open, as do C-N1 and Capability F.

Owner acceptance record: run `run-7107d990-8be2-46fe-a218-a90f6c40dba2`,
context `plain-object-fields`, accepted at `2026-10-28T22:28:23.583Z`.
The full audit is `.cc/temp/cctl-artifacts/value-flow-v3b-audit.json`;
`.cc/temp/value-flow-v3b-owner-acceptance.json` extracts the review coverage
and acceptance receipt. This owner status update postdates acceptance and
does not extend the reviewed or tested byte set.

## Scope delivered

| Runtime form | Transfer | Defining rule |
| --- | --- | --- |
| `{key: v}`, `{v}` in an object literal that is not a destructuring pattern | `v` → field (literal, key), `field_store` at the member | ECMA-262 `PropertyDefinitionEvaluation` |
| `o.key`, `o?.key`, `o["key"]`, `o[16]` read | for each receiver origin: its field (key) → the read, `field_load` at the read | `[[Get]]`, `OrdinaryGet` |
| `o.key = v`, `o["key"] = v` | `v` → the target reference → field (receiver origin, key), `field_store` at the assignment; the target and the expression's value are `v` | `[[Set]]`, `OrdinarySet`, `PutValue` |
| `o.key ||= v`, `&&=`, `??=` | the store above, and the expression's value is the target's read or `v` | logical assignment |
| read of an `Object.prototype` key | the own field and an `external_code` unknown at the read | §20.1.3, the built-in terminus |
| `o.__proto__ = p`, `o["__proto__"] = p` | an `external_code` effect at the assignment, never a data store | §20.1.3.8.2, the accessor's setter |
| any other absent key | nothing: implicit `undefined` | `OrdinaryGet` |
| receiver holding an unknown (an uncalled export's parameter, a built-in read) | the read yields that unknown; the stored value escapes into it | Part V, external code |
| receiver holding a function, string, number, `null` or other literal | an `unsupported_semantic_form` unknown at the read or write | their built-in tables are later V3 work |

Composition with the existing rows is unchanged: calls dispatch on the
function origins a callee may hold, so `handlers.run(x)` calls what the field
holds, and fields reach parameters and returns. Fields are flow-insensitive,
so stores written after a read, stores through parameters, stores through
conditional receivers and recursive links all reach every read of the key.

Deferred, as located unknowns: computed keys (`o[k]`, `o[-1]`, `{[k]: v}`),
private names, object-literal `__proto__` members, methods, accessors,
`this`, classes, `new`, arrays, spreads, destructuring, implicit conversions,
custom prototypes, symbol keys and every non-`Object` terminus table.
Selecting an object-literal member declaration remains a located deferred
selection; binding and expression roots reach fields.

## RED and GREEN

Receipts are under `.cc/temp/value-flow-v3b/` with UTC timestamps.

| Step | Run | Result |
| --- | --- | --- |
| Before manifest | `manifest-before.json`, 20:18:07Z | V3a's bytes; `target/debug/tsparse` `b2f7131c…` (V3a's binary) |
| Fixture authored, then compiled by the pinned compiler (no product run) | 20:22:25Z | `heap-fields` emits with exactly `[TS2318]` and runs under Node |
| **RED**: `tests/value_flow_heap.rs`, first test only | `vrun-f7e01b76-ed3b-430b-9bf7-52be520f50ba` | 1 failed on its first assertion: `read` answered `partial`, results `[]`, where `{tag: "A"}` was required. The unknowns were V1's deferred `alias.item` and an `external_code` effect for the property name `item`, read as an unresolved identifier (`red/red-status.txt`, bytes in `red/red-bytes.txt`) |
| Matrix authored before implementation | 20:26:22Z, 20:26:53Z | `red/value_flow_heap.authored.rs`, `red/value_flow_cli.authored.rs` |
| First implementation run | `vrun-26b109fa-4a0e-4620-a379-751e2387ec05` | 12 passed, 5 failed: computed-name syntax and signed literals still fell into deferred rows, and dot `__proto__` missed the terminus (the escaped spelling); and the deferred-key location decision (see [Migrations](#migrations-and-expectation-changes)) |
| GREEN, heap | `vrun-5bd9cda3-2ec2-4d7b-b945-cf590a6c6de6` | 17 passed |
| Basics before migration | `vrun-b6bc5bec-d484-4f9a-ab53-f83452828e31` | 19 passed, 1 failed: the function-field assertion, now `external_code` (migrated) |
| GREEN, basics | `vrun-130d4af3-db87-4edb-99d4-4105bb8e8fd4` | 20 passed |
| CLI | `vrun-03c67b90-…`, then `vrun-b5607f36-2a0b-4e48-b921-d819ed11c900` | the ambiguous `--name payload` selection; then 7 passed |
| Terminus guard and graph unit tests (`src/lib.rs`) | `vrun-6b419037-5b53-499c-bde0-08bf92d5f59e` | passed |
| First oracle run with `heap-fields` | `vrun-2546a2f1-4253-4f2a-95a4-d5eeae991a97` | 11 total, 11 executed, 11 passed, 0 skipped |
| After the solver loop merge | `vrun-5f31e515-07b2-468b-9006-635abd6b96be` | heap, basics and CLI passed |
| Registry drift | `vrun-05df9e45-6956-42d9-9919-6b1e2b8441a5` | passed after regenerating `docs/cli-reference.md` |
| Format, after rustfmt of the changed files | `vrun-2eff7ea6-318d-48d5-9b04-d2e5a6595930` | passed (`vrun-f01cf2a4-…` showed diffs only in V3b's files) |
| Lint | `vrun-701c388d-…` failed: `clippy::large_enum_variant` on `ValueFlowAnswer` once `Site` carries `key` and `owner`; boxed as `ConstructsAnswer` is, then `vrun-c7d934f1-3d5a-43cc-a9ce-1ffc8455598a` passed |

### Validation of the first submission

The bytes below are the first submission's. [Review round 1](#review-round-1)
changed `facts.rs`, `registry.rs`, `docs/cli-reference.md` and two test
files, and repeated the full suite and the oracle on the new bytes.


| Check | Run | Result |
| --- | --- | --- |
| Full Rust suite, alone | `vrun-1098012a-d1b5-4aae-9b4d-c3bb66476d7d`, 21:18:50–21:36:23Z | passed; 3 tests skipped on this platform, each a pre-existing non-UTF-8 file-name test that APFS refuses (`full-gate.txt`, `full-gate-status.txt`) |
| Value-flow oracle, registered | `vrun-f7a1b800-fcda-416e-94f7-ed5c65c6bd13`, 21:36:38–21:37:00Z | **11 total, 11 executed, 11 passed, 0 skipped** (`final-harness.txt`) |
| Oracle, direct | tool run, 21:37:06–21:37:09Z | `passed: 5 fixtures, 39 registered allocations, 54 slots, 54 observed tags (53 by origin, 1 by declared unknown), 3 untagged, 0 unregistered, 61 static cases (51 observed with tags, 3 only untagged, 0 with unregistered objects, 7 static-only)`, exit 0; report `final-report.json` (`9131f127…`) |

Manifests: `manifest-before.json` (20:18:07Z, `78c64047…`),
`manifest-pre-gate.json` (21:18:22Z, `631489db…`) and `manifest-after.json`
(21:37:14Z, `4218d439…`) hash every source, test, tool, fixture and vendored
library file, `Cargo.toml`/`Cargo.lock` and the maintained documents. Between
the pre-gate and after manifests only this document changed, so the gate and
the oracle ran on the final production bytes. Every `fixtures/value-flow`
file of `basics`, `calls`, `partial` and `allocations` is identical in the
before and after manifests (24 files), and the oracle's analysis copies of
V2's fixtures keep V3a's hashes (`basics/main.ts` `53b10d22…`, `calls`
`3b2ba846…`, `partial` `9f65560a…`).

| Bytes | SHA-256 (prefix), size |
| --- | --- |
| `src/project/semantic/value_flow/facts.rs` | `24e906b326ebb117`, 46,737 B |
| `src/project/semantic/value_flow/graph.rs` | `62c29ae584007d02`, 8,687 B |
| `src/project/semantic/value_flow/solve.rs` | `134c36003ab29360`, 13,218 B |
| `src/project/semantic/value_flow/search.rs` | `36c67ea82a12b818`, 3,681 B |
| `src/project/semantic/value_flow.rs` | `3e570409f14df17b`, 21,317 B |
| `src/value_flow.rs` | `ebc329576f5fd9d2`, 5,283 B |
| `src/cli/value_flow.rs` | `639eb68c1febca0d`, 5,422 B |
| `src/cli/registry.rs` | `a6b7171bf35d52f7`, 79,677 B |
| `src/project/semantic/source/property_names.rs` | `fd9bd51cd852ba6e`, 18,813 B |
| `src/project/semantic/source/access.rs` | `cb3a11d83c92975d`, 26,932 B |
| `src/syntax.rs` | `02c802b8f926834d`, 52,233 B |
| `src/project/binding/member.rs` | `cc3a5d4d506ef863`, 5,430 B |
| `tests/value_flow_heap.rs` | `3a492482ae4f9587`, 30,499 B |
| `tests/value_flow_basics.rs` | `6039616722e25c8d`, 25,631 B |
| `tests/value_flow_cli.rs` | `f84506df9a69aa24`, 15,277 B |
| `tools/value-flow-oracle.mjs` | `85e63b3252334020`, 56,032 B |
| `tools/value-flow-oracle.test.mjs` | `667179ffc58786c1`, 30,155 B |
| `fixtures/value-flow/heap-fields/` `main.ts`, `expected.json`, `observations.json`, `tsconfig.json`, `README.md` | `d48d3939…`, `078c35b6…`, `7b8f54ff…`, `c3b974fb…`, `b2208e35…`: the authored bytes of 20:22:25Z, unchanged |
| `docs/cli-reference.md` (regenerated by `cargo test --test cli_registry -- --ignored write_reference`) | `3c8637f551333e52`, 60,365 B |
| `target/debug/tsparse` (`tsparse 0.1.0 (build 18e2ce361b777480-15157)`) | `bc0493dc12da4d6b…` |
| Native `tsc` (`Version 7.0.2`), Node `v24.16.0` | `76e4987d…`, `47483a52…`; rustc 1.99.1 |

The oracle change is the fifth fixture in `FIXTURES` and the inventory
assertions of its first test; every V2 and V3a control is unchanged. The
`heap-fields` emit is `main.js` `eefd7a67…` with exactly `[TS2318]`.

## Production seams and ownership

Every change extends an existing owner; no second solver, cache or name
decoder was added.

| Owner | V3b change |
| --- | --- |
| `value_flow/facts.rs` (transfers) | Rows for object-literal members and shorthand, property reads (`access_kind`: every access except a plain `=` target reads), property stores and logical stores. A plain `=` target holds the value assigned to it and stores it, so selecting the target answers that value. The `Object.prototype` terminus table (`OBJECT_PROTOTYPE`, 12 keys, ECMA-262 2026 §20.1.3) and its library guard. Keys are spelled after the file's captured tree is released, by the shared owners below; an unrepresentable name is an `unrepresentable_identity` effect at the name, a dynamic key an `unsupported_semantic_form` effect at the key, and any other owner failure ends the query. A property access's name is its key, not a lexical read. A signed numeric literal (`-1`) converts nothing, so it is a computed origin without an effect. |
| `value_flow/graph.rs` (identity, edges) | `field(owner, key)`: the one node per allocation and exact key, located at the allocation, with `key` and `owner`. `Property` operations and the plain-object origin set. An explicit selection-view flag replaces V1's node-count cutoff, so every runtime slot, including fields the solver creates, is inside the effect envelope and only selection views are outside it. |
| `value_flow/solve.rs` (inclusion) | Each `(slot, origin)` arrival also applies the slot's property operations to that origin, in the same FIFO difference worklist, so stores before receiver discovery and late values converge without rescanning. An origin crossing an edge into an unknown escapes: a function as before, an object as a located effect at the store or return that carries it. Export reachability follows fields as well as returns. |
| `value_flow/search.rs` (witnesses) | Ties at one location order by kind, then key. |
| `semantic/value_flow.rs` (roots, answers) | Selection roots are views. |
| `src/value_flow.rs` (public types) | Optional `Site.key`, `Site.owner: Owner {kind, location}` and `Step.key`, omitted when absent. |
| `cli/value_flow.rs` (text) | `field "KEY" of KIND FILE:LINE:COLUMN` and `via field_store "KEY"`, each key a JSON string. |
| `source/property_names.rs` (property-name syntax) | `runtime_property_key_syntax`, beside `effective_property_name_syntax` and sharing one private syntax decision. |
| `source/access.rs` (access syntax) | `access_name_key`, beside `access_name_text`, with the same exact-text admission. |
| `syntax.rs` | `is_signed_numeric_literal` (TypeScript `IsSignedNumericLiteral`), extracted from `is_dynamic_name`; `binding/member.rs`'s copy now routes through it. |

### Runtime keys are a different question from the compiler's spelling

The premise was to admit the shared owners' `Text` answers unchanged. Probes
of the pinned compiler and of the AST found three places where that spelling
is not the ECMAScript key, each of which would have produced a false complete
answer. Following AGENTS.md ("same question, same owner"), each is a new
operation of the owner that already makes the syntax decision, not a copy in
flow code:

- **`[-0]`.** `effective_property_name_syntax` ports
  `GetPropertyNameForPropertyNameNode` and spells `"-0"`. `ToPropertyKey(-0)`
  is `"0"` (`Number::toString`), Node prints `Object.keys({[-0]: 1})` as
  `["0"]`, and TypeScript 7.0.2's own checker types the literal as `{ 0:
  number }` (probe in `.cc/temp/value-flow-v3b/probes/signed-and-bigint-names/`).
  The runtime operation computes `Number::toString` of the signed value with
  `numbers.rs`.
- **`{1n: v}`.** TS1539 rejects it, but emit keeps it, and its key is `"1"`.
  The runtime operation uses `numbers::bigint_literal_value`.
- **Leading `__`.** The parser's `escapedText` keeps the compiler's
  leading-underscore escape (`___proto__`), which `Ast::identifier_name`
  undoes. The checker's symbol spelling keeps it; the runtime key must not.
  Without this, `o.__proto__` and `{__proto__: p}` were ordinary keys. (V1's
  own `__proto__` check therefore missed the identifier form; V3b detects it.)

Element keys are already runtime keys: `element_access_name_syntax` admits
only string and numeric literal-like keys, whose text is the decoded string or
the scanner's `Number::toString` spelling, and refuses `o[-1]` (deferred), so
the string key `"-1"` reads only `[-1]`.

### Escape, exports and the envelope

V1's terminal field unknown made every function stored in an object literal
an escaped function and every stored value end in an unknown. Its two duties
are now explicit:

- **Exports.** The export-reachable closure follows the fields of
  export-reachable objects, nested objects included, as well as the returns of
  export-reachable functions (Part V, "Examined universe"). An otherwise
  uncalled exported callback in a field gets the existing uncalled-export
  `external_code` entry at its declaration; one the project calls through the
  field is answered from that call.
- **Escape.** Every in-solve edge into an unknown is an escape: an uncalled
  export's return, an escaped function's return, a store into an external
  value, or a store where the receiver's lookup is not modeled. A function
  crossing it is escaped as before. An object crossing it becomes a located
  effect (the unknown's reason, at the store or return carrying it), which the
  plan permits until V5. Through the envelope that effect reaches every later
  field read, nested and recursive objects, late stores and the parameters of
  every function an escaped object may hold.

V1 recorded the envelope's members as "every node created before
`examined()`". Fields are created while solving, after that cutoff, so a
count would have excluded them. Membership is now a property of the node:
every node is a runtime slot inside the envelope unless it was created as a
selection view (`Graph::view`), as the roots that `semantic/value_flow.rs`
builds after solving are. A unit test in `graph.rs` checks both sides.

## Public representation

Additive, as selected. A field result:

```json
{"kind": "field", "key": "item",
 "owner": {"kind": "object_literal", "location": {"file": "main.ts", "start": {"line": 5, "column": 13}, "end": {"line": 5, "column": 28}}},
 "location": {"file": "main.ts", "start": {"line": 5, "column": 13}, "end": {"line": 5, "column": 28}},
 "path": [{"step": "field_store", "key": "item", "location": {"file": "main.ts", "start": {"line": 5, "column": 14}, "end": {"line": 5, "column": 27}}}]}
```

Text: `destination main.ts:5:13 field "item" of object_literal main.ts:5:13`
and `  via field_load "item" at main.ts:7:14`. Keys are printed as JSON strings,
so spaces, quotes, control characters and the empty key stay unambiguous.
Results at one location sort by kind, then key; BFS ties sort by location,
kind, key, then internal identity. Non-field sites and steps have no `key`
or `owner` member, so every V1–V3a document keeps its bytes: the V2/V3a
analysis copies, every canonical fixture and every V1/V2/V3a expected
projection are unchanged (see [validation](#validation-of-the-first-submission)), and their answers still match.
No request variant, flag, exit code or channel changed. In the library,
`ValueFlowAnswer::Selected` now holds `Box<ValueFlowResult>`, as
`ConstructsAnswer::Selected` does, because the larger `Site` tripped
`clippy::large_enum_variant`; serialization is unchanged, and the test
helpers' one-character dereference in `tests/value_flow_basics.rs` is
mechanical.

## Static and observed inventory

Expected answers were authored before any product run on them, from
ECMA-262 and Part V's rules; the authored bytes and their UTC timestamps are
saved (`.cc/temp/value-flow-v3b/heap-fields-authored/receipt.txt`,
20:22:25Z; `red/value_flow_heap.authored.rs`, 20:26:22Z;
`red/value_flow_cli.authored.rs`, 20:26:53Z). The pinned compiler emitted the
fixture with exactly `[TS2318]` before any product run.

**Runtime oracle, `fixtures/value-flow/heap-fields`** (explicit module,
`export {}`; 29 tagged payloads, 33 slots, 33 static rows, all complete).
Only the registered `{tag: "NAME"}` payloads are observed; no container,
function or copy is.

| Case | Slots | Runtime (lower bound) | Static (exact) |
| --- | --- | --- | --- |
| alias | `read` | payload | payload |
| same key, two objects | `fromLeft`, `fromRight` | left; right | left; right |
| read before store | `lateRead`, `lateResult` | later | early, later |
| store through a parameter | `fromPut` | stored | initial, stored |
| alternative receivers | `got`, `--returns itemOf`, `viaFirst`, `viaSecond` | first+second; first+second; first; second | first, second (each) |
| conditional receiver | `fromChosen`, `fromOther` | shared; kept | kept, shared (each) |
| nested, late | `deepRead` | deep | deep |
| recursive | `looped`, `cursorPayload` | ring | ring |
| logical stores | `maybeRead`, `eitherRead`, `bothRead` | fallback; original; replacement | fallback + `null`; original, replacement (each) |
| shorthand | `fromShorthand` | short | short |
| exact names | `readQuoted`, `readEscaped`, `readNumeric`, `readNumericText`, `readHex`, `readComputed`, `readNegative`, `readZero`, `readUpper`, `readLower` | one each | one each |
| absent key | `quiet` | undefined (untagged) | none |
| call through a field | `handled`, `handledResult` | argument | argument |
| one site, two calls | `unwrapA` | madeA | madeA, madeB |

Several static answers hold more than one execution observes: fields and
allocation sites are flow- and context-insensitive by design. The oracle's
inventory assertions (origin sites, ordinals, slot lines and summary counts)
were computed from the fixture text before the first oracle run, which then
matched them.

**Static-only Rust fixtures, `tests/value_flow_heap.rs`.** These cover the
boundaries an authored runtime literal cannot (external, deferred and
built-in behavior), plus precise sink witnesses:

- sinks: one field per allocation and key with its owner and witness, two
  same-key literals kept apart, two keys of one allocation ordered by key, the
  store through a parameter located at the assignment and the read at the
  access;
- logical (`??=`) versus simple (`=`) assignment values;
- name variants: shorthand, `"\u0061"` and `.\u0061`, `1.50`/`1.5`/`"1.5"`
  versus `"1.50"`, `0x10`/`16`, `[+2]`, `[-0]` read by `0` and `"0"` but not
  `"-0"`, `1n` read by `"1"` but not `"1n"`, a template computed name, case;
- every one of the 12 `Object.prototype` keys, by dot and element access, with
  an own shadow: the own value and an `external_code` unknown at the read
  (for `__proto__`, the store is the setter, so no own value); an absent
  ordinary key complete and quiet; a lone built-in read partial with exactly
  its own unknown;
- `__proto__` writes as `external_code` escapes at the assignment; the
  `{__proto__: p}`, `{"__proto__": p}`, `{["__proto__"]: p}` and
  `{__proto__}` members deferred;
- function, string and number receivers: reads and writes located
  `unsupported_semantic_form` unknowns, stored values escaping;
- entity (`o[k]`) and signed (`o[-1]`) element keys, a dynamic computed
  name and a dynamic store as effects at the key; unpaired-surrogate names
  and keys as `unrepresentable_identity` at the name;
- exported callbacks in a field, three levels deep, and in an object an
  uncalled export returns: `external_code` at the callback; called through
  the field in the project: complete;
- an object escaping through an uncalled export's return, with a nested
  object, a self-link, a store after the escape and a callback in a nested
  field: every later read and the callback's parameter partial;
- a store into an uncalled export's parameter: the read yields its unknown,
  and the stored object's escape is located at the assignment;
- `this`, a method and a getter reached through fields keep their deferred
  effects;
- a member declaration root stays a located deferred selection, while `--at`
  on the read's name answers completely;
- a plain `=` target selected at its name or at `]` answers the assigned
  value as sources and the field and its read as sinks (review round 1);
- double-underscore names: `{__x: v}` read by `o.__x` and `o["__x"]`,
  `{"___y": w}` by `o.___y` and `o["___y"]`, and `___x` and `__y` absent.

`tests/value_flow_cli.rs` adds the direct and service JSON (equal to the
library answer) and text of a field sink, and a built-in read's partial exit
1 with its document on stdout. A `src/lib.rs` unit test guards the terminus
table against the vendored `lib.esnext` closure: the loader's own closure
(including `lib.es5.d.ts`) declares `Object` members `constructor`,
`toString`, `toLocaleString`, `valueOf`, `hasOwnProperty`, `isPrototypeOf`
and `propertyIsEnumerable`, all in the table; the five legacy keys are not
declared by the libraries and come from the specification only.

## Migrations and expectation changes

**One V1 assertion migrated**, as the plan authorizes.
`tests/value_flow_basics.rs`
`function_fields_and_external_stores_expose_uncertainty_to_callbacks_and_sinks`
selects the parameter `input` of `function callback(input) {…}` with
`export const handlers = {entry: callback};`.

- V1 contract: `partial` with an `unsupported_semantic_form` unknown: the
  terminal field unknown stood for every field destination, and the function
  escaped into it.
- V3b contract: `partial` with no results and the uncalled-export
  `external_code` unknown ("exported and not called inside the project…")
  located at `callback`'s declaration (line 1, column 1). Basis: Part V,
  "Examined universe": an origin reachable from an export through fields is
  export-reachable, and an export-reachable function no in-universe call
  dispatches to has `external_code` parameters at its declaration. The field
  is modeled, so its old stand-in reason no longer applies. The assertion is
  stronger than before: it now also requires empty results, the message and
  the location.

No other V1, V2 or V3a expectation changed. Every canonical fixture source,
configuration, `observations.json` and `expected.json` of `basics`, `calls`,
`partial` and `allocations` is byte-identical to V3a's (see [validation](#validation-of-the-first-submission)).
`partial` stays partial for the reason its basis states (the external call's
effect).

**Authored V3b expectations changed after authoring**, none loosened:

- Before any product run on them: the store step of an assignment was moved
  from the target (`receiver.item`) to the assignment (`receiver.item =
  value`), matching V1's `assign` step; the dynamic computed-name effect was
  located at the computed name `[k]`, as V1 locates it; an absent-key binding
  was renamed (`lower` to `absent`).
- After the first GREEN attempt: the three deferred element keys
  (`(o as any)[k]`, `(o as any)[-1]`, `o[k] = v`) were authored at the access
  expression, and the implementation locates them at the key (`k`, `-1`), as
  it locates computed and unrepresentable names. The tests now require the
  key site. This is a location decision, still an exact assertion.
- The first CLI run showed that `--name payload` in `heap-fields` is
  ambiguous with the `ring.payload` member, a selection outcome, not a field
  behavior; the test selects `--at main.ts:4:7` instead.

## Mutation probe

Each mutant disables one rule in the worktree, runs the registered focused
tests and restores the file, verifying its hash
(`.cc/temp/value-flow-v3b/mutation/run.py`, receipt `receipt.txt`):

| Disabled rule | Run | Tests that fail |
| --- | --- | --- |
| terminus reads (`terminus: false`) | `vrun-a1f1b39b` | every `Object.prototype` key, the lone built-in read, the CLI partial exit |
| an object's escape effect | `vrun-145ff71d` | escape through an uncalled export's return, escape through a store into an external value |
| export reachability through fields | `vrun-5793febd` | exported callbacks in fields; the migrated V1 assertion |
| member keys by the TypeScript spelling | `vrun-26966934` | the `heap-fields` projection (`readZero`), name variants (`[-0]`, `1n`), `__proto__` members (the escaped identifier form) |
| dot keys by the checker symbol text | `vrun-e4621cdc` | every `Object.prototype` key (dot forms of `__…` keys), `__proto__` writes |
| signed numeric literals as conversions | `vrun-cc30004d` | the `heap-fields` projection (complete), name variants (`[+2]`, `[-0]`) |
| selection views inside the envelope | `vrun-4274240b` | the `graph.rs` envelope unit test |

The probe's receipt initially showed no failure for the last mutant: its
library-test output exceeded `cctl`'s stdout budget and went to an artifact
that the probe's pattern did not read. The artifact
(`mutation/view-mutant-vrun-4274240b.json`) shows the unit test failing; the
receipt records the correction. Every mutated file was restored to its
pre-probe hash.

## Review round 1

Blocking review round 1 found two problems. Both are fixed and covered
by tests.

**1. A plain `=` target answered a silently complete empty answer** (ac-1,
ac-6, sound-incompleteness). The access row registered no read for a `=`
target, and the assignment row stored from the right operand, so the
target's own slot had no value and no edge. Selection maps a property
access's name, or an element access's `]`, to that slot, which the design
calls "that expression's value". `--at` on `item` in `box.item = payload`
answered `complete` with no results in both directions, although the write
reaches `read`; V1 had answered it `partial`.

- RED: `tests/value_flow_heap.rs`
  `a_plain_assignment_target_holds_the_written_value_in_both_directions`,
  authored from ECMA-262 `PutValue` before the fix, failed on its first
  assertion: sources `[]` where the payload was required
  (`vrun-643e17df-ef8f-41cf-a92b-c0e2a326025a`, `review-1/red.txt`).
- Fix (`facts.rs`, the assignment row): for `=`, the right operand flows into
  the target reference with no step, and the store reads from the target.
  Witness steps are unchanged; the target now holds the written value, with
  the field and its reads as sinks. Logical targets keep their read of the
  old value and store the right operand.
- GREEN: the dot and element (`]`) forms, sources and exact sink witnesses
  (`vrun-477210e8-15c9-4528-b89b-b2604e66265a`), and
  `tests/value_flow_cli.rs`
  `an_assignment_target_selected_by_position_answers_the_written_value`
  through the direct CLI and the service on `heap-fields` line 25
  (`vrun-b4265ac2-bacb-4b17-a78f-075cb9319c5c`).

**2. The registry and the shared block put non-object property operations
among the project-wide effects** (ac-8). A read of, or a store into, a
function, string or other non-object receiver is an unknown at that site
only; it becomes project-wide only when an object is stored there. The
registry details (and so `--help` and the regenerated
`docs/cli-reference.md`) and `SHARED_AGENTS_BLOCK.md` now say so. The
registry check passed (`vrun-be80a04c-79ac-4001-a656-e7a8a4e0a47b`).

Optional advice:

- **Double-underscore variants: added** (`double_underscore_names_keep_their_exact_keys`).
  They pinned already-correct behavior, so they passed on first run.
- **Write-target selection documented**: `docs/value-flow.md`, `SKILL.md`,
  `SHARED_AGENTS_BLOCK.md`, `COMMANDS.md` and the registry details now say
  that `--at` on a `=` target's name or `]` answers the assigned value.
- **Function escape located at the receiver's unknown: declined.** It
  predates V3b, and escape precision belongs to V5, which the charter lists
  as a non-goal ("V4-V8/D, full precise escape replacement"). Objects
  already get their escape effect at the store.
- **Round 2 advice: addressed.** `SHARED_AGENTS_BLOCK.md`'s non-object
  receiver sentence now carries the registry's clause "though an object stored
  there escapes" (documentation only).
- **`docs/constructs.md:174`: declined here.** It is outside V3b's listed
  surfaces, and the reviewer assigns it to a later documentation pass.

Validation of the round 1 bytes:

| Check | Run | Result |
| --- | --- | --- |
| Format, registry, lint | `vrun-1b6a9d68-0f47-45b6-945f-513160d61866`, `vrun-be80a04c-79ac-4001-a656-e7a8a4e0a47b`, `vrun-58db259a-b821-4871-9f1a-b6988e32045c` | passed |
| Full Rust suite, alone | `vrun-15fceb95-c507-451e-b581-31bde74aed92`, 22:08:47–22:22:10Z | passed; the same 3 pre-existing non-UTF-8 file-name skips (`review-1/full-gate.txt`) |
| Value-flow oracle, registered | `vrun-fea9e7b6-56c0-43d8-ae43-94c7842ce671`, 22:22:22–22:22:39Z | **11 total, 11 executed, 11 passed, 0 skipped** (`review-1/final-harness.txt`) |
| Oracle, direct | tool run, 22:22:39–22:22:41Z | the same summary as the first submission, exit 0; report `review-1/final-report.json` (`912325d8…`) |
| The reviewer's probe, `--direct` | tool run, 22:22:58Z | dot target at 4:5 and element target at 4:11: sources `complete`, the payload; sinks `complete`, the field `"item"` of the `{}` literal and `read` (`review-1/reviewer-probe.txt`) |

Manifests `review-1/manifest-pre-gate.json` (22:08:23Z, `71413c22…`) and
`review-1/manifest-after.json` (22:23:08Z, `83f2f0e2…`) differ only in this
document, `docs/flow-plan.md` and `docs/flow-design.md`, so the gate and
the oracle ran on the final production and test bytes. Changed bytes:

| Bytes | SHA-256 (prefix), size |
| --- | --- |
| `src/project/semantic/value_flow/facts.rs` | `8334f7eb0fb342d0`, 47,428 B |
| `src/cli/registry.rs` | `ed0dc88813dd9651`, 79,893 B |
| `tests/value_flow_heap.rs` | `c3ce17e86193189c`, 34,021 B |
| `tests/value_flow_cli.rs` | `7554acbb6195d896`, 16,839 B |
| `docs/cli-reference.md` (regenerated) | `5f05d4143e5eca8a`, 60,581 B |
| `target/debug/tsparse` (`tsparse 0.1.0 (build 18e2d0a6cf1bf458-1720e)`) | `ce901005338b49c1…` |

Every other source, tool and fixture hash, including `heap-fields` and the
canonical V1/V2/V3a fixtures, is as listed for the first submission.

## Maintained surfaces

Updated for fields and their remaining boundaries: `docs/value-flow.md` (a
"Plain-object fields (V3b)" section: keys, the terminus, the field schema and
text, selection through reads, escape and exports), the registry entry
(summary, details and one example selecting a property read; the V1 wording
was stale) and the regenerated `docs/cli-reference.md`,
`plugins/tsparse/skills/tsparse/SKILL.md`, `SHARED_AGENTS_BLOCK.md`,
`COMMANDS.md`, the oracle section of `docs/validation.md`, and the current
status in `docs/flow-plan.md` and `docs/flow-design.md`. `COMMANDS.md`'s
deferred V3a advice item 6 is corrected: it no longer lists V2's dynamic proof
as open, and names the oracle's authored fixtures (V2, V3a, V3b). The plugin
manifest's scope ("bounded runtime value flow") and version are unchanged;
`plugins/codex` was not edited. Earlier evidence documents, reports and the
V1/V2/V3a status paragraphs are unchanged.

## Limits and deferrals

- **Coarse escape.** An object escaping to an unknown is one project-wide
  located effect, as the plan permits until V5: any program where that
  happens answers every query `partial`. So does any uncalled exported
  function returning an object literal.
- **Receivers.** Only object-literal origins have fields. Properties of
  functions, classes, instances, arrays, strings, numbers, booleans, `null`
  and the other literals are located unknowns, including a `null` link
  read (`node.next.value` where `next` may be `null`), which at run time
  throws rather than yields a value. Their terminus tables (`Function`,
  `Array`, `String`, ...) and the later V3 guard over them are not built.
- **Keys.** Entity and other computed keys, including `o[-1]`, and dynamic
  computed names stay project-wide effects at the key, even where a later
  solution could prove a constant (Part V's known-key case (b)). Private and
  symbol keys, the unknown-key field and the arrays' elements slot are not
  built.
- **Literal forms.** Object-literal `__proto__` members (all four spellings),
  methods, accessors, spreads and members of destructuring patterns stay
  deferred. A literal that is a destructuring pattern still creates its
  V1 origin, which no value reaches.
- **Selection.** Member declarations (`item` in `{item: v}`, class fields)
  remain located deferred selections.
- **Precision.** Fields and allocation sites are flow- and
  context-insensitive; call/return pairing is V6.
- **Oracle.** Observations are lower bounds; only the registered
  `{tag: "NAME"}` payloads are identified. Containers and functions are never
  observed, so field ownership, sink witnesses and the external and deferred
  boundaries are static Rust proofs. No corpus, timing or footprint was
  measured; V3b claims no performance.

## Outstanding obligations

- **Review:** V3b's round 1 findings are fixed and it is resubmitted for
  blocking review; it is not accepted.
- **V3:** classes and constructors, `this`/`super`, methods and accessors,
  dispatch through prototypes, arrays and spreads, dynamic, private and symbol
  keys, implicit conversions, the remaining terminus tables and member roots.
- **C-V0** runs after the completed V3 dynamic-constraint work and before V4;
  V3b does not satisfy it. V4–V8 and D follow.
- **C-N1 and Capability F remain incomplete.** The final validation
  obligations of the [acceptance policy](flow-acceptance-policy.md) stand:
  the warm member-reference ceilings, direct member gates of 1.5x C-N0, the
  2,471,798,784-byte settled-footprint ceiling, the other non-member
  requirements, and the BackendModelInfo construction timing.
