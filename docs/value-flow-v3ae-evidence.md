# V3ae: RegExp literal storage and prototype reads

**Function-boundary review correction (2026-11-01).** The new `name`/`length`
replacement-receiver regression failed on the missing retained write boundary:
`vrun-95e47b86-1f97-44be-a863-99c66524b1ec` (20 passed, one failed).
Descriptor finalization now requires both own-data existence and admission by
the existing own-store classifier before suppressing a deferred-write effect.
Function metadata writes remain unsupported even after native class fields
create own data. This preserves the function special-write contract rather
than adding function-descriptor support. The earlier candidate-data exemption
was too broad; the previous correction's receipts do not prove this boundary.

**Candidate-branch review correction (2026-11-01).** The reported setter-exposed
continuation failed with its second payload missing in
`vrun-57a3ca68-597f-4cfe-905d-cb53ae580e48` (19 passed, one failed).
Ordinary stores now record candidate data separately from explicit definitions.
Candidate data admits and replays further data transfers, but cannot stop
prototype traversal or suppress an inherited setter alternative. Read-created
slots still establish neither state. RegExp getter-only rejection is deferred
when an admitted own-data candidate exists, retaining the prior continuation
fix and external prototype reads. The older correction conflated possible data
with explicit shadowing definitions; this correction supersedes that claim.

**Continuation-store review correction (2026-11-01).** The final-query
reproduction `vrun-8a8066de-d2ea-43a5-8564-f09bb4e14ce3` failed with the second
payload absent (17 passed, one failed). Successful own-data stores now use the
same definition-existence notification owner as explicit definitions. Existing
exact-name watches replay waiting stores even when a read previously reserved
the slot. Special write rejection waits until descriptor propagation settles,
including export entry, preserving rejection when no own definition appears.
Both authored candidates and the external prototype alternative are retained.
This supersedes the earlier correction's omission of continuation stores.

**Review follow-up (2026-11-01).** Registered reproduction
`vrun-d87b6742-4583-4be9-9b4a-bcb3eecb4ec4` failed with the missing payload
and unsupported getter-only store (16 passed, one failed). `store_data` now
uses the receiver's own-storage classification after lookup resolves a data
branch. RegExp inherited accessors remain part of lookup, not that final own
check; the existing authored own-accessor veto is retained. The focused test
covers all ten getter-only names on both moved methods and class constructor
replacements, with Sources/Sinks witnesses and external alternatives. Public
library/direct/service parity includes both cases. The pinned emitter observes
two additional payloads on separate RegExp identities, with missing-store
negative controls and no unknown credit. Final review disposition remains open.

Implemented above accepted V3ad tree
`664f0ad882270e73064868204fa472655eb4d68c`, preserving accumulated work.
No commit, merge, release, performance campaign or milestone acceptance.
Final engine format/lint and the sole blocking review remain separate gates.

## Change and limits

`facts.rs` promotes the independently audited ECMA-262 2026 RegExp text/symbol
inventory from [V3aa](value-flow-v3aa-evidence.md) into production classification.
The pinned TypeScript 7.0.2 `lib.esnext` census consumes that owner; Promise
remains a test-only census. The table also distinguishes getter-only accessors
from writable methods. There is no second production key inventory.

RegExp literals keep public `literal` origin identity and gain an allocation
kind in the existing graph. Allocation membership replaces `opaque_objects`
as the object/primitive decision, preserving actual `this`, constructor-return
filtering, class/private initialization, conversions and escape traversal.
Named, numeric and well-known-symbol keys use ordinary fields, not elements.
Unknown-key operations retain existing public/private isolation and late replay.

RegExpAlloc creates own `lastIndex` with a stable `computed` origin at the
literal: `role: initial_value`, `name: lastIndex`. It represents initial +0
without constant evaluation. Reads retain that candidate and ordinary stored
values; stores do not convert their values. RegExp/Object prototype reads and
calls remain external even under authored shadows. Prototype accessors do not
become instance-own computed values. Getter-only assignments cannot create an
own field and report an explicit unsupported boundary; class definitions can
shadow those prototype properties. Definitions that may replace nonconfigurable
own `lastIndex` retain the shared explicit descriptor boundary. Those unsupported
branches are not successful-runtime predictions.

Delete remains monotone: no field candidate is removed and the result is
computed, not a boolean constant. This includes nonconfigurable `lastIndex`:
strict deletion throws at runtime; the graph does not model normal/abrupt control
completion or certify deletion success. A known RegExp is no longer treated as
an opaque possible Proxy merely because it is a literal. External/effect-envelope
uncertainty still follows the existing delete owner.

No matcher, pattern evaluator, method summary, intrinsic RegExp constructor,
Promise runtime, general descriptor simulator or enumeration support was added.
Non-enumerability is recorded in the contract/runtime evidence; V4 copying and
enumeration are not implemented by this slice. ArraySetLength and V4–V8 remain
separate. Full V3/C-V0/C-N1/F and final resource gates remain open.

## Behavior evidence

The initial final-query reproduction failed with a missing stored payload and
unsupported read/store (`vrun-fdab9b11-afb6-4331-94b8-955b0e0eeb83`). The minimum
allocation/lookup change made that case pass. Expanded tests exposed an initial
metadata role/name error, corrected before the green check. Test setup corrections
replaced a negative unary computed key with an exact quoted negative key and
removed an ambiguous selector; they are not claimed as production fixes.

The 21 focused tests cover identity, exact numeric/symbol fields, dynamic and
late/mixed storage, stable initial/stored lastIndex values, every standard
RegExp terminus class plus Object termini and absent-name controls, authored
shadows, external calls and callbacks, late escape, getter-only writes versus
class definitions, replacement receiver/private stamps, conversions/updates,
monotone delete, constructor/descriptor boundaries, RegExp prototype candidates, private isolation and
uncalled-export finalizers. Sources/Sinks witnesses and representative
library/project/direct/service answers are checked through existing helpers.

The authored `fixtures/value-flow/regexp` fixture uses the pinned emitter and
requires actual payload-origin credit for named/numeric/lastIndex storage and
private/own-source initialization on a RegExp replacement. No observation has
an unknown allowance. Separate runtime controls establish initial zero,
writability, non-enumerability/non-configurability, no store-time conversion,
getter-only rejection, explicit own source definition and deletion distinctions.
Removing an ordinary or either super payload store must fail the oracle. Product code never runs input.

Current help, distributed skill/block, design, plan and completion inventory
remove obsolete opaque-RegExp support statements; historical evidence remains
historical. The existing CLI reference generator was invoked through a temporary
registered test entry, then that entry was removed; the original registry test
file is restored byte-for-byte to the accepted tree.

## Original submission validation

All checks use registered commands; Rust builds/tests/lint are serialized.

| Check | Receipt | Result |
| --- | --- | --- |
| Focused `test -- tests/value_flow_regexp.rs` | `vrun-d741c250-9cf8-4636-9e98-5fd5e976ba29` | 16 tests pass, zero skips; final formatting subsequently checked below |
| Registered CLI reference regeneration/test | `vrun-54ba4e6a-e884-4a0a-8d1b-095ea50d001e` | Pass, zero skips; temporary entry subsequently removed |

| Initial 25-root inventory/regression checkpoint | `vrun-b850a0d9-d31e-4e76-a757-685b601ab865` | 22 roots pass, including `src/lib.rs`; three files fail on obsolete RegExp boundary expectations, corrected and rerun below |
| Four-root recovery (`primitives`, `construction`, `unknown_stores`, `regexp`) | `vrun-62b96fe2-95c3-4f5d-b8aa-7e6d685800fe` | Three pass on final bytes; unknown-stores retained one obsolete nested-store expectation, corrected below |
| Final `test -- tests/value_flow_unknown_stores.rs` | `vrun-cf27023a-5a9c-4602-9954-891fbc87cd90` | 9 tests pass, zero skips |
| Final registered `lint` | `vrun-04aeb4db-f4f5-4aed-b36e-e470320b7cd5` | Pass, full fallback |
| Final registered `format` | `vrun-21282646-81ca-4bad-9117-b0f1fe381504` | Pass |
| `harness-test -- tools/value-flow-oracle.test.mjs` | `vrun-864e8f8d-3cb7-4a18-aa0f-3e0c0df3eef1` | 25 total/executed/passed, zero skips; RegExp fixture 5 by-origin, 0 by-unknown |

The checkpoint explicitly ran `src/lib.rs`, the focused RegExp file and
`value_flow_{primitives,conversions,dynamic_keys,computed_members,symbols,heap,
unknown_stores,arrays,function_objects,construction,receivers,classes,
class_initializers,inheritance,private,auto_accessors,updates,delete,selection,
computed_selection,accessor_selection,object_super}.rs` plus `cli_registry.rs`.
The three outdated files were primitives, construction and unknown stores.
RegExp absent reads/prototype candidates are now complete; RegExp.constructor
is external. The unknown-store tests still exercise distinct reasons and their
deduplication, using an explicit primitive receiver alongside external reads.
The primitive cannot acquire a `self` property through a store, so only external
candidates reach the nested `p.self.y` store; its expectation now reflects that.
Together the checkpoint and recovery receipts cover every requested root on
its final bytes, with no unresolved failure or skipped test.
These original receipts predate the review correction; follow-up receipts below
cover the corrected production bytes.

Registered format/lint pass. Submission is to the sole engine blocking reviewer;
engine-owned gates and review disposition are not claimed in advance.

## Review correction validation

The first corrected run (`vrun-d0b9a7db-0647-4240-9aac-49618808fd54`)
passed the all-accessor super regression but exposed the parity test's assumption
that every query had the same exit status. Payload Sources correctly stays
complete while a prototype read is partial. Parity now compares each query's
status with its library outcome. The focused green receipt is
`vrun-877e0f8f-7255-4748-9815-ba9bb6956cb1` (17 tests, zero skips).
A subsequent cleanup removes the parity cases' unused status tuples.

The pinned-emitter oracle passed: `vrun-4f0e3b07-643d-4c03-a112-c2c06c033c35`,
25 total/executed/passed, zero skips. RegExp has seven by-origin observations,
zero by-unknown, including moved `super.source` and replacement `super.flags`.
Both missing-super-store controls fail as required; direct getter-only and
lastIndex descriptor runtime controls remain intact. Registered format
`vrun-6ec0bef9-6c56-45f0-8c80-9ae9c63ee072` passes after applying its layout
request from `vrun-80f9fa49-a7c8-4cee-b7b5-cf973cc58fde`.

The 26-root inventory/regression run passed with zero skips:
`vrun-faafdb4d-eb71-4fcd-9a8c-6537cf79ae66`. It reran every root listed in the
original checkpoint above plus `value_flow_accessors.rs`, including the focused
RegExp file after the parity cleanup. The only subsequent test-source change
was the formatter-requested layout of the exit-status conditional. Production
bytes are unchanged from the focused green and oracle checks.

Registered full-fallback lint passed: `vrun-26a47c81-295a-4b59-ad58-246617a869ba`.
Both tasks are complete for resubmission to the sole engine blocking reviewer;
engine-owned gates and review approval remain unclaimed.

## Continuation-store correction validation

Focused red: `vrun-8a8066de-d2ea-43a5-8564-f09bb4e14ce3` (the second
payload missing, not a setup failure). Focused green:
`vrun-62201bb0-89be-4860-b8a4-ac1187a8a261`, zero skips. The expanded 19-test
suite covers all ten accessor keys, moved methods, replacement constructors,
export entry, late receiver aliases, read-before-store reservations, separate
receiver isolation and Sources/Sinks. Public library/direct/service parity
includes both distinct-payload continuation cases. The pinned fixture adds
two continuation observations, still requiring actual origin credit; static
queries retain both payloads before and after the overwrite, as required by
the monotone abstraction.

Format: `vrun-2ddfbd6a-955b-4d1d-836f-73c7e34dab33` passed after applying
the registered formatter's requested layout. This correction records property
existence, not descriptor attributes or execution order. Dynamic unknown-key
stores retain their existing conservative storage. Delete remains monotone;
no built-in output or runtime success is inferred.

Continuation oracle: `vrun-f9f4c2d5-63eb-4cb9-a3ba-163a0abd5b99` passed
25 total/executed tests with zero skips. The RegExp fixture credits nine runtime
observations by origin and zero by unknown. Both distinct continuation-store
negative controls fail as required, alongside the previous super-store and
lastIndex/descriptor controls.

Continuation inventory/regressions: `vrun-380c0285-fff7-4427-9771-ee7a828e48bd`
passed all 26 named roots with zero skips on the final formatted sources. The
scope is the earlier 25-root checkpoint plus `value_flow_accessors.rs`, including
`src/lib.rs` and the final focused suite. This covers the shared definition
notification and descriptor-finalization owners, not only RegExp callers.

Continuation full-fallback lint: `vrun-6ceafd31-2684-44bc-8552-0d46a38aa8e5`
passed. Both tasks are complete for the next sole engine blocking review.
These receipts do not claim that review's outcome or close the larger milestone
and resource gates.

## Candidate-branch correction validation

Red: `vrun-57a3ca68-597f-4cfe-905d-cb53ae580e48` lost the second payload in
the setter-exposed receiver continuation. Green:
`vrun-f7cb6db4-38ba-41f3-a2a7-e4372378f934`, zero skips. The 20-test focused
suite retains the RegExp continuation and read-reservation controls and adds
actual payload-origin, setter-witness and Sinks checks for the reported case.
Library/direct/service parity includes the same continuation. The pinned
fixture observes its second payload and removes that store as a negative control.

Format: `vrun-69982b21-3cc6-4e1b-a1f6-ae05b3f99167` passed after applying
the registered layout correction. No new descriptor simulation is introduced:
explicit definitions keep the existing shadowing rule, while ordinary data
candidates admit transfers without removing prototype alternatives.

Candidate-branch oracle: `vrun-819c06cf-ab68-407d-89bc-342e57f5754b` passed
25 total/executed tests with zero skips. The combined RegExp fixture credits ten
observations by origin and zero by unknown, including the setter-exposed
continuation. Its missing-store control fails as required. The preceding run
`vrun-246d506c-e999-4243-a683-bd8f0336ce09` found both required static origins
but failed because the new expected row reversed their source-location order;
only that expected ordering changed before the passing rerun.

Candidate-branch inventory/regressions:
`vrun-e5070699-f7ba-4695-a329-4f9ea1d55dc8` passed all 26 named roots with
zero skips, including `src/lib.rs`, the final focused file and the accessor,
inheritance, construction, private, conversion, heap, key, update/delete and
selection roots listed in the preceding checkpoints. Production sources were
unchanged during this run.

Candidate-branch full-fallback lint:
`vrun-22f2d42d-4c0a-4025-8d29-54d8a12da45c` passed. Both tasks are complete
for resubmission to the sole engine blocking reviewer. Review approval and the
larger milestone/resource gates remain open; no commit, merge or release.

## Function-boundary correction validation

Red: `vrun-95e47b86-1f97-44be-a863-99c66524b1ec` reported a computed-only,
complete result despite the unsupported function write. Green:
`vrun-93ab4082-f689-40e3-8856-72554890522b`, zero skips. The focused suite
now has 21 tests; both function `name` and `length` require the retained,
function-specific unsupported message while keeping their existing computed
read abstraction. Public parity includes a function-replacement `name` case.
The correction adds no key inventory or descriptor simulation: finalization
consults `own_store_member`, the same admission owner as `store_data`.

Pinned-emitter controls check ordinary readonly function properties, native
class-field redefinition on the actual function replacement, descriptor
writability and subsequent payload identity for both names. These are runtime
controls, not claims that product analysis models those descriptor changes.
The existing RegExp and setter-continuation observations still require actual
payload-origin credit.

Function-boundary format: `vrun-a2abeb49-a17f-493e-8c2f-30d39185a1f4`
passed. Oracle: `vrun-3c03c985-9500-467a-b6ca-a540fdb86af1` passed 25
executed tests with zero skips. Both native function-property controls passed;
the RegExp fixture retains ten observations credited by origin, zero by unknown.

Function-boundary inventory/regressions:
`vrun-ef896aa2-df75-4384-8de4-7cbde23b5330` passed all 26 named roots with
zero skips, including the final public-parity addition. The scope matches the
preceding checkpoint and covers the admission/finalization owners through
function objects, RegExp, primitive/key/conversion, heap, construction,
inheritance/accessors/private, update/delete and selection regressions, plus
`src/lib.rs` and `cli_registry.rs`.

Function-boundary full-fallback lint:
`vrun-c59a2214-e9c8-479d-b53e-6977d291c3a1` passed. Both tasks are complete
for resubmission to the sole engine blocking reviewer. Review approval and
larger milestone/resource gates remain open; no commit, merge or release.

## Final scoped SHA-256

The evidence file is excluded to avoid self-reference. Unchanged regression
roots remain covered by the accepted baseline and named receipts above.

| File | SHA-256 |
| --- | --- |
| `src/project/semantic/value_flow/facts.rs` | `cd3593b38fce1d48c4cd84852de29b9292c2326879cc23f0ad89079dd7905f11` |
| `src/project/semantic/value_flow/graph.rs` | `1e64b56bf09440c6761ce2a29bb253b3e88eecaa66682eeab639dba4a1110d49` |
| `src/project/semantic/value_flow/solve.rs` | `37146910095501ef4279bbf3332169291ad0f66445631b6466b3072df9ec40d1` |
| `src/cli/registry.rs` | `110ca693e74bd0a995e829c579e0ec700d7923326addf4f9d26acb56782873d7` |
| `tests/value_flow_regexp.rs` | `d9d68f4f87b33c91ec1ca860a4e0d10f0f4dbd3287ef7a62aab1fb8542376f32` |
| `tests/value_flow_primitives.rs` | `e3f3674a882a3230bfe9fdb42020820f9d0738f90ce3218c9a619a26c2a722fb` |
| `tests/value_flow_conversions.rs` | `4af5ef6beffd34d948fb3ce9140cfe9357484a82173362e36dc7c51c7dde7c0d` |
| `tests/value_flow_inheritance.rs` | `d2bc63f8ca2a795e4be6c683a9e222fa36bec7e59885067c0cfec98b7373b2d8` |
| `tools/value-flow-oracle.test.mjs` | `ad2d546efa4e9d22ade6aa70adddc15e2202a54e8b56bab761a5007f217f8f7b` |
| `fixtures/value-flow/regexp/main.ts` | `05f9439e45ceeac470f63be6cb16c47eb7f0412415dd2399bc5c5a2bb1d0337e` |
| `fixtures/value-flow/regexp/observations.json` | `410fb06be7ea0de0d5f0cd4f1a246ac6ab4950efb2fd92a84f3ebfd1a0984a8a` |
| `fixtures/value-flow/regexp/expected.json` | `e30d018262f72afa54a2e3d910b0735efc537082c7a6f46365bcc00f9e87ab9f` |
| `fixtures/value-flow/regexp/tsconfig.json` | `180b7ac5a303d05de45bb5be48f59e015551a27cf13423b3e8e17b116d9bd8a3` |
| `fixtures/value-flow/regexp/README.md` | `91cc03874de05e1374a07b5bc113a40ab780ac5f70945a9af422831290574667` |
| `docs/value-flow.md` | `7d76f6f15f2a2c2e2b528fc2fa7d1bfa5eeadf1536b79c2e7c94899b3245fb5a` |
| `docs/flow-design.md` | `c67ba093c4ecaa4db370508a16d21e3a66fb860172cc5efee25c44a96972f911` |
| `docs/flow-plan.md` | `a513e425a115df714de60cff16c2cc35f4f39d271dd2ac885cec47089b1516a3` |
| `docs/value-flow-v3-completion.md` | `a384dd491f7b033685404efba8a189f58ffe9a2cb62270e51c8dbabedbf4c48b` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `adaaa65fdd5b76661394e67d1c9328e663e6d58451314661c30dd50bd238963c` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `451ef9faf0894f3e9f899aaaa5f766fb6d8de57ec65d45824ccb8c9f0a0bd201` |
| `SHARED_AGENTS_BLOCK.md` | `1cfa2babf483d9d4a22b471a83a270a35445fc2d2589de42a6c421d7722dd9e9` |
| `COMMANDS.md` | `34e0f8144fe58644028dab9d7288b58c5048a5b5d48f4d71a311c567dc5d03fd` |
| `docs/cli-reference.md` | `ee94327c8bf4395db3bfd187e39f3af8080daf3ffedc8e6c7a90598e0f6d57ae` |
| `tests/value_flow_construction.rs` | `a9e84479f6d788985448eb68220f9ee6d255f530f0be633708ec6ec99ef185fa` |
| `tests/value_flow_unknown_stores.rs` | `058362dbd7eb596ddf16c1179e67206c056fbea9e18965d8f9c5f2df7177f377` |

## Owner acceptance (2026-11-01)

Run `run-dc7a01d1-063f-4981-985e-4f9e1e96a318` accepted candidate 9 at
tree `8a62d487e31ca599bac5947b7a0471c0c03c5eb9`. Round 11 completed full
review: engine format/lint passed and the sole Astra xhigh reviewer passed
with no remaining finding. The owner verified all 25 scoped SHA-256 entries
and the evidence document against the accepted tree and current files.
Recorded validation covers 26 regression/inventory roots and 25 oracle tests
with zero skips. The final repair preserves unsupported function name/length
writes while retaining RegExp own-data continuation and inherited setter
alternatives. These acceptance notes postdate the reviewed snapshot; no
behavioral checks were rerun for this status update. Full V3, C-V0, C-N1,
Capability F and final resource gates remain open.
