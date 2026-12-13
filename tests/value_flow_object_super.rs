//! MakeSuperPropertyReference: object homes and invocation receivers.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::*;
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome};

#[test]
fn moved_method_stores_on_the_invocation_receiver() {
    let text = "const p = {tag: 'p'};\nconst home = {put(value: any) { super.item = value; }};\nconst receiver = {put: home.put};\nreceiver.put(p);\nconst got = receiver.item;\nconst absent = home.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &result),
        json!([["object_literal", "app.ts:1 {tag: 'p'}"]]),
        "{result:?}"
    );
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    for step in ["argument", "field_store", "field_load"] {
        assert!(
            result.results[0].path.iter().any(|s| s.step == step),
            "{result:?}"
        );
    }
    let sinks = selected(&project, named("receiver"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.kind == "this" && r.path.iter().any(|s| s.step == "receiver")),
        "{sinks:?}"
    );
    let absent = selected(&project, named("absent"), Direction::Sources);
    assert!(absent.results.is_empty(), "{absent:?}");
}

fn payload(project: &typescript_parser::project::Project, fixture: &support::Fixture, name: &str) {
    let result = selected(project, named(name), Direction::Sources);
    assert_eq!(
        origins(fixture, &result),
        json!([["object_literal", "app.ts:1 {tag: 'p'}"]]),
        "{name}: {result:?}"
    );
}

#[test]
fn accessors_and_lexical_arrows_enter_with_actual_this() {
    let text = "const p = {tag: 'p'};\nconst box = {input: p, get value() { (() => { super.got = this.input; })(); return this.got; }, set value(v: any) { (() => { super.stored = v; })(); }};\nconst got = box.value;\nbox.value = p;\nconst stored = box.stored;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["got", "stored"] {
        payload(&project, &fixture, name);
    }
    assert_eq!(
        selected(&project, named("got"), Direction::Sources).outcome,
        Outcome::Complete
    );
}

#[test]
fn own_fields_are_never_the_super_lookup_base() {
    for key in ["item", "['item']", "[1]", "['1']", "['ITEM']"] {
        let access = if key.starts_with('[') {
            format!("super{key}")
        } else {
            format!("super.{key}")
        };
        let text = format!(
            "const p = {{tag: 'p'}};\nconst home = {{item: p, 1: p, ITEM: p, read() {{return {access};}}}};\nconst receiver = {{item: p, 1: p, ITEM: p, read: home.read}};\nconst got = receiver.read();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("got"), Direction::Sources);
        assert!(result.results.is_empty(), "{key}: {result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{key}: {result:?}");
    }
}

#[test]
fn standard_builtin_keys_are_external_even_when_shadowed() {
    for key in [
        "constructor",
        "toString",
        "valueOf",
        "hasOwnProperty",
        "__proto__",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "toLocaleString",
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
    ] {
        let text = format!(
            "const p = {{tag: 'p'}};\nconst home = {{['{key}']: p, read() {{return super['{key}'];}}}};\nconst got = home.read();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("got"), Direction::Sources);
        assert!(result.results.is_empty(), "{key}: {result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{key}: {result:?}"
        );
    }
}

#[test]
fn named_computed_and_logical_stores_write_actual_receiver() {
    for store in [
        "super.item = v",
        "super['item'] = v",
        "super.item ||= v",
        "super.item &&= v",
        "super.item ??= v",
    ] {
        let text = format!(
            "const p = {{tag: 'p'}};\nconst home = {{put(v: any) {{ {store}; }}}};\nconst receiver = {{put: home.put}};\nreceiver.put(p);\nconst got = receiver.item;\nconst absent = home.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        payload(&project, &fixture, "got");
        let absent = selected(&project, named("absent"), Direction::Sources);
        assert!(absent.results.is_empty(), "{store}: {absent:?}");
        let sinks = selected(&project, named("p"), Direction::Sinks);
        assert!(
            sinks
                .results
                .iter()
                .any(|r| r.site.name.as_deref() == Some("got")
                    && r.path.iter().any(|s| s.step == "field_store")),
            "{store}: {sinks:?}"
        );
        assert!(
            !sinks.results.iter().any(|r| r
                .site
                .owner
                .as_ref()
                .is_some_and(|o| o.kind == "prototype")),
            "{sinks:?}"
        );
    }
}

#[test]
fn compound_and_update_write_back_computed_values_without_reading_receiver_fields() {
    for operation in [
        "super.item += v",
        "super.item -= v",
        "super.item++",
        "++super.item",
        "super.item--",
        "--super.item",
    ] {
        let text = format!(
            "const p = {{tag: 'p'}};\nconst home = {{item: p, put(v: any) {{ {operation}; }}}};\nconst receiver = {{item: p, put: home.put}};\nreceiver.put(1);\nconst got = receiver.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("got"), Direction::Sources);
        assert!(
            result.results.iter().any(
                |r| r.site.kind == "computed" && r.path.iter().any(|s| s.step == "field_store")
            ),
            "{operation}: {result:?}"
        );
        let sinks = selected(&project, named("p"), Direction::Sinks);
        assert!(
            !sinks.results.iter().any(|r| r.site.kind == "parameter"),
            "{operation}: {sinks:?}"
        );
    }
}

#[test]
fn nested_methods_acquire_their_home_but_ordinary_functions_do_not() {
    let text = "const p = {tag: 'p'};\nconst outer = {put(v: any) { const inner = {put(value: any) { (() => {super.item = value;})(); }}; inner.put(v); return inner; }};\nconst inner = outer.put(p);\nconst got = inner.item;\nconst absent = outer.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    payload(&project, &fixture, "got");
    assert!(
        selected(&project, named("absent"), Direction::Sources)
            .results
            .is_empty()
    );
    for body in [
        "function nested(v: any) {super.item = v;} nested(value);",
        "const nested = function(v: any) {super.item = v;}; nested(value);",
    ] {
        let text = format!(
            "const p = {{tag: 'p'}}; const box = {{put(value: any) {{ {body} }} }}; box.put(p); const got = box.item;"
        );
        // V4b-2 (row 31): `super` in an ordinary function is a deferral at
        // `super`, so the store through it escapes its value there (row 13)
        // and `box.item` stays empty and `complete`.
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("got"), Direction::Sources);
        assert!(result.results.is_empty(), "{result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        let result = selected(&project, named("p"), Direction::Sinks);
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{result:?}"
        );
    }
}

#[test]
fn invalid_super_forms_never_become_payload_transfers() {
    for member in [
        "put(v: any) {super(v);}",
        "put: function(v: any) {super.item = v;}",
        "put(v: any) {super.#item = v;}",
        "put(v: any) {delete super.item;}",
    ] {
        let text = format!(
            "const p = {{tag: 'p'}}; const box = {{{member}}}; const result = box.put(p); const got = box.item;"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("got"), Direction::Sources);
        assert!(result.results.is_empty(), "{member}: {result:?}");
        // V4b-2 (row 31): each invalid form is a deferral at its site, which
        // `box.item` does not read; the passed value escapes at the form
        // (`super(v)` is a call whose callee is that deferral, R2). V4b
        // (row 12): an invalid `delete` is a deferral whose value is its
        // unknown, which nothing reads.
        assert_eq!(result.outcome, Outcome::Complete, "{member}: {result:?}");
        let sinks = selected(&project, named("p"), Direction::Sinks);
        assert_eq!(
            sinks.outcome == Outcome::Partial,
            !member.contains("delete"),
            "{member}: {sinks:?}"
        );
    }
}

#[test]
fn malformed_super_remains_a_whole_project_failure() {
    for expression in ["super", "super?.item"] {
        let text = format!("const box = {{run() {{ return {expression}; }} }};");
        let fixture = support::module_project(&[("app.ts", &text)]);
        assert!(typescript_parser::project::Project::load(&fixture.path("tsconfig.json")).is_err());
    }
}

#[test]
fn computed_key_effects_enter_through_invoked_hooks_and_keep_evaluation_identity() {
    let text = "const p = {tag: 'p'};\nconst key = {item: p, toString() {this.seen = this.item; return 'item';}};\nconst home = {put(k: any, v: any) {super[k] = v;}};\nhome.put(key, p);\nconst converted = key.seen;\nconst got = home.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["converted", "got"] {
        payload(&project, &fixture, name);
    }
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("converted")
                && r.path.iter().any(|s| s.step == "field_store")),
        "{sinks:?}"
    );
}

#[test]
fn symbol_keys_are_distinct_from_text_and_absent_from_object_prototype() {
    let text = "const p = {tag: 'p'};\nconst home = {[Symbol.iterator]: p, put(v: any) {super[Symbol.iterator] = v;}, read() {return super[Symbol.iterator];}};\nconst receiver = {put: home.put, read: home.read};\nreceiver.put(p);\nconst got = receiver[Symbol.iterator];\nconst absent = receiver.read();\nconst textKey = receiver['Symbol.iterator'];\n";
    let fixture = support::module_project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#,
        ),
        ("app.ts", text),
    ]);
    let project = fixture.load();
    payload(&project, &fixture, "got");
    for name in ["absent", "textKey"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert!(result.results.is_empty(), "{result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    }
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.key_kind.as_deref() == Some("symbol")
                && r.site
                    .owner
                    .as_ref()
                    .is_some_and(|o| o.location.start.line == 3)),
        "{sinks:?}"
    );
}

#[test]
fn dynamic_keys_keep_unknown_storage_and_external_possibilities() {
    let text = "const p = {tag: 'p'};\ndeclare const key: string;\nconst home = {put(k: any, v: any) {super[k] = v;}, read(k: any) {return super[k];}};\nconst receiver = {put: home.put, read: home.read};\nreceiver.put(key, p);\nconst got = receiver.item;\nconst base = receiver.read(key);\nconst absent = home.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    payload(&project, &fixture, "got");
    for name in ["base", "absent"] {
        let result = selected(&project, named(name), Direction::Sources);
        // V4b (row 14, P32): `key` may be `"__proto__"`, so `super[k] = v`
        // may run the standard setter on `receiver`, whose prototype
        // `super[k]` may then read back.
        // `absent` reads `home`, whose own lookup has no `item` (V4b: the
        // store's setter branch changes only `receiver`).
        if name == "base" {
            assert!(
                result
                    .results
                    .iter()
                    .all(|r| r.site.kind == "object_literal"),
                "{result:?}"
            );
            assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        } else {
            assert!(result.results.is_empty(), "{result:?}");
            assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        }
    }
}

#[test]
fn late_receivers_and_own_accessors_use_ordinary_set_rules() {
    let text = "const p = {tag: 'p'};\nconst home = {put(v: any) {super.item = v;}};\nconst identity = (x: any) => x;\nconst receiver = identity({put: home.put});\nreceiver.put(p);\nconst got = receiver.item;\nconst blocked = {put: home.put, get item() {return 1;}, set item(v: any) {this.wrong = v;}};\nblocked.put(p);\nconst absent = blocked.wrong;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    payload(&project, &fixture, "got");
    let absent = selected(&project, named("absent"), Direction::Sources);
    assert!(absent.results.is_empty(), "{absent:?}");
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        !sinks.results.iter().any(|r| r
            .site
            .owner
            .as_ref()
            .is_some_and(|o| o.location.start.line == 7)
            && r.site.key.as_deref() == Some("item")),
        "{sinks:?}"
    );
}

#[test]
fn external_builtin_calls_and_proto_setters_escape_actual_receivers_and_values() {
    for operation in [
        "super.toString(v)",
        "super['valueOf'](v)",
        "super.__proto__ = v",
        "super['__proto__'] = v",
    ] {
        let text = format!(
            "const p = {{tag: 'p'}};\nconst home = {{put(v: any) {{ {operation}; }} }};\nconst receiver = {{put: home.put}};\nreceiver.put(p);\nconst got = receiver.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        // V4b (row 14): the standard `__proto__` setter stores the actual
        // receiver's prototype links and runs no project-visible code, so
        // nothing escapes; a built-in method call is still external.
        let setter = operation.contains("__proto__");
        for name in ["p", "receiver"] {
            let sinks = selected(&project, named(name), Direction::Sinks);
            assert_eq!(
                sinks
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "external_code"
                        && u.path.iter().any(|s| s.step == "escape")),
                !setter,
                "{operation} {name}: {sinks:?}"
            );
            assert!(
                !sinks.results.iter().any(|r| r
                    .site
                    .owner
                    .as_ref()
                    .is_some_and(|o| o.kind == "prototype")),
                "{sinks:?}"
            );
        }
    }
}

#[test]
fn escaped_mutated_homes_and_unknown_invocation_receivers_retain_uncertainty() {
    // An escaped `put` writes its own external receiver, never `home`'s
    // base, Object.prototype, so `read` stays complete (V4a2, R8: no
    // boundary is joined to the super read). V4b (row 14): `home.__proto__ =
    // p` makes `p` the super base, which has no `item`; (row 13) a detached
    // call's store into its unmodeled receiver escapes `p` at the store and
    // relates to no read.
    for (extra, partial) in [
        ("outside(home);", true),
        ("home.__proto__ = p;", false),
        ("outside(home.put);", false),
        ("outside().put = home.put;", false),
        ("const detached = home.put; detached(p);", false),
    ] {
        let text = format!(
            "const p = {{tag: 'p'}};\ndeclare const outside: any;\nconst home = {{put(v: any) {{super.item = v;}}, read() {{return super.item;}}}};\n{extra}\nconst got = home.read();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("got"), Direction::Sources);
        assert_eq!(
            result.outcome,
            if partial {
                Outcome::Partial
            } else {
                Outcome::Complete
            },
            "{extra}: {result:?}"
        );
    }
    // V4b (row 15): a `__proto__` literal is the super base.
    let text =
        "const home = {__proto__: {}, read() {return super.item;}}; const got = home.read();";
    let fixture = support::module_project(&[("app.ts", text)]);
    assert_eq!(
        selected(&fixture.load(), named("got"), Direction::Sources).outcome,
        Outcome::Complete
    );
    for text in [
        "const home = {__proto__: {item: {tag: 'p'}}, read() {return super.item;}}; const got = home.read();",
        "const home: any = {read() {return super.item;}}; home.__proto__ = {item: {tag: 'p'}}; const got = home.read();",
    ] {
        let fixture = support::module_project(&[("app.ts", text)]);
        payload(&fixture.load(), &fixture, "got");
    }
}

#[test]
fn uncalled_declaration_roots_do_not_invent_receivers_or_writes() {
    let text = "const p = {tag: 'p'};\nconst home = {put(v: any) {super.item = v; return this.item;}, get value() {super.item = this.input; return this.item;}, set value(v: any) {super.item = v;}};\nconst got = home.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    assert!(
        selected(&project, named("got"), Direction::Sources)
            .results
            .is_empty()
    );
    for name in ["home.put", "home.value"] {
        let result = selected(&project, named(name), Direction::Sources);
        if name == "home.put" {
            assert_eq!(result.results[0].site.kind, "function");
        }
        let typescript_parser::value_flow::ValueFlowAnswer::Selected(result) = project
            .value_flow(request(named(name), Direction::Sources, true))
            .unwrap()
        else {
            panic!("returns");
        };
        assert!(result.results.is_empty(), "{result:?}");
    }
}

#[test]
fn library_direct_service_and_returns_agree() {
    use support::service::Service;
    for (body, exit) in [
        ("super.item = v; return this.item;", 0),
        ("super.toString(v); return super.missing;", 1),
    ] {
        let text = format!(
            "const p = {{tag: 'p'}};\nconst home = {{put(v: any) {{ {body} }} }};\nconst receiver = {{put: home.put}};\nconst got = receiver.put(p);\n"
        );
        let service = Service::modules(&[("app.ts", &text)]);
        let project = service.fixture.load();
        for name in ["p", "got", "home.put", "receiver"] {
            for (direction, flag) in [
                (Direction::Sources, "--sources"),
                (Direction::Sinks, "--sinks"),
            ] {
                let library = selected(&project, named(name), direction);
                // The external `toString` call receives `p` and the
                // receiver, which holds `put`: their sinks reach it, and
                // `receiver.put(p)` may call what external code stored
                // there, so `got`'s sources do too. A call's value is no
                // exit, and nothing else external flows back (V4a2, R5, R8).
                let partial = match direction {
                    Direction::Sources => name == "got",
                    Direction::Sinks => name != "got",
                };
                let expected_exit = if exit == 1 && partial { 1 } else { 0 };
                assert_eq!(
                    library.outcome,
                    if expected_exit == 0 {
                        Outcome::Complete
                    } else {
                        Outcome::Partial
                    }
                );
                let output = delivered(
                    &service.both(&["--value-flow", "--name", name, flag, "--json"]),
                    expected_exit,
                );
                let actual: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                let expected = serde_json::to_value(library).unwrap();
                for key in ["root", "results", "coverage", "outcome"] {
                    assert_eq!(actual[key], expected[key], "{name} {key}");
                }
            }
        }
        let typescript_parser::value_flow::ValueFlowAnswer::Selected(result) = project
            .value_flow(request(named("home.put"), Direction::Sources, true))
            .unwrap()
        else {
            panic!("returns");
        };
        let output = delivered(
            &service.both(&[
                "--value-flow",
                "--name",
                "home.put",
                "--returns",
                "--sources",
                "--json",
            ]),
            // `super.missing` reads Object.prototype: no external value.
            0,
        );
        let actual: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            actual["results"],
            serde_json::to_value(result).unwrap()["results"]
        );
    }
}

#[test]
fn returned_arrow_captures_the_moved_methods_invocation_receiver() {
    let text = "const p = {tag: 'p'};\nconst home = {make() { return (v: any) => {super.item = v; return this.item;}; }};\nconst receiver = {make: home.make};\nconst arrow = receiver.make();\nconst got = arrow(p);\nconst stored = receiver.item;\nconst absent = home.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["got", "stored"] {
        payload(&project, &fixture, name);
    }
    assert!(
        selected(&project, named("absent"), Direction::Sources)
            .results
            .is_empty()
    );
}
