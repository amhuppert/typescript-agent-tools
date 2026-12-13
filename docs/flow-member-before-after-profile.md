# C-N1i: source-bound before/after profile attempt

**STOPPED / INCONCLUSIVE before collection. Current source is exactly restored.**
The reconstructed registered build passed, but its scratch provenance collector
failed before measurement. The mandatory failure path restored all 47 replaced
files and all four moved modules. The single required restored-current build
then passed. Both images are archived with source/compiler/build receipts, but
**0/34 queries, 0/8 samplers and zero private services ran**. All 34 planned
slots are explicitly skipped. There are no new timing ratios or CPU profiles.

This follows [selected C-N1i](flow-plan.md#c-n1i-compare-source-bound-beforeafter-member-profiles)
and the [run charter](../.cc/run-docs/run-228d4f0c-4861-4de9-a71f-6fad989bdf82.before-after-profile/charter.md).
The user's governing instruction is: “On failure, prioritize restoring current
bytes, preserve exact failure receipts and report stopped/inconclusive; do not
add speculative fixes or build retries.” The restored-current build was its
first invocation, required to return the release image to current source; it
was not a retry of the reconstructed build. Post-failure receipt recovery did
not reopen collection. The original failed helper remains unchanged.

Both C-N1 acceptance attempts remain historically failed, Capability F remains
incomplete, and Part V remains stopped. Round-one review found a blocking
chronology error in this report. The correction and optional advice dispositions
are recorded below; re-review is pending and review approval is not claimed.

## Failure and recovery

The executed collector searched `target/release/build/tsparse-*/output` after a
successful build. `tsparse` is the executable target; Cargo.toml names the
package `typescript-parser`. The actual output was
`target/release/build/typescript-parser-73a18ccf86fcfa7f/output`.
The incorrect glob returned no entries, causing `AssertionError: []` at
`build-images.py:52`. This was a diagnostic infrastructure error, not a compiler,
source-reconstruction, public-output or product-resource failure.

The exact executed helper has SHA-256 `cd0ad21e47d65b61be4071259e3546ad5ef14251ea14d607e43002ee078023ea`;
its [pre-execution snapshot](../.cc/temp/c-n1i/executed/cd0ad21e47d65b61be4071259e3546ad5ef14251ea14d607e43002ee078023ea/build-images.py)
and [raw traceback](../.cc/temp/c-n1i/build-images/stderr.bin) are retained.
The outer controller exited 1. Its `finally` path invoked the already-sealed
restorer, which exited 0 and recorded 51 restorations with no drift or failure.
It re-enumerated and verified all 986 current inputs and the reference benchmark.

Before the restored build could overwrite Cargo's output, the recovery helper
archived the actual package output and verified that its compiled build-ID bytes
occur in the already-copied reconstructed executable. It retained the observed
compiler mapping and obtained that exact compiler's verbose version. These are
explicit post-failure archival receipts, not evidence that the original collector
succeeded. No query was used to obtain a build identity. The corrected location
was used only for archival/recovery; the comparison was not resumed.

## Source and image binding

HEAD remains `1d203535f29620e7c2c131ac127fafcad05e519f`. Every one of the
982 C-N0 sourceHashes entries was checked against the immutable Git blob and
its recorded SHA-256 before replacement. The baseline manifest itself matches
`a1109cc5ef91a866f4642186c57aac7838bccc4d481fdbdf4bcd5515041d5542`.
The current manifest matches all 986 live inputs: 47 shared files changed,
four current-only modules, and no baseline-only input. Cargo.toml, Cargo.lock,
build.rs, .cargo/config.toml and benches/references.rs match the commit.

Both input checks use exactly `rg --files --hidden --no-ignore src vendor .cargo`
plus Cargo.toml, Cargo.lock and build.rs. The reconstructed tree equaled all
982 names/hashes, with no missing or extra path, before and after its build.
Current inputs and all file modes were archived before mutation. Only the 47
changed shared paths were replaced; evolving.rs, in_keyword.rs, instanceof.rs
and predicate_narrowing.rs were moved into the recovery archive, then restored.
The journal's installed bytes/mode or absent-path state guarded every restore.
No unexpected drift was overwritten. Recovery archives remain available.

| Image | Registered build | Executable SHA-256 | Compiled build ID (no service launched) |
| --- | --- | --- | --- |
| reconstructed | `vrun-ef72c632-6c6b-41d9-b82d-70915bf904dc` | `6f9e14080cf16023d305e61b5cf1147f7761923d452927601d55fbb9c6a11bcb` | `18e284d66b993830-7766` |
| current | `vrun-d51635ce-0905-45f1-97fd-c035e3636746` | `e563edca25bdbbe85d02e30fee65c48f7005d4998de080637826e5e487d42155` | `18e2855f094b12c8-a0e3` |

| Image | Exact source inputs | Executable bytes | Mode |
| --- | ---: | ---: | --- |
| reconstructed | 982 | 12474096 | `755` |
| current | 986 | 12571840 | `755` |

The original historical C-N0 executable, SHA-256
`e0208f6c0254c012e350e83016e67486d6ce563502cc8c414a860e4624957939`,
is unavailable. The reconstructed image above is **not that executable**.
Source-equivalent reconstruction does not replace original timings or establish
runtime parity without the skipped output checks. The starting current image
`c4d0d31b7b9b6561663e8739797b2946aeb9aa881c7e3f7d4431ba4b81c9f100`
is archived unchanged under `images/starting/`. `target/release/tsparse` now
matches the restored-current image, not the reconstructed image.

Both registered invocations were
`cctl validate run storage-benchmark-build --scope full --queue-if-busy --json`.
The archived actual canonical wrapper invokes
`cargo build --offline --release --jobs 2 --bin tsparse --bench references`.
Canonical wrapper/common.sh/registry bytes are preserved and rechecked. Actual
build-process cwd, argv, selected nonsecret environment and mapped executables
are in each build's observed/process receipts. The mapped compiler is
`/usr/local/Cellar/rust/1.99.1/bin/rustc`, SHA-256
`b81938e1cb5bc1459f11f2b7dfff3c7655ffdb739bd106fdfde40f7e31f7c4cd`.
Verbose compiler-version streams are retained. The observed version is
`rustc 1.99.1 (58cf8f9c3 2026-10-13) (Homebrew)`, matching the toolchain version
recorded in [C-N0](flow-n0-n4-evidence.md) and
[attempt-02's binding](../.cc/temp/c-n1/attempt-02/toolchain-binding.json).
The compiler path and SHA-256 also match attempt-02's binding. This strengthens
compiler provenance without identifying the rebuilt image as the historical
executable. Observed CLI flags include
`-C opt-level=3 -C lto=thin -C codegen-units=1 -C strip=debuginfo`;
RUSTFLAGS and CARGO_ENCODED_RUSTFLAGS are absent from the collector's parsed
cargo/rustc environment pairs. Raw `/bin/ps eww` environment streams were not
retained, so this is derived evidence, not independently recheckable raw evidence
that those variables were absent. These are sampled process observations, not a
claim to trace every compiler subprocess. The reconstructed library's command
is in raw process observations; its separate mapping was not captured. The CLI
compiler was mapped.
The canonical wrapper suppresses successful Cargo output; process observations
supply the recorded compiler command lines. The failed helper's preliminary
`/usr/bin/strings` stdout was held in memory, not retained as a raw stream. Its
executed argv is visible in the frozen helper, but it is not a complete command
receipt. Recovery binds the actual Cargo output directly to archived image bytes;
it does not repair that missing historical stream or turn the failed collector
into a successful pre-measurement gate.

## Collection disposition and corpus

The prepared matrix retains current first, reconstructed second; four direct,
one initialization, eight warm and four profiling queries per image. Every slot
in [skipped-schedule.json](../.cc/temp/c-n1i/skipped-schedule.json) has its exact
planned executable/argv/cwd and `executed:false`. Neither 60-second settle nor
any query/sampler schedule began. No private runtime was reserved or created.
No status/doctor output, service PID, runtime generation, profile coverage,
sample accounting or elapsed comparison exists for either image. Those proof
obligations are **unmet**, not vacuously passed. No retries or substitute samples
were attempted. Prepared but unexecuted controller/analyzer/preflight files are
explicitly indexed as such; their code is not execution evidence. Their original
snapshots remain under the misleading `executed/<sha>/` directory name to
preserve the original archive. Review added hash-verified copies in
[prepared-unexecuted/](../.cc/temp/c-n1i/review-01/prepared-unexecuted/index.json);
neither directory membership nor a snapshot proves execution.

The archived expected rows were checked read-only: both rounds and both paths
agree exactly on stdout/stderr/exit/signal within each image, and argv differs
only by `--direct`. This validates expected-input consistency only. No fresh
public equality is claimed. The known pre-F/current workload difference remains:
annotated/contextual members establish 5/7 versus 7/7 occurrences, with 30
`flow_required` gaps removed and two JSX gaps retained. JSX establishes 2/9 in
both, with baseline flow 2 + JSX 6 gap roots versus current JSX 7. The annotated
Q4 public answer is unchanged. The current JSX-only acceptance comparator was
never run against the historical image.

Independent before and final-after verifiers pass for both original and local
corpus copies, with zero failures. Both retain HEAD
`aa484f422f00dfb64967d2008fac3c4f9a92538e` and non-Git digest
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
Each bracket checks 7,879 remapped captured inputs and 89 exact external inputs,
tracked blobs, dependencies, generated inputs, symlinks and native manifests.
The mandatory original-baseline record is read. All Git reads disable optional
locks, including the adapted local quiet diff. The before bracket ran **after
the reconstructed build and restoration, and before the current build**; it
overlapped neither build. The receipts establish this order on 2026-10-27 (UTC):

| Operation | Start | End |
| --- | --- | --- |
| Reconstructed registered build | 22:54:17.313703 | 23:01:42.603718 |
| Restoration | 23:01:43.029647 | 23:01:43.576076 |
| Corpus before bracket | 23:01:48.916560 | 23:03:01.118454 |
| Current registered build | 23:04:04.044665 | 23:13:33.404902 |

No corpus check preceded source reconstruction or the reconstructed build.
Selected C-N1i's “before the first image” schedule requirement is nevertheless
met: **no image schedule or timed query started**. Both corpus brackets match
the immutable baseline with identical digests; the corrected chronology does
not reveal an identity gap. There is no between-images bracket because neither
image schedule started. The final bracket follows the settled recovery build.

## Evidence limits and disposition

No call graph was collected, so there is no new evidence to reconcile, no
semantic-worker distribution to compare, and no leaf/overlap accounting or
before/after timing ratio to publish. Historical C-N1c profiles are not used as
substitutes. Source inspection confirms the bounded semantic difference: the
archived baseline `evaluation/reads.rs:1246` refuses a completed flow type that
changes admitted identity, whereas current `evaluation/reads.rs:1372` finalizes
and returns the supported result. Both revisions' reference-symbol path calls
the enclosing-call prelude before symbol acquisition. Their call-resolution
cache and request-local syntax cache already exist. This explains why demand
can change; it does not measure added cost, demonstrate redundancy, or identify
one change as the historical cause. No whole-checker audit was performed.

The Ousterhout judgment stays within ENVELOPE.md's local single-operator
CLI/service and large projects on a shared laptop: preserve the baseline and
measure a representative bottleneck before adding complexity. This attempt
does not supply that measurement. **No safe optimization is supported by this
attempt. No optimization is recommended or implemented.** In particular, no
call/relation/token cache, declaration-index prototype, persistent checker state
or skipped acquisition is justified. The bounded disposition is failure review;
any replacement comparison requires a separately selected increment. Such an
increment must check the collector's Cargo package assumptions against the
starting build before source mutation, discover the package build-output
directory from Cargo evidence rather than hardcode this attempt's directory,
and retain raw subprocess streams for provenance observations. It must also
explicitly decide whether post-failure provenance is sufficient to reuse the
archived reconstructed image or whether a fresh registered reconstruction is
required. This stopped attempt makes neither decision and implements no
replacement collector or comparison.

The original 1.5× timing bound and 2,471,798,784-byte footprint ceiling are
unchanged. Attempt-02 still passes 16/16 direct and service journeys, all five
native/C-N0 summaries, repeated outcomes and the 2,304,061,440-byte settled
footprint. Its six timing failures remain binding:

| Historical attempt-02 sample | Ratio to original C-N0 |
| --- | ---: |
| Warm contextual member, round 1 | 1.7587076817707104 |
| Warm JSX member, round 1 | 4.131853800384599 |
| Warm annotated member, round 2 | 1.7631556611434094 |
| Warm contextual member, round 2 | 1.6048408395726983 |
| Warm JSX member, round 2 | 4.158803365388618 |
| Q5 BackendModelInfo direct, round 1 | 1.6169440350495288 |

Q5 was not expanded or separately profiled. Neither failed checkpoint was
reopened. No acceptance run, TypeScript compiler invocation, native recapture,
N8c work, full Rust rerun, optimization, distribution edit, Part V, commit,
merge or release occurred. No semantic RED was invented for a throwaway task
that changes no delivered behavior.

## Preservation, validation and receipts

The preservation audit checks **35067** pre-existing
files/links. All historical scratch evidence, fixtures/goldens, maintained tools,
distribution surfaces and generated native-corpus-current slots are unchanged.
All 986 current build inputs plus the reference benchmark retain exact bytes,
modes and presence. HEAD, the actual Git index, the accumulated tracked binary
diff and existing status entries remain unchanged. The only permanent edits are
this report and an inserted current-status paragraph in C-N1i; the prior plan
text is preserved exactly. No source is committed or published as old source.

Registered full format **vrun-dc3b3db7-94c4-415c-8201-1c3f78a07606** and full lint
**vrun-1f041815-7eff-45bb-98a8-704aada764c8** passed on restored source. The original
final audit ran after the files were written locally, before their Command
Center publication, and is linked below. Its publication-file hashes describe
the original revision; the review audit below binds the corrected revision.
Every launched foreground helper and observer
was joined; no query or sampler process ever launched, and no private service
needs shutdown. Final process evidence and absent `cn1i-*` runtimes supplement
the executed-command ledger; absence of a PID alone is not the argument.

All new experiment artifacts live under [`.cc/temp/c-n1i/`](../.cc/temp/c-n1i/):

- [Recovery seal](../.cc/temp/c-n1i/recovery-seal.json), [restoration journal](../.cc/temp/c-n1i/restoration-journal.json), [installation events](../.cc/temp/c-n1i/installation-events.jsonl), [restoration events](../.cc/temp/c-n1i/restoration-events.jsonl).
- [Initial Git status](../.cc/temp/c-n1i/git-status-before/stdout.bin), [binary diff](../.cc/temp/c-n1i/git-diff-before/stdout.bin), [index state](../.cc/temp/c-n1i/index-before.json), [protected manifest](../.cc/temp/c-n1i/preservation-before.json).
- [Exact reconstructed map](../.cc/temp/c-n1i/reconstructed-input-verification.json), [current map](../.cc/temp/c-n1i/source-current.json), [current file states](../.cc/temp/c-n1i/current-file-states.json), [full source archives](../.cc/temp/c-n1i/sources/).
- [Failed controller receipt](../.cc/temp/c-n1i/build-images/receipt.json), [traceback](../.cc/temp/c-n1i/build-images/stderr.bin), [executed snapshots](../.cc/temp/c-n1i/executed/), [restorer receipt](../.cc/temp/c-n1i/restore-after-reconstruction/receipt.json).
- [Reconstructed build](../.cc/temp/c-n1i/builds/reconstructed/registered/stdout.bin), [mapped compiler evidence](../.cc/temp/c-n1i/builds/reconstructed/observed.json), [post-failure image identity](../.cc/temp/c-n1i/images/reconstructed/identity.json).
- [Recovery-build receipt](../.cc/temp/c-n1i/recovery-build/receipt.json), [current build](../.cc/temp/c-n1i/builds/current/registered/stdout.bin), [current mapped compiler evidence](../.cc/temp/c-n1i/builds/current/observed.json), [current image identity](../.cc/temp/c-n1i/images/current/identity.json).
- [Canonical wrappers](../.cc/temp/c-n1i/canonical/), [recovery completion](../.cc/temp/c-n1i/recovery-build-complete.json), [stopped disposition](../.cc/temp/c-n1i/stopped.json).
- [Verifier adaptation](../.cc/temp/c-n1i/verify-local-corpus.diff), [before bracket](../.cc/temp/c-n1i/corpus-verification-before.json), [after bracket](../.cc/temp/c-n1i/corpus-verification-after.json).
- [All skipped slots](../.cc/temp/c-n1i/skipped-schedule.json), [expected-output consistency](../.cc/temp/c-n1i/expected-output-consistency.json), [unexecuted helpers](../.cc/temp/c-n1i/unexecuted-helpers.json).
- [Format](../.cc/temp/c-n1i/validation/format/receipt.json), [lint](../.cc/temp/c-n1i/validation/lint/receipt.json), [pre-publication audit](../.cc/temp/c-n1i/invariant-audit-before-publish.json), [final invariant audit](../.cc/temp/c-n1i/invariant-audit-final.json).
- [Review correction audit](../.cc/temp/c-n1i/review-01/audit.json), [corrected audit execution receipt](../.cc/temp/c-n1i/review-01/check-corrected/receipt.json), [original document copies](../.cc/temp/c-n1i/review-01/original-documents/), [prepared-only snapshot index](../.cc/temp/c-n1i/review-01/prepared-unexecuted/index.json).

Round-one ac-6 correction: the receipt chronology replaces the incorrect build
overlap claim. Optional advice is addressed by clarifying local write versus
publication order, adding clearly labelled unexecuted snapshot copies without
moving originals, qualifying derived environment evidence, recording the
compiler-version match, and retaining replacement-increment precautions above.
The review revision changes only this report and C-N1i's current status. It
runs no build, query, sampler, service, corpus verifier or acceptance validation.
The additive audit checks receipt ordering, restored source bytes/modes/index
and image identity, original evidence preservation, and the two-document edit
boundary. The original four passed registered validations remain the validation
evidence; no rerun or renewed collection is claimed.
The first documentation audit passed preservation and chronology checks, then
failed a case-sensitive text assertion expecting “all 34 planned” instead of
“All 34 planned”. Its [failed receipt](../.cc/temp/c-n1i/review-01/check/receipt.json)
and pre-execution helper snapshot remain unchanged. The corrected assertion
was checked in a separate documentation audit; no product validation was rerun.

Task disposition: t1's source/image recovery is complete; t2's collection is
blocked and all slots skipped; t3 publishes a stopped disposition. AC1/AC2 have
source/build/restoration receipts, but runtime parity remains unmeasured. AC3–AC5
are not achieved as a measured comparison. AC6/AC7 retain the failure, exact
preservation, process disposition and binding historical gates. The mission's
performance-attribution objective remains unresolved.
