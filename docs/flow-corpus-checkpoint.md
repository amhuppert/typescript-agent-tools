# C-N1: post-narrowing corpus checkpoint

**Checkpoint verdict: FAIL. Part V remains stopped.** Measured on 2026-10-27,
uncommitted above `1d203535f29620e7c2c131ac127fafcad05e519f`. The single registered
attempt completed: direct 10/16 and service 10/16 passed. All twelve member
samples fail the unchanged JSX-only reason policy, and five warm-service member
samples exceed the 1.5× timing bound. The five type roots retain their C-N0/native
summaries in both rounds and paths. Q5 and its settled-footprint gate are
**blocked**, not passing, because the registered journeys failed.

This completes the bounded measurement/evidence work, not capability F or phase
acceptance. No repair, new expectation, threshold change, confirmation run,
compiler experiment, full Rust rerun, commit, merge or release occurred. No
behavior-first RED was added because this increment measures existing behavior;
all new scripts are throwaway evidence processing, not repository tests or native
conformance proof. The owner reports that the blocking Opus 5.5 xhigh review
passed. Both optional advisories are addressed below; no fresh review of these
documentation-only refinements is claimed. Review acceptance of the evidence
does not change the failed checkpoint verdict.

The governing [C-N1 selection](flow-plan.md#checkpoint-c-n1-corpus-after-n9)
and run charter's `failure-handoff` invariant require this stop. Their later
explicit authorization governs over historical proposal-only ticket wording.
The [N9 owner dispositions](flow-plan.md#owner-disposition-before-n9-2026-10-27)
remain in force: weak-target internal attribution is unmeasured; the incomplete
native-failure matrix, transport reproduction and partial oracle assets remain
blocked/unaccepted. Presentation/admission/fidelity, binder, service and test
infrastructure advisories retain separate ownership.

## Provenance and preservation

The operating envelope remains ENVELOPE.md's single operator, local CLI/service,
shared laptop and large hostile-data project. Applying the Ousterhout skill here
means keeping failures visible and retaining the existing decision owners; this
measurement introduces no production abstraction or fallback.

The unchanged scratch verifier ran with new labels `c-n1-before` and
`c-n1-after-journeys`; both exited 0 with `passed:true`, no failures. The second
bracket follows the completed service teardown. No corpus was reconstructed.

Original: `/Users/alex/github/typescript-agent-tools/.worktrees/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-f03075/.cc/temp/command-center-aa484f4-corpus`.

Local: `/Users/alex/github/typescript-agent-tools/.worktrees/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-3-746a03/.cc/temp/command-center-aa484f4-corpus`.

Both HEADs are `aa484f422f00dfb64967d2008fac3c4f9a92538e`. Both content digests remain
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
The original `.git` digest remains
`04d63c92fc716a4be4ec0af70cd8d9efc4f4965dca9de4f200a8a6cb5fc17d37`.

Each bracket checks 6,258 tracked blobs against the commit, independent local
inodes, all relative symlinks, generated inputs and their absences, both manifests,
raw captures and exact source accounting. There are 8,071 directories, 73,482
files including 5,506 in `.git`, and 103 symlinks. Only the local `.git/index`
differs, as allowed by the pre-existing verifier; no other Git difference exists.
The dependency inventory has 61,710 files, 1,518,400,874 bytes and 103 symlinks.
All 7,968 captured inputs match: 7,879 remapped from the original prefix into the
local copy, plus 89 external default libraries retaining their actual absolute
identities. Both 7,639-program-file manifests and their locks match. The runner's
original-prefix check was not substituted for this independent proof.

Dependency inventory SHA-256: `b9bc5b66707f801d47e389b3070d9645da790177365f1160227b92f6d733fc97`.

| Frozen artifact | SHA-256 |
| --- | --- |
| snapshot-provenance.json | 348196e9fa3eb2a51dcf34cac1d4d38b5b27e7a47d53f1508d907e0d6e04e25b |
| input-manifest.json | b1664a530e0485856b9b08908017f33004ce8979922708e56b2092c2ed8fe039 |
| single-threaded-native/artifact-hashes.json | d94ec153e3de84ed98a06ab2c7aaeca16031d17cc69f1f5e377c18dc48f79470 |
| single-threaded-native/input-manifest.json | e48d09ec7f968b584048b265543f0b9b16fe72aea1925d4bb03e74c6311d10cb |
| single-threaded-native/member-observations.json | c489675b283a0007b90dc535b627db89c8cd97ece4886cc0d6575ac1f9752c0a |
| single-threaded-native/no-truncation-observations.json | 1f777ec60dc1c9aaeec9e1330f4b9f2e2fdc31c9850cbc631a27b637b7e5c850 |
| single-threaded-native/observation-summary.json | f036b0ee0fe3adb019ffa0ee6559337be2d5d16bfcac95946308cf5a7e389625 |
| single-threaded-native/profile-provenance.json | c552136ded448910560145343099a3d8273d322113938410596001c3364acf2c |
| single-threaded-native/type-observations.json | 485d2b2bc9ff7bed40c62ed9595cceed2369066cc5de7451e6d6ed4a4129f50e |

Before measurement, `preservation-before.json` fingerprinted 19,808 pre-existing
files (bytes, SHA-256 and mode), including 13,119 prior scratch assets, source,
tests, maintained tools, fixtures, goldens, historical evidence, agent/plugin
surfaces and the N9 debug binary. `pre-checkpoint.diff` and
`git-status-before.txt` retain the existing patch and file inventory.
The final `preservation-after.json` verifies these bytes; only the current plan
and the three registered current-report slots are authorized to differ.
Corpus trees are covered independently by the two full verifier brackets.
C-N0 and N9 evidence and all pre-existing C-N0 assets remain byte-for-byte intact.
New outputs from old scratch tools use unique `c-n1-*` names and are archived
under the receipt root; new scratch code exists only under `.cc/temp/c-n1/`.

## Build, execution and receipts

Receipt root: [`.cc/temp/c-n1/attempt-01/`](../.cc/temp/c-n1/attempt-01/).
Each executed stage has exact argv, UTC start/end, stdout, stderr, exit and artifact
hashes in its own `receipt.json`. The initial preservation manifest supplies
per-file source/test/tool/prior-evidence hashes; the build report binds the release
binary's source inputs. `artifact-hashes.json` indexes the original completed
attempt's receipts, scripts and document revision; it remains immutable.
The review follow-up's `verification.json` separately hashes the revised documents
and new provenance annotations. These local raw artifacts, not rounded prose,
own the numbers.

Each stage directory now has an `artifact-origins.json` sidecar distinguishing
its command-produced files, collector streams/observations, post-stage validation
reads and inherited copies, with producer, source path and SHA-256. The original
collector copied every available `c-n1-*` scratch artifact into each finishing
stage, so an original receipt's hash list is an archive inventory, not a list of
that stage's outputs. An inherited file can come from a concurrently executing
stage. For example, `identity-before/corpus-verification-c-n1-before.json` is
produced by that stage; the same bytes in `journeys/` are inherited. All original
receipts, raw artifacts and the collector script remain unchanged. The sidecars
are retrospective annotations, not new measurement receipts.

Release binary SHA-256: `960af041beae11b8416f569a8421a1865061a3ee4d006c82b13a8218e3204fa8`.

Current source manifest: 986 files, SHA-256 of `JSON.stringify(sourceHashes)`
`7bb002ca1ae0be3980f3973e806217569fa6e5a68027f2f600dbd6475f81c874`.

C-N0 source manifest: 982 files, digest
`57cb0fb01da837b18341ba5e122e06ff06ee95642398b6627b1c0836ad1e0894`;
C-N0 release binary
`e0208f6c0254c012e350e83016e67486d6ce563502cc8c414a860e4624957939`.

Preserved N9 debug binary: `63863c5ba69db3dec67aa045ee888ef6b90eb2675ca6a358f0e1379d9be31f58`.

Exact registered argv:

```text
cctl validate run native-corpus-journeys --queue-if-busy --scope full
```

Run `vrun-2e028135-b79b-4b7d-99fe-f0922e2ed3ca` is terminal **failed**, exit 1,
full requested/effective scope. Receipt interval:
2026-10-27T14:18:26.799706Z–14:28:39.925833Z. The wrapper captures build inputs,
uses `cargo build --offline --release --jobs 2 --bin tsparse`, then resources-mode
direct and service replays, two rounds each. It uses Node heap 512 MiB. No runner
was invoked directly as a replacement. No TypeScript compiler was run or native
capture refreshed. The wrapper's failure output is retained in `journeys/stderr.txt`
and the durable terminal response in `journeys/terminal-validation.json`; returned
stdout is empty. Both reports and build inputs were copied immediately upon
terminal observation, before any later stage. No retry occurred.

Local and canonical main wrapper bytes match the required identities:

| Wrapper | SHA-256 |
| --- | --- |
| scripts/validate/native-corpus-journeys-full.sh | 269101e1b77044025224f7f1d71fb189037879733cecafffefa00e92a9efa428 |
| scripts/validate/common.sh | 8f9a387e8e4798cf0621ea322987e0524370014d7b57c5bc7c0452d6c0f6bad8 |

Toolchain matches C-N0: rustc 1.99.1 (Homebrew,
`58cf8f9c35b355199727627d07ae34a4e2846d67`, LLVM 23.1.4), cargo 1.99.1,
Node v24.16.0, x86_64 Darwin 24.6.0. RUSTFLAGS and encoded flags are unset;
TSPARSE_MAX_MEMORY_MB and TSPARSE_QUERY_TIMEOUT_MS remain unset. Reported service
limits are 6,144 MiB and 60,000 ms. No target override was used.

| Executable | SHA-256 |
| --- | --- |
| rustc | b81938e1cb5bc1459f11f2b7dfff3c7655ffdb739bd106fdfde40f7e31f7c4cd |
| cargo | 74746e59b1d39f8bf3f98eb0793376f1d3acbec42ba9d74ecfd9b7833e42f38d |
| node | 47483a524a057d93e246bb0e63867e2b4d189810aef53a6978d9e708a3d0f453 |

| Maintained tool | SHA-256 |
| --- | --- |
| tools/native-corpus-journeys.mjs | ad83ce38027e23ddc51278788dd560ae8304cc55b1070c96b49311424cda06c5 |
| tools/native-corpus-resources.mjs | 9aac7573f5b24763a5208db158b8fce005e182361ce92891170c8728b3a7472a |
| tools/native-corpus-comparison.mjs | 40335e2c3c5531253e8585c44eff7037864dabfaafb4c8c115a5b513e657056c |
| tools/type-corpus-capture.mjs | c533fc29daaa6fc72f772e049ea0b8c66980047bd94d0c7e6e487f569baf13a2 |

| Preserved raw C-N0 artifact / scratch tool | SHA-256 |
| --- | --- |
| native-corpus-direct-c-n0.json | f17a9723ca9e0cf5f63bc0d212568d45cd909ac748e976524b0e3ad448f827e2 |
| native-corpus-service-c-n0.json | 47e0d81dbb9871994128a5436f981ae9319c653b1ef3bbc8ca35445a2b2d04b1 |
| native-corpus-build-inputs-c-n0.json | a1109cc5ef91a866f4642186c57aac7838bccc4d481fdbdf4bcd5515041d5542 |
| constructs-c-n0.json | 84f7b4a74522906e05a65841091227b2c0542ad3a180a1e5e1c84e38f8948b76 |
| journeys-summary-c-n0.json | 4655a6eb058a6e11dc458926bbfc23e14d2c31fa8c5a9c18d3b2e7977d6731b4 |
| corpus-verification-original-baseline.json | 8ed62060c900a037ecc96a50a5f3422e4c49ad5038c6b07e1db37e093cd919f6 |
| verify-local-corpus.mjs | 72c1e604aa202fd1610a0286c07914b842039386815d123d5537bbfc059ed680 |
| summarize-journeys.mjs | ec9322d25e84f106ad0deb692b9944c0c10f78b408b132d0d03bcc4501940107 |
| measure-constructs.mjs | 4970fd40e8417711318090b818263af9e1cc4bfd97b80ca55f5285ca1f68295a |
| host-snapshot.sh | e2d11abdd4c96d108c8c3a93d582d83884b5c09aa14683321d71c1d08a5ddf39 |

| Current raw artifact | SHA-256 |
| --- | --- |
| native-corpus-current.json | 84bf606d32d0d7a438e91cd32d05abba8c725d7575e12549f3afa49a21dc6cf5 |
| native-corpus-service-current.json | 3cf8eeb4e0fd763710ac089a3a681bec50c74a6910cbc945d3f0e842919b66c5 |
| native-corpus-build-inputs.json | fa1994337b2dfd2b50de8716226c38c27ed6864aac9ac66d1ba1bc21277ddb15 |

## Exact correctness and pairing

The unchanged comparator permits only `jsx_typing_required` at every gap root
and secondary cause, requires native candidate membership and no omitted causes,
checks outcome/exit, then exact declaration and occurrence ranges. All member
samples stop at `unexpected semantic coverage gap`. No allowance was added.
The existing summarizer could consume all results because each retained its
coverage/type schema; it ran with label `c-n1-main` on archived report paths.
Its rounded elapsed output is not used for timing decisions.

Independent read-only assessment checks the range obligations even though the
comparator stops earlier. All member gaps are native candidates, no causes are
omitted, all outcomes are `partial`/exit 1 with no signal, and no root or secondary
cause contains `flow_required`. Output uses `--limit all`, with zero
`unsearchedMembers` and no display truncation reported. Type queries are `found`,
exit 0, issues empty, exact native summary equality. No resource-monitor failure
or timeout is reported. The no-flow observation is limited to these measured
answers; Q5 remains unmeasured.

| Q3 journey (same in both paths/rounds) | C-N0 established / native | C-N1 established / native | Current roots | Current secondary causes | JSX-only exact ranges |
| --- | --- | --- | --- | --- | --- |
| annotated-member | 5 / 7 | 7 / 7 | JSX 2; unsupported_semantic_form 2 | JSX 2; unsupported_semantic_form 2 | PASS |
| contextual-member | 5 / 7 | 7 / 7 | JSX 2; unsupported_semantic_form 2 | JSX 2; unsupported_semantic_form 2 | PASS |
| jsx-member | 2 / 9 | 2 / 9 | JSX 6; unsupported_semantic_form 1 | JSX 3; unsupported_semantic_form 1 | FAIL: requires 3 after 6 permitted omissions |

`range-assessment.json` preserves every normalized actual and expected group,
including declaration spans. The missing JSX-member occurrence is
`src/features/session-workflow/components/inspector/TasksSection.tsx:309:38–309:56`.
Its gap is not an allowed JSX reason, so it cannot be subtracted from the native
group. The two non-JSX gaps in each annotated/contextual result are candidate
locations outside that target's native occurrence group; the ranges happen to
match, but the reason-policy failures still stand.

All 16 same-round direct/service triples `(exit, stdout, stderr)` are identical;
all eight round-1/round-2 triples match on each path (16 round comparisons).
The runner checks service pairing only after correctness, so the six failed
member pairs were independently checked in `assessment.json`. Byte equality of
failed answers is reproducibility evidence, not correctness acceptance.

Every Q4 hash below equals C-N0 and the native capture on all four samples.
`predicate-callback` uses `no-truncation-observations.json`, exactly as the runner.

| Q4 root | Summary SHA-256 |
| --- | --- |
| annotated-member | b037bd356edd651bfb12056c887e375f004040f120d2d3e4c53b1fe05066565f |
| contextual-member | f599437112327dd96f03c8e345d2749cf078d2ec88756604485c1f1c076ac2d6 |
| inferred-factory | 51f9b4b4f017917ed18004be8c97a76f6a24a5b87982792fc85d711cf03d9584 |
| jsx-member | dc4b6520055b1601adc4c65aacd8c2c8093dc930b3eff8be868c9482c8d3974c |
| predicate-callback | 284f5c3f7949b36cf7022794fe7938d75ea7bd5f5ea7ecfae7fab2bd6ca68171 |

## Per-sample elapsed comparison

Each ratio is current `elapsedMilliseconds` / the corresponding **unrounded**
C-N0 value, paired by mode, operation, id, exact argv/path and round. All 32
argument arrays and capture identities match their baseline partners. Raw values
are reproduced below; ratios are displayed to nine decimals and decisions use
full precision. `within` means only the timing bound passed, not that a failed
answer became acceptable. The one cold sample is disclosed separately and
excluded from the warm gate; round 2 supplies that row's warm check.

| Path | Operation / target | Round | C-N0 ms | C-N1 ms | Ratio | Time verdict |
| --- | --- | --- | --- | --- | --- | --- |
| direct | member / annotated-member | 1 | 11189.465952 | 15969.776688999998 | 1.427215272 | within |
| direct | member / contextual-member | 1 | 10823.689036 | 14169.588724999998 | 1.309127478 | within |
| direct | member / jsx-member | 1 | 8587.22695 | 11928.767076000004 | 1.389129127 | within |
| direct | type / annotated-member | 1 | 7874.391957 | 9380.174961999997 | 1.191225305 | within |
| direct | type / contextual-member | 1 | 8246.015088 | 9217.232629000006 | 1.117780228 | within |
| direct | type / inferred-factory | 1 | 8311.017815 | 9494.242505000002 | 1.142368205 | within |
| direct | type / jsx-member | 1 | 8153.234859000004 | 9196.967032 | 1.128014486 | within |
| direct | type / predicate-callback | 1 | 8269.127119000004 | 9556.713964999988 | 1.155710128 | within |
| direct | member / annotated-member | 2 | 10929.917354000005 | 14061.663230999999 | 1.286529694 | within |
| direct | member / contextual-member | 2 | 11065.468912000011 | 14162.626911 | 1.279893968 | within |
| direct | member / jsx-member | 2 | 8610.956284 | 12059.955216999995 | 1.400536110 | within |
| direct | type / annotated-member | 2 | 8216.249244999999 | 9430.755508000002 | 1.147817602 | within |
| direct | type / contextual-member | 2 | 8152.081117000009 | 9868.36806399998 | 1.210533595 | within |
| direct | type / inferred-factory | 2 | 8490.260951000004 | 11500.71763899998 | 1.354577640 | within |
| direct | type / jsx-member | 2 | 8170.026477000007 | 10446.764844999998 | 1.278669644 | within |
| direct | type / predicate-callback | 2 | 8211.667990999995 | 10785.836443000007 | 1.313476928 | within |
| service | member / annotated-member | 1 | 12356.870741 | 18098.950564 | 1.464687213 | cold observation |
| service | member / contextual-member | 1 | 3000.695642999999 | 6386.747672999998 | 2.128422350 | **FAIL** |
| service | member / jsx-member | 1 | 673.1195820000012 | 3679.3312430000005 | 5.466088555 | **FAIL** |
| service | type / annotated-member | 1 | 327.63570099999924 | 449.2450250000038 | 1.371172383 | within |
| service | type / contextual-member | 1 | 324.0817700000007 | 407.37063599999965 | 1.256999541 | within |
| service | type / inferred-factory | 1 | 380.75552700000117 | 503.45923700000276 | 1.322263766 | within |
| service | type / jsx-member | 1 | 323.29059600000255 | 397.0514540000004 | 1.228156522 | within |
| service | type / predicate-callback | 1 | 333.0755539999991 | 436.0048939999979 | 1.309027002 | within |
| service | member / annotated-member | 2 | 2993.771527000001 | 5468.878135999999 | 1.826752004 | **FAIL** |
| service | member / contextual-member | 2 | 3063.8943880000006 | 5502.6061830000035 | 1.795951650 | **FAIL** |
| service | member / jsx-member | 2 | 668.0789210000003 | 3234.942891999999 | 4.842156803 | **FAIL** |
| service | type / annotated-member | 2 | 326.8721800000021 | 477.7691029999987 | 1.461638929 | within |
| service | type / contextual-member | 2 | 321.06569899999886 | 416.1467699999994 | 1.296142102 | within |
| service | type / inferred-factory | 2 | 379.0207999999984 | 498.45804399999906 | 1.315120553 | within |
| service | type / jsx-member | 2 | 322.8352589999995 | 418.98563999999897 | 1.297831102 | within |
| service | type / predicate-callback | 2 | 323.81951599999957 | 410.34427600000345 | 1.267200572 | within |

All 16 direct elapsed samples are within 1.5×. All ten warm Q4 service samples
are within 1.5×. All five warm Q3 service samples breach it. These are measured
failures on this shared-laptop run, not waived by host load or averaged away.
The cold Q3 annotated-member ratio is an observation, not a second warm sample.
No specific collector fault was observed, so no confirmation rerun was justified.

## Conditional Q5 and memory: blocked

The registered direct report is `replayComplete:true`, **`passed:false`**; the
service report likewise completes and fails. The unchanged `measure-constructs.mjs`
requires both direct flags true. It was therefore not invoked. Both rounds on
both paths, sites/literals/examined, gap composition, equality booleans and all
Q5 memory samples are absent for C-N1. No report `complete` flag is used to
claim the independently required equality gates. The old site/gap counts below
are product observations, not native expectations or targets to force.

| Q5 target | Fixed root | C-N0 sites / gaps | C-N0 direct ms r1 / r2 | C-N0 warm ms r1 / r2 | C-N1 |
| --- | --- | --- | --- | --- | --- |
| ApiError | src/lib/api/errors.ts:36:18 | 176 / 3384 | 25676.025695 / 25530.282536 | 17733.758931999997 / 17321.85106299998 | blocked; no ratios |
| BackendModelInfo | src/lib/agent-backends/descriptor.ts:186:18 | 9 / 5368 | 27911.286079 / 27812.112575000006 | 19852.061709 / 19820.20219500002 | blocked; no ratios |
| PortableMcpConfig | src/lib/agent-backends/portable-mcp.ts:31:18 | 103 / 2325 | 22079.845198000003 / 21906.258906000003 | 13601.291668999998 / 13384.140796000022 | blocked; no ratios |
| SpecRevision | src/lib/specs/schemas.ts:1416:13 | 95 / 5701 | 28262.938613000006 / 28285.911867999996 | 20322.786836000043 / 20594.561977999983 | blocked; no ratios |

Request settings remain the planned `--project tsconfig.native-corpus.json
--constructs --at ROOT --json --limit all`, default universe and resource limits.
No Q5 service was started. Consequently no after-Q5 verifier is applicable; the
post-journey verifier is the final executed-stage corpus bracket.

| Seconds after final Q5 query | C-N0 phys_footprint bytes | C-N1 |
| --- | --- | --- |
| 0 | 2354094080 | blocked |
| 10 | 2354094080 | blocked |
| 30 | 2354094080 | blocked |
| 60 | 2354094080 | blocked |

The settled-memory gate remains **≤2,471,798,784 bytes**, exactly
1.05 × 2,354,094,080 at 60 seconds after the same Q5 sequence. It is **blocked**.
Journey RSS cannot substitute. The direct peak RSS, monitor output (including
peak footprint), and available after-query service RSS remain in the raw reports.
Service RSS is unavailable for failed member rows because the runner samples it
after its correctness assertion; those missing samples were not manufactured.

| Journey | Direct peak RSS bytes r1 / r2 | Direct peak footprint bytes r1 / r2 | Service after-query RSS bytes r1 / r2 |
| --- | --- | --- | --- |
| member / annotated-member | 2482585600 / 2704605184 | 2691649536 / 2650615808 | unavailable / unavailable |
| member / contextual-member | 2707202048 / 2712313856 | 2656636928 / 2661552128 | unavailable / unavailable |
| member / jsx-member | 2711257088 / 2706796544 | 2662797312 / 2651324416 | unavailable / unavailable |
| type / annotated-member | 2710380544 / 2711654400 | 2654511104 / 2656960512 | 1839861760 / 2031857664 |
| type / contextual-member | 2709983232 / 2714431488 | 2666897408 / 2675040256 | 1840705536 / 2031910912 |
| type / inferred-factory | 2712252416 / 2457137152 | 2656014336 / 2679308288 | 1839456256 / 2030665728 |
| type / jsx-member | 2717011968 / 2709573632 | 2650607616 / 2664312832 | 1841737728 / 2032525312 |
| type / predicate-callback | 2705879040 / 2709909504 | 2646720512 / 2654482432 | 1836855296 / 2027425792 |

## Host, sampling limits and cleanup

Hardware matches C-N0: MacBookPro16,1, Intel i9-9880H, 8 physical/16 logical cores,
16 GiB, Darwin 24.6.0. Before this run memory-pressure free percentage was 60%,
versus C-N0's 73–75%; after the run it was 69%. C-N1 had two Codex app-server
processes, next-server, Chrome, Firefox/Playwright and unrelated time-tracker
validation work; an unrelated time-tracker tsparse service was present before
measurement and was not touched. Host snapshots retain exact process/load data.
The post-run host snapshot overlaps the identity verifier, so its load is not
an isolated query sample. Per-query load comes from the preserved runner rows.

Direct one-minute load across before/after query samples: 3.790039–6.339844.

Service one-minute load across before/after query samples: 5.593750–6.471680.

C-N0 journey load was approximately 2.49–3.19 and its Q5 load 1.55–2.64. Both
are single shared-laptop runs, two rounds, with limited variance evidence. C-N1's
new release compilation also precedes replay; C-N0's release build was already
current. Compiler/load/thermal effects are not isolated. A lightweight five-second
`ps` observer recorded builds and exact service identity during this attempt;
that observer is additional measurement overhead. No competing build or validation
of this worktree's target was launched or observed. No unrelated work was stopped.
These differences limit causal performance attribution, not the predeclared gate.

The only measured private service used release binary
`target/release/tsparse`, corpus cwd as above, exact client configuration spelling
`tsconfig.native-corpus.json`, runtime `/tmp/tsparse-corpus-McCGW7`, PID **19164**,
build `18e268b07fa02c18-2bad`, generation **1**, idle limit 120 seconds.
`private-service-identities.jsonl` records its exact executable/absolute server
configuration/runtime before stop. All available status observations retain the
same PID/generation/build; the five-second process samples show one PID throughout.
For failing member calls the runner skips per-call status, so observation is
bounded by these samples and successful type-query statuses, not a new lifecycle
instrumentation claim. All answers still match direct and repeated bytes.

The runner's existing scoped `--project tsconfig.native-corpus.json
--references-stop` returned exit 0, stdout `stopped: pid 19164`, empty stderr;
it confirmed `processExited:true` in 1532.8988310000059 ms. A subsequent exact-PID
check found no process and the runtime directory absent (`cleanup.json`). No
fallback kill, broad matching, orphan cleanup or unrelated service stop was used.
The supervised command settled before handoff; no measurement process was left
running. No Q5 process/service exists to clean up.

## First actionable causes and bounded disposition

1. Annotated/contextual member failures expose two pending async/generator
   signature checks. Roots are `active-wait-production.ts:62:13–62:20` and
   `actor-implementations.ts:1629:7–1629:14`; secondary causes are
   `active-wait-dispatch.ts:173:5–176:6` and
   `actor-implementations.ts:1509:7–1521:8`. Their exact message is
   `native async/generator signature annotation checks are pending`.
   The unique emitter is
   [`check_signature_declaration_completion`](../src/project/semantic/evaluation/type_checks/signatures.rs:68),
   port owner of `checkSignatureDeclaration`: after checking an explicit return
   annotation, the async/non-generator or valid-generator branch returns
   `UnsupportedSemanticForm` (lines 100–110). That source is unchanged from HEAD.
   The same root locations were `flow_required` gaps in C-N0; the new results
   expose a later pending dependency. This is source/output evidence, not a
   measured internal acquisition stack or a newly attributed N8c failure.
2. JSX member failure reports `native contextual JSX acquisition requires
   excluded JSX typing` at TasksSection's missing occurrence, with secondary
   range `TasksSection.tsx:207:11–418:14`.
   [`source::reference_context`](../src/project/semantic/source/narrowing.rs:197)
   emits `ContextRecipe::Pending` for JSX parents (line 367), and
   [`contextual.rs`](../src/project/semantic/evaluation/contextual.rs:348)
   maps Pending to `UnsupportedSemanticForm`. Both files are unchanged from HEAD.
   Even though the message mentions JSX, the reason is not the allowed reason;
   neither comparator policy nor the observation was rewritten.
3. Warm member time rose to 1.795951650–5.466088555× baseline. Within the same
   elevated-load run (one-minute averages approximately 3.8–6.5), every direct
   sample and every warm Q4 sample stayed at or below 1.461638929×; only warm
   member samples breached. This in-run contrast argues against host contention
   alone as a sufficient explanation and focuses the next diagnostic plan on
   member-specific work and its interaction with service/cache behavior. It
   does not isolate newly acquired semantic work, cache behavior, contention
   sensitivity or build/thermal effects, and establishes no internal cause.
   Three within-bound observations have limited margin: direct annotated-member
   round 1 at 1.427215272×, warm Q4 annotated-member round 2 at 1.461638929×, and
   the cold annotated-member observation at 1.464687213×. Any future authorized
   attempt should retain those margins and the limited sampling evidence; the
   cold observation remains outside the warm gate. No runtime profiling, new
   compiler experiment or confirmation rerun was performed.

Return the gate to the owner. The next bounded action is a separately authorized
review of these three concrete gap locations and their acquisition/reason owners,
using the frozen outputs and existing source first, followed by a scoped repair
plan if selected. Independently disposition the member performance breaches with
an authorized diagnostic plan. Do not weaken the JSX-only comparator, bless old
Q5 counts, alter budgets, or rerun for a favorable sample. After authorized fixes
and their required RED/GREEN/native proof, a new labeled C-N1 attempt must satisfy
all exact and resource gates before Q5 or Part V can be accepted.

## Gate ledger and invariant audit

| Gate | Verdict | Evidence |
| --- | --- | --- |
| Original/local/remapped identity before and after executed stage | PASS | Both independent full verifier brackets, zero differences |
| Release/source/toolchain/default limits | PASS | Registered build inputs, hashes and unchanged after-replay checks |
| Registered native journeys | FAIL | 10/16 per path; all six member samples per path fail reason policy |
| Member native candidate membership / no omitted causes / exit-outcome | PASS | All twelve member samples; range-assessment.json |
| Member exact ranges after only permitted JSX omissions | FAIL overall | Annotated/contextual pass; jsx-member missing TasksSection occurrence |
| No flow_required in measured roots/causes | PASS for Q3/Q4 only | All 32 serialized outputs checked; Q5 blocked |
| Five Q4 native and C-N0 summary hashes | PASS | 20 type samples; predicate uses untruncated capture |
| Direct/service and round equality | PASS | 16 pairs and 16 round comparisons, including failed results |
| Resource collector / query resource failure | PASS for executed journeys | No resource error, timeout or signal reported |
| Every direct timing ≤1.5× | Within bound | 16/16 elapsed samples; member correctness still fails |
| Every warm service timing ≤1.5× | FAIL | Five member breaches; ten Q4 samples within bound |
| Q5 results, reason composition and explicit equality | BLOCKED | Registered journey prerequisite failed |
| 60-second Q5 phys_footprint ≤2,471,798,784 bytes | BLOCKED | Q5 sequence not run; RSS not substituted |
| Private service/process cleanup | PASS | Scoped stop, exit confirmation, absent exact PID/runtime |
| Protected pre-existing bytes | PASS | preservation-after.json; only owned current plan/report slots differ |
| Part V advancement | STOPPED | Checkpoint fail; owner disposition required |

Concrete invariant checks: `immutable-baseline` uses both verifier reports and
old-file hashes; `same-product` uses build binding, after-replay source/tool hashes,
protected-file inventory and sampled build PIDs; `honest-gates` uses all 32 raw
ratios, explicit equality/range checks and blocked Q5/memory entries;
`failure-handoff` is this fail verdict and current plan stop; `bounded-execution`
uses exact argv receipts, no compiler/repair/rerun commands and successful scoped
teardown. Read-only diagnosis did not change the product. No later-phase or
out-of-scope advisory work is accepted by this checkpoint.


## Round-one review advice

The owner reports review passed. Both optional advisories are **addressed** in
this documentation-only follow-up; the checkpoint remains **FAIL**, Q5/memory
remain blocked, and Part V remains stopped. Advisory IDs share the prefix
`run-8a41beac-52e0-4d72-b104-5aeee210cd76.corpus-checkpoint:round:1:reviewer-1:`.

| Advisory suffix | Disposition | Change |
| --- | --- | --- |
| 1 | addressed | Cause item 3 states the in-run direct/Q4 versus warm-member contrast, narrows the diagnostic focus without assigning a cause, and records three limited-margin observations for a future authorized attempt. |
| 2 | addressed | Each stage has an additive artifact-origins.json sidecar identifying its outputs, collector observations, post-stage reads and inherited copies, with origin and hash. Original receipts, collector and results remain unchanged. |

Verification is read-only hashing and arithmetic against the saved reports,
provenance-sidecar cross-checks and scoped diff checking. No behavior was changed,
so no behavior-first RED or engine/measurement rerun was needed. Follow-up
receipts are under `.cc/temp/c-n1/review-followup/`; the original attempt's hash
index remains the immutable record of the pre-review document versions.
