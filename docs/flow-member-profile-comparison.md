# C-N1j: verified archived-image member-profile comparison

**Collection complete; no safe optimization established.** Both fixed schedules
completed: **34/34 requests, 8/8 samplers, zero failed or skipped slots, no retries**.
Every request matched its own image's archived stdout/stderr/exit/signal. All
eight call graphs reconcile. Both private services exited after scoped shutdown,
all controller children settled, and only their owned runtimes were removed.

The current image spends more observed time answering member queries, most
strongly JSX. Both revisions show enclosing-call preparation and downstream
semantic demand. Different member workloads, incomplete stack ancestry and
unequal shared-host conditions prevent assigning a single historical cause or
identifying redundant work. **No optimization is recommended or implemented.**

Both historical C-N1 acceptance attempts remain **FAIL**, Capability F remains
incomplete, and Part V remains stopped. This is a source-bound diagnostic, not
an acceptance checkpoint or replacement C-N0 baseline. The owner reports that
Opus 5.5 xhigh review passed. All four optional round-one advisories are addressed
below through documentation and read-only evidence checks; no fresh review of
these revisions is claimed.

## Authority, admission and preserved history

[Selected C-N1j](flow-plan.md#c-n1j-collect-profiles-from-the-verified-archived-images)
and the [run charter](../.cc/run-docs/run-427749f4-da87-4127-9a24-8adc88172686.archived-profile-comparison/charter.md)
authorize reuse of these exact images. They supersede only the earlier completed
increment's no-new-collection restriction. The accepted
[C-N1i result](../.cc/temp/c-n1i-owner-result.json) governs its review verdict:
C-N1i stopped before measurement and subsequently passed review. Its report's
old pending-review wording is historical. That report and all C-N1i evidence
remain unchanged; its missing builds-complete.json was not created.

The new [reuse-admission receipt](../.cc/temp/c-n1j/reuse-admission.json) binds
copies to inherited identities, exact source maps, successful registered build
receipts, actual archived package output and embedded executable build-ID bytes.
Original identities retain their recovery-only purpose. No Cargo build,
build-output discovery, source reconstruction or release-image replacement ran.

| Image | Executable SHA-256 | Bytes / mode | Build / inherited successful registered run |
| --- | --- | --- | --- |
| current | `e563edca25bdbbe85d02e30fee65c48f7005d4998de080637826e5e487d42155` | 12571840 / 0755 | `18e2855f094b12c8-a0e3`; `vrun-d51635ce-0905-45f1-97fd-c035e3636746` |
| reconstructed | `6f9e14080cf16023d305e61b5cf1147f7761923d452927601d55fbb9c6a11bcb` | 12474096 / 0755 | `18e284d66b993830-7766`; `vrun-ef72c632-6c6b-41d9-b82d-70915bf904dc` |

Inherited identity SHA-256 values are current
`d61aceba2938d933294592ba804bf2833e9650af6b4b8a514df477ac622ca5d4`
and reconstructed
`68fbb6fc756fe03094413f1891b6fc77c8b83afb973bbf9167b6dffa97882a54`.
Archived package-output SHA-256 values are respectively
`5f602ae21f699b0c4291c086d40687e2c5101ff97b70a5fe355cea2e22164f41`
and `47a28228bedbe828d01f92f0b1fcf8b6243772a64a5124c1b0de37b41a35d93d`.
Their `TSPARSE_SERVICE_BUILD` values occur directly in each executable's bytes;
today's live Cargo output was not consulted.

All 986 current and 982 reconstructed source hashes match their archives.
Current inputs were re-enumerated with `rg --files --hidden --no-ignore src
vendor .cargo` plus Cargo.toml/Cargo.lock/build.rs, and match live inputs.
The reconstructed map matches the immutable C-N0 map. Both source archives
also contain the separately verified reference benchmark. The bundle differs
in 47 shared files and four current-only modules.

Both inherited compiler observations map rustc 1.99.1 (58cf8f9c3) at
`/usr/local/Cellar/rust/1.99.1/bin/rustc`, SHA-256
`b81938e1cb5bc1459f11f2b7dfff3c7655ffdb739bd106fdfde40f7e31f7c4cd`.
These old environment observations are parsed, not raw. The missing preliminary
strings stream remains missing. Fresh selected environment receipts describe
only this measurement; none repairs the past build's provenance. Historical
C-N0 executable `e0208f6c0254c012e350e83016e67486d6ce563502cc8c414a860e4624957939`
is unavailable. The reconstructed image is not that executable.

The original reuse-admission receipt's `compilerVersionStreams` field lists all
four same-hash version streams across both builds and reflects the last compiler
checked in each loop. That field does **not** bind an image to its own streams.
The additive [compiler-stream binding](../.cc/temp/c-n1j/review-01/compiler-stream-bindings.json)
corrects that field's interpretation without rewriting the original receipt.
For each image's identity entry, the observed compiler PID selects the matching
`builds/IMAGE/compiler-version-PID/` directory; its entire saved version receipt,
including version-process PID and timestamps, must equal the identity's receipt.
Current binds observed compiler PIDs 41188, 45286 and 45287; reconstructed binds
33666. Each exact stdout/stderr hash, successful status and compiler mapping
passes. Equal version-output hashes alone are not used to choose a stream.
The historical provenance limits above remain unchanged.

## Offline preparation and fixed collection

The full inherited evidence/controller/preflight/analyzer/verifier were read
before adapting copies. Two offline admission attempts failed on an overstrict
archive-membership assertion that omitted `benches/references.rs`. Both raw
failures and executed helper revisions remain in `admission/` and
`admission-corrected/`; `admission-corrected-02/` passed. The archived build-ID
field spelling was also corrected offline before that assertion was reached.
No artifact or source drift was found, and no semantic request or sampler had
started. No product behavior changed, so no synthetic semantic RED/GREEN ran.

[Offline preflight](../.cc/temp/c-n1j/offline-preflight.json) checked both identity
selections, all 34 exact argument vectors, own-image output agreement across
both archived rounds and direct/service paths, output isolation and accounting.
Its saved historical pair is C-N1c
`profiles/sampled-1-member-annotated-member.sample.txt` (SHA-256
`29b71ba3597423d7f12e19948b77c22cad00346c5bb1187bf3d8cc975d49ed26`) and
`review-advice-01/evidence-check.json`, supplemented by `profile-index.json`.
The new parser reconciled the independently recorded **3664 semantic samples**,
210 inclusive lexer samples and largest prelude branch 2922. A second preflight
passed after adding image hash checks outside each request window.

The [exact schedule](../.cc/temp/c-n1j/schedule-ledger.json) was created at
23:46:24 UTC, before the first corpus bracket. The
[command ledger](../.cc/temp/c-n1j/command-ledger.md) was created and last modified
at 23:48:24 UTC, **after** its listed first step, corpus-before, had finished
(23:47:06–23:48:13). Both ledgers preceded every semantic request and sampler.
During that first bracket, the controller and preflight were revised to add
image-hash checks, and offline-preflight-02 ran at 23:47:38–23:47:41, including
both offline-controller-02 checks. The corpus-before launch bundle therefore
contains the earlier controller/preflight hashes e457ac01/319ec8c0, while the
later preflight and collection bundles contain bdc208cf/5e55ce32. Those bundled
snapshots do not mean the corpus verifier executed those helpers. Separately,
analyze ran at 23:56:41–23:56:51 during corpus-after (23:56:32–23:57:29).
[Chronology receipts](../.cc/temp/c-n1j/review-01/chronology.json) retain full
timestamps and hashes. Neither overlap intersected a timed request or sampler.
The registered native-corpus-journeys command rebuilds and runs the full matrix;
it cannot express this archived-executable four-case diagnostic. The selected
foreground controller is the narrow alternative. Among receipted foreground
launches, no registered check or other task analysis/build/source hashing
overlapped a request or sampler window. The audit sees evidence.run receipts;
this is not a whole-host or unreceipted-activity exclusion claim.

Per image: fixed 60-second settle, four direct requests, one annotated-member
service initialization, two warm rounds of all four cases, then one sampled
request per case. CURRENT ran first; RECONSTRUCTED second. Cases remained:

| Case | Operation | Position / file |
| --- | --- | --- |
| annotated | Q3 `--references` | `236:3 src/lib/specs/execution-service.ts` |
| contextual | Q3 `--references` | `24:5 src/lib/specs/workflow-cleanup-port.ts` |
| JSX | Q3 `--references` | `7:3 src/components/CollapsibleText.tsx` |
| control | Q4 `--type` | `236:3 src/lib/specs/execution-service.ts` |

Exact common argv: `--project tsconfig.native-corpus.json OP --json --limit all
--at POSITION FILE`, prefixed only by `--direct` on direct rows, using the copied
executable. All query/admin cwd values are the local frozen
`.cc/temp/command-center-aa484f4-corpus`. Defaults stay 60000 ms and 6144 MiB.
Only each private service directory and idle interval 900 seconds were set.
Ambient product and allocator/injection overrides were rejected.

The following foreground operation windows are UTC on 2026-10-27. Collection
controller windows include the settle, declared observations and cleanup.

| Operation | Start | End |
| --- | --- | --- |
| corpus-before | 23:47:06.718166 | 23:48:13.017862 |
| collect-current | 23:48:36.428990 | 23:52:09.382566 |
| corpus-between | 23:52:15.043372 | 23:53:18.533155 |
| collect-reconstructed | 23:53:24.373458 | 23:56:26.723286 |
| corpus-after | 23:56:32.212171 | 23:57:29.258045 |

All three independent corpus brackets passed: original and local HEAD
`aa484f422f00dfb64967d2008fac3c4f9a92538e`, non-Git digest
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`,
7879 remapped captured inputs and 89 exact external inputs. They checked tracked
blobs, full trees, dependencies, generated files, symlinks and native manifests,
against the mandatory original baseline and snapshot provenance. All Git reads
disabled optional locks. Neither corpus was modified, and this task executed no
TypeScript compiler.

## Public outputs and diagnostic timings

Current requests match attempt-02's two raw journey reports; reconstructed
requests match the two C-N0 reports. Archived decoded strings are UTF-8 encoded
for comparison to new raw streams; no archived selected stdout/stderr contains
U+FFFD. New-to-new comparisons use raw stream hashes, with complete bytes retained.
All repeats and direct/service comparisons pass within each image. Q3 stays
partial/exit 1, Q4 found/exit 0; stderr is empty and signals absent throughout.

Across images, annotated/contextual established coverage changes 5/7 → 7/7;
30 flow_required gaps are removed and two JSX gaps retained. JSX stays 2/9,
but baseline flow 2 + JSX 6 gap roots become current JSX 7. Q4 is byte-exact
across images and remains the control. No across-image member equality was
forced and no current JSX-only comparator was applied to reconstructed output.

All uninstrumented fixed-order pairs follow. Ratios are current/reconstructed,
using raw durations; displayed milliseconds and ratios are rounded. Full
precision is in [timing-comparison.json](../.cc/temp/c-n1j/timing-comparison.json).
There is no timing selection, averaging or acceptance verdict from these pairs.

| Slot | Current ms | Reconstructed ms | Ratio |
| --- | --- | --- | --- |
| direct-1-member-annotated-member | 17780.546 | 12886.544 | 1.379776 |
| direct-2-member-contextual-member | 16791.268 | 12390.749 | 1.355146 |
| direct-3-member-jsx-member | 12659.645 | 9394.999 | 1.347488 |
| direct-4-type-annotated-member | 9837.123 | 8927.769 | 1.101857 |
| warm-1-1-member-annotated-member | 4882.087 | 3469.525 | 1.407134 |
| warm-1-2-member-contextual-member | 4975.641 | 3429.499 | 1.450836 |
| warm-1-3-member-jsx-member | 2867.658 | 662.309 | 4.329789 |
| warm-1-4-type-annotated-member | 235.745 | 205.597 | 1.146638 |
| warm-2-1-member-annotated-member | 4855.759 | 3550.578 | 1.367597 |
| warm-2-2-member-contextual-member | 5172.607 | 3396.623 | 1.522868 |
| warm-2-3-member-jsx-member | 3385.004 | 646.615 | 5.234963 |
| warm-2-4-type-annotated-member | 284.950 | 200.341 | 1.422325 |

Initialization and profiled requests are separate; their timings are excluded
from the ratios above.

| Slot | Current ms | Reconstructed ms |
| --- | --- | --- |
| init-member-annotated-member | 14072.438 | 12178.224 |
| sampled-1-member-annotated-member | 9576.626 | 4503.027 |
| sampled-2-member-contextual-member | 7807.162 | 4468.222 |
| sampled-3-member-jsx-member | 4545.183 | 778.772 |
| sampled-4-type-annotated-member | 247.875 | 218.841 |

One-minute load ranged 3.937–5.842 for current and 3.349–5.081 for reconstructed.
Before-settle through final-request host observations show swap used
3580.25 → 4625.50 MiB and 4593.50 → 4273.50 MiB respectively. Current snapshots
include unrelated Node processes around 140–180% CPU, next-server and Chrome;
the reconstructed snapshots have no process at or above the summary's 50% CPU
cutoff. This is sparse instantaneous evidence, not integrated attribution or
proof of absent competing activity. Nothing unrelated was stopped. The fixed
ordering leaves load, cache, swap and thermal differences confounded with image.
The controller uses a timed wait whose exit observation may lag by roughly
50 ms, material for the short Q4 rows. No exact phase cost is derived.

The unchanged-output Q4 control itself has current/reconstructed ratios of
1.10 direct and 1.15 and 1.42 warm, on the same scale as the 1.37–1.52 warm
annotated/contextual member ratios. This strengthens the limit on attributing
those member ratios to added semantic work in this fixed-order, shared-host
experiment. Q4's variation is consistent with order/host effects, but identical
public output does not prove identical internal work across these source bundles.
It is not a measured host-only adjustment to subtract from member timings.

## Samples, reconciliation and coverage limits

Each slot launched `/usr/bin/sample PID 10 1 -fullPaths -file UNIQUE`, slept
100 ms, then issued its single query. Observed sampler-launch-to-query-launch
gaps were 107.200–116.101 ms, including process/receipt overhead. All eight
samplers exited 0, with raw streams and nonempty hashed profiles. These are
exact controller-observed windows, not exact kernel exit or active-sampling
endpoints. Sampler lifetime includes symbol processing/report writing; receipt
completion is observed after awaiting the query, so may lag actual sampler exit.
Full UTC/monotonic values and profile headers are in
[profile-summary.json](../.cc/temp/c-n1j/profile-summary.json).

| Image / case | Sampler UTC start → end | Query UTC start → end | Profile SHA-256 |
| --- | --- | --- | --- |
| current / 1-member-annotated-member.sample.txt | 23:51:18.835547 → 23:51:31.206519 | 23:51:18.951604 → 23:51:28.528277 | `318483ef0574d135659cbb08430395e7baea7ed36aee037bd8c9d7cf3a51f3c0` |
| current / 2-member-contextual-member.sample.txt | 23:51:31.862650 → 23:51:43.665671 | 23:51:31.975235 → 23:51:39.782435 | `8b62acce40f91cc4e16f0ec30ad19520f3823a6e8f4167f80d7c1ec130d669c4` |
| current / 3-member-jsx-member.sample.txt | 23:51:44.237444 → 23:51:56.001026 | 23:51:44.344616 → 23:51:48.889821 | `b551cf5a282b54aa5cf76d1850ed8871d704790102b1e44ed0c78e0cf432134c` |
| current / 4-type-annotated-member.sample.txt | 23:51:56.568327 → 23:52:07.048190 | 23:51:56.679730 → 23:51:56.927608 | `369f6b002427061de99526f779eed997dc329c6aa8c76b00e2344d2394ec447e` |
| reconstructed / 1-member-annotated-member.sample.txt | 23:55:40.267917 → 23:55:51.656358 | 23:55:40.380487 → 23:55:44.883662 | `c76c20e7584f9f3959c73d99b81864e2934114a7ad5c81ab02edf871ea2bca36` |
| reconstructed / 2-member-contextual-member.sample.txt | 23:55:52.115737 → 23:56:03.395059 | 23:55:52.225661 → 23:55:56.694075 | `8b1862abdd9223a9e40af93dedfe9ee1eea2447652e278196d78cbcc354c6fed` |
| reconstructed / 3-member-jsx-member.sample.txt | 23:56:03.873756 → 23:56:14.288998 | 23:56:03.984193 → 23:56:04.763040 | `d499e61f6965b0f38196b873d9f7a5e84ecb1d99a26a6290b858191d208cfd76` |
| reconstructed / 4-type-annotated-member.sample.txt | 23:56:14.641566 → 23:56:25.015227 | 23:56:14.752850 → 23:56:14.971699 | `f6e4f6e5b1a15b26905e814243d3769a79bc7dcea692af08526687b4e472c4ed` |

Accounting reads only the raw call-graph section. Recursive totals, sorted
summaries and binary-image sections are excluded. Immediate child depth is
checked before subtraction; parent/child counts reconcile with no negative
residual, unmatched nonblank line, orphan frame or depth jump. Thread residuals
are zero. Unknown ancestry at a semantic thread's root is retained separately,
not assigned to a fabricated caller. Inclusive operation groups count each
group once per ancestry path; nested groups overlap and are never added as
disjoint time. Exclusive residuals are sampled frame observations, not calls.

The thread-header count equals the sum of exclusive residuals algebraically
once child accounting is valid; that equality alone is not an independent
coverage check. The substantive checks are no negative residual, continuous
child depth, zero thread-level residual, no orphan/unparsed line, and independent
historical matches. The original preflight checked the full thread list, 3664
semantic samples, 210 inclusive lexer samples and the 2922 prelude branch.
The initial refined-parser recheck checked only 3664 and 210. The additive
[review check](../.cc/temp/c-n1j/review-01/historical-parser-check.json) now also
verifies the refined parser's full thread list and the largest prelude branch
at raw line 90 with count 2922 against the saved independent evidence. The parser
itself is unchanged. Allocation inclusive counts use heuristic substring matches
(including malloc/free in symbols or library names), not an exact allocation
taxonomy or independently measured allocator phase time.

The original passing accounting is retained as profile-accounting-original.json.
Offline refinement recognized inlined public Ast::token_span wrappers, added
attachment classification and explicit depth checks, then rechecked the saved
3664-sample historical profile. No parser failure was forced to pass, parser
limits were not relaxed, and no measurement was repeated. The first host-summary
revision sorted filenames; the retained refined summary orders endpoint receipts
by monotonic time. Both revisions remain available.

| Image / Q3 case | Semantic samples | Main/accept samples each | Root ancestry incomplete | Prelude inclusive | Relations inclusive | Syntax capture inclusive |
| --- | --- | --- | --- | --- | --- | --- |
| current / annotated-member | 5086 | 6061 | 777 | 3941 (77.5%) | 2535 (49.8%) | 356 (7.0%) |
| current / contextual-member | 4541 | 6597 | 440 | 3774 (83.1%) | 2078 (45.8%) | 606 (13.3%) |
| current / jsx-member | 2364 | 7113 | 576 | 1647 (69.7%) | 1457 (61.6%) | 242 (10.2%) |
| reconstructed / annotated-member | 2532 | 7181 | 342 | 1948 (76.9%) | 1270 (50.2%) | 352 (13.9%) |
| reconstructed / contextual-member | 2623 | 7087 | 346 | 2024 (77.2%) | 1302 (49.6%) | 461 (17.6%) |
| reconstructed / jsx-member | 378 | 7984 | 0 | 336 (88.9%) | 183 (48.4%) | 255 (67.5%) |

Main/accept totals exceed semantic totals in all six Q3 profiles: fixed windows
contain substantial idle time. Main waits in session::answered/join while the
semantic worker is visible, then waits for another request; answer waits in join,
accept in accept, watchdog mostly condition-wait with brief limit checks. These
waiting samples are not additional semantic CPU. The incomplete semantic-root
counts above remain usable only with their visible ancestry. Q4 has **no semantic
worker in either profile**: current main/accept each have 8055 idle observations,
reconstructed 7927. Q4 semantic cost is unmeasured, not zero.

The sampler header and process windows do not supply per-event timestamps. Early
request validation or brief final phases may be missed; fixed ten-second windows
can contain idle tails or miss part of a long query. Here Q3 request threads are
present for only part of each graph. Drop/allocation frames are visible, but no
exact full-disposal or serialization cost is established. Proportions use the
visible semantic-worker denominator and are not percentages of full elapsed time.

## Bounded source and stack comparison

All source references below use the corresponding **C-N1i archive**, never HEAD
as a proxy. [source-map.json](../.cc/temp/c-n1j/source-map.json) binds every owner
to its image's source hashes. Raw profile line references refer to
`measurements/IMAGE/profiles/sampled-N-member-CASE.sample.txt`; the complete
symbols/ancestors and exclusive leaves are retained in profile-summary.json.

| Owner / archived source | Before and after evidence | Bounded interpretation |
| --- | --- | --- |
| `evaluation/reads.rs`, reconstructed:1235–1263; current:1372–1402 | Reconstructed rejects a completed flow type changing admitted identity with flow_required; current finalizes evolving arrays and returns supported flow results. Both sampled images already contain extensive reads paths. | This source boundary explains how downstream demands become reachable. The refusal itself has no separately isolated sample total, so its cost and the cost of each added rule are unmeasured. |
| `evaluation/reference_symbols.rs`, reconstructed:1603/1625; current:1608/1630; both `calls.rs:252` | Largest annotated check_site_prelude branch: reconstructed line 98 count 1933; current line 108 count 3915. Contextual: lines 95/102, counts 2004/3745. JSX: lines 94/107, counts 336/1643. | Both revisions prepare actual enclosing calls before symbol acquisition. The current graph sustains more observed work here; it does not show that the prelude is new or redundant. |
| Both `evaluation/calls.rs:480`, `:1044`, `:1336`; corresponding `evaluation/relations.rs` | Annotated resolved-signature branches: reconstructed line 99 count 1717, current line 109 count 3808; overload lines 101/111 counts 1616/3411. Relation branches: lines 166/16959 counts 351/615. JSX largest relation branches: lines 134/15143 counts 164/318. | Overload/contextual/expression/return/read work demands relations downstream. These nested samples overlap; their counts cannot be summed into phase time. Calls already cache resolved/failed states with resolving/deferred/loop handling. |
| Both `semantic/source.rs:786`, `CapturedSyntax::new:574`, `attachment:685` | Annotated capture branches: reconstructed line 31617 count 36; current line 59218 count 45. Inclusive capture proportions are shown above. Current JSX has 49 attachment residual samples versus reconstructed 2. | Parsing and attachment work occurs under semantic demands. Source::syntax already caches captures within a request. Sampling establishes neither file counts nor repeated unnecessary capture. |
| Both `ast.rs:241/272`, `binding/member.rs:141` | Annotated Ast::token_span branches: reconstructed line 31607 count 14; current line 59195 count 13. Anchor branches: lines 29648/59961 counts 5/9. Lexer exclusive totals: reconstructed 134, current 160. | Token and anchor rescans are visible alongside capture parsing; they may nest under capture, so their inclusive groups are not additive. Wrapper symbols can survive inlining when worker names do not. |
| Both `binding/native_inputs.rs:886/978` | Annotated declaration acquisition inclusive: reconstructed 114, current 225; declaration_symbol_matching exclusive residuals 109/211. JSX exclusive residuals 4/59. | Declaration scanning is a contributor, not proof of avoidable repetition or a justified index. |
| Allocator/system leaves; semantic ownership at both `semantic/mod.rs:55` | Annotated allocation inclusive 467/990; JSX 44/479. Raw exclusive leaves include nanov2_malloc_type, _nanov2_free, memmove and occasional VM calls. | Allocation is distributed through demand and destruction. It does not isolate one bookkeeping mechanism or prove a cache would help. Each request constructs its own evaluator; no persistent state was added. |

The JSX graphs differ particularly in composition: reconstructed capture is
255/378 visible semantic samples (67.5%), current 242/2364 (10.2%), while the
current graph has more downstream relation and declaration activity. Similar
absolute capture counts do not prove equal capture operations, and the brief
reconstructed worker has much narrower coverage. Annotated/contextual broad
prelude/read/relation proportions are comparatively similar across revisions.
The current flow-finalization path has a single visible annotated exclusive
sample (raw line 57057), insufficient to rank that operation as a bottleneck.

Concrete annotated exclusive leaves include current Lexer::next_controlled at
raw line 59196 (10), SmallVec AST-value drop glue at 59999 (27), and madvise at
60160 (16); reconstructed lexer at 31608 (14), _nanov2_free at 32377 (9), and
DemandRecipe drop glue at 32448 (9). These are individual accounted residuals,
not the collapsed symbol totals above. They connect allocation/release and
syntax work to visible call paths without assigning them to a single phase.

This combination supports **more sustained demanded semantic work**, especially
for JSX, alongside changed public gap/coverage outcomes. It does not demonstrate
that one of the 47 changed files caused the historical regression, nor separate
necessary demand from redundant acquisition. No whole-checker audit was performed.

Under ENVELOPE.md's local single-operator service on a shared laptop with large
projects, Ousterhout's measurement-before-complexity principle favors preserving
the existing ownership boundaries until equivalent-work evidence identifies an
avoidable cost. **No safe optimization is established by this diagnostic.**
No caching, persistent semantic state, declaration index, skipped acquisition,
additional census or other follow-up experiment is selected or implemented here.

## Cleanup, preservation and validation

| Image | Private runtime | Service PID / generation | Scoped stop and actual exit |
| --- | --- | --- | --- |
| current | `/tmp/cn1j-c-65e621bd` | 1683 / 1 | pass; runtime removed |
| reconstructed | `/tmp/cn1j-r-c55b9699` | 8643 / 1 | pass; runtime removed |

Status/doctor and ps/lsof checks bound each service to the copied executable,
actual compiled build, absolute corpus configuration, stable start/PID and
runtime. Image hashes were checked before/after each request outside timing.
Cleanup captured exact-image process identities before scoped references-stop,
confirmed PID exit and no matching service afterward, and joined all launched
query/sampler/administrative/host children. Missing saved PID was never used as
proof. The second schedule began only after first cleanup and corpus verification.

Preservation fingerprints maintained/historical files, earlier .cc/temp evidence,
tools/distribution, generated current slots, source bytes/modes/path presence,
release image, HEAD/index/status and accumulated diff. Final audit compares all
initial entries, allowing only this new report and C-N1j's current status. Exact
986-source enumeration, both archived source sets/images/identities and all
three corpus brackets are checked separately. HEAD stays
`1d203535f29620e7c2c131ac127fafcad05e519f`; accumulated implementation remains
uncommitted. No branch/index operation, commit, merge or release occurred.

| Registered check after collection | Run | Verdict |
| --- | --- | --- |
| format | vrun-10da65f9-a2eb-41bc-9c74-77e3b57c22d3 | passed |
| lint | vrun-30794912-7104-4b4a-a1cc-2e090bd49454 | passed |

Format/lint validate maintained code, not causality or acceptance. No other new
registered check or build was invoked. The concrete invariant audit checks
unchanged historical/source/image/index state, the two-document edit boundary,
34 fixed exact-output slots, eight samples, foreground receipts/cleanup,
no timed-window overlap from other receipted foreground task launches, and no banned compiler/edit/Q5
invocation. Snapshot directories contain prepared code as well as executed code:
only argv launch receipts establish execution, including imports snapshotted in
the launch bundle. The inherited preflight copy remains prepared-only.

## Binding gates and receipt index

Attempt-02 still passes 16/16 journeys per path, all five native/C-N0 Q4 summaries
and the **2304061440-byte** settled footprint below **2471798784**. Its original
1.5× threshold and these six failures remain binding:

| Historical attempt-02 breach | Ratio to original C-N0 |
| --- | --- |
| Warm contextual member r1 | 1.7587076817707104 |
| Warm JSX member r1 | 4.131853800384599 |
| Warm annotated member r2 | 1.7631556611434094 |
| Warm contextual member r2 | 1.6048408395726983 |
| Warm JSX member r2 | 4.158803365388618 |
| BackendModelInfo Q5 direct r1 | 1.6169440350495288 |

Neither failed acceptance checkpoint was reopened. Q5, settled-memory acceptance,
TypeScript captures, blocked N8c work and Part V were not rerun or advanced.
The charter's non-goals exclude optimization and production/tools/fixtures/
distribution changes, commits, merges and releases. No such action is proposed
as part of completing this report.

All new scratch lives in [C-N1j](../.cc/temp/c-n1j/):

- [Reuse admission](../.cc/temp/c-n1j/reuse-admission.json), copied images and inherited identities under images/; source-map.json links unchanged old archives.
- [Initial preservation](../.cc/temp/c-n1j/preservation-before.json), current-file-states.json, source-current.json, index-before.json and git-*-before/.
- [Offline preflight](../.cc/temp/c-n1j/offline-preflight.json), offline-historical-accounting.json and refined counterpart; admission failures and revision snapshots remain retained.
- [Schedule ledger](../.cc/temp/c-n1j/schedule-ledger.json) and [command ledger](../.cc/temp/c-n1j/command-ledger.md).
- Corpus-verification-before.json, corpus-verification-between.json and corpus-verification-after.json; verifier-children/ retains raw read-only Git streams and clocks.
- [Current result](../.cc/temp/c-n1j/measurements/current/controller-result.json) and [reconstructed result](../.cc/temp/c-n1j/measurements/reconstructed/controller-result.json); each measurement tree retains requests/, samplers/, profiles/, identity/, host/, service-identity.json and cleanup.json.
- [Call-graph accounting](../.cc/temp/c-n1j/profile-accounting.json), [source/stack summary](../.cc/temp/c-n1j/profile-summary.json), [timing pairs](../.cc/temp/c-n1j/timing-comparison.json), and [host context](../.cc/temp/c-n1j/host-summary.json).
- validation/format and validation/lint hold full terminal receipts and raw streams; [original final invariant audit](../.cc/temp/c-n1j/invariant-audit-final.json) and artifact-index.json bind the pre-review document revision. [Review preservation audit](../.cc/temp/c-n1j/review-01/audit.json) binds the corrected documents and verifies original artifacts remain unchanged.

Tasks t1/t2/t3 deliver admission, complete bounded collection, and this comparison.
AC1–AC3 have admission/preflight/full request evidence; AC4–AC5 have reconciled
profiles and source-correct interpretation with explicitly missing Q4 semantic
coverage, incomplete ancestry and unresolved causal attribution; AC6–AC8 have
cleanup/preservation and unchanged historical gates. Completion of the diagnostic
does not prove performance acceptance or justify an optimization.

## Round-one optional advice

The owner reports review passed. All IDs below share the prefix
`run-427749f4-da87-4127-9a24-8adc88172686.archived-profile-comparison:round:1:reviewer-1:`.

| Advisory suffix | Disposition | Change |
| --- | --- | --- |
| 1 | addressed | Corrected ledger chronology, disclosed both corpus-bracket overlaps and helper revisions, and limited the no-overlap claim to receipted foreground launches. |
| 2 | addressed | Added per-image, per-compiler stream binding through exact saved receipts; preserved the original overbroad field and all inherited evidence. |
| 3 | addressed | Explained the algebraic reconciliation limitation and heuristic allocation grouping; rechecked the unchanged refined parser against the full historical thread list and 3664/210/2922 evidence. |
| 4 | addressed | Compared Q4's 1.10 direct and 1.15/1.42 warm control ratios with the annotated/contextual range, without treating them as a host-only correction. |

The review follow-up changes only this report and C-N1j's current status.
New evidence lives under review-01/; original receipts, helpers, profiles and
indexes remain unchanged. It ran no query, sampler, service, build, TypeScript
compiler, corpus recollection or product validation. Existing passed registered
format/lint remain the product-check evidence. No delivered behavior changed,
so no new semantic RED/GREEN was needed. Review checks verify source/modes/index,
images, prior evidence and the two-document boundary; no acceptance gate advances.
