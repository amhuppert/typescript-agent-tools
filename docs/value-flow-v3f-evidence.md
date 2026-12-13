# Capability F V3f evidence: stores through unknown receivers

V3f corrects the unsound complete answer recorded under
[V3e's limits](value-flow-v3e-evidence.md#limits-and-remaining-obligations),
per [plan task V3f](flow-plan.md#v3f-effects-of-stores-through-unknown-receivers).
It adds no flag, selector or schema member.

Status, 2026-10-29: implemented and uncommitted above accepted V3e tree
`52afb404e3fd34f2af4e372ab7bedb128a95baea` (HEAD
`1d203535f29620e7c2c131ac127fafcad05e519f`). Candidate 1 passed the
engine's blocking review (round 1); four of its five optional advice items
were applied and passed focused registered checks, not re-reviewed, and one
was deferred. No manual review was added. Nothing was committed, merged or released. The rest of V3, C-V0,
V4–V8/D, C-N1 and Capability F remain open.

## The failure

The V3e run review reproduced:

```ts
function f() {}
const a: any = [];
a.__proto__[0] = f;
const b: any = [];
const r = b[0];
```

`r`'s sources answered `complete` with no results (exit 0), but at runtime
`r === f`, because the store wrote `Array.prototype[0]`. The same held for
`a.constructor.prototype`, for plain objects (`a.__proto__.x = f`, then
`b.x`), and for primitive values. Cause: `solve.rs::access`'s unknown and
deferred receiver arms only added the value → unknown edge, and `cross`
turns that edge into an effect only for an allocation. A function only
escapes, and a primitive or an empty slot does nothing.

## Correction

The receiver decides, not the stored value. [[Set]] on a receiver whose
lookup is not modeled may call a setter or define the key on a shared object,
such as a built-in prototype that later reads reach. In `access`, a store
whose arriving receiver is an unknown (with its own reason, such as
`external_code`) or a value whose lookup is deferred
(`unsupported_semantic_form`) creates one located effect at the store per
store and receiver reason (`Solver::stores`). The effect does not depend on
which RHS origins arrive, or whether any do. The value → unknown escape edge
is kept. A deferred receiver's value now escapes into that effect, which
replaces the per-store plain unknown it used before; for that,
`Graph::effect` now returns its node, and three `facts.rs` match arms gained
braces. Reads, the terminus, modeled fields and elements, `__proto__` setter,
`length`, dynamic-key and unrepresentable-key policies are unchanged.
`search.rs`, `src/value_flow.rs` and the CLI renderer are byte-identical to
V3e. An object RHS also keeps its `cross` effect at the same site and
reason; the search's existing (location, reason) dedup shows the store
effect's message, which is created first. The tests pin that message.

## Proof

`tests/value_flow_unknown_stores.rs`, written before the change from ECMA-262
OrdinarySet and Part V's envelope:

| Test | Covers |
| --- | --- |
| `prototype_writes_leave_reads_of_other_objects_and_arrays_partial_at_the_store` | arrays and objects × `__proto__`, `constructor.prototype` and an alias of each × function, `1`, `"text"`, empty `let e`, `{tag}` RHS × `=` and `??=`; `r` is partial with exactly the store's `external_code` unknown with an `escape` witness, no results; `b`'s sinks reach it |
| `external_and_deferred_receivers_make_their_stores_effects_with_the_receiver_reason` | an uncalled export's parameter (`external_code`); function, string and number receivers, and `g.prototype` / `s.constructor.prototype` (`unsupported_semantic_form`), × the five RHS kinds |
| `a_mixed_receiver_keeps_its_modeled_transfer_and_the_unknown_store_effect` | `flag ? own : a.__proto__`: `own[0]` keeps `f` with `elements_store`/`elements_load` and is partial; an unrelated read is partial |
| `a_callback_stored_through_an_unknown_or_deferred_receiver_stays_uncertain` | `a.__proto__[0] = cb`: the parameter keeps the receiver's escape unknown and gains the store effect; on a function or string receiver it receives the store effect |
| `a_deferred_receiver_and_a_deferred_unknown_share_one_store_effect_in_either_order` | `flag ? g : h.prototype` and the reverse: one `unsupported_semantic_form` unknown at the store with the store message; `cb` escapes into it and into `h.prototype` (sources and sinks) |
| `repeated_arrivals_and_reasons_answer_one_unknown_per_store_and_reason` | three receivers with two reasons at four stores, including a self-referencing one: the answer lists one unknown per store and reason (search dedup hides node counts) |
| `solve.rs` unit `a_store_has_one_effect_per_receiver_reason_however_many_receivers_arrive` | two `external_code` and one `unsupported_semantic_form` unknown plus a function and a literal reach one store: exactly two effects in the graph |
| `modeled_stores_stay_complete_and_built_in_reads_stay_local` | own field, alias `??=`, elements and alias `\|\|=` of functions and primitives stay complete; `arr.map`, `arr.__proto__.x` and `o.method = arr.push` stay local `external_code` reads |
| `the_counterexample_reaches_the_library_direct_cli_and_service_with_one_document` | the failure program: exit 1, `results: []`, unknown at 3:1, text `unknown app.ts:3:1 external_code: …` and `via escape at app.ts:3:1`; the modeled `a[0] = f` control: exit 0, complete; service equals `--direct` bytes and JSON equals `Project::value_flow` |

The first two tests and the shared-key test also assert that every store
unknown carries the one store message, the object RHS included.

RED `vrun-4f498496-daca-478d-a554-d49833d0ddf8`: 6 of 7 failed. Each
expected partial answer was complete, or lacked the store unknown; the
control passed. GREEN `vrun-0bc7da8d-6494-4c81-b800-ae8978e887f5` on the
first implementation.

## Receipts

Reviewed candidate 1:

| Check | Run | Result |
| --- | --- | --- |
| test: `src/lib.rs`, unknown stores, arrays, heap, basics, selection, computed selection, value-flow CLI, CLI registry | `vrun-8e4748b4-5f1d-45c3-af87-aa348fc07fbd` | 9 targets passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` (a regression check, not dynamic proof of this case) | `vrun-f9ebe0c1-d209-4acf-b817-46fe1555a382` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-94b64f4d-f1c2-42f4-b433-4f16608610e5` | passed |
| lint (Clippy, all targets) | `vrun-915c8edc-8e73-4672-a906-2fbe1a3c6c31` | passed |

Advice changes (final bytes):

| Check | Run | Result |
| --- | --- | --- |
| test: the same 9 targets | `vrun-9decf3f2-122d-4915-ade4-51bee1f18160` | 9 targets passed, 0 skipped |
| harness-test `tools/value-flow-oracle.test.mjs` | `vrun-5dec22f2-6d18-42b3-855b-3de3da7a13cd` | 11 total, 11 executed, 11 passed, 0 skipped |
| format | `vrun-76b3ea87-0f85-4c93-a78e-49b050928b2c` | passed |
| lint (Clippy, all targets) | `vrun-f19646a7-8c4b-473f-b0b8-483d854b312d` | passed |

Rust checks ran sequentially. The `docs/cli-reference.md` line was edited to
match the registry text, and the registered `cli_registry` test confirms it
equals the generated reference.

Checked bytes (SHA-256, first 16 hex digits):

```text
5519e4f030ea4a2b src/project/semantic/value_flow/solve.rs
e4cd961798e8b18d src/project/semantic/value_flow/graph.rs
1ed0b356d0453637 src/project/semantic/value_flow/facts.rs
7d79915f328ade47 src/cli/registry.rs
4baf7ddbb2d12e36 docs/cli-reference.md
2a3fe159e86a7888 tests/value_flow_unknown_stores.rs
```

Against V3e: `solve.rs` +113/−30 (production +49/−30, its unit test
64), `graph.rs` +4/−2, `facts.rs` +21/−15
(braces only), and one help-text sentence in `registry.rs`. Scan of the
changed lines: no `Evaluator`, cache or generation state, no `.ok()`,
`unwrap_or*` or lossy conversion. The one `_ =>` is facts' existing
catch-all deferred-form arm, now braced. Guidance updated, not covered by a
check: `docs/value-flow.md`, `docs/flow-design.md`, `docs/flow-plan.md`, the
V3e limits (a link here; the failure record is kept),
`plugins/tsparse/skills/tsparse/SKILL.md`, `SHARED_AGENTS_BLOCK.md`,
`COMMANDS.md`. The Codex package copy is regenerated at commit, so it is
stale until then. The plugin version is unchanged.

## Review (round 1)

The engine's blocking reviewer passed candidate 1 with five optional items:

| Advice | Disposition |
| --- | --- |
| 1. Which message survives the duplicate object escape effect depends on order, unpinned | addressed: a `STORE` message assertion over every store unknown, the object RHS included; the `cross` effect is kept, as the handoff requires |
| 2. The repeated-arrivals test cannot see duplicate effect nodes | addressed: renamed and reworded to claim only the answer; a `solve.rs` unit test pins one effect per store and reason |
| 3. `unknown` changes type within `access` | addressed: the outer binding is `receiver_reason` |
| 4. Deferred-receiver callback and shared-key paths untested | addressed: function/string receiver callbacks, and a deferred receiver with a deferred unknown in both arrival orders |
| 5. `SHARED_AGENTS_BLOCK.md` still lists arrays as deferred | deferred: V3e wording outside this fix (no unrelated cleanup); a later docs pass should drop it |

## Limits

- Conservative, not precise: any store through an unknown or deferred
  receiver, even a function's own property (`g.x = 1`), makes every answer
  partial. No prototype lookup, prototype-write transfer or V5 escape
  localization was added.
- Reads through such receivers stay local unknowns. A store with a dynamic
  key, a `length` write and a `__proto__` write keep their existing effects.
- Not run: the full suite, the corpus, timing and footprint campaigns (none
  due). Nothing executed the counterexample dynamically.

## Owner acceptance

Candidate 2 was accepted at tree
`e41e60b9df405e17540beecb80f928373ed7fecc` on
2026-10-29T02:30:06.298Z. Candidate 1 passed blocking review; the subsequent
advice changes passed checks without re-review. The owner verified all six
published checked-file hashes and equality to the accepted tree. This note
postdates those checks. No commit, merge or release occurred. The stale
shared guidance about arrays is included in V3g's distribution update.
