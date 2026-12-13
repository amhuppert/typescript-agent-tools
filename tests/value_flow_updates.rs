//! Compound/update GetValue, conversion and PutValue behavior.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::{Direction, Outcome};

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
fn every_compound_and_update_writes_computed_setter_payload() {
    for expression in [
        "box.item += rhs",
        "box.item -= rhs",
        "box.item *= rhs",
        "box.item **= rhs",
        "box.item /= rhs",
        "box.item %= rhs",
        "box.item &= rhs",
        "box.item |= rhs",
        "box.item ^= rhs",
        "box.item <<= rhs",
        "box.item >>= rhs",
        "box.item >>>= rhs",
        "++box.item",
        "--box.item",
        "box.item++",
        "box.item--",
    ] {
        let text = format!(
            "function payload() {{}}\nlet got; let converted;\nconst old = {{payload, valueOf() {{ converted = this.payload; return payload; }}}};\nconst rhs = old;\nconst box = {{ get item() {{ return old; }}, set item(value) {{ got = value; }} }};\nconst result = {expression};\n"
        );
        let f = fixture(&text);
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert!(
            !got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{expression}: {got:?}"
        );
        assert_eq!(
            got.results.len(),
            1,
            "missing computed write-back for {expression}: {got:?}"
        );
        assert_eq!(
            got.results[0].site.kind, "computed",
            "{expression}: {got:?}"
        );
        let result = selected(&p, named("result"), Direction::Sources);
        assert_eq!(result.results.len(), 1, "{expression}: {result:?}");
        assert_eq!(result.results[0].site.kind, "computed");
        assert_eq!(
            got.results[0].site == result.results[0].site,
            !expression.ends_with("++") && !expression.ends_with("--")
        );
        let converted = selected(&p, named("converted"), Direction::Sources);
        assert!(
            converted
                .results
                .iter()
                .any(|r| r.site.kind == "function" && r.site.location.start.line == 1),
            "{expression}: {converted:?}"
        );
    }
}

fn computed(answer: &typescript_parser::value_flow::ValueFlowResult) -> usize {
    answer
        .results
        .iter()
        .filter(|r| r.site.kind == "computed")
        .count()
}

#[test]
fn bindings_and_erased_references_keep_old_and_new_candidates_only_in_storage() {
    for target in [
        "value",
        "(value)",
        "(value as any)",
        "value!",
        "(value satisfies any)",
        "(<any>value)",
        "box.item",
        "(box.item as any)",
        "box.item!",
    ] {
        for expression in [
            format!("{target} += 1"),
            format!("++{target}"),
            format!("{target}--"),
        ] {
            let text = format!(
                "const original = {{}}; let value: any = original; const box = {{item: original}};\nconst result = {expression};\nconst read = {target};\n"
            );
            let f = fixture(&text);
            let p = f.load();
            let read = selected(&p, named("read"), Direction::Sources);
            assert!(
                read.results.iter().any(|r| r.site.kind == "object_literal"),
                "{expression}: {read:?}"
            );
            assert_eq!(computed(&read), 1, "{expression}: {read:?}");
            let result = selected(&p, named("result"), Direction::Sources);
            assert_eq!(result.results.len(), 1, "{expression}: {result:?}");
            assert_eq!(computed(&result), 1);
        }
    }
}

#[test]
fn operands_and_hook_returns_do_not_replace_computed_values() {
    let f = fixture(
        "function leftPayload() {}\nfunction rightPayload() {}\nfunction hookReturn() {}\nlet leftGot; let rightGot; let stored;\nconst left = {payload: leftPayload, valueOf() { leftGot = this.payload; return hookReturn; }};\nconst right = {payload: rightPayload, valueOf() { rightGot = this.payload; return hookReturn; }};\nconst box = {get item() {return left;}, set item(value) { stored = value; }};\nconst result = box.item **= right;\n",
    );
    let p = f.load();
    for (name, line) in [("leftGot", 1), ("rightGot", 2)] {
        let got = selected(&p, named(name), Direction::Sources);
        assert!(
            got.results
                .iter()
                .any(|r| r.site.kind == "function" && r.site.location.start.line == line),
            "{got:?}"
        );
    }
    for name in ["stored", "result"] {
        let got = selected(&p, named(name), Direction::Sources);
        assert_eq!(got.results.len(), 1, "{got:?}");
        assert_eq!(computed(&got), 1);
    }
    let sinks = selected(&p, named("leftPayload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("leftGot") && !r.path.is_empty()),
        "{sinks:?}"
    );
    assert!(
        !sinks
            .results
            .iter()
            .any(|r| matches!(r.site.name.as_deref(), Some("stored" | "result"))),
        "{sinks:?}"
    );
    assert_eq!(sinks, selected(&p, named("leftPayload"), Direction::Sinks));
}

#[test]
fn primitive_controls_invoke_no_conversion_and_ordinary_assignments_still_forward() {
    for expression in ["x += 2", "x **= 2", "++x", "--x", "x++", "x--"] {
        let f = fixture(&format!("let x = 1; const result = {expression};"));
        let got = selected(&f.load(), named("result"), Direction::Sources);
        assert_eq!(computed(&got), 1);
        assert!(got.coverage.unknowns.is_empty(), "{expression}: {got:?}");
    }
    for op in ["=", "||=", "&&=", "??="] {
        let f = fixture(&format!(
            "const old = {{}}; const next = []; const box = {{item: old}}; const result = box.item {op} next;"
        ));
        let got = selected(&f.load(), named("result"), Direction::Sources);
        assert_eq!(
            got.results.len(),
            if op == "=" { 1 } else { 2 },
            "{op}: {got:?}"
        );
        assert_eq!(computed(&got), 0);
    }
}

#[test]
fn super_setters_receive_actual_this_for_instance_and_static_updates() {
    for static_ in [false, true] {
        let modifier = if static_ { "static " } else { "" };
        let invoke = if static_ {
            "Derived.run()"
        } else {
            "new Derived().run()"
        };
        let text = format!(
            "function payload() {{}}\nlet got; let stored; let receiver;\nclass Base {{ {modifier}get item() {{ got = this.payload; return 1; }} {modifier}set item(value) {{stored = value; receiver = this;}} }}\nclass Derived extends Base {{ {modifier}payload = payload; {modifier}run() {{ return super.item++; }} }}\nconst result = {invoke};\n"
        );
        let f = fixture(&text);
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert!(
            got.results
                .iter()
                .any(|r| r.site.kind == "function" && r.site.location.start.line == 1),
            "{got:?}"
        );
        let stored = selected(&p, named("stored"), Direction::Sources);
        assert_eq!(computed(&stored), 1, "{stored:?}");
        let receiver = selected(&p, named("receiver"), Direction::Sources);
        assert!(
            receiver
                .results
                .iter()
                .any(|r| r.site.kind == if static_ { "class" } else { "instance" }),
            "{receiver:?}"
        );
    }
}

#[test]
fn auto_accessors_and_late_mixed_receivers_use_shared_stores() {
    for static_ in [false, true] {
        let modifier = if static_ { "static " } else { "" };
        let target = if static_ { "Box" } else { "new Box()" };
        let f = fixture(&format!(
            "class Box {{ {modifier}accessor item: any = 1; }} let box: any = {target}; const result = ++box.item; const read = box.item; box = {{item: 2}};"
        ));
        let p = f.load();
        let got = selected(&p, named("read"), Direction::Sources);
        assert_eq!(computed(&got), 1, "{got:?}");
        assert_eq!(
            got.results
                .iter()
                .filter(|r| r.site.kind == "literal")
                .count(),
            2,
            "{got:?}"
        );
        let result = selected(&p, named("result"), Direction::Sources);
        assert_eq!(result.results.len(), 1, "{result:?}");
    }
}

#[test]
fn text_symbol_and_dynamic_keys_store_through_existing_key_owner() {
    for (key, init, tail) in [
        ("'item'", "item: 1", ""),
        ("key", "item: 1", ""),
        ("Symbol.iterator", "[Symbol.iterator]: 1", ""),
        ("key", "item: 1, other: 2", "key = 'other';"),
    ] {
        let f = fixture(&format!(
            "let key = 'item'; const box = {{{init}}}; const result = box[{key}] += 2; const read = box[{key}]; {tail}"
        ));
        let p = f.load();
        let read = selected(&p, named("read"), Direction::Sources);
        assert_eq!(computed(&read), 1, "{key}/{tail}: {read:?}");
        let result = selected(&p, named("result"), Direction::Sources);
        assert_eq!(result.results.len(), 1, "{result:?}");
    }
}

#[test]
fn evaluated_key_has_one_hint_across_load_store_but_distinct_evaluations_differ() {
    for operations in ["box[key]++;", "box[key] += 1;", "box[key]++; box[key]--;"] {
        let f = fixture(&format!(
            "let got; const key = {{[Symbol.toPrimitive](hint) {{got = hint; return 'item';}}}}; const box = {{item: 1}}; {operations}"
        ));
        let got = selected(&f.load(), named("got"), Direction::Sources);
        assert_eq!(
            computed(&got),
            if operations.contains("--") { 2 } else { 1 },
            "{operations}: {got:?}"
        );
    }
}

#[test]
fn external_targets_keep_store_effects_and_unsupported_targets_keep_operand_effects() {
    for expression in ["outside.item += 1", "outside.item++", "outside += 1"] {
        let f = fixture(&format!(
            "declare let outside: any; const result = {expression};"
        ));
        let got = selected(&f.load(), named("result"), Direction::Sources);
        // Conversion and store effects share the operator location and are
        // deduplicated by (reason, location); the public contract does not
        // promise which message wins that tie.
        assert!(
            got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code" && u.location == got.results[0].site.location),
            "{expression}: {got:?}"
        );
        assert_eq!(computed(&got), 1);
        assert!(
            got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{got:?}"
        );
    }
    for expression in [
        "this.#item += rhs(payload)",
        "this.#item++",
        "([target] = rhs(payload))",
    ] {
        let text = format!(
            "function payload() {{}} let got; let target; function rhs(value) {{got = value; return 1;}} class Box {{ #item = 0; run() {{ return {expression}; }} }} const result = new Box().run();"
        );
        let f = fixture(&text);
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert_eq!(
            got.results.iter().any(|r| r.site.kind == "function"),
            expression.contains("rhs(payload)"),
            "{got:?}"
        );
        assert!(
            !got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{got:?}"
        );
        // V4b-2 (row 4, interim): the pattern's deferral reaches the names
        // it binds only.
        let target = selected(&p, named("target"), Direction::Sources);
        assert_eq!(
            target
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            expression.starts_with("([target]"),
            "{target:?}"
        );
    }
}

#[test]
fn direct_service_library_sources_and_sinks_agree() {
    let text = "function payload() {} let got; const old = {payload, valueOf() {got = this.payload; return 1;}}; let stored; const box = {get item() {return old;}, set item(value) {stored = value;}}; const compound = box.item += 2; const postfix = box.item++;";
    let service = support::service::Service::modules(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#,
        ),
        ("app.ts", text),
    ]);
    let p = service.fixture.load();
    for (name, direction, flag) in [
        ("got", Direction::Sources, "--sources"),
        ("stored", Direction::Sources, "--sources"),
        ("postfix", Direction::Sources, "--sources"),
        ("payload", Direction::Sinks, "--sinks"),
    ] {
        let output = rows::delivered(
            &service.both(&["--value-flow", "--name", name, flag, "--json"]),
            1,
        );
        let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let library = serde_json::to_value(selected(&p, named(name), direction)).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(document[member], library[member], "{name}: {member}");
        }
    }
}

#[test]
fn wrapped_simple_assignment_does_not_read_getter_or_forward_old_value() {
    for target in [
        "(box.item)",
        "(box.item as any)",
        "box.item!",
        "(box.item satisfies any)",
        "(<any>box.item)",
    ] {
        let f = fixture(&format!(
            "function payload() {{}} let getterGot; let stored; const box = {{payload, get item() {{getterGot = this.payload; return payload;}}, set item(value) {{stored = value;}}}}; const result = {target} = 1;"
        ));
        let p = f.load();
        let getter = selected(&p, named("getterGot"), Direction::Sources);
        assert!(getter.results.is_empty(), "{target}: {getter:?}");
        let stored = selected(&p, named("stored"), Direction::Sources);
        assert_eq!(stored.results.len(), 1, "{target}: {stored:?}");
        assert_eq!(stored.results[0].site.kind, "literal");
    }
}

#[test]
fn inherited_read_alternatives_and_dynamic_setters_keep_payloads_separate() {
    let text = "function inherited() {}\nfunction own() {}\nlet inheritedGot; let ownGot; let stored;\nclass Base { static item: any = {payload: inherited, valueOf() {inheritedGot = this.payload; return 1;}}; }\nclass Derived extends Base { static item: any = {payload: own, valueOf() {ownGot = this.payload; return 2;}}; }\nlet box: any = Derived; const result = box.item += 1;\nconst accessor = {get item() {return 1;}, set item(value) {stored = value;}}; box = accessor;\n";
    let f = fixture(text);
    let p = f.load();
    for (name, line) in [("inheritedGot", 1), ("ownGot", 2)] {
        let got = selected(&p, named(name), Direction::Sources);
        assert!(
            got.results
                .iter()
                .any(|r| r.site.kind == "function" && r.site.location.start.line == line),
            "{got:?}"
        );
    }
    let stored = selected(&p, named("stored"), Direction::Sources);
    assert_eq!(stored.results.len(), 1, "{stored:?}");
    assert_eq!(computed(&stored), 1);
    for key in ["key", "Symbol.iterator"] {
        let name = if key == "key" {
            "item"
        } else {
            "[Symbol.iterator]"
        };
        let f = fixture(&format!(
            "let stored; let key = 'item'; const box = {{get {name}() {{return 1;}}, set {name}(value) {{stored = value;}}}}; const result = box[{key}]--; key = 'other';"
        ));
        let p = f.load();
        let got = selected(&p, named("stored"), Direction::Sources);
        assert_eq!(got.results.len(), 1, "{key}: {got:?}");
        assert_eq!(computed(&got), 1);
        assert!(
            got.results[0].path.iter().any(|s| s.step == "argument"),
            "{got:?}"
        );
    }
}

#[test]
fn invalid_optional_reference_retains_evaluation_but_not_a_store() {
    for expression in ["box?.item += rhs(payload)", "box?.item++", "++box?.item"] {
        let f = fixture(&format!(
            "function payload() {{}} let got; function rhs(value) {{got = value; return 1;}} const box = {{item: 1}}; const result = {expression}; const read = box.item;"
        ));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert_eq!(
            got.results.iter().any(|r| r.site.kind == "function"),
            expression.contains("rhs(payload)"),
            "{got:?}"
        );
        let read = selected(&p, named("read"), Direction::Sources);
        assert_eq!(computed(&read), 0, "{expression}: {read:?}");
        // V4b-2 (row 31): the invalid target is a deferral at the expression,
        // whose value it is; the field it names is not written.
        assert_eq!(read.outcome, Outcome::Complete, "{read:?}");
        let result = selected(&p, named("result"), Direction::Sources);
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
