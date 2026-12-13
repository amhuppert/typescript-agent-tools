# C-V0l: scoped ordinary external-call boundaries

The two blocking sole-review findings are corrected and validated; sole Astra
xhigh engine re-review remains pending. Both tasks were reopened for these
corrections. Owner answer `a6b6777d-73d4-4add-a619-c2fd802bf7e2` still governs
the targeted closure. The original counterexample and historical receipts remain.

## Review correction

The binder's retained lexical/export scope now owns global-declaration
classification, shared with default-library global lookup. Facts no longer
mistakes a function's own name extent for a local environment. Script function
and class bindings receive read/call boundary uncertainty; module-local controls
remain complete. Call-result uncertainty is located at the possibly replaced
`target()` invocation; the target binding itself retains `outside` and
`outside()` locations in both directions.

Exact and dynamic OrdinaryGet now share one unknown-read operation. Direct
receivers preserve their incoming paths; inherited candidates contribute their
own located unknown without filtering it against an instance identity. Actual
receiver handling for accessors remains separate. Tests require the original
unsupported receiver and built-in-read reasons/locations with exact
field/unknown-key-load and initialization witnesses. The unsupported-receiver
case has no external boundary to mask the loss. Library/direct/service answers
agree. No output filtering or fallback relaxation was introduced.

Review red: `vrun-9118c78b-9d44-4fa2-9213-97b3561bc675`, explicit single focused
file: 18 passed, both new final-answer tests failed (incorrect Complete).
Raw red output: `.cc/temp/cctl-artifacts/c-v0l-review-red.txt`.
Initial green: `vrun-89451656-b65e-4a27-a0f2-07dab3890c20`; refactored green with
exact witnesses: `vrun-51661e3e-ca19-4fa0-815a-1106eb78a0e1`, 20 tests, zero skips.
The old script-local-return assertion now expects complete Sources but partial
Sinks: its globally reachable function can be called externally and return the
literal. Its prior test copy is `.cc/temp/c-v0l/review-first-green-attempt.rs`.
Two tagged-template cases likewise retain the outer tag call as well as its
substitution conversion: external conversion can replace the script-global tag
binding. Authored computed origins remain unchanged. Their prior expectations
are `.cc/temp/c-v0l/pre-review-tagged-templates.rs`.

The first 37-root correction check (`vrun-a373fe8d-57dc-4074-aae4-b901e3d39a03`)
passed 35 roots and exposed the tag expectations above plus the existing
120-statement CLI deadline regression. The deadline reproduced in the isolated
registered root (`vrun-33ecd647-87dc-4cc4-80fc-a9b0ac94c589`). A one-second
sample (`.cc/temp/c-v0l/review-deadline-sample.txt`) located redundant escape
processing. Graph now avoids copying incoming values into already initialized
unknown terminals; Solver avoids processing pseudo-origins as examined
allocations/functions. Edges, filters, witnesses and real escape replay remain.
The unchanged 20-second direct/service test and focused suite pass together in
`vrun-ad064f5b-e75d-4af2-b31f-ef08aeab1d9a`. This is regression repair, not a
performance campaign, scheduler or evidence toward the C-V0 limits.

The four existing oracle roots remain explicit. A fifth harness test compiles a
classic script with pinned TypeScript 7.0.2 and executes it in a Node VM.
Both script function and class bindings can be externally replaced. TypeScript
7.0.2 always emits strict code (`alwaysStrict=false` is removed): its exact and
dynamic reads return undefined here. The test asserts that generated directive,
then removes only that directive to exercise the review's explicit non-strict
ECMAScript premise; both inherited reads then return the supplied global value.
The two runtime modes are not conflated. The existing dynamic oracle instruments
ES modules and is unchanged; no stronger lower bound is claimed.

| Final correction check | Receipt / disposition |
| --- | --- |
| Rust regressions | `vrun-6bc4d5ae-4d09-4fa6-87da-be359e0613fc`: all 34 explicit value-flow roots (20 focused tests), `src/lib.rs`, binding and library-reference roots; 37 matched roots, zero skips. |
| Full lint | `vrun-da790d4f-bd55-4697-9055-3c275539ee78`: pass. |
| Full format | `vrun-42d52476-e545-4d46-87e2-ae86b60da144`: pass. |
| Oracle/runtime | `vrun-5693f1a9-28dc-4771-8104-7142661d6e7b`: four existing oracle roots plus explicit strict/non-strict runtime check; five executed, five passed, zero skips. |

## Admitted boundary and fallback

Facts records ordinary external reads/writes and canonical captures/shared
bindings. Graph owns boundary identity, immutable-binding exposure, retained
external state and monotone storage watches. Solver closes arguments, actual
receivers, owned fields/prototypes, callable parameters/returns/captures and
later external entries. Its public-property consumers cover shared mutable
prototype descriptors. The existing iteration owner exposes the actual iterable
and uncertain yields; public HasProperty retains result uncertainty without a
getter receiver transfer. Conversion/instanceof computed results retain unknown
dependencies through Graph filters without copying real hook returns. Search
uses those same edges/filters; it does no output-only suppression.

Each admitted external boundary can reach values retained at another boundary.
New boundaries replay old exposures/consumers and new arrivals replay every
boundary. Exact private/public real identities stay separate. Immutable
shared/captured bindings retain their identity, while objects they hold can
escape. No type, zero-argument or ignored-result purity inference is used.

Deferred V4 forms, direct eval, unresolved lexical/capture domains, external
construction and unsupported reference/descriptor/initialization domains retain
the original located global envelope and solver activation. Late fallback
promotes earlier ordinary call/read sites. Global mode keeps the original
activation instead of repeatedly rebuilding redundant scoped relations.
`with` remains a whole-input binder refusal. This does not remove broad fallback
or complete V5. Eager Facts and its memory problem remain separate.

## Pre-review proof and validation (historical)

The single focused file tests both directions, exact boundary locations and
witnesses, aliases/reverse writes, nested/function-owned storage, callback
parameters/returns/captured writes, actual receivers, late arrivals, multiple
escapes, truly uncalled exported containers, immutable/shared bindings,
private/public separation and global controls. It compares library/direct/service
final answers and a span-preserving unchanged-case control. Unrelated syntax,
binding, unsupported-input, I/O and parser-resource failures remain whole-query
failures. Expected behavior follows reviewed Part V and pinned runtime fixtures.

| Registered check | Receipt / disposition |
| --- | --- |
| Original single-file locality red | `vrun-4adc58fb-2916-4790-a437-3a121d7a9481`: final Sources was Partial instead of Complete. Exact test retained in `.cc/temp/c-v0l/locality-red.rs`. |
| Restored locality red | `vrun-3a32adef-8740-4437-98c3-0d37bb8c52d5`, before implementation. |
| External assignment / immutable-binding red | `vrun-dd559d31-b645-42e9-b0c3-a3ea74aae381`: missing full assignment site; immutable Sources incorrectly Partial. |
| Computed implicit-call result red | `vrun-9bf214a7-5ac3-44cd-b115-f2b643e28ab8`: external conversion result incorrectly Complete. |
| Shared iteration red | `vrun-3b20714c-b6be-41ee-ac98-3ebb50d50727`: captured callback write incorrectly Complete. |
| Retained-callback red | `vrun-36b7bb6f-d025-4bbc-a91f-c1bbdd6e7bcb`: later invoke() site missing. |
| Focused green | `vrun-0b2e4acb-5063-4e93-aab3-80e29599687f`: 18 tests, zero skips; final formatted bytes also pass in `vrun-62d952ff-87a1-43de-a7c7-6845f48ac4f8`. |
| Dynamic oracle | `vrun-a71a4bc9-0abb-45b5-a61b-87d6e36bf35a`: final four explicit roots, four executed, zero skips (earlier green: `vrun-c331bd0d-c942-4158-83dd-3b1523110da9`). |
| Regressions | `vrun-a03bbb7c-d3bc-439a-b810-cef49fc22bb8`: all 34 explicit `tests/value_flow_*.rs` roots plus `src/lib.rs`, 35 matched roots, zero skips. |
| Format / lint | Full format `vrun-fa171dc4-c6e9-4843-a78a-00eae3ee795d` and full lint `vrun-d22620fc-a12c-4b48-aa33-4b5ef6d6328c`: pass. |
| Registry generation | `vrun-f7cc36d4-c4b3-4800-bbe7-372877901be3`: existing `write_reference` called through a temporary registered-test adapter; test restored byte-for-byte afterward. Final ordinary registry and tagged-template roots pass with zero skips in `vrun-28b2ffbd-c7d7-44a2-b305-59422ed6adf1`. |

Oracle roots are `scoped-boundary-stop`, `scoped-implicit-entry`, `partial`, and
`conversions`. TypeScript 7.0.2 emit/Node observes shared-prototype getter entry,
replaced array iteration and a later retained callback, credited to located
unknowns. The partial root has one tag through uncertainty and one through its
independent origin; six conversion tags still use authored origins. These are
lower bounds, not exhaustive external-code proof. No unrelated compiler capture
or frozen-corpus measurement was run.

## Changed expectations and historical evidence

Legacy all-slot expectations narrow only for independent immutable identities
(including rest arrays, untouched allocations and invalid-constructor results).
Their heap/element/callback uncertainty remains. Public shared-prototype reads
can gain original entry/read sites beside store sites; witnesses can now include
initialization or field storage instead of the old one-step global envelope.
Deferred forms retain their original global sites and activation. The focused
suite supplies the semantic proof; legacy final-result and delivery assertions
continue to check modeled identities and required uncertainty.

The original shared-prototype reproduction's TS/runtime source is unchanged.
Its earlier one-step expectations, and the partial fixture's V1 expectations,
are preserved in `.cc/temp/c-v0l/oracle-history/`. Historical receipts:
`vrun-3df46301-9051-4518-96ad-b211dfadc490` (fallback-only test),
`vrun-8234001f-b4d6-42cc-a7f2-1d2ebfda1c6a` (five roots),
`vrun-23af6f55-cd10-4a16-9336-8a06bd06cd33` (two oracle roots), and
`vrun-25a48de3-670d-496e-aed7-8c244829f50c` (format) all predate production
changes and prove no scoped behavior. The first expanded regression exposed
nonconvergent repeated escape effects; its cancelled raw output is retained at
`.cc/temp/c-v0l/regression-first`. Compile/link setup failures are not red evidence.

C-V0 remains **failed**, V4 gated, remaining V5 after V4. All six C-V0 roots
still owe measured plus projected ≤30 s direct / ≤2 GiB request delta. The final
2,471,798,784-byte settled-footprint limit, C-N1/F and all other final obligations remain open. No scheduler,
cache, new public switch, allocation campaign, commit, merge or release.

The broad green predates formatting only. The registered formatter diff is
retained at `.cc/temp/cctl-artifacts/c-v0l-format.txt` (SHA-256
`95b9e1ad408dbc6a97b702791d9c849ff103d3d5a942ae04a6b4d02f89d1feff`);
a now-unused test constant was then removed. Final focused, tagged-template,
registry, lint and oracle checks bind the resulting bytes. The authoritative
skill and portable guidance are current; `skill-sync plugin` generated the Codex
package, with no hand edit or release.

## Current checked bytes

The [current manifest](../.cc/temp/c-v0l/checked-bytes.json) binds 94 files,
including the changed binding owners, all explicit Rust roots, oracle/runtime
harness and final debug executable. SHA-256:
`94f8f362e4473f9c514687101d4febc543f8331d0997ff95bad40ddd480aae48`.
Every entry was re-read and verified. Evidence itself is excluded to avoid a
self-referential hash. The existing agent guidance still states the supported
shared-binding/lookup contract; these fixes restore that contract without a new
CLI operation, output shape, switch or distribution change. Sole review is
pending; no commit, merge or release was performed.

## Pre-review checked bytes (historical)

The [pre-review checked-byte manifest](../.cc/temp/c-v0l/pre-review-checked-bytes.json) binds 88
source/test/fixture/guidance/validation inputs and the final debug executable.
Its SHA-256 is `aa945da6633e1361a4776d101a242ecee39eb744becb76d5d37471b24c1eabe6`. The evidence file itself is excluded to avoid a
self-referential hash. The manifest was re-read and every file hash verified
before task completion. Historical hashes below are separate.

## Historical checked bytes

SHA-256 below binds only the earlier unchanged-production checkpoint.
The oracle used `target/debug/tsparse` built by the registered Rust check.
The red test hash binds the earlier failed test, not the final fallback test.

| File | SHA-256 |
| --- | --- |
| `tests/value_flow_scoped_boundaries.rs` | `a506ebac3d6c62a2c79880b0a3dd2df68fd37fdfa57765de7dfac87a0c9349d1` |
| `tools/value-flow-scoped-boundaries.test.mjs` | `027c16d8b78bae1796c49046f620ad019b2d4ab1c9323045536862cc13f31732` |
| `fixtures/value-flow/scoped-boundary-stop/expected.json` | `fe44670c22d32b7d5b8559cf342968fcdad32fd77662e288cd6c7cf31036a767` |
| `fixtures/value-flow/scoped-boundary-stop/main.ts` | `c62ca30a730e801113ac349bca38ce3bcff75246d3daacb0e6ff29481a62469f` |
| `fixtures/value-flow/scoped-boundary-stop/observations.json` | `8ffd9ee1fd750779470b1bdd2d94426762900f6807df708a628eecb2844b1b72` |
| `fixtures/value-flow/scoped-boundary-stop/outside.d.ts` | `f3697db9bca1c23ed072fb64d1bcead8c97634e43341b71bd2f6a99f198b090b` |
| `fixtures/value-flow/scoped-boundary-stop/outside.js` | `153b5bfed7dcac7e3f3bbe9c6d948e5b714ba57eda5600118cf721efffd5febd` |
| `fixtures/value-flow/scoped-boundary-stop/tsconfig.json` | `526c69f55256f8302d922639abdf03fda1b9d5f70946dcda05ed1ba25833d9e2` |
| `.cc/temp/c-v0l/locality-red.rs` | `787a8cf731f9012eae49d3b93cf785876fff3345719b60eed25a1e85d3a12e60` |
| `target/debug/tsparse` | `3b897c182b2e96a74adf4a1ce0967b14e2492674d3be19913d299ff5822028be` |
| `src/value_flow.rs` | `1b358f6c684be187b604ff9c0e0cdf4e289282a361c16273b181f6f65cf2fd05` |
| `src/cli/value_flow.rs` | `2077eff30f9b1cc472df88f0094986570a9986702f899b40f5cee2a4d672b963` |
| `src/project/semantic/value_flow.rs` | `377f3f30caa047063197a6daaaa6c43647653f1c366f6727b4b7eeab7f9aafb8` |
| `src/project/semantic/value_flow/facts.rs` | `af7ed8eaa0d4fead64f2ffd6c57420ddc73bbd01faf14cd31d67580b5102ef55` |
| `src/project/semantic/value_flow/graph.rs` | `3d355acd103a50359cbd350ae4a5a8f2617d7d87fdd436f53243555a5da4c366` |
| `src/project/semantic/value_flow/search.rs` | `ccd5f0ba0039c92e2711df6aea440c88d25a3beb99c96a61092766871d3c7043` |
| `src/project/semantic/value_flow/solve.rs` | `a82d006cba3e01492b89e48f93b29f91c56b7ca4f9a0865e71adfbcc0be89d08` |


## Owner acceptance and next bounded step (2026-11-01)

Run `run-007eee19-34f0-40b5-94ed-7b4fc307cc11` accepted candidate 2,
tree `0b9d90514c73f4e8edb362aac217c2029caf0d69`, after full sole Astra
xhigh review round 2 and both engine checks passed. Round 1's two blockers
were corrected. The owner verified all 94 current manifest hashes and the
accepted source/document bytes. This note postdates review; the admitted
boundary above is now accepted, not pending. Validation covers 37 Rust roots
and five bounded oracle/runtime checks, not a full new oracle campaign.

C-V0 remains failed. Demand scheduling is not selected now: async declarations
in the frozen observe-target file itself still install a global effect, and
that fallback preserves whole-universe activation. A scheduler cannot assume
those effects disappear. No V4 or further boundary expansion is authorized.

The owner selects a narrower fact-construction correction, C-V0m: assess and,
if sound, avoid slots allocated solely because structural/token syntax appears
in the non-erased traversal. Facts::file currently creates an expression slot
and expression-map entry before deciding whether that node contributes a value.
Preserve eager file/operation/failure coverage and every consumed/selectable
value, transfer, effect and deterministic witness. Prefer allocation at the
existing value-owner operation over another independent syntax classification.
This is not body omission or a dependency scheduler. No magnitude or physical
saving is established yet. Stop if avoiding such slots requires weakening
selection/unknown semantics or duplicating the transfer classifier.
