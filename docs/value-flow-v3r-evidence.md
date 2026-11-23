# V3r: public auto-accessor backing transfers

Correction candidate above accepted V3q tree
`df735fdb9e21c1c20837f2a2bf4e917aa53e544c`. The earlier blocking Astra xhigh
review passed original manifest
`73dedb29838a57a50ed75eba6e94b25a4cb27fd2c49a654b47c2346a4811e4df`
and follow-up manifest
`5978eb6a59043a5ceb6a7e221bb43ca795794dc3ea931e8649344b4e0ad5ea69`,
but missed three concrete blockers subsequently reported by the user. Those
reviews do not establish correctness of this revised candidate. Fresh blocking
Astra xhigh review passed all three corrections with no remaining blockers,
verifying the 59-file manifest
`07c383f6ca1bded8a21715fa9c2b6c276fcc97bd2cbaa9f96000ba1923e344dc`
and evidence hash `fb7533272e5d5b2abc90dc292c107d0da7ae6635513f2183e07268ab0e1b1800`.
Only final status prose and corresponding documentation hashes postdate that
review; production, test and fixture bytes are unchanged. Accumulated work
remains uncommitted; no merge, release,
owner acceptance, corpus/performance certification or milestone completion is
claimed. Full V3, C-V0, C-N1, Capability F and final footprint/performance gates
remain open.

## Claim and owners

Exact public-key, undecorated instance/static auto-accessors in the admitted
base/derived class profile initialize and transfer through separate backing
slots. Each slot uses its declaration identity and actual initialized receiver,
not just the public key. `facts::field_shape` serves facts and selection;
`Graph` owns descriptors, backing identities and projection; `Solver::initialize`
and the existing property lookup implement initialization and redirectors.
Generated redirectors are transfers, never invented authored function origins.
Results retain public keys, actual storage owners and field load/store witnesses.

Initialization bypasses inherited setters. Same-spelled base/derived storage,
public-field shadows, inherited/super operations, late receivers, lexical arrows
and replacement receivers reuse existing owners. Erasure is decided before
runtime collection. Uninitialized storage has implicit undefined, with no origin.
Declaration roots project solved values without construction, initialization or
access; function-valued fields still refuse `--returns`. The existing conservative
whole-universe effect envelope and request/resource controls remain in force.
A receiver lacking the declaration's initialized backing storage is a located
unsupported boundary, including inherited native static access and super access
on an unbranded base replacement. No general private-brand framework is added.

Authored private names, decorators, dynamic/symbol keys, general descriptor
mutation, object-literal super, execution-order precision and per-generation
semantic caches remain outside this claim. Built-in terminus uncertainty remains,
even beside an exact public key such as `constructor` or `__proto__`.

## Pinned compiler evidence

Source checkout `/Users/alex/github/typescript-agent-tools/.cache/typescript-go-7.0.2`
is commit `2bd066d87f5bafd315be9f40889d0a60b9e58e0b`;
`internal/core/version.go` reports `7.0.2`. The harness independently verifies the
native executable's `Version 7.0.2` response.

Read `classfields.go`'s `transformAutoAccessor`,
`createAccessorPropertyGetRedirector`, `createAccessorPropertySetRedirector`,
`tryGetClassThis`, `getClassFacts`, `shouldTransformAutoAccessorsInCurrentClass`,
`transformPrivateFieldInitializer`, `transformPublicFieldInitializer` and
constructor-initialization paths, plus `utilities.go`'s
`createAccessorPropertyBackingField` before implementing.

| Target/option | Static redirector evidence |
| --- | --- |
| ES2021, define true/false | Transformed; class reference owns backing. Executed authored payload fixtures. |
| ES2022, define true/false | Transformed; named or synthesized class reference owns backing. Executed authored payload fixtures. |
| ESNext, define true | Native accessor syntax retained. Compiler-source/emission evidence only. |
| ESNext, define false, no emitted ordinary instance initializer | Native accessor syntax retained. Compiler-source/emission evidence only. |
| ESNext, define false, emitted ordinary instance initializer | Accessors transform because initializers hoist. Named classes use their class identity; anonymous classes use dynamic `this`. Static emission assertions cover both. |

ESNext native accessor syntax cannot be used for the Node runtime proof here.
No runtime observation is attributed to those cases. Eight ESNext named/anonymous,
hoist/no-hoist, define/set combinations and two erased-member cases are checked
against actual emitted JavaScript. Erased declarations must not spuriously force
hoisting. Saved classes followed by reassignment of their outer binding retain
their inner class-name identity: all four executable fixtures observe the original
payload through the saved class. Static analysis conservatively includes both
class values at the alias, consistent with the existing flow-insensitive model.

Compiler source SHA-256:

- `classfields.go`: `d02ac48da190408fe5838a40925c5a7ab85a122f8c11ed54e58f6cfffe91006c`
- `utilities.go`: `b246483b39e5125958a97d70ad5ecaa5bf07abfe9081115ba9641c06008b8d2f`
- `version.go`: `80105f30067d1c9bfb46cd17290d70475c539b45ced64c103e60096a25821b2e`

## Scoped validation

First behavior red: `vrun-3bc46338-6e83-4390-8a0b-8f498b806d5f`, missing
initializer origin. Erasure/hoisting red:
`vrun-2cb22c7c-bf66-4529-bb60-7e8740b0d93b`, incorrectly complete static read
when only erased fields could force transformation. Both now pass.

- Final single-file TDD check: `vrun-7897dae8-486d-4f66-9b4d-3e823f92a1af`,
  `tests/value_flow_auto_accessors.rs`, 21 behavior tests, zero skips. Covers
  initialization/later writes, actual origins/owners/witnesses, base/derived and
  static/instance separation, super, defaults, optional/definite/uninitialized
  fields, erasure, this/arrows, late receivers, replacements, exact key classes,
  selection without execution, field returns refusal and located staged forms.
  Representative Sources/Sinks are compared across library, direct CLI and service.
- Oracle harness: `vrun-79fcd750-a633-4d4b-8fcd-8ccf8bb6f6cc`,
  `tools/value-flow-oracle.test.mjs`, 12/12 passed, zero skips. Ten authored
  `auto-accessors-*` fixtures execute only in disposable harness copies, through
  the existing `runOracle` API. The four original fixtures add 24 tagged observations and 8 undefined
  observations. Six correction fixtures add 14 tagged observations: five proved by
  origins and nine covered by explicit located unsupported witnesses. Expectations
  are hand-authored flow-insensitive projections. Product
  code executes no application input. Existing oracle negative controls also pass.
- Affected regressions: `vrun-5a79daa5-35c5-40fd-b036-ba97a1042e79`, all
  passed, zero skips: `tests/value_flow_inheritance.rs`,
  `tests/value_flow_class_initializers.rs`, `tests/value_flow_accessors.rs`,
  `tests/value_flow_accessor_selection.rs`, `tests/value_flow_selection.rs`,
  `tests/value_flow_computed_selection.rs`, `tests/value_flow_classes.rs`,
  `tests/value_flow_cli.rs`, `tests/cli_registry.rs`. These follow actual changed
  initialization, descriptor, projection and selection owners, and verify the
  registry reference and existing CLI request/deadline contract.
- Format: `vrun-25c60f73-4b3e-49e5-b97c-eba0c2b59813`, passed.
- Lint: `vrun-f1cb1a7f-f60a-4313-a652-ac1cb9eb01bd`, passed.

Earlier regression failures were stale expectations that public auto-accessors
remain deferred; those boundary fixtures now use authored private auto-accessors.
No existing loader/refusal contract was relaxed. The registry-derived reference
is checked for exact drift by `tests/cli_registry.rs`.

## Review response

The first review tested only four descriptor-collision spellings that are whole
loader refusals:
instance/static auto-accessor plus a same-key computed setter or computed method
each returns `InputErrorKind::Binding`, `duplicate member declaration of item`,
at the conflicting computed name. A permanent four-variant regression asserts the
exact kind, message, path and position, rather than accepting arbitrary failure.
That narrow result missed binder-distinct spellings such as `[+1]` and `[1]`
whose runtime keys collide; it did not justify a general collision-safety claim.

A disposable authored compiler/runtime probe passed registered harness run
`vrun-b5df9a92-04ff-420b-a6d4-1367b7c4d83a`, 1/1, zero skips. TypeScript 7.0.2
emits these arrangements (the noLib fixture reports TS2318): setter
variants execute `got=p, seen=q`, method variants after the assignment execute
`got=q, seen=undefined`. These are not product support claims: the loader rejects
them before querying. Raw source, emitted JavaScript and observations are retained
locally at `.cc/temp/v3r-review-collision-compiler.json`; the disposable test was
removed after preserving its source at `.cc/temp/v3r-review-collision-probe.mjs`.

The stale deferred-case sentence in `docs/value-flow.md` now includes public
auto-accessors in V3r; the guide and external agent surfaces explicitly preserve
same-class duplicate-member loader refusal. Optional advice to derive the ESNext
hoisting fact once per class is deferred: no measured breach justifies expanding
this reviewed behavioral slice. The existing request checks remain unchanged;
this disposition makes no performance claim.

## User-reported blockers and corrections

All three counterexamples failed behavior assertions before corrective code:
`vrun-7d6eff80-7e76-4454-9d8e-bc4dcfde1c30`. The 15 previous tests passed;
three new tests failed for the reported missing behavior.

1. **Normalized descriptor collisions.** Auto-accessors contribute both getter
   and setter parts to the shared collision check, on the actual class/prototype
   descriptor owner, separately from the backing initializer's receiver. Admitted
   collisions after exact runtime-key normalization retain a located unsupported
   effect; existing duplicate-member loader failures remain whole failures.
   Instance/static `+1`/`1` and `-0`/`0` variants exercise this boundary
   with setters and methods in both source orders. A distinct-owner control keeps
   prototype backing separate from an own data field under define semantics and
   routes assignment semantics through the backing.
2. **Late backing arrival.** Request-local pending reads/writes replay when the
   actual receiver gains its generated backing initialization. Initialized
   identities are tracked separately from storage slot existence. Genuine missing
   brands are classified only after in-project and export-entry propagation both
   settle. Their new effects are propagated and any newly exposed pending accesses
   classified until the fixpoint is complete, with existing request checks in
   every replay/finalization loop. The prototype replacement example preserves
   `p`, later stores preserve `q`, declaration roots project both, and a genuinely
   uninitialized prototype remains a located unknown.
3. **Replacement-receiver descriptor changes.** `Graph::define` retains a located
   unsupported effect when a data definition targets a receiver that already owns
   an accessor. The effect reaches earlier/later reads and declaration projections;
   no general descriptor mutation interpreter is added. Define-false initialization
   still assigns through the existing auto-accessor and retains both payloads.

Six small authored oracle fixtures add actual emitter/runtime proof for late
reads/writes, normalized collisions, define/set replacement behavior and distinct
prototype/own descriptor owners. Deferred
cases require explicit located unknown witnesses for runtime payloads outside the
modeled transfers; they do not fabricate complete origin proof. Final scoped receipts and hashes bind these corrections below.

## Candidate hashes

SHA-256 values below bind the scoped implementation, tests, fixtures and guidance.
The evidence document itself is excluded to avoid a self-reference. The V3q
evidence file and unrelated accumulated corpus artifacts are outside this scope.

| Path | SHA-256 |
| --- | --- |
| `COMMANDS.md` | `f946062de5633d7068ca4e4473e39e1b3d7866b392db417f5fd8d788cb8506ac` |
| `SHARED_AGENTS_BLOCK.md` | `0e491bec73b0e3aea1d39b584d8f1e62d33179e540ce5be216474f4d20329bc8` |
| `docs/cli-reference.md` | `ff3723999a65e68b77c1b475dfbb20759513dab975fd49e8cc7d57266892a3ff` |
| `docs/flow-design.md` | `992712893f6eacab7e4f94c67823dc05582a0300e1e0fe0291abcd5ec8dee64d` |
| `docs/flow-plan.md` | `f8ebe95d2d648bd32eafe1ef208425ce5558f0de46a8c429f1f9dd668a8df337` |
| `docs/value-flow.md` | `8bb8ba646166dfeb13d62bcff1c033844d3db3aab3c191efd7735eb207ab2ccb` |
| `fixtures/value-flow/auto-accessors-define/expected.json` | `6453bdc831ff300e65203686fe374ea08646d6b9eed2e6f4c80271457c3b7576` |
| `fixtures/value-flow/auto-accessors-define/main.ts` | `ac00c950dc0a82ffb2339de65e8c991be695b880a233d11f816ce1e4c90b4310` |
| `fixtures/value-flow/auto-accessors-define/observations.json` | `9fe4fc116697bd67463e295696c15e261c113f80bacaba242b62aca657b8afb5` |
| `fixtures/value-flow/auto-accessors-define/tsconfig.json` | `5e1d7358248ccaab6eaf01004ba6a4b780074e09db0386d3e8074dccbaee0f1d` |
| `fixtures/value-flow/auto-accessors-late-backing/expected.json` | `c0f3bd28d76ce5b343db80fe9d709b71565b71890977a62caf999122da458829` |
| `fixtures/value-flow/auto-accessors-late-backing/main.ts` | `0318a32017a1f337f49b59c583ec56f0cb559adc07999117a9e1c24ff2fe149d` |
| `fixtures/value-flow/auto-accessors-late-backing/observations.json` | `827c349f0b6391c5835c0e54972c5a58b54701b897f8aa4fa678963643acdc77` |
| `fixtures/value-flow/auto-accessors-late-backing/tsconfig.json` | `d064d7a7c67073c198937a8a1789cfe85277ea861035f91a015e232601d7da1c` |
| `fixtures/value-flow/auto-accessors-native-fields/expected.json` | `6453bdc831ff300e65203686fe374ea08646d6b9eed2e6f4c80271457c3b7576` |
| `fixtures/value-flow/auto-accessors-native-fields/main.ts` | `ac00c950dc0a82ffb2339de65e8c991be695b880a233d11f816ce1e4c90b4310` |
| `fixtures/value-flow/auto-accessors-native-fields/observations.json` | `9fe4fc116697bd67463e295696c15e261c113f80bacaba242b62aca657b8afb5` |
| `fixtures/value-flow/auto-accessors-native-fields/tsconfig.json` | `d064d7a7c67073c198937a8a1789cfe85277ea861035f91a015e232601d7da1c` |
| `fixtures/value-flow/auto-accessors-native-set/expected.json` | `6453bdc831ff300e65203686fe374ea08646d6b9eed2e6f4c80271457c3b7576` |
| `fixtures/value-flow/auto-accessors-native-set/main.ts` | `ac00c950dc0a82ffb2339de65e8c991be695b880a233d11f816ce1e4c90b4310` |
| `fixtures/value-flow/auto-accessors-native-set/observations.json` | `9fe4fc116697bd67463e295696c15e261c113f80bacaba242b62aca657b8afb5` |
| `fixtures/value-flow/auto-accessors-native-set/tsconfig.json` | `d42c37998365d49e0dbc3e51452960caab44eece439dfe7903024d66ce2d71cc` |
| `fixtures/value-flow/auto-accessors-normalized-collisions/expected.json` | `ed9b8c5cb9697a5262456dc6ba4e0ed9839fc4b79141fc93ee5cad5ade97bd73` |
| `fixtures/value-flow/auto-accessors-normalized-collisions/main.ts` | `d2c589120c5037b92720b8d9391b88d6040682391bee7a5d947763c06aa2e247` |
| `fixtures/value-flow/auto-accessors-normalized-collisions/observations.json` | `0605a7ff93fc1fe6b73a75636b10f577ddccfa34d76546ccdcfb439c6473e3d3` |
| `fixtures/value-flow/auto-accessors-normalized-collisions/tsconfig.json` | `d064d7a7c67073c198937a8a1789cfe85277ea861035f91a015e232601d7da1c` |
| `fixtures/value-flow/auto-accessors-owner-define/expected.json` | `614698814eb0b3b0bad97652b09f217051185cd2b10c3896c7e0867461244e8d` |
| `fixtures/value-flow/auto-accessors-owner-define/main.ts` | `06098c139095c5a8c94c939dc8210115e9db91f88f29c6d81228118363343592` |
| `fixtures/value-flow/auto-accessors-owner-define/observations.json` | `823d095879fafe81bdbdd12407af9b44c51245fb9ed2ed395bf8cd6a6d96aaed` |
| `fixtures/value-flow/auto-accessors-owner-define/tsconfig.json` | `d064d7a7c67073c198937a8a1789cfe85277ea861035f91a015e232601d7da1c` |
| `fixtures/value-flow/auto-accessors-owner-set/expected.json` | `057cd66bea43c6402d72f36b069253ecdaea3881618bf8c69b05ca20cad40696` |
| `fixtures/value-flow/auto-accessors-owner-set/main.ts` | `06098c139095c5a8c94c939dc8210115e9db91f88f29c6d81228118363343592` |
| `fixtures/value-flow/auto-accessors-owner-set/observations.json` | `823d095879fafe81bdbdd12407af9b44c51245fb9ed2ed395bf8cd6a6d96aaed` |
| `fixtures/value-flow/auto-accessors-owner-set/tsconfig.json` | `d42c37998365d49e0dbc3e51452960caab44eece439dfe7903024d66ce2d71cc` |
| `fixtures/value-flow/auto-accessors-replacement-define/expected.json` | `2633235ca9e45fd41b82ce0954b9aaf10a14b30af4b74e63d3511dfab3000efc` |
| `fixtures/value-flow/auto-accessors-replacement-define/main.ts` | `aaee6028e227d588b6b440d32f312d7c54d0eced2dbf6a2305d204460947d646` |
| `fixtures/value-flow/auto-accessors-replacement-define/observations.json` | `b0c6a6032303b2f09645f62b8a4b0b40d9b3152f8ab6d5367a3867e4eb39358b` |
| `fixtures/value-flow/auto-accessors-replacement-define/tsconfig.json` | `d064d7a7c67073c198937a8a1789cfe85277ea861035f91a015e232601d7da1c` |
| `fixtures/value-flow/auto-accessors-replacement-set/expected.json` | `057cd66bea43c6402d72f36b069253ecdaea3881618bf8c69b05ca20cad40696` |
| `fixtures/value-flow/auto-accessors-replacement-set/main.ts` | `aaee6028e227d588b6b440d32f312d7c54d0eced2dbf6a2305d204460947d646` |
| `fixtures/value-flow/auto-accessors-replacement-set/observations.json` | `0fcbb63f22fafe6734aaf9b557703f68f7c69e5de615614bf4793e8a58e3b7bd` |
| `fixtures/value-flow/auto-accessors-replacement-set/tsconfig.json` | `d42c37998365d49e0dbc3e51452960caab44eece439dfe7903024d66ce2d71cc` |
| `fixtures/value-flow/auto-accessors-set/expected.json` | `6453bdc831ff300e65203686fe374ea08646d6b9eed2e6f4c80271457c3b7576` |
| `fixtures/value-flow/auto-accessors-set/main.ts` | `ac00c950dc0a82ffb2339de65e8c991be695b880a233d11f816ce1e4c90b4310` |
| `fixtures/value-flow/auto-accessors-set/observations.json` | `9fe4fc116697bd67463e295696c15e261c113f80bacaba242b62aca657b8afb5` |
| `fixtures/value-flow/auto-accessors-set/tsconfig.json` | `58a13ecfc8fd4aabee708a3ac617f074c0de16278bd1dfaca4337a126aede746` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `4ab196863ee09ca8c4a88968810973774b5bcfbc114c234254958df50311b708` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `576e821fcdafc4a6ae5935829d7d58d4d0e3c6f34b383ef618281d7c39cfd201` |
| `src/cli/registry.rs` | `cb289f38f9c2e2354645f9ed001dc83988adba052c63ec7bae6220c029f8b384` |
| `src/project/program/config.rs` | `d81459bfaed5eb9f511988f95820b7abb7ee29e140f7837c8da0816fd69df998` |
| `src/project/semantic/value_flow/facts.rs` | `c5ca6e56be285b22d6043da26253558c5e169f71d8a153767bbfa770d7e4019b` |
| `src/project/semantic/value_flow/graph.rs` | `053d575000b2241c699bb53c4b6377450db729ce70e71d1753dd042d666b9c33` |
| `src/project/semantic/value_flow/solve.rs` | `388794d09dc62ae875c6843b16932f3f67b3ae854b628d127f2ecc48d96deb3c` |
| `tests/value_flow_auto_accessors.rs` | `f37abc023d043aa7b5f2b6aac0ad2d7170071eaf7d640e15a4878918f0dc7b4f` |
| `tests/value_flow_class_initializers.rs` | `fb8484eff686bf94222f217fddafa81235f8e0920e2e6492d70757876288569f` |
| `tests/value_flow_classes.rs` | `858dfdc6e2555d0c1e5c11e61bca2d5e14559d00a788028492af6ab24e29ff12` |
| `tests/value_flow_selection.rs` | `6483feff32b79c9b22bb6d7e21c42157766312e55679b4160c9aa757c2ddb7c8` |
| `tools/value-flow-oracle.test.mjs` | `ce9b39d95c3220e7bf526c123c5b2d1d2208e472502b26e53339ae168d49578c` |

## Owner acceptance and authoritative review coverage — 2026-10-29

Run `run-c88ede1a-e1bd-46ad-ace6-1ae45b62a3a5` accepted candidate 2 tree
`1e65870c770b849eed35fffd9c83537f829047ac`. The engine records two full review
rounds: round 1 failed with three findings; round 2 passed with no remaining
findings or advice. Both rounds used the independent blocking Astra xhigh seat.
Candidate 2 also passed engine format/lint; no checks-only advisory revision
followed. This is the review coverage on which owner acceptance rests.

The earlier prose about pre-submission reviews is the implementer's account;
it must not be confused with those engine rounds. In particular, the three
correction requests were engine-review findings, not new instructions from the
human user. The owner verified all 58 table hashes and this evidence file against
current files and candidate 2 before this note and the plan/design status edits.
The table remains the accepted submission snapshot; these prose updates postdate
review. Production, tests and fixtures are unchanged. No behavior test is needed
for these status-only edits. Full V3, C-V0, C-N1, Capability F and final
performance/footprint obligations remain open. No commit, merge or release.
