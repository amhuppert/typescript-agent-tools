//! Computed public definitions share Part V runtime key semantics.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::Direction;

#[test]
fn entity_key_definition_transfers_payload() {
    let fixture = support::module_project(&[(
        "app.ts",
        "function payload() {}\nconst key = 'item';\nconst box = {[key]: payload};\nconst result = box.item;\n",
    )]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        result
            .results
            .iter()
            .any(|r| r.site.kind == "function" && r.site.location.start.line == 1),
        "missing payload transfer: {result:?}"
    );
}

fn payloads(result: &typescript_parser::value_flow::ValueFlowResult) -> Vec<usize> {
    result
        .results
        .iter()
        .filter(|r| r.site.kind == "function")
        .map(|r| r.site.location.start.line)
        .collect()
}

#[test]
fn computed_fields_methods_and_descriptors_transfer_on_actual_receivers() {
    for (setup, read) in [
        (
            "const box = { [key]() { return this.value; }, value: payload };",
            "box.item()",
        ),
        (
            "const box = { get [key]() { return this.value; }, value: payload };",
            "box.item",
        ),
        (
            "const box = { set [key](v: any) { this.value = v; } }; box.item = payload;",
            "box.value",
        ),
        (
            "class Box { [key] = payload; } const box = new Box();",
            "box.item",
        ),
        ("class Box { static [key] = payload; }", "Box.item"),
        (
            "class Box { accessor [key] = payload; } const box = new Box();",
            "box.item",
        ),
        (
            "class Base { [key]() { return this.value; } } class Box extends Base { value = payload; } const box = new Box();",
            "box.item()",
        ),
        (
            "const replacement = {}; class Base { constructor() { return replacement; } } class Box extends Base { [key] = payload; } new Box();",
            "replacement.item",
        ),
    ] {
        let text = format!(
            "function payload() {{}}\nconst key = 'item';\n{setup}\nconst result = {read};\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(payloads(&result), [1], "{text}: {result:?}");
    }
    // V4p-1, dropped: an accessor under a computed key is installed when the
    // key is resolved, while solving; a read that visited its owner before
    // that does not run again (removed under the charter's removal rule,
    // `docs/flow-design.md`, Part V).
    let text = "function payload() {}\nconst key = 'item';\nclass Box { static accessor [key] = payload; }\nconst result = Box.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(payloads(&result), [0; 0], "{text}: {result:?}");
}

#[test]
fn dynamic_descriptors_do_not_become_data_and_late_definitions_wake_reads() {
    for key in ["true", "('item')", "keyOf()"] {
        for (setup, late_accessor) in [
            (
                "const box = { get [key]() { return this.value; }, value: payload };",
                true,
            ),
            (
                "class Box { accessor [key] = payload; } const box = new Box();",
                true,
            ),
            (
                "const box = { set [key](v: any) { this.value = v; } }; box.item = payload;",
                false,
            ),
        ] {
            let text = format!(
                "function payload() {{}}\nfunction keyOf() {{ return 'item'; }}\nconst key = {key};\n{setup}\nconst result = box.item;\n"
            );
            let fixture = support::module_project(&[("app.ts", &text)]);
            let result = selected(&fixture.load(), named("result"), Direction::Sources);
            // V4p-1, dropped: a getter whose computed key is resolved while
            // solving, after the read visited its owner (removed under the
            // charter's removal rule). A key `true` makes it the owner's arbitrary-key descriptor
            // before the read runs; the setter's store reaches it as before.
            let expected: &[usize] = if late_accessor && key != "true" {
                &[]
            } else {
                &[1]
            };
            assert_eq!(payloads(&result), expected, "{text}: {result:?}");
        }
    }
    let text = "function payload() {}\nfunction keyOf() { return 'item'; }\nconst replacement = {};\nconst result = replacement.item;\nclass Base { constructor() { return replacement; } }\nconst key = keyOf();\nclass Box extends Base { [key] = payload; }\nnew Box();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    assert_eq!(
        payloads(&selected(
            &fixture.load(),
            named("result"),
            Direction::Sources
        )),
        [1]
    );
}

#[test]
fn computed_brackets_project_later_alias_writes_and_interior_selects_key() {
    let text = "function payload() {}\nfunction later() {}\nconst key = 'item';\nconst box = {[key]: payload};\nbox.item = later;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for token in ["[", "]"] {
        let result = selected(
            &project,
            rows::at(&fixture, "app.ts", text, "[key]", token),
            Direction::Sources,
        );
        assert_eq!(payloads(&result), [1, 2], "{result:?}");
        assert_eq!(result.root.key.as_deref(), Some("item"));
        assert_eq!(result.root.owner.as_ref().unwrap().kind, "object_literal");
    }
    let result = selected(
        &project,
        rows::at(&fixture, "app.ts", text, "[key]", "key"),
        Direction::Sources,
    );
    assert!(payloads(&result).is_empty());
    assert_eq!(result.results[0].site.kind, "literal");
}

#[test]
fn exact_special_names_normalize_without_losing_identity() {
    for (key, access) in [
        ("0x10", "16"),
        ("'01'", "'01'"),
        ("''", "''"),
        ("'*'", "'*'"),
        ("'💡'", "'💡'"),
        ("'\\u0069tem'", "'item'"),
        ("'__proto__'", "'__proto__'"),
        ("'constructor'", "'constructor'"),
        ("'Case'", "'Case'"),
    ] {
        for definition in ["[key]".to_owned(), format!("[{key}]")] {
            let text = format!(
                "function payload() {{}}\nconst key = {key};\nconst box = {{{definition}: payload}};\nconst result = box[{access}];\n"
            );
            let fixture = support::module_project(&[("app.ts", &text)]);
            let project = fixture.load();
            let result = selected(&project, named("result"), Direction::Sources);
            assert_eq!(payloads(&result), [1], "{text}: {result:?}");
            let sinks = selected(&project, named("payload"), Direction::Sinks);
            assert!(
                sinks.results.iter().any(|r| r.site.kind == "field"
                    && r.site
                        .owner
                        .as_ref()
                        .is_some_and(|o| o.kind == "object_literal")),
                "{sinks:?}"
            );
        }
    }
}

#[test]
fn late_and_widening_keys_keep_old_transfers_and_unknown_witnesses() {
    let text = "function payload() {}\nfunction later() { return 'other'; }\nlet key = 'item';\nconst box = {[key]: payload};\nconst exact = box.item;\nconst result = box.other;\nkey = later();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["exact", "result"] {
        assert_eq!(
            payloads(&selected(&project, named(name), Direction::Sources)),
            [1]
        );
    }
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    let unknown = sinks
        .results
        .iter()
        .find(|r| r.site.role.as_deref() == Some("unknown_key"))
        .expect("unknown data destination");
    assert_eq!(unknown.site.key, None);
    assert_eq!(unknown.site.owner.as_ref().unwrap().kind, "object_literal");
    assert!(
        unknown
            .path
            .iter()
            .any(|s| s.step == "unknown_key_store" && s.key.is_none())
    );
    let root = selected(
        &project,
        rows::at(&fixture, "app.ts", text, "[key]", "["),
        Direction::Sources,
    );
    assert_eq!(root.root.role.as_deref(), Some("unknown_key"));
    assert_eq!(root.root.key, None);
    assert_eq!(payloads(&root), [1]);
}

#[test]
fn colliding_computed_descriptors_retain_candidates_and_explicit_uncertainty() {
    for members in [
        "get [key]() { return first; }, get [other]() { return second; }",
        "get [key]() { return first; }, [other]: second",
        "[key]: first, get [other]() { return second; }",
    ] {
        let text = format!(
            "function first() {{}}\nfunction second() {{}}\nconst key = 0x10; const other = '16';\nconst box = {{{members}}};\nconst result = box[16];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(payloads(&result), [1, 2], "{result:?}");
        assert!(
            result.coverage.unknowns.iter().any(
                |u| u.reason == "unsupported_semantic_form" && u.message.contains("descriptor")
            ),
            "collision silently complete: {result:?}"
        );
    }
}

#[test]
fn unrepresentable_keys_keep_conservative_transfers_and_conversion_boundaries() {
    for key in ["'\\uD800'", "key"] {
        let text = format!(
            "function payload() {{}}\nconst key = '\\uD800';\nconst box = {{[{key}]: payload}};\nconst result = box.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("result"), Direction::Sources);
        assert_eq!(payloads(&result), [1], "{result:?}");
        // V4b-2 (row 27): the key is dynamic, and its unknown exchanges with
        // the definition's value only, which the read does not receive.
        assert_eq!(
            result.outcome,
            typescript_parser::value_flow::Outcome::Complete,
            "{result:?}"
        );
        let result = selected(&project, named("payload"), Direction::Sinks);
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unrepresentable_identity"),
            "{result:?}"
        );
    }
    for key in ["{}", "/x/", "external"] {
        let text = format!(
            "function payload() {{}}\ndeclare const external: any;\nconst key = {key};\nconst box = {{[key]: payload}};\nconst result = box.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(payloads(&result), [1]);
        // The key's external conversion hooks and an external key reach no
        // read of the box (V4a2, R8): the dynamic definition keeps its
        // payload, complete.
        assert_eq!(
            result.outcome,
            typescript_parser::value_flow::Outcome::Complete,
            "{result:?}"
        );
    }
}

#[test]
fn computed_auto_backing_stays_hidden_on_replacement_receivers() {
    let text = "function payload() {}\nconst key = true;\nconst replacement = {};\nclass Base { constructor() { return replacement; } }\nclass Box extends Base { accessor [key] = payload; }\nnew Box();\nconst result = replacement[key];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        payloads(&result).is_empty(),
        "backing leaked into public keys: {result:?}"
    );
}

#[test]
fn computed_auto_declarations_and_setter_only_projections_create_no_execution() {
    let text = "function payload() {}\nconst key = 'item';\nclass Unused { accessor [key] = payload; }\nconst box = {set [key](v: any) { this.value = v; }};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for context in ["accessor [key]", "set [key]"] {
        let result = selected(
            &project,
            rows::at(&fixture, "app.ts", text, context, "["),
            Direction::Sources,
        );
        assert!(payloads(&result).is_empty(), "{result:?}");
        assert_eq!(
            result.outcome,
            typescript_parser::value_flow::Outcome::Complete,
            "selection invented uncertainty: {result:?}"
        );
    }
}

#[test]
fn external_auto_key_keeps_backing_transfer_and_external_boundary() {
    let text = "function payload() {}\ndeclare const key: any;\nclass Box { accessor [key] = payload; }\nconst box = new Box();\nconst result = box.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(payloads(&result), [1], "{result:?}");
    // An external key reaches no read of the instance (V4a2, R8).
    assert_eq!(
        result.outcome,
        typescript_parser::value_flow::Outcome::Complete
    );
}

#[test]
fn field_emit_options_keep_define_versus_set_and_lexical_this() {
    for target in ["ES2022", "ES2015"] {
        for define in [true, false] {
            let text = "function payload() {}\nconst key = 'item';\nclass Base { set item(v: any) { this.received = v; } }\nclass Box extends Base { [key] = payload; erased: any; declare [key]: any; }\nconst box = new Box();\nconst result = box.item;\nconst received = box.received;\n";
            let config = format!(
                r#"{{"compilerOptions":{{"noLib":true,"target":"{target}","useDefineForClassFields":{define}}},"files":["app.ts"]}}"#
            );
            let fixture = support::module_project(&[("app.ts", text), ("tsconfig.json", &config)]);
            let project = fixture.load();
            assert_eq!(
                payloads(&selected(&project, named("result"), Direction::Sources)),
                if define { vec![1] } else { vec![] },
                "{target} {define}"
            );
            assert_eq!(
                payloads(&selected(&project, named("received"), Direction::Sources)),
                if define { vec![] } else { vec![1] },
                "{target} {define}"
            );
        }
    }
    let text = "function payload() {}\nclass Factory { static key = 'item'; static make() { return class { [this.key] = payload; value = this.item; }; } }\nconst Box = Factory.make();\nconst box = new Box();\nconst result = box.value;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    assert_eq!(
        payloads(&selected(
            &fixture.load(),
            named("result"),
            Direction::Sources
        )),
        [1]
    );
}

#[test]
fn computed_sources_sinks_and_returns_match_direct_and_service() {
    use support::service::Service;
    use typescript_parser::types::TypeQuery;
    let text = "function payload() {}\nconst key = 'item';\nclass Box { [key]() { return this.value; } value = payload; }\nconst box = new Box();\nconst result = box.item();\n";
    let service = Service::modules(&[("app.ts", text)]);
    let project = service.fixture.load();
    for query in [
        named("result"),
        named("payload"),
        rows::at(&service.fixture, "app.ts", text, "[key]", "["),
    ] {
        let (flag, value) = match &query {
            TypeQuery::Name { name, .. } => ("--name", name.clone()),
            TypeQuery::At { position, .. } => (
                "--at",
                format!("app.ts:{}:{}", position.line, position.column),
            ),
        };
        for (direction, mode) in [
            (Direction::Sources, "--sources"),
            (Direction::Sinks, "--sinks"),
        ] {
            let expected =
                serde_json::to_value(selected(&project, query.clone(), direction)).unwrap();
            let output = service.both(&["--value-flow", flag, &value, mode, "--json"]);
            let actual: serde_json::Value =
                serde_json::from_slice(&rows::delivered(&output, 0).stdout).unwrap();
            for key in ["root", "results", "coverage", "outcome"] {
                assert_eq!(actual[key], expected[key]);
            }
        }
    }
    let query = rows::at(&service.fixture, "app.ts", text, "[key]", "[");
    let answer = project
        .value_flow(rows::request(query, Direction::Sources, true))
        .unwrap();
    let typescript_parser::value_flow::ValueFlowAnswer::Selected(answer) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(payloads(&answer), [1]);
}

#[test]
fn computed_auto_widening_and_late_receiver_preserve_initialization_and_writes() {
    let text = "function payload() {}\nfunction later() {}\nfunction other() { return 'other'; }\nfunction base() { return Base; }\nclass Base { constructor() { return Box.prototype; } }\nlet key = 'item';\nclass Box extends base() { accessor [key] = payload; }\nconst before = Box.prototype.item;\nBox.prototype.item = later;\nnew Box();\nkey = other();\nconst result = Box.prototype.other;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    // V4p-1, dropped: the auto-accessor's key is resolved while solving, so
    // its getter and setter are installed after the reads and the store
    // visited the prototype, which do not run again (removed under the
    // charter's removal rule, `docs/flow-design.md`, Part V).
    // `before` keeps the later store's data, and the declaration's own
    // backing keeps the initialization's payload.
    for (name, expected) in [("before", &[2][..]), ("result", &[][..])] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(payloads(&result), expected, "{name}: {result:?}");
    }
    let result = selected(
        &project,
        rows::at(&fixture, "app.ts", text, "accessor [key]", "["),
        Direction::Sources,
    );
    assert_eq!(payloads(&result), [1], "{result:?}");
    assert_eq!(result.root.key, None);
    assert_eq!(result.root.role.as_deref(), Some("unknown_key"));
}

#[test]
fn getter_and_setter_returns_follow_existing_declaration_contract() {
    use typescript_parser::value_flow::ValueFlowAnswer;
    let text = "function payload() {}\nconst key = 'item';\nconst box = {get [key]() { return payload; }, set [key](v: any) {}, callback: payload};\nclass Box { [key] = payload; }\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let getter = rows::at(&fixture, "app.ts", text, "get [key]", "[");
    let ValueFlowAnswer::Selected(result) = project
        .value_flow(rows::request(getter, Direction::Sources, true))
        .unwrap()
    else {
        panic!("getter returns refused");
    };
    assert_eq!(payloads(&result), [1]);
    for context in ["set [key]", "class Box { [key]"] {
        let result = project
            .value_flow(rows::request(
                rows::at(&fixture, "app.ts", text, context, "["),
                Direction::Sources,
                true,
            ))
            .unwrap_err();
        assert!(
            matches!(result, typescript_parser::analysis::AnalysisError::Query(ref e) if e.kind == typescript_parser::analysis::QueryErrorKind::UnsupportedTarget),
            "{result:?}"
        );
    }
}

#[test]
fn computed_unused_legacy_field_is_not_an_uninitialized_property_access() {
    let text = "function payload() {}\nconst key = 'item';\nclass Unused { [key] = payload; }\n";
    let fixture = support::module_project(&[
        ("app.ts", text),
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"target":"ES2015","useDefineForClassFields":false},"files":["app.ts"]}"#,
        ),
    ]);
    let result = selected(
        &fixture.load(),
        rows::at(&fixture, "app.ts", text, "[key]", "["),
        Direction::Sources,
    );
    assert!(payloads(&result).is_empty());
    assert_eq!(
        result.outcome,
        typescript_parser::value_flow::Outcome::Complete,
        "{result:?}"
    );
}

#[test]
fn computed_static_prototype_definition_remains_an_explicit_boundary() {
    let text = "function payload() {}\nconst key = 'prototype';\nclass Box { static [key] = payload; }\nconst result = Box.prototype;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "unsupported_semantic_form" && u.message.contains("prototype")),
        "{result:?}"
    );
}

#[test]
fn language_created_constructor_is_replaceable_and_exact_backing_witness_survives_dynamic_read() {
    let text = "function payload() {}\nclass Box { accessor ['constructor'] = payload; accessor item = payload; }\nconst box = new Box();\nconst result = box.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(
        result.outcome,
        typescript_parser::value_flow::Outcome::Complete,
        "{result:?}"
    );
    let text = "function payload() {}\nclass Box { accessor item = payload; }\nconst box = new Box();\nconst key = true;\nconst result = box[key];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        result.results[0]
            .path
            .iter()
            .any(|s| s.step == "field_load" && s.key.as_deref() == Some("item")),
        "{result:?}"
    );
}

#[test]
fn computed_projection_retains_effect_witnesses_without_executing() {
    let text = "function payload() {}\nconst key = 'item';\nconst box = {[key]: payload};\ndeclare function external(): void; external();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(
        &fixture.load(),
        rows::at(&fixture, "app.ts", text, "[key]", "["),
        Direction::Sources,
    );
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .all(|u| u.path.iter().any(|s| s.step == "escape")),
        "{result:?}"
    );
}

#[test]
fn syntax_known_brackets_keep_runtime_descriptor_collision_candidates() {
    let text = "function first() {}\nfunction second() {}\nconst key = 'item';\nconst box = {['item']: first, get [key]() { return second; }};\nconst read = box.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(
        &fixture.load(),
        rows::at(&fixture, "app.ts", text, "['item']", "["),
        Direction::Sources,
    );
    assert_eq!(payloads(&result), [1, 2], "{result:?}");
    assert_eq!(
        result.outcome,
        typescript_parser::value_flow::Outcome::Partial
    );
}

#[test]
fn dynamic_static_definitions_retain_payload_and_nonconfigurable_key_uncertainty() {
    for (member, expected) in [
        ("static [key] = payload;", &[1][..]),
        // V4p-1, dropped: an auto-accessor under a computed key, installed
        // while solving after the read visited the class (removed under the
        // charter's removal rule).
        ("static accessor [key] = payload;", &[][..]),
    ] {
        let text = format!(
            "function payload() {{}}\nconst key = true;\nclass Box {{ {member} }}\nconst result = Box.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(payloads(&result), expected, "{member}");
        assert!(result.coverage.unknowns.iter().any(|u| u.reason == "unsupported_semantic_form" && u.message.contains("prototype")), "{result:?}");
    }
}

#[test]
fn dynamic_declaration_text_names_the_unknown_field_once() {
    let text = "function payload() {}\nconst key = true;\nconst box = {[key]: payload};\n";
    let service = support::service::Service::modules(&[("app.ts", text)]);
    let output = service.both(&["--value-flow", "--at", "app.ts:3:14", "--sources"]);
    let output = String::from_utf8(rows::delivered(&output, 0).stdout).unwrap();
    assert!(
        output.starts_with("value-flow sources of field unknown_key of object_literal"),
        "{output}"
    );
}

#[test]
fn computed_numeric_fields_on_array_replacements_use_elements_storage() {
    for key in ["0x10", "true"] {
        let text = format!(
            "function payload() {{}}\nconst replacement: any = [];\nclass Base {{ constructor() {{ return replacement; }} }}\nconst key = {key};\nclass Box extends Base {{ [key] = payload; }}\nnew Box();\nconst result = replacement[16];\nfunction receive(v: any) {{ const received = v; }}\nreceive(...replacement);\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for name in ["result", "received"] {
            let result = selected(&project, named(name), Direction::Sources);
            assert_eq!(payloads(&result), [1], "{key} {name}: {result:?}");
        }
        let sinks = selected(&project, named("payload"), Direction::Sinks);
        assert!(
            sinks.results.iter().any(|r| r.site.kind == "elements"
                && r.site
                    .owner
                    .as_ref()
                    .is_some_and(|o| o.kind == "array_literal")),
            "{sinks:?}"
        );
    }
}

/// T30-2 review: an uninitialized legacy declaration under a numeric key
/// only projects its storage; nothing else names the key. On an array
/// replacement receiver the projection is the array's shared elements slot,
/// which the literal's element already reached, however the key's text was
/// (or was never) interned.
#[test]
fn uninitialized_numeric_declaration_projects_array_replacement_elements() {
    let text = "class Base {\n    constructor() { return [,,42]; }\n}\nclass Derived extends Base {\n    \"2\"?: number;\n}\nnew Derived();\n";
    let fixture = support::module_project(&[
        ("app.ts", text),
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"target":"ES2021","useDefineForClassFields":false},"files":["app.ts"]}"#,
        ),
    ]);
    let project = fixture.load();
    let declaration = || rows::at(&fixture, "app.ts", text, "\"2\"?", "\"2\"");
    let at = |r: &typescript_parser::value_flow::Relationship| {
        (r.site.location.start.line, r.site.location.start.column)
    };
    let sources = selected(&project, declaration(), Direction::Sources);
    assert_eq!(
        sources.outcome,
        typescript_parser::value_flow::Outcome::Complete,
        "{sources:?}"
    );
    assert_eq!(sources.root.kind, "field", "{sources:?}");
    assert!(sources.coverage.unknowns.is_empty(), "{sources:?}");
    assert_eq!(sources.results.len(), 1, "{sources:?}");
    let literal = &sources.results[0];
    assert_eq!(
        (literal.site.kind.as_str(), at(literal)),
        ("literal", (2, 31))
    );
    assert!(
        literal.path.iter().any(|s| s.step == "elements_store"),
        "{sources:?}"
    );
    let sinks = selected(&project, declaration(), Direction::Sinks);
    assert_eq!(
        sinks.outcome,
        typescript_parser::value_flow::Outcome::Complete,
        "{sinks:?}"
    );
    assert!(sinks.coverage.unknowns.is_empty(), "{sinks:?}");
    assert_eq!(sinks.results.len(), 1, "{sinks:?}");
    let elements = &sinks.results[0];
    assert_eq!(
        (elements.site.kind.as_str(), at(elements)),
        ("elements", (2, 28))
    );
    assert_eq!(
        elements.site.owner.as_ref().map(|o| o.kind.as_str()),
        Some("array_literal"),
        "{sinks:?}"
    );
}

#[test]
fn definitions_on_language_nonconfigurable_properties_keep_explicit_boundaries() {
    for (replacement, key) in [
        ("[]", "'length'"),
        ("function target() {}", "'prototype'"),
        ("function target() {}", "'caller'"),
        ("[]", "true"),
    ] {
        // V4b (row 28): the definition's unknown is exchanged with the
        // `(replacement, key)` field only, which a read of that key reaches.
        let text = format!(
            "function payload() {{}}\nconst replacement = {replacement};\nclass Base {{ constructor() {{ return replacement; }} }}\nconst key = {key};\nclass Box extends Base {{ [key] = payload; }}\nconst result = (new Box() as any)[key];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        // An array's `length` read is the computed length, which never reads
        // the field: the rejected definition reaches no read.
        assert_eq!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"
                    && u.message.contains("nonconfigurable")),
            key != "'length'",
            "{replacement} {key}: {result:?}"
        );
    }
}

fn instance_projection_cases() -> Vec<(String, &'static str, bool)> {
    let mut cases = Vec::new();
    for key in [
        "const key = 'item';",
        "const key = true;",
        "let key = 'item'; key = 'other';",
    ] {
        for member in ["[key] = payload;", "accessor [key] = payload;"] {
            for (base, owner) in [("", "instance"), ("extends Base", "object_literal")] {
                cases.push((format!("function payload() {{}}\n{key}\nconst replacement = {{}};\nclass Base {{ constructor() {{ return replacement; }} }}\nclass Box {base} {{ {member} }}\nnew Box();\n"), owner, key == "const key = 'item';"));
            }
        }
    }
    cases
}

#[test]
fn computed_instance_brackets_are_ownerless_aggregate_roots() {
    for (text, _, exact) in instance_projection_cases() {
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for bracket in ["[", "]"] {
            for direction in [Direction::Sources, Direction::Sinks] {
                let result = selected(
                    &project,
                    rows::at(&fixture, "app.ts", &text, "[key]", bracket),
                    direction,
                );
                assert_eq!(result.root.kind, "field");
                assert_eq!(
                    result.outcome,
                    typescript_parser::value_flow::Outcome::Complete
                );
                assert!(
                    result.root.owner.is_none(),
                    "aggregate invents owner: {text} {result:?}"
                );
                assert_eq!(result.root.key.as_deref(), exact.then_some("item"));
                assert_eq!(
                    result.root.role.as_deref(),
                    (!exact).then_some("unknown_key")
                );
                if direction == Direction::Sources {
                    assert_eq!(payloads(&result), [1], "{text} {result:?}");
                }
            }
        }
    }
}

#[test]
fn computed_instance_bracket_sinks_include_initialized_concrete_fields_without_reads() {
    for (text, owner, exact) in instance_projection_cases() {
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for bracket in ["[", "]"] {
            let result = selected(
                &project,
                rows::at(&fixture, "app.ts", &text, "[key]", bracket),
                Direction::Sinks,
            );
            assert!(
                result.results.iter().any(|r| r.site.kind == "field"
                    && r.site.owner.as_ref().is_some_and(|o| o.kind == owner
                        && o.location.start.line == if owner == "instance" { 6 } else { 3 })
                    && (!exact || r.site.key.as_deref() == Some("item"))
                    && (!text.contains("const key = true;")
                        || r.site.key.is_none() && r.site.role.as_deref() == Some("unknown_key"))),
                "missing concrete initialized destination: {text} {result:?}"
            );
        }
    }
}

#[test]
fn computed_instance_projection_matches_direct_and_service() {
    let cases = instance_projection_cases();
    for index in [0, 3, 7] {
        let text = &cases[index].0;
        let service = support::service::Service::modules(&[("app.ts", text)]);
        let project = service.fixture.load();
        for bracket in ["[", "]"] {
            let query = rows::at(&service.fixture, "app.ts", text, "[key]", bracket);
            let typescript_parser::types::TypeQuery::At { position, .. } = &query else {
                unreachable!()
            };
            let at = format!("app.ts:{}:{}", position.line, position.column);
            for (direction, flag) in [
                (Direction::Sources, "--sources"),
                (Direction::Sinks, "--sinks"),
            ] {
                let expected =
                    serde_json::to_value(selected(&project, query.clone(), direction)).unwrap();
                let output = service.both(&["--value-flow", "--at", &at, flag, "--json"]);
                let actual: serde_json::Value =
                    serde_json::from_slice(&rows::delivered(&output, 0).stdout).unwrap();
                for key in ["root", "results", "coverage", "outcome"] {
                    assert_eq!(actual[key], expected[key]);
                }
            }
        }
    }
}
