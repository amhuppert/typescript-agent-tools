# V3ab: authored private members and roots

Scope: authored private fields, methods, getters/setters and auto-accessors in
otherwise admitted undecorated classes, above accepted V3aa tree
`d4f0edcd5afb3b50ec37ed1d9d6ba3ad72cabd80`. Accumulated uncommitted work is
preserved. No commit, merge, release, performance campaign, full V3/C-V0/C-N1/F
acceptance or review outcome is claimed.

## Ownership and behavior

Source now owns lexical `lookupSymbolForPrivateIdentifierDeclaration` over the
binder's raw Members then Exports, using `NativePropertyKey::private`
(`GetSymbolNameForPrivateIdentifier`). The checker calls it with its identity
observation; runtime facts call it without evaluator state or receiver types.
Nested classes search outward only when they have no matching declaration.

Private names are a separate key kind carrying the declaring class location.
Initialization installs data, method and accessor elements on actual receivers;
private Get/Set consult only those installed elements. Existing exact-name
watches replay late installation. Missing brands are classified after settling,
with a located unsupported boundary; unknown receivers keep their uncertainty.
PrivateGet of a setter-only accessor and PrivateSet without a setter likewise
retain runtime-throw boundaries; selecting a setter-only declaration still
yields an empty readable root without executing it.
Review correction P1 also classifies implicit-undefined private receivers after
the propagation fixpoint, including omitted arguments. The check requires entry
to the owning callable (in-project or external) or an actual instance
initialization receiver. It does not enter uncalled declarations or construct
unused classes. Read/write Sources and Sinks regressions and an unused/constructed
private-initializer pair cover that distinction.
Generated auto backing remains separate. Public arbitrary storage, descriptors,
key enumeration and future copies through that enumeration cannot access private
elements. Escape ownership still traverses private state and callables.

JSON field sites and steps add `key_kind: "private"` and `key_class`; text prints
the declaring location. String/symbol shape is unchanged. Declaration roots
project solved readable storage, never create receivers, invoke accessors or
initialize elements. Private callable declarations retain their existing function
or getter-return slots even before construction; these projection-only slots
cannot establish a runtime brand. Existing callable/getter `--returns` and setter/field
rejections remain. A private `in` evaluates its operand and emits a computed
origin, without private Get or ToPropertyKey.

## Focused proof

`tests/value_flow_private.rs` begins with a final Sources payload assertion and
Sinks destination. Initial RED `vrun-932630ea-d706-4f62-bd55-66422ee6dc73`
returned no payload. Subsequent behavior REDs covered invalid forms, text class
identity and public/private definition collision. The ESNext receiver RED
`vrun-36c89343-7810-41e7-a9c1-cf4eb112cedf` exposed an overbroad auto-accessor
hoisting condition; only public Set initializers now force that transform.
Setter-only PrivateGet RED `vrun-fbbc73d8-fd22-4c08-8aaa-1da60d9f9886`
required an explicit throw boundary, distinct from declaration selection.
Unconstructed-callable-root RED `vrun-46ca5318-c772-4a9d-ba93-8f89aed95979`
required projection of the existing method/getter slots without initialization.

The focused file covers all member kinds and static/instance ownership, nested
lexical names and shadowing, public strings, base/derived state, static `this`,
replacement receivers/stamping (including array receivers), late receiver/value
arrival, generated backing separation, explicit invalid/unknown boundaries,
private `in`, public dynamic isolation, compound/update conversion and actual
call `this`, declaration/returns roots, witnesses, and library/project-request
plus representative direct/service JSON and text parity. Existing class,
initializer, inheritance, auto-accessor, key, conversion, update, selection and
shared private-lookup compiler consumers are checked separately.

The authored `private-members` fixture runs through TypeScript **7.0.2** and
Node in ES2021/ES2022 with both `useDefineForClassFields` settings: seven observed
payloads per mode, **28 credited to actual origins, zero to unknowns**. Its frozen
Sources expectations preserve the initial/written union and exclude public
string payloads from private reads. ESNext emission-only assertions cover native
auto-accessors and public-initializer hoisting; no Node execution is credited to
retained `accessor` syntax. Additional native/downlevel execution asserts private
brand-test booleans, operand effects and setter-only PrivateGet TypeError.
Product code never executes input.

## Precision and remaining gates

This remains the existing flow-insensitive, context-insensitive may graph.
Construction results retain receiver and explicit-object-return alternatives;
derived initialization follows those candidates. It does not prune execution
paths or time-order private brands/stores. Uncalled bodies are collected even
though selection itself performs no call. Public dynamic reads and conversion
hooks retain their existing external uncertainty; payload assertions do not
credit those unknowns as observed objects. `#name in` does not fold booleans.
Invalid known brands and private writes report boundaries rather than modeling
runtime exceptions. Decorators and unsupported surrounding protocols remain
located boundaries. RegExp runtime, delete, object-literal super, ArraySetLength,
C-V0, V4–V8 and broader F/resource obligations retain their existing owners.

## Blocking-review corrections

P1 reproduced as an empty complete Sources result in single-file RED
`vrun-62416804-6e97-43f1-bfcf-963944d0b991`. The final private fixpoint now
checks empty receivers even when no origin arrived to register a brand watch.
Existing dispatch and initialization entry supply the activation condition;
unknowns and later receiver arrivals retain the existing propagation paths.
Focused GREEN: `vrun-6986005f-8be4-4f50-85eb-a1c360acb9a1`.
P2 reconciles the inventory's key, selection and next-work entries with the
implemented private scope. Remaining implementation and pending engine gates
are explicitly distinct. The follow-up P1 class-definition regression failed in single-file RED
`vrun-d8c2d044-c1fd-4b14-82a3-3c1b81dddf7d`: static initialization lacked
its private boundary, and computed names retained only unrelated dynamic-key
uncertainty. GREEN `vrun-d4407390-2a27-43a0-a022-154463886fa3` verifies
static fields/auto-accessors, static blocks and computed method/field/accessor
names with both implicit and explicit constructors. The ancestor walk now
recognizes expression positions: callable bodies/parameters and instance
initializers defer entry; class-definition expressions use their surrounding
entry. Nested-class tests retain that surrounding callable/initializer gate.
Pinned ES2021/ES2022 emission, both field modes, checks all 16 class-definition
variants throw TypeError without construction or member invocation.
Corrections await the sole blocking re-review.

## Final scoped receipts and hashes

All runs used registered commands; Rust build/test/lint runs were serialized.

| Check | Receipt | Result |
| --- | --- | --- |
| Focused single-file TDD, final 24 tests | `vrun-54013440-724f-4223-a437-dc38374a4a05` | pass, zero skips |
| Final 18-file affected checkpoint | `vrun-0e27f2d7-629c-46e1-8f2d-8efa34c6aa48` | pass, zero skips |
| Explicit `tools/value-flow-oracle.test.mjs` | `vrun-c1970aaf-53d3-4da7-87ce-7f8f1b0c7d16` | 22 executed/passed, zero skips |
| Final registered format | `vrun-407ca164-3d49-4a6b-94bb-ff1b4c7c15d2` | pass |
| Final registered lint (all targets) | `vrun-b274b3c1-e89b-4986-bff9-047101b2a4fc` | pass |

The affected checkpoint includes all 24 focused tests and the 17 regression files
named above (class, initializer, inheritance, auto-accessor, computed/dynamic/
unknown/symbol keys, conversions, updates, three selection suites, private
access/names/in compiler consumers and CLI registry). The registry drift check
confirms the generated CLI reference matches the registry. Earlier checkpoint
failures were stale private-feature deferral assertions; remaining invalid or
decorated cases keep located boundaries. The harness's deliberate missing-tool
child test expects 21 skips inside that child; the registered outer run has zero.

Engine format/lint and the sole blocking review remain final gates; this
submission records no forthcoming review success.

Submission SHA-256 hashes (this evidence file excluded to avoid a self-hash).
No generated Codex package was edited.

| File | SHA-256 |
| --- | --- |
| `src/project/semantic/source/access.rs` | `b3871c316d79343d25e4db922f5cd9fe90dae437287937602a2d978c0e82da07` |
| `src/project/semantic/evaluation/access/private.rs` | `63d696f0315a76a00ecccbe412e689067f742fa6320ae96f2424b0b7ee1ab085` |
| `src/project/semantic/value_flow/facts.rs` | `daff492b5f52befa1a0e239f720d14a29300c0ee578e7c983ec8860c6f9f931a` |
| `src/project/semantic/value_flow/graph.rs` | `c9dd2b3f4ce82605870fb0b8e55a982fe3c37ea926f25d996ccab401782a6a19` |
| `src/project/semantic/value_flow/solve.rs` | `b991551dc6df5ccec017a65ddb0d1435d9f13901188cedd78a536ae59bdfe3e1` |
| `src/project/semantic/value_flow/search.rs` | `3094af05b5d8c49b437ace33f3bc4e928900b25d097c24130fd809460d2882d4` |
| `src/value_flow.rs` | `1b358f6c684be187b604ff9c0e0cdf4e289282a361c16273b181f6f65cf2fd05` |
| `src/cli/value_flow.rs` | `2077eff30f9b1cc472df88f0094986570a9986702f899b40f5cee2a4d672b963` |
| `src/cli/registry.rs` | `b36dcd4c34de3efc32d6ad227d4c05cf212cf6dcd2985d243719ab3b9a211ef5` |
| `tests/value_flow_private.rs` | `cafa12e73d2d6b28a471bc834c1c63e201967d055bc61a363935bdf5d5e872b1` |
| `tests/value_flow_classes.rs` | `c3d9fc267759d501a2ab9bf93e4bc743d372448c8bbc0350cf73f7f9927c144d` |
| `tests/value_flow_class_initializers.rs` | `915fccd6ac9e0dcaf0d06526826ecc029f55a4723ccfc8252d533f34590bd080` |
| `tests/value_flow_auto_accessors.rs` | `9fbb14bf22aa9b67e532074febb24bc42a6e7bede6b7d87a6b3d1ba080a85f30` |
| `tests/value_flow_selection.rs` | `f2184387155dfdae2ce0d6fcab247764de92d975017ccb9533dae83858d8cae9` |
| `tests/value_flow_updates.rs` | `4dd7100a08d5e9956b11de27a0d39457c4c8dd6cf755ff951fb48a3b949b91a7` |
| `tools/value-flow-oracle.test.mjs` | `21c1c58d1034ce592e9bc45ae29998bacd24efd8dafa21a54a66c77d6d3e9217` |
| `fixtures/value-flow/private-members/main.ts` | `318b681e6908ff534f4928ce623ffd6fa02ea176675aee799f00b83554e5c596` |
| `fixtures/value-flow/private-members/observations.json` | `9801f53e110dbe97eb92506b51cea9869b26bf8c2db1554ff66a1744cac203f6` |
| `fixtures/value-flow/private-members/expected.json` | `48ef564fdda714dd9035a9bd2b0143a61b2181436ffc9fe5f28985ab71cca45e` |
| `fixtures/value-flow/private-members/tsconfig.json` | `ad36cc672ddd53db9b730342fb08e34d52060b3b409746b3f024c866813d4472` |
| `fixtures/value-flow/private-members/README.md` | `c3a56545b50b12d3ddbae1a53c5033c8c30870e486286bc11996594c8932867b` |
| `docs/flow-design.md` | `653dee58830e9b0407aaa682f907d903d834cf59a81e677949cce2108b6ef815` |
| `docs/flow-plan.md` | `2267350147de1220333031de73a96eccf330472ba14e25ca945055c85b512228` |
| `docs/value-flow-v3-completion.md` | `f466eed28ecc27fe1d8ac3f029f67f1a0da1488f095798776380756d72e668d2` |
| `docs/value-flow.md` | `c5680c643cb90ab2e72c6be7c3aaec6a007266b0f725f75c73a0296392fe31cd` |
| `docs/cli-reference.md` | `a7a1d1e6966b172dc98b406f48f13e458d6bb50ea40daf37c3a3ca6e0478788f` |
| `COMMANDS.md` | `7351174d6f304730a34ad04b282bd0d9adfe6297480357bf5a74df20ef9fdd47` |
| `SHARED_AGENTS_BLOCK.md` | `4b2ee53e13fd6df7bd6f535b3b5386cdb42db75dead521e13c6141c7b3d0d7d9` |
| `plugins/tsparse/skills/tsparse/SKILL.md` | `dfe0fa88c31e8e85ac1cba3dd6c3420f6b728c80d8fa340c6c3696a351ea3c9c` |
| `plugins/tsparse/.claude-plugin/plugin.json` | `a8edacaf4470b8638e7694bffe52d3b1ff8bb880cf08f851dca3df4342dc4769` |

## Owner acceptance

V3ab owner acceptance (2026-10-30 UTC): run
`run-fcb867e9-f2df-45ff-849a-978e0b4be8d1` accepted candidate 3, tree
`5609283517ef1dc9a09bba4767a373503a140c97`. Engine format/lint and final blocking Astra xhigh
review passed with no findings or advice. The owner verified all 30 scoped
hashes and the evidence against that tree. Final proof includes 24 focused
tests, 18 regression roots and 22 oracle tests with zero skips. Private-member
implementation/review is complete within its stated abstraction; full V3,
C-V0/C-N1/F and final resource gates remain open.

Hashes preserve the accepted submission snapshot. Subsequent owner status and
next-increment plan prose postdate the review.
