//! Primitive ToObject reads use wrapper termini and computed string own values.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::Direction;

fn fixture(text: &str) -> support::Fixture {
    support::module_project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#,
        ),
        ("app.ts", text),
    ])
}

#[test]
fn known_string_own_value_is_computed() {
    let f = fixture("const input = 'abc'; const result = input.length;");
    let answer = selected(&f.load(), named("result"), Direction::Sources);
    assert!(
        answer.coverage.unknowns.is_empty(),
        "wrong primitive boundary: {answer:?}"
    );
    assert_eq!(
        answer.results.len(),
        1,
        "missing computed own value: {answer:?}"
    );
    assert_eq!(answer.results[0].site.kind, "computed");
}

#[test]
fn exact_wrapper_members_absent_names_and_symbol_identity() {
    for (receiver, member) in [
        ("'abc'", "'charAt'"),
        ("42", "'toFixed'"),
        ("true", "'valueOf'"),
        ("1n", "'toLocaleString'"),
        ("Symbol.iterator", "'description'"),
        ("'abc'", "Symbol.iterator"),
        ("1n", "Symbol.toStringTag"),
        ("Symbol.iterator", "Symbol.toPrimitive"),
        ("Symbol.iterator", "Symbol.toStringTag"),
    ] {
        for key in [
            member,
            "'hasOwnProperty'",
            "'__proto__'",
            "'absent'",
            "'Symbol.iterator'",
            "Symbol.match",
        ] {
            let f = fixture(&format!(
                "const input = {receiver}; const result = input[{key}];"
            ));
            let answer = selected(&f.load(), named("result"), Direction::Sources);
            assert!(answer.results.is_empty(), "{receiver}[{key}]: {answer:?}");
            let external = [member, "'hasOwnProperty'", "'__proto__'"].contains(&key);
            assert_eq!(
                !answer.coverage.unknowns.is_empty(),
                external,
                "{receiver}[{key}]: {answer:?}"
            );
            assert!(
                answer
                    .coverage
                    .unknowns
                    .iter()
                    .all(|u| u.reason == "external_code"),
                "{answer:?}"
            );
        }
    }
}

#[test]
fn string_index_rules_use_decoded_utf16_and_numeric_key_spelling() {
    for (literal, length) in [
        ("'abc'", 3),
        ("''", 0),
        ("'😀'", 2),
        ("'\\uD800'", 1),
        ("'\\uD83D\\uDE00'", 2),
        ("'a\\n'", 2),
        ("`a\r\nb`", 3),
        ("'é'", 2),
    ] {
        for key in [
            "'length'",
            "0",
            "-0",
            "0x1",
            "1e0",
            "1.0",
            "'0'",
            "'1'",
            "'2'",
            "'3'",
            "'-0'",
            "'-1'",
            "'1.5'",
            "'01'",
            "'1e0'",
            "'+1'",
            "' 1'",
            "'NaN'",
            "'Infinity'",
            "'4294967295'",
            "Symbol.iterator",
        ] {
            let own = key == "'length'"
                || key == "-0"
                || match key {
                    "0" | "-0" | "'0'" => length > 0,
                    "0x1" | "1e0" | "1.0" | "'1'" => length > 1,
                    "'2'" => length > 2,
                    "'3'" => length > 3,
                    _ => false,
                };
            let f = fixture(&format!(
                "const input = {literal}; const result = input[{key}];"
            ));
            let p = f.load();
            let answer = selected(&p, named("result"), Direction::Sources);
            assert_eq!(
                answer.results.len(),
                usize::from(own),
                "{literal}[{key}]: {answer:?}"
            );
            assert!(
                answer.results.iter().all(|r| r.site.kind == "computed"),
                "{answer:?}"
            );
            assert_eq!(
                !answer.coverage.unknowns.is_empty(),
                (key == "Symbol.iterator" || key == "-0"),
                "{literal}[{key}]: {answer:?}"
            );
            assert_eq!(answer, selected(&p, named("result"), Direction::Sources));
        }
    }
}

#[test]
fn nullish_and_unknown_receivers_remain_located_boundaries() {
    for receiver in ["null", "undefined", "void 0", "external"] {
        for key in ["'length'", "'absent'", "dynamic"] {
            let f = fixture(&format!(
                "declare const external: any; declare const dynamic: any; const input = {receiver}; const alias = input; const result = alias[{key}];"
            ));
            let answer = selected(&f.load(), named("result"), Direction::Sources);
            assert!(answer.results.is_empty(), "{receiver}: {answer:?}");
            // V4b (row 9): a read of `null` or `void 0` throws a runtime
            // TypeError and has no unknown; the external `undefined` binding
            // and an external value keep their read's unknown.
            if receiver == "external" || receiver == "undefined" {
                assert!(
                    answer
                        .coverage
                        .unknowns
                        .iter()
                        .any(|u| u.reason == "external_code"),
                    "{receiver}: {answer:?}"
                );
            } else {
                assert!(
                    answer.coverage.unknowns.is_empty(),
                    "{receiver} {key}: {answer:?}"
                );
            }
        }
    }
}

#[test]
fn computed_union_includes_string_own_and_all_wrapper_termini() {
    for receiver in [
        "1 + 2",
        "typeof 1",
        "Symbol.iterator === Symbol.iterator",
        "`x${1}`",
    ] {
        for (key, own, external) in [
            ("'length'", true, false),
            ("'0'", true, false),
            ("'4294967295'", true, false),
            ("'-0'", false, false),
            ("'01'", false, false),
            ("'1.5'", false, false),
            ("'9007199254740991'", false, false),
            ("'charAt'", false, true),
            ("'toFixed'", false, true),
            ("'description'", false, true),
            ("Symbol.iterator", false, true),
            ("Symbol.toPrimitive", false, true),
            ("Symbol.toStringTag", false, true),
            ("Symbol.match", false, false),
            ("'absent'", false, false),
            ("'Symbol.toPrimitive'", false, false),
        ] {
            let f = fixture(&format!(
                "const input = {receiver}; const result = input[{key}];"
            ));
            let answer = selected(&f.load(), named("result"), Direction::Sources);
            assert_eq!(
                answer.results.len(),
                usize::from(own),
                "{receiver}[{key}]: {answer:?}"
            );
            assert!(
                answer.results.iter().all(|r| r.site.kind == "computed"),
                "{answer:?}"
            );
            assert_eq!(
                !answer.coverage.unknowns.is_empty(),
                external,
                "{receiver}[{key}]: {answer:?}"
            );
            assert!(
                answer
                    .coverage
                    .unknowns
                    .iter()
                    .all(|u| u.reason == "external_code"),
                "{answer:?}"
            );
        }
    }
}

#[test]
fn singleton_aliases_dynamic_keys_and_late_mixed_receivers() {
    for (declaration, key, own, external) in [
        ("const key = 'length';", "key", true, false),
        ("const key = 1; const alias = key;", "alias", true, false),
        ("const box = {key: 'length'};", "box.key", true, false),
        (
            "const key = Symbol.iterator; const alias = key;",
            "alias",
            false,
            true,
        ),
        ("let key = 'length'; key = 'absent';", "key", true, true),
        ("const key = 0 + 1;", "key", true, true),
        ("function key() {return 'absent';}", "key()", true, true),
    ] {
        let f = fixture(&format!(
            "{declaration} const input = 'abc'; const result = input[{key}];"
        ));
        let answer = selected(&f.load(), named("result"), Direction::Sources);
        assert_eq!(
            answer.results.len(),
            usize::from(own),
            "{declaration}: {answer:?}"
        );
        assert_eq!(
            !answer.coverage.unknowns.is_empty(),
            external,
            "{declaration}: {answer:?}"
        );
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .all(|u| u.reason == "external_code"),
            "{answer:?}"
        );
    }
    let text = "function payload() {}\nlet input: any; const result = input.length; input = 'abc'; input = {length: payload};";
    let f = fixture(text);
    let p = f.load();
    let answer = selected(&p, named("result"), Direction::Sources);
    assert_eq!(answer.results.len(), 2, "{answer:?}");
    assert!(answer.results.iter().any(|r| r.site.kind == "computed"));
    assert!(answer.results.iter().any(|r| r.site.kind == "function"));
    assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
    assert_eq!(answer, selected(&p, named("result"), Direction::Sources));
    let sinks = selected(&p, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("result")),
        "{sinks:?}"
    );
}

#[test]
fn builtin_calls_escape_payloads_callbacks_and_return_unknowns() {
    let f = fixture(
        "function payload() {}\nfunction callback(value) {const got = value; const receiver = this;}\nconst input = 'abc'; const result = input.replace(payload, callback);\n",
    );
    let p = f.load();
    for name in ["result", "got", "receiver"] {
        let answer = selected(&p, named(name), Direction::Sources);
        assert!(answer.results.is_empty(), "{name}: {answer:?}");
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{answer:?}"
        );
        assert!(
            !answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{answer:?}"
        );
    }
    for name in ["payload", "callback", "input"] {
        let answer = selected(&p, named(name), Direction::Sinks);
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code" && u.location.start.line == 3),
            "{answer:?}"
        );
    }
}

#[test]
fn primitive_writes_retain_explicit_effects() {
    for receiver in ["'abc'", "42", "true", "1n", "Symbol.iterator", "1 + 2"] {
        let f = fixture(&format!(
            "function payload() {{}} const input = {receiver}; input.item = payload; const result = input.item;"
        ));
        let answer = selected(&f.load(), named("payload"), Direction::Sinks);
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{receiver}: {answer:?}"
        );
    }
}

#[test]
fn computed_own_witnesses_source_selection_and_library_direct_service_parity() {
    let text = "const input = '😀';\nconst own = input[1];\nconst external = input.charAt;\nconst absent = input.missing;\n";
    let service = support::service::Service::modules(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#,
        ),
        ("app.ts", text),
    ]);
    let p = service.fixture.load();
    for (name, direction, flag, exit) in [
        ("own", Direction::Sources, "--sources", 0),
        ("external", Direction::Sources, "--sources", 1),
        ("absent", Direction::Sources, "--sources", 0),
        ("input", Direction::Sinks, "--sinks", 0),
    ] {
        let output = rows::delivered(
            &service.both(&["--value-flow", "--name", name, flag, "--json"]),
            exit,
        );
        let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let answer = selected(&p, named(name), direction);
        let library = serde_json::to_value(&answer).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(document[member], library[member], "{name}: {member}");
        }
        if name == "own" {
            assert_eq!(
                rows::spelled(&service.fixture, &answer.results[0].site.location),
                "app.ts:2 input[1]"
            );
            assert_eq!(
                rows::steps(&service.fixture, &answer.results[0].path),
                serde_json::json!([["initialize", "app.ts:2 own = input[1]"]])
            );
        }
    }
    let query = rows::at(&service.fixture, "app.ts", text, "input[1]", "]");
    let answer = selected(&p, query.clone(), Direction::Sources);
    assert_eq!(answer.results.len(), 1, "{answer:?}");
    assert_eq!(answer.results[0].site.kind, "computed");
    assert_eq!(answer, selected(&p, query, Direction::Sources));
}

#[test]
fn dynamic_primitive_reads_and_late_unsupported_candidates_keep_each_outcome() {
    for (receiver, own) in [
        ("'abc'", true),
        ("42", false),
        ("true", false),
        ("1n", false),
        ("Symbol.iterator", false),
        ("1 + 2", true),
    ] {
        let f = fixture(&format!(
            "let key = 'absent'; key = 'other'; const input = {receiver}; const result = input[key];"
        ));
        let answer = selected(&f.load(), named("result"), Direction::Sources);
        assert_eq!(answer.results.len(), usize::from(own), "{answer:?}");
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{answer:?}"
        );
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .all(|u| u.reason != "unsupported_semantic_form"),
            "{answer:?}"
        );
    }
    for late in ["null", "void 0"] {
        let f = fixture(&format!(
            "let input: any = 'abc'; const result = input.length; input = {late};"
        ));
        // V4b (row 9): the late nullish value throws and adds no unknown.
        let answer = selected(&f.load(), named("result"), Direction::Sources);
        assert_eq!(answer.results.len(), 1, "{answer:?}");
        assert_eq!(answer.results[0].site.kind, "computed");
        assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
    }
    let f = fixture("const input = 'abc'; const result = input['\\uD800'];");
    let answer = selected(&f.load(), named("result"), Direction::Sources);
    assert_eq!(answer.results.len(), 1, "{answer:?}");
    assert_eq!(answer.results[0].site.kind, "computed");
    for reason in ["unrepresentable_identity", "external_code"] {
        assert!(
            answer.coverage.unknowns.iter().any(|u| u.reason == reason),
            "{answer:?}"
        );
    }
}

#[test]
fn implicit_instanceof_still_requires_an_object_but_explicit_reads_can_box() {
    for receiver in ["1", "'x'", "true", "1n", "Symbol.iterator", "1 + 2"] {
        let f = fixture(&format!(
            "function payload() {{}} const rhs = {receiver}; const result = payload instanceof rhs;"
        ));
        let answer = selected(&f.load(), named("payload"), Direction::Sinks);
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "missing InstanceofOperator receiver boundary: {receiver}: {answer:?}"
        );
        let f = fixture(&format!(
            "const rhs = {receiver}; const result = rhs[Symbol.hasInstance];"
        ));
        let answer = selected(&f.load(), named("result"), Direction::Sources);
        assert!(answer.results.is_empty(), "{answer:?}");
        assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
    }
}
