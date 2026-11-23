# C-V0q: offline transfer attribution; no correction supported

**Production remains unchanged.** The recorded transfer offsets map primarily
to required edge insertion, adjacency updates and the unknown-destination test,
not to source-value snapshot materialization. This resolves the named offsets
but does not identify a removable cost. No correction, executable build, query,
new sample or instrumentation was performed. C-V0 remains failed and V4 gated.

## Exact offline binding

The captured x86-64 release SHA-256 remains
`317ced09743fd5b84cee424eaee00a3cc190f438479a9c80c2f47ce41fd6491e`.
Installed `lldb` and `dwarfdump` read that executable offline, without launch or
attach. Its UUID is `97D42449-F5AB-3D9D-9107-86000B7E3749`, matching the raw sample's
Binary Images entry. The preferred image base is `0x100000000`; the captured
load address is `0x101663000`, giving slide `0x1663000`. LLDB identifies transfer
at `0x1007b35b0`, range ending `0x1007b4070`. Therefore its sampled runtime entry
is `0x101e165b0`. Each explicitly printed transfer address/offset pair in the
full raw sample was checked against this equation, including the lesser offsets
82, 137, 1312 and 2321. Ellipses cannot be expanded into missing observations.

[Binding and verification](../.cc/temp/c-v0q/binding.json),
[verification script](../.cc/temp/c-v0q/verify.py),
[UUID](../.cc/temp/c-v0q/uuid.txt),
[symbol lookup](../.cc/temp/c-v0q/symbol-lookup.txt),
[compact disassembly](../.cc/temp/c-v0q/transfer-disassembly.txt) and
[stack context](../.cc/temp/c-v0q/stack-excerpt.txt) retain the relevant evidence.
All 1,016 production/build inputs match C-V0p's bound manifest and accepted
C-V0o tree `b7dfc5db31365278c7426451b03cd5825f5e059a`. All 36 C-V0p indexed artifacts
match; its raw sample and binary were preserved. The preceding preserved-file
manifest also matches (7,929 checked); the two intentionally evolving
plan/inventory files are outside that manifest. These checks read files, never execute corpus requests.

## Attribution and limits

The source owner is `src/project/semantic/value_flow/graph.rs:1652–1694`;
`solve.rs:1163–1183` installs return/callee transfers during dispatch. The
assembly's ordered stores, calls and branches support the following mapping;
there is no DWARF line table in the lookup result, so these are source/control-flow
attributions rather than compiler-provided source line locations.

| Transfer offset | Unslid address | Supported operation |
| --- | --- | --- |
| +82 / +137 | `0x1007b3602` / `0x1007b3639` | Return from pair-key hashing / inlined hash-table probe for parallel admission |
| +1312 | `0x1007b3ad0` | Return from parallel edge-ID vector growth, before storing the new edge ID |
| +1447 | `0x1007b3b57` | Return from the 232-byte Edge copy into the edges vector |
| +1484 | `0x1007b3b7c` | Load outgoing[from] length before capacity comparison/push |
| +1547 | `0x1007b3bbb` | Load incoming[to] length before capacity comparison/push |
| +1602 | `0x1007b3bf2` | Test destination node's optional unknown pointer |
| +2217 | `0x1007b3e59` | Return from include during filtered source-value replay |
| +2321 / +2345 | `0x1007b3ec1` / `0x1007b3ed9` | Return from outgoing / incoming adjacency-vector growth |

The +1447 stacks have a memmove descendant, +1312/+2321/+2345 have vector-growth
descendants, and +2217 has include → BTreeMap insertion descendants. Those
transfer frames are return addresses, not execution of their following
instruction at that instant. The collapsed 13-observation row lists
+1602,+1547,…; it does not provide counts for each printed offset. Across all
rows, 19 collapsed top-of-stack transfer observations remain a short sampled
interval, not a whole-request percentage or a phase duration. No cache-miss,
allocation-count or instruction-cost measurement can be recovered from this.

Optimized symbols also merge equivalent instantiations: vector growth is named
for `RawVec<Rc<File>>` even at the adjacency ID push, and pair hashing is named
for `Span`. We attribute their caller/control flow, not those misleading generic
type names. No new source-debug build was made to improve attribution.

The non-unknown branch reaches the source BTreeSet snapshot at +1916 onward;
+1974 calls `clone_subtree<usize, SetValZST, Global>`. Its consuming iterator
calls `dying_next` at +2118, then `accepts` at +2193 and `include` at +2212.
The raw transfer rows do **not** print the clone call/return or a clone_subtree
descendant. The raw sample does show a clone_subtree descendant under
`register_call +905`; that is a different owner and cannot establish transfer's
snapshot cost. Absence in this short, collapsed sample does not prove cloning
is cheap or absent, but it supplies no positive support for replacing this
snapshot as the sampled remedy.

## Stop disposition, correctness and storage

No removable duplicate comparison, redundant adjacency update or unnecessary
replay is established. The observed operations implement required edge
registration and propagation; changing their layout or preallocation would be
speculation without additional evidence. The exact remaining gap is an
identified **avoidable** cost inside this owner: the available sample locates
required operations but neither attributes meaningful snapshot materialization
cost nor demonstrates redundant work. Stop here under the owner's explicit
insufficient-evidence branch.

A Vec snapshot could still copy unique IDs in ascending order while retaining
an owned snapshot across include's graph mutation. It would exchange BTree
nodes for contiguous temporary storage, retaining O(n) snapshot space and
requiring contiguous allocation. That qualitative tradeoff alone is not a
reason to change production. No representation was selected, so retained and
temporary allocations are unchanged; no allocation-control executable or
storage-benefit claim is warranted.

No behavior changed or bug was discovered; no TDD loop applies to this offline
analysis/documentation. Historical accepted 818 exact public-result comparisons,
scoped-boundary histories, affected value-flow/library checks and five bounded
oracle/runtime checks remain historical and were not rerun as new proof. Bound
baseline binaries and histories are preserved. There is no correction requiring
new replay/order/filter tests or engine lint. Registered format and sole Astra
xhigh review finish the documentation submission; receipts are recorded below.

No new frozen-corpus execution, sample, release benchmark build, scheduler,
solver change, cache, public switch, boundary refinement, commit, merge or
release occurred. All six measured-plus-projected ≤30 s direct / ≤2 GiB request
delta gates, remaining V5, final footprint and C-N1/F obligations remain open.
A later owner step alone may authorize measurement of accepted final bytes.

Registered format passed `vrun-cece797e-46d4-4a42-ad02-de2ab9a32d4e`
([receipt](../.cc/temp/c-v0q/format-receipt.txt)). The artifact index binds the
three delivered documents and compact offline evidence; it excludes itself.
Sole Astra xhigh review remains pending.
