//! Implicit conversion calls preserve payload identity through ordinary calls.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::{Direction, Outcome};

const LIB: &str = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#;
fn fixture(text: &str) -> support::Fixture {
    support::module_project(&[("tsconfig.json", LIB), ("app.ts", text)])
}

#[test]
fn conversion_dispatch_transfers_actual_receiver_payload() {
    let f = fixture(
        "function payload() {}\nlet got;\nconst operand = {payload, valueOf() { got = this.payload; return 1; }};\nconst result = +operand;\n",
    );
    let project = f.load();
    let answer = selected(&project, named("got"), Direction::Sources);
    assert!(
        answer
            .results
            .iter()
            .any(|r| r.site.kind == "function" && r.site.location.start.line == 1),
        "missing conversion payload: {answer:?}"
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("got")),
        "{sinks:?}"
    );
}

fn functions(answer: &typescript_parser::value_flow::ValueFlowResult) -> Vec<usize> {
    answer
        .results
        .iter()
        .filter(|r| r.site.kind == "function")
        .map(|r| r.site.location.start.line)
        .collect()
}
fn payload_program(expression: &str) -> String {
    format!(
        "function payload() {{}}\nlet got;\nconst operand: any = {{payload, valueOf() {{ got = this.payload; return 1; }}}};\nconst result = {expression};\n"
    )
}

#[test]
fn each_selected_operator_dispatches_and_keeps_a_computed_result() {
    for expression in [
        "`${operand}`",
        "`${1}${operand}${2}`",
        "+operand",
        "-operand",
        "~operand",
        "operand + 1",
        "1 + operand",
        "operand - 1",
        "operand * 1",
        "operand ** 1",
        "operand / 1",
        "operand % 1",
        "operand & 1",
        "operand | 1",
        "operand ^ 1",
        "operand << 1",
        "operand >> 1",
        "operand >>> 1",
        "operand < 1",
        "operand <= 1",
        "operand > 1",
        "operand >= 1",
        "operand == 1",
        "1 != operand",
        "operand in {}",
    ] {
        let f = fixture(&payload_program(expression));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert_eq!(functions(&got), [1], "{expression}: {got:?}");
        let result = selected(&p, named("result"), Direction::Sources);
        assert_eq!(result.results.len(), 1, "{expression}: {result:?}");
        assert_eq!(
            result.results[0].site.kind, "computed",
            "{expression}: {result:?}"
        );
        assert!(
            !got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{expression}: {got:?}"
        );
        assert!(
            got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "built-in terminus: {got:?}"
        );
    }
}

#[test]
fn all_three_distinct_hooks_get_receiver_and_only_to_primitive_gets_hint() {
    let f = fixture(concat!(
        "function first() {}\nfunction second() {}\nfunction third() {}\n",
        "const operand = {a: first, b: second, c: third,\n",
        " [Symbol.toPrimitive](hint: any, extra: any) { const primitiveThis = this; const hintGot = hint; const extraGot = extra; const primitivePayload = this.a; return first; },\n",
        " valueOf(arg: any) { const valueThis = this; const valueArg = arg; const valuePayload = this.b; return second; },\n",
        " toString(arg: any) { const stringThis = this; const stringArg = arg; const stringPayload = this.c; return third; }};\n",
        "const result = +operand;\n"
    ));
    let p = f.load();
    for (name, line) in [
        ("primitivePayload", 1),
        ("valuePayload", 2),
        ("stringPayload", 3),
    ] {
        let got = selected(&p, named(name), Direction::Sources);
        assert_eq!(functions(&got), [line], "{name}: {got:?}");
    }
    for name in ["primitiveThis", "valueThis", "stringThis"] {
        let got = selected(&p, named(name), Direction::Sources);
        assert_eq!(got.results.len(), 1, "{got:?}");
        assert_eq!(got.results[0].site.kind, "object_literal");
        assert_eq!(got.results[0].site.location.start.line, 4);
        assert!(got.results[0].path.iter().any(|s| s.step == "receiver"));
    }
    let hint = selected(&p, named("hintGot"), Direction::Sources);
    assert_eq!(hint.results.len(), 1, "{hint:?}");
    assert_eq!(hint.results[0].site.kind, "computed");
    assert_eq!(hint.results[0].site.location.start.line, 8);
    assert!(
        hint.results[0]
            .path
            .iter()
            .any(|s| s.step == "argument" && s.index == Some(1))
    );
    for name in ["extraGot", "valueArg", "stringArg"] {
        let got = selected(&p, named(name), Direction::Sources);
        assert!(got.results.is_empty(), "{name}: {got:?}");
    }
    let result = selected(&p, named("result"), Direction::Sources);
    assert_eq!(result.results.len(), 1, "{result:?}");
    assert_eq!(result.results[0].site.kind, "computed");
}

#[test]
fn equality_gate_handles_both_directions_and_late_enabling_values() {
    for opposite in [
        "1",
        "'text'",
        "true",
        "1n",
        "Symbol.iterator",
        "1 + 2",
        "outside",
    ] {
        for expression in ["operand == other", "other != operand"] {
            let f = fixture(&format!(
                "{}\ndeclare const outside: any; let other: any; other = {{}}; other = null; function later() {{ return {opposite}; }} other = later();",
                payload_program(expression)
            ));
            let got = selected(&f.load(), named("got"), Direction::Sources);
            assert_eq!(functions(&got), [1], "{expression}/{opposite}: {got:?}");
        }
    }
    for opposite in ["{}", "null", "(() => {})", "[]", "/x/", "new class {}()"] {
        for expression in ["operand == other", "other != operand"] {
            let f = fixture(&format!(
                "{}\nlet other = {opposite};",
                payload_program(expression)
            ));
            let got = selected(&f.load(), named("got"), Direction::Sources);
            assert!(got.results.is_empty(), "{expression}/{opposite}: {got:?}");
        }
    }
    let f = fixture(&format!(
        "{}\nlet other;",
        payload_program("operand == other")
    ));
    let got = selected(&f.load(), named("got"), Direction::Sources);
    assert!(got.results.is_empty(), "implicit undefined: {got:?}");
    let f = fixture(
        "function payload() {}\nlet got; let operand: any; const result = operand == 1; function later() { return {payload, valueOf() { got = this.payload; return 1; }}; } operand = later();",
    );
    assert_eq!(
        functions(&selected(&f.load(), named("got"), Direction::Sources)),
        [1]
    );
}

#[test]
fn identity_boolean_and_tagged_operations_do_not_convert() {
    for expression in [
        "operand === 1",
        "1 !== operand",
        "operand || 1",
        "operand && 1",
        "operand ?? 1",
        "!operand",
        "typeof operand",
        "void operand",
        "tag`${operand}`",
    ] {
        let f = fixture(&format!(
            "{}\nfunction tag(strings: any, item: any) {{ const tagged = item; return item; }}",
            payload_program(expression)
        ));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert!(got.results.is_empty(), "{expression}: {got:?}");
        assert!(got.coverage.unknowns.is_empty(), "{expression}: {got:?}");
        if expression.starts_with("tag") {
            let tagged = selected(&p, named("tagged"), Direction::Sources);
            assert_eq!(tagged.results.len(), 1, "{tagged:?}");
            assert_eq!(tagged.results[0].site.kind, "object_literal");
        }
    }
}

#[test]
fn primitive_origins_call_nothing_but_regexp_and_external_call_out() {
    for operand in [
        "1",
        "'x'",
        "1n",
        "true",
        "false",
        "null",
        "Symbol.iterator",
        "1 + 2",
        "`plain`",
    ] {
        let f = fixture(&format!(
            "const operand = {operand}; const result = +operand;"
        ));
        let result = selected(&f.load(), named("result"), Direction::Sources);
        assert!(result.coverage.unknowns.is_empty(), "{operand}: {result:?}");
        assert_eq!(result.results.len(), 1, "{result:?}");
        assert_eq!(result.results[0].site.kind, "computed");
    }
    for operand in ["/x/", "outside"] {
        let f = fixture(&format!(
            "declare const outside: any; const operand = {operand}; const result = +operand;"
        ));
        let p = f.load();
        let result = selected(&p, named("result"), Direction::Sources);
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{operand}: {result:?}"
        );
        let sinks = selected(&p, named("operand"), Direction::Sinks);
        assert!(!sinks.coverage.unknowns.is_empty(), "{operand}: {sinks:?}");
    }
}

#[test]
fn inherited_getter_hooks_and_late_alternatives_keep_actual_receiver() {
    for expression in ["+operand", "operand == 1", "`${operand}`", "({})[operand]"] {
        let f = fixture(&format!(
            "function payload() {{}}\nclass Base {{ get valueOf() {{ const getterThis = this; return function() {{ const hookThis = this; const got = this.item; return 1; }}; }} }}\nclass Derived extends Base {{ item = payload; }}\nlet operand: any; const result = {expression}; operand = 1; operand = new Derived(); declare const outside: any; operand = outside;"
        ));
        let p = f.load();
        assert_eq!(
            functions(&selected(&p, named("got"), Direction::Sources)),
            [1]
        );
        for name in ["getterThis", "hookThis"] {
            let got = selected(&p, named(name), Direction::Sources);
            assert_eq!(got.results.len(), 1, "{expression}: {got:?}");
            assert_eq!(got.results[0].site.kind, "instance", "{got:?}");
        }
    }
}

#[test]
fn keys_dispatch_without_refining_dynamic_identity_or_losing_operand_effects() {
    for operation in [
        "const target = {x: payload}; const result = target[operand];",
        "const target = {[operand]: payload}; const result = target.x;",
        "const target: any = {}; target[operand] = payload; const result = target.x;",
        "class Target { [operand] = payload; } const result = new Target().x;",
        "class Target { static [operand] = payload; } const result = Target.x;",
        "class Target { [operand]() { return payload; } } const result = new Target().x();",
        "class Target { get [operand]() { return payload; } } const result = new Target().x;",
        "const target = {get x() { return payload; }}; const result = target[operand];",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got; const operand: any = {{valueOf() {{ got = payload; return 'x'; }}}};\n{operation}"
        ));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert_eq!(functions(&got), [1], "{operation}: {got:?}");
        let result = selected(&p, named("result"), Direction::Sources);
        // V4p-1, dropped: a getter under a computed key, installed while
        // solving after the read visited the prototype (removed under the
        // charter's removal rule). The conversion itself still runs the key's hook.
        let expected: &[usize] = if operation.contains("get [operand]") {
            &[]
        } else {
            &[1]
        };
        assert_eq!(functions(&result), expected, "{operation}: {result:?}");
        assert!(
            !result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.message.contains("conversion is deferred")),
            "{result:?}"
        );
        if operation.contains("target[operand] =") {
            // The key's built-in `toString` may return `"__proto__"`, so the
            // store also takes the standard setter, which stores `target`'s
            // prototype links and has no unknown (V4b, row 14).
            assert!(
                !result
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.message.contains("__proto__")),
                "{result:?}"
            );
            let sinks = selected(&p, named("payload"), Direction::Sinks);
            assert!(
                sinks
                    .results
                    .iter()
                    .any(|r| r.site.role.as_deref() == Some("unknown_key")),
                "{sinks:?}"
            );
        }
    }
    let f = fixture(
        "function first() {}\nfunction second() {}\nlet operand: any; operand = {toString() { return 'x'; }}; const target = {x: first, y: second}; const result = target[operand];",
    );
    assert_eq!(
        functions(&selected(&f.load(), named("result"), Direction::Sources)),
        [1, 2]
    );
    let f = fixture(
        "function payload() {}\nlet evaluated; function key() { evaluated = payload; return {}; } const result = ({})[key()];",
    );
    assert_eq!(
        functions(&selected(&f.load(), named("evaluated"), Direction::Sources)),
        [1]
    );
}

#[test]
fn symbol_and_string_key_identity_and_late_widening_are_unchanged() {
    let f = fixture(
        "function symbolPayload() {}\nfunction textPayload() {}\nconst key = Symbol.toPrimitive; const target = {[key]: symbolPayload, 'Symbol.toPrimitive': textPayload}; const symbolRead = target[key]; const textRead = target['Symbol.toPrimitive']; let wide: any = key; const widened = target[wide]; wide = {toString() { return 'Symbol.toPrimitive'; }};",
    );
    let p = f.load();
    assert_eq!(
        functions(&selected(&p, named("symbolRead"), Direction::Sources)),
        [1]
    );
    assert_eq!(
        functions(&selected(&p, named("textRead"), Direction::Sources)),
        [2]
    );
    assert_eq!(
        functions(&selected(&p, named("widened"), Direction::Sources)),
        [1, 2]
    );
}

#[test]
fn class_initialization_and_declaration_projection_keep_inherited_and_own_hooks() {
    let f = fixture(concat!(
        "function payload() {}\n",
        "class Base { static valueOf() { const inherited = this.item; return 1; } }\n",
        "class Derived extends Base { static item = payload; static check = +this; static valueOf = function() { const own = this.item; return 1; }; }\n",
        "let keyGot; const key: any = {toString() { keyGot = payload; return 'field'; }};\n",
        "class Fields { [key] = payload; } const instance = new Fields();\n"
    ));
    let p = f.load();
    for name in ["inherited", "own", "keyGot"] {
        assert_eq!(
            functions(&selected(&p, named(name), Direction::Sources)),
            [1],
            "{name}"
        );
    }
    let text = std::fs::read_to_string(f.path("app.ts")).unwrap();
    let got = selected(
        &p,
        rows::at(&f, "app.ts", &text, "[key] = payload", "["),
        Direction::Sources,
    );
    assert_eq!(functions(&got), [1], "declaration projection: {got:?}");
}

#[test]
fn destructuring_and_other_protocols_keep_their_effects() {
    // A pattern's computed key is converted (ToPropertyKey, V4e): `operand`,
    // a script global (R4), may hold external code's value, whose conversion
    // hooks are external code at the key. An iterated operand (row 8,
    // interim) escapes into the iteration's own deferral. An unrelated
    // `result` reaches neither.
    for (operation, reason, site) in [
        ("const {[operand]: item} = {}", "external_code", "[operand]"),
        (
            "for (const item of operand) {}",
            "unsupported_semantic_form",
            "for (const item of operand) {}",
        ),
    ] {
        let text = format!("let operand: any = {{}}; {operation}; const result = 1;");
        let f = fixture(&text);
        let project = f.load();
        let got = selected(&project, named("result"), Direction::Sources);
        assert_eq!(got.outcome, Outcome::Complete, "{operation}: {got:?}");
        let got = selected(&project, named("operand"), Direction::Sinks);
        let column = text.find(site).unwrap() + 1;
        assert!(
            got.coverage.unknowns.iter().any(|u| u.reason == reason
                && u.location.start.line == 1
                && u.location.start.column == column),
            "{operation}: {got:?}"
        );
    }
}

#[test]
fn direct_service_and_library_preserve_payloads_and_effects() {
    for (expression, code) in [
        ("+operand", 1),
        ("`${operand}`", 1),
        ("({x: payload})[operand]", 1),
        ("operand == 1", 1),
        ("operand == void 0", 0),
        ("void 0 != operand", 0),
        ("`${1}${true}`", 0),
    ] {
        let text = payload_program(expression);
        let service =
            support::service::Service::modules(&[("tsconfig.json", LIB), ("app.ts", &text)]);
        for (name, direction, flag) in [
            ("got", Direction::Sources, "--sources"),
            ("payload", Direction::Sinks, "--sinks"),
            ("result", Direction::Sources, "--sources"),
        ] {
            let args = ["--value-flow", "--name", name, flag];
            let output = rows::delivered(&service.both(&[&args[..], &["--json"]].concat()), code);
            let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
            let library =
                serde_json::to_value(selected(&service.fixture.load(), named(name), direction))
                    .unwrap();
            for member in ["outcome", "root", "results", "coverage"] {
                assert_eq!(
                    document[member], library[member],
                    "{name}/{expression}: {member}"
                );
            }
            if name == "got" && code == 0 {
                assert!(
                    document["results"].as_array().unwrap().is_empty(),
                    "{document}"
                );
            } else if name == "got" {
                assert!(
                    document["results"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|r| r["kind"] == "function" && r["location"]["start"]["line"] == 1),
                    "{document}"
                );
            }
            let output = rows::delivered(&service.both(&args), code);
            assert!(
                String::from_utf8(output.stdout)
                    .unwrap()
                    .contains(if code == 0 { "complete" } else { "partial" })
            );
        }
    }
}

#[test]
fn external_operand_has_conversion_site_effect_even_without_a_visible_origin() {
    let f = fixture("declare const outside: any;\nconst result = +outside;\n");
    let got = selected(&f.load(), named("result"), Direction::Sources);
    assert!(
        got.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"
                && u.location.start.line == 2
                && u.location.start.column == 16),
        "{got:?}"
    );
}

#[test]
fn late_opposite_effects_enable_equality_and_unknown_hook_storage_remains_visible() {
    let f = fixture(concat!(
        "function payload() {}\n",
        "let got; const operand = {valueOf() { got = payload; return 1; }};\n",
        "let other: any = {}; const result = operand == other;\n",
        "other = [].pop();\n",
    ));
    assert_eq!(
        functions(&selected(&f.load(), named("got"), Direction::Sources)),
        [1]
    );
    let f = fixture(concat!(
        "function payload() {}\n",
        "function hook() { const got = this.item; return 1; }\n",
        "const operand: any = {item: payload}; let key = 'valueOf'; key = 'toString';\n",
        "operand[key] = hook; const result = +operand;\n",
    ));
    let p = f.load();
    let got = selected(&p, named("got"), Direction::Sources);
    // A widened store may also overwrite item, so its hook is a second
    // legitimate source under the existing unknown-key contract.
    assert_eq!(functions(&got), [1, 2], "{got:?}");
    // The store's possible keys are `valueOf` and `toString`, so it never
    // takes the `__proto__` setter branch (V4a2, design row 38).
    assert!(
        !got.coverage
            .unknowns
            .iter()
            .any(|u| u.message.contains("__proto__")),
        "{got:?}"
    );
}

#[test]
fn unused_class_key_converts_but_field_projection_does_not_construct() {
    let text = "function payload() {}\nlet got; const key: any = {toString() { got = payload; return 'item'; }};\nclass Unused { [key] = payload; }\n";
    let f = fixture(text);
    let p = f.load();
    assert_eq!(
        functions(&selected(&p, named("got"), Direction::Sources)),
        [1]
    );
    let field = selected(
        &p,
        rows::at(&f, "app.ts", text, "[key] = payload", "["),
        Direction::Sources,
    );
    assert!(field.results.is_empty(), "{field:?}");
}

#[test]
fn distinct_candidate_hooks_keep_the_candidate_that_supplied_them() {
    let f = fixture(concat!(
        "function first() {}\nfunction second() {}\n",
        "const a = {item: first, valueOf() { const firstGot = this.item; return 1; }};\n",
        "const b = {item: second, valueOf() { const secondGot = this.item; return 2; }};\n",
        "let operand: any = a; const result = +operand; operand = b;\n",
    ));
    let p = f.load();
    let first = selected(&p, named("firstGot"), Direction::Sources);
    let second = selected(&p, named("secondGot"), Direction::Sources);
    assert_eq!(functions(&first), [1], "{first:?}");
    assert_eq!(functions(&second), [2], "{second:?}");
    let f = fixture(
        "function hook(hint: any) { const gotHint = hint; return 1; } const a = {[Symbol.toPrimitive]: hook}; const b = {[Symbol.toPrimitive]: hook}; let operand: any = a; const result = +operand; operand = b;",
    );
    let hint = selected(&f.load(), named("gotHint"), Direction::Sources);
    assert_eq!(
        hint.results.len(),
        1,
        "one hint per conversion site: {hint:?}"
    );
    assert_eq!(hint.results[0].site.kind, "computed");
}

#[test]
fn known_undefined_does_not_enable_equality_through_aliases_returns_or_late_arrivals() {
    for expression in [
        "operand == other",
        "other == operand",
        "operand != other",
        "other != operand",
    ] {
        for setup in [
            "const other = void 0;",
            "const value = void 0; const other = value;",
            "function later() { return void 0; } const other = later();",
            "let other: any; other = {}; other = null; other = void 0;",
            "let evaluated; const other = void (evaluated = payload);",
        ] {
            let f = fixture(&format!("{}\n{setup}", payload_program(expression)));
            let p = f.load();
            let got = selected(&p, named("got"), Direction::Sources);
            assert!(got.results.is_empty(), "{expression}/{setup}: {got:?}");
            assert!(got.coverage.unknowns.is_empty(), "{got:?}");
            if setup.contains("evaluated") {
                assert_eq!(
                    functions(&selected(&p, named("evaluated"), Direction::Sources)),
                    [1]
                );
            }
            let other = selected(&p, named("other"), Direction::Sources);
            assert!(
                other.results.iter().any(|r| r.site.kind == "computed"),
                "void retains computed identity: {other:?}"
            );
            for late in ["other = 1;", "declare const outside: any; other = outside;"] {
                let text = format!(
                    "{}\nlet other: any = void 0; {late}",
                    payload_program(expression)
                );
                let f = fixture(&text);
                assert_eq!(
                    functions(&selected(&f.load(), named("got"), Direction::Sources)),
                    [1],
                    "late enabling: {text}"
                );
            }
        }
    }
}

#[test]
fn logical_assignment_evaluates_one_key_conversion_but_retains_load_and_store() {
    for operator in ["||=", "&&=", "??="] {
        let text = format!(
            concat!(
                "function first() {{}}\nfunction second() {{}}\n",
                "const key: any = {{[Symbol.toPrimitive](hint: any) {{ const gotHint = hint; return 'x'; }}}};\n",
                "const box = {{ get x() {{ const loaded = first; return first; }}, set x(value: any) {{ const stored = value; }} }};\n",
                "const result = box[key] {operator} second;\n",
            ),
            operator = operator
        );
        let f = fixture(&text);
        let p = f.load();
        let hint = selected(&p, named("gotHint"), Direction::Sources);
        assert_eq!(
            hint.results.len(),
            1,
            "one conversion identity for {operator}: {hint:?}"
        );
        assert_eq!(hint.results[0].site.kind, "computed");
        assert_eq!(
            functions(&selected(&p, named("loaded"), Direction::Sources)),
            [1]
        );
        let stored = selected(&p, named("stored"), Direction::Sources);
        assert_eq!(functions(&stored), [2], "{stored:?}");
        assert!(stored.results[0].path.iter().any(|s| s.step == "setter"));
        let result = selected(&p, named("result"), Direction::Sources);
        assert_eq!(functions(&result), [1, 2], "{result:?}");
        assert!(result.results[0].path.iter().any(|s| s.step == "getter"));
        let f = fixture(&format!("{text}box[key] {operator} first;\n"));
        let hints = selected(&f.load(), named("gotHint"), Direction::Sources);
        assert_eq!(
            hints.results.len(),
            2,
            "distinct key evaluations: {hints:?}"
        );
        assert_ne!(
            hints.results[0].site.location,
            hints.results[1].site.location
        );
    }
}
