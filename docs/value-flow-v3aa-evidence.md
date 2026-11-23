# V3aa: terminus census and mixed dispatch

Candidate above reviewed V3z inventory tree
`042461c57ddc63a637a6564e1f64752de5c3735c`; accepted production baseline remains
V3y `08eec41dd02b12df4241dacc03f5ad7f923aba25`. No production behavior changes:
`facts.rs` changes only inside its existing `#[cfg(test)]` inventory owner.
No generic inventory framework, runtime table consumers, API, flags or
production configuration were added. Existing accumulated work is preserved; no commit,
merge, release, corpus campaign or milestone certificate is made.

## Independent standard and pinned-library census

Basis: ECMA-262 **2026, 17th edition**, retrieved 2026-10-30 UTC, rather than
copying TypeScript declarations as standard evidence:

- [Promise prototype §27.2.5](https://tc39.es/ecma262/2026/multipage/control-abstraction-objects.html#sec-properties-of-the-promise-prototype-object):
  text keys `catch`, `constructor`, `finally`, `then`; symbol key
  `Symbol.toStringTag`.
  [Instances §27.2.6](https://tc39.es/ecma262/2026/multipage/control-abstraction-objects.html#sec-properties-of-promise-instances)
  have internal slots, no language-defined own property keys.
- [RegExp prototype §22.2.6](https://tc39.es/ecma262/2026/multipage/text-processing.html#sec-properties-of-the-regexp-prototype-object):
  text keys `constructor`, `exec`, `dotAll`, `flags`, `global`, `hasIndices`,
  `ignoreCase`, `multiline`, `source`, `sticky`, `test`, `toString`, `unicode`,
  `unicodeSets`; symbol keys `Symbol.match`, `Symbol.matchAll`, `Symbol.replace`,
  `Symbol.search`, `Symbol.split`.
- [Annex B.2.4.1](https://tc39.es/ecma262/2026/multipage/additional-ecmascript-features-for-web-browsers.html#sec-regexp.prototype.compile)
  adds normative-optional `compile`. The pinned library labels this a
  non-standard extension, but it is an explicit standard Annex B disposition,
  not a proposal exemption.
- [RegExp instances §22.2.8](https://tc39.es/ecma262/2026/multipage/text-processing.html#sec-properties-of-regexp-instances)
  own `lastIndex`, defined by RegExpAlloc §22.2.3.2: writable, non-enumerable,
  non-configurable. It is not a prototype key. `source`, `global`, `ignoreCase`
  and `multiline` are prototype accessors, not instance-own fields (the
  standard explicitly notes the pre-ES2015 distinction).

`promise_and_regexp_census_matches_pinned_library` calls the existing
`vendored_members` loader owner separately for `Promise` and `RegExp` using
TypeScript **7.0.2** `lib.esnext`. The exact set equality classifies every
declared text/computed/index member; overloads share their exact key identity.
The only standard prototype keys absent from those direct declarations are
`constructor` for both and `toString` for RegExp, inherited from Object in the
library. There are **no proposal-only or TypeScript-specific keys** on these
two interfaces in this closure; no blanket ignore is used. Constructor/static
interfaces, PromiseLike and RegExp result-array interfaces are not prototype
interfaces and are outside this census. Existing other-interface guards remain.

These test-only tables are a census pass, **not implemented lookup**.
RegExp prototype, own-field/property semantics and runtime remain unfinished
**V3** under the original Part V requirement. Promise allocation, resolution
and runtime remain **V4**. No new owner decision or permanent deferral is implied.

## Dispatch proof and precision limit

`tests/value_flow_mixed_dispatch.rs` reuses the authored `mixed-dispatch/main.ts`.
An interface-typed `pick(flag).write(item)` receives an ordinary structural
object and a declared class instance. A third same-interface class instance is
allocated but never returned by `pick`.

Final public Sources answers give each implementation parameter, both results
and both receiver-backed field reads the sole original payload origin, with
argument witnesses and no unknowns. Sinks reaches both implementation parameters
with argument witnesses and excludes the idle parameter; that parameter's
Sources answer is empty without unknowns. `this` queries include the actual
receivers and exclude the idle instance. Library/project request equality is
checked by the existing helper; representative Sources and Sinks answers match
direct CLI and service JSON through the existing isolated service harness.

The existing inclusion solver joins receiver alternatives at the shared call:
each body's `this` may include **both flowing receivers**. This evidence does
not claim callee/receiver correlation or path-sensitive flag selection. The
pinned-emitter oracle separately executes both flags, observing the two returned
payloads and the two receiver stores, all credited to the original authored
payload allocation, never an unknown. Application input is executed only by the
test oracle, never product code. Existing Factory.make returned-class evidence
is credited, not duplicated.

Early test-authoring runs corrected unqualified parameter selection (parameters
use positions), a noLib `undefined` initializer, an unnecessary computed initial
field source, and an overprecise single-receiver expectation. These were test
setup/expectation corrections, not failing product reproductions or repairs.
The first oracle run passed the new runtime case but failed its existing
missing-tool child-run assertion, whose expected skipped-test count needed
18 → 19 for the added case. The outer run itself had zero skips.
Evidence-only additions need no manufactured red; no affected production
regression campaign is claimed.

## Scoped receipts and final hashes

Receipts below are registered checks; Rust builds/tests/lint are serialized.
Final engine format/lint and the sole blocking review remain separate gates;
no forthcoming review success is claimed.

| Check | Final scoped receipt | Result |
| --- | --- | --- |
| `test -- src/lib.rs` | `vrun-23a87919-9d75-4c98-984c-807c7aee1b0d` | Pass, one matched root, zero skips; includes the new census |
| `test -- tests/value_flow_mixed_dispatch.rs` | `vrun-49f5477d-c895-4aba-8754-27fb2d9f5f33` | Pass, one matched file, zero skips; final annotated fixture and parity |
| `format` | `vrun-d55c43fa-a2ec-478e-9d4c-ea94bb1e66c8` | Pass |
| `harness-test -- tools/value-flow-oracle.test.mjs` | `vrun-5de9101b-af6b-44f1-b064-07909ac391b4` | Pass: 20 total/executed/passed, zero skips; mixed case 4 by-origin, 0 by-unknown |
| `lint` | `vrun-55fdc491-b429-4d2b-b5b5-24eff0758d2d` | Pass, registered full fallback |

Final scoped SHA-256 (evidence file excluded to avoid self-reference):

| File | SHA-256 |
| --- | --- |
| `src/project/semantic/value_flow/facts.rs` | `3e60b00bbc1063a92026cb4f40bb391e12e7def956840558b465ddfe8f2effd2` |
| `tests/value_flow_mixed_dispatch.rs` | `864464b77523413b36f416a06f48338eff4862a0f7b66da3d1d2847fe9e3d697` |
| `tools/value-flow-oracle.test.mjs` | `c548d1f259a5db7c2c610202f8644d40c4321d04fe76089640f051807853871e` |
| `fixtures/value-flow/mixed-dispatch/README.md` | `4aa62c4d67c411fe98d811fdc3df4c8ddf7835d6039bcd41f9db9a81e85bd303` |
| `fixtures/value-flow/mixed-dispatch/expected.json` | `790a7079e672a08db8f98bfc01b8ceceabea16cfcba9321e93894b53b6478854` |
| `fixtures/value-flow/mixed-dispatch/main.ts` | `57f6bf0dac6067d479857948d1836c0fc7f4c0c62f3521db0acf27264b1c0b0b` |
| `fixtures/value-flow/mixed-dispatch/observations.json` | `b74d6a338563d788a7ec61ac655af23ec62b301fb8a8923600b80fd5d46825ea` |
| `fixtures/value-flow/mixed-dispatch/tsconfig.json` | `8bc945404eaf9a68780cacd508229b8cd02cb4f605be2294c7dfce6143062612` |
| `docs/value-flow-v3-completion.md` | `67f558e5be4ce805cb9175bc009c806d17a3f17ad9ac6c73ce2644d72de0f79e` |
| `docs/flow-plan.md` | `7cdb3ead93fc704d98182e49e5fbe8163d9b3ee771713b37286c18b40bd0ac02` |

Pinned library directory digest (sorted relative `*.d.ts` path, NUL, bytes,
NUL for each file): `7f25ce6eb5473ab61c3ccafe6b50502130c3c95cbb3f6b6a676473cb13e977a4`.

Independent ECMA response SHA-256, in `.cc/temp/v3aa-{standard,annex,promise}.html`
(retrieval artifacts, not generated catalogs):

- `standard`: `4029356521e47af8e7baeeebf5e224e1447e9480733e579352b250ed565f05ff`
- `annex`: `9eba508ad72a80f151fc3e904cba50a7805f01f788683161928ea3ffaead631c`
- `promise`: `bbe840e661b9e25a6963aaf25b0db59d2bf4847d926fd8d16ab4060b6085ebe3`

The production portion of facts.rs (before `#[cfg(test)]`) is byte-identical
to V3z. No public behavior or current external guidance changed, so distribution
surfaces are untouched. Full V3, C-V0, C-N1, F, V4–V8 and final resource gates
remain open. In particular private names/roots, delete, object-literal super,
RegExp runtime and the ArraySetLength obligation are not closed here.

## Owner acceptance

V3aa owner acceptance (2026-10-30 UTC): run
`run-d56756d5-2599-46d9-ba52-b4f4af3d4637` accepted candidate 1, tree
`d4f0edcd5afb3b50ec37ed1d9d6ba3ad72cabd80`, after engine format/lint and blocking Astra xhigh
review passed without findings or advice. The owner verified all ten scoped
hashes and the evidence against that tree. The library inventory, focused mixed
dispatch/parity test and 20-test oracle passed with zero skips. This closes the
census and mixed-dispatch proof gaps, not RegExp runtime or later-phase work.
Full V3/C-V0/C-N1/F and final resource gates remain open.

The hashes preserve the accepted submission snapshot; subsequent owner status
and next-increment plan prose postdate the review.
