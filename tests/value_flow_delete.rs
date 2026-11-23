//! DeleteExpression evaluates a reference without GetValue of its target.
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
fn deletion_has_computed_result_without_invoking_deleted_getter() {
    let f = fixture(
        "function payload() {}\nlet got;\nconst box = {payload, get item() { got = this.payload; return this.payload; }};\nconst result = delete box.item;",
    );
    let p = f.load();
    let result = selected(&p, named("result"), Direction::Sources);
    assert_eq!(result.results.len(), 1, "{result:?}");
    assert_eq!(result.results[0].site.kind, "computed");
    let got = selected(&p, named("got"), Direction::Sources);
    assert!(got.results.is_empty(), "{got:?}");
    assert!(result.coverage.unknowns.is_empty(), "{result:?}");
}

#[test]
fn references_preserve_storage_and_never_get_or_set_the_target() {
    for target in [
        "box.item",
        "box['item']",
        "box[key]",
        "box[Symbol.iterator]",
        "box[dynamic ? 'item' : 'other']",
        "(box.item)",
        "(box.item as any)",
        "box.item!",
        "(box.item satisfies any)",
        "(<any>box.item)",
        "(box.item<any>)",
        "box?.item",
        "box?.[key]",
        "(box?.item)",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet getter; let setter; let dynamic = true; const key = 'item';\nconst box = {{payload, stored: payload, get item() {{getter = this.payload; return this.payload;}}, set item(v) {{setter = v;}}}};\nconst result = delete {target};\nconst kept = box.stored;"
        ));
        let p = f.load();
        for name in ["getter", "setter"] {
            let got = selected(&p, named(name), Direction::Sources);
            assert!(got.results.is_empty(), "{target}: {got:?}");
        }
        let result = selected(&p, named("result"), Direction::Sources);
        assert_eq!(result.results.len(), 1, "{target}: {result:?}");
        assert_eq!(result.results[0].site.kind, "computed");
        assert!(result.coverage.unknowns.is_empty(), "{target}: {result:?}");
        let kept = selected(&p, named("kept"), Direction::Sources);
        assert_eq!(kept.results[0].site.kind, "function");
    }
    for target in ["box.item", "box['item']", "box[key]", "box?.item"] {
        let f = fixture(&format!(
            "function payload() {{}} const key = 'item'; const box = {{item: payload}}; const result = delete {target}; const kept = box.item;"
        ));
        let got = selected(&f.load(), named("kept"), Direction::Sources);
        assert_eq!(got.results.len(), 1, "{target}: {got:?}");
        assert_eq!(got.results[0].site.kind, "function");
    }
}

#[test]
fn operand_evaluation_transfers_only_actual_payloads_and_has_stable_witnesses() {
    for operand in [
        "(0, box.item)",
        "(true ? box.item : box.item)",
        "call(payload)",
        "box.item.deep",
        "box?.item.deep",
    ] {
        for evaluate in [false, true] {
            let producer = if operand == "call(payload)" {
                "function call(value) { got = value; return value; }"
            } else {
                "const box = {payload, get item() {got = this.payload; return {deep: this.payload};}};"
            };
            let text = format!(
                "function payload() {{}}\nlet got;\n{producer}\nconst result = delete {};",
                if evaluate { operand } else { "0" }
            );
            let f = fixture(&text);
            let p = f.load();
            let got = selected(&p, named("got"), Direction::Sources);
            assert_eq!(got.results.len(), usize::from(evaluate), "{text}: {got:?}");
            if evaluate {
                assert_eq!(got.results[0].site.kind, "function");
                assert_eq!(got.results[0].site.location.start.line, 1);
                if operand == "call(payload)" {
                    assert!(
                        got.results[0]
                            .path
                            .iter()
                            .any(|step| step.step == "argument")
                    );
                    let invoked = selected(&p, named("call"), Direction::Sinks);
                    assert!(
                        invoked.results.iter().any(|r| r.site.kind == "invoked"
                            && rows::spelled(&f, &r.site.location) == "app.ts:4 call(payload)"),
                        "{invoked:?}"
                    );
                } else {
                    let access = selected(
                        &p,
                        rows::at(&f, "app.ts", &text, operand, "item"),
                        Direction::Sources,
                    );
                    assert!(
                        access
                            .results
                            .iter()
                            .any(|r| r.path.iter().any(|step| step.step == "getter")),
                        "{access:?}"
                    );
                }
            }
            let result = selected(&p, named("result"), Direction::Sources);
            assert_eq!(result.results.len(), 1, "{operand}: {result:?}");
            assert_eq!(result.results[0].site.kind, "computed");
            let sinks = selected(&p, named("payload"), Direction::Sinks);
            assert_eq!(
                sinks
                    .results
                    .iter()
                    .any(|r| r.site.name.as_deref() == Some("got") && !r.path.is_empty()),
                evaluate,
                "{text}: {sinks:?}"
            );
            assert!(
                !sinks
                    .results
                    .iter()
                    .any(|r| r.site.name.as_deref() == Some("result"))
            );
            assert_eq!(sinks, selected(&p, named("payload"), Direction::Sinks));
        }
    }
}

#[test]
fn base_key_and_property_key_conversion_execute_without_target_get() {
    let f = fixture(
        "function payload() {}\nlet baseGot; let keyGot; let converted; let hintGot; let getter;\nconst box = {payload, get item() {getter = this.payload; return this.payload;}};\nfunction base(value) {baseGot = value; return box;}\nconst key = {payload, [Symbol.toPrimitive](hint) {converted = this.payload; hintGot = hint; return 'item';}};\nfunction getKey(value) {keyGot = value; return key;}\nconst result = delete base(payload)[getKey(payload)];",
    );
    let p = f.load();
    for name in ["baseGot", "keyGot", "converted"] {
        let got = selected(&p, named(name), Direction::Sources);
        assert_eq!(got.results.len(), 1, "{name}: {got:?}");
        assert_eq!(got.results[0].site.kind, "function");
        assert_eq!(got.results[0].site.location.start.line, 1);
    }
    let hint = selected(&p, named("hintGot"), Direction::Sources);
    assert_eq!(hint.results.len(), 1, "{hint:?}");
    assert_eq!(hint.results[0].site.kind, "computed");
    assert!(
        selected(&p, named("getter"), Direction::Sources)
            .results
            .is_empty()
    );
}

#[test]
fn receiver_dispositions_and_invalid_forms_are_located() {
    for expression in [
        "delete ({}).p",
        "delete [].length",
        "delete (function f() {}).prototype",
        "delete (class C {}).prototype",
        "delete 'abc'.length",
        "delete (1).p",
        "delete true.p",
        "delete null?.p",
        "delete undefined?.p",
        "delete (void 0)?.p",
        "delete (null?.p).q",
        "delete null.p",
        "delete undefined.p",
        "delete external.p",
        "delete local",
    ] {
        let f = fixture(&format!(
            "declare const external: any; const undefined = void 0; const local = {{}}; const result = {expression};"
        ));
        let result = selected(&f.load(), named("result"), Direction::Sources);
        assert_eq!(result.results.len(), 1, "{expression}: {result:?}");
        assert_eq!(result.results[0].site.kind, "computed");
        // V4b (rows 9 and 12): a nullish base throws a runtime TypeError and
        // a dot-name `delete` on an external receiver hands no project value
        // to a trap, so neither has an unknown; an invalid form is a local
        // deferral whose value is the result.
        let boundary = ["delete local"].contains(&expression);
        assert_eq!(
            !result.coverage.unknowns.is_empty(),
            boundary,
            "{expression}: {result:?}"
        );
        if boundary {
            assert!(
                result
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.location.start.column >= 62),
                "{expression}: {result:?}"
            );
        }
    }
    for body in [
        "delete this.#item",
        "delete super.item",
        "delete super['item']",
    ] {
        let f = fixture(&format!(
            "function payload() {{}} let got; class Base {{payload = payload; get item() {{got = this.payload; return this.payload;}}}} class C extends Base {{#item = payload; run() {{return {body};}}}} const result = new C().run();"
        ));
        let p = f.load();
        let result = selected(&p, named("result"), Direction::Sources);
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.message.contains("delete of super or a private")),
            "{body}: {result:?}"
        );
        assert!(
            selected(&p, named("got"), Direction::Sources)
                .results
                .is_empty(),
            "{body}"
        );
    }
}

#[test]
fn late_candidates_and_declaration_selection_do_not_create_execution() {
    let f = fixture(
        "function payload() {}\nlet got; let box; const result = delete box.item; box = make(); function make() {return {item: payload};} const kept = box.item;\nfunction unused(receiver) {return delete receiver.item;}\nclass Unused { value = delete this.missing.item; }\n",
    );
    let p = f.load();
    let kept = selected(&p, named("kept"), Direction::Sources);
    assert_eq!(kept.results.len(), 1, "{kept:?}");
    assert_eq!(kept.results[0].site.kind, "function");
    let unused = selected(&p, named("unused"), Direction::Sources);
    assert_eq!(unused.results.len(), 1);
    assert_eq!(unused.results[0].site.kind, "function");
    assert!(unused.coverage.unknowns.is_empty(), "{unused:?}");
}

#[test]
fn delete_library_direct_and_service_agree() {
    let service = support::service::Service::modules(&[
        ("tsconfig.json", r#"{"compilerOptions":{"noLib":true}}"#),
        (
            "app.ts",
            "function payload() {} const box = {item: payload}; const result = delete box.item; const kept = box.item;",
        ),
    ]);
    let p = service.fixture.load();
    for (name, direction, flag) in [
        ("result", Direction::Sources, "--sources"),
        ("kept", Direction::Sources, "--sources"),
        ("payload", Direction::Sinks, "--sinks"),
    ] {
        let output = rows::delivered(
            &service.both(&["--value-flow", "--name", name, flag, "--json"]),
            0,
        );
        let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let library = serde_json::to_value(selected(&p, named(name), direction)).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(document[member], library[member]);
        }
    }
}

#[test]
fn optional_chains_calls_and_late_external_receivers_keep_effects() {
    for operand in [
        "base(payload)?.item",
        "base(payload)?.['item']",
        "(base(payload)?.item as any)",
        "base(payload)?.nested?.item",
    ] {
        let f = fixture(&format!(
            "function payload() {{}} let got; let getter; const box = {{payload, get item() {{getter = this.payload; return this.payload;}}, nested: {{item: payload}}}}; function base(value) {{got = value; return box;}} const result = delete {operand};"
        ));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert_eq!(got.results.len(), 1, "{operand}: {got:?}");
        assert_eq!(got.results[0].site.kind, "function");
        assert!(
            selected(&p, named("getter"), Direction::Sources)
                .results
                .is_empty()
        );
        let result = selected(&p, named("result"), Direction::Sources);
        assert_eq!(result.results.len(), 1, "{operand}: {result:?}");
        assert_eq!(result.results[0].site.kind, "computed");
        assert!(result.coverage.unknowns.is_empty(), "{operand}: {result:?}");
    }
    // V4b (row 12): a late external receiver's trap receives only the
    // spelled name, which is no project value; the result stays computed.
    let f = fixture(
        "declare function outside(): any; let box = {}; const result = delete box.item; box = outside();",
    );
    let got = selected(&f.load(), named("result"), Direction::Sources);
    assert!(got.coverage.unknowns.is_empty(), "{got:?}");
    assert_eq!(got.results.len(), 1, "{got:?}");
    assert_eq!(got.results[0].site.kind, "computed");
    // A key operand's string escapes at the `delete` (P17).
    let f = fixture(
        "declare function outside(): any; let box = {}; const key = 'item'; const result = delete box[key]; box = outside();",
    );
    let got = selected(&f.load(), named("key"), Direction::Sinks);
    assert!(
        got.coverage
            .unknowns
            .iter()
            .any(|u| u.message.contains("deleteProperty")
                && rows::spelled(&f, &u.location) == "app.ts:1 delete box[key]"),
        "{got:?}"
    );
}

#[test]
fn called_empty_receiver_and_initializers_keep_their_entry_ownership() {
    for invocation in ["", "unused();"] {
        let f = fixture(&format!(
            "function unused(receiver) {{return delete receiver.item;}} {invocation}"
        ));
        // V4b (row 9): a nullish base has no unknown, entered or not.
        let got = selected(&f.load(), named("unused"), Direction::Sources);
        assert!(
            !got.coverage
                .unknowns
                .iter()
                .any(|u| u.message.contains("nullish base")),
            "{got:?}"
        );
    }
    for initialization in ["", "new C();"] {
        let f = fixture(&format!(
            "class C {{missing: any; field = delete this.missing.item;}} {initialization}"
        ));
        let got = selected(&f.load(), named("C"), Direction::Sources);
        assert!(
            !got.coverage
                .unknowns
                .iter()
                .any(|u| u.message.contains("nullish base")),
            "{got:?}"
        );
    }
    for constructor in ["", "constructor() {}"] {
        let f = fixture(&format!(
            "let missing; class C {{{constructor} static value = delete missing.item;}}"
        ));
        let got = selected(&f.load(), named("C"), Direction::Sources);
        assert!(
            !got.coverage
                .unknowns
                .iter()
                .any(|u| u.message.contains("nullish base")),
            "{got:?}"
        );
    }
}

#[test]
fn deleted_access_selection_has_no_getvalue_and_public_keys_do_not_touch_private_state() {
    let text = "function payload() {} const box = {item: payload}; const result = delete box.item;";
    let f = fixture(text);
    let p = f.load();
    let target = selected(
        &p,
        rows::at(&f, "app.ts", text, "delete box.item", "item"),
        Direction::Sources,
    );
    assert!(target.results.is_empty(), "{target:?}");
    let intrinsic = "const result = delete Symbol.iterator;";
    let f = fixture(intrinsic);
    let target = selected(
        &f.load(),
        rows::at(&f, "app.ts", intrinsic, "Symbol.iterator", "iterator"),
        Direction::Sources,
    );
    assert!(target.results.is_empty(), "{target:?}");
    let f = fixture(
        "function payload() {} class C {#item = payload; read() {return this.#item;}} const c = new C(); const key = '#item'; const result = delete c[key]; const kept = c.read();",
    );
    let p = f.load();
    let kept = selected(&p, named("kept"), Direction::Sources);
    assert_eq!(kept.results.len(), 1, "{kept:?}");
    assert_eq!(kept.results[0].site.kind, "function");
    let result = selected(&p, named("result"), Direction::Sources);
    assert_eq!(result.results.len(), 1);
    assert_eq!(result.results[0].site.kind, "computed");
}

#[test]
fn optional_guard_does_not_guard_a_nullish_continuation() {
    for base in ["{p: null}", "{p: void 0}", "{}"] {
        for operand in [
            "obj?.p.q",
            "obj?.p['q']",
            "obj?.['p'].q",
            "(obj?.p.q as any)",
            "obj?.p!.q",
            "(obj?.p.q satisfies any)",
            "(obj?.p as any).q",
            "(obj?.p)!.q",
        ] {
            let text = format!("const obj = {base}; const result = delete {operand};");
            let f = fixture(&text);
            // V4b (row 9): the continuation's nullish base throws a
            // runtime TypeError and adds no unknown.
            let got = selected(&f.load(), named("result"), Direction::Sources);
            assert_eq!(got.results.len(), 1, "{text}: {got:?}");
            assert_eq!(got.results[0].site.kind, "computed");
            assert!(got.coverage.unknowns.is_empty(), "{text}: {got:?}");
        }
    }
    for (base, operand) in [
        ("() => null", "obj?.().q"),
        ("() => void 0", "obj?.()['q']"),
    ] {
        let f = fixture(&format!(
            "const obj = {base}; const result = delete {operand};"
        ));
        let got = selected(&f.load(), named("result"), Direction::Sources);
        assert!(
            got.coverage.unknowns.is_empty(),
            "{base} / {operand}: {got:?}"
        );
    }
    for (base, operand) in [
        ("null", "obj?.p.q"),
        ("null", "obj?.().q"),
        ("void 0", "obj?.()?.q"),
        ("void 0", "obj?.p['q']"),
        ("{p:null}", "obj?.p?.q"),
        ("{}", "obj?.p?.q.r"),
        ("null", "(obj?.p.q as any)"),
        ("null", "obj?.p!.q"),
    ] {
        let f = fixture(&format!(
            "const obj = {base}; const result = delete {operand};"
        ));
        let got = selected(&f.load(), named("result"), Direction::Sources);
        assert!(
            got.coverage.unknowns.is_empty(),
            "{base} / {operand}: {got:?}"
        );
        assert_eq!(got.results.len(), 1);
        assert_eq!(got.results[0].site.kind, "computed");
    }
}

#[test]
fn optional_continuation_boundary_has_public_path_parity() {
    for (base, operand, code) in [
        // V4b (row 9): no nullish base has an unknown, so every answer is
        // complete (exit 0).
        ("{p:null}", "obj?.p.q", 0),
        ("null", "obj?.p.q", 0),
        ("{}", "obj?.p.q?.r", 0),
        ("{}", "obj?.p?.q.r", 0),
    ] {
        let text = format!("const obj = {base}; const result = delete {operand};");
        let service = support::service::Service::modules(&[
            ("tsconfig.json", r#"{"compilerOptions":{"noLib":true}}"#),
            ("app.ts", &text),
        ]);
        let p = service.fixture.load();
        let output = rows::delivered(
            &service.both(&["--value-flow", "--name", "result", "--sources", "--json"]),
            code,
        );
        let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let library =
            serde_json::to_value(selected(&p, named("result"), Direction::Sources)).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(document[member], library[member]);
        }
    }
}

#[test]
fn later_optional_guard_preserves_required_intermediate_read_boundary() {
    for operand in [
        "obj?.p.q?.r",
        "obj?.p['q']?.r",
        "obj?.p[key]?.r",
        "(obj?.p.q?.r as any)",
        "obj?.p!.q?.r",
        "(obj?.p as any).q?.r",
        "obj?.p?.q.r",
        "obj?.p?.['q'].r",
        "obj?.p?.[key].r",
        "(obj?.p?.q.r as any)",
        "obj?.p!?.q.r",
    ] {
        for base in ["{}", "{p: void 0}", "{p: null}"] {
            let text =
                format!("const key = 'q'; const obj = {base}; const result = delete {operand};");
            let f = fixture(&text);
            let got = selected(&f.load(), named("result"), Direction::Sources);
            assert_eq!(got.results.len(), 1, "{text}: {got:?}");
            assert_eq!(got.results[0].site.kind, "computed");
            // V4b (row 9): whether an intermediate read throws or a later
            // guard skips it, no nullish base has an unknown.
            assert!(got.coverage.unknowns.is_empty(), "{text}: {got:?}");
        }
    }
}

#[test]
fn intermediate_read_boundaries_require_callable_or_initialization_entry() {
    for (declaration, entry, name) in [
        (
            "function unused() {const obj = {}; return delete obj?.p.q?.r;}",
            "unused();",
            "unused",
        ),
        (
            "class C {field = delete this.missing.q?.r;}",
            "new C();",
            "C",
        ),
    ] {
        for entered in [false, true] {
            let f = fixture(&format!(
                "{declaration} {}",
                if entered { entry } else { "" }
            ));
            // V4b (row 9): no nullish base has an unknown, entered or not.
            let got = selected(&f.load(), named(name), Direction::Sources);
            assert!(
                !got.coverage
                    .unknowns
                    .iter()
                    .any(|u| u.message.contains("nullish base")),
                "{declaration} {entered}: {got:?}"
            );
        }
    }
}
