# C-V0a: frozen inputs for the C-V0 measurement

Prepared after accepted V3af tree `afaac2b42f04502ee3d9cd2a6737ec55d9adc891`.
The [existing V3 inventory](value-flow-v3-completion.md) finds no remaining V3
transfer blocker. This is readiness to measure, subject to engine review, not
C-V0 acceptance or permission to implement V4. No behavior-level TDD applies:
this change contains documentation and a request manifest only. No value-flow
corpus request, performance campaign, production modification or new selector
was run or added.

## Frozen requests

[requests.json](../fixtures/value-flow/command-center-c-v0/requests.json) is the
single durable input for C-V0, V7 and C-V1. Each row records the raw source
SHA-256, exact one-based identifier anchor, source line, direction, returns
mode and complete CLI argument array. Run with cwd at the corpus root; resolve
the executable separately. Do not substitute another root after a slow, empty,
partial or refused answer.

| ID | Corpus-relative anchor | Mode | Selection and reason |
| --- | --- | --- | --- |
| observe-target | `src/lib/specs/workflow-cleanup-port.ts:24:15` | sources | `target` parameter of the implementation's `observe` arrow; owner explicitly reconciles the historical interface wording to this runtime target. |
| gateway-returns | `src/lib/agent-gateway/route-handlers.ts:38:17` | sinks, returns | `createAgentGatewayHandlers` function returns the handler object at line 98; called by `defaultHandlers` at line 101 and authored tests. |
| predicate-mode | `src/lib/notepads/service.ts:389:24` | sources | `mode` parameter of `modes.filter((mode) => …)` inside `agentPermittedModes`; not the historical filter expression or `modes` receiver. External filter behavior remains uncertainty. |
| factory-deps | `src/lib/agent-gateway/route-handlers.ts:38:44` | sources | Ordinary `deps` parameter with `{}` default, property reads and injected callbacks; test calls supply objects, including at `route-handlers.test.ts:18,125`. |
| class-returns | `src/lib/git/client.ts:41:7` | sinks, returns | `ExecFileGitClient`, concretely instantiated at line 58. Implicit construction and a real async method make this a production instance root, without inventing construction. |
| module-const | `src/lib/git/client.ts:58:14` | sinks | `defaultGitClient`, an exported module const holding that instance; used in `sessions/service.ts:285`, `git/rebase.ts:75` and `chat-spawning/spawn-base.ts:36`. Its broad production use makes it nontrivial despite sharing the class's source file. |

Single-file CLI evidence is in `.cc/temp/c-v0a/navigation-{1,2,3,4}.json`:
`--outline --depth all` on git/client and workflow-cleanup-port, `--show --name
agentPermittedModes` on notepads/service, and `--show --name
createAgentGatewayHandlers` on route-handlers (all with `--json`, no project).
The inspection binary was `target/release/tsparse`, SHA-256
`0662565d82ac00491ab2119ac9fa45521afc912a3d2fbf03e78e06732fab7c7d`;
it is **not** the measurement build. `--show --at 24:15` and `--show --at
389:24` on the respective files returned `not_found`: parameters are not
single-file declaration-catalog entries. Enclosing source establishes their
parameter syntax; current `semantic/value_flow.rs::select` uses `Source::select`
and lexical binding to select runtime identifiers. Function/class/const
anchors are catalog-confirmed. **Full runtime selection for all six remains
pending first measured execution.** Check returned root kind/location before
accepting a timing. The interface member in `execution-service.ts` is not a
substitute; type-only positions retain `UnsupportedTarget`.

## Preservation and execution inputs

Use `.cc/temp/command-center-aa484f4-corpus/tsconfig.native-corpus.json`.
Provenance remains under `fixtures/types/command-center/aa484f4-2026-10-12/`.
On 2026-11-01, the existing verifier passed with no failures:

```sh
node .cc/temp/c-n0/verify-local-corpus.mjs c-v0a-preparation-20261101
```

Receipt: `.cc/temp/c-n0/corpus-verification-c-v0a-preparation-20261101.json`.
It verifies original/local tracked bytes, dependency inventory, generated
inputs, config, fixture hashes and outside-prefix identities: 73,482 local
files, 103 symlinks; 7,968 captured inputs (7,879 under the original prefix,
89 outside). Content digest:
`0830758f216588c7ea738425bad3df86124a5d5a43dc6d1525bdc7abce05b97a`.
This is a point-in-time preservation check, not a fresh compiler capture,
project-load certification or performance result. No prerequisite was missing.
The verifier may refresh the local git index; it does not change source bytes.

Before and after measurement rerun that command with **new labels**. It needs
the exact `snapshotRoot`, absolute dependency inventory and outside inputs
recorded in provenance/manifests, including the historical `…-f03075` worktree.
If any is absent, report that exact path and stop: do not install replacement
dependencies, rewrite prefixes, regenerate goldens or overwrite old reports.
Also check each manifest source/config hash before spawning any request.

The next run needs only a throwaway `.cc/temp/c-v0/<unique-attempt>/` directory:
local `paths.json` (absolute corpus/executable paths), one capture script,
raw stdout/stderr and exit status per request, timing/counter JSON, census JSON,
a patch and build/source hash receipt. Host paths do not go in requests.json.
The script loads requests.json, resolves `paths.json`, then spawns each row's
`argv` sequentially with corpus cwd and the absolute executable. Keep all six
attempts, failures and timeouts; do not retry only unfavorable observations.
`--direct` prevents a warm service from contaminating loaded-project accounting.
Use the existing request controls unchanged and record their effective values,
OS/architecture, toolchain, build mode and competing load. A limit termination
or missing phase metric cannot certify the gate. JSON `partial`/exit 1 is an
expected semantic outcome; refusal, truncation or process failure is separate.

## Minimal throwaway capture patch for the next run

No patch is implemented by C-V0a. In the measurement run, save exact pre-edit
bytes and hashes, apply a small reversible patch to the owners below, build a
release binary with `cctl validate run benchmark-build --scope full
--queue-if-busy`, copy it to the attempt
directory, then restore and verify every touched source byte before reporting.
Preserve all accumulated work; never restore from HEAD. Hash the patch bytes,
all patched source bytes, Cargo.lock, build configuration/command, capture script
and final copied executable with SHA-256. Record the uninstrumented source hash
set alongside them. Counters are private scalar fields/temporary labels, with
one buffered record per request to stderr or a scratch file, never public JSON
telemetry. No persistent framework or per-event log is needed.

| Measurement | Actual insertion point and definition |
| --- | --- |
| Load baseline and query interval | `src/project/session.rs::ProjectSession::execute`, immediately after `reload()` publishes `current`, before `answering`; record monotonic time and current process RSS there. End after `answered`. Also retain cold load and complete CLI elapsed times separately. |
| Facts / solve / search | `src/project/semantic/value_flow.rs::search`: bracket `Facts::collect`, `solve::solve`, and `search::search` individually. Include all solver finalization passes, not just its first fixpoint. Record selection, root projection/assembly and delivery remainder separately; do not lose them from the direct-query total. |
| Origins / slots | At facts completion, solve completion and post-root projection, count `Graph.nodes` by `Report::Origin`, `unknown.is_some()` (pseudo-origins separately), and `Graph.values.len()` (all storage/expression/origin-carrier slots). Report those definitions, not only user-visible destinations. |
| Constraints | Record `edges.len()` plus separate dynamic vectors `calls`, `properties`, `conversions`, `initializations`, `iterations`, `deletions` at those same boundaries. Keep template constraints and generated edges distinct; publish their sum only with the components, since expansions are not independent templates. |
| Solution entries | `Graph::include` successful `values[slot].insert(origin)` counts unique `(slot, origin)` entries; confirm against `sum(values.len())`. Split seeds, copy, field, call and other. Count duplicate attempts separately if useful, never as propagated solution entries. Include pseudo-origins. |
| Projection attribution | Assign each measured copy, field or call **operation/template** a stable ID before receiver/target expansion, keyed by source location and transfer role. Carry that ID on generated edges at `Graph::transfer`, through immediate replay and `Solver::propagate`, and on deferred lookup/dispatch work. Classify by the originating template, not each generated edge's `Step.kind`. Increment its entry counter only on successful `Graph::include`; first successful admission wins in deterministic order. Keep seed/other entries separate and reconcile all counters with total unique solution entries. Generated-edge counts remain diagnostics, never the projection denominator. |

A copy template is one binding/assignment/default/select transfer role; a field
template is one property/element read, store or initialization operation; a call
template is one explicit invocation or independently requested implicit
conversion/iteration operation. Count templates once, including zero-yield
ones. A template's receiver candidates, prototype traversal, target dispatch,
arguments and generated helper operations do **not** create additional
projection templates. Preserve the parent ID through `Solver::access`,
`Graph::read_field`, call dispatch and deferred replay: known-field and
unknown-key edges, accessor calls and their argument/receiver/result edges all
belong to the operation that generated them. Independently authored operations
inside a dispatched body retain their own IDs. Deduplicated edges retain their
first creating template ID; record this deterministic attribution policy and
unattributed transfers explicitly. Any missing ownership leaves the projection
unestablished.

For example, one `x.p` read over ten receiver origins is **one field template**:
all ten candidates' generated transfers and successful entries contribute to
that template's numerator. An analogous destructured-property projection is
one census operation. Likewise, one call template includes all its argument,
receiver and result transfers over all target candidates. Dividing by generated
edges would discard precisely this expansion and is not permitted.


For memory, sample current RSS and macOS physical footprint separately at the
loaded baseline and phase boundaries; only **RSS minus RSS** participates in
the C-V0 request-memory calculation. Capture OS process high-water RSS through
exit (`getrusage`/`wait4`, normalize Darwin bytes versus Linux KiB). Record the
answering PID and verify the high-water measurement belongs to that same PID. It includes
load, so `max(0, lifetime-high-water-RSS - loaded-baseline-RSS)` is a conservative
upper bound on request growth, not an exact post-load maximum. Label it so;
a lightweight interval sampler may additionally report sampled post-load peak
and cadence, but must not replace the high-water bound with a lower sampled
value to pass. A load-dominated inconclusive bound needs a separately justified
measurement, not subtraction of a different process's baseline. Physical
footprint observations do not certify the separate final settled-footprint gate.
Use the same instrumented process for timings, entry counts and memory; retain
instrumentation overhead in the bound. Release mode and capture rules stay the
same across all six roots and later checkpoints.

## V4/V5 census and projection

During `Facts::collect`/`Facts::file`, use the existing searched-file predicate,
captured AST traversal and `erasure` owner to census runtime sites before the
V3 fallback skips them; include collect's JSON-file branch. Deduplicate by
`(corpus-relative file, token span, feature)`; nested independent operations
count separately, wrapper syntax does not duplicate its operation. Save located
rows plus totals, including zero categories. This is whole searched-universe
inventory, **not** a count of unknowns reachable from the selected root.

| Additional site unit | Closest measured class |
| --- | --- |
| Pattern binding/assignment target or default; runtime module/namespace/enum export binding, default-export expression, namespace/dynamic-import/JSON module value | copy |
| Destructured property/element/rest projection; object or array spread operation | field |
| Async result/return resolution, await expression, iteration/disposal operation | call |
| Throw/catch transfer, external binding entry | copy |
| V5 external field read/write or escape field projection | field |
| V5 external/uncalled-export callable entry, thenable, generator, decorator, eval, JSX runtime boundary | call |

Pattern bindings and their field projections are distinct added operations,
so a destructuring site can intentionally contribute a copy and a field row.
For V5, pair census rows with current fact/constraint locations: count **added**
operations only, report already-modeled external calls/entries separately, and
do not charge their existing propagation twice. Audit every current
`unsupported_semantic_form` branch against these categories; retain genuinely
unsupported V5 forms as located unknowns, rather than pretending V4 will
implement their execution. Report unmatched branches/sites explicitly. No
unmatched category or missing class sample may be silently assigned zero.

For each request and class `c`, let `N_c` be measured operation/template
constraints (before expansion, including zero-yield templates) and `E_c` all
successful propagated entries attributed to their generated transfers under
the policy above; `mu_c=E_c/N_c` is **entries per operation**, not per edge.
Let `S_c` be additional census operations in the same units. Record each census
feature's corresponding measured template role; split a census construct into
multiple rows when it adds distinct operations, just as patterns above add
copy and field operations. Receiver/target multiplicity stays in the measured
numerator, never in a second census count. An unmatched operation/template
mapping leaves the estimate unestablished. Preserve the plan's
projection: `P=sum(S_c*mu_c)`. With `E` all measured unique solution entries,
`T` measured direct-query duration (use complete CLI duration conservatively,
also report load and post-load durations), and `M` the request RSS bound:

```text
projected total time   = (T / E) * (E + P)
projected total memory = (M / E) * (E + P)
```

Keep raw `N_c`, `E_c`, `S_c`, `E`, `P`, `T`, `M` and the formulas in the report;
use no display caps or rounded values for decisions. Zero `E`, missing/zero
`N_c`, unresolved census attribution or incomplete capture leaves the estimate
unestablished; return the exact prerequisite for review, not a favorable zero.
The extra census pass and counters are charged to this conservative measurement;
these are projections, not measured V4/V5 costs or promises of linear scaling.

The unchanged gate is **measured plus projected ≤30 seconds per direct query
and ≤2 GiB request memory above the loaded project**, for every frozen root.
Failure returns Phase V to design before V4. Even a later pass leaves V7/C-V1,
C-N1/F, BackendModelInfo and final 2,471,798,784-byte settled-footprint obligations
open. Submit this preparation to the sole engine Astra xhigh blocking reviewer;
no review outcome is claimed here.

Preparation check: registered `format` passed, receipt
`vrun-85308086-d8c0-4c48-8a72-b8cb4893a0fc`. No production/test suite ran.

Review correction (ac-3): replaced the generated-edge denominator with
operation/template counts and specified parent attribution across expansion
and replay. The six requests, corpus and gate are unchanged. This is a capture
recipe correction only; no instrumentation or measurement was executed.

## Owner acceptance and staged execution (2026-11-01)

Run `run-c43461d8-52fc-4455-b76f-197675496be1` accepted candidate 2,
tree `f35c3c2df1a01779271d5cdb4483d7032e9e399d`, after format and full
Astra xhigh review. The owner verified all four changed documents/manifest
against the tree, plus the configuration hash and all six source hashes and
identifier anchors against the frozen corpus. Runtime selection remains pending.

Execute the gate proportionately: first capture a source-bound uninstrumented
release request with raw output, elapsed time and OS high-water RSS. A valid
request already exceeding the 30-second direct ceiling establishes failure
because projected additional work cannot reduce that cost. A bounded process
timeout after the ceiling can establish noncompletion within the time budget,
but not completed phase timings, selection success or memory projection. A
refusal or other incomplete prerequisite is reported separately, never as a pass.
On decisive failure stop the gate and report unmeasured roots/metrics; do not
build detailed attribution instrumentation solely to reconfirm it. If the
initial requests do not establish failure, use the reviewed capture/projection
recipe above before any passing conclusion. Keep every attempt and never
substitute roots or discard an unfavorable observation. V4 stays gated.

## Executable argv correction

C-V0b found all six requests rejected before load because value-flow does not
accept `--limit`. The owner removed only `--limit all` from each manifest argv;
all root identities, modes, source/config hashes and gate thresholds are unchanged.
Original attempts and the prior manifest remain recorded in C-V0b evidence.
Use the corrected manifest for the new uniquely named attempt, reusing the
source-bound copied release binary only after verifying its existing binding.
