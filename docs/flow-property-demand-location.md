# Property-demand location ownership (C-N1k)

Implemented and uncommitted. The two-file representation change removes the
redundant `PropertySymbolValue.consumer`; `TypeDemandState.location` is the sole
stored source for property demands. The same first consumer reaches unchanged
raw-read/write completion before wrapper cache admission. Compatibility passed:
the identical six-file batch before/after, the isolated full Rust suite, format,
lint, and exact archived stdout/stderr/exit/signal equality for all 28 diagnostic
requests. No new oracle, behavior test or private-layout test was needed.

This proves removal of one owned `Location.file` clone per **new** property
demand, not the number of demands, enum/arena size, allocation count or physical
memory saved. Completion still clones the retained location. The timing sample
below is diagnostic and cannot establish a speedup or causation.

## Scope, preservation and design

The production delta is restricted to `evaluation.rs` and
`evaluation/property_symbols.rs`; no other recipe, semantic owner, cache,
identity, recovery operation or public contract changed. The operating envelope
is the existing local author-operated CLI/service on large projects. Keeping
two immutable copies preserves a redundant ownership obligation; the selected
common owner removes it without new caller responsibilities. A shared-location
or interning abstraction would exceed this task. This applies the Ousterhout
single-owner/information-hiding approach without adding machinery.

All new evidence is under `.cc/temp/c-n1k/`. `baseline-files/` preserves initial
tracked/untracked bytes and modes; `sources/baseline/` and `sources/candidate/`
archive the complete 986-input maps plus the benchmark input. Initial modes,
bytes and hashes also match all 987 C-N1j input records. `production.patch` is
the incremental two-file delta above accumulated uncommitted work, not a patch
against HEAD. `final-scoped.patch`, `preservation-before.json`,
`preservation-final.json`, `index-before.bin` and `invariant-source-check.json`
record authorized changes and unchanged historical evidence/index/non-scope
inputs. HEAD remains `1d203535f29620e7c2c131ac127fafcad05e519f`.
Only C-N1k's current status in the plan is updated. No commit, merge or release.

## Location lifecycle and compatibility coverage

The inventory was taken before editing; source line references below name that
preserved baseline. `all-arena-search.txt` also records the final broader audit.

`rg` results are in demand-reader-search.txt. `Location` in references.rs:219 owns a String and start/end positions. `TypeDemandState` stores an optional common location. `register_demand` only pushes the supplied entry; no post-publication location assignment exists. The arena is evaluator/request-local.

- The sole PropertySymbolValue constructor is register_property_symbol_demand (property_symbols.rs:2064). Cache hit returns the existing ID using (PropertySymbolId, writing); the old miss cloned the first consumer into both fields. The new miss keeps only the common-location clone; arena publication followed by map publication is unchanged.
- Callers: project_property_symbol (property_symbols.rs:1411) registers a read and, unless readonly, a write. instantiate_properties_completion (generics.rs:2313) registers replacement read/write questions only when actual instantiated symbol identity changes. Ordinary, created/composite and instantiated property associations all feed the same registration/dispatch owner.
- Signature-parameter callers (added after review): `signature_parameter_value` (signatures.rs:1655) registers declared parameter value types with `writing = false` at `&parameter.location`. `parameter_value_with_symbol` (signatures/composite.rs:542) registers cloned/instantiated parameter value types at its supplied consumer, retaining the call/display transformations; it is reached by signature parameter cloning, `parameter_with_type`, and generic `instantiate_parameter_value_completion`. `synthetic_parameter_value` (signatures/composite.rs:594) registers synthetic parameter value types at its supplied consumer, including rest-tuple expansion. These three sites use the same constructor and immutable first-location rule, so their source observations remain identical. They extend the affected population beyond ordinary object members; their share of demand counts remains unmeasured. The explicit caller search is retained in `.cc/temp/c-n1k/review-01/caller-search/`.
- The sole active dispatch is demand_completion (evaluation.rs:470), after signature reverse-attachment dispatch but before wrapper Installed/Failed/Resolving admission. It previously cloned the recipe consumer; it now clones the identical common location and delegates to the same property_raw_type_completion or property_write_type_completion. The second PropertySymbolValue match is an unreachable assertion after wrapper admission. Raw/read/write owners, property caches, native completion and recovery/replay remain unchanged.
- Common-location readers in demand_completion: wrapper Resolving creates its circular-member-read diagnostic at entry.location; normal unresolved resolution clones entry.location for parameter optional reads and invariant checking. Both reject absent source as internal("unresolved demand has no source"). They remain unchanged. Property dispatch now clones that same common location and use the identical invariant error rather than introduce a fallback.
- Generic default completion (generics.rs:1356) reads the deferred default's common location (falls back to current consumer only when absent), then passes it into type instantiation. No change to that location or fallback.
- generics.rs demand_location (2668) reads the common location; Known or absent source uses the existing consumer fallback. Indirect callers: type parameter constraint instantiation (2470), fresh_instantiated_demand (2680), and instantiate_demand_completion (2694). Fresh demands serve defaults (2478), predicate asserted types (2541), and signature returns (2544). Cached instantiation retains (demand, mapper) and original first location. All observations are identical because the common location is retained byte-for-byte.
- Other demand arena readers: signatures.rs installs/reads only state at 211 and 1047; signature return completion at 1482 clones recipe/state but obtains its location from the signature return association. signatures/composite.rs:411 inspects only recipe to recover the declaration return recipe. The indirect has_return_property reader (signatures.rs:121), called by functions.rs, resolution.rs and signatures/composite.rs, reads only state.has_type through its borrowed demand slice. None reads or mutates the redundant property consumer. Other recipe variants remain untouched.

The invariant argument is structural: both old locations originate from consumer.clone() in a single constructor, published locations are immutable, and a hit retains the first entry. Replacing the dispatch read preserves file/start/end, first-consumer selection, order and multiplicity; it removes exactly one construction-time owned-path clone per miss. It does not remove the completion-time clone or measure counts/layout/physical savings.

## Existing public compatibility coverage

| Test | Evidence and paths |
| --- | --- |
| type_property_summary_continuation | Plain and getter/setter summaries, repaired variants and graph child expansion; exact primary error path/position and ordered recovered reason/message/file/start/end. Retained property-summary-continuation compiler evidence; no expected values changed. |
| type_property_lookups | Native numeric/index property assignment then final read, strict/loose/unchecked, summary and expansion. |
| type_property_clone | Canonical and transient union-clone methods/fields/accessors, Generic<T>/Generic<U> instantiation and optionality; final query outcomes across strict/loose/exact and expansion. |
| type_recovery_continuation | Recovered members and later dependencies, compound setter checking, ordered primary/cause locations; output cause limits below/at/over. Existing pinned expected-tsconfig/loose/exact JSON. |
| type_composite_properties | Created union/intersection property reads/writes, getter/setter differences, deferred values, readonly/missing/unhealthy distinctions across strict/loose/exact. |
| flow_switch_consumers | Existing whole Internal/internal_failure propagation, no-demand filters, exact public result/location comparisons and native-backed healthy expectations. These are product boundary tests, not fresh native claims for blocked N8c. |

Parameter-type compatibility was also exercised by the already-passed **full**
Rust suite, separately from the six-file focused batch: `tests/type_signatures.rs`
checks declared parameter value types, optional/display distinctions, unresolved
annotations and canonical identities; `tests/type_signature_mapper.rs` checks
actual-reference substitution and cloned/instantiated parameter identities;
`tests/type_composite_signatures.rs` checks combined parameter types; and
`tests/type_expanded_parameters.rs` checks synthetic rest-tuple presentation
against retained strict/loose native expectations while preserving graph
parameter identities. `tests/type_signature_summary_continuation.rs` checks
entered parameter/return recovery, optional/initialized acquisition multiplicity
and source locations. This maps existing public assertions, not instrumentation
or a new count of parameter demands. No tests or captures were rerun for this
documentation correction.

No concrete uncovered compatibility case was identified. No new oracle or implementation-layout test is warranted for this representation-only change. The public tests do not count demands or assert allocation layout.

## Registered validation and executable provenance

All commands used `cctl validate run --queue-if-busy`; the two identical focused
runs used `--require-match` and each matched six explicit files. UTC/monotonic
command windows, raw outputs and matching before/after source hashes are in
`validation/` and the corresponding `*-sources-before/after.json` files.
Full Rust ran alone, with no concurrent task build in this worktree.

| Check | Registered receipt | Actual runner outcome |
| --- | --- | --- |
| baseline-focused | `vrun-8f02266e-32f0-4468-9106-ec8a7cb4d951` | rust tests: passed, 0 skipped |
| candidate-focused | `vrun-e0a5e54e-a18b-40f3-8e2d-fc8514d1e8ce` | rust tests: passed, 0 skipped |
| candidate-full | `vrun-cff30cef-e317-4acc-83ad-7d0dbf6df1da` | passed; 3 platform skips listed below |
| format | `vrun-79d74bad-0471-45c8-b382-177a5875c745` | format: ok |
| lint | `vrun-37360a1d-064a-408f-9aa7-864abc006899` | lint: ok |

Platform skips returned by the registered full suite:

- `a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command`: the file system refuses names that are not UTF-8 (Illegal byte sequence (os error 92)).
- `a_working_directory_that_is_not_unicode_is_unsupported_input`: the file system refuses names that are not UTF-8 (Illegal byte sequence (os error 92)).
- `an_included_file_without_a_unicode_name_is_unsupported`: the file system requires Unicode names.

Ordinary Rust execution also leaves two declared `#[ignore]` tests unrun:
`project::program::tests::list_configured_program` (requires explicit program
configuration/listing) and `cli_registry::write_reference` (writes generated
docs). `ignored-test-declarations.txt` records these separately from the
runner's platform-skip report above. No expectations were edited.

| Image | SHA-256 | Embedded build | Registered storage build |
| --- | --- | --- | --- |
| Baseline | `e563edca25bdbbe85d02e30fee65c48f7005d4998de080637826e5e487d42155` | `18e2855f094b12c8-a0e3` | `vrun-d51635ce-0905-45f1-97fd-c035e3636746` (inherited) |
| Candidate | `0662565d82ac00491ab2119ac9fa45521afc912a3d2fbf03e78e06732fab7c7d` | `18e28c096d5b48e0-12ae` | `vrun-d21df31a-bdde-47a8-8bcf-51ab9e3ed4d8` |

`reuse-admission.json` binds the baseline to the exact C-N1j copy, C-N1i source
map and successful receipt. It uses C-N1j `review-01/compiler-stream-bindings.json`
to bind each current compiler's own version streams. The embedded `image` record
retains the inherited, superseded `compilerVersionStreams` list verbatim,
including reconstructed compiler-version-33666. The additive `fieldSupersessions`
note explicitly supersedes `/image/compilerVersionStreams` **in this C-N1k
receipt** with `/correctCompilerStreams`, the per-compiler binding verified by
`admit.py`. The original pre-amendment receipt is retained under
`review-01/before/`; no compiler/version observation is changed.
Inherited parsed environment observations
remain parsed; no stronger historical provenance is claimed. The reconstructed
image is neither used nor described as the historical C-N0 executable.

`images/candidate/identity.json`, `candidate-build-complete.json`,
`builds/candidate/registered/` and raw process/mapping/version receipts bind the
new executable to the registered full `storage-benchmark-build`. Cargo package
is `typescript-parser`, executable `tsparse`; the matching package output's
embedded build ID selects the archive. Compiler observations are bounded, and
launcher environment is not claimed to be a full per-compiler environment.
The temporary build observer was joined before collection; production contains
no observer.

## Fixed comparison

`offline-preflight.json` freezes `schedule-ledger.json` and the executed
controller hash after six offline checks. Exact paths/arguments come from the
C-N1j controller, with cwd `.cc/temp/command-center-aa484f4-corpus` and config
`tsconfig.native-corpus.json`. `executed/` retains helper revisions. Direct
requests ran baseline then candidate. Four fresh private service blocks ran
baseline/candidate/candidate/baseline, each after 30 seconds of settling, with
one annotated initialization and one warm round. All 28 slots completed;
no retries, substitutions, extra semantic probes or samplers occurred.

Every result, including partial member outcomes, equals the current C-N1j and
attempt-02 archived stdout/stderr bytes, exit code and signal. Each request's
`equality.json`, identity/doctor checks and `timing-index.json` preserve the
binding. Service generation stayed 1, with the exact copied executable mapping,
build/config/runtime/PID identity and default 60-second/6144-MiB limits.

**Direct-request environment difference from C-N1j:** C-N1k used `service_env`
for direct requests as well as service requests. Thus all eight direct requests
set a private, initially nonexistent `TSPARSE_SERVICE_DIR` and
`TSPARSE_SERVICE_IDLE_SECS=900`; C-N1j direct requests used plain `ENV`.
Both C-N1k images used the same override policy with distinct private paths.
The `--direct` path reads/validates the environment (`src/cli/query.rs`,
`Environment::read`) and executes locally rather than entering the service;
the runtime/idle overrides do not activate a service. Memory/time overrides
remained absent, retaining the 6144-MiB/60-second defaults. Exact environment
values are in every request receipt and `review-01/direct-environment-bindings.json`.
All 28 public outcomes matched, but this collection must not be described as
using C-N1j's identical direct-request environment. No measurements were rerun
or altered to erase this difference.

Times are CLI wall seconds, not CPU or exclusive allocation time. Direct,
initialization and warm slots are kept separate, including reversed order.

| Direct case | Baseline | Candidate |
| --- | ---: | ---: |
| annotated member | 17.992 | 13.887 |
| contextual member | 14.242 | 15.534 |
| JSX member | 13.017 | 12.325 |
| annotated Q4 | 10.126 | 10.372 |

| Annotated initialization block | Seconds |
| --- | ---: |
| 03-service-baseline | 15.535 |
| 04-service-candidate | 15.785 |
| 05-service-candidate | 16.081 |
| 06-service-baseline | 16.686 |

| Warm case | Baseline first | Candidate first | Candidate second | Baseline last |
| --- | ---: | ---: | ---: | ---: |
| annotated member | 5.821 | 5.562 | 6.200 | 5.799 |
| contextual member | 5.971 | 5.833 | 6.525 | 5.720 |
| JSX member | 3.289 | 3.346 | 3.231 | 3.392 |
| annotated Q4 | 0.229 | 0.255 | 0.248 | 0.233 |

**Apparent regressions for the owner:** direct contextual member and Q4 were
slower for the candidate. The second candidate warm block was slower on
annotated and contextual members than both baseline blocks; both candidate Q4
warm slots were also slower than both baseline slots. Candidate startup and
some other warm slots exceeded the lower baseline observation while remaining
within the baseline range. The complete slot comparisons are retained in
`apparent-regressions.json`; the tables above retain every observation.

These are single-slot observations, not a regression diagnosis. `host/` receipts
retain load, process, VM and swap observations around each request. Observed
one-minute load ranged 3.52–6.23;
swap in use ranged 3735.50–4338.25 MiB.
This is a shared laptop, not an isolated benchmark host; observations are lightweight,
not continuous attribution. No task build, test, source hashing, analysis or
heavy observer overlapped timed requests. Ordering and host variation prevent
turning noisy ratios into a speedup or physical-footprint claim. No rerun or
additional optimization was used to improve the result.

## Corpus, cleanup and retained gates

The new independent verifier passed before and after collection, including
original/local tracked and non-Git identity, 7,879 remapped captured inputs and
89 exact external inputs. HEAD is `aa484f422f00dfb64967d2008fac3c4f9a92538e`;
non-Git digest is
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
The authoritative snapshot provenance and C-N0 original baseline were checked
before scheduling. Original access occurred only through the copied verifier;
optional git locks were disabled. The corpus was neither modified nor executed.
See `corpus-verification-before.json` and `corpus-verification-after.json`.

Each service block's `cleanup.json` records scoped stop, actual PID exit,
post-stop absence, joined controller children and removal of its owned runtime.
No unrelated service was stopped. Direct blocks record no service launch.
`closeout-audit.json` independently rechecks all 28 output files,
exit/signal outcomes, schedule identity, cleanup and non-overlapping task
validation/build/source-enumeration windows. `collection-result.json` accounts for all slots; raw timing/UTC/monotonic
windows and output hashes are indexed in `timing-index.json`.

Both C-N1 acceptance attempts remain **FAIL**. Attempt-02 retains 16/16
journeys, five native/C-N0 summaries, Q5 outputs and settled footprint
2,304,061,440 below 2,471,798,784 bytes, but six timings still breach the original
1.5x bound. This increment is a verified storage simplification, not acceptance
closure. No acceptance rerun/rebaseline, Q5 experiment, N8c work, TypeScript
execution, distribution change or Part V advancement occurred. Capability F
remains incomplete. The selected C-N1k contract and owner implementation
authority govern over earlier increments' historical no-edit wording.

The primary receipts are the [incremental production patch](../.cc/temp/c-n1k/production.patch),
[preservation audit](../.cc/temp/c-n1k/preservation-final.json),
[public-output and cleanup audit](../.cc/temp/c-n1k/closeout-audit.json), and
[raw timing index](../.cc/temp/c-n1k/timing-index.json).

## Round-one optional advice

All three advisories were addressed after review passed: the caller inventory
now includes the three signature-parameter registration sites and existing
full-suite compatibility coverage; the inherited compiler-stream field has an
explicit local supersession note; and the direct-request environment difference
is documented. These are documentation/provenance corrections only. Original
pre-review files are retained under `review-01/before/`, with the incremental
patch and preservation checks in `review-01/corrections.patch` and
`review-01/amendment.json`. Earlier seals describe the pre-review files; the
amendment records the current corrected file identities. Production, tests,
controller, schedule, images and measurement receipts are unchanged. No build,
test, native capture or semantic request was added.
