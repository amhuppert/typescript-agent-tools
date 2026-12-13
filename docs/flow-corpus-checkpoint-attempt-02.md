# C-N1h: corrected corpus checkpoint, attempt-02

**Checkpoint verdict: FAIL. Bounded measurement complete; Capability F incomplete and Part V stopped.**
The single registered attempt passes **16/16 direct and 16/16 service journeys** after C-N1a/b.
All five Q4 summaries still match native and C-N0, and all repeated/paired public outcomes match.
All five warm member samples nevertheless breach the original **1.5×** time gate.
Q5 was eligible and was executed once, including the original settled-memory sequence.
It adds one direct timing breach; its equality and no-flow gates pass. The required
60-second physical footprint passes at **2,304,061,440 bytes**. All original required
gates were measured; the six timing breaches determine the failed checkpoint.

This report measures later corrected code. The immutable [attempt-01](flow-corpus-checkpoint.md)
remains a failed checkpoint: 10/16 journeys per path, member correctness failures, five warm
timing breaches, and blocked Q5/memory stages. Nothing here repairs that historical result.
C-N1a/b's accepted proofs and C-N1c–g's bounded diagnostics remain unchanged. C-N1g's
disclosed missing baseline-controller snapshot and four advisory dispositions remain historical;
no optional diagnostic advisory was reopened.

The [selected C-N1h contract](flow-plan.md#c-n1h-repeat-the-corpus-checkpoint-after-the-correctness-fixes)
and the run charter authorize this new attempt. C-N1g's no-rerun exclusion bounded its completed
diagnostic. C-N1h explicitly makes correctness/identity the Q5 prerequisites; a separate timing
breach stops phase advancement but does not prevent completing eligible Q5 measurements.
These provisions govern over earlier proposal-only ticket wording. No repair, optimization,
new compiler/profiler experiment, native recapture, retry, rebaseline, full Rust rerun,
Part V implementation, commit, merge or release occurred. Opus 5.5 xhigh remains the selected
blocking review; this publication does not claim that review or owner acceptance has occurred.

The Ousterhout scope judgment uses ENVELOPE.md's single-operator local CLI/service on a shared
laptop and large hostile-data projects. The existing comparator and collector remain the owners
of their decisions. Preserving failures and exposing the measurement's limits adds no product
mechanism. Measurement-only and publication work has no new behavior to pin with a semantic RED.

## Corpus, source and build provenance

All three independent full brackets—before, after registered journeys, and after Q5—pass with no failures. Original corpus: `/Users/alex/github/typescript-agent-tools/.worktrees/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-f03075/.cc/temp/command-center-aa484f4-corpus`. Local corpus: `/Users/alex/github/typescript-agent-tools/.worktrees/ticket-proposal-typescript-navigation-analysis-and-editing-tools-for-agents-3-746a03/.cc/temp/command-center-aa484f4-corpus`. Both retain HEAD `aa484f422f00dfb64967d2008fac3c4f9a92538e` and non-git digest `0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`. The original Git digest also matches the immutable pre-copy baseline.

Each bracket checks both full trees, all 6,258 tracked blobs, independent inodes, symlinks, generated/configuration inputs, dependency inventory and native manifests. The dependency inventory remains 61,710 files, 1,518,400,874 bytes and 103 symlinks. All 7,879 captured inputs under the original prefix map to local bytes; all 89 external inputs retain exact absolute identity. Both manifests retain 7,639 program files. The existing verifier permits only the local `.git/index` difference; no other tree difference is accepted. The runner’s original-prefix check was not substituted for this proof.

The verifier adaptation changes output locations, retains the original `.cc/temp/c-n0/corpus-verification-original-baseline.json` read, and explicitly requires that baseline to exist. Its full adaptation diff and pre-execution bytes are retained. No baseline was reconstructed.

| Immutable C-N0 input | SHA-256 |
| --- | --- |
| native-corpus-direct-c-n0.json | f17a9723ca9e0cf5f63bc0d212568d45cd909ac748e976524b0e3ad448f827e2 |
| native-corpus-service-c-n0.json | 47e0d81dbb9871994128a5436f981ae9319c653b1ef3bbc8ca35445a2b2d04b1 |
| constructs-c-n0.json | 84f7b4a74522906e05a65841091227b2c0542ad3a180a1e5e1c84e38f8948b76 |
| native-corpus-build-inputs-c-n0.json | a1109cc5ef91a866f4642186c57aac7838bccc4d481fdbdf4bcd5515041d5542 |

Before execution, all three generated current slots were copied, hashed and matched against attempt-01 archives. Only these generated slots were replaced by the registered run; their prior archives remain untouched.

| Generated slot | Preserved old SHA-256 | New SHA-256 |
| --- | --- | --- |
| native-corpus-current.json | 84bf606d32d0d7a438e91cd32d05abba8c725d7575e12549f3afa49a21dc6cf5 | e66184278c29d2609389a7bef844b05ff72e6b98fb6d4bc378a4738529fea82e |
| native-corpus-service-current.json | 3cf8eeb4e0fd763710ac089a3a681bec50c74a6910cbc945d3f0e842919b66c5 | 3f8da0cab2e58a237ba1ab8a8b796759c006285d57e8139807b25b9e2644d3c6 |
| native-corpus-build-inputs.json | fa1994337b2dfd2b50de8716226c38c27ed6864aac9ac66d1ba1bc21277ddb15 | d71018d06ce6f9d6d0edf9be8b1c2ac4f8af4a9121c79424a2d68db74bd5748d |

Current source binding: **986 inputs**, SHA-256 of the runner's `JSON.stringify(sourceHashes)` **`ee2ba79b8233a8155fef57e91c4613330207a39b30012c076c015c38dbf3d9b4`**. Release binary: **`c4d0d31b7b9b6561663e8739797b2946aeb9aa881c7e3f7d4431ba4b81c9f100`**. Source and binary hashes match before Q5 and after both stages. HEAD remains `1d203535f29620e7c2c131ac127fafcad05e519f`; all accumulated implementation remains uncommitted.

Registered run **`vrun-4f257f85-2d14-4f9f-8fbc-5806e187bcb9`**, terminal **passed**, exit **0**, full requested/effective scope; `2026-10-27T22:04:20.965235+00:00` → `2026-10-27T22:08:12.453452+00:00`. Exact invocation:

```text
cctl validate run native-corpus-journeys --scope full --queue-if-busy --json
```

The canonical wrapper captures build inputs, invokes `cargo build --offline --release --jobs 2 --bin tsparse`, then the fixed two-round direct and service resource journeys. No other target build or registered validation was launched. The successful wrapper suppresses child console output; the complete terminal envelope has an empty `result.output`. The two complete raw reports preserve every query stdout/stderr/status/signal, timing, resource-monitor output and comparator result. They and build inputs were archived immediately after terminal observation. No oversized response occurred.

| Actual canonical file | SHA-256 |
| --- | --- |
| scripts/validate/native-corpus-journeys-full.sh | 269101e1b77044025224f7f1d71fb189037879733cecafffefa00e92a9efa428 |
| scripts/validate/common.sh | 0c037062344075b766c94b663ae3c0ff10601f11c8a3826387c744d7bb6865c2 |
| CommandCenter.json | 8f9c5ba4fbfc6e19c238775c7cec7b49ddfe46e1c3c3d517c5851c9ee1501c9d |

| Maintained measurement tool | Current SHA-256 | Same as C-N0 |
| --- | --- | --- |
| tools/native-corpus-journeys.mjs | ad83ce38027e23ddc51278788dd560ae8304cc55b1070c96b49311424cda06c5 | true |
| tools/native-corpus-resources.mjs | 9aac7573f5b24763a5208db158b8fce005e182361ce92891170c8728b3a7472a | true |
| tools/native-corpus-comparison.mjs | 40335e2c3c5531253e8585c44eff7037864dabfaafb4c8c115a5b513e657056c | false |
| tools/type-corpus-capture.mjs | c533fc29daaa6fc72f772e049ea0b8c66980047bd94d0c7e6e487f569baf13a2 | true |

The comparator differs from C-N0 because N9 retired the flow-required allowance before both C-N1 attempts. Its current JSX-only policy is unchanged throughout this attempt; C-N0 outputs remain immutable timing/summary baselines.

The runner’s tooling fields hash worktree copies, so they do **not** alone establish canonical wrapper identity. Separate read-only canonical snapshots do. Canonical `common.sh` differs from C-N0/worktree `8f9a387e8e4798cf0621ea322987e0524370014d7b57c5bc7c0452d6c0f6bad8`: it adds TypeScript 5.6 lookup and harness-fingerprint/compiler checks, none called by the journey wrapper. The wrapper itself remains `269101e1…`. The exact diff is retained; canonical files stayed unchanged during this attempt.

| Executable resolved from actual capture-process PATH | SHA-256 | Version |
| --- | --- | --- |
| /usr/local/Cellar/rust/1.99.1/bin/rustc | b81938e1cb5bc1459f11f2b7dfff3c7655ffdb739bd106fdfde40f7e31f7c4cd | rustc 1.99.1 (58cf8f9c3 2026-10-13) (Homebrew) |
| /usr/local/Cellar/rust/1.99.1/bin/cargo | 74746e59b1d39f8bf3f98eb0793376f1d3acbec42ba9d74ecfd9b7833e42f38d | cargo 1.99.1 (5f94df478 2026-08-27) (Homebrew) |
| /Users/alex/.nvm/versions/node/v24.16.0/bin/node | 47483a524a057d93e246bb0e63867e2b4d189810aef53a6978d9e708a3d0f453 | v24.16.0 |

The actual `--capture-build-inputs` Node process supplied the recorded PATH; the resolved Rust executable’s `-Vv` matches the registered build-input snapshot. A later resource-runner environment observation under the same wrapper confirms compiler/flags/target/wrapper overrides and product limit overrides unset, with `NODE_OPTIONS=--max-old-space-size=512` and `TSPARSE=target/release/tsparse`. Cargo configuration search locations and `.rustc_info.json` are retained. This does not infer compiler identity from the agent shell’s different PATH.

**Compilation observation limit:** the registered build step finished between one-second samples; no fresh cargo/rustc compilation process was observed. The release image remained byte-identical to the starting image. The actual capture-process resolution/version and unchanged source/binary binding are fresh evidence; the image’s code-generation provenance is additionally bound to the copied C-N1g restored-build receipt `vrun-21a70e97-3df6-4a0d-a2dc-9c5751a20c7e`, including its mapped Rust compiler path/hash and matching source inputs. No fresh code-generation observation is claimed, and no build was forced or repeated to manufacture one.

## Journey correctness, ranges and public equality

All 12 member samples pass the original exact comparator: native candidate membership, declaration/group/occurrence ranges after only permitted JSX omissions, exact outcome/exit, JSX-only root **and every cause**, and no omitted causes. The offline assessment reuses `assertMemberJourney` unchanged and retains complete public/native group data. No permitted reason was added. Member outcomes are `partial`, exit 1; all 20 type outcomes are `found`, exit 0, with no issues. All query stderr is empty, signals absent and collector failures absent.

| Q3 root | Established / native occurrences | Gap roots | Secondary causes | Omitted causes | Exact comparator |
| --- | --- | --- | --- | --- | --- |
| annotated-member | 7 / 7 | jsx_typing_required: 2 | jsx_typing_required: 2 | 0 | pass |
| contextual-member | 7 / 7 | jsx_typing_required: 2 | jsx_typing_required: 2 | 0 | pass |
| jsx-member | 2 / 9 | jsx_typing_required: 7 | jsx_typing_required: 4 | 0 | pass |

These counts and public bytes are identical in both rounds and paths. `flow_required` is absent from roots and secondary causes. There are no unsearched members or display truncation in the retained all-results requests.

| Q4 root | Summary SHA-256 | Native and raw C-N0 |
| --- | --- | --- |
| annotated-member | b037bd356edd651bfb12056c887e375f004040f120d2d3e4c53b1fe05066565f | PASS |
| contextual-member | f599437112327dd96f03c8e345d2749cf078d2ec88756604485c1f1c076ac2d6 | PASS |
| inferred-factory | 51f9b4b4f017917ed18004be8c97a76f6a24a5b87982792fc85d711cf03d9584 | PASS |
| jsx-member | dc4b6520055b1601adc4c65aacd8c2c8093dc930b3eff8be868c9482c8d3974c | PASS |
| predicate-callback | 284f5c3f7949b36cf7022794fe7938d75ea7bd5f5ea7ecfae7fab2bd6ca68171 | PASS |

Every one of the 20 type samples preserves its summary. `predicate-callback` uses the existing no-truncation native capture. All 16 same-round direct/service `(exit, stdout, stderr)` triples and all 16 round comparisons match. All 32 argument arrays and native-capture identities match their corresponding C-N0 rows. Byte equality is assessed independently of the runner’s correctness branch.

## Every journey timing against C-N0

Ratios below use the corresponding raw, unrounded `elapsedMilliseconds`, paired by path, operation, id and round. Values are printed with the JavaScript number’s round-trip precision; no rounded threshold decision or averaging is used. The first annotated-member service request includes startup and is reported separately; round 2 supplies its warm gate.

| Path | Operation / id | Round | C-N0 ms | Attempt-02 ms | Unrounded ratio | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| direct | member / annotated-member | 1 | 11189.465952 | 13732.562462999998 | 1.2272759506047244 | pass |
| direct | member / contextual-member | 1 | 10823.689036 | 12954.020004000002 | 1.1968211541290996 | pass |
| direct | member / jsx-member | 1 | 8587.22695 | 11490.663233 | 1.3381110456152552 | pass |
| direct | type / annotated-member | 1 | 7874.391957 | 11165.283964999995 | 1.417923317250487 | pass |
| direct | type / contextual-member | 1 | 8246.015088 | 9607.946585000005 | 1.1651623823708441 | pass |
| direct | type / inferred-factory | 1 | 8311.017815 | 9524.909733 | 1.1460581537689798 | pass |
| direct | type / jsx-member | 1 | 8153.234859000004 | 9323.358940000006 | 1.1435165429716958 | pass |
| direct | type / predicate-callback | 1 | 8269.127119000004 | 9182.36881 | 1.1104399143776176 | pass |
| direct | member / annotated-member | 2 | 10929.917354000005 | 13894.727134 | 1.271256376784493 | pass |
| direct | member / contextual-member | 2 | 11065.468912000011 | 13894.463189000002 | 1.2556596832450608 | pass |
| direct | member / jsx-member | 2 | 8610.956284 | 11767.100130000006 | 1.366526520621691 | pass |
| direct | type / annotated-member | 2 | 8216.249244999999 | 9298.274789999996 | 1.1316933691682325 | pass |
| direct | type / contextual-member | 2 | 8152.081117000009 | 9057.366093999997 | 1.1110495545870054 | pass |
| direct | type / inferred-factory | 2 | 8490.260951000004 | 9307.40761199998 | 1.0962451761749126 | pass |
| direct | type / jsx-member | 2 | 8170.026477000007 | 9388.464310999989 | 1.1491351144858697 | pass |
| direct | type / predicate-callback | 2 | 8211.667990999995 | 9126.003193000011 | 1.1113458560431486 | pass |
| service | member / annotated-member | 1 | 12356.870741 | 14202.20759 | 1.149336906380123 | cold observation |
| service | member / contextual-member | 1 | 3000.695642999999 | 5277.3464779999995 | 1.7587076817707104 | fail |
| service | member / jsx-member | 1 | 673.1195820000012 | 2781.2317029999977 | 4.131853800384599 | fail |
| service | type / annotated-member | 1 | 327.63570099999924 | 353.00165600000037 | 1.077421217903238 | pass |
| service | type / contextual-member | 1 | 324.0817700000007 | 346.60858599999847 | 1.0695096672669917 | pass |
| service | type / inferred-factory | 1 | 380.75552700000117 | 431.8902080000007 | 1.1342979349581428 | pass |
| service | type / jsx-member | 1 | 323.29059600000255 | 347.0083749999976 | 1.0733636526810537 | pass |
| service | type / predicate-callback | 1 | 333.0755539999991 | 380.96655699999974 | 1.1437842027878178 | pass |
| service | member / annotated-member | 2 | 2993.771527000001 | 5278.485216000001 | 1.7631556611434094 | fail |
| service | member / contextual-member | 2 | 3063.8943880000006 | 4917.062841999999 | 1.6048408395726983 | fail |
| service | member / jsx-member | 2 | 668.0789210000003 | 2778.4088649999976 | 4.158803365388618 | fail |
| service | type / annotated-member | 2 | 326.8721800000021 | 356.7389540000004 | 1.0913714161908734 | pass |
| service | type / contextual-member | 2 | 321.06569899999886 | 353.08549199999834 | 1.0997297222958706 | pass |
| service | type / inferred-factory | 2 | 379.0207999999984 | 442.81495500000165 | 1.1683130714726038 | pass |
| service | type / jsx-member | 2 | 322.8352589999995 | 345.0408610000013 | 1.0687830755190277 | pass |
| service | type / predicate-callback | 2 | 323.81951599999957 | 372.9530400000003 | 1.1517312007840839 | pass |

All 16 direct samples and all ten warm Q4 samples are within 1.5×; all five warm member samples fail. This repeats the historical pattern after the correctness fixes, without asserting a performance cause. No timing observation is discarded, no limit waived, and no favorable retry performed.

## Eligible Q5 sequence and independent equality

Both independent identity brackets and the terminal registered correctness verdict passed; the direct report has `replayComplete=true` and `passed=true`, and source/binary identities still match. [q5-eligibility.json](../.cc/temp/c-n1/attempt-02/q5-eligibility.json) records each prerequisite before execution. The separate warm timing failure did not add a new prerequisite.

The original four roots ran in their original order for two direct rounds, then one private service initialized by `--references --json --name __tsparse_resource_calibration_absent__`, followed by two warm rounds. Each target uses `--project tsconfig.native-corpus.json --constructs --at ROOT --json --limit all`, with `--direct` only for direct rows. Defaults remain 6,144 MiB and 60,000 ms; original 300,000 ms collector guards and 512 MiB output buffers remain unchanged. No warm-up or substitute target was added.

| Target | Fixed root |
| --- | --- |
| ApiError | src/lib/api/errors.ts:36:18 |
| BackendModelInfo | src/lib/agent-backends/descriptor.ts:186:18 |
| PortableMcpConfig | src/lib/agent-backends/portable-mcp.ts:31:18 |
| SpecRevision | src/lib/specs/schemas.ts:1416:13 |

The copy changes paths/import/self-hash references and retains raw stdout/stderr/status/signal, collector output and sample timestamps **after timed intervals end**. The copied resource helper is byte-identical. One cleanup safeguard treats absent PID as unverified exit and retains the runtime; the successful path’s scoped-stop behavior is unchanged. Exact original/final adaptation diffs and pre-execution snapshots are retained. The raw response of every query is preserved, including failures if any; reports were never repaired to accommodate a summarizer.

Collector `complete=true` is not the acceptance decision. Independent assessment finds public direct/service and repeat equality **PASS**, absence of `flow_required` at root/cause levels **PASS**, no omitted causes/result display cuts **PASS**, and one stable service PID/build/generation **PASS**. Raw exit/stdout/stderr/signal comparisons supplement the old collector’s nonasserted `identicalToRound1`/`identicalToDirect` booleans; all 12 applicable recorded booleans are explicitly true.

**Target-summary display cap:** SpecRevision has `summaryTruncated=true` on the target and its alternative in all four samples, as does the corresponding raw C-N0 target/alternative. This is the existing summary abbreviation, separate from result display caps (`display` absent), returned site counts (equal coverage totals), and omitted gap causes (zero). The first offline assessment combined these dimensions into a false `noOmissions` flag; that assessment and its executed bytes remain preserved. The final assessment separates them and records each baseline/current summary flag and byte equality. No raw report, measurement, comparator or original acceptance threshold was changed.

| Target | C-N0 sites / gaps | Current sites / gaps | Literals / examined | Outcome / exit | Primary reasons | Secondary causes |
| --- | --- | --- | --- | --- | --- | --- |
| ApiError | 176 / 3384 | 177 / 1210 | 156594 / 14136 | partial / 1 | jsx_typing_required: 285; overload_recovery: 2; unsupported_semantic_form: 923 | error_type: 6; jsx_typing_required: 285; overload_recovery: 4; unsupported_semantic_form: 925 |
| BackendModelInfo | 9 / 5368 | 9 / 1392 | 156594 / 22020 | partial / 1 | jsx_typing_required: 556; overload_recovery: 5; unsupported_semantic_form: 831 | error_type: 15; jsx_typing_required: 556; overload_recovery: 10; unsupported_semantic_form: 836 |
| PortableMcpConfig | 103 / 2325 | 122 / 788 | 156594 / 8594 | partial / 1 | jsx_typing_required: 267; overload_recovery: 2; unsupported_semantic_form: 519 | error_type: 6; jsx_typing_required: 267; overload_recovery: 4; unsupported_semantic_form: 521 |
| SpecRevision | 95 / 5701 | 99 / 1315 | 156594 / 22643 | partial / 1 | jsx_typing_required: 418; overload_recovery: 2; unsupported_semantic_form: 895 | error_type: 6; jsx_typing_required: 418; overload_recovery: 4; unsupported_semantic_form: 897 |

C-N0’s Q5 site/gap counts are product observations, not native goldens. These differences are reported as observed; this checkpoint does not certify new site identities against newly captured compiler results. All 16 Q5 outcomes are partial/exit 1, with empty stderr and no signal; no collector or cleanup failure is reported. Full old and new reason ledgers, every equality, target summaries, display metadata, omissions and raw failures are in [q5-assessment-final.json](../.cc/temp/c-n1/attempt-02/q5-assessment-final.json).

| Path | Target | Round | C-N0 ms | Attempt-02 ms | Unrounded ratio | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| direct | ApiError | 1 | 25676.025695 | 38458.992009999994 | 1.4978561116446178 | pass |
| direct | BackendModelInfo | 1 | 27911.286079 | 45130.987536 | 1.6169440350495288 | fail |
| direct | PortableMcpConfig | 1 | 22079.845198000003 | 32144.034710000007 | 1.4558088800781819 | pass |
| direct | SpecRevision | 1 | 28262.938613000006 | 38812.15620500001 | 1.3732526803546081 | pass |
| direct | ApiError | 2 | 25530.282536 | 33391.497902 | 1.307917288220958 | pass |
| direct | BackendModelInfo | 2 | 27812.112575000006 | 36361.70277099998 | 1.3074052779322167 | pass |
| direct | PortableMcpConfig | 2 | 21906.258906000003 | 26985.036760999996 | 1.2318414055450126 | pass |
| direct | SpecRevision | 2 | 28285.911867999996 | 37600.540989 | 1.3293027696779929 | pass |
| service | ApiError | 1 | 17733.758931999997 | 25091.712936000025 | 1.414912260407625 | pass |
| service | BackendModelInfo | 1 | 19852.061709 | 28404.330176999967 | 1.4308000142938688 | pass |
| service | PortableMcpConfig | 1 | 13601.291668999998 | 18189.443374000024 | 1.3373320576204772 | pass |
| service | SpecRevision | 1 | 20322.786836000043 | 28812.39548299997 | 1.4177384093780547 | pass |
| service | ApiError | 2 | 17321.85106299998 | 24172.48687100003 | 1.3954909774413904 | pass |
| service | BackendModelInfo | 2 | 19820.20219500002 | 27378.235809000034 | 1.3813297936943678 | pass |
| service | PortableMcpConfig | 2 | 13384.140796000022 | 18341.59840299998 | 1.3703978972248667 | pass |
| service | SpecRevision | 2 | 20594.561977999983 | 28265.475166999968 | 1.3724727526224831 | pass |

Q5 has **one** corresponding direct/warm timing breach. It is retained; completing the sequence does not waive it.

| Target | Direct peak RSS bytes r1 / r2 | Direct peak footprint bytes r1 / r2 |
| --- | --- | --- |
| ApiError | 3857997824 / 4190339072 | 4021624832 / 3942682624 |
| BackendModelInfo | 4180262912 / 4551483392 | 4387229696 / 4307668992 |
| PortableMcpConfig | 3659046912 / 3679805440 | 3451002880 / 3455066112 |
| SpecRevision | 4197969920 / 4336144384 | 4426661888 / 4427317248 |

| Q5 target | Service after-query footprint bytes r1 / r2 | Service after-query RSS bytes r1 / r2 |
| --- | --- | --- |
| ApiError | 2422116352 / 2331340800 | 2900307968 / 3040718848 |
| BackendModelInfo | 2413629440 / 2311585792 | 2636075008 / 2951327744 |
| PortableMcpConfig | 2396831744 / 2315005952 | 2805096448 / 2987700224 |
| SpecRevision | 2318704640 / 2304061440 | 2824060928 / 3282862080 |

After the lexical initialization, service footprint was 2160951296 bytes. The final reported service physical-footprint peak is 4988620800 bytes across the sequence, not a per-query peak. No required settled sample is absent or failed.

## Settled physical footprint

The original bound is **2,471,798,784 bytes**, exactly 1.05 × C-N0’s 2,354,094,080. The 60-second result is **2304061440 bytes: PASS**. RSS and earlier samples are supporting evidence only.

| Nominal settle seconds | Sample started UTC | Sample completed UTC | phys_footprint bytes | RSS bytes |
| --- | --- | --- | --- | --- |
| 0 | 2026-10-27T22:17:57.184Z | 2026-10-27T22:17:57.386Z | 2304061440 | 3282862080 |
| 10 | 2026-10-27T22:18:07.239Z | 2026-10-27T22:18:07.435Z | 2304061440 | 3282862080 |
| 30 | 2026-10-27T22:18:27.334Z | 2026-10-27T22:18:27.542Z | 2304061440 | 3282862080 |
| 60 | 2026-10-27T22:18:57.296Z | 2026-10-27T22:18:57.495Z | 2304061440 | 3282862080 |

Final-query return marker (after row construction): `2026-10-27T22:17:56.963Z`; original collector settling origin: `2026-10-27T22:17:57.184Z`. The observed gap is 0.221 seconds. The origin remains after the original per-query status/footprint/save sequence, with additive raw retention overhead disclosed; it was not replaced by an invented query-end clock. After that original sequence there is no query between the 0/10/30/60 samples. Raw footprint outputs and actual timestamps are retained. Final status and scoped stop follow the samples.

## Host conditions, preservation and cleanup

Hardware and reported versions match C-N0: MacBookPro16,1, Intel i9-9880H, 8 physical/16 logical cores, 16 GiB, Darwin 24.6.0, Node v24.16.0 and Homebrew Rust 1.99.1. Initial free memory was 65% versus baseline 73–75%; initial one-minute load was 1.27. Browser/application and agent processes remain in raw host snapshots. No unrelated process was stopped.

| Stage/path | Minimum one-minute load | Maximum one-minute load |
| --- | --- | --- |
| journeys direct | 1.45947265625 | 4.04296875 |
| Q5 direct | 2.94287109375 | 4.44189453125 |
| journeys service | 3.98779296875 | 4.46923828125 |
| Q5 service | 3.2705078125 | 4.6748046875 |

C-N0 was one two-round shared-laptop observation, journey load about 2.49–3.19 and Q5 1.55–2.64. Variance beyond those rounds is unmeasured. This attempt adds a one-second read-only process observer and post-timing raw retention; four short provenance/status commands overlapped journeys, detailed below. No competing build of this target was observed. Host/load, cache and thermal effects are not isolated. These limitations constrain causation, not the original thresholds. No favorable-load schedule was selected.

The command receipts give these UTC intervals on 2026-10-27. Row attribution uses the original ordered rows, elapsed durations and load-before/load-after values aligned with `journeys/process-samples.jsonl`; the raw reports do not record exact per-row wall-clock timestamps.

| Provenance/status command (receipt directory under attempt-02) | UTC interval | Affected journey row |
| --- | --- | --- |
| `python3 .../scripts/bind-toolchain.py` (`bind-toolchain/receipt.json`): hashes 986 sources and the binary; runs `rustc -Vv`, `cargo --version`, `node --version` | 22:05:21.695202–22:05:23.189635 | Direct Q4 contextual-member, round 1 |
| `cctl context task complete t1 --json` (`task-t1/receipt.json`) | 22:05:35.238231–22:05:36.037191 | Direct Q4 inferred-factory, round 1; interval is near the transition to jsx-member |
| `python3 .../scripts/live-environment.py` (`live-environment/receipt.json`): read-only process/environment inspection | 22:06:55.204572–22:06:55.624082 | Direct Q4 contextual-member, round 2; interval is near the transition to inferred-factory |
| `cctl validate status vrun-4f257f85-2d14-4f9f-8fbc-5806e187bcb9 --json` (`validation-status-running/receipt.json`) | 22:07:26.047599–22:07:26.647184 | Cold service Q3 annotated-member, round 1, including startup |

The near-boundary annotations preserve the timestamp resolution limit rather than assert exact sub-second row boundaries. None of these four commands overlapped a breached warm-service row or the later Q5 breach. Their load remains a disclosed confounder; no sample, threshold or failed verdict is changed.

The before manifest fingerprints **34616** pre-existing files/links, including production, tests, maintained tools, fixtures/goldens, distribution surfaces and historical scratch evidence. The initial Git status and binary diff retain accumulated work. The after manifest and invariant audit check exact bytes/modes/symlinks; the current C-N1h status and three pre-archived generated slots are the only permitted existing-file differences. Corpus preservation is independently established by the three full brackets. Source, binary, baseline and actual canonical-wrapper hashes are rechecked after measurement.

| Stage | PID | Build / generation | Runtime | Scoped stop / verified exit |
| --- | --- | --- | --- | --- |
| journeys | 81729 | 18e27f41fba0d108-58cd / 1 | /tmp/tsparse-corpus-FkqCN0 | PASS |
| q5 | 88031 | 18e27f41fba0d108-58cd / 1 | /tmp/tsparse-q5-2sF1uA | PASS |

Both services use the exact recorded release binary, corpus configuration spelling `tsconfig.native-corpus.json`, and absolute server configuration under the local frozen corpus. Raw process identities, all available status responses, scoped-stop stdout/stderr/exits, exact-PID probes and absent runtime checks are retained. Missing PID is never treated as proof of exit. No broad stop/kill or unrelated runtime removal occurred; all commands settled before handoff.

## Gate ledger and bounded disposition

| Required gate | Verdict | Evidence |
| --- | --- | --- |
| Independent original/local/remapped identities | PASS | Three full brackets, zero failures |
| Registered build/source/binary/default limits | PASS with observation limit | Fresh registered source-bound build check; actual capture PATH/version; unchanged image and inherited mapped compilation provenance |
| Registered journeys, exact member ranges and JSX-only roots/causes | PASS | 16/16 per path; exact unchanged comparator |
| Five Q4 native and C-N0 summaries | PASS | All 20 type samples |
| Repeated and paired public outcomes | PASS | 16 path pairs and 16 round comparisons |
| Direct journey timings ≤1.5× | PASS | 16/16 |
| Warm journey timings ≤1.5× | FAIL | All five warm Q3 samples breach; ten Q4 within |
| Q5 collector/final outcomes | PASS | Full fixed sequence with retained raw outcomes |
| Q5 public equality | PASS | Independent bytes/exits/signals plus recorded booleans |
| flow_required absent from measured Q3/Q5 roots and causes | PASS | Every serialized result |
| Q5 no omitted causes or result display cuts | PASS | Every raw coverage/display record; SpecRevision target-summary abbreviation disclosed separately |
| Q5 direct/warm timings ≤1.5× | FAIL | One direct breach |
| 60-second physical footprint ≤2,471,798,784 | PASS | 2304061440 bytes |
| Stable private services and exact cleanup | PASS | Both scoped stops, exact-PID exits, runtime removals |
| Protected prior bytes and bounded permanent edits | PASS | Before/after preservation manifests and invariant audit |
| Checkpoint acceptance / Part V | FAIL / STOPPED | Required timing gates failed; owner acceptance not claimed |

One bounded next action: **owner review of this failed attempt and its complete gate ledger, to select whether a separate performance-focused increment is justified**. The warm-member breach persists after correctness passes, and Q5 supplies additional per-target evidence; this measurement does not select a repair or optimization. No next action is implemented. The charter’s bounded-task/non-goals exclude optional C-N1g advisory work, new compiler/profiler experiments, blocked N8c work and Part V here.

## Receipt index and concrete invariant checks

- [preservation-before.json](../.cc/temp/c-n1/attempt-02/preservation-before.json) — All pre-existing bytes/modes/links.
- [preservation-after.json](../.cc/temp/c-n1/attempt-02/preservation-after.json) — Final comparison inputs.
- [invariant-audit.json](../.cc/temp/c-n1/attempt-02/invariant-audit.json) — Concrete preservation, one-run, snapshot and scope checks.
- [generated-slots-before.json](../.cc/temp/c-n1/attempt-02/generated-slots-before.json) — Old slots and matching attempt-01 archive paths.
- [immutable-baseline-hashes.json](../.cc/temp/c-n1/attempt-02/immutable-baseline-hashes.json) — Four immutable C-N0 hashes.
- [verify-local-corpus.mjs.diff](../.cc/temp/c-n1/attempt-02/verify-local-corpus.mjs.diff) — Verifier adaptation including mandatory immutable baseline.
- [corpus-verification-before.json](../.cc/temp/c-n1/attempt-02/corpus-verification-before.json) — Pre-use identity.
- [corpus-verification-after-journeys.json](../.cc/temp/c-n1/attempt-02/corpus-verification-after-journeys.json) — Post-journey identity.
- [corpus-verification-after-q5.json](../.cc/temp/c-n1/attempt-02/corpus-verification-after-q5.json) — Post-Q5 identity.
- [journeys/receipt.json](../.cc/temp/c-n1/attempt-02/journeys/receipt.json) — UTC interval, argv/cwd, terminal hashes and immediate report archives.
- [journeys/stdout.txt](../.cc/temp/c-n1/attempt-02/journeys/stdout.txt) — Complete terminal validation envelope.
- [journeys/native-corpus-current.json](../.cc/temp/c-n1/attempt-02/journeys/native-corpus-current.json) — All direct raw journey observations.
- [journeys/native-corpus-service-current.json](../.cc/temp/c-n1/attempt-02/journeys/native-corpus-service-current.json) — All service observations and cleanup.
- [journeys/native-corpus-build-inputs.json](../.cc/temp/c-n1/attempt-02/journeys/native-corpus-build-inputs.json) — Registered source/build inputs.
- [toolchain-binding.json](../.cc/temp/c-n1/attempt-02/toolchain-binding.json) — Actual capture environment resolution/version and inherited compilation linkage.
- [actual-run-environment.json](../.cc/temp/c-n1/attempt-02/actual-run-environment.json) — Actual runner overrides and limits.
- [canonical-common.diff](../.cc/temp/c-n1/attempt-02/canonical-common.diff) — Canonical common.sh change since C-N0.
- [journey-assessment.json](../.cc/temp/c-n1/attempt-02/journey-assessment.json) — Every native/group/coverage/summary/equality/timing result.
- [q5-eligibility.json](../.cc/temp/c-n1/attempt-02/q5-eligibility.json) — Explicit prerequisites and pre-execution Q5 snapshots.
- [measure-constructs-final.diff](../.cc/temp/c-n1/attempt-02/measure-constructs-final.diff) — Exact Q5 adaptation against immutable original.
- [q5/receipt.json](../.cc/temp/c-n1/attempt-02/q5/receipt.json) — Q5 controller interval/argv/cwd and execution hash.
- [constructs-attempt-02.json](../.cc/temp/c-n1/attempt-02/constructs-attempt-02.json) — Original collector schema with additive evidence fields.
- [constructs-attempt-02/](../.cc/temp/c-n1/attempt-02/constructs-attempt-02/) — All Q5 stdout/stderr/status/signal and footprint raw files.
- [q5-assessment-final.json](../.cc/temp/c-n1/attempt-02/q5-assessment-final.json) — Final independent Q5 equality, reasons, display distinctions and timing/footprint gates.
- [q5-assessment.json](../.cc/temp/c-n1/attempt-02/q5-assessment.json) — Preserved initial offline assessment with its combined summary-cap flag.
- [inherited-source-binding.json](../.cc/temp/c-n1/attempt-02/inherited-source-binding.json) — Exact 986-input and binary match to the restored image’s recorded compilation.
- [cleanup-journeys.json](../.cc/temp/c-n1/attempt-02/cleanup-journeys.json) — Exact journey service exit/runtime checks.
- [cleanup-q5.json](../.cc/temp/c-n1/attempt-02/cleanup-q5.json) — Exact Q5 service exit/runtime checks.
- [executed/](../.cc/temp/c-n1/attempt-02/executed/) — Content-addressed pre-execution scratch revisions.
- [artifact-index.json](../.cc/temp/c-n1/attempt-02/artifact-index.json) — Final receipt/file hash index, with self-index exclusions declared.

`preservation` is checked against the initial inventory and all corpus brackets. `same-measurement` is checked by exactly one registered-run receipt, unchanged paired argv/captures/comparator, fixed Q5 roots/sequence and raw per-sample ratios. `honest-verdict` retains every breach and separates collector completion from acceptance. `bounded-task` checks that only the new report and C-N1h current status are permanent edits, with no other registered check. `provenance` verifies pre-execution snapshots, source/binary/tooling hashes and both exact cleanup records. No historical verdict or separately blocked evidence gate is promoted.

Review passed; three optional round-1 advisories were addressed through the overlap disclosure, the [audit description addendum](../.cc/temp/c-n1/attempt-02/review-advice/invariant-audit-addendum.json), and grammar corrections. The addendum records all six timing breaches while preserving the original audit receipt and hash index. Review approval does not turn the failed checkpoint into acceptance or authorize Part V. Review revisions and preservation checks are indexed in [review-index.json](../.cc/temp/c-n1/attempt-02/review-advice/review-index.json).
