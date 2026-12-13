#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome};

#[test]
fn own_getters_and_setters_transfer_payloads_without_descriptor_data() {
    let text = concat!(
        "const payload = {tag: 'payload'};\n",
        "const rejected = {tag: 'setter return'};\n",
        "const box = {get item() { return this.saved; }, set item(value: any) { this.saved = value; return rejected; }};\n",
        "const alias = box;\n",
        "const assigned = (alias.item = payload);\n",
        "const read = box.item;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["assigned", "read"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(
            origins(&fixture, &result),
            json!([["object_literal", "app.ts:1 {tag: 'payload'}"]]),
            "{name}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
        if name == "read" {
            for kind in ["getter", "setter", "argument"] {
                assert!(
                    result.results[0].path.iter().any(|s| s.step == kind),
                    "missing {kind}: {result:?}"
                );
            }
        }
    }
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("value")
                && r.path.iter().any(|s| s.step == "setter"))
    );
    let receiver = selected(&project, named("box"), Direction::Sinks);
    assert_eq!(
        receiver
            .results
            .iter()
            .filter(|r| r.site.kind == "this")
            .count(),
        2
    );
}

fn complete(
    project: &typescript_parser::project::Project,
    fixture: &support::Fixture,
    name: &str,
    expected: serde_json::Value,
) {
    let result = selected(project, named(name), Direction::Sources);
    assert_eq!(origins(fixture, &result), expected, "{name}: {result:?}");
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}

#[test]
fn one_sided_descriptors_do_not_store_writes_or_expose_callables() {
    let text = concat!(
        "const payload = {tag: 'read'};\n",
        "const discarded = {tag: 'discarded'};\n",
        "const getter = {get item() { return payload; }};\n",
        "const setter = {set item(v: any) { const seen = v; return discarded; }};\n",
        "getter.item = discarded;\n",
        "const assigned = (setter.item = payload);\n",
        "const read = getter.item;\n",
        "const absent = setter.item;\n",
        "const unused = {get item() { const unusedThis = this; return discarded; }, set item(unusedValue: any) {}};\n",
        "const ordinary = {get() { return payload; }, set() { return discarded; }};\n",
        "const methodGet = ordinary.get();\n",
        "const methodSet = ordinary.set();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["read", "assigned", "methodGet", "seen"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:1 {tag: 'read'}"]]),
        );
    }
    complete(
        &project,
        &fixture,
        "methodSet",
        json!([["object_literal", "app.ts:2 {tag: 'discarded'}"]]),
    );
    for name in ["absent", "unusedThis"] {
        complete(&project, &fixture, name, json!([]));
    }
    let unused = selected(&project, named("unused"), Direction::Sinks);
    assert!(!unused.results.iter().any(|r| r.site.kind == "invoked"));
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        !sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("item"))
    );
}

#[test]
fn returned_functions_arrows_defaults_and_later_recursive_accesses_converge() {
    let text = concat!(
        "const payload = {tag: 'payload'};\n",
        "const fallback = {tag: 'fallback'};\n",
        "const box = {saved: payload, get arrow() { return () => () => this.saved; }, get function() { return function inner() { return this.saved; }; }, set item(v: any = fallback) { this.saved = v; }, get recursive() { return true ? this.recursive : this.saved; }, set recursive(v: any) { this.recursive = v; this.saved = v; }};\n",
        "const other = {saved: fallback, inner: box.function};\n",
        "const ordinary = other.inner();\n",
        "const lexical = box.arrow()();\n",
        "const read = late.item;\n",
        "const late = {get item() { return box.recursive; }, set item(v: any) { box.recursive = v; }};\n",
        "late.item = payload;\n",
        "box.item = payload;\n",
        "const twin = {get item() { return fallback; }};\n",
        "const distinct = twin.item;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let both = json!([
        ["object_literal", "app.ts:1 {tag: 'payload'}"],
        ["object_literal", "app.ts:2 {tag: 'fallback'}"]
    ]);
    for name in ["lexical", "read"] {
        complete(&project, &fixture, name, both.clone());
    }
    for name in ["ordinary", "distinct"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:2 {tag: 'fallback'}"]]),
        );
    }
}

#[test]
fn exported_accessors_and_returned_callables_receive_external_entry_without_project_invocation() {
    let text = "export const api = {get item() { const getterThis = this; return function returned(external: any) { return external; }; }, set item(input: any) { const setterThis = this; }};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["getterThis", "setterThis", "input", "external"] {
        let query = if matches!(name, "input" | "external") {
            at(&fixture, "app.ts", text, &format!("{name}: any"), name)
        } else {
            named(name)
        };
        let result = selected(&project, query, Direction::Sources);
        assert!(result.results.is_empty(), "{result:?}");
        assert_eq!(result.outcome, Outcome::Partial, "{name}: {result:?}");
        assert!(
            unknowns(&fixture, &result)
                .iter()
                .any(|(reason, _)| reason == "external_code"),
            "{result:?}"
        );
    }
    let sinks = selected(&project, named("api"), Direction::Sinks);
    assert!(
        !sinks.results.iter().any(|r| r.site.kind == "invoked"),
        "{sinks:?}"
    );
}

#[test]
fn exact_accessor_keys_getter_returns_and_readable_declaration_roots() {
    use typescript_parser::value_flow::ValueFlowAnswer;
    for (name, key) in [
        ("item", "item"),
        ("['item']", "item"),
        ("[`item`]", "item"),
        ("'item'", "item"),
        ("0x10", "16"),
        ("[0x10]", "16"),
        ("\\u0069tem", "item"),
    ] {
        let text = format!(
            "const payload = {{tag: 'payload'}};\nconst box = {{get {name}() {{ return payload; }}}};\nconst read = box['{key}'];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        complete(
            &project,
            &fixture,
            "read",
            json!([["object_literal", "app.ts:1 {tag: 'payload'}"]]),
        );
        let mut queries = if name.starts_with('[') {
            vec![]
        } else {
            vec![named(&format!("box.{key}"))]
        };
        for token in if name.starts_with('[') {
            vec!["[", "]"]
        } else {
            vec![name]
        } {
            queries.push(at(&fixture, "app.ts", &text, &format!("get {name}"), token));
        }
        for query in queries {
            let field = selected(&project, query.clone(), Direction::Sources);
            assert_eq!(field.outcome, Outcome::Complete, "{name}: {field:?}");
            assert_eq!(field.root.kind, "field");
            assert_eq!(field.root.key.as_deref(), Some(key));
            assert_eq!(
                origins(&fixture, &field),
                json!([["object_literal", "app.ts:1 {tag: 'payload'}"]])
            );
            let ValueFlowAnswer::Selected(result) = project
                .value_flow(request(query, Direction::Sources, true))
                .unwrap()
            else {
                panic!("getter return");
            };
            assert_eq!(
                root(&fixture, &result),
                json!([
                    "return",
                    format!("app.ts:2 get {name}() {{ return payload; }}")
                ])
            );
            assert_eq!(
                origins(&fixture, &result),
                json!([["object_literal", "app.ts:1 {tag: 'payload'}"]])
            );
            assert_eq!(result.outcome, Outcome::Complete);
        }
        let expression = selected(
            &project,
            at(&fixture, "app.ts", &text, &format!("box['{key}']"), "]"),
            Direction::Sources,
        );
        assert_eq!(
            origins(&fixture, &expression),
            json!([["object_literal", "app.ts:1 {tag: 'payload'}"]])
        );
        if let Some(interior) = name.strip_prefix('[') {
            let interior = selected(
                &project,
                at(&fixture, "app.ts", &text, name, interior),
                Direction::Sources,
            );
            assert_eq!(interior.root.kind, "literal");
        }
    }
}

#[test]
fn staged_forms_collisions_and_exact_name_failures_remain_located_unknowns() {
    // Existing binding failures remain whole failures; do not weaken them
    // into partial answers merely to admit this staged descriptor family.
    for member in [
        "item() { return payload; }, set ['item'](v: any) {}",
        "get item() { return payload; }, get ['item']() { return payload; }",
        "set item(v: any) {}, set ['item'](v: any) {}",
    ] {
        let text = format!("const payload = {{}}; const box = {{{member}}};");
        let error = support::load_error(&[("app.ts", &text)]);
        assert!(
            error.to_string().contains("duplicate member declaration"),
            "{member}: {error}"
        );
    }
    for member in [
        "item: payload, get ['item']() { return payload; }",
        "get ['item']() { return payload; }, item: payload",
        "get item(unexpected: any) { return payload; }",
        "set item() {}",
        "set item(a: any, b: any) {}",
        "set item(value?: any) {}",
        "set item(...value: any[]) {}",
        "get item() { return super(); }",
    ] {
        let text = format!(
            "const key = 'item';\nconst payload = {{tag: 'payload'}};\nconst box = {{{member}}};\nconst read = box.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("read"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{member}: {result:?}");
        assert!(
            !result.results.iter().any(|r| r.site.kind == "function"),
            "{member}: {result:?}"
        );
        // An invalid `super` is a deferral at its site (row 31), which only
        // the call `super()` consumes: the getter returns that call's value,
        // an external call because its callee may hold an unknown (R2).
        let expected = if member.contains("uD800") {
            "unrepresentable_identity"
        } else if member.contains("super()") {
            "external_code"
        } else {
            "unsupported_semantic_form"
        };
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == expected && u.location.start.line == 3),
            "{member}: {result:?}"
        );
    }
    // Admission correction (V4b-4, owner answer e1888e02): an erased `this`
    // parameter (`typeeraser.go`) and a destructuring setter parameter leave
    // an ordinary setter, so the setter-only read is implicit undefined,
    // `complete` with no origin.
    for member in [
        "set item(this: any, value: any) {}",
        "set item({value}: any) {}",
    ] {
        let text = format!(
            "const key = 'item';\nconst payload = {{tag: 'payload'}};\nconst box = {{{member}}};\nconst read = box.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("read"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Complete, "{member}: {result:?}");
        assert!(result.results.is_empty(), "{member}: {result:?}");
    }
    for definition in [
        "class Box extends null { get item() { return {}; } }",
        "class Box extends null { static set item(value: any) {} }",
    ] {
        // V4b (row 31): `null` heritage is a deferral on the class's
        // prototype links, which only lookups through the class reach.
        let text =
            format!("{definition}\nconst unrelated = {{}};\nconst through = (Box as any).other;\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("unrelated"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        let result = selected(&project, named("through"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    }
}

#[test]
fn built_in_terminus_and_escaped_containers_keep_external_uncertainty() {
    let text = "const payload = {tag: 'payload'};\nconst box = {get toString() { return payload; }};\nconst read = box.toString;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("read"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &result),
        json!([["object_literal", "app.ts:1 {tag: 'payload'}"]])
    );
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        unknowns(&fixture, &result)
            .contains(&("external_code".into(), "app.ts:3 box.toString".into()))
    );

    let text = "declare function outside(value: any): void;\nconst box = {get item() { const receiver = this; return function callback(input: any) { const seen = input; }; }, set item(value: any) { const written = value; }};\noutside(box);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["receiver", "seen", "written"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial);
        assert!(
            unknowns(&fixture, &result)
                .iter()
                .any(|(reason, site)| reason == "external_code" && site == "app.ts:3 outside(box)")
        );
    }
}

#[test]
fn library_direct_and_service_deliver_access_results_return_roots_witnesses_and_refusals() {
    use support::QueryFailure;
    use support::service::Service;
    use typescript_parser::analysis::QueryErrorKind;
    use typescript_parser::types::TypeQuery;
    for (key, code) in [("item", 0), ("toString", 1)] {
        let text = format!(
            "const payload = {{tag: 'payload'}};\nconst box = {{get {key}() {{ return this.saved; }}, set {key}(value: any) {{ this.saved = value; }}}};\nbox.{key} = payload;\nconst read = box.{key};\n"
        );
        let service = Service::modules(&[("app.ts", &text)]);
        let project = service.fixture.load();
        let property_offset =
            text.find(&format!("const read = box.{key}")).unwrap() + "const read = box.".len();
        let getter_offset = text.find(&format!("get {key}")).unwrap() + 4;
        let setter_offset = text.find(&format!("set {key}")).unwrap() + 4;
        let parameter_offset = text.find("value: any").unwrap();
        let position_selector = |offset| {
            let pos = support::position(&text, offset);
            (
                format!("app.ts:{}:{}", pos.line, pos.column),
                TypeQuery::At {
                    file: service.fixture.path("app.ts"),
                    position: pos,
                },
            )
        };
        let (property, property_query) = position_selector(property_offset);
        let (getter, getter_query) = position_selector(getter_offset);
        let (setter, setter_query) = position_selector(setter_offset);
        let (parameter, parameter_query) = position_selector(parameter_offset);
        for (flag, selector, query, returns, expected_code) in [
            ("--at", property.as_str(), property_query, false, code),
            ("--at", getter.as_str(), getter_query.clone(), true, 0),
            ("--at", getter.as_str(), getter_query, false, 0),
            ("--at", parameter.as_str(), parameter_query, false, 0),
            ("--name", "payload", named("payload"), false, 0),
        ] {
            for (direction, direction_flag) in [
                (Direction::Sources, "--sources"),
                (Direction::Sinks, "--sinks"),
            ] {
                let library = serde_json::to_value(
                    project
                        .value_flow(request(query.clone(), direction, returns))
                        .unwrap(),
                )
                .unwrap();
                let mut args = vec!["--value-flow", flag, selector, direction_flag];
                if returns {
                    args.push("--returns");
                }
                let expected_code = if selector == property && direction == Direction::Sinks {
                    0
                } else {
                    expected_code
                };
                let output = delivered(&service.both(&args), expected_code);
                let rendered = String::from_utf8(output.stdout).unwrap();
                if flag == "--at" && selector == property && direction == Direction::Sources {
                    assert!(rendered.contains("via getter at"), "{rendered}");
                }
                if selector == "payload" && direction == Direction::Sinks {
                    assert!(rendered.contains("via setter at"), "{rendered}");
                }
                args.push("--json");
                let document: serde_json::Value =
                    serde_json::from_slice(&delivered(&service.both(&args), expected_code).stdout)
                        .unwrap();
                for member in ["outcome", "root", "results", "coverage"] {
                    assert_eq!(document[member], library[member], "{args:?} {member}");
                }
            }
        }
        let error = project
            .value_flow(request(setter_query, Direction::Sources, true))
            .query_error();
        assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
        for format in [vec![], vec!["--json"]] {
            let mut args = vec!["--value-flow", "--at", &setter, "--sources", "--returns"];
            let json = !format.is_empty();
            args.extend(format);
            let output = service.both(&args);
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            if json {
                assert!(output.stderr.is_empty());
                let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                assert_eq!(document["outcome"], "error");
                assert!(
                    String::from_utf8(output.stdout)
                        .unwrap()
                        .contains("a setter has no return value")
                );
            } else {
                assert!(output.stdout.is_empty());
                assert!(
                    String::from_utf8(output.stderr)
                        .unwrap()
                        .contains("a setter has no return value")
                );
            }
        }
    }
}

#[test]
fn only_real_reads_count_as_calls_and_returned_containers_expose_their_accessors() {
    for called in [false, true] {
        let text = format!(
            "const payload = {{tag: 'payload'}};\nexport const api = {{get item() {{ return payload; }}}};\n{}\n",
            if called { "const read = api.item;" } else { "" }
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let typescript_parser::value_flow::ValueFlowAnswer::Selected(result) = project
            .value_flow(request(named("api.item"), Direction::Sources, true))
            .unwrap()
        else {
            panic!("getter return");
        };
        assert_eq!(
            origins(&fixture, &result),
            json!([["object_literal", "app.ts:1 {tag: 'payload'}"]])
        );
        // C-V0l: external entry cannot replace the captured const's identity.
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        if !called {
            let escaped = selected(&project, named("payload"), Direction::Sinks);
            assert!(
                escaped
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "external_code" && u.location.start.line == 2)
            );
        }
    }
    let text = "export const api = {get outer() { return {get inner() { const received = this; return this; }}; }};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("received"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"
                && spelled(&fixture, &u.location).starts_with("app.ts:1 get inner()")),
        "{result:?}"
    );
}
