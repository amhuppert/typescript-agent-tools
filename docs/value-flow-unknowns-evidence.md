# V5 · Located unknowns

The 32 cases compare final project answers, including the exact set of (reason, file, start, exclusive end), outcome and three coverage assumptions. Each program has a private control whose only source is its literal and whose sinks are empty. All fixtures are static. [Test root](../tests/value_flow_unknowns.rs) · [Multi-file programs](../fixtures/value-flow/unknowns)

## Unknown table against cases

The result column gives the expected coverage for the listed directions. **S** means sources and **K** means sinks. The tests also check the empty direction when the selected value only enters or only leaves. The first group uses `external_code` unless another reason is given.

| Row | Form | Case | Located at | Reported in | Result |
| --- | --- | --- | --- | --- | --- |
| External value read | Two reads of the same library global (`Date`), ambient, declaration-only import, suppressed missing import, host object | `external_value_reads` | Each read token or `import.meta` | S held value at its own read only, K complete | Partial |
| External property read | `host.value` | `external_property_read` | Host identifier and member expression | S member and alias, K member at member expression only | Partial |
| External binding write | `outside = written` | `external_binding_write` | Assignment | K written | Partial |
| External call | JSON parser, external array’s `map`, RegExp’s `test`, literal external import | `external_calls`, `dynamic_import` | Call, also the external member read on the path from an external receiver | S result and callback input, K argument, receiver and import options | Partial |
| Built-in member | Project array’s `map` read as a value | `builtin_member_read` | Member expression | S member expression and method binding. K member complete | Partial |
| External store | Request, global cache, environment variable, CommonJS export, received built-in | `external_property_stores` | Each assignment | K stored value, zero concrete destinations. Other array’s read complete | Partial |
| External construction | `new Ext(arg)`, implicit super, explicit `super(message)` in an Error subclass | `external_construction` | Direct `new`, subclass declaration or explicit super call | S result and post-super `this`. K argument, construction receiver and derived class at their crossing | Partial |
| External superclass | EventEmitter handler and missing member | `external_base` | `super()`, plus missed member read for its value | S handler input and read | Partial |
| Escaped storage | Field read after 32 unrelated calls, escaped async resolution | `escaped_storage`, `uncalled_exports` | `register(settings)` or uncalled GET declaration | S field and K inner object. K resolution and returned value. Resolution S is complete with only the returned literal | Partial |
| Escaped callable | Retained callback writes its input into `saved`, returns local value | `escaped_function_and_retained_callback` | `retain(callback)` only, including after `invoke()` | S parameter and saved value, K returned value | Partial |
| Uncalled export | Async GET returning a literal, sync handler returning an object, object method, array of handlers | `uncalled_exports` | Each callable declaration | S input, K returned values and async resolution | Partial |
| Unconstructed export | Class constructor and method | `unconstructed_exported_class` | Class declaration for constructor, method declaration for method | S inputs and method `this` | Partial |
| Closed-project export | Export with an examined caller | `internally_called_export` | Caller’s literal | S result and parameter, K parameter | Complete |
| Escaped prototype | Second instance never passed to inspector | `escaped_prototype_lookup` | Property operation and first instance’s escape | K receiver at operation, S load and K stored value at both sites | Partial |
| Possible Proxy trap | Computed get, set, delete and `in` | `proxy_trap_key` | Member, assignment, delete expression or membership test | K key at its own operation. Boolean membership result complete | Partial |
| Script-global binding | Mutable shared across scripts, immutable control | `script_globals` | Binding names | S and K mutable, K immutable | Partial |
| Catch | Caught literal and catch around `JSON.parse` | `catch_entry` | Catch clause | S binding alongside the examined throw when present, zero concrete sources in parse-only case. Caught payload’s sinks complete | Partial |
| External thrown slot | File, throwing async function and its awaiting caller, async generator, uncalled and retained function | `external_thrown_slots` | Reachable file/function exit. The async generator also defers at its call. Thrown object’s allocation for its storage | K payload at exactly one external thrown exit even across the await chain (generator call also has `unsupported_semantic_form`), S field and K stored detail at allocation | Partial |
| External resolution | Awaited external promise, async return of it | `promise_resolution` | Await expression or return statement | S resolution, K promise | Partial |
| Synchronous iteration | External iterable, pattern from external call, array and call-argument spreads, escaped project array, plain object, string, generator call | `unsupported_iteration` | For-of statement, pattern or spread | S yield, K iterable. In `take(...held)`, K held and S parameter at `...held`. Escaped array retains its element and sort site | Partial, `external_code` for external operand or external iterator lookup, `unsupported_semantic_form` for plain object, string and generator |
| Generator / yield | Generator call, plain yield and delegation to a generator call | `generator_and_yield` | Generator call, `yield input` or `yield* records()` | S generator operand at its call, K operand at its yield, S resumed value at that yield | Partial, `unsupported_semantic_form` |
| Decorator | Class decorator | `decorator_domain` | First decorator | S binding, K decorator | Partial, `unsupported_semantic_form` |
| Arguments | Actual argument and `arguments` value | `arguments_expression` | Expression | S result, K argument | Partial, `unsupported_semantic_form` |
| Dynamic import | Non-literal direct await and unused promise, literal `node:path` with and without options | `dynamic_import` | Import call | S non-literal resolution beside project namespace, K published value only for the unused promise. S external literal import, K options | Partial |
| Resource declaration | `using` and `await using` | `using_resource` | Resource declarator | K resource. Binding’s source is the initializer | Partial, `unsupported_semantic_form` |
| Async iteration | `for await` over a project array | `for_await` | Whole statement | S target, K iterable | Partial, `unsupported_semantic_form` |
| JSX | Intrinsic, project component, multi-child fragment and keyed element with external automatic runtime | `jsx_external_factory` | Whole element or fragment | S result and component props parameter. K tag and prop at the element, both children at the fragment, separate key at the keyed element | Partial |
| Inexact name | Unpaired surrogate in store and load | `unrepresentable_property_name` | Quoted name. Dynamic load also reaches its built-in terminus | S load, K stored value | Partial, `unrepresentable_identity` at name |
| Full slot | 257 distinct literals passed to one parameter | `too_many_values` | Parameter | S downstream lists precisely literals 0–255. K first argument reaches downstream, K rejected 257th reaches only the unknown | Partial, `too_many_values` |
| Types are not identity | Cast JSON result and unrelated constructed instance | `types_are_not_identity` | Parse call | S cast value has zero concrete sources | Partial. Allocation K complete with only its local binding |
| No path versus unknown | Token copied locally or handed to external code | `no_path_versus_unknown` | Local binding or `send(token)` | K token | Complete with only the copy, partial at send |
| Generated field read | 250 calls and 250 reads | `unrelated_calls_leave_field_read_complete` | Literal in `o.a` | S final read, K final binding | Complete |

## Findings and dispositions

- **External reads.** In a module, `const held = Math;` failed the original table’s prediction for `held --sinks` (empty, complete, run `d6584bc5`). A read introduces a value. The separately selectable property expression in `const held = host.value` also exchanges with its own property-read site. Accordingly `const r = JSON; r.parse(input)` gives `r --sinks` both the lookup and the call. Split the external-read row and pinned both selections. [V4a2 R5/R16](value-flow-v4a2-evidence.md) · [V4h-1 external method-read review](value-flow-array-methods-evidence.md)
- **Escaped prototype.** In `class A {} inspect(new A()); const second = new A(); const read = second.x;`, the initial `read --sources` expectation omitted `second.x`. V4a2’s P5 explicitly requires the read as well as the prototype’s escape. Added the load direction to the lookup row. [V4a2 P5](value-flow-v4a2-evidence.md)
- **Export declaration identity.** In `export class A { run(x) { const seen = x; } }`, the expected class span for `seen` was wrong. The export-reachable callable is the method. Its declaration is the entry site. The class declaration owns constructor entry. Corrected the expectation under the existing rule. These two location failures and the external receiver failure were run `3b8ef82d`. [Examined universe](flow-design.md#examined-universe)
- **Iteration and disposal.** Updated the synchronous iteration row for project collections, modeled Map iterators and deferred string iteration. Removed `for await` from ordinary iteration and resolution and recorded its statement deferral. Recorded the resource declaration’s one-way escape and preserved binding identity. Corrected the corresponding agent wording and the guide’s older account of external stores, whose sinks end at the assignment with zero concrete destinations. [Collection iteration](value-flow-collections-evidence.md) · [V4e-2](value-flow-v4e2-evidence.md) · [Resource binding, row 23](value-flow-v4b2-evidence.md) · [External store, row 13](value-flow-v4b1-evidence.md)
- **Property spelling and fullness.** Specified the load/source and store/sink directions for an inexact name. Added the value-limit row from adopted assumption 7 to the summary table. Its limit and solver treatment are unchanged. [V4b-2 row 27](value-flow-v4b2-evidence.md) · [V7b](value-flow-value-cap-evidence.md)
- **Plan reconciliation.** Added external binding writes, external property and built-in member reads, direct construction, trap keys, thrown exits, resource and async-iteration deferrals, inexact names and full slots to the plan’s original examples. V4h makes `map` on a project array with a project callback a transfer. The boundary case uses an external array. V4f supplies the catch entry and located thrown exits. The breadth-session rows remain deferred, including project iterator and thenable cases. The disposal-scope *throw* row is explicitly future work (P24, no corpus production use). The resource declaration itself is covered as requested.
- **Dynamic import (review).** In `export const published = {}; const spec = './runtime'; const pending = import(spec);`, the previous table predicted no exit for `published`. Run `020d5b84` reported the call. V4b-4 records that a non-literal import whose promise is not directly awaited lets its summary escape at the call, even with an unused promise and no `then` export. The table and its preceding explanation now distinguish this from assimilation at a `then` export. The directly awaited control keeps `published --sinks` complete. The external-call row now names literal imports resolving outside the universe, covered with and without options. [V4b-4, row 18](value-flow-v4b4-evidence.md) · [V4b-2, row 11](value-flow-v4b2-evidence.md)
- **Iterator lookup (review).** In `const iterable = ['file']; iterable.sort(); for (const element of iterable) { const seen = element; }`, the superseded row predicted `unsupported_semantic_form` at the loop. Run `020d5b84` reported `external_code`. The reason comes from the operand or iterator lookup. Both directions reach the loop and the unsummarized call, and the target retains the concrete element. The guide and skill previously claimed a spread made every answer partial. The fixtures’ independent controls stay complete in both directions. The generator example now places the target’s unknown at the loop, with a separate deferral for the call result. [V4e-2 iteration](value-flow-v4e2-evidence.md) · [V4a2 escaped-array spread](../tests/value_flow_located_boundaries.rs)
- **Prototype store (review).** In `class A {} inspect(new A()); const second = new A(); const stored = {}; second.x = stored;`, the stored value reaches the operation and the escape through the prototype. The lookup row now includes this storage direction. [V4a2 R8a](value-flow-v4a2-evidence.md) · [V4b-1 storage escape](value-flow-v4b1-evidence.md)
- **Assertions (review).** Unknowns compare complete source ranges. The uniqueness check rejected four ambiguous fixture spellings before correction (`30012895`), including the `host` and `items` reads. The built-in read selects the member in both directions. The cast example queries the allocation directly, and the full-slot case checks all concrete downstream sources and the rejected argument’s empty destination list. The other review additions in the matrix exercise existing rows at corpus-used sites. All passed on the unchanged solver (`a69ccda4`).
- **Escaped promise resolution (second review).** In `const body = 200; export async function GET() { return body; }`, the table predicted the declaration in both directions. With the declaration required in `GET --returns --sources`, run `7c8b4496` failed on its empty unknown set. The accepted `deaeb3f` CLI confirmed all three selections on that minimal program. The returned literal was the resolution’s only source. Both `body --sinks` and `GET --returns --sinks` reported the declaration at `main.ts:2:1–2:45`. The raw answers are in `.cc/temp/v5-review2/pre-change-resolution/`. Updated the storage row and escape rules to distinguish read-only resolution from writable fields. V4c documents that the resolution slot links outward only, as implemented by `Graph::link_storage`. [V4c evidence](value-flow-v4c-evidence.md)
- **Other second-review cases.** Each `Date` read reports its own token. The throw in `fail` reaches a catch beyond `await relay()`, yet the payload’s sinks report only the exit at `fail`. Explicit `super(message)` receives the argument, construction receiver and derived class, and post-super `this` retains the instance alongside the unknown. Selecting the generator call in `yield* records()` distinguishes its call-site source from its yield-site sink. These existing table predictions passed on the unchanged solver (`c7881643`). [V4a2 R16](value-flow-v4a2-evidence.md) · [V4f thrown exits](value-flow-exceptions-evidence.md) · [V4b-1 construction](value-flow-v4b1-evidence.md) · [Generator row 16](value-flow-uncertainty-design.md)
- **Call spread and automatic JSX (third review).** In `take(...held)` with an external iterable, the operand’s sinks and the receiving parameter’s sources report only `...held`. In `<>{heading}{detail}</>`, each child reaches the implicit array’s elements and escapes at the fragment. In `<panel key={toastId} />`, the key escapes directly with zero concrete field destinations. Both JSX results have the whole construct as their only source. All 14 source/sink selections on the accepted release matched the existing rows. Moving the spread site to the enclosing call and skipping the first fragment child failed their respective assertions (`0617e788`). Substituting the tag for the separate key lost the keyed-element exit (`121629a9`). All three treatment edits were restored. [Iteration and JSX design](flow-design.md) · [Automatic JSX call shapes](value-flow-v4b3-evidence.md)
- **Fixture setup.** An unsuppressed missing relative import failed project loading (`44001069`). The admitted unresolved-import case uses the loader’s existing diagnostic-directive contract. The automatic-runtime fixture supplies the external runtime declaration, and parameter selection uses its source position (`b5660a40`). These setup failures preceded value-flow selection.

## Deliberate breaks

Each run changed one line in the treatment, ran the new root through registered validation and restored the file. Each named assertion failed on the final unknown set.

| Reason | Case | Temporary change | Failure | First run / review rerun |
| --- | --- | --- | --- | --- |
| `external_code` | `external_binding_write` | Reverse written-value → write unknown | Written value’s sinks lost the assignment | `2d7d00a4` / `577b3447` |
| `unsupported_semantic_form` | `arguments_expression` | Omit all-arguments escape | Argument’s sinks lost `arguments` | `32620102` / `9da5ff50` |
| `unrepresentable_identity` | `unrepresentable_property_name` | Reverse the inexact store edge | Stored value lost the quoted-name unknown and reported two external operations | `e93257bf` / `78f7a2bb` |
| `too_many_values` | `too_many_values` | Raise the limit from 256 to 257 | First argument’s sinks lost the full parameter | `0c049f20` / `2bbc1d03` |

## C-V1 distribution baseline

The accepted `deaeb3f` binary ran once per requested direction on the frozen corpus. Both answers exited 1 (partial). The module binding had 36 destinations. The class return had one source. The manifest’s class journey selects sinks. An initial manifest replay ran that direction. The class column below uses the separate `--returns --sources` run, verified from its JSON selection. Raw JSON and exit receipts are in `.cc/temp/perf-investigation/v5-distribution-{module-const,class-sources}/`.

| Reason | module-const sinks | class-returns sources |
| --- | ---: | ---: |
| external_code | 220 | 220 |
| unsupported_semantic_form | 0 | 0 |
| unrepresentable_identity | 0 | 0 |
| too_many_values | 8 | 8 |
| **Total** | **228** | **228** |

| Exact message | module-const sinks | class-returns sources |
| --- | ---: | ---: |
| `call may enter external or deferred runtime code; values, writes and callback effects are unknown` | 121 | 121 |
| `property lookup may reach external code: an escaped or external object, or a Proxy, may receive the receiver, a stored value and the key here` | 88 | 88 |
| `property read of an external value may enter external code; its value and mutations are unknown` | 11 | 11 |
| `too many distinct values reach this point to track each one; values that arrive beyond the limit are this unknown from here on` | 8 | 8 |

## Scaling and validation

The library’s `combined_unknown_table_shapes_are_linear` uses the existing generators and counted-work bounds. Each size builds and solves one project. The script globals, module scopes, classic and automatic JSX files, and distinct dynamic-import export names retain their separate semantics. The largest size keeps the shared inputs below the 256-value cap.

| Size | Escape links | Value inclusions | Edges | Worklist steps | Watch replays |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | 6,506 | 15,697 | 16,949 | 25,881 | 33 |
| 64 | 12,906 | 31,121 | 33,653 | 51,321 | 65 |
| 128 | 25,706 | 61,969 | 67,061 | 102,201 | 129 |

All retained changes under `src/` are in the existing library test module in `solve.rs`. The production solver and the expected values in existing tests are unchanged. The candidate therefore takes the source-change validation path solely for the library test. Registered check receipts are under `.cc/temp/v5/`.

- Format, lint, new root, library and isolated CLI passed (`b4f1310b`, `bacfa2e7`, `be503170`, `b8343ec5`, `4239e459`). The other 44 value-flow roots passed in six batches (`01150d92`, `2a162ee6`, `811af8d2`, `7d03fb15`, `d2c0ff45`, `a645c6f2`).
- The runtime oracle passed all 34 tests with zero skips (`0629aa1d`). The new programs are static query fixtures, so the runtime oracle gained no execution row.
- Release build `ea8e68d9`. All 3,144 strict requests and 13,622 token requests matched exit status, stdout and stderr. Both sides had zero Internal errors. The strict and two token receipts are `036adb63`, `edf5f863` and `d6edd342`. Each comparison restored the historical replacement fixture from `d7e7067^` for its run and removed it afterward. Release SHA-256 prefixes were `384f28145c95` (accepted) and `ac4bb6a3bb4d` (candidate).

### Review candidate

The revised root passed all 32 cases. Format, lint, the root and the library passed (`1564a256`, `6bf50f29`, `a4c5e0dd`, `c44407da`). All 44 other non-CLI roots passed in six batches (`9c42653f`, `2aee9bed`, `8754f5b5`, `ee96638e`, `ff0f7b43`, `7611d5d0`). The CLI root passed alone (`1ef6eb08`), and all 34 runtime-oracle tests passed with zero skips (`393b706e`).

The new strict run matched exit status and both output streams for all 3,144 requests, with zero Internal errors (`fe35922c`). It used the same release binary as the first candidate. The review changed tests, fixtures and documentation. The first-candidate token differential, cost measurement and two distribution runs apply to that binary. Receipts, including both stale-row failures, are under `.cc/temp/v5-review/`.

### Second review candidate

Format, lint, all 32 V5 cases and the library passed (`46bc9cf3`, `5b8b9f2b`, `fc2a7265`, `19c3ad7d`). The other 44 non-CLI roots passed in six batches (`59c079b7`, `699f824d`, `f158a2db`, `a68e53ba`, `4b8c3e09`, `b26ee23a`), the CLI root passed alone (`d9d5fe23`) and all 34 runtime-oracle tests passed with zero skips (`71587446`). The strict comparison again matched every byte and exit status for 3,144 requests with zero Internal errors (`25369de8`). The worktree process check found zero test binaries and zero reference services. Receipts are in `.cc/temp/v5-review2/`. This review changed tests, one fixture and the design, plan and evidence documents. The release binary has the same SHA-256 as the first candidate, so its token, cost and distribution receipts still apply.

### Third review candidate

Format, lint, all 32 V5 cases and the library passed (`83e1b96d`, `232b3b8c`, `3fed9611`, `40b416b3`). The other 44 non-CLI roots passed in six batches (`8bfe74e9`, `8e7da203`, `d890237a`, `40c08ee9`, `49f16217`, `65b35db8`), the CLI root passed alone (`467e00b6`) and all 34 runtime-oracle tests passed with zero skips (`e6fd0fc1`). The strict comparison again matched every byte and exit status for 3,144 requests with zero Internal errors (`7ddcb97e`). The worktree process check found zero test binaries and zero reference services. Receipts are in `.cc/temp/v5-review3/`. This review extended the test root and its JSX fixture and updated the plan and evidence. The 14 pre-change answers and the mutation verdicts are in the same receipt directory. The release binary has the same SHA-256 as the first candidate, so its token, cost and distribution receipts still apply.

### Module-const cost

Registered measurement receipt `2f064b2f`. Each direct process ran alone through `profile-run.sh` with a 600,000 ms deadline, 14,000 MiB budget, sampling disabled and processor limit 100. Load is the one-minute average before the run. Raw conditions, stdout, exit status and counters are in `.cc/temp/perf-investigation/v5-{base1,cand1,cand2,base2}/`.

| Run order | One-minute load | Wall s | Instructions retired |
| --- | ---: | ---: | ---: |
| base1 | 15.76 | 60.67 | 384,943,649,234 |
| cand1 | 8.62 | 59.71 | 381,692,047,110 |
| cand2 | 4.71 | 59.53 | 381,201,615,895 |
| base2 | 3.78 | 59.62 | 382,010,111,403 |

Mean instructions were 383,476,880,318.5 accepted and 381,446,831,502.5 candidate (-2,030,048,816.0, -0.52938%). All four module-const outputs matched the pre-change distribution run byte for byte.

The final process check found zero worktree test binaries and zero reference services. The temporary comparison wrapper and historical fixture were removed.
