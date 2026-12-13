//! Authored private-name transfers use lexical identity and actual receivers.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::*;
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome};

#[test]
fn private_field_payload_reaches_read_and_sink() {
    let text = "const payload = {tag: 'private'};\nclass Box { #item = payload; read() { return this.#item; } }\nconst box = new Box();\nconst got = box.read();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &result),
        json!([["object_literal", "app.ts:1 {tag: 'private'}"]]),
        "{result:?}"
    );
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("got")),
        "{sinks:?}"
    );
}

fn fixture(text: &str, target: &str, define: bool) -> support::Fixture {
    let config = json!({"compilerOptions":{"noLib":true,"target":target,"useDefineForClassFields":define},"files":["app.ts"]}).to_string();
    support::module_project(&[("app.ts", text), ("tsconfig.json", &config)])
}
fn payloads(p: &typescript_parser::project::Project, name: &str, lines: &[usize]) {
    let r = selected(p, named(name), Direction::Sources);
    assert_eq!(
        r.results
            .iter()
            .map(|r| r.site.location.start.line)
            .collect::<Vec<_>>(),
        lines,
        "{name}: {r:?}"
    );
    assert!(
        r.results.iter().all(|r| r.site.kind == "object_literal"),
        "{r:?}"
    );
    assert_eq!(r.outcome, Outcome::Complete, "{name}: {r:?}");
}

#[test]
fn all_private_member_kinds_and_roots() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "const q = {tag: 'q'};\n",
        "class C { #field = p; static #field = q; }\n",
    );
    // Static and instance private names cannot share a spelling in one class.
    let valid = text.replace("static #field", "static #stat").replace("; }", "; #method() { return this.#field; } static #methodS() { return this.#stat; } get #get() { return this.#method(); } set #put(v: any) { this.#field = v; } accessor #auto = p; static accessor #autoS = q; read() { return this.#get; } put(v: any) { this.#put = v; this.#auto = v; } auto() { return this.#auto; } static read() { return this.#methodS(); } static auto() { return this.#autoS; } }");
    let text = format!(
        "{valid}const c = new C();\nc.put(q);\nconst got = c.read();\nconst autoResult = c.auto();\nconst stat = C.read();\nconst autoS = C.auto();\n"
    );
    for target in ["ES2021", "ES2022", "ESNext"] {
        for define in [false, true] {
            let f = fixture(&text, target, define);
            let p = f.load();
            for name in ["got", "autoResult", "C.#field", "C.#auto", "C.#get"] {
                payloads(&p, name, &[1, 2]);
            }
            for name in ["stat", "autoS", "C.#stat", "C.#autoS"] {
                payloads(&p, name, &[2]);
            }
            payloads(&p, "C.#put", &[]);
            for name in ["C.#method", "C.#get", "C.#methodS"] {
                let r = p
                    .value_flow(request(named(name), Direction::Sources, true))
                    .unwrap();
                let typescript_parser::value_flow::ValueFlowAnswer::Selected(r) = r else {
                    panic!("{r:?}")
                };
                assert_eq!(r.outcome, Outcome::Complete, "{r:?}");
                assert!(!r.results.is_empty(), "{r:?}");
            }
            let sinks = selected(&p, named("p"), Direction::Sinks);
            let private = sinks
                .results
                .iter()
                .find(|r| r.site.key.as_deref() == Some("#field"))
                .expect("private field sink");
            assert_eq!(private.site.key_kind.as_deref(), Some("private"));
            assert!(private.site.key_class.is_some());
            assert_eq!(private.site.owner.as_ref().unwrap().kind, "instance");
            assert!(
                private
                    .path
                    .iter()
                    .any(|s| s.key_kind.as_deref() == Some("private")
                        && s.key_class == private.site.key_class)
            );
        }
    }
}

#[test]
fn lexical_nested_shadowing_inheritance_and_public_names_are_disjoint() {
    let text = concat!(
        "const outer = {tag: 'outer'};\n",
        "const inner = {tag: 'inner'};\n",
        "const publicValue = {tag: 'public'};\n",
        "class Base { #x = outer; ['#x'] = publicValue; read() { return this.#x; } nested() { return class { read(o: any) { return o.#x; } }; } shadow() { return class { #x = inner; read() { return this.#x; } }; } }\n",
        "class Derived extends Base { #x = inner; own() { return this.#x; } }\n",
        "const d = new Derived();\n",
        "const base = d.read();\n",
        "const ownResult = d.own();\n",
        "const N = d.nested(); const n = new N(); const nestedResult = n.read(d);\n",
        "const S = d.shadow(); const s = new S(); const shadowResult = s.read();\n",
        "const pub = d['#x'];\n",
    );
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    for (name, lines) in [
        ("base", &[1][..]),
        ("ownResult", &[2]),
        ("nestedResult", &[1]),
        ("shadowResult", &[2]),
        ("pub", &[3]),
    ] {
        payloads(&p, name, lines);
    }
    let sinks = selected(&p, named("outer"), Direction::Sinks);
    assert!(
        !sinks.results.iter().any(|r| matches!(
            r.site.name.as_deref(),
            Some("ownResult" | "shadowResult" | "pub")
        )),
        "{sinks:?}"
    );
}

#[test]
fn base_replacements_receive_only_derived_private_initialization_and_stamping() {
    let text = concat!(
        "const p = {tag:'base'};\n",
        "const q = {tag:'derived'};\n",
        "const replacement = {};\n",
        "class Base { #base = p; constructor() { return replacement; } static read(o: any) { return o.#base; } }\n",
        "class Derived extends Base { #own = q; static readOwn(o: any) { return o.#own; } }\n",
        "const made = new Derived();\n",
        "const stamped = Derived.readOwn(replacement);\n",
        "const actual = Derived.readOwn(made);\n",
    );
    for target in ["ES2021", "ES2022"] {
        let f = fixture(text, target, true);
        let p = f.load();
        payloads(&p, "stamped", &[2]);
        payloads(&p, "actual", &[2]);
        payloads(&p, "Base.#base", &[1]);
        let private = selected(&p, named("q"), Direction::Sinks);
        assert!(
            private
                .results
                .iter()
                .any(|r| r.site.key.as_deref() == Some("#own")
                    && r.site
                        .owner
                        .as_ref()
                        .is_some_and(|o| o.kind == "object_literal" && o.location.start.line == 3)),
            "{private:?}"
        );
    }
}

#[test]
fn invalid_static_this_and_unbranded_receivers_do_not_fabricate_payloads() {
    for (declarations, read) in [
        (
            "class C { #x = payload; static read(o: any) { return o.#x; } }",
            "C.read({})",
        ),
        (
            "class C { static #x = payload; static read() { return this.#x; } } class D extends C {}",
            "D.read()",
        ),
        (
            "class C { #m() { return payload; } static read(o: any) { return o.#m(); } }",
            "C.read({})",
        ),
        (
            "class C { accessor #x = payload; static read(o: any) { return o.#x; } }",
            "C.read({})",
        ),
    ] {
        let text =
            format!("const payload = {{tag:'secret'}};\n{declarations}\nconst got = {read};\n");
        let f = fixture(&text, "ES2022", true);
        let p = f.load();
        let r = selected(&p, named("got"), Direction::Sources);
        assert!(r.results.is_empty(), "{r:?}");
        assert_eq!(r.outcome, Outcome::Partial, "{r:?}");
        // V4b (row 30): the failing read is a deferral its value takes; a
        // call of that value is an external call at the same site.
        assert!(
            r.coverage
                .unknowns
                .iter()
                .any(|u| (u.reason == "unsupported_semantic_form"
                    || read.ends_with("({})") && u.reason == "external_code")
                    && u.location.start.line == 2),
            "{r:?}"
        );
    }
}

#[test]
fn brand_tests_evaluate_operands_without_private_get_or_key_conversion() {
    let text = "const payload = {tag:'p'};\nlet seen;\nfunction operand(v: any) { seen = v; return {}; }\nclass C { #x; static check() { return #x in operand(payload); } }\nconst got = C.check();\n";
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    payloads(&p, "seen", &[1]);
    let r = selected(&p, named("got"), Direction::Sources);
    assert_eq!(r.outcome, Outcome::Complete, "{r:?}");
    assert_eq!(r.results.len(), 1, "{r:?}");
    assert_eq!(r.results[0].site.kind, "computed");
}

#[test]
fn late_receivers_writes_and_public_dynamic_storage_stay_separate() {
    let text = concat!(
        "const secret = {tag:'secret'};\n",
        "const publicValue = {tag:'public'};\n",
        "const later = {tag:'later'};\n",
        "class C { #x = secret; private ordinary = publicValue; protected visible = publicValue; static get(o: any) { return o.#x; } static put(o: any, v: any) { o.#x = v; } }\n",
        "const early = C.get(late);\n",
        "const late = new C();\n",
        "let key = '#x'; key = 'ordinary';\n",
        "late[key] = publicValue;\n",
        "const dynamic = late[key];\n",
        "C.put(late, later);\n",
        "const after = C.get(late);\n",
        "const visibleResult = late.visible;\n",
    );
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    for (name, lines) in [
        ("early", vec![1, 3]),
        ("after", vec![1, 3]),
        ("visibleResult", vec![2]),
    ] {
        let r = selected(&p, named(name), Direction::Sources);
        assert_eq!(
            r.results
                .iter()
                .map(|r| r.site.location.start.line)
                .collect::<Vec<_>>(),
            lines,
            "{r:?}"
        );
    }
    let dynamic = selected(&p, named("dynamic"), Direction::Sources);
    assert!(
        !dynamic
            .results
            .iter()
            .any(|r| [1, 3].contains(&r.site.location.start.line)),
        "{dynamic:?}"
    );
    let root = selected(&p, named("C.#x"), Direction::Sources);
    assert_eq!(
        root.results
            .iter()
            .map(|r| r.site.location.start.line)
            .collect::<Vec<_>>(),
        [1, 3]
    );
}

#[test]
fn private_compound_updates_and_calls_share_conversion_and_this() {
    let text = concat!(
        "const payload = {tag:'p'};\n",
        "let seen;\n",
        "class C { #x = { valueOf() { seen = payload; return 1; } }; #m() { return this; } update() { this.#x++; this.#x += 2; return this.#x; } self() { return this.#m(); } }\n",
        "const c = new C();\n",
        "const updated = c.update();\n",
        "const same = c.self();\n",
    );
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    let seen = selected(&p, named("seen"), Direction::Sources);
    assert_eq!(
        seen.results
            .iter()
            .map(|r| r.site.location.start.line)
            .collect::<Vec<_>>(),
        [1],
        "{seen:?}"
    );
    let updated = selected(&p, named("updated"), Direction::Sources);
    assert!(
        updated
            .results
            .iter()
            .any(|r| r.site.kind == "computed" && r.site.role.as_deref() == Some("write_back")),
        "{updated:?}"
    );
    let same = selected(&p, named("same"), Direction::Sources);
    assert_eq!(same.results.len(), 1, "{same:?}");
    assert_eq!(same.results[0].site.kind, "instance");
    assert_eq!(same.results[0].site.location.start.line, 4);
}

#[test]
fn selection_never_constructs_or_calls_and_setter_returns_are_refused() {
    let text = "const payload = {tag:'p'};\nlet seen;\nclass C { #field = payload; get #getter() { seen = payload; return this.#field; } set #setter(v: any) { seen = v; } #method() { return payload; } }\n";
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    for name in ["C.#field", "C.#getter", "C.#setter"] {
        payloads(&p, name, &[]);
    }
    for name in ["C.#setter", "C.#field"] {
        let error = p
            .value_flow(request(named(name), Direction::Sources, true))
            .unwrap_err();
        assert!(
            matches!(error, typescript_parser::analysis::AnalysisError::Query(error) if error.kind == typescript_parser::analysis::QueryErrorKind::UnsupportedTarget)
        );
    }
    let r = p
        .value_flow(request(named("C.#method"), Direction::Sources, true))
        .unwrap();
    let typescript_parser::value_flow::ValueFlowAnswer::Selected(r) = r else {
        panic!("{r:?}")
    };
    assert_eq!(r.results.len(), 1, "{r:?}");
    // Bodies are collected flow-insensitively even when uncalled; selection
    // must not bind this or a setter parameter.
    payloads(&p, "seen", &[1]);
}

#[test]
fn invalid_private_forms_keep_located_boundaries() {
    for text in [
        "class C { read() { return this.#absent; } } const c = new C(); const got = c.read();",
        "class B { #x = {}; } class C extends B { #x = {}; read() { return super.#x; } } const got = new C().read();",
        // V4b (row 28): the collision's unknown is in the colliding field,
        // which a read of it reaches.
        "class C { #x = {}; static #x = {}; read() { return this.#x; } } const got = new C().read();",
        "const got = #missing in {};",
    ] {
        let f = fixture(text, "ES2022", true);
        let p = f.load();
        let r = selected(&p, named("got"), Direction::Sources);
        assert_eq!(r.outcome, Outcome::Partial, "{text}: {r:?}");
        assert!(
            r.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{r:?}"
        );
    }
    // V4b-2 (row 31): a `#constructor` member, which TypeScript rejects, is
    // a deferral at the member that its initial value escapes into; the
    // construction does not reach it.
    let f = fixture(
        "const init = {}; class C { #constructor = init; } const got = new C();",
        "ES2022",
        true,
    );
    let p = f.load();
    let r = selected(&p, named("got"), Direction::Sources);
    assert_eq!(r.outcome, Outcome::Complete, "{r:?}");
    let r = selected(&p, named("init"), Direction::Sinks);
    assert!(
        r.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "unsupported_semantic_form"),
        "{r:?}"
    );
}

#[test]
fn unknown_receivers_and_escape_preserve_private_reachability() {
    let text = "declare function outside(v: any): any;\nconst payload = {tag:'secret'};\nclass C { #x = payload; read() { return this.#x; } static read(o: any) { return o.#x; } }\nconst c = new C(); outside(c); const got = C.read(outside(c));\n";
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    let r = selected(&p, named("got"), Direction::Sources);
    assert_eq!(r.outcome, Outcome::Partial);
    assert!(
        r.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code")
    );
    let sinks = selected(&p, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{sinks:?}"
    );
}

#[test]
fn private_identity_has_direct_service_json_and_text_parity() {
    let text = include_str!("../fixtures/value-flow/private-members/main.ts");
    let service = support::service::Service::modules(&[
        ("app.ts", text),
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"target":"ES2022"},"files":["app.ts"]}"#,
        ),
    ]);
    let p = service.fixture.load();
    for (name, direction, flag) in [
        ("later", Direction::Sources, "--sources"),
        ("initial", Direction::Sinks, "--sinks"),
        ("Box.#field", Direction::Sources, "--sources"),
    ] {
        let output = rows::delivered(
            &service.both(&["--value-flow", "--name", name, flag, "--json"]),
            0,
        );
        let wire: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let library = serde_json::to_value(selected(&p, named(name), direction)).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(wire[member], library[member], "{name}: {member}");
        }
    }
    let output = rows::delivered(
        &service.both(&["--value-flow", "--name", "initial", "--sinks"]),
        0,
    );
    let rendered = String::from_utf8(output.stdout).unwrap();
    assert!(
        rendered.contains("private \"#field\" declared at app.ts:4:"),
        "{rendered}"
    );
}

#[test]
fn public_unknown_descriptors_cannot_collide_with_private_elements() {
    let text = "const p = {tag:'private'};\nconst q = {tag:'public'};\nlet key = 'one'; key = 'two';\nclass C { get #x() { return p; } [key] = q; static read(o: any) { return o.#x; } }\nconst got = C.read(new C());\n";
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    let r = selected(&p, named("got"), Direction::Sources);
    assert_eq!(
        r.results
            .iter()
            .map(|r| r.site.location.start.line)
            .collect::<Vec<_>>(),
        [1]
    );
    assert!(
        !r.coverage
            .unknowns
            .iter()
            .any(|u| u.message.contains("collid")),
        "{r:?}"
    );
}

#[test]
fn static_accessor_pairs_and_generated_backing_are_separate_from_authored_names() {
    let text = concat!(
        "const p = {tag:'p'};\n",
        "const q = {tag:'q'};\n",
        "class C { static #field = p; static get #item() { return this.#field; } static set #item(v: any) { this.#field = v; } static put(v: any) { this.#item = v; } static read() { return this.#item; } accessor item = p; #item_accessor_storage = q; readAuthored() { return this.#item_accessor_storage; } }\n",
        "C.put(q); const staticResult = C.read();\n",
        "const c = new C(); const backing = c.item; const authored = c.readAuthored();\n",
    );
    for target in ["ES2021", "ES2022", "ESNext"] {
        for define in [false, true] {
            let f = fixture(text, target, define);
            let p = f.load();
            payloads(&p, "staticResult", &[1, 2]);
            payloads(&p, "backing", &[1]);
            payloads(&p, "authored", &[2]);
        }
    }
}

#[test]
fn own_constructor_replacement_does_not_gain_private_brand_and_late_stamps_replay() {
    let text = "const p = {tag:'p'};\nconst replacement = {};\nclass C { #x = p; constructor() { return replacement; } static read(o: any) { return o.#x; } }\nconst made = new C(); const got = C.read(replacement);\n";
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    let r = selected(&p, named("got"), Direction::Sources);
    assert!(r.results.is_empty(), "{r:?}");
    assert_eq!(r.outcome, Outcome::Partial);
    let text = "const p = {tag:'p'};\nconst replacement = [];\nclass Base { constructor() { return replacement; } }\nclass Stamp extends Base { #x = p; #m() { return this.#x; } static read(o: any) { return o.#m(); } }\nconst early = Stamp.read(replacement);\nconst made = new Stamp();\n";
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    payloads(&p, "early", &[1]);
}

#[test]
fn invalid_private_writes_keep_boundaries_and_do_not_overwrite_methods() {
    for member in ["#x() { return payload; }", "get #x() { return payload; }"] {
        let text = format!(
            "const payload = {{tag:'p'}};\nconst other = {{tag:'q'}};\nclass C {{ {member} put() {{ this.#x = other; }} read() {{ return this.#x; }} }}\nconst c = new C(); c.put(); const got = c.read();\n"
        );
        let f = fixture(&text, "ES2022", true);
        let p = f.load();
        // V4b (row 30): the rejected write is a deferral into which `other`
        // escapes; the read never yields it.
        let r = selected(&p, named("got"), Direction::Sources);
        assert!(!r.results.iter().any(|r| r.site.location.start.line == 2));
        let sinks = selected(&p, named("other"), Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Partial, "{sinks:?}");
        assert!(
            sinks
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form" && u.location.start.line == 3),
            "{sinks:?}"
        );
    }
}

#[test]
fn private_initializer_alone_does_not_hoist_public_auto_accessor_receiver() {
    for public_field in [false, true] {
        let text = format!(
            "const p = {{tag:'p'}};\nclass Base {{ #field = 1; {} static accessor item = p; }}\nclass Derived extends Base {{}}\nconst got = Derived.item;\n",
            if public_field { "ordinary = 2;" } else { "" }
        );
        let f = fixture(&text, "ESNext", false);
        let p = f.load();
        let r = selected(&p, named("got"), Direction::Sources);
        if public_field {
            assert_eq!(
                r.results
                    .iter()
                    .map(|r| r.site.location.start.line)
                    .collect::<Vec<_>>(),
                [1],
                "{r:?}"
            );
            assert_eq!(r.outcome, Outcome::Complete);
        } else {
            assert!(
                r.results.is_empty(),
                "native static accessor must use unbranded Derived: {r:?}"
            );
            assert_eq!(r.outcome, Outcome::Partial);
        }
    }
}

#[test]
fn setter_only_private_read_throws_boundary_but_its_declaration_root_stays_empty() {
    let text = "class C { set #only(v: any) {} read() { return this.#only; } }\nconst got = new C().read();\n";
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    let r = selected(&p, named("got"), Direction::Sources);
    assert!(r.results.is_empty(), "{r:?}");
    assert_eq!(r.outcome, Outcome::Partial, "{r:?}");
    assert!(
        r.coverage
            .unknowns
            .iter()
            .any(|u| u.location.start.line == 1 && u.reason == "unsupported_semantic_form"),
        "{r:?}"
    );
    let root = selected(&p, named("C.#only"), Direction::Sources);
    assert!(root.results.is_empty(), "{root:?}");
}

#[test]
fn unconstructed_private_callable_roots_project_existing_functions_and_returns() {
    let text = "const payload = {tag:'p'};\nclass C { #method() { return payload; } get #pair() { return payload; } set #pair(value: any) {} }\n";
    let f = fixture(text, "ES2022", true);
    let p = f.load();
    let method = selected(&p, named("C.#method"), Direction::Sources);
    assert_eq!(method.results.len(), 1, "{method:?}");
    assert_eq!(method.results[0].site.kind, "function");
    for context in ["get #pair", "set #pair"] {
        let r = selected(
            &p,
            at(&f, "app.ts", text, context, "#pair"),
            Direction::Sources,
        );
        assert_eq!(
            r.results
                .iter()
                .map(|r| r.site.location.start.line)
                .collect::<Vec<_>>(),
            [1],
            "{r:?}"
        );
        assert_eq!(r.outcome, Outcome::Complete);
    }
    let setter = selected(
        &p,
        at(&f, "app.ts", text, "value: any", "value"),
        Direction::Sources,
    );
    assert!(setter.results.is_empty());
    let sinks = selected(&p, named("C.#method"), Direction::Sinks);
    assert!(!sinks.results.iter().any(|r| r.site.kind == "invoked"));
}

#[test]
fn implicit_undefined_private_receivers_report_reads_and_writes_only_after_entry() {
    for operation in ["return o!.#x;", "o!.#x = payload;"] {
        for invoked in [false, true] {
            let text = format!(
                "const payload = {{tag:'p'}};\nclass C {{ #x = {{}}; static access(o?: C) {{ {operation} }} }}\nconst got = {};\n",
                if invoked { "C.access()" } else { "payload" }
            );
            let f = fixture(&text, "ES2022", true);
            let p = f.load();
            // V4b (row 30): the throwing operation is a deferral that a read's
            // value takes and a written value escapes into, once entered.
            let read = operation.starts_with("return");
            let r = selected(&p, named("got"), Direction::Sources);
            assert_eq!(
                r.outcome,
                if invoked && read {
                    Outcome::Partial
                } else {
                    Outcome::Complete
                },
                "{operation}, invoked={invoked}: {r:?}"
            );
            assert_eq!(
                r.coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "unsupported_semantic_form" && u.location.start.line == 2),
                invoked && read,
                "{r:?}"
            );
            if invoked && read {
                assert!(r.results.is_empty(), "{r:?}");
            }
            let sinks = selected(&p, named("payload"), Direction::Sinks);
            assert_eq!(
                sinks.outcome,
                if invoked && !read {
                    Outcome::Partial
                } else {
                    Outcome::Complete
                },
                "{sinks:?}"
            );
            let root = selected(&p, named("C.access"), Direction::Sources);
            assert_eq!(root.results.len(), 1, "{root:?}");
        }
    }
}

#[test]
fn implicit_undefined_private_receiver_in_initializer_requires_construction() {
    for constructed in [false, true] {
        let text = format!(
            "let missing: C;\nclass C {{ #x = {{}}; #read = missing!.#x; }}\nconst got = {};\n",
            if constructed { "new C()" } else { "{}" }
        );
        let f = fixture(&text, "ES2022", true);
        let p = f.load();
        let result = selected(&p, named("C.#read"), Direction::Sources);
        assert!(result.results.is_empty(), "{result:?}");
        assert_eq!(
            result.outcome,
            if constructed {
                Outcome::Partial
            } else {
                Outcome::Complete
            },
            "{result:?}"
        );
        assert_eq!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form" && u.location.start.line == 2),
            constructed,
            "{result:?}"
        );
    }
}

#[test]
fn class_definition_private_access_does_not_require_constructor_entry() {
    for constructor in ["", "constructor() {}"] {
        for member in [
            "static value = missing!.#x;",
            "static value; static { this.value = missing!.#x; }",
            "static accessor value = missing!.#x;",
        ] {
            let text = format!(
                "let missing: C;\nclass C {{ #x = {{}}; {constructor} {member} }}\nconst got = C.value;\n"
            );
            let f = fixture(&text, "ES2022", true);
            let p = f.load();
            let result = selected(&p, named("got"), Direction::Sources);
            assert!(result.results.is_empty(), "{result:?}");
            assert_eq!(
                result.outcome,
                Outcome::Partial,
                "{constructor} / {member}: {result:?}"
            );
            assert!(
                result
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.location.start.line == 2
                        && u.message.contains("private receiver is implicit undefined")),
                "{result:?}"
            );
        }
    }
}

#[test]
fn computed_member_names_evaluate_in_class_definition_context() {
    for constructor in ["", "constructor() {}"] {
        for member in [
            "[seen = missing!.#x]() {}",
            "[seen = missing!.#x] = 1;",
            "get [seen = missing!.#x]() { return 1; }",
            "set [seen = missing!.#x](v: any) {}",
            "accessor [seen = missing!.#x] = 1;",
        ] {
            // The private name belongs to Outer; the nested class's names run
            // when Outer is defined, without entry to any nested member. V4b
            // (row 30): the throwing read is a deferral that its value, here
            // `seen`, takes.
            let text = format!(
                "let missing: Outer; let seen: any;\nclass Outer {{ #x = 'key'; static value = class C {{ {constructor} {member} }}; }}\nconst got = Outer.value;\n"
            );
            let f = fixture(&text, "ES2022", true);
            let p = f.load();
            let result = selected(&p, named("seen"), Direction::Sources);
            assert!(
                result
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.location.start.line == 2
                        && u.message.contains("private receiver is implicit undefined")),
                "{constructor} / {member}: {result:?}"
            );
        }
    }
}

#[test]
fn nested_class_definition_keeps_its_surrounding_execution_entry() {
    for member in [
        "static value = (seen = missing!.#x);",
        "static { seen = missing!.#x; }",
        "[seen = missing!.#x]() {}",
        "[seen = missing!.#x] = 1;",
    ] {
        for initializer in [false, true] {
            for entered in [false, true] {
                let definition = format!("class C {{ {member} }}");
                let outer = if initializer {
                    format!("value = {definition};")
                } else {
                    format!("static make() {{ return {definition}; }}")
                };
                let expression = match (initializer, entered) {
                    (_, false) => "{}",
                    (true, true) => "new Outer()",
                    (false, true) => "Outer.make()",
                };
                let text = format!(
                    "let missing: Outer; let seen: any;\nclass Outer {{ #x = 'key'; {outer} }}\nconst got = {expression};\n"
                );
                let f = fixture(&text, "ES2022", true);
                let p = f.load();
                // V4b (row 30): the read's value `seen` takes the deferral.
                let result = selected(&p, named("seen"), Direction::Sources);
                assert_eq!(
                    result
                        .coverage
                        .unknowns
                        .iter()
                        .any(|u| u.location.start.line == 2
                            && u.message.contains("private receiver is implicit undefined")),
                    entered,
                    "{initializer}/{entered}/{member}: {result:?}"
                );
            }
        }
    }
}
