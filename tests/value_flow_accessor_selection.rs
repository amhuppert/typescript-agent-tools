//! Declaration roots project OrdinaryGet's readable value without performing
//! a Get. Expectations come from the frozen V3l contract and ECMA-262, not
//! product capture: a setter's argument is unrelated to a getter's return
//! unless their examined bodies connect them. These programs are static-only.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome};

#[test]
fn paired_names_select_getter_values_and_existing_read_destinations() {
    let text = concat!(
        "const input = {tag: 'input'};\n",
        "const output = {tag: 'output'};\n",
        "const box = {get item() { return output; }, set item(value: any) { const written = value; }};\n",
        "const alias = box;\n",
        "alias.item = input;\n",
        "const read = alias.item;\n",
        "const onward = read;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for query in [
        named("box.item"),
        at(&fixture, "app.ts", text, "get item", "item"),
        at(&fixture, "app.ts", text, "set item", "item"),
    ] {
        let sources = selected(&project, query.clone(), Direction::Sources);
        assert_eq!(
            root(&fixture, &sources),
            json!([
                "field",
                "item",
                "object_literal",
                "app.ts:3 {get item() { return output; }, set item(value: any) { const written = value; }}"
            ])
        );
        assert_eq!(sources.outcome, Outcome::Complete);
        assert_eq!(
            relationships(&fixture, &sources),
            json!([[
                "object_literal",
                "app.ts:2 {tag: 'output'}",
                [
                    ["initialize", "app.ts:2 output = {tag: 'output'}"],
                    ["return", "app.ts:3 return output;"]
                ]
            ]])
        );
        let sinks = selected(&project, query, Direction::Sinks);
        assert_eq!(sinks.root, sources.root);
        assert_eq!(sinks.outcome, Outcome::Complete);
        assert_eq!(
            relationships(&fixture, &sinks),
            json!([
                [
                    "variable",
                    "read",
                    "app.ts:6 read",
                    [
                        ["getter", "app.ts:6 alias.item"],
                        ["initialize", "app.ts:6 read = alias.item"]
                    ]
                ],
                [
                    "variable",
                    "onward",
                    "app.ts:7 onward",
                    [
                        ["getter", "app.ts:6 alias.item"],
                        ["initialize", "app.ts:6 read = alias.item"],
                        ["initialize", "app.ts:7 onward = read"]
                    ]
                ]
            ])
        );
    }
}

#[test]
fn unused_and_one_sided_roots_never_supply_a_receiver_or_setter_input() {
    let text = concat!(
        "const value = {tag: 'value'};\n",
        "const getter = {get item() { return value; }};\n",
        "const setter = {set item(v: any) { const consumed = v; }};\n",
        "setter.item = value;\n",
        "const absent = setter.item;\n",
        "const unused = {get item() { return this; }};\n",
        "const empty = {get item() {}};\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let getter = selected(&project, named("getter.item"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &getter),
        json!([["object_literal", "app.ts:1 {tag: 'value'}"]])
    );
    assert_eq!(getter.outcome, Outcome::Complete);
    for name in ["getter.item", "setter.item", "unused.item", "empty.item"] {
        for direction in [Direction::Sources, Direction::Sinks] {
            if name == "getter.item" && direction == Direction::Sources {
                continue;
            }
            let result = selected(&project, named(name), direction);
            assert_eq!(result.root.kind, "field", "{name}: {result:?}");
            assert!(result.results.is_empty(), "{name}: {result:?}");
            assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
        }
    }
}

#[test]
fn actual_setter_to_getter_paths_survive_without_crossing_allocation_owners() {
    let text = concat!(
        "const a = {tag: 'a'};\n",
        "const b = {tag: 'b'};\n",
        "const box = {get 'item'() { return this.saved; }, set ['item'](v: any) { this.saved = v; }};\n",
        "const other = {get ['item']() { return b; }, set item(v: any) {}};\n",
        "const alias = box;\n",
        "alias.item = a;\n",
        "const read = box.item;\n",
        "const separate = other.item;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (context, token, owner, expected, destination) in [
        ("get 'item'", "'item'", "box", "app.ts:1 {tag: 'a'}", "read"),
        ("set ['item']", "[", "box", "app.ts:1 {tag: 'a'}", "read"),
        ("set ['item']", "]", "box", "app.ts:1 {tag: 'a'}", "read"),
        (
            "get ['item']",
            "[",
            "other",
            "app.ts:2 {tag: 'b'}",
            "separate",
        ),
        (
            "set item",
            "item",
            "other",
            "app.ts:2 {tag: 'b'}",
            "separate",
        ),
    ] {
        let query = at(&fixture, "app.ts", text, context, token);
        let sources = selected(&project, query.clone(), Direction::Sources);
        assert_eq!(sources.root.key.as_deref(), Some("item"));
        assert_eq!(
            sources.root.owner.as_ref().unwrap().location.start.line,
            if owner == "box" { 3 } else { 4 }
        );
        assert_eq!(
            origins(&fixture, &sources),
            json!([["object_literal", expected]])
        );
        assert_eq!(sources.outcome, Outcome::Complete);
        if owner == "box" {
            let path = &sources.results[0].path;
            for step in ["setter", "argument", "field_store", "field_load", "return"] {
                assert!(path.iter().any(|s| s.step == step), "{sources:?}");
            }
            assert!(
                !path.iter().any(|s| s.step == "getter"),
                "declaration adds no Get"
            );
        }
        let sinks = selected(&project, query, Direction::Sinks);
        assert_eq!(sinks.results.len(), 1, "{sinks:?}");
        assert_eq!(sinks.results[0].site.name.as_deref(), Some(destination));
        assert_eq!(sinks.results[0].path[0].step, "getter");
        assert_eq!(sinks.outcome, Outcome::Complete);
    }
}

#[test]
fn exact_key_classes_keep_pair_identity_and_computed_interiors() {
    // Same exact-key domain as the shared key owner: no new spelling rule.
    for (get, set, key) in [
        ("item", "'item'", "item"),
        ("\\u0069tem", "['item']", "item"),
        ("'i\\u0074em'", "[`item`]", "item"),
        ("0x10", "[16]", "16"),
        ("[-0]", "'0'", "0"),
        ("[+2]", "2", "2"),
        ("[1e21]", "'1e+21'", "1e+21"),
        ("['A']", "'A'", "A"),
        ("['a']", "'a'", "a"),
    ] {
        let text = format!(
            "const payload = {{}};\nconst box = {{get {get}() {{ return payload; }}, set {set}(v: any) {{}}}};\nconst read = box['{key}'];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let mut first = None;
        for (kind, name) in [("get", get), ("set", set)] {
            let context = format!("{kind} {name}");
            let tokens = if name.starts_with('[') {
                vec!["[", "]"]
            } else {
                vec![name]
            };
            for token in tokens {
                for direction in [Direction::Sources, Direction::Sinks] {
                    let result = selected(
                        &project,
                        at(&fixture, "app.ts", &text, &context, token),
                        direction,
                    );
                    assert_eq!(result.root.key.as_deref(), Some(key), "{context}");
                    assert_eq!(result.root.kind, "field");
                    assert_eq!(result.outcome, Outcome::Complete, "{context}: {result:?}");
                    if let Some(root) = &first {
                        assert_eq!(&result.root, root);
                    } else {
                        first = Some(result.root.clone());
                    }
                    if direction == Direction::Sources {
                        assert_eq!(
                            origins(&fixture, &result),
                            json!([["object_literal", "app.ts:1 {}"]])
                        );
                    } else {
                        assert_eq!(result.results.len(), 1, "{result:?}");
                        assert_eq!(result.results[0].site.name.as_deref(), Some("read"));
                    }
                }
            }
            if let Some(interior) = name.strip_prefix('[') {
                let result = selected(
                    &project,
                    at(
                        &fixture,
                        "app.ts",
                        &text,
                        &context,
                        interior.trim_start_matches(['-', '+']),
                    ),
                    Direction::Sources,
                );
                assert_ne!(result.root.kind, "field", "{context}");
            }
        }
    }
}

#[test]
fn empty_and_one_sided_read_roots_stay_complete_beside_unrelated_unknowns() {
    // V4a2 (uncertainty design R5, R8): an external call, or the external
    // conversion hooks of an object key, reach no accessor root that their
    // flow does not reach, so each root is complete with its own values.
    for effect in [
        "declare function external(): void; external();",
        "const key = {}; const dynamic = {[key]: 1};",
    ] {
        let text = format!(
            "const payload = {{}};\nconst full = {{get item() {{ return payload; }}, set item(v: any) {{}}}};\nconst getter = {{get item() {{}}}};\nconst setter = {{set item(v: any) {{}}}};\n{effect}\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for name in ["full.item", "getter.item", "setter.item"] {
            for direction in [Direction::Sources, Direction::Sinks] {
                let result = selected(&project, named(name), direction);
                assert_eq!(result.root.kind, "field");
                assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
                assert!(result.coverage.unknowns.is_empty());
                if name != "full.item" || direction == Direction::Sinks {
                    assert!(result.results.is_empty(), "{name}: {result:?}");
                } else {
                    assert_eq!(result.results.len(), 1, "{name}: {result:?}");
                }
            }
        }
    }
}

#[test]
fn read_root_keeps_solved_receiver_witness_filtering() {
    let text = concat!(
        "function take() { return this; }\n",
        "const box = {run: take};\n",
        "const objects = {get item() { return box; }};\n",
        "const primitives = {get item() { return 1; }};\n",
        "const mixed = true ? objects.item : primitives.item;\n",
        "const result = mixed.run();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (name, reaches) in [("objects.item", true), ("primitives.item", false)] {
        let sinks = selected(&project, named(name), Direction::Sinks);
        assert_eq!(
            sinks.results.iter().any(|r| r.site.kind == "this"),
            reaches,
            "{sinks:?}"
        );
        if reaches {
            let receiver = sinks
                .results
                .iter()
                .find(|r| r.site.kind == "this")
                .unwrap();
            assert!(receiver.path.iter().any(|s| s.step == "getter"));
            assert!(receiver.path.iter().any(|s| s.step == "receiver"
                && spelled(&fixture, &s.location) == "app.ts:6 mixed.run()"));
        }
    }
}

#[test]
fn exported_getter_field_and_return_keep_the_same_external_entry() {
    use typescript_parser::value_flow::ValueFlowAnswer;
    let text = "export const box = {get item() { return this; }, set item(v: any) {}};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for direction in [Direction::Sources, Direction::Sinks] {
        let field = selected(&project, named("box.item"), direction);
        let ValueFlowAnswer::Selected(returns) = project
            .value_flow(request(
                at(&fixture, "app.ts", text, "get item", "item"),
                direction,
                true,
            ))
            .unwrap()
        else {
            panic!("getter returns");
        };
        assert_eq!(field.root.kind, "field");
        assert_eq!(returns.root.kind, "return");
        assert_eq!(field.outcome, Outcome::Partial);
        assert_eq!(field.results, returns.results);
        assert_eq!(field.coverage, returns.coverage);
        assert!(
            field
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code")
        );
    }
}

#[test]
fn built_in_key_selection_alone_adds_no_prototype_read() {
    for read in ["", "const actual = box.toString;\n"] {
        let text = format!(
            "const payload = {{}};\nconst box = {{get toString() {{ return payload; }}}};\n{read}"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for direction in [Direction::Sources, Direction::Sinks] {
            let result = selected(&project, named("box.toString"), direction);
            assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        }
        if !read.is_empty() {
            let actual = selected(&project, named("actual"), Direction::Sources);
            assert_eq!(actual.outcome, Outcome::Partial);
            assert!(
                unknowns(&fixture, &actual)
                    .contains(&("external_code".into(), "app.ts:3 box.toString".into()))
            );
        }
    }
}

#[test]
fn catalog_ambiguity_file_narrowing_and_computed_absence_stay_owned_by_catalog() {
    use typescript_parser::types::{SelectionFailure, TypeQuery};
    use typescript_parser::value_flow::ValueFlowAnswer;
    let text = "export const box = {get item() { return 1; }, set item(v: any) {}};\nconst computed = {get ['only']() { return 2; }, set ['only'](v: any) {}};\n";
    let fixture = support::module_project(&[("a.ts", text), ("b.ts", text)]);
    let project = fixture.load();
    for direction in [Direction::Sources, Direction::Sinks] {
        let ValueFlowAnswer::Unselected(selection) = answer(&project, named("box.item"), direction)
        else {
            panic!("ambiguity");
        };
        let SelectionFailure::Ambiguous { candidates } = selection.outcome else {
            panic!("ambiguity");
        };
        assert_eq!(
            candidates.len(),
            2,
            "paired names deduplicate: {candidates:?}"
        );
        for candidate in &candidates {
            assert_eq!(candidate.declarations.len(), 2);
        }
        for file in ["a.ts", "b.ts"] {
            let result = selected(
                &project,
                TypeQuery::Name {
                    name: "box.item".into(),
                    file: Some(fixture.path(file)),
                },
                direction,
            );
            assert_eq!(result.root.kind, "field");
            assert_eq!(result.root.owner.as_ref().unwrap().location.file, file);
        }
        let ValueFlowAnswer::Unselected(selection) =
            answer(&project, named("computed.only"), direction)
        else {
            panic!("computed names have no catalog entry");
        };
        assert!(matches!(
            selection.outcome,
            SelectionFailure::NotFound { .. }
        ));
    }
}

#[test]
fn unadmitted_declaration_anchors_stay_located_unknowns() {
    for (declaration, context, token) in [
        (
            "const box = {get item(unexpected: any) { return 1; }};",
            "get item",
            "item",
        ),
        ("const box = {set item() {}};", "set item", "item"),
        (
            "const box = {set item(a: any, b: any) {}};",
            "set item",
            "item",
        ),
        (
            "const box = {set item(...a: any[]) {}};",
            "set item",
            "item",
        ),
        ("const box = {set item(a?: any) {}};", "set item", "item"),
        (
            "const box = {item: 1, get ['item']() { return 2; }};",
            "get ['item']",
            "[",
        ),
    ] {
        let text = format!("const key = 'item';\n{declaration}\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for direction in [Direction::Sources, Direction::Sinks] {
            let result = selected(
                &project,
                at(&fixture, "app.ts", &text, context, token),
                direction,
            );
            assert_eq!(result.root.kind, "expression", "{declaration}: {result:?}");
            assert_eq!(result.outcome, Outcome::Partial);
            assert!(result.results.is_empty());
            assert_eq!(result.coverage.unknowns.len(), 1);
            assert_eq!(result.coverage.unknowns[0].location, result.root.location);
        }
    }
    // V4b-4 admission correction (owner answer e1888e02): a setter whose
    // parameter is a destructuring pattern is an ordinary setter, so its
    // name selects the field it owns; with no getter the read is implicit
    // undefined, `complete` and empty.
    let text = "const key = 'item';\nconst box = {set item({a}: any) {}};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for direction in [Direction::Sources, Direction::Sinks] {
        let result = selected(
            &project,
            at(&fixture, "app.ts", text, "set item", "item"),
            direction,
        );
        assert_eq!(result.root.kind, "field", "{result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        assert!(result.results.is_empty(), "{result:?}");
    }
    // V4b-4 (row 17): a decorated class is admitted. Its accessor selects
    // the prototype's readable field, which the domain at the class's first
    // decorator reaches in both directions.
    let text = "const key = 'item';\n@decorate class Box {get item() { return 1; }}\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (direction, expected) in [
        (Direction::Sources, json!([["literal", "app.ts:2 1"]])),
        (Direction::Sinks, json!([])),
    ] {
        let result = selected(
            &project,
            at(&fixture, "app.ts", text, "get item", "item"),
            direction,
        );
        assert_eq!(result.root.kind, "field", "{result:?}");
        assert_eq!(result.outcome, Outcome::Partial);
        assert_eq!(origins(&fixture, &result), expected);
        assert_eq!(
            unknowns(&fixture, &result),
            [(
                "unsupported_semantic_form".to_string(),
                "app.ts:2 @decorate".to_string()
            )]
        );
    }
}

#[test]
fn library_direct_and_service_agree_on_all_selection_surfaces_and_channels() {
    use serde_json::Value;
    use support::{QueryFailure, service::Service};
    use typescript_parser::analysis::QueryErrorKind;
    use typescript_parser::types::TypeQuery;
    let text = concat!(
        "const payload = {tag: 'payload'};\n",
        "const box = {get item() { return payload; }, set ['item'](v: any) {}};\n",
        "const only = {set item(v: any) {}};\n",
        "const computed = {get ['value']() { return payload; }};\n",
        "const read = box.item;\n",
        "const readComputed = computed.value;\n",
    );
    let service = Service::modules(&[("app.ts", text)]);
    let project = service.fixture.load();
    let get = at(&service.fixture, "app.ts", text, "get item", "item");
    let set = at(&service.fixture, "app.ts", text, "set ['item']", "[");
    for (query, returns, kind) in [
        (named("box.item"), false, "field"),
        (get.clone(), false, "field"),
        (set.clone(), false, "field"),
        (
            at(&service.fixture, "app.ts", text, "set ['item']", "]"),
            false,
            "field",
        ),
        (named("only.item"), false, "field"),
        (
            at(&service.fixture, "app.ts", text, "get ['value']", "["),
            false,
            "field",
        ),
        (
            at(&service.fixture, "app.ts", text, "get ['value']", "'value'"),
            false,
            "literal",
        ),
        (get, true, "return"),
    ] {
        let (flag, selector) = match &query {
            TypeQuery::Name { name, .. } => ("--name", name.clone()),
            TypeQuery::At { position, .. } => (
                "--at",
                format!("app.ts:{}:{}", position.line, position.column),
            ),
        };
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
            assert_eq!(library["root"]["kind"], kind);
            let mut args = vec!["--value-flow", flag, &selector, direction_flag];
            if returns {
                args.push("--returns");
            }
            let rendered = String::from_utf8(delivered(&service.both(&args), 0).stdout).unwrap();
            assert!(
                rendered.starts_with(&format!(
                    "value-flow {} of {kind}",
                    if direction == Direction::Sources {
                        "sources"
                    } else {
                        "sinks"
                    }
                )),
                "{rendered}"
            );
            if kind == "field" && selector == "box.item" && direction == Direction::Sinks {
                assert!(rendered.contains("via getter at app.ts:5:"), "{rendered}");
                assert!(!rendered.contains("via setter"));
            }
            args.push("--json");
            let document: Value =
                serde_json::from_slice(&delivered(&service.both(&args), 0).stdout).unwrap();
            for member in ["outcome", "root", "results", "coverage"] {
                assert_eq!(document[member], library[member], "{args:?} {member}");
            }
        }
    }
    let TypeQuery::At { position, .. } = &set else {
        unreachable!()
    };
    let setter = format!("app.ts:{}:{}", position.line, position.column);
    for (direction, flag) in [
        (Direction::Sources, "--sources"),
        (Direction::Sinks, "--sinks"),
    ] {
        let error = project
            .value_flow(request(set.clone(), direction, true))
            .query_error();
        assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
        for json in [false, true] {
            let mut args = vec!["--value-flow", "--at", &setter, flag, "--returns"];
            if json {
                args.push("--json");
            }
            let output = service.both(&args);
            assert_eq!(output.status.code(), Some(1));
            if json {
                assert!(output.stderr.is_empty());
                let document: Value = serde_json::from_slice(&output.stdout).unwrap();
                assert_eq!(document["outcome"], "error");
                assert_eq!(document["error"]["kind"], "UnsupportedTarget");
            } else {
                assert!(output.stdout.is_empty() && !output.stderr.is_empty());
            }
        }
    }
    for json in [false, true] {
        let mut args = vec!["--value-flow", "--name", "computed.value", "--sources"];
        if json {
            args.push("--json");
        }
        let output = service.both(&args);
        assert_eq!(output.status.code(), Some(1));
        if json {
            assert!(output.stderr.is_empty());
            let document: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(document["outcome"], "not_found");
        } else {
            assert!(output.stdout.is_empty() && !output.stderr.is_empty());
        }
    }
    // An empty readable value reports only unknowns its flow reaches: the
    // unrelated external call is none of them (V4a2, R5 and R8).
    let partial = Service::modules(&[(
        "app.ts",
        "const box = {set item(v: any) {}};\ndeclare function outside(): void; outside();\n",
    )]);
    let project = partial.fixture.load();
    for (direction, flag) in [
        (Direction::Sources, "--sources"),
        (Direction::Sinks, "--sinks"),
    ] {
        let library = serde_json::to_value(
            project
                .value_flow(request(named("box.item"), direction, false))
                .unwrap(),
        )
        .unwrap();
        let args = ["--value-flow", "--name", "box.item", flag];
        let rendered = String::from_utf8(delivered(&partial.both(&args), 0).stdout).unwrap();
        assert!(rendered.contains(": complete — 0 results,"), "{rendered}");
        let document: Value = serde_json::from_slice(
            &delivered(&partial.both(&[&args[..], &["--json"]].concat()), 0).stdout,
        )
        .unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(document[member], library[member]);
        }
    }
}
