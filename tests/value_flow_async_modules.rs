//! Capability F Part V, V4c: async functions, `await` and resolution (the
//! resolution row of docs/flow-design.md Part V; rows 2 and 3 of
//! docs/value-flow-uncertainty-design.md, section 5).
//!
//! A call of an async function or arrow yields the function's
//! `async_result`, whose resolution slot is the function's return slot.
//! `await e` is PromiseResolve: an `async_result` whose `constructor` lookup
//! can yield only the built-in gives its resolution slot without consulting
//! `then`. An async `return e` is thenable resolution: a full `then` read,
//! and a returned `async_result` gives its resolution slot only when its
//! `then` and `constructor` can yield only the built-ins. Any other candidate
//! or an unknown is a deferral at the `await` or `return`. Under
//! `source_semantics` the answers are the same at every target, so each
//! case runs at ES2015 and at ESNext and must answer the same. Every program
//! keeps an unrelated read whose answer stays `complete`.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::{Value, json};
use typescript_parser::value_flow::{Direction, Outcome};

/// The two targets every case runs at: ES2015 lowers async functions to
/// `__awaiter` generators, ESNext keeps them.
const TARGETS: [&str; 2] = ["ES2015", "ESNext"];
/// The unrelated read every case keeps beside its family.
const UNRELATED: &str = "const other = { p: 2 };\nconst unrelated = other.p;\n";

type Answer = (Outcome, Value, Vec<(String, String)>);

fn config(target: &str) -> String {
    format!(
        r#"{{"compilerOptions":{{"lib":["esnext"],"target":"{target}","module":"esnext","strict":true}}}}"#
    )
}
/// Outcome, origins and sorted unknowns of `--sources` or `--sinks` of the
/// binding `name` (with `returns`, of its return slot) in the one-file
/// project `text`, at both targets, which must agree.
fn query(text: &str, name: &str, direction: Direction, returns: bool) -> Answer {
    let answers: Vec<Answer> = TARGETS
        .iter()
        .map(|target| {
            let fixture =
                support::project(&[("tsconfig.json", &config(target)), ("main.ts", text)]);
            let project = fixture.load();
            let typescript_parser::value_flow::ValueFlowAnswer::Selected(result) = project
                .value_flow(request(named(name), direction, returns))
                .unwrap()
            else {
                panic!("{name} selects nothing at {target}")
            };
            assert!(
                result
                    .coverage
                    .assumptions
                    .iter()
                    .any(|assumption| assumption == "source_semantics"),
                "{target}: {name} lists source_semantics"
            );
            let mut reported = unknowns(&fixture, &result);
            reported.sort();
            (result.outcome, origins(&fixture, &result), reported)
        })
        .collect();
    assert_eq!(
        answers[0], answers[1],
        "{name} {direction:?}: ES2015 and ESNext differ"
    );
    answers.into_iter().next().expect("one target")
}
fn flow(text: &str, name: &str, direction: Direction) -> Answer {
    query(text, name, direction, false)
}
/// The same for the selection at `token` inside the first `context`.
fn flow_at(text: &str, context: &str, token: &str, direction: Direction) -> Answer {
    let answers: Vec<Answer> = TARGETS
        .iter()
        .map(|target| {
            let fixture =
                support::project(&[("tsconfig.json", &config(target)), ("main.ts", text)]);
            let project = fixture.load();
            let result = selected(
                &project,
                at(&fixture, "main.ts", text, context, token),
                direction,
            );
            let mut reported = unknowns(&fixture, &result);
            reported.sort();
            (result.outcome, origins(&fixture, &result), reported)
        })
        .collect();
    assert_eq!(
        answers[0], answers[1],
        "{context} {direction:?}: ES2015 and ESNext differ"
    );
    answers.into_iter().next().expect("one target")
}
fn external(location: &str) -> (String, String) {
    ("external_code".to_string(), location.to_string())
}
fn unsupported(location: &str) -> (String, String) {
    (
        "unsupported_semantic_form".to_string(),
        location.to_string(),
    )
}
/// `--sources` of `name`: `complete` with exactly `expected`.
fn complete_sources(text: &str, name: &str, expected: Value) {
    let (outcome, found, reported) = flow(text, name, Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    assert_eq!(found, expected, "{name}");
}
/// `--sinks` of `name`: `complete`.
fn complete_sinks(text: &str, name: &str) {
    let (outcome, _, reported) = flow(text, name, Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
}
/// `unrelated` and `other` stay `complete` in both directions.
fn unrelated_complete(text: &str) {
    let line = text
        .lines()
        .position(|line| line == "const other = { p: 2 };")
        .expect("unrelated read")
        + 1;
    complete_sources(
        text,
        "unrelated",
        json!([["literal", format!("main.ts:{line} 2")]]),
    );
    complete_sinks(text, "other");
}

#[test]
fn an_async_call_yields_its_async_result_which_resolves_to_its_returns() {
    // Row 3: the call's value is the function's `async_result`, located at
    // the function; `await` of it gives its resolution slot, which holds
    // what the body returns. The body and parameters are an ordinary
    // function's. Arrows with an expression body return that expression.
    let text = format!(
        "export {{}};\nconst payload = {{ a: 1 }};\nconst arrowArg = {{ b: 2 }};\nasync function f(x: {{ a: number }}) {{ const seen = x; return seen; }}\nconst arrow = async (y: unknown) => y;\nconst promise = f(payload);\nconst arrowPromise = arrow(arrowArg);\nasync function main() {{\n  const got = await f(payload);\n  const viaArrow = await arrow(arrowArg);\n}}\nmain();\n{UNRELATED}"
    );
    complete_sources(
        &text,
        "seen",
        json!([["object_literal", "main.ts:2 { a: 1 }"]]),
    );
    complete_sources(
        &text,
        "promise",
        json!([[
            "async_result",
            "main.ts:4 async function f(x: { a: number }) { const seen = x; return seen; }"
        ]]),
    );
    complete_sources(
        &text,
        "arrowPromise",
        json!([["async_result", "main.ts:5 async (y: unknown) => y"]]),
    );
    complete_sources(
        &text,
        "got",
        json!([["object_literal", "main.ts:2 { a: 1 }"]]),
    );
    complete_sources(
        &text,
        "viaArrow",
        json!([["object_literal", "main.ts:3 { b: 2 }"]]),
    );
    complete_sinks(&text, "payload");
    complete_sinks(&text, "arrowArg");
    // `--returns` of an async function is its resolution slot.
    let (outcome, found, reported) = query(&text, "f", Direction::Sources, true);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "main.ts:2 { a: 1 }"]]));
    unrelated_complete(&text);
}

#[test]
fn an_async_return_of_another_async_call_resolves_through_to_the_await() {
    // Thenable resolution of a standard `async_result` gives its resolution
    // slot, so `return g()` in an async function resolves to what `g`
    // returns. A non-async function returns the `async_result` itself, which
    // `await` resolves by PromiseResolve.
    let text = format!(
        "export {{}};\nconst inner = {{ i: 1 }};\nasync function g() {{ return inner; }}\nasync function f() {{ return g(); }}\nfunction h() {{ return g(); }}\nconst plainPromise = h();\nasync function main() {{\n  const viaAsync = await f();\n  const viaPlain = await h();\n}}\nmain();\n{UNRELATED}"
    );
    complete_sources(
        &text,
        "viaAsync",
        json!([["object_literal", "main.ts:2 { i: 1 }"]]),
    );
    complete_sources(
        &text,
        "viaPlain",
        json!([["object_literal", "main.ts:2 { i: 1 }"]]),
    );
    complete_sources(
        &text,
        "plainPromise",
        json!([[
            "async_result",
            "main.ts:3 async function g() { return inner; }"
        ]]),
    );
    complete_sinks(&text, "inner");
    unrelated_complete(&text);
}

#[test]
fn await_of_a_non_thenable_is_the_value_itself() {
    // Thenable resolution: a value whose `then` lookup can yield only
    // built-in termini (none has `then`) resolves to itself.
    let text = format!(
        "export {{}};\nconst plain = {{ k: 1 }};\nconst list = [plain];\nfunction fn() {{ return 0; }}\nasync function main() {{\n  const gotPlain = await plain;\n  const gotList = await list;\n  const gotFn = await fn;\n  const gotNumber = await 42;\n}}\nmain();\n{UNRELATED}"
    );
    complete_sources(
        &text,
        "gotPlain",
        json!([["object_literal", "main.ts:2 { k: 1 }"]]),
    );
    complete_sources(
        &text,
        "gotList",
        json!([["array_literal", "main.ts:3 [plain]"]]),
    );
    complete_sources(
        &text,
        "gotFn",
        json!([["function", "main.ts:4 function fn() { return 0; }"]]),
    );
    complete_sources(&text, "gotNumber", json!([["literal", "main.ts:9 42"]]));
    complete_sinks(&text, "plain");
    unrelated_complete(&text);
}

#[test]
fn await_of_an_in_universe_thenable_is_a_deferral_at_the_await() {
    // Thenable resolution finds the object's own `then`: the `await` is a
    // deferral, where the object escapes and whose unknown is its value. The
    // escaped `then` is entered by external code, so `resolve(value)` is an
    // external call. Resolution is per origin: beside the thenable, a plain
    // object in the same operand resolves to itself and does not escape.
    let text = format!(
        "export {{}};\nconst value = {{ v: 1 }};\nconst thenable = {{ then(resolve: (x: unknown) => void) {{ resolve(value); }} }};\nconst plain = {{ k: 1 }};\nasync function main(flag: boolean) {{\n  const got = await thenable;\n  const either = await (flag ? thenable : plain);\n}}\nmain(true);\n{UNRELATED}"
    );
    let deferral = unsupported("main.ts:6 await thenable");
    let mixed = unsupported("main.ts:7 await (flag ? thenable : plain)");
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]), "the thenable itself is no resolution");
    assert_eq!(reported, std::slice::from_ref(&deferral));
    let (outcome, found, reported) = flow(&text, "either", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([["object_literal", "main.ts:4 { k: 1 }"]]));
    assert_eq!(reported, std::slice::from_ref(&mixed));
    let (outcome, _, reported) = flow(&text, "thenable", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [deferral, mixed]);
    complete_sinks(&text, "plain");
    let (outcome, _, reported) = flow(&text, "value", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:3 resolve(value)")]);
    unrelated_complete(&text);
}

/// P19's program for one resolution site: an `async_result` with an own
/// `then` and the standard `constructor`, resolved by `use`.
fn own_then(use_site: &str) -> String {
    format!(
        "export {{}};\nconst original = {{ o: 1 }};\nconst replacement = {{ r: 1 }};\nasync function make() {{ return original; }}\nconst pending: any = make();\npending.then = (resolve: any) => resolve(replacement);\n{use_site}\n{UNRELATED}"
    )
}

#[test]
fn p19_await_bypasses_an_own_then_on_a_standard_async_result() {
    // PromiseResolve: the `constructor` lookup yields only the built-in, so
    // `await pending` takes the resolution slot and never reads `then` (P19, and
    // P42 at ES2015, where only the emitted `__awaiter` would call it).
    let text = own_then(
        "async function viaAwait() { const awaited = await pending; return awaited; }\nasync function main() { const fromAwait = await viaAwait(); }\nmain();",
    );
    complete_sources(
        &text,
        "awaited",
        json!([["object_literal", "main.ts:2 { o: 1 }"]]),
    );
    complete_sources(
        &text,
        "fromAwait",
        json!([["object_literal", "main.ts:2 { o: 1 }"]]),
    );
    // The own `then` never runs, so `replacement` goes nowhere.
    let (outcome, found, reported) = flow(&text, "replacement", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([]));
    complete_sinks(&text, "pending");
    complete_sinks(&text, "original");
    unrelated_complete(&text);
}

#[test]
fn p19_an_async_return_of_an_async_result_with_an_own_then_is_a_deferral() {
    // Thenable resolution reads the own `then`: a deferral at the `return`,
    // where `pending` escapes; the resolution slot of `viaReturn` holds only its
    // unknown.
    let text = own_then(
        "async function viaReturn() { return pending; }\nasync function main() { const fromReturn = await viaReturn(); }\nmain();",
    );
    let deferral = unsupported("main.ts:7 return pending;");
    let (outcome, found, reported) = flow(&text, "fromReturn", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]), "`original` is not the resolution");
    assert_eq!(reported, std::slice::from_ref(&deferral));
    let (outcome, _, reported) = flow(&text, "pending", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [deferral]);
    unrelated_complete(&text);
}

#[test]
fn p19_await_of_an_async_result_with_an_own_constructor_is_a_deferral() {
    // PromiseResolve falls back to thenable resolution when `constructor` may
    // be anything but the built-in: P19's external `Object`, and a project
    // class.
    for (constructor, reason) in [
        ("Object", "external_code"),
        ("Ctor", "unsupported_semantic_form"),
    ] {
        let text = format!(
            "export {{}};\nconst original = {{ o: 1 }};\nconst replacement = {{ r: 1 }};\nasync function make() {{ return original; }}\nclass Ctor {{}}\nconst q: any = make();\nq.constructor = {constructor};\nq.then = (resolve: any) => resolve(replacement);\nasync function main() {{ const fromQ = await q; }}\nmain();\n{UNRELATED}"
        );
        let (outcome, found, reported) = flow(&text, "fromQ", Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{constructor}");
        assert_eq!(found, json!([]), "{constructor}");
        let deferral = (reason.to_string(), "main.ts:9 await q".to_string());
        assert_eq!(reported, std::slice::from_ref(&deferral), "{constructor}");
        // The promise escapes at the deferral.
        let (outcome, _, reported) = flow(&text, "q", Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{constructor}");
        assert_eq!(reported, [deferral], "{constructor}");
        unrelated_complete(&text);
    }
}

#[test]
fn p31_an_async_return_of_a_promise_with_a_project_constructor_is_a_deferral() {
    // The built-in `then` would run SpeciesConstructor, whose
    // `Symbol.species` getter receives the project constructor: a deferral
    // at the `return`, where the constructor escapes with the promise.
    let text = format!(
        "export {{}};\nlet seen: unknown;\nasync function make() {{ return 1; }}\nconst p: any = make();\nconst ctor = {{ get [Symbol.species]() {{ seen = this; return Promise; }} }};\np.constructor = ctor;\nasync function relay() {{ return p; }}\nasync function main() {{ const relayed = await relay(); const observed = seen; }}\nmain();\n{UNRELATED}"
    );
    let deferral = unsupported("main.ts:7 return p;");
    let (outcome, found, reported) = flow(&text, "relayed", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, std::slice::from_ref(&deferral));
    let (outcome, _, reported) = flow(&text, "ctor", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, std::slice::from_ref(&deferral));
    // The getter runs on code this analysis does not run.
    let (outcome, _, reported) = flow(&text, "observed", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, std::slice::from_ref(&deferral));
    let (outcome, _, reported) = flow_at(&text, "const p: any", "p", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [deferral]);
    // The standard promise of a returned `make()` stays precise.
    let text = format!(
        "export {{}};\nasync function make() {{ return 1; }}\nasync function relay() {{ return make(); }}\nasync function main() {{ const relayed = await relay(); }}\nmain();\n{UNRELATED}"
    );
    complete_sources(&text, "relayed", json!([["literal", "main.ts:2 1"]]));
    unrelated_complete(&text);
}

#[test]
fn p39_an_escaped_object_may_gain_then_externally_under_return_and_await() {
    // External code that holds `o` may define `then` on it: its `then` field
    // and unknown-key field count, so both resolutions are deferrals with
    // the external reason. A local object beside it stays precise.
    let text = format!(
        "export {{}};\ndeclare function tamper(o: object): void;\nconst o: any = {{ k: 1 }};\ntamper(o);\nconst local = {{ l: 1 }};\nasync function get() {{ return o; }}\nasync function main() {{\n  const viaReturn = await get();\n  const viaAwait = await o;\n  const viaLocal = await local;\n}}\nmain();\n{UNRELATED}"
    );
    for (name, site) in [
        ("viaReturn", "main.ts:6 return o;"),
        ("viaAwait", "main.ts:9 await o"),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, json!([]), "{name}");
        assert_eq!(reported, [external(site)], "{name}");
    }
    // `o` escapes at `tamper(o)` and at both deferrals.
    let (outcome, _, reported) = flow(&text, "o", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            external("main.ts:4 tamper(o)"),
            external("main.ts:6 return o;"),
            external("main.ts:9 await o")
        ]
    );
    complete_sources(
        &text,
        "viaLocal",
        json!([["object_literal", "main.ts:5 { l: 1 }"]]),
    );
    complete_sinks(&text, "local");
    unrelated_complete(&text);
}

#[test]
fn a_then_or_constructor_defined_later_in_source_order_is_seen() {
    // The lookups are watched: a `then` stored after the `await`, and a
    // `constructor` stored after the `return`, are candidates of the
    // resolution.
    let text = format!(
        "export {{}};\nconst replacement = {{ r: 1 }};\nconst late: any = {{ k: 1 }};\nasync function early() {{ const got = await late; return got; }}\nlate.then = (resolve: any) => resolve(replacement);\nearly();\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, [unsupported("main.ts:4 await late")]);
    let (outcome, _, reported) = flow(&text, "late", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:4 await late")]);
    unrelated_complete(&text);
    let text = format!(
        "export {{}};\nasync function make() {{ return 1; }}\nconst p: any = make();\nasync function relay() {{ return p; }}\nclass Ctor {{}}\np.constructor = Ctor;\nasync function main() {{ const relayed = await relay(); }}\nmain();\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "relayed", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, [unsupported("main.ts:4 return p;")]);
    let (outcome, _, reported) = flow_at(&text, "const p: any", "p", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:4 return p;")]);
    unrelated_complete(&text);
}

#[test]
fn a_then_that_arrives_through_another_resolution_replays_the_lookup() {
    // `target` receives `late` only through the resolution of `source()`,
    // and then defines its `then`. The watched lookup of `await late` runs
    // again and adds the deferral. The contribution made before the
    // definition arrived stays: the answer is a sound superset.
    let text = format!(
        "export {{}};\nconst replacement = {{ r: 1 }};\nconst late: any = {{ k: 1 }};\nasync function source() {{ return late; }}\nasync function early() {{ const got = await late; return got; }}\nasync function definer() {{ const target = await source(); target.then = (resolve: any) => resolve(replacement); }}\nearly();\ndefiner();\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([["object_literal", "main.ts:3 { k: 1 }"]]));
    assert_eq!(reported, [unsupported("main.ts:5 await late")]);
    // `late` escapes at every deferral: `source`'s `return`, the `await`,
    // and `early`'s `return got`, since `got` holds `late` through the
    // contribution made before the definition arrived.
    let (outcome, _, reported) = flow(&text, "late", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            unsupported("main.ts:4 return late;"),
            unsupported("main.ts:5 await late"),
            unsupported("main.ts:5 return got;")
        ]
    );
    unrelated_complete(&text);
}

#[test]
fn an_unknown_key_store_counts_only_when_its_keys_may_spell_then() {
    // The `then` lookup counts an unknown-key store on an unescaped object
    // only if the store's possible keys (row 38) include "then": an
    // index-filled array resolves to itself, while a store under a computed
    // string key may have defined `then`, so its `await` is a deferral.
    let text = format!(
        "export {{}};\nconst row = {{ r: 1 }};\nconst rows: any[] = [];\nfor (let i = 0; i < 2; i++) rows[i] = row;\nconst dict: any = {{}};\nfunction put(name: string, value: unknown) {{ dict[\"k\" + name] = value; }}\nput(\"a\", () => 1);\nasync function main() {{\n  const gotRows = await rows;\n  const gotDict = await dict;\n}}\nmain();\n{UNRELATED}"
    );
    complete_sources(&text, "gotRows", json!([["array_literal", "main.ts:3 []"]]));
    complete_sinks(&text, "rows");
    let (outcome, found, reported) = flow(&text, "gotDict", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    // `dict` escapes at the deferral, and with it the arrow that its store
    // may also have made its prototype (the key may spell `__proto__`), so
    // the lookup visits an escaped candidate as well (R8a, external code).
    assert_eq!(
        reported,
        [
            external("main.ts:10 await dict"),
            unsupported("main.ts:10 await dict")
        ]
    );
    // `dict` escapes at the deferral under both reasons; its dynamic store
    // hands the key to external code once it has (row 36).
    let (outcome, _, reported) = flow(&text, "dict", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            external("main.ts:10 await dict"),
            external("main.ts:6 dict[\"k\" + name] = value"),
            unsupported("main.ts:10 await dict")
        ]
    );
    unrelated_complete(&text);
}

// Review round 1.

#[test]
fn a_then_getter_receives_the_resolved_value_and_returning_undefined_resolves_to_it() {
    // The full `then` read invokes the getter with the resolved value as
    // `this`, which search follows from the operand. The getter returns
    // implicit undefined, so `then` is not callable and the object resolves
    // to itself, under `await` and under an async `return`.
    let text = format!(
        "export {{}};\nfunction empty() {{}}\nlet seen: unknown;\nconst o = {{ get then() {{ seen = this; return empty(); }} }};\nasync function relay() {{ return o; }}\nasync function main() {{ const got = await o; const relayed = await relay(); const viaSeen = seen; }}\nmain();\n{UNRELATED}"
    );
    let object = json!([[
        "object_literal",
        "main.ts:4 { get then() { seen = this; return empty(); } }"
    ]]);
    complete_sources(&text, "viaSeen", object.clone());
    complete_sources(&text, "got", object.clone());
    complete_sources(&text, "relayed", object);
    let (outcome, found, reported) = flow(&text, "o", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d[1] == "main.ts:3 seen"),
        "the getter's `this` reaches `seen`: {found}"
    );
    unrelated_complete(&text);
}

#[test]
fn an_own_constructor_or_then_holding_undefined_makes_a_promise_nonstandard() {
    // `p.constructor = empty()` installs undefined: PromiseResolve's
    // comparison fails, so thenable resolution calls the own `then` (and an
    // undefined own `then` makes an async return resolve to `p` itself).
    // Presence, not arriving values, decides: both sites are deferrals.
    // Another function's untouched promise beside them stays precise.
    let text = format!(
        "export {{}};\nconst original = {{ o: 1 }};\nconst replacement = {{ r: 1 }};\nconst other2 = {{ s: 1 }};\nfunction empty() {{}}\nasync function make() {{ return original; }}\nasync function makeThen() {{ return original; }}\nasync function make2() {{ return other2; }}\nconst p: any = make();\np.constructor = empty();\np.then = (resolve: any) => resolve(replacement);\nconst t: any = makeThen();\nt.then = empty();\nasync function relay() {{ return t; }}\nasync function main() {{ const got = await p; const relayed = await relay(); const standard = await make2(); }}\nmain();\n{UNRELATED}"
    );
    for (name, site) in [
        ("got", "main.ts:15 await p"),
        ("relayed", "main.ts:14 return t;"),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, json!([]), "{name}");
        assert_eq!(reported, [unsupported(site)], "{name}");
    }
    let (outcome, _, reported) = flow_at(&text, "const p: any", "p", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:15 await p")]);
    complete_sources(
        &text,
        "standard",
        json!([["object_literal", "main.ts:4 { s: 1 }"]]),
    );
    complete_sinks(&text, "other2");
    unrelated_complete(&text);
}

#[test]
fn a_promise_whose_prototype_was_replaced_is_nonstandard() {
    // After a `__proto__` store, a promise's `constructor` is no longer
    // `%Promise%` (it is `Object`, or undefined under a `null` prototype), so
    // PromiseResolve takes thenable resolution: a deferral at the `await`
    // or `return`, also when the new chain has no `then`. Each deferral lets
    // `p` escape, so the `__proto__` store on it is an exit too and the
    // lookups then also see external code.
    for (prototype, label) in [
        ("{ then(r: any) { r(replacement); } }", "then"),
        ("null", "null"),
        ("{ k: 1 }", "plain"),
    ] {
        let text = format!(
            "export {{}};\nconst original = {{ o: 1 }};\nconst replacement = {{ r: 1 }};\nasync function make() {{ return original; }}\nconst p: any = make();\np.__proto__ = {prototype};\nasync function relay() {{ return p; }}\nasync function main() {{ const got = await p; const relayed = await relay(); }}\nmain();\n{UNRELATED}"
        );
        for (name, site) in [
            ("got", "main.ts:8 await p"),
            ("relayed", "main.ts:7 return p;"),
        ] {
            let (outcome, found, reported) = flow(&text, name, Direction::Sources);
            assert_eq!(outcome, Outcome::Partial, "{label} {name}");
            assert_eq!(found, json!([]), "{label} {name}");
            assert_eq!(
                reported,
                [external(site), unsupported(site)],
                "{label} {name}"
            );
        }
        let (outcome, _, reported) = flow_at(&text, "const p: any", "p", Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{label}");
        assert_eq!(
            reported,
            [
                external(&format!("main.ts:6 p.__proto__ = {prototype}")),
                external("main.ts:7 return p;"),
                external("main.ts:8 await p"),
                unsupported("main.ts:7 return p;"),
                unsupported("main.ts:8 await p")
            ],
            "{label}"
        );
        unrelated_complete(&text);
    }
}

#[test]
fn an_unknown_operand_escapes_into_its_resolution_deferral() {
    // A resolution of an unknown is a deferral at its site, which `--sinks`
    // of the operand reports: an external argument under `await` and under
    // an async `return`, and an external call's value.
    let text = format!(
        "export {{}};\nexport async function handler(req: any) {{ const body = await req; return body; }}\nexport async function relay(input: any) {{ return input; }}\ndeclare function taken(): unknown;\nasync function main() {{ const u = taken(); const v = await u; }}\nmain();\n{UNRELATED}"
    );
    for (context, token, site) in [
        ("handler(req", "req", "main.ts:2 await req"),
        ("relay(input", "input", "main.ts:3 return input;"),
    ] {
        let (outcome, _, reported) = flow_at(&text, context, token, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{token}");
        assert_eq!(reported, [external(site)], "{token}");
    }
    let (outcome, _, reported) = flow(&text, "u", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:5 await u")]);
    let (outcome, found, reported) = flow(&text, "v", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, [external("main.ts:5 await u")]);
    unrelated_complete(&text);
}

#[test]
fn a_spread_copy_of_a_thenable_may_hold_its_then() {
    // Object spread copies the thenable's own `then` into the copy (row 6,
    // V4e), so the copy holds `then`: resolving it is a deferral, also
    // through a function. A plain object beside it resolves to itself.
    let text = format!(
        "export {{}};\nconst value = {{ v: 1 }};\nconst thenable = {{ then(r: any) {{ r(value); }} }};\nconst copy: any = {{ ...thenable, tag: \"copy\" }};\nfunction wrap(x: any) {{ return x; }}\nconst wrapped = wrap({{ ...thenable }});\nconst plain = {{ k: 1 }};\nasync function relay() {{ return copy; }}\nasync function main() {{ const got = await copy; const got2 = await relay(); const got3 = await wrapped; const gotPlain = await plain; }}\nmain();\n{UNRELATED}"
    );
    for (name, site) in [
        ("got", "main.ts:9 await copy"),
        ("got2", "main.ts:8 return copy;"),
        ("got3", "main.ts:9 await wrapped"),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, json!([]), "{name}");
        assert_eq!(reported, [unsupported(site)], "{name}");
    }
    let (outcome, _, reported) = flow(&text, "copy", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            unsupported("main.ts:8 return copy;"),
            unsupported("main.ts:9 await copy")
        ]
    );
    complete_sources(
        &text,
        "gotPlain",
        json!([["object_literal", "main.ts:7 { k: 1 }"]]),
    );
    complete_sinks(&text, "plain");
    unrelated_complete(&text);
}

// Review round 2.

#[test]
fn a_primitive_proto_store_leaves_a_promise_standard() {
    // The standard `__proto__` setter ignores a primitive other than `null`,
    // so the constructor stays the built-in and PromiseResolve still
    // bypasses the own `then` (Part V property-write row).
    for prototype in ["0", "\"s\""] {
        let text = format!(
            "export {{}};\nconst original = {{ o: 1 }};\nconst replacement = {{ r: 1 }};\nasync function make() {{ return original; }}\nconst p: any = make();\np.then = (resolve: any) => resolve(replacement);\np.__proto__ = {prototype};\nasync function main() {{ const got = await p; }}\nmain();\n{UNRELATED}"
        );
        complete_sources(
            &text,
            "got",
            json!([["object_literal", "main.ts:2 { o: 1 }"]]),
        );
        let (outcome, _, reported) = flow_at(&text, "const p: any", "p", Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{prototype}: {reported:?}");
        complete_sinks(&text, "replacement");
        unrelated_complete(&text);
    }
}

#[test]
fn a_spread_copy_of_an_empty_object_leaves_an_array_iteration_standard() {
    // An array whose prototype is a spread copy of an object with no own
    // properties: the copy has no `Symbol.iterator` (V4e copies own
    // properties only), so the spread argument's protocol lookup reaches
    // only built-in termini and the standard protocol applies (row 8).
    let text = format!(
        "export {{}};\nconst plain = {{ k: 1 }};\nconst src: any = {{}};\nconst arr: any = [plain];\narr.__proto__ = {{ ...src }};\nfunction g(x: any) {{ const seen = x; }}\ng(...arr);\n{UNRELATED}"
    );
    complete_sinks(&text, "plain");
    complete_sinks(&text, "arr");
    complete_sources(
        &text,
        "seen",
        json!([["object_literal", "main.ts:2 { k: 1 }"]]),
    );
    unrelated_complete(&text);
}

// Review round 3 (advice).

#[test]
fn a_misplaced_private_member_may_hold_then_as_its_plain_read_does() {
    // Row 31: `{ #then: f }` defers the member at its name, and the object
    // may hold that unknown under any key, so a plain `o.then` read reports
    // it. The resolution lookups count it the same way: both resolutions
    // are deferrals. A plain object beside it resolves to itself.
    let text = format!(
        "export {{}};\nconst f = (r: any) => r(1);\nconst o = {{ #then: f, k: 1 }};\nconst read = o.then;\nconst plain = {{ q: 1 }};\nasync function relay() {{ return o; }}\nasync function main() {{ const got = await o; const got2 = await relay(); const gotPlain = await plain; }}\nmain();\n{UNRELATED}"
    );
    // `o` escapes at both deferrals, so its `then` field also receives what
    // external code holding it may store there.
    let (outcome, _, reported) = flow(&text, "read", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            unsupported("main.ts:3 #then"),
            unsupported("main.ts:6 return o;"),
            unsupported("main.ts:7 await o")
        ]
    );
    for (name, site) in [
        ("got", "main.ts:7 await o"),
        ("got2", "main.ts:6 return o;"),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, json!([]), "{name}");
        assert_eq!(reported, [unsupported(site)], "{name}");
    }
    let (outcome, _, reported) = flow(&text, "o", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert!(
        reported.contains(&unsupported("main.ts:7 await o")),
        "{reported:?}"
    );
    assert!(
        reported.contains(&unsupported("main.ts:6 return o;")),
        "{reported:?}"
    );
    complete_sources(
        &text,
        "gotPlain",
        json!([["object_literal", "main.ts:5 { q: 1 }"]]),
    );
    complete_sinks(&text, "plain");
    unrelated_complete(&text);
}

// V4d: modules, namespaces, enums and JSON (rows 11, 25 and 40 of the
// uncertainty design, section 5; the import/export, namespace and enum rows
// of docs/flow-design.md Part V). Every module case runs under ES-module
// output and under CommonJS output with and without `esModuleInterop`, and
// must give the same answer and state `source_semantics` (P46): the analysis
// models the source's semantics, not module-format conversion or interop
// helpers, and resolves imports as the binder does under `esModuleInterop`.

/// The module formats every V4d case runs under.
const FORMATS: [&str; 3] = [
    r#""module":"esnext","moduleResolution":"bundler""#,
    r#""module":"commonjs""#,
    r#""module":"commonjs","esModuleInterop":true"#,
];
fn module_config(format: &str) -> String {
    format!(
        r#"{{"compilerOptions":{{"lib":["esnext"],"target":"ES2022",{format},"strict":true,"resolveJsonModule":true}}}}"#
    )
}
/// What a module case selects: a binding by name, or the expression at
/// `token` inside the first `context` of `file`.
#[derive(Clone, Copy)]
enum Pick<'a> {
    Name(&'a str),
    At(&'a str, &'a str, &'a str),
}
/// Outcome, origins and sorted unknowns of `direction` for `pick` in a
/// project of `files` (its configuration added per format), which every
/// format must answer alike, each listing `source_semantics`.
fn modules(files: &[(&str, &str)], pick: Pick<'_>, direction: Direction) -> Answer {
    dump_program(files);
    let answers: Vec<Answer> = FORMATS
        .iter()
        .map(|format| {
            let config = module_config(format);
            let mut all = vec![("tsconfig.json", config.as_str())];
            all.extend_from_slice(files);
            let fixture = support::project(&all);
            let project = fixture.load();
            let query = match pick {
                Pick::Name(name) => named(name),
                Pick::At(file, context, token) => {
                    let text = files
                        .iter()
                        .find(|(name, _)| *name == file)
                        .map(|(_, text)| *text)
                        .expect("file");
                    at(&fixture, file, text, context, token)
                }
            };
            let typescript_parser::value_flow::ValueFlowAnswer::Selected(result) = project
                .value_flow(request(query, direction, false))
                .unwrap()
            else {
                panic!("nothing selected under {format}")
            };
            assert!(
                result
                    .coverage
                    .assumptions
                    .iter()
                    .any(|assumption| assumption == "source_semantics"),
                "{format} lists source_semantics"
            );
            let mut reported = unknowns(&fixture, &result);
            reported.sort();
            (result.outcome, origins(&fixture, &result), reported)
        })
        .collect();
    for (format, answer) in FORMATS.iter().zip(&answers).skip(1) {
        assert_eq!(
            &answers[0], answer,
            "{direction:?}: {} and {format} differ",
            FORMATS[0]
        );
    }
    answers.into_iter().next().expect("one format")
}
/// `--sources` of `name` in `files`: `complete` with exactly `expected`.
fn modules_complete(files: &[(&str, &str)], name: &str, expected: Value) {
    let (outcome, found, reported) = modules(files, Pick::Name(name), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    assert_eq!(found, expected, "{name}");
}
/// `--sinks` of `pick` in `files`: `complete`, reaching `destination`
/// (`FILE:LINE TEXT`) when one is given.
fn modules_sinks_complete(files: &[(&str, &str)], pick: Pick<'_>, destination: Option<&str>) {
    let (outcome, found, reported) = modules(files, pick, Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    if let Some(destination) = destination {
        assert!(
            found
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row[1] == destination),
            "{destination}: {found}"
        );
    }
}
/// `unrelated` and `other` of `main.ts` stay `complete` at every format.
fn modules_unrelated_complete(files: &[(&str, &str)]) {
    let text = files
        .iter()
        .find(|(name, _)| *name == "main.ts")
        .map(|(_, text)| *text)
        .expect("main.ts");
    let line = text
        .lines()
        .position(|line| line == "const other = { p: 2 };")
        .expect("unrelated read")
        + 1;
    modules_complete(
        files,
        "unrelated",
        json!([["literal", format!("main.ts:{line} 2")]]),
    );
    modules_sinks_complete(files, Pick::Name("other"), None);
}
/// A module whose function records what reaches its parameter.
const MODULE_A: &str = "export function f(x: unknown) { const got = x; return got; }\nexport const k = { kay: 1 };\nf({ direct: 1 });\n";
/// A module whose namespace exports `then` (P20).
const THENABLE_MODULE: &str = "export const payload = { tp: 1 };\nexport function then(resolve: (value: unknown) => void) { resolve({ thenValue: 1 }); }\n";
/// A JSON module and its `json_module` origin, as `origins` spells it.
const DATA_JSON: &str = "{\"items\":[{\"n\":1}],\"tag\":\"t\"}\n";
const JSON_ORIGIN: &str = "d.json:1 {\"items\":[{\"n\":1}],\"tag\":\"t\"}";

#[test]
fn a_namespace_import_and_its_re_exports_are_the_module_namespace_at_every_format() {
    // The import/export row: `import * as`, a re-exported `export * as` and
    // `import = require` denote the module namespace object, whose fields
    // are the module's exports; the same answer under every format (P46).
    let main = format!(
        "import * as m from \"./a\";\nimport {{ reNs }} from \"./re\";\nimport r = require(\"./a\");\nm.f({{ through: 1 }});\nreNs.f({{ again: 1 }});\nr.f({{ required: 1 }});\nconst kk = m.k;\nconst whole = m;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("a.ts", MODULE_A),
        ("re.ts", "export * as reNs from \"./a\";\n"),
    ];
    modules_complete(
        &files,
        "got",
        json!([
            ["object_literal", "a.ts:3 { direct: 1 }"],
            ["object_literal", "main.ts:4 { through: 1 }"],
            ["object_literal", "main.ts:5 { again: 1 }"],
            ["object_literal", "main.ts:6 { required: 1 }"]
        ]),
    );
    modules_complete(
        &files,
        "kk",
        json!([["object_literal", "a.ts:2 { kay: 1 }"]]),
    );
    modules_complete(&files, "whole", json!([["namespace", "a.ts:1 "]]));
    modules_sinks_complete(&files, Pick::At("a.ts", "k = ", "k"), Some("main.ts:7 kk"));
    modules_unrelated_complete(&files);
}

#[test]
fn export_default_expressions_and_functions_reach_their_importers_at_every_format() {
    // The import/export row: `export default e` exports the expression's
    // value and `export default function` its function; a default import,
    // a re-export as a name and the namespace's `default` field read them,
    // under every format (P46).
    let lib = "const payload = { def: 1 };\nexport default (payload as object);\n";
    let fun = "export default function made(x: unknown) { const seen = x; return seen; }\n";
    let main = format!(
        "import d from \"./lib\";\nimport made from \"./fun\";\nimport {{ again }} from \"./re\";\nimport * as ns from \"./lib\";\nconst dd = d;\nconst viaName = again;\nconst viaField = ns.default;\nmade({{ arg: 1 }});\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("lib.ts", lib),
        ("fun.ts", fun),
        ("re.ts", "export { default as again } from \"./lib\";\n"),
    ];
    let payload = json!([["object_literal", "lib.ts:1 { def: 1 }"]]);
    for name in ["dd", "viaName", "viaField"] {
        modules_complete(&files, name, payload.clone());
    }
    modules_complete(
        &files,
        "seen",
        json!([["object_literal", "main.ts:8 { arg: 1 }"]]),
    );
    modules_sinks_complete(
        &files,
        Pick::At("lib.ts", "payload =", "payload"),
        Some("main.ts:5 dd"),
    );
    modules_unrelated_complete(&files);
}

#[test]
fn a_literal_import_is_an_async_result_resolving_to_the_namespace_at_every_use() {
    // Row 11: `import("./a")` of a module in the universe is an
    // `async_result` at the call, whose resolution is thenable resolution of
    // the namespace. The promise may be held and passed around before it is
    // awaited: every use resolves to the namespace, so `m.f(…)` enters `f`.
    let main = format!(
        "const pending = import(\"./a\");\nfunction hold(p: unknown) {{ const held = p; return held; }}\nhold(pending);\nasync function run() {{\n  const m = await pending;\n  m.f({{ through: 1 }});\n  const kk = m.k;\n}}\nrun();\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str()), ("a.ts", MODULE_A)];
    let promise = json!([["async_result", "main.ts:1 import(\"./a\")"]]);
    modules_complete(&files, "pending", promise.clone());
    modules_complete(&files, "held", promise);
    modules_complete(&files, "m", json!([["namespace", "a.ts:1 "]]));
    modules_complete(
        &files,
        "kk",
        json!([["object_literal", "a.ts:2 { kay: 1 }"]]),
    );
    modules_complete(
        &files,
        "got",
        json!([
            ["object_literal", "a.ts:3 { direct: 1 }"],
            ["object_literal", "main.ts:6 { through: 1 }"]
        ]),
    );
    modules_sinks_complete(&files, Pick::At("a.ts", "k = ", "k"), Some("main.ts:7 kk"));
    modules_sinks_complete(&files, Pick::Name("pending"), Some("main.ts:2 held"));
    modules_unrelated_complete(&files);
}

#[test]
fn a_literal_import_of_a_module_exporting_then_is_a_deferral_at_the_import() {
    // P20: thenable resolution of a namespace exporting `then` calls it, so
    // the import is a deferral at the call, where the namespace and its
    // exports escape. A literal import of another module beside it stays
    // precise.
    let main = format!(
        "async function run() {{\n  const t = await import(\"./thenable\");\n  const s = await import(\"./a\");\n  const sk = s.k;\n}}\nrun();\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("thenable.ts", THENABLE_MODULE),
        ("a.ts", MODULE_A),
    ];
    let deferral = unsupported("main.ts:2 import(\"./thenable\")");
    let (outcome, found, reported) = modules(&files, Pick::Name("t"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, std::slice::from_ref(&deferral));
    let (outcome, _, reported) = modules(
        &files,
        Pick::At("thenable.ts", "payload", "payload"),
        Direction::Sinks,
    );
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [deferral]);
    modules_complete(
        &files,
        "sk",
        json!([["object_literal", "a.ts:2 { kay: 1 }"]]),
    );
    modules_unrelated_complete(&files);
}

#[test]
fn a_literal_import_outside_the_universe_or_of_no_program_file_is_external_code_at_the_call() {
    // Row 11: a specifier resolved outside the examined universe, or to no
    // program file (an ambient `declare module`; one that resolves to
    // nothing fails the load), loads external code: `external_code` at the
    // call, into which the options escape.
    let main = format!(
        "const options = {{ with: {{}} }};\nconst loaded = import(\"pkg\", options);\nconst inside = import(\"./a\");\nconst ambientLoaded = import(\"virtual\");\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("a.ts", MODULE_A),
        (
            "ambient.d.ts",
            "declare module \"virtual\" { export const v: number; }\n",
        ),
        (
            "node_modules/pkg/package.json",
            r#"{"name":"pkg","types":"index.d.ts"}"#,
        ),
        (
            "node_modules/pkg/index.d.ts",
            "export declare const e: number;\n",
        ),
    ];
    let call = external("main.ts:2 import(\"pkg\", options)");
    let (outcome, found, reported) = modules(&files, Pick::Name("loaded"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, std::slice::from_ref(&call));
    let (outcome, _, reported) = modules(&files, Pick::Name("options"), Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [call]);
    modules_complete(
        &files,
        "inside",
        json!([["async_result", "main.ts:3 import(\"./a\")"]]),
    );
    let (outcome, found, reported) =
        modules(&files, Pick::Name("ambientLoaded"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, [external("main.ts:4 import(\"virtual\")")]);
    modules_unrelated_complete(&files);
}

#[test]
fn a_json_module_is_one_json_module_origin_whose_reads_yield_it_and_its_stores() {
    // Row 25: one `json_module` origin per JSON file. Its default and
    // namespace imports, and `import = require`, are that value under
    // `resolveJsonModule` (row 40); a named import and every read yield the
    // origin and its unknown-key field, which receives every store into it.
    // A re-export of it is that value too, and a re-exported property a read
    // of it. A literal `import()` resolves to
    // it: a JSON value is never callable, so its `then` is no thenable's.
    let main = format!(
        "import data from \"./d.json\";\nimport * as whole from \"./d.json\";\nimport {{ tag }} from \"./d.json\";\nimport req = require(\"./d.json\");\nconst viaDefault = data;\nconst viaNamespace = whole;\nconst items = whole.items;\nconst named = tag;\nconst viaRequire = req;\nconst stored = {{ s: 1 }};\n(data as any).extra = stored;\nconst back = (req as any).anything;\nasync function run() {{ const loaded = await import(\"./d.json\"); const loadedDefault = loaded.default; }}\nrun();\nimport {{ cfg, tag as reTag }} from \"./re\";\nimport * as barrel from \"./re\";\nconst viaReExport = cfg;\nconst viaReProperty = reTag;\nconst viaBarrel = barrel.tag;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("d.json", DATA_JSON),
        (
            "re.ts",
            "export { default as cfg, tag } from \"./d.json\";\n",
        ),
    ];
    let value = json!([["json_module", JSON_ORIGIN]]);
    let read = json!([
        ["json_module", JSON_ORIGIN],
        ["object_literal", "main.ts:10 { s: 1 }"]
    ]);
    for name in [
        "viaDefault",
        "viaNamespace",
        "viaRequire",
        "loaded",
        "viaReExport",
    ] {
        modules_complete(&files, name, value.clone());
    }
    // A re-exported property is a read of it, by name or as the barrel's
    // namespace field: the value and every store into it.
    for name in [
        "items",
        "named",
        "back",
        "loadedDefault",
        "viaReProperty",
        "viaBarrel",
    ] {
        modules_complete(&files, name, read.clone());
    }
    modules_sinks_complete(&files, Pick::Name("stored"), Some("main.ts:12 back"));
    modules_unrelated_complete(&files);
}

#[test]
fn an_escaped_json_value_yields_external_code_at_its_escape_also_under_iteration() {
    // P39: `data.items.map(cb)` calls a built-in, external code that
    // receives the JSON value and may mutate it. Its `.map` read then reads
    // a value external code may have stored, a read of an external value,
    // which yields the JSON value itself too, so the value escapes there as
    // well. A spread argument iterates it: the yields are the value and its
    // unknown-key field, and the escaped value's possible own
    // `Symbol.iterator` makes the iteration a deferral where the value
    // escapes again (row 8's protocol lookup). Every read of the value
    // yields, through its unknown-key field, each site where it escaped.
    let main = format!(
        "import data from \"./d.json\";\ndata.items.map((item: unknown) => {{ const seen = item; return seen; }});\nconst later = data.tag;\nfunction spread(...xs: unknown[]) {{ const first = xs[0]; return first; }}\nspread(...data.items);\nimport * as barrel from \"./re\";\nconst viaBarrel = barrel.tag;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("d.json", DATA_JSON),
        ("re.ts", "export { tag } from \"./d.json\";\n"),
    ];
    let call = external(
        "main.ts:2 data.items.map((item: unknown) => { const seen = item; return seen; })",
    );
    let escapes = [
        external("main.ts:2 data.items.map"),
        call.clone(),
        external("main.ts:5 ...data.items"),
    ];
    let (outcome, found, reported) = modules(&files, Pick::Name("seen"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, [call]);
    // A re-exported property's read yields them too.
    for name in ["later", "first", "viaBarrel"] {
        let (outcome, found, reported) = modules(&files, Pick::Name(name), Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, json!([["json_module", JSON_ORIGIN]]), "{name}");
        assert_eq!(reported, escapes, "{name}");
    }
    modules_unrelated_complete(&files);
}

#[test]
fn a_json_values_prototype_follows_the_ordinary_proto_rows() {
    // Part V property-write and lookup rows on a JSON value: a `__proto__`
    // store runs the standard setter, so the stored object becomes its
    // prototype, whose fields its reads reach, and whose `then` a dynamic
    // import's thenable resolution finds: a deferral at the import. The
    // store also reaches the value's unknown-key field (an own
    // `"__proto__"` key would take it). A JSON value without a replaced
    // prototype beside it stays precise.
    let main = format!(
        "import empty from \"./e.json\";\nimport hooked from \"./t.json\";\nconst payload = {{ fresh: 1 }};\nconst proto = {{ answer: payload }};\n(empty as any).__proto__ = proto;\nconst out = (empty as any).answer;\n(hooked as any).__proto__ = {{ then(resolve: (v: unknown) => void) {{ resolve(1); }} }};\nasync function run() {{\n  const viaThen = await import(\"./t.json\");\n  const plain = await import(\"./e.json\");\n}}\nrun();\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("e.json", "{}\n"),
        ("t.json", "{}\n"),
    ];
    let empty = json!(["json_module", "e.json:1 {}"]);
    modules_complete(
        &files,
        "out",
        json!([
            empty.clone(),
            ["object_literal", "main.ts:3 { fresh: 1 }"],
            ["object_literal", "main.ts:4 { answer: payload }"]
        ]),
    );
    modules_sinks_complete(&files, Pick::Name("payload"), Some("main.ts:6 out"));
    let (outcome, found, reported) = modules(&files, Pick::Name("viaThen"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    // The deferral lets the value escape, so its unknown-key field may
    // hold what external code stores: the lookup adds that unknown (V4c).
    assert_eq!(
        reported,
        [
            external("main.ts:9 import(\"./t.json\")"),
            unsupported("main.ts:9 import(\"./t.json\")")
        ]
    );
    modules_complete(&files, "plain", json!([empty]));
    modules_unrelated_complete(&files);
}

#[test]
fn a_json_value_on_a_prototype_chain_keeps_the_ordinary_proto_rows() {
    // A JSON value that is only on a receiver's chain: the inherited
    // standard `__proto__` setter runs on that receiver, so the stored
    // object becomes its prototype. A named import of a JSON property, and a
    // barrel's re-export of it, are ordinary reads of the value's property,
    // so they reach a prototype's member after the own key is deleted.
    let main = format!(
        "import empty from \"./e.json\";\nimport data from \"./d.json\";\nimport * as barrel from \"./barrel\";\nimport {{ item }} from \"./d.json\";\nconst payload = {{ fresh: 1 }};\nconst child = {{ __proto__: empty }};\n(child as any).__proto__ = {{ answer: payload }};\nconst out = (child as any).answer;\nconst inherited = {{ inherited: 1 }};\ndelete (data as any).item;\n(data as any).__proto__ = {{ item: inherited }};\nconst viaBarrel = barrel.item;\nconst viaName = item;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("e.json", "{}\n"),
        ("d.json", "{\"item\": null}\n"),
        ("barrel.ts", "export { item } from \"./d.json\";\n"),
    ];
    let (outcome, found, reported) = modules(&files, Pick::Name("out"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(
        found
            .as_array()
            .unwrap()
            .contains(&json!(["object_literal", "main.ts:5 { fresh: 1 }"])),
        "{found}"
    );
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "const payload", "payload"),
        Some("main.ts:8 out"),
    );
    for name in ["viaBarrel", "viaName"] {
        let (outcome, found, reported) = modules(&files, Pick::Name(name), Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert!(
            found
                .as_array()
                .unwrap()
                .contains(&json!(["object_literal", "main.ts:9 { inherited: 1 }"])),
            "{name}: {found}"
        );
    }
    modules_unrelated_complete(&files);
}

#[test]
fn exported_import_aliases_of_a_namespace_hold_their_targets_value() {
    // `export import a = X.y` in a namespace emits `N.a = X.y`, whatever the
    // binder resolves `X.y` to: an enum member, a JSON module's value or an
    // unexamined package export. The field holds that value, which a store
    // from outside replaces, and an alias of an
    // external function makes calls through the field external calls. A
    // non-exported alias with no binding is read where it is declared: two
    // aliases of one name in two namespaces keep their own targets.
    let main = format!(
        "import * as rebar from \"./re\";\nimport * as pkg from \"pkg\";\nenum E {{ A = 5, B = 6 }}\nnamespace N {{\n  export import a = E.A;\n  export import cfg = rebar.cfg;\n  export function readA() {{ const ra = a; return ra; }}\n}}\nconst outA = N.a;\nconst outCfg = N.cfg;\nconst replacement = {{ replacement: 1 }};\n(N as {{ a: unknown }}).a = replacement;\nN.readA();\nnamespace Left {{ import x = E.A; export const value = x; }}\nnamespace Right {{ import x = E.B; export const value = x; }}\nconst left = Left.value;\nconst right = Right.value;\nnamespace P {{ export import keep = pkg.keep; export import give = pkg.give; }}\nconst secret = {{ secret: 1 }};\nP.keep(secret);\nconst back = P.give();\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("d.json", DATA_JSON),
        ("re.ts", "export { default as cfg } from \"./d.json\";\n"),
        (
            "node_modules/pkg/package.json",
            r#"{"name":"pkg","types":"index.d.ts"}"#,
        ),
        (
            "node_modules/pkg/index.d.ts",
            "export declare function keep(v: unknown): void;\nexport declare function give(): unknown;\n",
        ),
    ];
    modules_complete(
        &files,
        "outA",
        json!([
            ["literal", "main.ts:3 5"],
            ["object_literal", "main.ts:11 { replacement: 1 }"]
        ]),
    );
    modules_complete(&files, "outCfg", json!([["json_module", JSON_ORIGIN]]));
    // An exported alias of an enum member is no namespace export's meaning
    // (`getSymbol`, `ModuleMember`), so the body's `a` resolves to nothing:
    // TypeScript reports TS2304 and emits a read of an undeclared `a`, an
    // external value.
    let (outcome, found, reported) = modules(
        &files,
        Pick::At("main.ts", "const ra = a", "ra"),
        Direction::Sources,
    );
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, [external("main.ts:7 a")]);
    modules_complete(&files, "left", json!([["literal", "main.ts:3 5"]]));
    modules_complete(&files, "right", json!([["literal", "main.ts:3 6"]]));
    let (outcome, _, reported) = modules(
        &files,
        Pick::At("main.ts", "const secret", "secret"),
        Direction::Sinks,
    );
    assert_eq!(outcome, Outcome::Partial);
    assert!(
        reported.contains(&external("main.ts:20 P.keep(secret)")),
        "{reported:?}"
    );
    let (outcome, found, reported) = modules(&files, Pick::Name("back"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert!(
        reported.contains(&external("main.ts:21 P.give()")),
        "{reported:?}"
    );
    modules_unrelated_complete(&files);
}

#[test]
fn an_alias_is_read_as_the_binder_selects_it_across_merges_and_inside_enums() {
    // The binder's lexical lookup (`resolveNameHelper`) names the alias a
    // reference resolves through when it has no binding, also across a
    // merged namespace's declarations, and an alias read inside another
    // enum's initializer, which is no member of that enum. Each reads its own
    // target: `N.value` is `E.A`, `F.B` and `G.C`/`G.D` the aliased members,
    // `H.B` the object an enum member holds. An alias imported from another
    // module, inside an enum, keeps its external read.
    let main = format!(
        "import {{ imported }} from \"./e\";\nenum E {{ A = 1, B = 2 }}\nimport x = E.A;\nnamespace N {{ export import x = E.B; }}\nnamespace N {{ export const value = x; }}\nconst out1 = N.value;\nenum F {{ B = x }}\nconst out2 = F.B;\nenum Other {{ Num = 5 }}\nimport Y = Other.Num;\nenum G {{ C = Y, D = C }}\nconst c = G.C;\nconst d = G.D;\nconst o = {{ held: 1 }};\nenum Other2 {{ M = (o as any) }}\nimport X = Other2.M;\nenum H {{ B = (X as any) }}\nconst r = H.B;\nenum I {{ B = imported }}\nconst viaImported = I.B;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        (
            "e.ts",
            "enum Source { M = 7 }\nexport import imported = Source.M;\n",
        ),
    ];
    // `getSymbol` skips an alias whose target lacks the lookup's meaning:
    // an enum member is no namespace export's (`ModuleMember`), so the second
    // declaration of `N` reads the source file's `x`, `E.A`, as the pinned
    // emit's `N.value = x` does.
    modules_complete(&files, "out1", json!([["literal", "main.ts:2 1"]]));
    modules_complete(&files, "out2", json!([["literal", "main.ts:2 1"]]));
    modules_complete(&files, "c", json!([["literal", "main.ts:9 5"]]));
    modules_complete(&files, "d", json!([["literal", "main.ts:9 5"]]));
    let (outcome, found, reported) = modules(&files, Pick::Name("r"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(
        found
            .as_array()
            .unwrap()
            .contains(&json!(["object_literal", "main.ts:14 { held: 1 }"])),
        "{found}"
    );
    // `export import` is a module indicator (`isAnExternalModuleIndicatorNode`),
    // so `imported` is `Source.M` of module `e`, as Node observes (7).
    let (outcome, found, reported) = modules(&files, Pick::Name("viaImported"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(
        found
            .as_array()
            .unwrap()
            .contains(&json!(["literal", "e.ts:1 7"])),
        "{found}"
    );
    modules_unrelated_complete(&files);
}

#[test]
fn a_name_reads_what_the_binder_says_it_denotes_at_every_reference_site() {
    // Owner ruling 1: the binder decides what each value name denotes and
    // facts read only that. `getSymbol` selects an alias only when its
    // target's flags have the lookup's meaning: a namespace's exports are
    // looked up as `ModuleMember`, which an enum member or a property (a
    // JSON value) is not, so an `export import cfg = barrel.cfg` is invisible
    // in every declaration of `N`, which reads the outer `cfg`; a local
    // `import` is a value. A member of an enclosing enum read from a nested
    // enum is that enum's field (`GetReferencedExportContainer`), not the
    // nested enum's. An ES import of an exported enum-member alias reads its
    // enum's field. A namespace export read in another declaration is the
    // namespace's field; an enum member is no export of the namespace merged
    // with its enum. Every expectation is what the pinned emit observes under
    // Node at ES-module, CommonJS and CommonJS with esModuleInterop.
    let main = format!(
        "const outerA = {{ outerA: 1 }};\nenum Outer {{\n  A = (outerA as any),\n  K = 4,\n  B = (() => {{\n    enum Inner {{ C = A, D = K }}\n    const nestedObj = Inner.C;\n    const nestedNum = Inner.D;\n    return 0;\n  }})(),\n}}\nimport * as barrel from \"./barrel\";\nconst cfg = {{ outerCfg: 1 }};\nnamespace N {{\n  export import cfg = barrel.cfg;\n  const sameDecl = cfg;\n}}\nnamespace N {{\n  const secondDecl = cfg;\n}}\nimport {{ imported, importedObj }} from \"./e\";\nenum I {{ B = imported, C = (importedObj as any) }}\nconst viaImported = I.B;\nconst viaImportedObj = I.C;\nimport {{ hidden }} from \"./e2\";\nconst viaHidden = hidden;\nnamespace Q {{\n  export const v = {{ v: 1 }};\n  export function f() {{ return 0; }}\n}}\nnamespace Q {{\n  const qv = v;\n  const qf = f;\n}}\nconst y = {{ outerY: 1 }};\nenum M {{ y = 3 }}\nnamespace M {{\n  const merged = y;\n}}\nnamespace L {{\n  import cfgLocal = barrel.cfg;\n  const viaLocalAlias = cfgLocal;\n}}\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        (
            "barrel.ts",
            "import cfg from \"./d.json\";\nexport { cfg };\n",
        ),
        (
            "e.ts",
            "const o = { o: 1 };\nexport enum Source { M = 7, O = (o as any) }\nexport import imported = Source.M;\nexport import importedObj = Source.O;\n",
        ),
        (
            "e2.ts",
            "enum Hidden { H = 9 }\nexport import hidden = Hidden.H;\n",
        ),
        ("d.json", DATA_JSON),
    ];
    let has = |pick: Pick<'_>, origin: Value| {
        let (outcome, found, reported) = modules(&files, pick, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{origin}: {reported:?}");
        assert!(
            found.as_array().unwrap().contains(&origin),
            "{origin}: {found}"
        );
        found
    };
    has(
        Pick::At("main.ts", "const nestedObj", "nestedObj"),
        json!(["object_literal", "main.ts:1 { outerA: 1 }"]),
    );
    has(
        Pick::At("main.ts", "const nestedNum", "nestedNum"),
        json!(["literal", "main.ts:4 4"]),
    );
    let outer_cfg = json!([["object_literal", "main.ts:13 { outerCfg: 1 }"]]);
    modules_complete(&files, "sameDecl", outer_cfg.clone());
    modules_complete(&files, "secondDecl", outer_cfg);
    has(Pick::Name("viaImported"), json!(["literal", "e.ts:2 7"]));
    has(
        Pick::Name("viaImportedObj"),
        json!(["object_literal", "e.ts:1 { o: 1 }"]),
    );
    modules_complete(&files, "viaHidden", json!([["literal", "e2.ts:1 9"]]));
    modules_complete(
        &files,
        "qv",
        json!([["object_literal", "main.ts:28 { v: 1 }"]]),
    );
    modules_complete(
        &files,
        "qf",
        json!([["function", "main.ts:29 export function f() { return 0; }"]]),
    );
    modules_complete(
        &files,
        "merged",
        json!([["object_literal", "main.ts:35 { outerY: 1 }"]]),
    );
    modules_complete(
        &files,
        "viaLocalAlias",
        json!([["json_module", JSON_ORIGIN]]),
    );
    // Both directions: the outer `cfg` reaches the reads in `N`, and the
    // JSON value reaches the local alias's read only.
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "const cfg", "cfg"),
        Some("main.ts:19 secondDecl"),
    );
    // An object enum member value is also its reverse mapping's key, whose
    // conversion may run external code (`toString`): the answer is partial,
    // and reaches the nested enum's read.
    let (_, found, _) = modules(
        &files,
        Pick::At("main.ts", "const outerA", "outerA"),
        Direction::Sinks,
    );
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row[1] == "main.ts:7 nestedObj"),
        "{found}"
    );
    modules_unrelated_complete(&files);
}

#[test]
fn a_member_of_an_unexamined_declarations_object_is_an_external_read_at_the_name() {
    // `import { once } from "evt"` names a static member of the class that a
    // declaration file's `export =` exports: a field of that class's object
    // (`ValueDenotation::Field`), which no examined file declares, so the
    // read is an external read at the name, as a read of the class itself
    // is. The class's own import makes no difference.
    for header in ["", "import EE = require(\"evt\");\nconst viaClass = EE;\n"] {
        let main = format!(
            "{header}import {{ once }} from \"evt\";\nconst viaPackage = once;\n{UNRELATED}export {{}};\n"
        );
        let files = [
            ("main.ts", main.as_str()),
            (
                "node_modules/evt/package.json",
                "{\"name\":\"evt\",\"types\":\"index.d.ts\"}",
            ),
            (
                "node_modules/evt/index.d.ts",
                "declare class EventEmitter { static once(target: unknown, name: string): Promise<unknown[]>; }\ndeclare namespace EventEmitter { const defaultMaxListeners: number; }\nexport = EventEmitter;\n",
            ),
        ];
        let line = main
            .lines()
            .position(|line| line == "const viaPackage = once;")
            .unwrap()
            + 1;
        let (outcome, found, reported) =
            modules(&files, Pick::Name("viaPackage"), Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{header}{found}");
        assert_eq!(found, json!([]), "{header}");
        assert_eq!(
            reported,
            vec![external(&format!("main.ts:{line} once"))],
            "{header}"
        );
        // Review round ten: sinks at the read and at the import name reach
        // `viaPackage`, and the import name reports its unknown both ways.
        for pick in [
            Pick::At("main.ts", "viaPackage = once", "once"),
            Pick::At("main.ts", "import { once }", "once"),
        ] {
            let (outcome, found, _) = modules(&files, pick, Direction::Sinks);
            assert_eq!(outcome, Outcome::Partial, "{header}");
            assert!(
                found
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row[1] == format!("main.ts:{line} viaPackage")),
                "{header}{found}"
            );
            directions_agree(&files, pick);
        }
        modules_unrelated_complete(&files);
    }
}

/// With `V4D_DUMP_PROGRAMS` set, writes `files` and a CommonJS
/// `esModuleInterop` configuration to a directory under it named by the
/// files' hash, for the consistency sweep of owner ruling 3
/// (`.cc/scripts-v4d/sweep.mjs`). Nothing otherwise.
fn dump_program(files: &[(&str, &str)]) {
    use std::hash::{Hash, Hasher};
    let Some(root) = std::env::var_os("V4D_DUMP_PROGRAMS") else {
        return;
    };
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    files.hash(&mut hasher);
    let dir = std::path::Path::new(&root).join(format!("{:016x}", hasher.finish()));
    std::fs::create_dir_all(&dir).expect("dump directory");
    std::fs::write(dir.join("tsconfig.json"), module_config(FORMATS[2])).expect("dump");
    for (name, text) in files {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("dump directory");
        }
        std::fs::write(path, text).expect("dump");
    }
}

/// `pick`'s sources in `files`: `complete`, holding each of `origins`.
fn modules_holds(files: &[(&str, &str)], pick: Pick<'_>, origins: &[Value]) {
    let (outcome, found, reported) = modules(files, pick, Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    for origin in origins {
        assert!(
            found.as_array().unwrap().contains(origin),
            "{origin}: {found}"
        );
    }
}

#[test]
fn an_import_x_alias_reads_its_emitted_variable_not_its_final_target() {
    // `import b = N.a` is the emit's `var b = N.a`: a read of `N`'s field
    // `a`, which `export import a = E.A` filled and a store from outside
    // replaced, so `b` holds the store too (Node: the replacement). The
    // binder names the first `import =` alias on a reference's chain
    // (`Linker::value_alias`), never the chain's final target; ES imports
    // and exports are live bindings it follows. The same holds for a JSON
    // value and for an alias inside another namespace. A namespace import
    // or a literal `import()` of a module with `export import x = E.A`
    // reads that alias (101).
    let main = format!(
        "const o = {{ tag: \"enumObj\" }};\nenum E {{ A = (o as any), Num = 5 }}\nnamespace N {{\n  export import a = E.A;\n  export import n = E.Num;\n  export import cfg = barrel.cfg;\n}}\nimport * as barrel from \"./barrel\";\nconst replacement = {{ tag: \"replacement\" }};\n(N as {{ a: unknown }}).a = replacement;\n(N as {{ n: unknown }}).n = {{ tag: \"replacedNum\" }};\n(N as {{ cfg: unknown }}).cfg = {{ tag: \"replacedCfg\" }};\nimport b = N.a;\nimport m = N.n;\nimport c = N.cfg;\nconst viaChain = b;\nconst viaChainNum = m;\nconst viaChainJson = c;\nnamespace Inner {{ import inner = N.a; export const viaInner = inner; }}\nimport * as ns from \"./e\";\nconst viaNamespace = ns.x;\nasync function run() {{\n  const loaded = await import(\"./e\");\n  const viaDynamic = loaded.x;\n}}\nrun();\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        (
            "barrel.ts",
            "import cfg from \"./d.json\";\nexport { cfg };\n",
        ),
        ("d.json", DATA_JSON),
        (
            "e.ts",
            "const payload = 101;\nfunction value() { return payload; }\nenum E { A = value() }\nexport import x = E.A;\n",
        ),
    ];
    let replacement = json!(["object_literal", "main.ts:9 { tag: \"replacement\" }"]);
    modules_holds(
        &files,
        Pick::Name("viaChain"),
        &[
            json!(["object_literal", "main.ts:1 { tag: \"enumObj\" }"]),
            replacement.clone(),
        ],
    );
    modules_holds(
        &files,
        Pick::Name("viaChainNum"),
        &[
            json!(["literal", "main.ts:2 5"]),
            json!(["object_literal", "main.ts:11 { tag: \"replacedNum\" }"]),
        ],
    );
    modules_holds(
        &files,
        Pick::Name("viaChainJson"),
        &[
            json!(["json_module", JSON_ORIGIN]),
            json!(["object_literal", "main.ts:12 { tag: \"replacedCfg\" }"]),
        ],
    );
    modules_holds(&files, Pick::Name("viaInner"), &[replacement]);
    modules_complete(&files, "viaNamespace", json!([["literal", "e.ts:1 101"]]));
    modules_holds(
        &files,
        Pick::At("main.ts", "const viaDynamic", "viaDynamic"),
        &[json!(["literal", "e.ts:1 101"])],
    );
    // Both directions: the stored object reaches every read through the
    // aliases, and the enum member's value reaches both module reads.
    for destination in ["main.ts:16 viaChain", "main.ts:19 viaInner"] {
        modules_sinks_complete(
            &files,
            Pick::At("main.ts", "const replacement", "replacement"),
            Some(destination),
        );
    }
    for destination in ["main.ts:21 viaNamespace", "main.ts:24 viaDynamic"] {
        modules_sinks_complete(
            &files,
            Pick::At("e.ts", "const payload", "payload"),
            Some(destination),
        );
    }
    modules_unrelated_complete(&files);
}

#[test]
fn an_exported_qualified_name_is_the_emitted_read_its_importers_see() {
    // `export default N.a` and `export = N.a` are the emit's
    // `exports.default = N.a` and `module.exports = N.a`: a snapshot of `N`'s
    // field `a`, which a store replaced before it, so a default import and
    // `import = require` hold the replacement (Node: it).
    let module = "const o = { tag: \"enumObj\" };\nenum E { A = (o as any) }\nnamespace N { export import a = E.A; }\nconst repl = { tag: \"repl\" };\n(N as { a: unknown }).a = repl;\n";
    let default_module = format!("{module}export default N.a;\n");
    let equals_module = format!("{module}export = N.a;\n");
    let main = format!(
        "import d from \"./m\";\nimport r = require(\"./q\");\nconst viaDefault = d;\nconst viaRequire = r;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("m.ts", default_module.as_str()),
        ("q.ts", equals_module.as_str()),
    ];
    modules_holds(
        &files,
        Pick::Name("viaDefault"),
        &[json!(["object_literal", "m.ts:4 { tag: \"repl\" }"])],
    );
    modules_holds(
        &files,
        Pick::Name("viaRequire"),
        &[json!(["object_literal", "q.ts:4 { tag: \"repl\" }"])],
    );
    modules_sinks_complete(
        &files,
        Pick::At("m.ts", "const repl", "repl"),
        Some("main.ts:3 viaDefault"),
    );
    modules_unrelated_complete(&files);
}

#[test]
fn selecting_an_alias_or_enum_member_by_its_own_name_reads_its_denotation() {
    // A selected name with no binding answers as its reads do, in both
    // directions (`ValueDenotation`): an exported alias of an enum member
    // (`N.a`, `N.x`), an enum member's own name (`E.A`, `E.Num`), and a named
    // import of a JSON property, which reads the property (a store into it
    // included, row 25). Node observes the object, the literal and the store.
    let main = format!(
        "import data, {{ item }} from \"./d.json\";\nconst o = {{ tag: \"enumObj\" }};\nenum E {{ A = (o as any), Num = 5 }}\nnamespace N {{ export import a = E.A; export import x = E.Num; }}\nconst out = N.a;\nconst outNum = N.x;\nconst viaRead = E.A;\nconst payload = {{ held: 1 }};\n(data as {{ item: unknown }}).item = payload;\nconst outItem = item;\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str()), ("d.json", "{\"item\":0}\n")];
    let object = json!(["object_literal", "main.ts:2 { tag: \"enumObj\" }"]);
    let five = json!(["literal", "main.ts:3 5"]);
    modules_holds(&files, Pick::Name("N.a"), std::slice::from_ref(&object));
    modules_holds(&files, Pick::Name("E.A"), &[object]);
    modules_holds(&files, Pick::Name("E.Num"), std::slice::from_ref(&five));
    modules_holds(
        &files,
        Pick::At("main.ts", "import x = E.Num", "x"),
        &[five],
    );
    modules_holds(
        &files,
        Pick::At("main.ts", "{ item }", "item"),
        &[
            json!(["json_module", "d.json:1 {\"item\":0}"]),
            json!(["object_literal", "main.ts:8 { held: 1 }"]),
        ],
    );
    modules_sinks_complete(&files, Pick::Name("N.a"), Some("main.ts:5 out"));
    modules_sinks_complete(&files, Pick::Name("E.A"), Some("main.ts:7 viaRead"));
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "import x = E.Num", "x"),
        Some("main.ts:6 outNum"),
    );
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "{ item }", "item"),
        Some("main.ts:10 outItem"),
    );
    modules_unrelated_complete(&files);
}

#[test]
fn a_selected_declaration_name_answers_as_a_read_of_it() {
    // Owner ruling 3: selection makes the read every use makes and answers
    // from it, in both directions. A named JSON import with no store reaches
    // its reads (a read yields the JSON value itself, row 25), also through
    // a re-export; a quoted enum member is its enum's field
    // (`getExpressionForPropertyName` reads identifier and string names
    // alike); a namespace's own name is its object.
    let main = format!(
        "import {{ item }} from \"./d.json\";\nimport {{ renamed }} from \"./re\";\nconst holder = {{ kept: item }};\nconst viaHolder = holder.kept;\nconst viaRenamed = renamed;\nenum E {{ \"A\" = 1 }}\nconst viaQuoted = E.A;\nnamespace N {{ export const n = 1; }}\nconst viaNamespace = N;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        (
            "d.json",
            "{\"item\":{\"tag\":\"jitem\"},\"tag\":\"jroot\"}\n",
        ),
        ("re.ts", "export { item as renamed } from \"./d.json\";\n"),
    ];
    let json_value = json!([
        "json_module",
        "d.json:1 {\"item\":{\"tag\":\"jitem\"},\"tag\":\"jroot\"}"
    ]);
    modules_holds(
        &files,
        Pick::At("main.ts", "import { item }", "item"),
        std::slice::from_ref(&json_value),
    );
    for destination in ["main.ts:4 viaHolder", "main.ts:5 viaRenamed"] {
        modules_sinks_complete(
            &files,
            Pick::At("main.ts", "import { item }", "item"),
            Some(destination),
        );
    }
    modules_sinks_complete(
        &files,
        Pick::At("re.ts", "item as renamed", "renamed"),
        Some("main.ts:5 viaRenamed"),
    );
    modules_holds(
        &files,
        Pick::At("main.ts", "\"A\" = 1", "\"A\""),
        &[json!(["literal", "main.ts:6 1"])],
    );
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "\"A\" = 1", "\"A\""),
        Some("main.ts:7 viaQuoted"),
    );
    modules_holds(
        &files,
        Pick::At("main.ts", "namespace N", "N"),
        &[json!([
            "namespace",
            "main.ts:8 namespace N { export const n = 1; }"
        ])],
    );
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "namespace N", "N"),
        Some("main.ts:9 viaNamespace"),
    );
    modules_unrelated_complete(&files);
}

/// The root kind of `pick`'s answer in `files`, at the first format.
fn modules_root(files: &[(&str, &str)], pick: Pick<'_>, direction: Direction) -> String {
    let config = module_config(FORMATS[0]);
    let mut all = vec![("tsconfig.json", config.as_str())];
    all.extend_from_slice(files);
    let fixture = support::project(&all);
    let project = fixture.load();
    let query = match pick {
        Pick::Name(name) => named(name),
        Pick::At(file, context, token) => {
            let text = files
                .iter()
                .find(|(name, _)| *name == file)
                .map(|(_, text)| *text)
                .expect("file");
            at(&fixture, file, text, context, token)
        }
    };
    let typescript_parser::value_flow::ValueFlowAnswer::Selected(result) = project
        .value_flow(request(query, direction, false))
        .unwrap()
    else {
        panic!("nothing selected")
    };
    result.root.kind
}

#[test]
fn each_selection_row_roots_where_the_design_table_says() {
    // Owner ruling 5 and the root table of docs/flow-design.md Part V, one
    // case per row, each at both directions. A member declaration's name
    // (an enum member in identifier or string form, a namespace's exported
    // variable or `import =` alias) is its `field`; a binding's name is a
    // read of it, and a deferral that read draws is its unknown both ways;
    // a property-access name, an element access's `]`, a call's `)` and a
    // `new` select their expression's value, never what the name that
    // starts it denotes (review rounds nine and ten: `En.Num`, `X["A"]`,
    // `KA.m()`, `table.run()`, `data.name.toUpperCase()`).
    let main = format!(
        "enum Other {{ Num = 3, \"b-c\" = 4 }}\nnamespace N {{\n  export class K {{ static m() {{ return {{ tag: \"viaM\" }}; }} static s = {{ tag: \"staticS\" }}; }}\n  export const table = {{ run() {{ return {{ tag: \"viaRun\" }}; }}, cells: [{{ tag: \"cell\" }}] }};\n  export const fromCall = table.run();\n  export enum Inner {{ Q = 9 }}\n  export import Al = Other.Num;\n}}\nimport En = Other;\nimport KA = N.K;\nimport IE = N.Inner;\nconst r1 = En[\"b-c\"];\nconst r2 = KA.m();\nconst r3 = new KA();\nconst r4 = En.Num;\nconst r5 = KA.s;\nconst r6 = IE.Q;\nconst direct = Other.Num;\nconst viaAl = N.Al;\nconst viaTable = N.table;\nenum E {{ A = 1 }} import X = E; const out = X[\"A\"];\nimport {{ length }} from \"./s.json\";\nconst viaLibrary = length;\nimport data from \"./d.json\";\nconst up = data.name.toUpperCase();\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("s.json", "\"abc\"\n"),
        ("d.json", "{\"name\":\"abc\"}\n"),
    ];
    // (row, selection, root kind, an origin, a destination)
    let rows: [(&str, Pick<'_>, &str, Value, &str); 15] = [
        (
            "enum member name",
            Pick::At("main.ts", "Num = 3", "Num"),
            "field",
            json!(["literal", "main.ts:1 3"]),
            "main.ts:15 r4",
        ),
        (
            "enum member name, by --name",
            Pick::Name("Other.Num"),
            "field",
            json!(["literal", "main.ts:1 3"]),
            "main.ts:18 direct",
        ),
        (
            "quoted enum member name",
            Pick::At("main.ts", "\"b-c\" = 4", "\"b-c\""),
            "field",
            json!(["literal", "main.ts:1 4"]),
            "main.ts:12 r1",
        ),
        (
            "namespace export name",
            Pick::At("main.ts", "export const table", "table"),
            "field",
            json!([
                "object_literal",
                "main.ts:4 { run() { return { tag: \"viaRun\" }; }, cells: [{ tag: \"cell\" }] }"
            ]),
            "main.ts:20 viaTable",
        ),
        (
            "namespace export alias name",
            Pick::At("main.ts", "import Al", "Al"),
            "field",
            json!(["literal", "main.ts:1 3"]),
            "main.ts:19 viaAl",
        ),
        (
            "identifier in an expression",
            Pick::At("main.ts", "En.Num", "En"),
            "variable",
            json!(["namespace", "main.ts:1 enum Other { Num = 3, \"b-c\" = 4 }"]),
            "main.ts:9 En",
        ),
        (
            "property-access name through an alias",
            Pick::At("main.ts", "En.Num", "Num"),
            "expression",
            json!(["literal", "main.ts:1 3"]),
            "main.ts:15 r4",
        ),
        (
            "property-access name of a class static",
            Pick::At("main.ts", "KA.s", "s"),
            "expression",
            json!(["object_literal", "main.ts:3 { tag: \"staticS\" }"]),
            "main.ts:16 r5",
        ),
        (
            "property-access name of a nested enum",
            Pick::At("main.ts", "IE.Q", "Q"),
            "expression",
            json!(["literal", "main.ts:6 9"]),
            "main.ts:17 r6",
        ),
        (
            "element access `]` through an alias",
            Pick::At("main.ts", "En[\"b-c\"]", "]"),
            "expression",
            json!(["literal", "main.ts:1 4"]),
            "main.ts:12 r1",
        ),
        (
            "element access `]` through an alias in one line",
            Pick::At("main.ts", "X[\"A\"]", "]"),
            "expression",
            json!(["literal", "main.ts:21 1"]),
            "main.ts:21 out",
        ),
        (
            "call `)` through an alias",
            Pick::At("main.ts", "KA.m()", ")"),
            "expression",
            json!(["object_literal", "main.ts:3 { tag: \"viaM\" }"]),
            "main.ts:13 r2",
        ),
        (
            "call `)` of a namespace field",
            Pick::At("main.ts", "table.run()", ")"),
            "expression",
            json!(["object_literal", "main.ts:4 { tag: \"viaRun\" }"]),
            "main.ts:5 fromCall",
        ),
        (
            "`new` `)` through an alias",
            Pick::At("main.ts", "new KA()", ")"),
            "expression",
            json!(["instance", "main.ts:14 new KA()"]),
            "main.ts:14 r3",
        ),
        (
            "`new` keyword through an alias",
            Pick::At("main.ts", "new KA()", "new"),
            "expression",
            json!(["instance", "main.ts:14 new KA()"]),
            "main.ts:14 r3",
        ),
    ];
    for (row, pick, kind, origin, destination) in rows {
        for direction in [Direction::Sources, Direction::Sinks] {
            assert_eq!(modules_root(&files, pick, direction), kind, "{row}");
        }
        let (outcome, found, reported) = modules(&files, pick, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{row}: {reported:?}");
        assert!(
            found.as_array().unwrap().contains(&origin),
            "{row}: {origin}: {found}"
        );
        let (outcome, found, reported) = modules(&files, pick, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{row}: {reported:?}");
        assert!(
            found
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row[1] == destination),
            "{row}: {destination}: {found}"
        );
    }
    // A JSON property call's `)`: its value is the external call's, and it
    // reaches `up`; the `json_module` is not its answer.
    let pick = Pick::At("main.ts", "toUpperCase()", ")");
    assert_eq!(modules_root(&files, pick, Direction::Sources), "expression");
    let (outcome, found, reported) = modules(&files, pick, Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(reported[0].0, "external_code");
    modules_sinks_complete(&files, pick, Some("main.ts:25 up"));
    // A binding whose read is a listed deferral: that unknown both ways.
    for direction in [Direction::Sources, Direction::Sinks] {
        let pick = Pick::At("main.ts", "import { length }", "length");
        assert_eq!(modules_root(&files, pick, direction), "variable");
        let (outcome, _, reported) = modules(&files, pick, direction);
        assert_eq!(outcome, Outcome::Partial);
        assert_eq!(reported, vec![unsupported("main.ts:22 length")]);
    }
    modules_unrelated_complete(&files);
}

/// Owner ruling 6, point 1: no selection answers `complete` with nothing
/// where `--sources` at the same token reports an unknown.
fn directions_agree(files: &[(&str, &str)], pick: Pick<'_>) {
    let (_, _, sources) = modules(files, pick, Direction::Sources);
    let (outcome, found, sinks) = modules(files, pick, Direction::Sinks);
    if !sources.is_empty() {
        assert!(
            outcome == Outcome::Partial || !found.as_array().unwrap().is_empty(),
            "sources {sources:?}, sinks {outcome:?} {found} {sinks:?}"
        );
    }
}

#[test]
fn a_name_whose_owner_is_external_reports_its_unknown_in_both_directions() {
    // Review round ten, owner ruling 6 point 1. `once` is a static of the
    // class a declaration file's `export =` exports, read at the name as an
    // external field (row 5). A read of it keeps its pre-V4d row, the
    // expression, whose sinks reach `viaPackage` and `viaHolder`; the
    // import's own name reaches where its reads go and its unknown at the
    // name; an ambient enum's member, by `--at` and by `--name`, is
    // external at the name in both directions.
    let main = format!(
        "import {{ once }} from \"node:events\";\nconst viaPackage = once;\nconst holder = {{ kept: once }};\nconst viaHolder = holder.kept;\nconst viaAmbient = AmbientE.Y;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        (
            "types.d.ts",
            "declare module \"node:events\" {\n  class EventEmitter { static once(target: unknown, name: string): Promise<unknown[]>; }\n  export = EventEmitter;\n}\ndeclare enum AmbientE { Y = 2 }\n",
        ),
    ];
    let reaches = |pick: Pick<'_>, destinations: &[&str]| {
        let (_, found, _) = modules(&files, pick, Direction::Sinks);
        for destination in destinations {
            assert!(
                found
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row[1] == *destination),
                "{destination}: {found}"
            );
        }
    };
    reaches(
        Pick::At("main.ts", "viaPackage = once", "once"),
        &["main.ts:2 viaPackage"],
    );
    reaches(
        Pick::At("main.ts", "kept: once", "once"),
        &["main.ts:4 viaHolder"],
    );
    let import = Pick::At("main.ts", "import { once }", "once");
    reaches(import, &["main.ts:2 viaPackage", "main.ts:4 viaHolder"]);
    for direction in [Direction::Sources, Direction::Sinks] {
        let (outcome, _, reported) = modules(&files, import, direction);
        assert_eq!(outcome, Outcome::Partial, "{direction:?}");
        assert!(
            reported.contains(&external("main.ts:1 once")),
            "{direction:?}: {reported:?}"
        );
        for member in [
            Pick::At("types.d.ts", "Y = 2", "Y"),
            Pick::Name("AmbientE.Y"),
        ] {
            let (outcome, found, reported) = modules(&files, member, direction);
            assert_eq!(outcome, Outcome::Partial, "{direction:?}");
            assert_eq!(found, json!([]), "{direction:?}");
            assert_eq!(reported, vec![external("types.d.ts:5 Y")], "{direction:?}");
        }
    }
    for pick in [
        Pick::At("main.ts", "viaPackage = once", "once"),
        Pick::At("main.ts", "kept: once", "once"),
        import,
        Pick::At("types.d.ts", "Y = 2", "Y"),
        Pick::At("main.ts", "AmbientE.Y", "Y"),
    ] {
        directions_agree(&files, pick);
    }
    modules_unrelated_complete(&files);
}

#[test]
fn a_named_json_import_reaches_where_its_reads_go() {
    // Review round ten, owner ruling 6 point 2. Sinks of a binding with no
    // slot of its own start at the read nodes of its uses: the constructor
    // a rewritten prototype supplies to `picked` reaches `new picked()`,
    // as sinks at the read do.
    let main = format!(
        "import data = require(\"./d.json\");\nimport {{ item }} from \"./d.json\";\nfunction C() {{}}\ndelete (data as any).item;\n(data as any).__proto__ = {{ item: C }};\nconst picked = item;\nnew (picked as any)();\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str()), ("d.json", "{\"item\":null}\n")];
    for pick in [
        Pick::At("main.ts", "import { item }", "item"),
        Pick::At("main.ts", "picked = item", "item"),
    ] {
        let (outcome, found, reported) = modules(&files, pick, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{reported:?}");
        assert!(
            found
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row[0] == "constructed"
                    && row[1].as_str().unwrap().starts_with("main.ts:7 ")),
            "{found}"
        );
        directions_agree(&files, pick);
    }
    modules_unrelated_complete(&files);
    // A re-export is where its importers read it: the barrel's own import
    // name reaches the importer's `out` through the namespace's field.
    let main = format!(
        "import * as barrel from \"./barrel\";\nconst out = barrel.cfg;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        (
            "barrel.ts",
            "import cfg from \"./d.json\";\nexport { cfg };\n",
        ),
        ("d.json", "{\"t\":1}\n"),
    ];
    for pick in [
        Pick::At("barrel.ts", "import cfg", "cfg"),
        Pick::At("barrel.ts", "export { cfg }", "cfg"),
    ] {
        modules_sinks_complete(&files, pick, Some("main.ts:2 out"));
        directions_agree(&files, pick);
    }
}

#[test]
fn routes_to_one_snapshot_alias_through_two_star_exports_are_one_binding() {
    // Two re-exports of one `export import x = N.a`, joined by two `export
    // *`, are one export, not ambiguous: the importer reads that snapshot,
    // which a store into `N.a` replaced (Node: the replacement), for a JSON
    // value and for an enum member.
    let main = format!(
        "import {{ x, y }} from \"./joined\";\nconst out = x;\nconst outEnum = y;\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("main.ts", main.as_str()),
        ("data.json", "{\"t\":1}\n"),
        (
            "json.ts",
            "export { default as cfg } from \"./data.json\";\n",
        ),
        (
            "origin.ts",
            "import * as barrel from \"./json\";\nnamespace N { export import a = barrel.cfg; }\nconst replacement = { held: 1 };\n(N as { a: unknown }).a = replacement;\nexport import x = N.a;\nenum E { M = (({ m: 1 }) as any) }\nconst enumReplacement = { held: 2 };\n(E as { M: unknown }).M = enumReplacement;\nexport import y = E.M;\n",
        ),
        ("left.ts", "export { x, y } from \"./origin\";\n"),
        ("right.ts", "export { x, y } from \"./origin\";\n"),
        (
            "joined.ts",
            "export * from \"./left\";\nexport * from \"./right\";\n",
        ),
    ];
    modules_holds(
        &files,
        Pick::Name("out"),
        &[json!(["object_literal", "origin.ts:3 { held: 1 }"])],
    );
    modules_holds(
        &files,
        Pick::Name("outEnum"),
        &[json!(["object_literal", "origin.ts:7 { held: 2 }"])],
    );
    modules_sinks_complete(
        &files,
        Pick::At("origin.ts", "const replacement", "replacement"),
        Some("main.ts:2 out"),
    );
    modules_sinks_complete(
        &files,
        Pick::At("origin.ts", "const enumReplacement", "enumReplacement"),
        Some("main.ts:3 outEnum"),
    );
    modules_unrelated_complete(&files);
}

#[test]
fn a_tag_the_emit_qualifies_passes_its_namespace_as_the_receiver() {
    // `tag\`\`` inside `H` is the emit's `H.tag\`\``, so `this` is `H`, and
    // `H`'s sinks reach the result.
    let main = format!(
        "namespace H {{\n  export let tag = function (this: unknown, strings: TemplateStringsArray) {{ return this; }};\n  export const got = tag``;\n}}\nconst out = H.got;\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str())];
    let (outcome, found, reported) = modules(&files, Pick::Name("out"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found.as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found[0][0], "namespace", "{found}");
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "H.got", "H"),
        Some("main.ts:5 out"),
    );
    modules_unrelated_complete(&files);
}

#[test]
fn a_call_of_a_name_the_emit_qualifies_passes_its_namespace_as_the_receiver() {
    // `runtimesyntax.go` writes `handler()` inside `H` as `H.handler()`
    // (`GetReferencedExportContainer`), so the function's `this` is `H`'s
    // object.
    let main = format!(
        "namespace H {{\n  export let handler = function (this: unknown) {{ return this; }};\n  export function run() {{ const got = handler(); return got; }}\n}}\nH.run();\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str())];
    modules_complete(
        &files,
        "got",
        json!([[
            "namespace",
            "main.ts:1 namespace H {\n  export let handler = function (this: unknown) { return this; };\n  export function run() { const got = handler(); return got; }\n}"
        ]]),
    );
    modules_unrelated_complete(&files);
}

#[test]
fn an_import_of_a_value_the_binder_cannot_identify_is_a_located_deferral() {
    // Point 3 of owner ruling 1: where the binder resolves a name to a value
    // it does not identify, the read is a located deferral at the name, never
    // an answer from the nearest syntactic container: a named import of a
    // library member of a JSON module's string value (`String.prototype`'s
    // `length`). An `import x = E.B` alias instead reads what its emit
    // reads, `var x = E.B`, here a member `E` lacks: no origin (undefined).
    let main = format!(
        "import {{ length }} from \"./s.json\";\nconst viaLibrary = length;\nenum E {{ A = 1 }}\nnamespace W {{\n  import missing = E.B;\n  export const viaMissing = missing;\n}}\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str()), ("s.json", "\"abc\"\n")];
    let (outcome, found, reported) = modules(&files, Pick::Name("viaLibrary"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{found}");
    assert_eq!(reported, vec![unsupported("main.ts:2 length")], "{found}");
    modules_complete(&files, "viaMissing", json!([]));
    modules_unrelated_complete(&files);
}

#[test]
fn imports_of_an_export_equals_module_are_its_value_as_the_binder_resolves_them() {
    // Row 40: a namespace import, a default import and `import = require`
    // of an `export =` module are its exported value, as the binder resolves
    // them under `esModuleInterop`. A literal `import()` resolves to the
    // module's namespace, whose `default` is that value, and to the value
    // itself, as the binder types it with its synthetic default; interop's
    // fresh wrapper is outside `source_semantics` (P46).
    let eq = "const api = { foo(x: unknown) { const got = x; return got; } };\napi.foo({ direct: 1 });\nexport = api;\n";
    let main = format!(
        "import * as ns from \"./eq\";\nimport d from \"./eq\";\nimport r = require(\"./eq\");\nns.foo({{ viaNamespace: 1 }});\nd.foo({{ viaDefault: 1 }});\nr.foo({{ viaRequire: 1 }});\nasync function run() {{\n  const m = await import(\"./eq\");\n  m.foo({{ viaDynamic: 1 }});\n  const md = m.default;\n}}\nrun();\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str()), ("eq.ts", eq)];
    let api = "eq.ts:1 { foo(x: unknown) { const got = x; return got; } }";
    modules_complete(
        &files,
        "got",
        json!([
            ["object_literal", "eq.ts:2 { direct: 1 }"],
            ["object_literal", "main.ts:4 { viaNamespace: 1 }"],
            ["object_literal", "main.ts:5 { viaDefault: 1 }"],
            ["object_literal", "main.ts:6 { viaRequire: 1 }"],
            ["object_literal", "main.ts:9 { viaDynamic: 1 }"]
        ]),
    );
    modules_complete(
        &files,
        "m",
        json!([["namespace", "eq.ts:1 "], ["object_literal", api]]),
    );
    modules_complete(&files, "md", json!([["object_literal", api]]));
    modules_sinks_complete(
        &files,
        Pick::At("eq.ts", "api =", "api"),
        Some("main.ts:10 md"),
    );
    modules_unrelated_complete(&files);
}

#[test]
fn an_enum_is_one_object_with_its_members_and_numeric_reverse_mappings() {
    // `runtimesyntax.go` enum emit: one object per merged enum, the
    // binding's value; each member is a field holding its value (a numeric
    // auto value is `computed`), and a member whose value is not a string
    // also maps that value back to its name, `computed`. A reference to a
    // member inside the enum reads its field. A `const` enum's reads are the
    // members' values, as inlining gives them. `import x = E.B` reads the
    // member, as the emit's `var x = E.B` does.
    let main = format!(
        "const seed = {{ n: 3 }};\nenum E {{ A, B = 5, S = \"s\", D = seed.n }}\nenum E {{ F = 7 }}\nenum R {{ P = 2, Q = P }}\nconst whole = E;\nconst readA = E.A;\nconst readB = E.B;\nconst readS = E.S;\nconst readD = E.D;\nconst readF = E.F;\nconst readQ = R.Q;\nconst reverse = E[5];\nconst reverseD = E[3];\nconst enum CE {{ X = 1 }}\nconst readCE = CE.X;\nimport aliasB = E.B;\nconst viaAliasB = aliasB;\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str())];
    modules_complete(
        &files,
        "whole",
        json!([[
            "namespace",
            "main.ts:2 enum E { A, B = 5, S = \"s\", D = seed.n }"
        ]]),
    );
    modules_complete(&files, "readA", json!([["computed", "main.ts:2 A"]]));
    modules_complete(&files, "readB", json!([["literal", "main.ts:2 5"]]));
    modules_complete(&files, "readS", json!([["literal", "main.ts:2 \"s\""]]));
    modules_complete(&files, "readD", json!([["literal", "main.ts:1 3"]]));
    modules_complete(&files, "readF", json!([["literal", "main.ts:3 7"]]));
    modules_complete(&files, "readQ", json!([["literal", "main.ts:4 2"]]));
    modules_complete(&files, "reverse", json!([["computed", "main.ts:12 E[5]"]]));
    modules_complete(
        &files,
        "reverseD",
        json!([["computed", "main.ts:2 D"], ["computed", "main.ts:13 E[3]"]]),
    );
    modules_complete(&files, "readCE", json!([["literal", "main.ts:14 1"]]));
    modules_complete(&files, "viaAliasB", json!([["literal", "main.ts:2 5"]]));
    modules_sinks_complete(&files, Pick::Name("seed"), None);
    modules_unrelated_complete(&files);
}

#[test]
fn a_namespace_is_one_object_per_merged_declaration_whose_exports_are_its_fields() {
    // `runtimesyntax.go` namespace emit: `(function (N) { … })(N || (N =
    // {}))`. One object per merged namespace, or the function or class it
    // merges with; each export is a field, and an exported variable's
    // references inside are that field (the emit rewrites `x` to `N.x`), so
    // a store from outside reaches them. Nested and dotted namespaces are
    // fields of their parent, and `import x = N.y` is the member's binding.
    let main = format!(
        "const seed = {{ seed: 1 }};\nnamespace N {{\n  export const exported = {{ ex: 1 }};\n  const local = {{ lo: 1 }};\n  export const inner = local;\n  export function use(x: unknown) {{ const got = x; return got; }}\n  use(seed);\n  export let replaced: unknown = {{ first: 1 }};\n  export function readReplaced() {{ const seenInside = replaced; return seenInside; }}\n}}\nN.use({{ outside: 1 }});\nconst readN = N.exported;\nN.replaced = {{ second: 1 }};\nN.readReplaced();\nnamespace N {{ export const more = {{ m: 1 }}; }}\nconst readMore = N.more;\nconst whole = N;\nfunction f() {{ const ret = {{ r: 1 }}; return ret; }}\nnamespace f {{ export const fx = {{ fx: 1 }}; }}\nconst readFx = f.fx;\nclass C {{ }}\nnamespace C {{ export const cx = {{ cx: 1 }}; }}\nconst readCx = C.cx;\nnamespace A.B {{ export const ab = {{ abv: 1 }}; }}\nconst readAb = A.B.ab;\nnamespace Outer {{ export namespace Inner {{ export const deep = {{ d: 1 }}; }} }}\nconst readDeep = Outer.Inner.deep;\nimport alias = N.exported;\nconst viaAlias = alias;\nnamespace R {{ export function make() {{ const made = {{ old: 1 }}; return made; }} }}\nconst fresh = {{ fresh: 1 }};\n(R as any).make = () => fresh;\nimport makeAlias = R.make;\nconst outMade = makeAlias();\nnamespace Src {{ export const fixed = {{ fixed: 1 }}; }}\nnamespace Q {{\n  export import a = Src.fixed;\n  export function readA() {{ const ra = a; return ra; }}\n}}\nconst replacement = {{ replacement: 1 }};\n(Q as {{ a: unknown }}).a = replacement;\nQ.readA();\n{UNRELATED}export {{}};\n"
    );
    let files = [("main.ts", main.as_str())];
    modules_complete(
        &files,
        "readN",
        json!([["object_literal", "main.ts:3 { ex: 1 }"]]),
    );
    modules_complete(
        &files,
        "got",
        json!([
            ["object_literal", "main.ts:1 { seed: 1 }"],
            ["object_literal", "main.ts:11 { outside: 1 }"]
        ]),
    );
    modules_complete(
        &files,
        "seenInside",
        json!([
            ["object_literal", "main.ts:8 { first: 1 }"],
            ["object_literal", "main.ts:13 { second: 1 }"]
        ]),
    );
    modules_complete(
        &files,
        "readMore",
        json!([["object_literal", "main.ts:15 { m: 1 }"]]),
    );
    let namespace = main.lines().skip(1).take(9).collect::<Vec<_>>().join("\n");
    modules_complete(
        &files,
        "whole",
        json!([["namespace", format!("main.ts:2 {namespace}")]]),
    );
    modules_complete(
        &files,
        "readFx",
        json!([["object_literal", "main.ts:19 { fx: 1 }"]]),
    );
    modules_complete(
        &files,
        "readCx",
        json!([["object_literal", "main.ts:22 { cx: 1 }"]]),
    );
    modules_complete(
        &files,
        "readAb",
        json!([["object_literal", "main.ts:24 { abv: 1 }"]]),
    );
    modules_complete(
        &files,
        "readDeep",
        json!([["object_literal", "main.ts:26 { d: 1 }"]]),
    );
    modules_complete(
        &files,
        "viaAlias",
        json!([["object_literal", "main.ts:3 { ex: 1 }"]]),
    );
    // `import a = R.make` reads the field (`var a = R.make`), which a store
    // from outside replaces; an exported `import =` alias's references in
    // its namespace are its field (`N.a`). Both see the replacement.
    modules_complete(
        &files,
        "outMade",
        json!([
            ["object_literal", "main.ts:30 { old: 1 }"],
            ["object_literal", "main.ts:31 { fresh: 1 }"]
        ]),
    );
    let (outcome, found, reported) = modules(
        &files,
        Pick::At("main.ts", "const ra = a", "ra"),
        Direction::Sources,
    );
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        json!([
            ["object_literal", "main.ts:35 { fixed: 1 }"],
            ["object_literal", "main.ts:40 { replacement: 1 }"]
        ])
    );
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "const fresh", "fresh"),
        Some("main.ts:34 outMade"),
    );
    modules_sinks_complete(
        &files,
        Pick::At("main.ts", "const replacement", "replacement"),
        Some("main.ts:38 ra"),
    );
    modules_sinks_complete(&files, Pick::Name("local"), None);
    modules_sinks_complete(&files, Pick::Name("ret"), None);
    modules_unrelated_complete(&files);
}

#[test]
fn a_promise_that_escapes_after_its_await_was_decided_stays_a_deferral() {
    // `p` reaches external code (`console.log` in `observe`) only after
    // `await p` was decided, since the call depends on `mod`. The escape lets
    // external code give `p` a `constructor`; that key arrives after the
    // probe ran, and the await is a deferral of both reasons, as before
    // V4p-1 (`Solver::keys_arrived`).
    let fixture = support::module_project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"esnext","moduleResolution":"bundler"}}"#,
        ),
        (
            "logger.ts",
            "export function observe(x: unknown) { console.log(x); }\n",
        ),
        (
            "app.ts",
            "const p = import(\"./logger\");\nasync function run() { const mod = await p; mod.observe(p); }\nrun();\n",
        ),
    ]);
    let result = rows::selected(&fixture.load(), rows::named("mod"), Direction::Sources);
    let mut reasons: Vec<_> = result
        .coverage
        .unknowns
        .iter()
        .map(|u| {
            (
                u.reason.as_str(),
                u.location.start.line,
                u.location.start.column,
            )
        })
        .collect();
    reasons.sort();
    assert_eq!(
        reasons,
        [
            ("external_code", 2, 36),
            ("unsupported_semantic_form", 2, 36)
        ],
        "{result:?}"
    );
}

#[test]
fn an_escaped_promise_defers_under_the_escape_reason_first() {
    // The promises of `get` and `timed` escape through the exported
    // `createStorage`, and external code may then give them a
    // `constructor`. That key's deferral comes after the escape's own, as
    // the replay that a new key ran used to, so each `await` keeps the
    // reasons it had before V4p-1 (expected answers of `96335f3`).
    let text = "async function timed(fn: any) { const result = await fn(); return result; }\nexport function createStorage() {\n  async function get(id: any) { return timed(async () => ({ id })); }\n  async function update(id: any) { const existing = await get(id); return existing; }\n  return { get, update };\n}\n";
    let fixture = support::module_project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"esnext","moduleResolution":"bundler"}}"#,
        ),
        ("app.ts", text),
    ]);
    let project = fixture.load();
    let reasons = |name: &str, direction| {
        let result = rows::selected(&project, rows::named(name), direction);
        let mut reasons: Vec<_> = result
            .coverage
            .unknowns
            .iter()
            .map(|u| {
                (
                    u.reason.clone(),
                    u.location.start.line,
                    u.location.start.column,
                )
            })
            .collect();
        reasons.sort();
        reasons
    };
    let e = |line, column| ("external_code".to_string(), line, column);
    let u = |line, column| ("unsupported_semantic_form".to_string(), line, column);
    assert_eq!(
        reasons("existing", Direction::Sources),
        [e(1, 60), e(4, 53), u(4, 53)]
    );
    assert_eq!(
        reasons("existing", Direction::Sinks),
        [e(2, 1), e(4, 3), e(4, 68), u(4, 68)]
    );
    assert_eq!(reasons("result", Direction::Sources), [e(3, 58)]);
    assert_eq!(
        reasons("result", Direction::Sinks),
        [e(1, 60), e(2, 1), e(4, 3), e(4, 53), e(4, 68)]
    );
}
