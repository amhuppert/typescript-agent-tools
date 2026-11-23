//! Stores through receivers whose lookup is not modeled (plan V3f). Expected
//! answers come from ECMA-262 [[Set]] (OrdinarySet may call a setter found on
//! the prototype chain, or define the key on a shared object such as a
//! built-in prototype, which every later [[Get]] of that key may reach) and
//! design Part V's located unknowns (the effect envelope until V4b), before
//! any product run. A
//! store whose arriving receiver is external, unknown or deferred is a
//! located effect at the store, whatever the stored value is, so a read the
//! store may affect is partial. The V3e run review's counterexample is the
//! first row: at runtime `r === f`, because `a.__proto__[0] = f` writes
//! `Array.prototype[0]`. Each program is an isolated fixture with no other
//! deferred effect that could mask a missing one. The programs are
//! static-only; nothing here executes them.
//!
//! V4a2: a store into an external receiver no longer reaches reads of other
//! objects. A built-in prototype it may write is excluded by
//! `unmodified_builtins` (uncertainty design R13, P4), and the standard
//! `__proto__` getter yields the receiver's built-in prototype as an external
//! value at the read (row 35). V4b (row 13, R13): a store into a deferred
//! or unknown receiver escapes its value at the store and relates to no
//! other read, whatever the receiver's reason.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{delivered, named, request, selected, spelled, unknowns};
use serde_json::{Value, json};
use support::service::Service;
use typescript_parser::project::Project;
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowResult};

/// Each result as kind and `FILE:LINE TEXT`.
fn origins(fixture: &support::Fixture, result: &ValueFlowResult) -> Value {
    json!(
        result
            .results
            .iter()
            .map(|r| json!([r.site.kind, spelled(fixture, &r.site.location)]))
            .collect::<Vec<_>>()
    )
}
fn reasons(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|&(reason, site)| (reason.to_string(), site.to_string()))
        .collect()
}
/// The message of every store's unknown. An object stored there also escapes
/// at the same site and reason; the answer shows this message, never that
/// escape's, whichever receiver or value arrives first.
const STORE: &str = "property write to an unknown value or one without modeled own storage: the stored value escapes here";

/// Whether every unknown of `result` is a store's unknown.
fn store_messages(result: &ValueFlowResult) -> bool {
    result.coverage.unknowns.iter().all(|u| u.message == STORE)
}
fn complete_read(project: &Project, fixture: &support::Fixture, name: &str, kept: Value) {
    let result = selected(project, named(name), Direction::Sources);
    assert_eq!(origins(fixture, &result), kept, "{name}: {result:?}");
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}

/// What the stored value is: a function, primitives, a binding that holds no
/// origin, and an allocation (whose escape was already an effect).
const STORED: [(&str, &str); 5] = [
    ("function f() {}\n", "f"),
    ("", "1"),
    ("", "\"text\""),
    ("let e: any;\n", "e"),
    ("", "{tag: \"v\"}"),
];

#[test]
fn prototype_writes_leave_reads_of_other_objects_and_arrays_partial_at_the_store() {
    // (receiver setup, store target, unrelated reader): the store reaches a
    // built-in prototype through `__proto__`, `constructor.prototype` or an
    // alias of either, and `b`'s read may find the key there.
    let array = "const b: any = [];\nconst r = b[0];\n";
    let object = "const b: any = {};\nconst r = b.x;\n";
    let routes = [
        ("const a: any = [];\n", "a.__proto__[0]", array),
        ("const a: any = [];\n", "a.constructor.prototype[0]", array),
        (
            "const a: any = [];\nconst p: any = a.__proto__;\nconst q = p;\n",
            "q[0]",
            array,
        ),
        ("const a: any = {};\n", "a.__proto__.x", object),
        ("const a: any = {};\n", "a.constructor.prototype.x", object),
        (
            "const a: any = {};\nconst p: any = a.constructor;\nconst q = p.prototype;\n",
            "q.x",
            object,
        ),
    ];
    for (setup, target, reader) in routes {
        for (declaration, stored) in STORED {
            for operator in ["=", "??="] {
                let store = format!("{target} {operator} {stored}");
                let text = format!("{declaration}{setup}{store};\n{reader}");
                let fixture = support::module_project(&[("app.ts", &text)]);
                let project = fixture.load();
                let line = declaration.lines().count() + setup.lines().count() + 1;
                let site = format!("app.ts:{line} {store}");
                // Assumption: the built-in prototype the store may write is
                // unmodified for `b`'s read, in both directions.
                complete_read(&project, &fixture, "r", json!([]));
                let sinks = selected(&project, named("b"), Direction::Sinks);
                assert_eq!(sinks.outcome, Outcome::Complete, "{text}: {sinks:?}");
                // The stored value's sinks stay partial at the store.
                if stored == "f" {
                    let sinks = selected(&project, named("f"), Direction::Sinks);
                    assert_eq!(sinks.outcome, Outcome::Partial, "{text}: {sinks:?}");
                    assert!(
                        unknowns(&fixture, &sinks)
                            .contains(&("external_code".into(), site.clone())),
                        "{text}: {sinks:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn external_and_deferred_receivers_make_their_stores_effects_with_the_receiver_reason() {
    // (receiver setup, store target, reason): an uncalled export's external
    // parameter; strings and numbers, whose stores are deferred; and an
    // unknown read from a primitive's built-in lookup. Function fields and
    // own prototypes are now modeled and checked separately below.
    for (setup, target, reason) in [
        (
            "export function entry(input: any) {\n",
            "input.item",
            "external_code",
        ),
        (
            "const s = \"s\";\n",
            "(s as any).item",
            "unsupported_semantic_form",
        ),
        (
            "const n = 1;\n",
            "(n as any).item",
            "unsupported_semantic_form",
        ),
        (
            "const s = \"s\";\n",
            "(s as any).constructor.prototype.item",
            "external_code",
        ),
    ] {
        for (declaration, stored) in STORED {
            let store = format!("{target} = {stored}");
            let close = if setup.starts_with("export") {
                "}\n"
            } else {
                ""
            };
            let text = format!(
                "{declaration}{setup}{store};\n{close}const b: any = {{}};\nconst r = b.item;\n"
            );
            let fixture = support::module_project(&[("app.ts", &text)]);
            let project = fixture.load();
            let line = declaration.lines().count() + setup.lines().count() + 1;
            let site = format!("app.ts:{line} {store}");
            // Assumption: another object's read is not affected, and a
            // deferred receiver's store is local (V4b, R13).
            complete_read(&project, &fixture, "r", json!([]));
            // The stored value's sinks stay partial at the store.
            if stored == "f" {
                let sinks = selected(&project, named("f"), Direction::Sinks);
                assert!(
                    sinks.coverage.unknowns.iter().any(|u| u.reason == reason
                        && spelled(&fixture, &u.location) == site
                        && u.message == STORE),
                    "{text}: {sinks:?}"
                );
            }
        }
    }
}

#[test]
fn a_mixed_receiver_keeps_its_modeled_transfer_and_the_unknown_store_effect() {
    // `target` is `own` or Array.prototype: the store writes `own`'s
    // elements (a complete transfer) and may write the prototype.
    let text = concat!(
        "function f() {}\n",
        "const own: any = [];\n",
        "const a: any = [];\n",
        "const flag = true as boolean;\n",
        "const target: any = flag ? own : a.__proto__;\n",
        "target[0] = f;\n",
        "const kept = own[0];\n",
        "const other: any = [];\n",
        "const r = other[0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    // Assumption: the possible write to Array.prototype affects neither
    // read; the modeled transfer remains.
    complete_read(
        &project,
        &fixture,
        "kept",
        json!([["function", "app.ts:1 function f() {}"]]),
    );
    let kept = selected(&project, named("kept"), Direction::Sources);
    assert_eq!(
        kept.results[0]
            .path
            .iter()
            .map(|s| s.step.as_str())
            .filter(|s| s.starts_with("elements"))
            .collect::<Vec<_>>(),
        ["elements_store", "elements_load"],
        "{kept:?}"
    );
    complete_read(&project, &fixture, "r", json!([]));
}

#[test]
fn a_callback_stored_through_an_unknown_or_deferred_receiver_stays_uncertain() {
    // An unknown receiver's callback escapes into that receiver; a deferred
    // receiver's escapes into its store effect. Either may call it.
    for (setup, store, expected) in [
        (
            "const a: any = [];\n",
            "a.__proto__[0] = cb",
            // The callback escapes at the store only (V4b, R13), not into
            // the external value the `__proto__` getter yields.
            &[("external_code", "app.ts:3 a.__proto__[0] = cb")][..],
        ),
        (
            "const s = \"s\";\n",
            "(s as any).item = cb",
            &[("unsupported_semantic_form", "app.ts:3 (s as any).item = cb")][..],
        ),
    ] {
        let text = format!(
            "function cb(input: unknown) {{ const received = input; return received; }}\n{setup}{store};\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let received = selected(&project, named("received"), Direction::Sources);
        assert_eq!(received.outcome, Outcome::Partial, "{store}: {received:?}");
        assert_eq!(
            unknowns(&fixture, &received),
            reasons(expected),
            "{store}: {received:?}"
        );
    }
}

#[test]
fn primitive_and_regexp_builtin_receivers_keep_distinct_store_reasons() {
    // The string receiver retains an unsupported store; RegExp.constructor
    // is now an external terminus read. Both reasons survive either order.
    for receiver in [
        "flag ? g : (h as any).constructor",
        "flag ? (h as any).constructor : g",
    ] {
        let text = format!(
            "function cb(input: unknown) {{ const received = input; return received; }}\nconst g = \"g\";\nconst h = /h/;\nconst flag = true as boolean;\nconst p: any = {receiver};\np.item = cb;\nconst o: any = {{}};\nconst r = o.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let store = ("unsupported_semantic_form", "app.ts:6 p.item = cb");
        let external_store = ("external_code", "app.ts:6 p.item = cb");
        // V4b (R13): the stores relate to no other read, and the callback
        // escapes at the store only, not into the receivers.
        complete_read(&project, &fixture, "r", json!([]));
        let both = reasons(&[external_store, store]);
        let received = selected(&project, named("received"), Direction::Sources);
        assert_eq!(
            unknowns(&fixture, &received),
            both,
            "{receiver}: {received:?}"
        );
        let sinks = selected(&project, named("cb"), Direction::Sinks);
        for unknown in &both {
            assert!(
                unknowns(&fixture, &sinks).contains(unknown),
                "{receiver}: {sinks:?}"
            );
        }
    }
}

#[test]
fn repeated_arrivals_and_reasons_answer_one_unknown_per_store_and_reason() {
    // Three built-in reads and a primitive receiver reach one store; a second store
    // and a self-referencing receiver arrive again. The solver reaches its
    // fixpoint and the stored values' sinks list one unknown per store and
    // receiver reason, while another object's read stays complete (V4b,
    // R13). The search dedups by site and reason, so this does not count
    // unknown nodes; solve.rs's unit test pins one unknown per store and
    // reason.
    let text = concat!(
        "function f() {}\n",
        "const g = /g/;\n",
        "const a: any = [];\n",
        "const c: any = {};\n",
        "const flag = true as boolean;\n",
        "const p: any = flag ? a.__proto__ : flag ? c.__proto__ : flag ? (g as any).constructor : 1;\n",
        "p.x = f;\n",
        "p.x = 1;\n",
        "p.self = p;\n",
        "p.self.y = p;\n",
        "const o: any = {};\n",
        "const r = o.x;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete_read(&project, &fixture, "r", json!([]));
    let site = "app.ts:7 p.x = f";
    let sinks = selected(&project, named("f"), Direction::Sinks);
    assert_eq!(
        unknowns(&fixture, &sinks),
        reasons(&[("external_code", site), ("unsupported_semantic_form", site)]),
        "{sinks:?}"
    );
    assert!(store_messages(&sinks), "{sinks:?}");
    // Number's absent self contributes no receiver; only external candidates
    // reach the nested store (the primitive store above cannot create self).
    // `p`'s external values are also the receiver of the external read
    // `p.self`, whose value they reach.
    let site = "app.ts:9 p.self = p";
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert_eq!(
        unknowns(&fixture, &sinks),
        reasons(&[
            ("external_code", site),
            ("unsupported_semantic_form", site),
            ("external_code", "app.ts:10 p.self"),
            ("external_code", "app.ts:10 p.self.y = p"),
        ]),
        "{sinks:?}"
    );
}

#[test]
fn modeled_stores_and_external_nested_reads_keep_distinct_boundaries() {
    for nested in [false, true] {
        // Own fields and elements, through aliases and logical stores, of
        // functions and primitives; a built-in member read and a read through
        // it, stored into a modeled field: none writes an unknown receiver.
        let text = concat!(
            "function f() {}\n",
            "const o: any = {};\n",
            "o.x = f;\n",
            "const alias = o;\n",
            "alias.y ??= 1;\n",
            "const arr: any = [];\n",
            "arr[0] = f;\n",
            "const list = arr;\n",
            "list[1] ||= \"text\";\n",
            "const m = arr.map;\n",
            "const z = arr.__proto__.x;\n",
            "o.method = arr.push;\n",
            "const x = o.x;\n",
            "const y = alias.y;\n",
            "const element = list[0];\n",
            "const unrelated = o.missing;\n",
        );
        let text = if nested {
            text.to_owned()
        } else {
            text.replace("const z = arr.__proto__.x;", "const z = arr.map;")
        };
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        // R8: the external read `arr.__proto__.x` reaches no other read.
        let check = |name: &str, kept: Value| complete_read(&project, &fixture, name, kept);
        let function = json!(["function", "app.ts:1 function f() {}"]);
        check("x", json!([function]));
        check("y", json!([["literal", "app.ts:5 1"]]));
        check(
            "element",
            json!([function, ["literal", "app.ts:9 \"text\""]]),
        );
        check("unrelated", json!([]));
        for (name, read) in [
            ("m", "app.ts:10 arr.map"),
            (
                "z",
                if nested {
                    "app.ts:11 arr.__proto__"
                } else {
                    "app.ts:11 arr.map"
                },
            ),
        ] {
            let mut expected = vec![("external_code", read)];
            if nested && name == "z" {
                expected.push(("external_code", "app.ts:11 arr.__proto__.x"));
            }
            let result = selected(&project, named(name), Direction::Sources);
            assert_eq!(result.outcome, Outcome::Partial);
            assert_eq!(
                unknowns(&fixture, &result),
                reasons(&expected),
                "{name}: {result:?}"
            );
        }
    }
}

fn document(output: &std::process::Output, code: i32) -> Value {
    serde_json::from_slice(&delivered(output, code).stdout).unwrap()
}

#[test]
fn the_counterexample_reaches_the_library_direct_cli_and_service_with_one_document() {
    // The run review's program writes Array.prototype, which
    // `unmodified_builtins` excludes for `b` (P4). A store through a string,
    // a deferred receiver, escapes its value at the store and leaves `b`'s
    // read complete (V4b, R13). The complete control writes a modeled array.
    let partial =
        "function f() {}\nconst a: any = \"s\";\na[0] = f;\nconst b: any = [];\nconst r = b[0];\n";
    let complete =
        "function f() {}\nconst a: any = [];\na[0] = f;\nconst b: any = [];\nconst r = b[0];\n";
    for (text, name, direction, code) in [
        (partial, "r", Direction::Sources, 0),
        (partial, "f", Direction::Sinks, 1),
        (complete, "r", Direction::Sources, 0),
    ] {
        let service = Service::modules(&[("app.ts", text)]);
        let flag = match direction {
            Direction::Sources => "--sources",
            Direction::Sinks => "--sinks",
        };
        let args = ["--value-flow", "--name", name, flag];
        let result = document(&service.both(&[&args[..], &["--json"]].concat()), code);
        let library = service
            .fixture
            .load()
            .value_flow(request(named(name), direction, false))
            .unwrap();
        let library = serde_json::to_value(library).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(result[member], library[member], "{member}");
        }
        assert_eq!(result["results"], json!([]), "{result}");
        let output = String::from_utf8(delivered(&service.both(&args), code).stdout).unwrap();
        if code == 1 {
            assert_eq!(result["outcome"], "partial");
            let unknown = &result["coverage"]["unknowns"][0];
            assert_eq!(unknown["reason"], "unsupported_semantic_form", "{result}");
            assert_eq!(
                unknown["location"]["start"],
                json!({"line": 3, "column": 1})
            );
            let line = format!(
                "unknown app.ts:3:1 unsupported_semantic_form: {}",
                unknown["message"].as_str().unwrap()
            );
            assert!(
                output.lines().any(|l| l == line),
                "missing {line:?}:\n{output}"
            );
            assert!(
                output
                    .lines()
                    .any(|l| l == "  via field_store \"0\" at app.ts:3:1"),
                "{output}"
            );
        } else {
            assert_eq!(result["outcome"], "complete");
            assert_eq!(result["coverage"]["unknowns"], json!([]));
        }
    }
}

#[test]
fn function_and_own_prototype_stores_are_isolated_and_do_not_enter_callbacks() {
    for target in ["g.item", "g.prototype.item"] {
        for (declaration, stored) in STORED {
            let text = format!(
                "{declaration}function g() {{}}\n{target} = {stored};\nconst other = {{}};\nconst read = other.item;\n"
            );
            let fixture = support::module_project(&[("app.ts", &text)]);
            complete_read(&fixture.load(), &fixture, "read", json!([]));
        }
        let text = format!(
            "function g() {{}}\nfunction cb(input: any) {{ const received = input; }}\n{target} = cb;\nconst read = {target};\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        complete_read(&project, &fixture, "received", json!([]));
        complete_read(
            &project,
            &fixture,
            "read",
            json!([[
                "function",
                "app.ts:2 function cb(input: any) { const received = input; }"
            ]]),
        );
    }
}
